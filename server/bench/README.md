# Open quant database: the server side

`flelink bench MODEL --share` sends one record to `https://flelink.run/api/bench` after the person has read it and said
yes. This folder is everything that runs on flelink.run for it, so anyone can check what happens to a record.

- `bench_db.py serve`: listens on 127.0.0.1:8737 behind nginx. Checks a record (schema, plausible numbers, a model
  fingerprint, no local paths), keeps only the known fields, stores it in `/var/lib/flelink-bench/inbox/`. It never reads
  the sender's address; nginx passes none and writes no log line for `/api/bench`.
- `bench_db.py publish`: once a day, moves the inbox into `records/` and writes `bench.json`, `bench.csv` and
  `latest.json` to `/var/www/flelink-data/`, served as `https://flelink.run/data/`. The page
  [flelink.run/quants](https://flelink.run/quants/) reads `bench.json`. The same files go to the Hugging Face dataset
  `sirfyyn/flelink-quant-db`.
- Records are public domain (CC0-1.0). To have one removed, write to the address in the site's imprint with its id.

Both run as the system user `flelink-bench` (owner of `/var/lib/flelink-bench` and `/var/www/flelink-data`). Units: `flelink-bench.service` (the receiver), `flelink-bench-publish.service` and `.timer` (daily, 04:10 UTC).
nginx: `nginx-snippet.conf` goes into the flelink.run server block.

Tests: `python3 server/bench/test_bench_db.py`.
