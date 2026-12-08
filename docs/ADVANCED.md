# Advanced

FLE Link's core is reading the machine, choosing and loading a model, the chat and the API. The features on this page
are still in the program but frozen: they get no new work, and some of them may be removed in a later release. The
[README](../README.md) covers everything else.

## Live preview in the chat

An HTML or SVG block in an answer gets a Preview button: the page runs right under the code, in a sandboxed frame from the
server (`POST /api/preview`, served like an MCP app at `/app-frame/<id>`), with its own opaque origin, no access to the
Studio or its API, scripts and styles only from the common CDNs, and no network requests of its own. "Open in a tab" shows it
full size.

## Tools through a hub, GitHub for the agent

Settings → **MCP hub**: the address of an MCP hub and its token. The chat and the agent then see the hub's few meta tools
(search a tool, call it) instead of every tool of every plugin, so adding many tools does not fill the model's context or
slow it down.

Settings → **GitHub**: a token (best a fine-grained one, only for the repos you choose, with Contents, Pull requests and
Issues read and write). FLE Link checks it with GitHub and keeps it in `<data>/secrets/github.json` (only you can read it;
the page never shows it again). The agent gets it as `GH_TOKEN` and as git's credential for github.com, so `git` and `gh`
work in your repos; requests to the hub carry it as `X-GitHub-Token` for the hub's GitHub plugin.

## More in the Studio

- **Tools**: MCP servers (stdio and Streamable HTTP, OAuth sign-in, MCP Apps) as chat tools, asked before each call unless
  trusted.
- **Experiments**: speed test, a tuner ("Best for my machine") that keeps a change only when it is faster with a 95 %
  interval that excludes zero, A/B/A comparisons with a drift check, KL divergence and a knowledge probe next to speed.
- **Forge**: build your own quant: hybrids from whole expert layers of other quants (exact choice for a size budget, memory
  preview), quantization with an importance matrix, expert pruning, KL-divergence check, a recipe file others can rebuild.
- **Agent**: [FLE Durable](https://github.com/sirfyyn/fle-durable) (not developed further) next to your model, an always-on
  local agent that works from events: [docs/AGENT.md](AGENT.md). `flelink code` works on the project in the current folder
  with it.
- **Accounts** (Settings): sign in to Hugging Face (gated models), GitHub (the agent's `git` and `gh`), Google and iCloud
  (calendars, read only, mirrored to the agent). Tokens stay on this computer in files only you can read.
- **Computer use**: off at every start. On the Agent page you allow the agent to see the screen and use mouse and
  keyboard for 30 minutes (macOS, Linux with X11 or Wayland).

## Recent requests

The Engine page lists the last answers through FLE Link from any program, the chat in the Studio as well as Claude Code,
Codex or an app: who asked (from the User-Agent), which API (OpenAI, Anthropic, Responses), prompt and output tokens, speed
and duration (`GET /api/live/requests`, the MCP tool `requests`). The OpenAI format brings the engine's own timings; for
the other two the speed is the output over the wall clock, marked with ~.

## A practical test you can compare

Tokens per second on a short paragraph say little about a real answer. `flelink bench --task pagoda` sends a real task
(a voxel pagoda in three.js, one HTML file) at temperature 0 without a thinking phase, to any OpenAI-compatible server: the
engine, the Studio's `/v1` (its token is taken from the running Studio), or another runtime.

```bash
flelink bench --task pagoda --url http://127.0.0.1:8080 --runs 3 --answers ./answers --output pagoda.json
```

Each run reports decode and prompt speed from the server's own timings, the answer's length and whether it is complete
(the HTML ends before the token limit of 8000). The result file names the machine (CPU, RAM, GPUs), the server build and
the model file, so two people can compare their files; `--answers` keeps each scene to open in a browser. Add `--share` to
post your result in [Benchmarks](https://github.com/sirfyyn/flelink/discussions/categories/benchmarks): it opens a
filled-in form in your browser, FLE Link uploads nothing, and you read the text before you post it.

## Demo mode: record the real Studio

For videos and demos the Studio can take its steps from outside, done the way a person would: `flelink studio --demo` (the
desktop app: `FLE_DEMO=1`), then

```bash
flelink demo record start pagoda.mp4 --window    # the system's screen recorder (wf-recorder, ffmpeg x11grab, screencapture)
flelink demo chat "Code a voxel pagoda in three.js" --max-tokens 8000 --temperature 0 --wait
flelink demo page /engine                        # the requests list with tokens and speed
flelink demo preview                             # Preview on the last answer with a web page
flelink demo record stop
```

The page types the message, sends it and shows the answer as it streams, with the live numbers. Without `--demo` the page
does not ask for steps at all. A step is one of a few fixed actions (`chat`, `page`, `preview`, `new`, `scroll`) with plain
values; nothing runs code.

## Layout

| Path | What |
|---|---|
| `crates/flelink-core` | machine inspection, GGUF reading, launch plan, engine install, downloads, supervisor, orphaned-engine cleanup, the settings for coding agents (`connect.rs`) |
| `crates/flelink-api` | the `/api` the Studio talks to, and the `/v1` proxy. `server.rs` has the guard, the routes and the page; next to it `server/agent_routes.rs` (the agent, the calendar mirror), `server/forge_routes.rs`, `server/update_routes.rs` and `server/proxy.rs` (`/v1` and forwarding to another host) |
| `crates/flelink` | the program: CLI, terminal interface, `studio`, the MCP server (`mcp.rs`) |
| `web/studio` | the Studio page (embedded into the binary) |
| `web/plugins` | the built-in pages: Agent, Forge, Updates, Remote access |
| `crates/flelink-core/recipes` | built-in recipes that need more than the catalog (a draft model, engine flags, further files) |
| `app/` | the desktop app (Tauri 2) |
| `site/` | flelink.run |
| `tests/fulltest` | the fault test suite |
| `STUDIO_PIN`, `ENGINE_PIN` | commits of the Python specifications the comparison tests run against |
| `DEVIATIONS.md` | where this program deliberately differs from the Python original, and why |

## Develop

```bash
cargo build --release -p flelink
FLE_STUDIO_SRC=…/fle-studio/src FLE_ENGINE_SRC=…/FastLocalExperts FLE_STUDIO_PYTHON=python3.13 cargo test --all
```

Without the two source folders the comparison tests skip themselves. See [CONTRIBUTING.md](../CONTRIBUTING.md).
