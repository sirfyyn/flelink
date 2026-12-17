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
