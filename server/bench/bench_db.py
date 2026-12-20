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
# the fields a record may have, and below them the ones each part may have; everything else is dropped
FIELDS = {
    "schema": None, "date": None, "flelink": None, "license": None,
    "hardware": {"os", "arch", "cpu", "cores", "ram_gib", "gpus"},
    "engine": {"build", "fle"},
    "model": {"name", "arch", "file", "parts", "size_gib", "main_type", "type_share", "expert_gib", "experts",
              "sha256", "head_sha256"},
    "settings": {"recipe", "args", "n_ctx", "slots"},
    "results": {"prefill_tps", "prefill_tokens", "decode_tps", "decode_tokens", "decode_min_tps", "decode_max_tps",
                "accept", "runs", "knowledge"},
    "memory": {"process_gib", "gpu_gib"},
}
PATHLIKE = re.compile(r"(/Users/|/home/|[A-Za-z]:\\\\|\\\\Users\\\\|/root/|/mnt/|/var/)")


class Refused(ValueError):
    pass


def clean(raw: object) -> dict:
    """The record as it may be stored, or Refused with the reason."""
    if not isinstance(raw, dict):
        raise Refused("not a JSON object")
    if raw.get("schema") != SCHEMA:
        raise Refused(f"schema must be {SCHEMA}")
    if raw.get("license") != "CC0-1.0":
        raise Refused("license must be CC0-1.0")
    out: dict = {}
    for key, sub in FIELDS.items():
        if key not in raw:
            continue
        val = raw[key]
        if sub is None:
            if not isinstance(val, (str, int, float)) or isinstance(val, bool):
                raise Refused(f"{key} must be a plain value")
            out[key] = val
        else:
            if not isinstance(val, dict):
                raise Refused(f"{key} must be an object")
            out[key] = {k: v for k, v in val.items() if k in sub}
    res = out.get("results", {})
    dec = res.get("decode_tps")
    if not isinstance(dec, (int, float)) or not 0 < dec < 5000:
        raise Refused("no plausible decode speed")
    pre = res.get("prefill_tps")
    if pre is not None and (not isinstance(pre, (int, float)) or not 0 <= pre < 200_000):
        raise Refused("no plausible prefill speed")
    acc = res.get("accept")
    if acc is not None and (not isinstance(acc, (int, float)) or not 0 <= acc <= 1):
        raise Refused("no plausible acceptance")
    know = res.get("knowledge")
    if know is not None:
        if not isinstance(know, dict) or not isinstance(know.get("n"), int) or not isinstance(know.get("correct"), int):
            raise Refused("knowledge must have n and correct")
        if not 0 <= know["correct"] <= know["n"] <= 1000:
            raise Refused("knowledge counts do not fit")
    model = out.get("model", {})
    head = model.get("head_sha256")
    sha = model.get("sha256")
    if not (isinstance(head, str) and re.fullmatch(r"[0-9a-f]{64}", head)) and not (
        isinstance(sha, str) and re.fullmatch(r"[0-9a-f]{64}", sha)
    ):
        raise Refused("the model is not identified (head_sha256 or sha256)")
    text = json.dumps(out, ensure_ascii=False)
    if PATHLIKE.search(text):
        raise Refused("the record holds a local path")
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
        except (json.JSONDecodeError, UnicodeDecodeError):
            return self.answer(400, {"error": "not JSON"})
        day = dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%d")
        rid = f"{day.replace('-', '')}-{secrets.token_hex(4)}"
        rec["id"] = rid
        rec["received"] = day
        tmp = self.inbox / f".{rid}.json"
        tmp.write_text(json.dumps(rec, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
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


def row(r: dict) -> dict:
    h, e, m, s, res, mem = (r.get(k, {}) for k in ("hardware", "engine", "model", "settings", "results", "memory"))
    gpus = h.get("gpus") or []
    know = res.get("knowledge") or {}
    return {
        "id": r.get("id"), "received": r.get("received"), "flelink": r.get("flelink"), "os": h.get("os"),
        "arch": h.get("arch"), "cpu": h.get("cpu"), "cores": h.get("cores"), "ram_gib": h.get("ram_gib"),
        "gpu": " + ".join(g.get("name", "") for g in gpus if isinstance(g, dict)),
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
            clean({k: v for k, v in json.loads(f.read_text(encoding="utf-8")).items() if k not in ("id", "received")})
        except (Refused, json.JSONDecodeError):
            f.rename(base / f"refused-{f.name}")
            continue
        f.rename(records / f.name)
        moved += 1
    all_records = []
    for f in sorted(records.glob("*.json")):
        try:
            all_records.append(json.loads(f.read_text(encoding="utf-8")))
        except json.JSONDecodeError:
            continue
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    now = dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%MZ")
    doc = {"name": "FLE Link open quant database", "license": "CC0-1.0", "updated": now,
           "about": "https://flelink.run/quants/", "count": len(all_records), "records": all_records}
    buf = io.StringIO()
    w = csv.DictWriter(buf, fieldnames=CSV_COLUMNS, lineterminator="\n")
    w.writeheader()
    for r in all_records:
        w.writerow(row(r))
    for name, text in (
        ("bench.json", json.dumps(doc, ensure_ascii=False, indent=1) + "\n"),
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
