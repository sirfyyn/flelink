<p align="center">
  <img src="site/logo.svg" alt="FLE Link" width="96">
</p>

<h1 align="center">FLE Link</h1>

<p align="center"><b>Run the best open model for your GPU in one command.</b><br>
Qwen 4 35B-A3B (Tess) at 239.5 tokens/s on one 32 GB GPU and 76.1 on a 16 GB one, with
<a href="https://github.com/sirfyyn/FastLocalExperts">FLE</a>, the engine behind FLE Link.</p>

<p align="center">
  <a href="https://flelink.run">flelink.run</a> ·
  <a href="#install">Install</a> ·
  <a href="#open-weights">Open Weights</a> ·
  <a href="#how-it-works">How it works</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

FLE Link reads your machine, installs the engine that fits, checks that a model fits before it downloads it, picks the
start settings from a measured recipe and serves an OpenAI- and Anthropic-compatible API, with a browser Studio and a
desktop app. Underneath runs [FLE](https://github.com/sirfyyn/FastLocalExperts), the upstream llama.cpp as fallback, or any
llama-server compatible build of your own.

```text
 your tools (chat page, editor, coding agent)  ──/v1──►  FLE Link  ──►  engine (FLE, llama.cpp, your build)
```

| | |
|---|---|
| **239.5 tok/s** | Tess (Qwen 4 35B-A3B) on one 32 GB GPU, `flelink run tess-35b-a3b`: +26 % over Qwen's own MTP head (agent tasks, temperature 1.0, paired runs, FLE v1.5.0) |
| **76.1 tok/s** | the same model on a 16 GB card with the routed experts in system memory, `flelink run tess-35b-a3b-24gb` |
| **66 s** | from nothing to the first answer on Linux with an NVIDIA card; 68 s on an 8 GB M2 MacBook, model download included |
| **50 tok/s** | DeepSeek V4.1 Flash (763B) on one 32 GB GPU with 128 GB RAM, `flelink run deepseek-v41-ista-dspark` |

**Best performance measured on Linux.** The speed figures in this README were measured on Linux; macOS and Windows run
the same recipes.

## Install

```bash
curl -fsSL https://flelink.run/install.sh | sh     # macOS, Linux
irm https://flelink.run/install.ps1 | iex          # Windows
```

If FLE Link saves you time, a ⭐ helps others find it. Questions and measurements from your machine are welcome in Issues.

One file. No Python, no git, no sudo. The program is checked against its SHA-256 and lands in your user folder.
On a machine with a screen the installer asks whether to add the desktop app (macOS: `~/Applications/FLE Link.app`, Linux:
an AppImage with a menu entry, Windows: its setup), checked against the release's `SHA256SUMS`; `--app` / `--no-app`
(Windows: `$env:FLE_APP = 'yes'`) answer without asking. The app is also on the [releases page](https://github.com/sirfyyn/flelink/releases). The apps carry no Apple or Microsoft developer signature (the release files themselves are signed with minisign): on macOS,
right-click the app and choose Open once; on Windows, choose More info, then Run anyway.

```bash
flelink                  # terminal interface; the first run sets everything up
flelink run MODEL        # serve a model on http://127.0.0.1:8080/v1 until Ctrl+C
flelink run ./file.gguf  # the same with a GGUF file you already have (parts and mmproj next to it come along)
flelink ask MODEL "…"    # one question, then everything is cleaned up
flelink studio           # browser interface on http://127.0.0.1:8642
flelink system           # what this machine can do, and which engine fits
flelink models           # known models and whether each fits, then what is on this computer and how big
flelink rm NAME          # delete a downloaded model (asks once)
flelink recipes          # every recipe (built in, yours, from plugins) and whether it fits; --for images|code|agent|…
flelink doctor MODEL     # check model, engine, memory, disk
flelink connect          # the settings for Claude Code, Codex, OpenCode, pi
flelink status           # what the running model is doing: speed, context, memory
flelink bench MODEL      # measure it here; --share offers the result to the open quant database (flelink.run/quants)
flelink tune MODEL       # find the fastest start settings here (nothing that changes answers), saved as MODEL-tuned
flelink service on       # start FLE Link at login, with the last model
flelink update           # install the newest FLE Link (checked against the signed release list)
flelink uninstall        # remove FLE Link again (--keep-models keeps the models)
flelink completions zsh  # tab completion for bash, zsh, fish, PowerShell
fle                      # short name, same program
```

### Docker

```bash
docker run -d --name flelink -p 127.0.0.1:8642:8642 -v flelink:/data ghcr.io/sirfyyn/flelink
docker logs flelink        # the access key: requests from outside the container need it
```

The Studio on port 8642, settings, engines and models in the volume `/data`. NVIDIA GPUs: add `--gpus all` (NVIDIA Container
Toolkit on the host; not tested yet). Built and smoke-tested with every release (`.github/workflows/docker.yml`).

## Open Weights

Our quants, each measured against the original, with a recipe that starts them as measured. All of them, with the numbers
per card: [flelink.run/models](https://flelink.run/models/).

| Model | Run it | Measured |
|---|---|---|
| [Tess - Qwen4 35B A3B - FLE](https://huggingface.co/sirfyyn/Tess-Qwen4-35B-A3B-FLE-GGUF) | `flelink run tess-35b-a3b` (32 GB), `flelink run tess-35b-a3b-24gb` (24 and 16 GB) | decode **239.5 / 244.0 / 76.1 tok/s** on 32 / 24 / 16 GB, +15 to +26 % over Qwen's own MTP head; with its full-precision n-gram table 10 to 16 % closer to the original than unsloth's quants of the same size on the card (on par with the same 4-bit table); vision on all sizes; abliterated; needs FLE v1.5.0 |
| [Kate - Qwen 27B - SpedUp - Abliterated](https://huggingface.co/sirfyyn/Kate-Qwen-27B-GGUF-SpedUp-Abliterated) | `flelink run kate-27b-dspine` | dense 27B, decode **174.0 tok/s** on one 32 GB card; all 66 layers on the card from 20 GB; abliterated |
| [Rin - Deepseek V4.1 Flash 1017](https://huggingface.co/sirfyyn/Rin-Deepseek-V4.1-Flash-1017-FLE-GGUF) | `flelink run rin-deepseek-v41-dspark` | 763B MoE, 2-bit, hot half on the GPU and cold half in RAM: 53.4 tok/s with 128 GB RAM; lossy, see the model card |
| [Qwen3.8-Flash-Next · FLE](https://huggingface.co/sirfyyn/Qwen3.8-Flash-Next-FLE-GGUF) | `flelink run fle-iq3-m` | 125B MoE, 88.9 GB: 91 tok/s (llama.cpp 36) |

DeepSeek V4.1 Flash with ISTA-DASLab's IQ2_XXS and our [DSpark draft](https://huggingface.co/sirfyyn/DeepSeek-V4.1-Flash-1017-DSpark-FLE-GGUF)
is built in as `deepseek-v41-ista-dspark` (about 50 tok/s). Qwen 4 35B-A3B entirely on a 16 GB card: ISTA-DASLab's 3-bit
GSQ-RCO quant as `qwen4-35b-a3b-ista` (123.5 tok/s on an RTX PRO 2000, drafting with the MTP layer in the file) and
UkisAI's Swift Qwen 4 in the same layout as `swift-qwen4-35b-a3b` (120.0 tok/s; in one run it thought about half as long). Small models such as Llama 3.2 1B run on any laptop and are in
the built-in catalog (`flelink models`); any other GGUF on Hugging Face can be searched, checked for fit and downloaded from
the Studio's Models page. All figures: best performance measured on Linux, on one RTX PRO 4500 (32 GB) or RTX PRO 2000
(16 GB) with 128 GB RAM.

## How it works

1. **It reads the machine:** CPU, memory, GPU, free disk, and which engine build fits.
2. **It checks fit before downloading:** no 80 GB download that ends in an out-of-memory error. Only what is really missing
   counts, and a recipe's measured requirements come before the rule of thumb. Downloads resume and are checked against SHA-256.
3. **It uses what you already have:** before a download it looks in the models folder, `FLE_MODEL_DIRS`, the Hugging Face
   cache, LM Studio and Ollama for the same file (checked by SHA-256 where known) and links it instead.
4. **It serves, and shows the command:** every start is a plain llama-server command you can copy and run without FLE Link.

The rules and numbers behind each step: [docs/HOW-IT-WORKS.md](docs/HOW-IT-WORKS.md). Everything lives in one data folder shared by the terminal, the Studio and the app. An engine left behind by a crash is
stopped before a second one loads.

## In the Studio

- **Chat** with live tokens per second, prompt speed and context fill.
- **Models**: what fits this machine, Hugging Face search, downloads.
- **Engine**: the plan with a note for every choice, the log in plain words, profiles, one sentence per start flag.
- **Expert cache**: hit rate over time and per layer, read from the FLE engine's log.
- **Updates** in one click or with `flelink update`: the release's checksum list is signed (minisign), and an update
  without a valid signature is refused. The desktop app replaces itself the same way (macOS, Linux AppImage).

More, frozen and possibly removed later (agent, forge, experiments, hub, demo mode): [docs/ADVANCED.md](docs/ADVANCED.md).

## Recipes

A recipe is one TOML file: model, engine, start values, chat defaults, and optionally a draft model, a vision encoder and
further files. A recipe sets only the engine's own switches, but it does choose the files and the engine arguments, so treat one from someone else like a program: `flelink run my.recipe.toml` shows what it sets and asks first. Keep the settings that work for you in `<data>/recipes/` and share the file to reproduce them elsewhere. Format and places: [docs/RECIPES.md](docs/RECIPES.md). Plugins add recipes and engines as files:
[docs/PLUGINS.md](docs/PLUGINS.md).

The FLE engine comes in two lines, `moe` (v1.2.x, for mixture-of-experts models such as Rin) and `dense` (v1.3.0 and
newer, for dense and hybrid models such as Kate and Tess). A recipe names its line (`[engine] line = "dense"`; missing: `moe`), and FLE Link
installs, updates and starts only engines of that line for it; both lines can be installed at once
([docs/RECIPES.md, Engine lines](docs/RECIPES.md#engine-lines)).

## Connect your coding agent

The engine answers the OpenAI API (Chat Completions and Responses) and the Anthropic API (Messages) on the same address, so
coding agents use the local model in the format they speak natively. `flelink connect` finds the running model and prints the
setting for each tool; the Engine page of the Studio shows the same with a copy button.

```sh
flelink connect            # Claude Code, Codex CLI, OpenCode, pi and the plain addresses
flelink connect claude     # one tool
```

For Claude Code it prints `ANTHROPIC_BASE_URL=http://127.0.0.1:8642` (the Studio and the app) or `:8080` (`flelink run`)
with the model name; Codex gets a provider with `wire_api = "responses"`, OpenCode and pi an OpenAI-compatible provider. No
key is checked on this machine.

`flelink mcp` lets the agent drive FLE Link itself (an MCP server on stdin/stdout): see what fits, download, load and stop
a model, read the engine log, change settings, test the model with one prompt. When no Studio or app runs, it starts one in
the background.

```sh
claude mcp add flelink -- flelink mcp          # Claude Code
```

Codex (`~/.codex/config.toml`): `[mcp_servers.flelink]` with `command = "flelink"` and `args = ["mcp"]`. OpenCode:
`"mcp": {"flelink": {"type": "local", "command": ["flelink", "mcp"]}}`. Tools: `status`, `system`, `recipes`,
`library`, `download`, `downloads`, `load`, `stop`, `requests`, `log`, `settings`, `connect`, `ask`.

## Host mode and remote access

```bash
flelink studio --host 0.0.0.0
```

Opens the Studio to your network: other machines sign in with an access key, over https with a certificate of its own whose
SHA-256 fingerprint is printed at start, together with the address to open. API clients send `Authorization: Bearer KEY`.
`--no-tls` serves plain http for a network you trust.

One FLE Link can also compute for another: the machine with the GPU shows a pairing code (Settings or `flelink pair-code`);
the client enters it and gets its own token, with rights per client and revocable any time. Hosts are reached by address
(pinned TLS) or through an SSH tunnel (keys only).

## Tested by breaking it

`tests/fulltest/fulltest.py` runs every command twice, once as intended and once with something broken on purpose: a download
killed halfway, no network, cut-off and random model files, the engine killed, the program killed, ports taken, wrong keys,
broken requests. It runs on macOS and Linux against a release build:

```bash
python3 tests/fulltest/fulltest.py --bin target/release/flelink --work /tmp/ft
```

The unit and end-to-end tests run on Linux, macOS and Windows for every pull request. Building and developing:
[docs/ADVANCED.md](docs/ADVANCED.md#develop).

## Licence

MIT. No account of ours and no tracking. FLE Link talks to the internet when you download (engine from GitHub, models
from Hugging Face), once a day for the update check (api.github.com; switchable in Settings), twice for an anonymous
count (its first start, and the first time a model answers), and for what you connect yourself: an account under Settings,
web search or a web MCP server. Each count is one request to flelink.run with the version, the operating system, the
processor family and whether the app or the terminal program started: no ID, no cookie, nothing about your questions, and
the server does not log the address. Each goes out once per data folder (marked in the files `first-start` and
`first-answer`) and never with `DO_NOT_TRACK=1` or `FLE_NO_COUNT=1`, in CI or from a
debug build ([count.rs](crates/flelink-core/src/count.rs)). [Privacy](https://flelink.run/privacy.html).
