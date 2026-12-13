# Recipes

A recipe is one TOML file that says which model to run, which engine it wants, how to start it and how to chat with it.
It is what you share when you found settings that work: `flelink run https://…/my.recipe.toml` reproduces them on
another machine. A recipe never runs code; it only names files to download and values for the engine.

## Where FLE Link finds them

Later places replace earlier ones with the same `id`:

1. built in (the catalog: `flelink recipes` lists them)
2. `<data>/recipes/*.toml` (your own)
3. `<data>/plugins/<plugin>/recipes/*.toml` (brought by a plugin)
4. a file or URL on the command line: `flelink run my.recipe.toml`, `flelink run https://…`

`<data>` is the FLE Link data folder (`flelink system` shows it).

## Format

```toml
id = "qwen38-fle-long"                # letters, digits, . _ - ; also the name for `flelink run`
title = "Qwen3.8-Flash-Next FLE, 64k context"
name = "Qwen3.8 long context"         # optional: the short name lists show; empty: the title
note = "For long documents on a 32 GB card."
license = "Apache-2.0"                # optional: the model's licence as its publisher names it; shown before the
                                      # download and at every start (empty: FLE Link points to the model page)

[model]
repo = "sirfyyn/Qwen3.8-Flash-Next-FLE-GGUF"       # Hugging Face owner/name
revision = "main"                                   # optional
files = [                                           # every part; the first is passed to the engine
  "IQ3_M/Qwen3.8-Flash-Next-FLE-IQ3_M-00001-of-00002.gguf",
  "IQ3_M/Qwen3.8-Flash-Next-FLE-IQ3_M-00002-of-00002.gguf",
]
size = 88872241728                                  # bytes of all files: the fit check runs before any download
expert_size = 0                                     # optional: bytes of the routed experts (`flelink inspect --json`,
                                                    # expert_bytes); without [requires] the fit check then knows the
                                                    # experts can stay in RAM ("fits with the experts in RAM")
kv_per_token = 0                                    # optional: KV cache bytes per token at f16 (kv_bytes_per_token_f16)
[model.sha256]                                      # optional, per file
"IQ3_M/Qwen3.8-Flash-Next-FLE-IQ3_M-00001-of-00002.gguf" = "…"

[model.save_as]                                     # optional: store a file under another name (same folder)
"Other-Name.gguf" = "Model-00003-of-00003.gguf"     # for a last part the publisher uploaded under its own name

[draft]                                # optional: a draft model for speculative decoding, downloaded with the model
repo = "owner/drafter-GGUF"            # empty: the model's repo
file = "drafter.gguf"
sha256 = "…"                           # optional
size = 5216519072                      # optional, shown before the download

[mmproj]                               # optional: the vision encoder for image input, downloaded with the model
repo = "owner/model-GGUF"              # same fields as [draft]; empty repo: the model's repo
file = "mmproj-BF16.gguf"
sha256 = "…"
size = 931146400

[[extra]]                              # optional, repeatable: further files the engine needs (a separate n-gram/PLE
key = "ple"                            # table, a draft vocabulary); downloaded with the model into its folder (another
file = "Model-PLE-BF16.gguf"           # repo: its own folder), any file type. The path is {extra:<key>} in run.args
repo = ""                              # and run.env: args = ["--ple", "{extra:ple}"].
sha256 = "…"                           # optional; a key no [[extra]] names is refused when the recipe loads
size = 40960920384                     # optional, counted in the fit check

[engine]
prefer = ["fle"]       # engine ids in order; empty: the best for this machine
strict = true          # only these may run it (the model needs FLE's expert offloading)
min_version = "v1.2.3" # the oldest engine release the settings work with; the Studio refuses an older one with the reason
line = "moe"           # the FLE engine line: "moe" (v1.2.x) or "dense" (v1.3.0 and newer); missing: "moe"
max_version = "v1.2.9" # optional emergency brake: newer releases are neither installed nor started for this recipe

[run]
context = 65536                            # tokens; default: sized from free memory
min_context = 32768                        # optional: the least context the recipe's use needs; a start with less
                                           # (small card, automatic size) warns. Default 32768 (agent use)
args = ["--cache-reuse", "256"]            # appended after the automatic arguments; the last value of a flag wins
                                           # {draft}: path of the draft model; {mmproj}: path of the vision
                                           # encoder (["-mm", "{mmproj}"]); {physical_cores}: cores without SMT;
                                           # {physical_cores_up_to_8}: the same, at most 8
                                           # in args and env also {profile}: <models>/profiles/<id>.prof (a file the
                                           # engine keeps between starts), {hot_mlock_gb}: memory minus 60 GiB, at most 75
env = { FLE_MOE_CACHE_BIAS = "0.002" }     # overrides the automatic environment
unset_env = ["FLE_MOE_ADMIT_FREQ"]        # automatic values FLE Link would set that this recipe does not want
profile = "/data/profiles/measured.prof"   # a usage profile to start from (copied to {profile} the first time)
ready_log = "[fle-store] warm start"       # ready only once the engine log shows this line (after the health check)

[[run.variant]]        # optional, repeatable: start values for bigger GPUs; the largest vram_gib the GPU reaches wins
vram_gib = 30          # GiB of GPU memory from which this variant applies; every smaller card keeps [run] as it is
context = 65536        # replaces run.context
args = ["-ctk", "f16", "-ctv", "f16"]      # a flag run.args has gets this value, any other flag is added
env = { FLE_RS_VIEW = "1" }                # on top of run.env (the same names are allowed as there)
drop_env = ["LLAMA_ATTN_ROT_DISABLE"]      # names from run.env this variant does not set

[requires]             # what it was measured with; the fit check compares the machine with it (up to a fifth less: tight)
ram_gib = 100
vram_gib = 24
vram_is_minimum = true # optional: a card below vram_gib is too small, not tight

[chat]                 # defaults for the chat in the Studio
system = "You are a careful assistant."
thinking = false
tools = false
temperature = 0.6
top_p = 0.95
max_tokens = 8000      # answer length limit (0 = no limit)

[[measured]]           # optional, repeatable: a decode speed measured with this recipe, for a range of GPU memory
tok_s = 91.0           # tokens per second while answering
gpu_gib = 30           # from this much memory on the largest NVIDIA card (a 32 GB card reports about 31.8 GiB)
gpu_gib_max = 0        # optional: below this much (0: no upper bound); a 16 GB card is gpu_gib = 15, gpu_gib_max = 20
ram_gib = 120          # optional: at least this much RAM
on = "32 GB card, 128 GB RAM, agent tasks, temperature 1.0, engine v1.2.6, 8 Nov 2026"   # where and how, required
```

The Models page and the first run show the `[[measured]]` speed whose range holds the machine, with `on` as its source;
on another machine they name the card size it was measured on. Put only numbers in it that this recipe produced.

Built-in recipes with a draft model or engine flags of their own are TOML files in `crates/flelink-core/recipes/`
(`deepseek-v41-ista`: DeepSeek-V4.1-Flash with the hot experts locked in RAM; `deepseek-v41-ista-dspark`: the same model
with FLE's DSpark draft model, for the FLE engine v1.2.1). An engine that locks memory (`FLE_MOE_HOT_MLOCK_GB`) gets the
system's limit for locked memory; when that is too low, the engine log says how to allow it.

## Engine lines

The FLE engine has two lines that share no code, each on its own llama.cpp base:

| line | releases | what it has | for |
|---|---|---|---|
| `moe` | v1.2.x (v1.2.1 … v1.2.6, then v1.2.7 …) | expert cache, split hot/cold experts, `/fle/status` | mixture-of-experts models (Rin, DeepSeek-V4.1) |
| `dense` | v1.3.0 and newer (v1.3.x, v1.4 …) | DSpine, GDN replay, the fast sampler path | dense models (Kate, Katy) |

A release belongs to a line by its version number alone: before v1.3.0 it is `moe`, from v1.3.0 on `dense`. Tags and the
folders of installed engines (`<data>/engines/fle-cuda-v1.2.6`) carry the number, so FLE Link knows the line offline and
for every release, the ones before the split included. FLE Link then

- installs and updates an FLE engine for a recipe only within the recipe's line: the newest release of the line (from
  GitHub's release list, drafts and test builds such as `v1.3.0-rc1` left out), not simply the latest release;
- keeps both lines side by side, each release in its own folder, and starts for each recipe the newest build of its line
  (switching from Rin to Kate in the Studio switches the engine with it);
- offers an update notice per installed line (a moe build is offered the next moe release, never a dense one);
- refuses `min_version`/`max_version` outside the recipe's line when it reads the recipe (`line = "moe"` with
  `min_version = "v1.3.0"` would never start).

A recipe without `line` is `moe`, so recipes written before the split keep running as they did. A llama-server of your
own (Engine page, custom path) has no line and is not refused.

Checks when a recipe is read: the id and the repo are plain names, every file is a `.gguf` path inside the repo (no `..`,
no absolute path), environment names are letters, digits and `_`, the context is between 512 and 1,048,576, and unknown
keys are refused (a typo does not silently do nothing). A file that fails is skipped with the reason; `flelink recipes`
prints it.

## Models you already have

Before a recipe downloads a file, FLE Link looks for it on this machine: the models folder, the folders in
`FLE_MODEL_DIRS` (separated like PATH, e.g. `FLE_MODEL_DIRS=/mnt/models:/data/gguf`), the Hugging Face cache, LM Studio's
folders and Ollama's blobs. A file with the same name is taken when its SHA-256 matches (from the recipe, or in the Studio
from Hugging Face's file list); it is read once for that and remembered. Without a checksum the name (and the size, when
known) decides. The copy is linked into the models folder, never moved or changed.

## Commands

```bash
flelink recipes                 # every recipe, whether it fits this machine, where it comes from
flelink recipe ID               # print it as TOML (to share, or to save a changed copy in <data>/recipes)
flelink run ID                  # download what is missing, start, serve on /v1
flelink run my.recipe.toml      # the same from a file
flelink ask ID "question"       # one answer, then everything stops
```

## Plugins

A plugin is a folder in `<data>/plugins/<id>/` with recipes and, later, engine adapters and a Studio page. Plugins are
files, not code that runs inside FLE Link; see docs/ENGINE-ADAPTER.md for the adapter part.
