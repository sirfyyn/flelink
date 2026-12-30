"""Tests for bench_db.py: `python3 -m unittest server/bench/test_bench_db.py` (standard library only)."""
import json
import sys
import tempfile
import threading
import unittest
import urllib.error
import urllib.request
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import bench_db  # noqa: E402


def record(**over):
    r = {
        "schema": 1, "license": "CC0-1.0", "date": "2026-12-17", "flelink": "0.1.29",
        "hardware": {"os": "macos", "arch": "arm64", "cpu": "Apple M2", "cores": 8, "ram_gib": 8.0,
                     "gpus": [{"vendor": "apple", "name": "Apple M2", "vram_gib": None}], "hostname": "secret"},
        "engine": {"build": "b11540", "fle": False},
        "model": {"name": "Llama 3.2 1B", "file": "Llama-3.2-1B-Instruct-Q4_K_M.gguf", "main_type": "Q4_K",
                  "head_sha256": "ab" * 32},
        "results": {"prefill_tps": 800.0, "decode_tps": 77.6, "accept": None,
                    "knowledge": {"n": 48, "correct": 40}},
        "local": {"path": "/Users/max/x.gguf"},
    }
    r.update(over)
    return r


class Clean(unittest.TestCase):
    def test_unknown_fields_and_local_part_are_dropped(self):
        c = bench_db.clean(record())
        self.assertNotIn("local", c)
        self.assertNotIn("hostname", c["hardware"])
        self.assertEqual(c["results"]["decode_tps"], 77.6)

    def test_refusals(self):
        for bad in (
            record(schema=2),
            record(license="MIT"),
            record(results={"decode_tps": 0}),
            record(results={"decode_tps": 50, "knowledge": {"n": 10, "correct": 11}}),
            record(model={"name": "x"}),
            record(model={"name": "/home/max/m.gguf", "head_sha256": "ab" * 32}),
        ):
            with self.assertRaises(bench_db.Refused):
                bench_db.clean(bad)


    def test_nothing_unchecked_gets_in(self):
        def at(path, v):
            r = json.loads(json.dumps(record()))
            t = r
            for p in path[:-1]:
                t = t.setdefault(p, {})
            t[path[-1]] = v
            return r
        for path, v in (
            (["results", "decode_min_tps"], float("nan")), (["results", "decode_tps"], float("inf")),
            (["results", "decode_tps"], 10**400), (["results", "decode_tps"], True), (["results", "runs"], 2.5),
            (["hardware", "gpus"], 5), (["hardware", "gpus"], [7]), (["hardware", "gpus"], [{"name": 7}]),
            (["hardware", "gpus"], [{"name": "RTX 4090", "vram_gib": "24"}]), (["hardware"], []), (["results"], None),
            (["model", "name"], "me@example.org"), (["model", "name"], "x" * 10000), (["model", "name"], "a\nb"),
            (["model", "type_share"], {"Q4_K": "all"}), (["model", "sha256"], "nope"),
            (["settings", "args"], ["-md", "/data/me/m.gguf"]), (["settings", "args"], ["-md", "C:\\models\\m.gguf"]),
            (["settings", "args"], ["--api-key", "x"]), (["settings", "args"], "--jinja"), (["date"], "1999-01-01"),
            (["results", "knowledge"], {"n": 48, "correct": None}), (["results", "knowledge"], {"n": 48, "correct": 4, "ci95": 1}),
        ):
            with self.assertRaises(bench_db.Refused, msg=f"{path} {str(v)[:40]}"):
                bench_db.clean(at(path, v))
        for path, v in (
            (["hardware", "cpu"], "Intel(R) Core(TM) i7-9700K CPU @ 3.60GHz"), (["hardware", "gpus"], [{"name": "NVIDIA GeForce RTX 3060/PCIe/SSE2"}]),
            (["settings", "args"], ["--image-max-tokens", "1024", "-otd", "^output\\.weight$=CPU", "-t", "{physical_cores}"]),
        ):
            bench_db.clean(at(path, v))
        c = bench_db.clean(at(["hardware", "gpus"], [{"name": "RTX 4090", "hostname": "my-pc"}]))
        self.assertEqual(c["hardware"]["gpus"], [{"name": "RTX 4090"}])
        self.assertNotIn("mail", bench_db.clean(at(["results", "knowledge"], {"n": 4, "correct": 4, "mail": "x"}))["results"]["knowledge"])


class Publish(unittest.TestCase):
    def test_one_bad_file_does_not_stop_the_others(self):
        with tempfile.TemporaryDirectory() as d:
            records = Path(d) / "records"
            records.mkdir()
            good = dict(bench_db.clean(record()), id="20261217-00000001", received="2026-12-17")
            good["model"]["name"] = "=1+1"
            (records / "20261217-00000001.json").write_text(json.dumps(good))
            (records / "20261217-00000002.json").write_text(json.dumps(good).replace("77.6", "NaN"))
            (records / "20261217-00000003.json").write_text(json.dumps(dict(good, hardware={"gpus": 5})))
            (records / "20261217-00000004.json").write_text("[1]")
            out = Path(d) / "public"
            bench_db.publish(type("A", (), {"dir": d, "out": str(out)}))
            doc = json.loads((out / "bench.json").read_text())
            self.assertEqual([r["id"] for r in doc["records"]], ["20261217-00000001"])
            self.assertIn("'=1+1", (out / "bench.csv").read_text())


class Roundtrip(unittest.TestCase):
    def test_receive_then_publish(self):
        with tempfile.TemporaryDirectory() as d:
            inbox = Path(d) / "inbox"
            inbox.mkdir()
            bench_db.Handler.inbox = inbox
            srv = bench_db.ThreadingHTTPServer(("127.0.0.1", 0), bench_db.Handler)
            threading.Thread(target=srv.serve_forever, daemon=True).start()
            url = f"http://127.0.0.1:{srv.server_address[1]}/api/bench"

            def post(body):
                req = urllib.request.Request(url, data=json.dumps(body).encode(), method="POST",
                                             headers={"Content-Type": "application/json"})
                try:
                    with urllib.request.urlopen(req) as r:
                        return r.status, json.loads(r.read())
                except urllib.error.HTTPError as e:
                    return e.code, json.loads(e.read())

            code, body = post(record())
            self.assertEqual(code, 201, body)
            self.assertRegex(body["id"], r"^\d{8}-[0-9a-f]{8}$")
            self.assertEqual(post(record(schema=9))[0], 422)
            srv.shutdown()

            out = Path(d) / "public"
            ns = type("A", (), {"dir": d, "out": str(out)})
            bench_db.publish(ns)
            doc = json.loads((out / "bench.json").read_text())
            self.assertEqual(doc["count"], 1)
            self.assertEqual(doc["license"], "CC0-1.0")
            csv_text = (out / "bench.csv").read_text()
            self.assertIn("Llama 3.2 1B", csv_text)
            self.assertNotIn("/Users/", csv_text + json.dumps(doc))
            self.assertEqual(list(inbox.glob("*.json")), [])


if __name__ == "__main__":
    unittest.main()
