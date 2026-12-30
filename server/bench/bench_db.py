#!/usr/bin/env python3
"""The open FLE Link quant database: receives `flelink bench --share` records and publishes them once a day.

Two modes, standard library only:

  bench_db.py serve --port 8737 --dir /var/lib/flelink-bench
      Listens on 127.0.0.1 behind nginx (POST /api/bench). A record is checked (schema, plausible numbers, no local
      paths, known fields only), stamped with an id and the day it came in, and written to <dir>/inbox/. Nothing about
      the sender is kept: nginx passes no address and logs nothing for this path, and this program never reads one.

  bench_db.py publish --dir /var/lib/flelink-bench --out /var/www/flelink-data
      Moves the inbox into <dir>/records/ and writes bench.json (all records), bench.csv (one row each) and
      latest.json (counts) to the public folder. Run daily (systemd timer). Records are CC0-1.0.

Decided by Max on 7 Dec 2026 (Nr. 1802) and 17 Dec 2026 (Nr. 2270).
"""
from __future__ import annotations

import argparse
import csv
import datetime as dt
import io
import json
import os
import re
import secrets
import sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

SCHEMA = 1
MAX_BYTES = 16_000
SHA = re.compile(r"[0-9a-f]{64}")
DAY = re.compile(r"20[0-9]{2}-[01][0-9]-[0-3][0-9]")
VERSION = re.compile(r"[0-9]{1,2}\.[0-9]{1,2}\.[0-9]{1,3}")
# whatever looks like a path, an address or a key
PRIVATE = re.compile(
    r"(?:^|[\s\"'=:,])(?:~|/[A-Za-z0-9_.-]+/|[A-Za-z]:[\\/]|\\\\)|\S@\S|https?://"
    r"|(?i:--?[a-z0-9-]*(?:api-key|token(?!s)|password|passwd|secret|ssl-key)|bearer |\bhf_[a-z0-9]{8}|\bsk-[a-z0-9]{8})"
)

# field -> (kind, longest text or (smallest, largest number)). A field that is not here is dropped, one of another kind or
# out of its range refuses the record: what is stored is published as it is, so nothing unchecked may get in.
TEXT, NUMBER, WHOLE, YESNO = "text", "number", "whole", "yes or no"
FIELDS = {
    "hardware": {"os": (TEXT, 12), "arch": (TEXT, 12), "cpu": (TEXT, 80), "cores": (WHOLE, (1, 1024)),
                 "ram_gib": (NUMBER, (0.5, 8192))},
    "engine": {"build": (TEXT, 40), "fle": (YESNO, None)},
    "model": {"name": (TEXT, 80), "arch": (TEXT, 32), "file": (TEXT, 120), "parts": (WHOLE, (1, 999)),
              "size_gib": (NUMBER, (0.01, 4096)), "main_type": (TEXT, 16), "expert_gib": (NUMBER, (0, 4096)),
              "experts": (WHOLE, (0, 100_000)), "sha256": (TEXT, 64), "head_sha256": (TEXT, 64)},
    "settings": {"recipe": (TEXT, 60), "n_ctx": (WHOLE, (128, 16_000_000)), "slots": (WHOLE, (1, 1024))},
    "results": {"prefill_tps": (NUMBER, (0, 200_000)), "prefill_tokens": (NUMBER, (1, 1_000_000)),
                "decode_tps": (NUMBER, (0.1, 5000)), "decode_tokens": (NUMBER, (1, 100_000)),
                "decode_min_tps": (NUMBER, (0, 5000)), "decode_max_tps": (NUMBER, (0, 5000)),
                "accept": (NUMBER, (0, 1)), "runs": (WHOLE, (1, 100))},
    "memory": {"process_gib": (NUMBER, (0, 8192)), "gpu_gib": (NUMBER, (0, 1024))},
}
GPU = {"vendor": (TEXT, 12), "name": (TEXT, 60), "vram_gib": (NUMBER, (0.2, 1024))}
KNOWLEDGE = {"set": (TEXT, 40), "n": (WHOLE, (1, 1000)), "correct": (WHOLE, (0, 1000)), "score": (NUMBER, (0, 1)),
             "empty_answers": (WHOLE, (0, 1000))}


class Refused(ValueError):
    pass


def value(name: str, v: object, kind: str, limit) -> object:
    """One checked value. None stays None: the programs send it for what they could not measure."""
    if v is None:
        return None
    if kind == YESNO:
        if not isinstance(v, bool):
            raise Refused(f"{name} must be true or false")
        return v
    if kind == TEXT:
        if not isinstance(v, str) or len(v) > limit:
            raise Refused(f"{name} must be a text of up to {limit} characters")
        if not v.isprintable():
            raise Refused(f"{name} holds control characters")
        if PRIVATE.search(v):
            raise Refused(f"{name} looks like a local path, an address or a key")
        return v
    if isinstance(v, bool) or not isinstance(v, (int, float)):
        raise Refused(f"{name} must be a number")
    if not limit[0] <= v <= limit[1]:  # false for NaN, too
        raise Refused(f"no plausible {name}")
    if kind == WHOLE and v != int(v):
        raise Refused(f"{name} must be a whole number")
    return v


def part(name: str, raw: object, rules: dict) -> dict:
    if not isinstance(raw, dict):
        raise Refused(f"{name} must be an object")
    return {k: value(f"{name}.{k}", raw[k], *rule) for k, rule in rules.items() if k in raw}


def clean(raw: object) -> dict:
    """The record as it may be stored, or Refused with the reason."""
    if not isinstance(raw, dict):
        raise Refused("not a JSON object")
    if raw.get("schema") != SCHEMA or isinstance(raw.get("schema"), bool):
        raise Refused(f"schema must be {SCHEMA}")
    if raw.get("license") != "CC0-1.0":
        raise Refused("license must be CC0-1.0")
    out: dict = {"schema": SCHEMA}
    for key, shape, what in (("date", DAY, "a day (YYYY-MM-DD)"), ("flelink", VERSION, "a version (1.2.3)")):
        if key in raw:
            if not isinstance(raw[key], str) or not shape.fullmatch(raw[key]):
                raise Refused(f"{key} must be {what}")
            out[key] = raw[key]
    out["license"] = "CC0-1.0"
    for key, rules in FIELDS.items():
        if key in raw:
            out[key] = part(key, raw[key], rules)

    if "gpus" in (raw.get("hardware") or {}):
        gpus = raw["hardware"]["gpus"]
        if not isinstance(gpus, list) or len(gpus) > 16:
            raise Refused("hardware.gpus must be a list of up to 16 cards")
        out["hardware"]["gpus"] = [part("hardware.gpus", g, GPU) for g in gpus]
    if "type_share" in (raw.get("model") or {}):
        share = raw["model"]["type_share"]
        if not isinstance(share, dict) or len(share) > 40:
            raise Refused("model.type_share must be an object of up to 40 types")
        out["model"]["type_share"] = {value("model.type_share", k, TEXT, 16): value("model.type_share", v, NUMBER, (0, 1))
                                      for k, v in share.items()}
    if "args" in (raw.get("settings") or {}):
        args = raw["settings"]["args"]
        if not isinstance(args, list) or len(args) > 200:
            raise Refused("settings.args must be a list of up to 200 values")
        out["settings"]["args"] = [value("settings.args", a, TEXT, 120) for a in args if a is not None]
    know = (raw.get("results") or {}).get("knowledge")
    if know is not None:
        k = part("results.knowledge", know, KNOWLEDGE)
        if k.get("n") is None or k.get("correct") is None:
            raise Refused("knowledge must have n and correct")
        if k["correct"] > k["n"]:
            raise Refused("knowledge counts do not fit")
        if "ci95" in know:
            ci = know["ci95"]
            if not isinstance(ci, list) or len(ci) != 2:
                raise Refused("knowledge.ci95 must be two numbers")
            k["ci95"] = [value("results.knowledge.ci95", c, NUMBER, (0, 1)) for c in ci]
        out["results"]["knowledge"] = k

    if (out.get("results") or {}).get("decode_tps") is None:
        raise Refused("no plausible decode speed")
    low, high = out["results"].get("decode_min_tps"), out["results"].get("decode_max_tps")
    if low is not None and high is not None and low > high:
        raise Refused("the slowest run is faster than the fastest")
    model = out.get("model") or {}
    for key in ("sha256", "head_sha256"):
        if model.get(key) is not None and not SHA.fullmatch(model[key]):
            raise Refused(f"model.{key} must be 64 hexadecimal digits")
    if model.get("sha256") is None and model.get("head_sha256") is None:
        raise Refused("the model is not identified (head_sha256 or sha256)")
    return out


class Handler(BaseHTTPRequestHandler):
    server_version = "flelink-bench"
    sys_version = ""
    inbox: Path = Path(".")

    def log_message(self, *_args) -> None:  # no access log: not even the address
        pass

    def answer(self, code: int, body: dict) -> None:
        data = json.dumps(body).encode()
        self.send_response(code)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_POST(self) -> None:  # noqa: N802
        if self.path.rstrip("/") != "/api/bench":
            return self.answer(404, {"error": "not here"})
        try:
            n = int(self.headers.get("Content-Length") or 0)
        except ValueError:
            n = -1
        if not 0 < n <= MAX_BYTES:
            return self.answer(413, {"error": "too large or empty"})
        try:
            rec = clean(json.loads(self.rfile.read(n)))
        except Refused as e:
            return self.answer(422, {"error": str(e)})
        except (ValueError, RecursionError):  # also bytes that are no text and JSON nested without end
            return self.answer(400, {"error": "not JSON"})
        day = dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%d")
        rid = f"{day.replace('-', '')}-{secrets.token_hex(4)}"
        rec["id"] = rid
        rec["received"] = day
        tmp = self.inbox / f".{rid}.json"
        tmp.write_text(json.dumps(rec, ensure_ascii=False, indent=1, allow_nan=False) + "\n", encoding="utf-8")
        tmp.rename(self.inbox / f"{rid}.json")
        return self.answer(201, {"id": rid, "published": "with the next daily update"})

    def do_GET(self) -> None:  # noqa: N802
        self.answer(405, {"error": "POST a record from `flelink bench --share`"})


def serve(args) -> int:
    inbox = Path(args.dir) / "inbox"
    inbox.mkdir(parents=True, exist_ok=True)
    Handler.inbox = inbox
    httpd = ThreadingHTTPServer(("127.0.0.1", args.port), Handler)
    print(f"bench_db listening on 127.0.0.1:{args.port}, inbox {inbox}", flush=True)
    httpd.serve_forever()
    return 0


CSV_COLUMNS = [
    "id", "received", "flelink", "os", "arch", "cpu", "cores", "ram_gib", "gpu", "vram_gib", "engine_build", "fle",
    "model", "arch_model", "file", "main_type", "size_gib", "expert_gib", "sha256", "head_sha256", "recipe", "n_ctx",
    "prefill_tps", "decode_tps", "decode_min_tps", "decode_max_tps", "accept", "knowledge_correct", "knowledge_n",
    "process_gib", "gpu_gib",
]


def cell(v: object) -> object:
    """A spreadsheet must not read a text as a formula."""
    return "'" + v if isinstance(v, str) and v[:1] in ("=", "+", "-", "@") else v


def row(r: dict) -> dict:
    h, e, m, s, res, mem = (r.get(k, {}) for k in ("hardware", "engine", "model", "settings", "results", "memory"))
    gpus = h.get("gpus") or []
    know = res.get("knowledge") or {}
    return {
        "id": r.get("id"), "received": r.get("received"), "flelink": r.get("flelink"), "os": h.get("os"),
        "arch": h.get("arch"), "cpu": h.get("cpu"), "cores": h.get("cores"), "ram_gib": h.get("ram_gib"),
        "gpu": " + ".join(g.get("name") or "" for g in gpus if isinstance(g, dict)),
        "vram_gib": sum((g.get("vram_gib") or 0) for g in gpus if isinstance(g, dict)) or None,
        "engine_build": e.get("build"), "fle": e.get("fle"), "model": m.get("name"), "arch_model": m.get("arch"),
        "file": m.get("file"), "main_type": m.get("main_type"), "size_gib": m.get("size_gib"),
        "expert_gib": m.get("expert_gib"), "sha256": m.get("sha256"), "head_sha256": m.get("head_sha256"),
        "recipe": s.get("recipe"), "n_ctx": s.get("n_ctx"), "prefill_tps": res.get("prefill_tps"),
        "decode_tps": res.get("decode_tps"), "decode_min_tps": res.get("decode_min_tps"),
        "decode_max_tps": res.get("decode_max_tps"), "accept": res.get("accept"),
        "knowledge_correct": know.get("correct"), "knowledge_n": know.get("n"),
        "process_gib": mem.get("process_gib"), "gpu_gib": mem.get("gpu_gib"),
    }


def publish(args) -> int:
    base = Path(args.dir)
    inbox, records = base / "inbox", base / "records"
    records.mkdir(parents=True, exist_ok=True)
    inbox.mkdir(parents=True, exist_ok=True)
    moved = 0
    for f in sorted(inbox.glob("*.json")):
        try:
            clean(json.loads(f.read_text(encoding="utf-8")))
        except (ValueError, RecursionError):
            f.rename(base / f"refused-{f.name}")
            continue
        f.rename(records / f.name)
        moved += 1
    all_records = []
    for f in sorted(records.glob("*.json")):
        try:  # checked again: one bad file must never keep the others from being published
            raw = json.loads(f.read_text(encoding="utf-8"))
            all_records.append({**clean(raw), "id": f.stem, "received": value("received", raw.get("received"), TEXT, 10)})
        except (ValueError, RecursionError) as e:
            print(f"left out {f.name}: {e}", file=sys.stderr)
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    now = dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%MZ")
    doc = {"name": "FLE Link open quant database", "license": "CC0-1.0", "updated": now,
           "about": "https://flelink.run/quants/", "count": len(all_records), "records": all_records}
    buf = io.StringIO()
    w = csv.DictWriter(buf, fieldnames=CSV_COLUMNS, lineterminator="\n")
    w.writeheader()
    for r in all_records:
        w.writerow({k: cell(v) for k, v in row(r).items()})
    for name, text in (
        ("bench.json", json.dumps(doc, ensure_ascii=False, indent=1, allow_nan=False) + "\n"),
        ("bench.csv", buf.getvalue()),
        ("latest.json", json.dumps({"updated": now, "count": len(all_records), "new": moved}) + "\n"),
    ):
        tmp = out / f".{name}"
        tmp.write_text(text, encoding="utf-8")
        os.replace(tmp, out / name)
    print(f"published {len(all_records)} records ({moved} new) to {out}")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    s = sub.add_parser("serve")
    s.add_argument("--port", type=int, default=8737)
    s.add_argument("--dir", default="/var/lib/flelink-bench")
    p = sub.add_parser("publish")
    p.add_argument("--dir", default="/var/lib/flelink-bench")
    p.add_argument("--out", default="/var/www/flelink-data")
    args = ap.parse_args()
    return serve(args) if args.cmd == "serve" else publish(args)


if __name__ == "__main__":
    sys.exit(main())
