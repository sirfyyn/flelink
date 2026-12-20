#!/bin/sh
# Daily: the published records from flelink.run to the Hugging Face dataset sirfyyn/flelink-quant-db, only when they changed.
# Runs where a Hugging Face login with write access exists (Titan, user timer quant-db-hf.timer); HF_CLI names the hf program.
set -eu
dir="${QUANT_DB_DIR:-/mnt/perf/quant-db-hf}"
hf="${HF_CLI:-$dir/venv/bin/hf}"
data="$dir/data"
mkdir -p "$data"
curl -fsS https://flelink.run/data/bench.csv -o "$data/bench.csv.new"
curl -fsS https://flelink.run/data/bench.json -o "$data/bench.json.new"
if [ -f "$data/bench.csv" ] && cmp -s "$data/bench.csv.new" "$data/bench.csv"; then
  rm -f "$data/bench.csv.new" "$data/bench.json.new"
  echo "no new records"
  exit 0
fi
mv "$data/bench.csv.new" "$data/bench.csv"
mv "$data/bench.json.new" "$data/bench.json"
cp "$dir/README.md" "$data/README.md"
"$hf" upload sirfyyn/flelink-quant-db "$data" . --repo-type dataset --commit-message "daily update from flelink.run"
