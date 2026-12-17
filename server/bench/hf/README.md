---
license: cc0-1.0
pretty_name: FLE Link open quant database
tags:
- gguf
- quantization
- benchmark
- llama.cpp
- local-llm
size_categories:
- n<1K
configs:
- config_name: default
  data_files: bench.csv
---

# FLE Link open quant database

Which quant of which model runs how fast on which machine, and does it still know simple things? Every row was measured
with [`flelink bench`](https://flelink.run/quants/) on someone's own computer and shared on purpose
(`flelink bench MODEL --share` shows the whole record and asks first).

- `bench.csv`: one row per record (machine, engine build, model file and quant type, prefill and decode tokens per second,
  share of draft tokens accepted, memory, knowledge probe).
- `bench.json`: the full records.

Same workload everywhere: a prompt of about 1,300 tokens to read (prefill), an answer of 256 tokens to write (decode, median
of three runs after one warm-up, the engine's own timings), and 48 plain questions in English and German (knowledge). The
model is identified by its file name, its quant types and a SHA-256 of the file's first 8 MiB plus its size (`head_sha256`).

No paths, host names or accounts are in the data, and flelink.run keeps no IP address with a record. Updated daily from
[flelink.run/data](https://flelink.run/data/bench.json). Source of the receiver:
[sirfyyn/flelink, server/bench](https://github.com/sirfyyn/flelink/tree/main/server/bench).

License: CC0 1.0, public domain.
