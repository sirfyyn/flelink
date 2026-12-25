# Changelog

## Unreleased

## 0.1.31

- **FLE Link reports nothing on its own any more.** The two anonymous counts (first start, first answer) are gone from
  the program, with their code. What still goes out without a click: the update check on GitHub, the list of shared
  measurements from flelink.run and the comparison of downloaded models with Hugging Face, each at most once a day and
  all three off with one switch (Settings, Updates). They fetch something and carry nothing about you or your computer.
- A measurement leaves the computer only when you press Share or run `flelink bench --share`. Paths of your own folders
  are cut out of it before.

## 0.1.30 (2026-12-18)

- **`flelink tune MODEL`** (decision 2289): finds the fastest start settings for a model on this computer and touches
  only settings that do not change the answers (threads where a part runs on the CPU, flash attention, prompt batch).
  Each candidate runs against the best so far in four blocks (A-B-B-A); it is kept only when it writes at least 1 %
  faster or reads at least 5 % faster without writing slower, both clearly (95 % interval). The winner is saved as a
  recipe of its own, `<id>-tuned` in the data folder's `recipes`, so the built-in one stays; the Studio lists it under
  Recipes as yours.
- **The computer stays awake** while a model downloads or writes an answer (Studio, terminal, API): macOS `caffeinate`,
  Linux `systemd-inhibit`, Windows `SetThreadExecutionState`; the display may still turn off. A switch in Settings,
  or `FLE_KEEP_AWAKE=0`.
- **Notifications while FLE Link is in the background**: the model is ready (or did not start, or stopped), a download
  finished or failed, a long answer is written, a tool waits for an OK. FLE Link shows them through the system, so the
  browser asks for no permission; a switch in Settings turns them off. Only for the page on this computer.
- **Recipes by use**: recipes say what they are good for (`uses = [...]`: reads images, knows the most, answers quickly,
  does not refuse, code, agents); the Models page filters by it and `flelink recipes --for images` lists those.
- **`flelink models` shows what is on this computer** (size, room left, image parts and drafts, incomplete downloads)
  and **`flelink rm NAME`** deletes a downloaded model after one yes (`--yes` for scripts); a file added by path only
  leaves the list.
- **Newer files on Hugging Face**: for models downloaded from Hugging Face, FLE Link compares once a day (with the
  update check's switch) the file's SHA-256 with the repo's; a newer one shows as "Newer version on Hugging Face" with
  an Update button in the library and in `flelink models`.
- **Studio: ask another model the same question**: the button under an answer loads another model, which writes its
  answer as another version; versions by different models show side by side, and one click goes on with either. One
  model at a time, so it works on any computer.
- After the first answer the guide brought, it offers once to measure this computer for the open quant database.
- Fixed: deleting a model whose entry was a link (a recipe for a file found on the computer, `flelink run ./x.gguf`)
  deleted the file it pointed to, which emptied the download's own entry. Now only the link goes; the Studio deletes
  the entry that was clicked even when a link and its file share the id.

## 0.1.29 (2026-12-17)

- **Studio: Measure this machine** (Engine page, decision 2276): the same measurement as `flelink bench` on the model
  that runs, with tiles for writing, reading, knowledge and memory; the full record can be shown and shared with the
  open quant database by one button (CC0, nothing sent without the press).
- **Studio: drop a .gguf on the chat** to run it: the browser gives only the name and size, so FLE Link looks for that
  file in the model folders, Downloads, Desktop and Documents, adds it and starts it.
- **Models page: what others measured** with a recipe, on this GPU when someone has ("Measured by others on this GPU:
  75.1 tok/s (2)"). The published records are loaded once a day from flelink.run with the update check's switch.
- **`flelink bench A --compare B`**: A, B, B, A, each loaded on its own, speed only; prints the difference with a 95 %
  interval and says when it is not clearly different on this machine.
- Terminal interface: the step lines while a model starts are translated too, and numbers use the decimal comma in
  German, Spanish, French and Russian.

- **`flelink bench` and the open quant database** (decisions 1802 and 2270). `flelink bench MODEL` loads a model (a
  recipe, a `.gguf` file, a `.toml` or a URL; without one: what already serves here), reads a prompt of about 1,300
  tokens, writes 256 tokens three times after a warm-up, asks 48 plain questions (CC0), and prints reading and writing
  speed, drafts accepted, memory and the knowledge score; `--quick` skips the questions, `--json`/`--output` give the
  record. `--share` shows the complete record (machine, engine build, model file and quant types with a fingerprint of
  the header, results; no paths, no host name, no account), asks, and sends it to flelink.run only on a yes. The server
  keeps no IP address, publishes the records daily under CC0 at flelink.run/quants (page), flelink.run/data (CSV and
  JSON) and the Hugging Face dataset sirfyyn/flelink-quant-db. The receiver is in `server/bench/`.
- **`flelink run ./model.gguf`**: a GGUF file you already have runs like a recipe (also `ask`, `bench`, `recipe`): all
  parts of a split model and a vision encoder (`mmproj*.gguf`) next to it are linked into the models folder (never
  copied or moved), the engine that fits this machine is picked, and the fit check counts the real bytes.
- **Studio: the download from FLE Link's greeting showed nothing and the model never started.** The page asked for the
  download's progress only once it knew of a running download; now it fetches the list right after the click. Found by
  the first real run from a fresh data folder on a Mac (807.7 MB model, Metal engine: ready 90 s after the click, the
  kept question answered by itself). The download buttons hide while it runs.
- **The terminal interface speaks the Studio's eight languages** (English, German, Spanish, French, Japanese, Korean,
  Russian, Chinese): menus, help, the guide's greeting and answers, the chat's lines. The language comes from `FLE_LANG`,
  else `LC_ALL`/`LC_MESSAGES`/`LANG`, on Windows from the user's locale. Widths count screen cells, so Chinese,
  Japanese and Korean line up and wrap; texts are shared with the Studio where they are the same (`tui/i18n.rs`, table in
  `tui/i18n/words.rs`, a test checks every language has every text with the same placeholders). Step messages from the
  engine set-up and model notes stay English for now.
- A workflow `fresh machine` installs the latest release from flelink.run on fresh Linux, Windows and macOS runners and
  asks the smallest model one question, timed from the installer's first byte (every release, by hand).

- `flelink completions bash | head` no longer ends with a panic when the pipe closes early.

## 0.1.28 (2026-12-16)

- **Without a model, FLE Link speaks for itself** (decision 2239). The chat is never an empty form: FLE Link greets as
  a message that builds up like an answer, says what it sees on this computer (GPUs, RAM), recommends the model that
  fits with its measured speed, download size and time, and offers it as a button in the message. One can type right
  away: questions about the set-up (which model, how long, help, "yes, load it") are answered here, without a model;
  any other question is kept, and when the model runs FLE Link says it is ready and the model answers that question by
  itself. The download and the load into memory show as a live line under FLE Link's message, and a model downloaded
  from the greeting starts when the download is done. FLE Link's own lines are never sent to the model. Rule-based and
  local (web/studio/js/guide.js), in all eight languages.
  The terminal interface does the same on its Start screen: FLE Link's greeting above the list, a line one types
  into right away (letters go there; `/` searches and `?` helps on an empty line, arrows and Enter still choose), its
  answers above the list, and a kept question is the first message once the chat with the model opens (tui/guide.rs).

- **The Studio's normal view speaks plainly** (decision 2237). A recipe shows one plain sentence (`summary`, new field,
  in all eight languages) instead of its quant details, which stay in the expert view with the draft head. Under an
  answer the normal view shows speed and time; tokens, prompt speed, draft acceptance and first token are for experts.
  The Engine page's cockpit shows speed, context, GPUs and RAM in the normal view; prefill, draft, prompt cache, prompt
  time and checkpoints in the expert view. "Fits this machine" only appears in the expert view; tight and too big stay.
- **The real download size.** Download buttons and the first start showed the model alone (Tess: 24.6 GB); with draft
  head, image part and n-gram table it is 68.5 GB, as the terminal and flelink.run already said. The expert line keeps
  both numbers.
- **Swift and ISTA recipes** have short names ("Swift Qwen 4 35B (UkisAI, 3-bit)", "Qwen 4 35B, ISTA 3-bit") and their
  licence (Apache-2.0) instead of "see the model page".
- **Errors in the chat say what they mean.** "501 Not Implemented" became: this server cannot chat (an embedding or
  rerank server?), with the engine's own words below and a link to the Engine page; the same for no answer, loading,
  API key, context too long and other engine errors. The log's "nothing written yet" line is translated.
- **RAM in the cockpit:** llama-server's CPU device reports nothing used; the tile then shows the engine's share.

- **`flelink status`.** What the engine that serves here is doing, in one command: state, speed now and on average,
  context, memory, expert cache. On a terminal it opens FLE's own status screen when the engine brings one (FLE 2.0),
  otherwise FLE Link's Running screen for that server (quitting leaves it running). `--once` prints a text block and
  `--json` an object, for scripts and ssh. It finds the server the way `flelink` does; a Studio or the app is asked for
  its engine.
- **`flelink completions bash|zsh|fish|powershell|elvish`** prints the shell completion for `flelink` and `fle`.
- **`flelink uninstall`: the way back in one step.** It shows what FLE Link put on this computer and how big each part
  is (models, engines, chats and settings, the program and `fle`, the menu entry, the PATH line the installer wrote),
  asks once and removes it; engines still running are stopped and the start at login is turned off first.
  `--keep-models` keeps the models for a later install, `--yes` does not ask. Only FLE Link's own files are touched:
  the data folder only when it looks like one, a profile only the two lines the installer marked.
- **flelink.run knows your card before you scroll.** The page reads the GPU name the browser reports (WebGL, in your
  browser, sent nowhere), sets "What runs on your machine" to it and says it in one line under the install command: on
  your RTX 4080 (16 GB), this model, this fast. The card now also says what it costs: how many GB to download, about
  how long at 100 Mbit/s, and what stays on the disk (Tess: 27 GB model plus the 42 GB n-gram table). Phones, AMD, Intel
  and hidden names get no guess; the sentence keeps its default. `tests/site-guess.test.mjs` checks the guess against real
  renderer strings, and both site tests now run in CI.
- **Before a download, one line says what comes:** how many gigabytes in how many files and about how long that takes
  at 100 Mbit/s and at 1 Gbit/s, and that an interrupted download continues at the next start. With several files the
  bar counts them (`file 2/3`).
- **A missing system library is named before the engine starts.** On a fresh Ubuntu 24.04 or Debian 12 without a GPU
  (a container, a minimal server) the CPU engine needs `libgomp.so.1`, and the first start ended with "the engine
  stopped (exit status 127)". Now FLE Link checks the engine with `ldd` first and says which library is missing and the
  command that installs it (`sudo apt install libgomp1`, or dnf, pacman, zypper). The Studio's hint for that log line
  says the same.
- **Errors without a hint end with where help comes from** (`flelink doctor`, `flelink report --zip` and the issue
  page), and `flelink ask` closes with how to keep the model running for your own tools.
- **A second anonymous count: the first answer.** Until now FLE Link counted installs and could not tell whether anyone
  got as far as a working model. The first time a model answers in a data folder (terminal chat, `flelink ask`, the
  Studio or the app) it sends one request to `flelink.run/c/first-answer` with the same four values as the first-start
  count (version, OS, processor family, app or terminal), nothing about the question or the answer, once per data
  folder (file `first-answer`). `DO_NOT_TRACK=1` or `FLE_NO_COUNT=1` switch both off. Privacy pages, README and the
  Studio's settings text (8 languages) say so.

- **The Linux program starts on older distributions, and there is one for arm64.** 0.1.26 needed glibc 2.34 and stopped
  with "GLIBC_2.34 not found" on Ubuntu 20.04, Debian 11 and RHEL/Rocky 8. It is now built with zig against glibc 2.17
  (the release job refuses a build that asks for more), and the AppImage on Ubuntu 22.04. New:
  `flelink-aarch64-unknown-linux-gnu.tar.gz` for DGX Spark, Jetson and Raspberry Pi; `install.sh` and `flelink update`
  know it. An NVIDIA GPU on Linux arm64 gets llama.cpp's CUDA build instead of only Vulkan and the CPU (DEVIATIONS D20).

- **A CUDA engine started from the terminal uses the GPU on a machine without the CUDA toolkit.** FLE's packages and
  llama.cpp's do not carry the CUDA runtime (cudart and cuBLAS); the Studio fetched it, `flelink`, `flelink run` and
  `flelink ask` did not, so the engine skipped the GPU and computed on the CPU, without an error. Now a start puts
  llama.cpp's runtime package for the engine's CUDA version beside llama-server when neither the engine nor the system
  has it (about 450 MB, once), and says plainly if that fails. The terminal also takes the newest CUDA build the NVIDIA
  driver runs, as the Studio does, instead of always the newest.

- **Windows: no Visual C++ Redistributable needed.** `flelink.exe` needed `VCRUNTIME140.dll`, which a fresh Windows does
  not have; the C runtime is now inside the program.

- **Downloads work behind company proxies and virus scanners that inspect https.** They sign with a certificate of their
  own that only the operating system knows, and FLE Link trusted only its built-in list: engine and model downloads,
  update checks and the Hugging Face search failed with "invalid peer certificate: UnknownIssuer". Now the system's
  certificates count as well (Windows certificate store, macOS keychain, the Linux CA bundle, `SSL_CERT_FILE`).

- **The installers.** `install.sh` adds `~/.local/bin` to the profile of the shell in use (zsh, bash, fish, else
  `~/.profile`; `--no-modify-path` leaves it), because on macOS `flelink` was "command not found" right after the install.
  Both installers run the program once before they put it in place: one that cannot start says why and nothing is
  replaced. `install.ps1` downloads without the progress bar that made Windows PowerShell 5.1 many times slower, turns on
  TLS 1.2 for older Windows 10, makes `flelink` work in the same window, keeps the `%VARIABLES%` of the user PATH, renames
  a running `flelink.exe` aside instead of failing with "file in use", updates `fle.exe` with it (it stayed at the first
  version), installs on Windows 11 on ARM, and shows an error as one sentence. `install.sh --help` works through the
  pipe; Alpine/musl and Git Bash get a clear sentence; a missing libfuse2 for the AppImage is named with the command.

- **`flelink doctor` before the first start** says that no engine yet is normal and what installs one; `flelink --help`
  no longer says the data folder is called "FLE Studio".

- **The bridge to FLE 2.0.** When FLE 2.x is released (one package: the engine, FLE Link and the monitor, on the
  releases of sirfyyn/FastLocalExperts), FLE Link says so at its start: a line on the terminal's Start screen (`u` shows
  how to install it, `l` is "not now"), a card in the Studio's sidebar with the release notes, the command and a "Not
  now" button, and a paragraph under `flelink update`. Until such a release exists nothing is shown and nothing changes.
  FLE Link installs nothing of 2.0 by itself: it shows the command of the installer on flelink.run
  (`curl -fsSL https://flelink.run/install.sh | sh`, on Windows `irm https://flelink.run/install.ps1 | iex`) and the
  release page. Your models, chats and settings stay in the same data folder, and this version keeps working when you stay.
  "Not now" is remembered for that version (`flelink-fle2-later` in the data folder); a newer 2.x asks again. It is part
  of the daily update check (same switch in Settings, `FLE_NO_UPDATE` too): one more request to GitHub's release list of
  FastLocalExperts, with its own answer in `flelink-update-check.json`. A 2.x release is never taken for an engine build
  any more: engine installs (also without a recipe, which now takes the newest dense release instead of "the latest
  release"), engine updates and the choice among installed engines skip every release from 2.0 on. A request limit
  (HTTP 403/429) of GitHub is tried again after an hour; `flelink update` follows the Settings switch, `FLE_NO_UPDATE` and
  the once-a-day answer; two FLE Links running together no longer overwrite each other's answer in the file.

- **Lists judge by the card's total memory; only a start looks at what is free.** Wrong: after the MoE fit check (0.1.25)
  a model could read "fits" in one hour and "too big" in the next on the same machine, which looked like the check
  following the GPU memory other programs held at the moment. Now it is stated and tested: the fit of `flelink models`,
  `flelink recipes`, the Studio's cards and the start line goes by the total memory of the biggest visible card
  (`SysInfo::gpu_usable_bytes`, never the free part), so a busy card does not change a list. A start, which needs the
  memory now, adds a second line when other programs hold too much of the card: "Fits GPU 0 (24.0 GiB in all), but not
  right now: … It fits once 12.6 GiB more are free on GPU 0." What still moves a list: which cards `CUDA_VISIBLE_DEVICES`
  leaves (set it the same way in every shell) and the free disk space for a model not yet downloaded.

- **`CUDA_VISIBLE_DEVICES` counts.** The fit check, the engine choice and the start plan saw every NVIDIA card even when
  the variable hid them: with it empty, a start said "Fits whole on the GPU" and picked the CUDA engine for a run on the
  CPU. Now they see only the cards the variable leaves, by index or UUID ("" or "-1" hides all, as in CUDA). Without a
  GPU the start says "Fits in RAM … (no GPU here, so it runs on the CPU)". The live GPU panels still show every card.

## 0.1.26 (2026-12-13)

- **Qwen 4 entirely on a 16 GB card: 123.5 tok/s.** Two new recipes for 16 GB cards, both on engine v1.5.0:
  `qwen4-35b-a3b-ista` runs ISTA DASLab's 3-bit GSQ-RCO quant of Qwen4-35B-A3B (IQ3_XXS, 15.5 GB) with all 40 layers on
  the card and drafts with the MTP layer inside the model file (three tokens ahead, no separate draft model);
  `swift-qwen4-35b-a3b` runs UkisAI's Swift Qwen4-35B-A3B, retrained to think less, in the same layout. Measured on one
  16 GB RTX PRO 2000 on 12 agent tasks without thinking (temperature 1.0, four runs each, paired A-B-B-A): 123.5 tok/s
  decode for ISTA and 120.0 for Swift (−2.9 %, 95 % −12.2 to +4.9, within the noise); paired against Tess with its experts
  in RAM on the same card, ISTA made 124.6 against 76.1. With thinking on the same tasks Swift thought for a median of 396
  tokens against 822 (one run, one seed). Both use Tess' n-gram table and draft vocabulary, as they were measured, so the
  Qwen 4 recipes share one 41 GB download. The model, its 32k context and the draft head take about 15,600 of the card's
  16,311 MiB; a card that also drives a screen may need other GPU programs closed. The setup of
  [Newsticker #2](https://youtu.be/HCzIV8wGINM).
- **flelink.run:** the 16 GB page and the Qwen 4 page show both recipes with their measurements, the video and
  [the article](https://sirfyyn.de/en/blog/newsticker-2/). The Qwen 4 page's description said 241.9 tok/s for 32 GB,
  which nothing in the repo backs; it now says 239.5 like the page itself.

## 0.1.25 (2026-12-13)

- **Recipes with the new fields need this version.** Recipes are read strictly, so FLE Link 0.1.24 and older refuse a
  recipe file or URL that uses `license`, `run.min_context`, `model.expert_size` or `model.kv_per_token` ("not a valid
  recipe"). The built-in recipes are compiled into each version and are not affected; a shared recipe meant for older
  versions leaves the new fields out.

- **A mixture-of-experts model is not "too big" when its dense part fits the card.** The fit check went by file size
  alone (weights plus a quarter against the GPU memory), so a 35B-A3B model looked too big for a 16 GB card it runs on
  with its experts in RAM. Now it says one of three things, with the numbers: fits whole on the GPU, fits with the
  experts in RAM (dense part, KV cache for the context and buffers on the GPU, the experts in RAM), or does not fit
  (and how much each way would need). `flelink inspect` prints it for this machine (`--ctx` for another context), every
  start shows it for its context, and a recipe can give `model.expert_size` and `model.kv_per_token` so the check works
  before the download. A recipe's measured `[requires]` still decides over this estimate, a dense recipe keeps the old
  size rule, and a mixture-of-experts recipe that does not fit either way falls back to it (so nothing is judged
  harder than before). Only an NVIDIA card counts as memory of its own; an integrated GPU shares the RAM.

- **A warning when the context is too short for an agent.** A start that gets less context than its use needs said
  nothing; a coding agent then ran out of context after a few steps. Now the start says so, and so does
  `flelink connect` for the server it sets an agent up for. The floor is the recipe's new `run.min_context`, else
  32768 tokens (an agent's system prompt, tool definitions, the files it reads and the command output share the
  context; it is also the most the automatic plan gives). The DeepSeek and Rin recipes, measured with 16k, set 16384.

- **An engine on the network asks for a key.** An engine that listened beyond this machine (the engine host set to
  `0.0.0.0` in the Studio, `--host` in a recipe or an own command, or `LLAMA_ARG_HOST`) answered anyone on the
  network, with no key. Now FLE Link gives such a llama-server start an API key (`--api-key`, 32 hex digits) unless it
  names one itself (`--api-key`, `LLAMA_API_KEY`, `--api-key-file`, also from the environment FLE Link runs in). The
  key is made once and kept in the data folder (`engine-api-key`, readable by this user only), so clients set up once
  keep working after a restart. It stands on the Engine page, in the terminal's ready line, its live column and
  Ctrl+O, and `flelink connect` writes it into every setting; the start command in logs and on the Engine page shows
  `••••` instead. The Studio, the chat, the live numbers and `flelink connect` send it themselves, only to servers on
  this machine. A plugin's own program gets nothing added. An engine on 127.0.0.1, the default, is unchanged. Clients
  that reached such an engine without a key need the key now; to keep one open on purpose, give it an empty key
  (`--api-key ''`).

- **The licence of a model, before it is downloaded.** The licence stood, if at all, at the end of a recipe's note.
  Recipes have a `license` field now (Tess: Apache-2.0; Kate and Katy: Swift Open License v1.0; Llama 3.2: Llama 3.2
  Community License); `flelink recipes` lists it, every start says it before the download, a recipe from a URL or a
  file shows it before it asks, and `flelink inspect` reads it from the file's header (`general.license`). A recipe
  that names none points to its model page.

- **Which draft head runs, and how much of it is accepted.** Part of why a recipe is fast is its draft head (Tess' MTP
  head, Kate's DFlash model with n-gram lookup, Rin's DSpark model), and nothing said which one ran. Every start now
  names it with its file and how many tokens it drafts per step, and the terminal's live column labels its draft row
  with it ("MTP", "DFlash", "DSpark", "n-gram") and adds the share of drafted tokens the model accepted, from the
  engine's counters (`spec_decode_num_draft_tokens_total`, `spec_decode_num_accepted_tokens_total`); an engine that
  does not count them shows the row as before. The Studio's Models page shows the draft head and the licence on every
  recipe card, and the fit-with-experts-in-RAM line for a recipe that gives its expert bytes (`/api/recipes` has
  `license`, `drafter`, `fit_check` and `min_context`).

- **Recently used models first.** The Start screen of `flelink` lists the models you started there before (up to
  three, newest first) above the suggestion, each with the speed of your last reply measured on this computer and
  when you used it. Enter starts the first one again. The list is kept in `<data>/recent.json`.

- **`q` can leave the model running.** In `flelink`, `q` with a model of yours loaded now asks first. Enter keeps the
  model running in the background on its API, also after the terminal is closed; `s` stops it, as before. The next
  `flelink` opens that model first, and `q` then `s` (or Ctrl+E) stops it there. A terminal closed without `q` still
  stops the model. Linux and macOS; on Windows `q` stops the model as before.

- **Recipe notes in every Studio language.** The notes of the built-in recipes (Tess, Kate, Katy, Rin, DeepSeek V4.1
  Flash and the FLE showcase) were English in all seven languages; they are translated now. The models page also
  folds a long note after its first sentence instead of at the first colon, which cut "(lossless:" in half, as the
  terminal already did.

## 0.1.24 (2026-12-13)

- **Tess loads as Tess.** "Load" on Tess' main file (on the welcome page, in the model menu, in the library) started
  the bare GGUF without its draft head and n-gram table, and every recipe start remembers just that file as the last
  model. The main file of a recipe that brings files of its own now starts as that recipe. The library also listed
  Tess' draft head, vision projector and n-gram table as models of their own ("4 in your library"); they are side files
  now, and Tess has one entry.
- **Tess is called Tess.** The GGUF files say `general.name = "Hf"` (the folder a converter read from), and FLE Link
  showed "Hf" in the title, the model menu and the card at the bottom left. Placeholder names like that are skipped, and
  a recipe's main file is called by the recipe's short name ("Tess 35B-A3B (Qwen 4)"), in the terminal too.
- **Live speed while an answer is written, with a real engine.** FLE adds to its token counter only when an answer ends,
  so the terminal's live column showed 0 and the web page's Generation tile nothing until the answer was done. Both now
  take the speed from the busy slot while it writes (279 tok/s after one second with Llama 3.2 1B on FLE v1.5.1, where
  it showed nothing before), and the counters give the exact number once the answer is done. The terminal's live column
  also shows the context and the GPU memory with engines that do not report them (the dense line).

- **The time on a message and the notes under an answer follow your language.** "just now", "3 min ago" and notes like
  "Answered without tools" stayed English in every language, because the chat's messages are left out of the page's
  translation on purpose; they are translated where they are drawn now.
- **A new terminal, `flelink` without a command.** Four screens with the same keys everywhere: digits for the screens,
  `?` for help, `Esc` back, a footer that always says what works, and the mouse to select and scroll. **Start** shows
  what runs on this computer and the model suggested for it with the speed its recipe measured on a card like yours
  (the same rule as the web page: Tess on 32 GB, the smaller Tess on 24 and 16 GB, Kate on 12 GB, without an NVIDIA
  card the smallest model; nothing of 60 GB and more first), then the actions. **Models** is a table instead of long
  titles: download, GPU + RAM needed, whether it fits here and the measured speed. **Loading** lists all five steps from
  the start (engine, model, draft head, start, warm-up) and marks the one that runs with a bar, gigabytes, MB/s and the
  time left; `l` shows the engine log. **Running** keeps the chat on the left and a narrow live column on the right
  from the engine's `/metrics`: state, decode big with its history, tokens per draft step and per position, prefill,
  context, GPU memory and the API address. Pink now only marks what runs and the main choice, green only "fits" and
  "done". A model that already runs (found on Start, or `flelink --attach URL`) is only watched: quitting leaves it
  running. One this window started still stops when it quits; `Esc` from the chat goes back to Start without stopping
  it.

## 0.1.23 (2026-12-12)

- **You see how far a start is.** While FLE Link installs the engine for a first start, and while the model loads, the
  card at the bottom left shows what is happening, a bar, the percentage, megabytes done of the total and the speed
  ("Installing the engine · 60 % · 351 MB / 590 MB · 3.6 MB/s"). On a phone, where the sidebar is hidden, the same shows
  at the top of the page. Until now the first start of a 590 MB engine showed a toast for six seconds and the working
  logo, nothing else. Checked with a real engine on a 16 GB card.
- **Found with a real engine.** The expert cache page and ring now go by what the engine reports in `/metrics`, not by
  the start plan, which passes the expert cache flag to every model (a dense Llama 3.2 1B showed the page). In the normal
  view the chat sends no tools: their switch is hidden there, and a small model wrote a tool call the engine could not
  read.

- **Normal and Expert, one switch at the top of every page.** Normal shows what everyone needs. In the chat that is the
  message box with attach and thinking, and the live panel opens from its button. The Models page lists the recipes
  that fit, with the one for this computer first. The Engine page shows Start, the cockpit, the address for your tools
  and the log. Settings shows appearance, the models folder, chat and about. Expert shows everything: sampling and tools
  in the message box, the live panel always open beside the chat, recipes that do not fit with their repository and run
  command, the catalog quants, the Hugging Face search, the command preview, profiles, engines, servers that already
  run, requests, access, plugins and the frozen features. The choice stays in this browser; the Engine page's own
  Simple/Advanced switch is gone, and an "Advanced" choice there carries over as Expert. The tempo is no longer in the
  card at the bottom left, so the live panel and the cockpit no longer show two different numbers for the same moment.
  The sampling values appear only when you set your own. Settings is left-aligned like the other pages.

- **A shorter Engine page in Simple.** Simple now shows the status with Start, the cockpit, how to use the model from
  your tools once one runs, the model and context, and the log. The command preview, the FLE card (the cockpit's
  numbers again), the request table and the MCP entry for the agent moved to Advanced, where everything stays. The tool
  setup no longer comes before any model is loaded. Without a model, the page links to the Models page instead of an
  empty list. While attached to a server FLE Link did not start, the model form is hidden, because that server
  decides model and context.

- **Recipes say how fast they are on your card.** A recipe can carry short `name` for lists and `[[measured]]` speeds,
  each for a range of GPU memory with where and how it was measured (see [docs/RECIPES.md](docs/RECIPES.md)). The
  Models page and the first run show the speed whose range holds this machine ("239.5 tok/s · measured on a card this
  size", the source in the tooltip), on another machine the card size it was measured on. The built-in recipes carry
  the numbers flelink.run shows: Tess 239.5 tok/s on 32 GB, the smaller Tess 244.0 on 24 GB (simulated) and 76.1 on 16 GB,
  Kate 174.0 on 32 GB, Katy 104 from 20 GB, Rin 53.4 and DeepSeek V4.1 Flash with DSpark 49.9 on 32 GB with 128 GB RAM.
  Lists show "Tess 35B-A3B (Qwen 4)" instead of the repository name. A recipe file that uses the new fields is refused
  by FLE Link 0.1.22 and older (unknown fields), as `[[extra]]` was before 0.1.22.
- **The first run suggests the model made for your computer.** Until now it offered the smallest model that fits, so a
  32 GB card got Llama 3.2 1B. Now the first suggestion is the measured recipe with the highest GPU requirement that
  still fits (Tess on 32 GB, the smaller Tess on 24 and 16 GB, Kate on 12 GB; downloads of 60 GB and more never come
  first), with the small model beside it to try FLE Link quickly. Without an NVIDIA card it stays the small model. The
  Models page shows the same recipe first, marked "Recommended for this computer". Rule and test: `web/studio/js/pick.js`,
  `tests/pick.test.mjs`.
- **Quieter pages.** The expert cache page and its sidebar entry appear only while an engine with the FLE expert cache
  runs (elsewhere it showed four dashes and a developer note); the live panel shows one sentence instead of empty tiles
  until a model runs, and no empty expert cache ring for engines without one; the machine switch at the top of the
  sidebar appears only once another machine is paired. Pink is left for the main button and what is running: the
  toggles in the composer, the API box, the second chart colour and the model's name in the greeting are neutral now.
- **The suggestions speak your language.** Their second lines were English in every language, and a click sent the
  English text to the model; now they are translated and the prompt is the text on the button.
- **Phones.** The composer shows its chips as icons, so the send button stays on screen; the language and other
  choices in Settings wrap instead of running off the card; a model's name no longer breaks in the middle.

- **A cockpit at the top of the Engine page.** What the engine does now (waiting, reading the prompt, writing a reply,
  queued requests) and the context of the busy slot as one strip; decode speed large with its last minute and a half;
  tiles for prefill, the draft (tokens per step and the acceptance of every draft position), the prompt cache and the
  prompt time; one tile per GPU, RAM, KV cache and the expert cache. It is the same picture as the overview of
  `fle-status` in the terminal and reads the same numbers: `/api/live` now carries a `detail` object with the FLE
  counters that need their labels (draft positions, devices, expert cache) and the shown slot, taken from the `/metrics`
  and `/slots` answers the live sampler gets anyway, so the engine is not asked more often. Pink marks only what is
  running right now.
- **Frozen: the agent, tools, accounts and remote access move to Settings > Advanced.** They stay in the program and keep
  working, but get no new work and may be removed in a later release (the Studio says so). The sidebar now shows Chat,
  Models, Engine and Settings; the Agent page (FLE Durable) is opened from Settings > Advanced, as are the chat's
  tools and MCP servers, the MCP hub, the GitHub, iCloud and Google accounts and Remote access. `flelink code` and
  `flelink mcp` are no longer in the `flelink --help` overview (they still work). FLE Durable is no longer on the front page of flelink.run.
- **Smaller FLE Link: the Forge and the experiment tools are gone.** FLE Link is now the part everyone needs: pick a
  model (recipes, the Hugging Face search, the models you already have), install, start and stop, chat, and the API.
  Removed, not hidden: the **Forge** (hybrid quants, quantizing, expert pruning, KL checks, `/api/forge`), the **Lab**
  (speed test, tuner "Best for my machine", A/B/A comparisons, quality probes, `/api/bench`,
  `/api/tuning`, `/api/quality`), the start-plan chips above the command, the shareable result forms and
  the `flelink bench` command (use the server's own timings, see CONTRIBUTING.md). The live panel (speed, accepted
  drafts) and the expert-cache view stay: they show how the server is doing. Result folders an earlier version wrote (`bench/`, `tuning/`, `quality/`, `forge/` in the data folder, the Forge's output in `forge/` of the models folder)
  are no longer read and can be deleted by hand. Why: less to carry, build and break, a smaller binary and a faster
  start; the quants and measurements these tools made are done with our own tools now.

## 0.1.22 (2026-12-08)

- **Kate reads images.** A recipe can now bring the model's vision encoder (`[mmproj]`, same fields as `[draft]`, path
  `{mmproj}` in `run.args`, see [docs/RECIPES.md](docs/RECIPES.md)); it is downloaded and checked with the model.
  `kate-27b-dspine` uses it and starts with `-mm`: the encoder Kate's own production loads (931 MB, BF16). Measured on
  900 public image questions (450 MMMU validation, 450 ChartQA test, temperature 0): 85.8 % at reasoning effort low,
  87.0 % at medium.
  Below 20 GB of GPU memory the encoder runs on the CPU (`--no-mmproj-offload`), from 20 GB on the card: on a real 16 GB
  card (RTX PRO 2000, engine v1.4.1, code tasks, temperature 1.0, paired) the encoder on the card cost 26.9 % decode
  (32.9 → 24.1 tok/s), because the model has to leave layers in RAM for it; on the CPU it costs no decode speed, and an
  image takes about 0.6 s longer (4.3 instead of 3.7 s for a chart, including the prompt). With 20 GB simulated on a
  32 GB card the encoder on the card made no difference (160.0 against 159.9 tok/s).
- **Tess: Qwen4-35B-A3B for 32, 24 and 16 GB cards.** Two new recipes, both need engine v1.5.0 (Qwen4 support):
  `tess-35b-a3b` for 32 GB cards (239.5 tok/s decode on agent tasks on one RTX PRO 4500, +26.4 % over Qwen's own MTP
  head, 95 % +20.1 to +32.2) and `tess-35b-a3b-24gb` for 24 GB cards (244.0 tok/s with the memory limit of a 24 GB card
  simulated on the 32 GB card, +25.4 %) and 16 GB cards (76.1 tok/s on an RTX PRO 2000 with the routed experts in system
  memory, +15.4 %). Measured with temperature 1.0 on 24 agent tasks, paired runs. Tess is abliterated and brings its own
  MTP draft head; vision works on all sizes (87.6 % and 87.0 % on 900 MMMU/ChartQA questions).
- **Recipes can name further files (`[[extra]]`).** A model that needs more than its GGUF, a draft and a vision
  encoder, such as Qwen4's separate n-gram (PLE) table or a draft vocabulary, lists them with a key; FLE Link downloads and
  checks them with the model and fills `{extra:<key>}` in the start arguments and environment with their path. A key no
  `[[extra]]` names is refused when the recipe loads. See [docs/RECIPES.md](docs/RECIPES.md). Files already on the
  machine are found for them too, also when they are not GGUF (a vocabulary list), and the download line names the file
  instead of calling every file after the model a draft model (a vision encoder was shown as one too).

## 0.1.21 (2026-12-02)

- **Kate on a 32 GB card: 160.8 → 174.0 tok/s.** A recipe can now carry start values for bigger GPUs
  (`[[run.variant]]`, see [docs/RECIPES.md](docs/RECIPES.md)): from the GPU memory the variant names, its context, flag
  values and environment go over the base recipe, and every smaller card keeps the base as it was. `kate-27b-dspine` uses
  it from 30 GiB on: an f16 KV cache instead of q8_0, as Kate's own production runs, and a 64k context instead of 32k.
  Measured on one 32 GB RTX PRO 4500 with engine v1.4.1 on agent tasks (temperature 1.0, 23 tasks × 4 runs, paired):
  +8.2 % decode (95 % +0.1 to +20.3). A 160k context decodes exactly as fast, but 64k leaves room on a card that also
  drives a screen. Cards below 30 GiB start Kate as in 0.1.20. A variant's environment is checked like the recipe's own.

## 0.1.20 (2026-12-02)

- **Kate on FLE v1.4.1: 163.7 → 164.8 tok/s.** The recipe `kate-27b-dspine` needs engine v1.4.1 and turns on its new
  switch `FLE_RS_VIEW`: with one sequence (`--parallel 1`) the Gated DeltaNet layers read their convolution and recurrent
  state through a view instead of copying it, two kernels less per layer and step. Measured on one 32 GB RTX PRO 4500 on
  agent tasks (temperature 1.0, 23 tasks × 2 runs, paired, release packages v1.4.0 against v1.4.1): +0.7 % decode
  (95 % +0.6 to +0.8), draft acceptance and tokens per run unchanged, the answers are the same. It is the change Kate's own
  production has run since 2 December 2026 (+1.0 % there). FLE Link installs v1.4.1 when Kate starts.
- **One anonymous count per install.** The first time FLE Link starts with a data folder, it sends one request to
  flelink.run with the version, the operating system, the processor family and whether the app or the terminal
  program started; no ID, no cookie, and the server does not log the address. It goes out once per data folder (file
  `first-start`), never with `DO_NOT_TRACK=1` or `FLE_NO_COUNT=1`, never in CI and never from a debug build. Until
  now the only download numbers were GitHub's, and most of those are bots.

## 0.1.19 (2026-12-01)

- **Kate: 135.7 → 163.6 tok/s.** Two changes, measured on one 32 GB RTX PRO 4500 on agent tasks (temperature 1.0,
  23 tasks × 2 runs, paired):
  - **Probabilistic drafting.** The recipe `kate-27b-dspine` took the draft head's argmax, while Kate's own production
    samples the draft and lets Kate verify it by rejection sampling. With `--spec-draft-sampling probabilistic` Kate
    decodes 12.2 % faster (135.7 → 152.2 tok/s on engine v1.3.1; 95 % interval +4.7 to +21.9 %), and 15.4 % more draft
    tokens are accepted. Kate's answers follow the same distribution as before.
  - **FLE v1.4.0.** The recipe needs the dense line from v1.4.0, which moves onto upstream llama.cpp v1.1.0: 152.5 →
    163.6 tok/s with the same recipe (+7.2 %, release packages). FLE Link installs v1.4.0 when Kate starts. v1.4.0 has no
    `FLE_RS_WINDOW` and `FLE_GDN_REPLAY` any more (upstream rolls the recurrent state back itself), so the recipe no
    longer sets them.
- **FLE Durable 0.2.4.** The agent FLE Link installs answers with any model name again: in 0.2.3 every event and every
  message of your own was accepted and then ended without an answer unless the model happened to carry the runner's own
  lane names, which under FLE Link it never does. It now works with the context window of the loaded model instead of
  262,144 tokens, records a webhook's `from` as its sender, and brings the runner's work since 0.2.3 (the tools `grep`,
  `find` and `ls`, a todo list, background jobs, a checkpoint before every file change, a guard against tool loops).
  Tested from the Agent page with a 27B model, also on the data folder of a 0.2.3 install. Update it on the Agent page.

## 0.1.18 (2026-11-29)

- **`flelink run kate-27b-dspine` works.** The Kate recipe was in the source from 0.1.16 on, but not in the list of
  recipes built into the binary, so 0.1.16 and 0.1.17 answered "no recipe 'kate-27b-dspine'" and `flelink recipes` did
  not show it. It is built in now (Kate v2, FLE v1.3.1 dense line, as described for 0.1.17), and a test checks that
  every recipe file in the source ships in the binary.

## 0.1.17 (2026-11-28)

- **Kate v2.** The recipe `kate-27b-dspine` downloads `kate-27b-IQ4_XS-imat-R1-A-heal-A2.gguf`: the same quant, healed
  block by block against Kate's BF16 (same size, tensor types and speed; KL divergence on held-out text −4.0 %, better on
  5 of 8 kinds of text, worse on none, refusals unchanged). The v1 file stays on Hugging Face.
- **FLE v1.3.1 for Kate.** The recipe needs the dense line from v1.3.1 and turns on its prefix checkpoint
  (`FLE_CKPT_PRAEFIX`, `FLE_CACHE_LOAD_PIN`): an agent that compacts its history no longer recomputes the whole prompt in
  the first turn after a compaction. n-gram drafts are at most 15 tokens long instead of 32 (agent tasks +9.6 % with a
  cold table at temperature 0). FLE Link installs v1.3.1 when Kate starts.

## 0.1.16 (2026-11-16)

- **Kate.** New recipe `kate-27b-dspine`: Katy with the refusal direction removed (IQ4_XS, 15.48 GB) and the public
  DSpine b16 draft head, on the FLE dense line from v1.3.0. 152.6 tok/s on agent tasks on one 32 GB card, full speed from
  20 GB, smallest card 12 GB. It no longer refuses requests the original refused for safety reasons.
- **Each recipe knows its FLE engine line.** The FLE engine now has two lines without shared code: `moe` (v1.2.x: expert
  cache, split experts, `/fle/status`; Rin) and `dense` (v1.3.0 and newer: DSpine, GDN replay, the fast sampler path;
  Kate, Katy). A recipe says `[engine] line = "moe"` or `"dense"` (missing: `moe`, so every recipe so far stays as it
  was), and FLE Link installs, updates and starts an FLE engine for it only within that line: the newest release of the
  line from GitHub's release list (or, when the API refuses, the release feed), not simply the latest release. A release
  belongs to a line by its version number, so tags and installed folders carry it, offline too. Both lines can be
  installed side by side; `flelink run` and the Studio start the newest build of the recipe's line, a Studio recipe start
  without one installs it (Downloads) and starts once it is in. The update notice is per installed line. Optional
  `max_version` as an emergency brake. All built-in recipes (Rin, DeepSeek-V4.1, Katy) say `line = "moe"`.
  See docs/RECIPES.md, "Engine lines".

## 0.1.15 (2026-11-14)

Tried on a real Windows 11 computer on 14 November (screenshot, mouse, typing incl. umlauts, forced self-update):

- **Computer use on Windows.** Screen, mouse and keys straight through Windows itself (user32 and gdi32), nothing to
  install. The main screen in its real pixels; a window that runs as administrator takes no input from FLE Link. Off as
  everywhere else, allowed only on the Agent page for a limited time.
- **The desktop app updates itself on Windows.** It downloads the release's setup, checks it against the signed list, ends
  and lets the setup install over it (`/P /UPDATE /R`: progress only, then the new app starts). An app from the msi in a
  folder the user cannot write keeps the link to the release page.
- **Typing on Windows sends one key at a time.** Notepad dropped text after a few characters and repeated the last one; each
  key press now goes out on its own with a short pause.

## 0.1.14 (2026-11-12)

- **A server that already runs on this machine is found and connected.** FLE Link said "No model loaded" next to a
  llama-server that something else had started (a systemd service, a terminal). While it has no engine of its own it now
  looks for llama-server processes (and port 8080), asks them and connects when exactly one answers; several are offered
  on the engine card. Starting a model of your own takes the place of a server found this way, and a disconnect is kept
  until FLE Link starts again. `FLE_ATTACH_FOUND=0` turns it off.
- **A model on a paired machine is one click away.** While the page shows this computer and nothing runs here, the engine
  card names the paired machines that have a model running ("Titan · katy") with a button to switch.
- **The live panel stays when the agent answers.** In the chat, "Agent" showed no live data and no button for it: speed, accepted
  drafts, GPUs and memory were only part of "Direct to model". Both now show the same panel (`web/studio/js/live-panel.js`).

## 0.1.13 (2026-11-11)

- **No second agent.** An FLE Durable that an FLE Link left behind when it was killed is stopped before a new one
  starts; two agents on one queue would run events twice.
- **Events wait for the model** (FLE Durable 0.2.2): while no model is loaded, what the agenda, a webhook or another
  source hands the agent stays in the queue and goes on when a model runs again. Until now such an event was used up
  after three failed tries. The Agent page says so, and its "Waiting" card works again (it stayed empty since 0.1.8).
- **Agenda** (FLE Durable 0.2.3): two items planned in the same instant stay two items; one could be lost before.
  The agent's compaction limits follow the context window of its model.
- **Updates by themselves**, if you turn it on in Settings: only while nobody is served. No model is loaded, or it has
  been quiet for 15 minutes and "Load this model when FLE Link starts" brings the model back.
- **Terminal interface**: the model list is the first screen (m shows the machine), models already on this machine
  have rows of their own, Ctrl+E in the chat goes back to choose another model.
- `flelink --help` lists the commands by importance and says where things are.
- Engine log: the two lines a DFlash or DSpark draft causes during memory fitting ("failed to measure the memory of
  the extra model") are no longer shown as errors, with a note why.
- Attaching to another server is refused while a start waits for GPU memory; before, it took the start's place.
- The System page counts the machine's logical processors also when FLE Link is bound to some of them.
- The first run measured again (README): 13 to 15 s without the download instead of 22 s with 0.1.3.
- Inside: `server.rs` is split into `server/agent_routes.rs`, `forge_routes.rs`, `update_routes.rs` and `proxy.rs`; the
  comparison tests hold on a machine whose GPUs are busy and with Python 3.14.

## 0.1.12 (2026-11-10)

- **Every page in seven languages.** French, Spanish, Russian, Chinese, Japanese and Korean covered about a quarter of
  the texts (the first look); they now cover all pages, about 870 more texts each: settings, engine, agent, lab, expert
  cache, tuner, Forge, remote access, updates. German got the same for the lab pages and Forge. What stays English:
  names, key names and messages that go to the model.

## 0.1.11 (2026-11-10)

A critical pass over the app, the command line, the terminal interface and the agent.

- **The desktop app updates itself.** On macOS and for the Linux AppImage, "Update now" downloads the app of the new
  release, checks it against the signed checksum list, puts it in the place of the running one and starts it. Until now
  every update meant a new download by hand. An app from a package (deb, rpm) or the Windows setup still points to the
  release page. `FLE_UPDATE_FORCE=1` offers the newest release again although it is the running version, to try the whole
  way.
- **The MCP hub reaches the agent again** (FLE Durable 0.2.1): since 0.1.8 the hub from Settings only reached the chat.
  FLE Durable 0.2.1 also introduces itself to the model as the FLE Durable agent.
- **The agent follows the model.** FLE Durable reads the model's name and context window once, at its start. An agent
  that came up before the model (start at login, or the app opened without a model) kept a 4,096-token window and
  1,024-token answers until someone restarted it by hand. FLE Link now starts it again when a model is ready that is not
  the one it was started with.
- **The agent chat says when it cannot answer.** Without a loaded model the status said "Ready", a message got no
  answer, now or later, and nothing said why. The chat now shows that no model is loaded and does not send; a turn the
  model server refused shows its reason. Approvals can be decided in the chat (the buttons never appeared).
- **`flelink update`**: the newest version from the terminal, checked against the signed release list like the button in
  the Studio; `--check` only says whether there is one. A Studio that runs as a service on macOS or Linux can now update
  itself (it is replaced in place), and one started by hand in a desktop terminal is no longer taken for a service.
- An update stops the agent before FLE Link starts again; before, the old agent kept running next to the new one.
- **`flelink connect`** prints the address of the running Studio or app also while no model is loaded (it fell back to
  port 8642, which is wrong when the app had to take another port).
- **Terminal interface**: the About box says why a model does not fit (disk, memory or GPU, with the numbers) and shows the
  whole note; an error no longer stays when another row is chosen.
- `flelink system` also lists a llama-server found elsewhere on the machine (PATH, Homebrew), the one `doctor` uses.
- **German**: about 480 more texts and 100 patterns, so chat, models, engine, settings, remote access, the agent chat and the
  Agent page are in German throughout (Lab, expert cache, tuner and Forge are still mostly English).
  `ci/i18n_gaps.py` lists texts without a translation.
- The Agent page is in the main navigation, not under Lab.
- Settings → About shows FLE Link's version (it showed the page API version, 0.4.1, and an empty "Python" row); Remote
  access in the desktop app shows where it listens (it said ":0").
- Messages say "FLE Link" where they still said "FLE Studio".

## 0.1.10 (2026-11-10)

- **The desktop app starts once.** A second start brings the open window to the front; before, each start ran its own server and agent on the same data.
- **No Sign in button for a tool server that needs none.** A web MCP server that answers without a sign-in (the FYOS hub in the home network) showed one, and pressing it ended in an error.

## 0.1.9 (2026-11-10)

- **The desktop app opens sign-ins and links in your browser.** In 0.1.8 Connect for Google and Hugging Face, and every link to another site, did nothing in the app.
- **The app finds Node when started from the Finder or at login.** macOS gives such an app a short PATH; FLE Link now also looks in /opt/homebrew/bin, /usr/local/bin, nvm, Volta, fnm and asdf, and hands that Node to npm and the agent, so installing FLE Durable works.

## 0.1.8 (2026-11-10)

- **The agent is FLE Durable 0.2.0,** the full runner instead of the small core: browser and web tools, sub-agents, tickets, calendar and events of its own, computer use through FLE Link, and calendars mirrored from your accounts. FLE Link offers the update on the Agent page.
- **No engine left behind.** Stopping `flelink run` (Ctrl+C, SIGTERM) while the model loads or warms up now ends the engine too; a start right after a stop waits for port 8080 instead of moving to another one.
- **Accounts with a click.** Settings has Connect buttons for Hugging Face, GitHub and Google; pasting a token still works. With Google connected, your main calendar appears on the Agent page and for the agent, and a calendar that cannot be read says so. iCloud calendars come in the same way, with an app-specific password from Apple.
- **Computer use, when you allow it.** The agent can see your screen and use your mouse and keyboard while you allow it on the Agent page, for 30 minutes at a time. Off at every start of FLE Link; not on Windows yet.
- **Tickets, calendar and events on the Agent page.** What you and the agent keep track of, in one card: add and change tickets, plan and remove calendar entries, read what came in. An agent without them, or one reached with a limited token, simply does not show the card.
- **Always on.** `flelink service on`, or the switch on the Agent page: FLE Link starts at login with the last model and the agent, and comes back if it stops. No administrator rights; launchd on macOS, systemd for the user on Linux, a logon task on Windows.
- **`flelink bench --task` points to `--share`.** A run without it now ends with a one-line hint, and the README explains the option.
- **A start right after a stop waits for the GPU memory.** The Studio does so within 30 s of stopping an engine, `flelink run` for recipes with the RAM expert store: until the used memory stops falling, at most 15 s.
- **DeepSeek recipe notes** give the FLE v1.2.5 numbers and name the version the recipes need.
- **New recipe `katy-27b-dflash`** for a 12 to 32 GB GPU: a dense 27B model with the DFlash2 draft, partly on the CPU below 20 GB.
- **`flelink run` is easier to call.** A part of a recipe id is enough when only one recipe has it (`flelink run katy`), several matches are named, and without a model it lists the recipes.
- **A recipe that does not fit says why:** the error names the GPU memory too and what the recipe was measured with.
- **`flelink doctor` on an Apple Silicon Mac** names the Metal GPU instead of failing the NVIDIA check.
- **`flelink --help` is shorter:** `demo` and `fetch-sidecars` still work but are no longer listed.
- **Recipes from outside can no longer load code.** `run.env` takes only the engine's own switches (`FLE_`, `GGML_`, `LLAMA_`, two `CUDA_` names), and a recipe from a URL or a file shows what it sets and asks before it starts (`--yes` skips that).
- **The engine no longer changes under a recipe.** `flelink run` and `ask` stay on the installed FLE unless the recipe needs a newer one and say when a newer release is there.
- **Updates and FLE engines are checked against a signature.** Releases carry a signature made with a key that is not on GitHub; FLE Link refuses an update without one and an FLE engine newer than v1.2.6 (docs/RELEASING.md).
- **A coding agent no longer pays for a model stuck in a loop.** Through the Studio's `/v1` (OpenAI chat and Anthropic format), an answer that repeats itself is ended with the normal "cut short" reason, by the same rules as the chat page. Tool calls are not read. `FLE_NO_LOOP_GUARD=1` turns it off.
- **`flelink code`: a coding agent for the folder you are in.** It starts FLE Durable for this folder, with the running model or a recipe you name, and works in the terminal: the answer as it comes, the tools it uses, questions before steps that cannot be undone. `AGENTS.md` or `CLAUDE.md` become its instructions, each folder keeps its conversation, and `/direct` talks to the model itself. FLE Durable is fetched and set up when it is missing (or `flelink code --setup`); it needs git and Node 22.19+.
- **The agent is one click away.** The Agent page explains FLE Durable, installs it and starts it. While it answers, the chat is your agent, with a switch to talk to the model directly. It can also be a FLE Durable that runs elsewhere, by address and token.
- **Automatic settings no longer shift the expert choice:** `FLE_MOE_CACHE_BIAS` is gone from what `flelink run` sets by itself.

## 0.1.7 (2026-11-06)

- **A model with some parts already on the disk is no longer turned down for the disk space of all of them.** The fit check counted the whole
  model once as soon as one part was missing (a recipe gave only a total size), so `flelink run` of Rin said "does not fit this machine" with
  147 GiB free although only the 6 MB of part 1 were missing. Recipes can now list the bytes per file (`[model.sizes]`); then only the missing
  parts count. The Rin recipe has them.
- **The terminal interface lists the recipes too.** Besides the catalog models, the model list of `flelink` now shows the built-in recipes that
  are not in the catalog (DeepSeek V4.1 Flash with and without the draft model, Rin) with the same verdict (fits, tight, too big) and
  `[downloaded]` mark; the fit check runs before anything is downloaded, and the search row stays last.
- **The GPU is read only while a page is open.** An answer through the proxy (Claude Code, an agent, a script, `flelink bench`) used to wake the
  whole live sampler, including the `nvidia-smi` stream, which took about 16 % of a core with spikes to 67 % from a 16-thread engine: the same
  DeepSeek V4.1 Flash recipe measured 47.1 against 49.7 tokens per second directly (5 %, same answer, same accepted drafts). Now an answer only
  keeps the engine's `/metrics` and `/slots` going; the GPU stream starts when a Studio page asks for the live data and ends when it stops.
- **Rin, the 2-bit DeepSeek V4.1 Flash, is a recipe.** "Rin - Deepseek V4.1 Flash 1017 + DSpark" starts the split model (a hot half
  resident on the GPU, a cold half served from RAM) with FLE's DSpark draft: about 53 tokens per second on one 32 GB GPU with 120 GB
  RAM, measured with FLE v1.2.6. It needs FLE v1.2.6 or newer and sets no GPU cache budget, because the hot half is already on the
  card and a cache on top would run out of memory. Leave a few seconds between two starts: the GPU memory has to be free first. A recipe can now name a usage profile
  (`run.profile_file`) that is one of the model repo's files: it is fetched with the model and copied to the recipe's profile the
  first time, so Rin's store starts warm (without the profile Rin ran at 30.9 instead of 53 tokens per second).
- **A split model (Rin) keeps the RAM expert store.** The plan did not count the `_exps_hot` and `_exps_cold` tensors of the split
  layout as experts, took the model for small and pinned all of it in RAM (`--load-mode none`); the engine then logged "store off" and
  never reached its ready line. Both halves now count as experts.
- **FLE's own status is available at `GET /api/engine/fle-status`.** It passes through `/fle/status` (schema 1) of FLE v1.2.6 and
  newer: what the engine decided at start (usage profile, GPU cache, RAM store, warnings) and its live counters. Another engine, or an
  older FLE, answers `{"available": false}`. The engine page of the Studio shows it as a card "FLE engine": decode and prefill speed,
  draft acceptance, usage profile, GPU cache, RAM store, CUDA version and the engine's warnings; with another engine the card stays hidden.
- **A start that fails for lack of memory says so.** FLE v1.2.6 reports `ram_too_small` (how much the RAM expert store needs and how
  much this process may use); the engine log of a failed start now names both numbers and what to change.
- **The live sampler no longer slows the engine down.** Through FLE Link, FLE v1.2.5 decoded 35.6 tokens per second where the
  same engine started by hand did 37.6. The first answer through the proxy wakes the live sampler, and it started a new
  `nvidia-smi` process every two seconds; an engine that keeps all its CPU threads busy loses a core for a moment with every
  started process, and the other threads wait for it. Now one long-lived `nvidia-smi -l 3` serves the GPU readings (it ends when
  nobody watches), and while a response runs the engine is asked for `/metrics` every second tick and for `/slots` every sixth.
  With this change, three runs through FLE Link gave 37.2, 37.4 and 35.3 tokens per second (median 37.2); one run in three is
  still slow, the cause of that is being looked at.
- **The repeat check also catches a loop whose sentences differ only in their numbers.** The first measurement of ISTA IQ2_XXS
  found no exact loop in 23 runs, but one greedy answer thinking a Pagoda in three.js fell into "Need maybe add
  `rocks.push(createRockCluster(1, -21.0, 1, 0.00005));` etc." (48 of the last 50 sentences, only the numbers changing) and used
  all 16000 tokens. Chat now also turns every number into # and stops when one sentence shape fills at least 40 % of the recent
  sentences (14 times or more). In the answers that did not loop, the most frequent shape came 5 times in 44 at most.
  `tests/loop-guard.test.mjs` runs it on the real answer tails.
- **A failed start says why, with a number:** FLE v1.2.5 and later print `[fle-status-error]` with a code before they stop.
  FLE Link shows it in plain words, for example "The GPU cache budget is too large for this card and context: at most 14200 MiB
  fit" with the setting to change, instead of "The engine exited (code 1)".

## 0.1.6 (2026-11-04)

- **A model that repeats itself is stopped:** a 2-bit model sometimes writes the same passage over and over (reports of 100k
  tokens). Chat now notices it in the text as it arrives (a piece of 12 to 480 characters five times in a row, at least 400
  characters) and stops the answer with a note. It reads text only, so no engine setting changes and an answer that does
  not loop is never touched. Settings → Appearance → Repeat check turns it off (kept in this browser).
- **DeepSeek recipes for FLE v1.2.5** (the engine is out: 49.8 / 50.8 / 50.6 tok/s on three runs, the same text each time):
  a fixed GPU cache (no uploads while decoding), a read-only usage profile, so a start gives the same answer, and for the
  DSpark recipe five draft tokens, a 15.5 GB expert cache and `FLE_DRAFT_UBATCH=512`. The recipes ask for engine v1.2.5, which
  FLE Link installs by itself on the first start. The speed through FLE Link is measured next; until then the numbers on
  flelink.run stay those of v1.2.4.
- **Forge: optimize for my usage.** In Forge → Recipe (quantize), a card takes FLE's usage profile of a recipe, the GPU
  expert cache and the quant you run now, and plans the expert type per layer and role: layers the cache serves keep
  more bits, layers read on the CPU fewer, at the reference's error. It shows what each plan reads on the CPU per token
  next to the reference, takes the types into the recipe's rules, and copies the note a model card needs. The plan now
  compares every candidate by what it really reads (more bits in a hot layer make its slots bigger, so the cache holds
  fewer experts), so it is never slower than an even quant.
- **The app picks folders like any app:** "Add folder" on the first run and the models folder in Settings get a
  "Choose…" button that opens the system's folder picker (the app allows its page this one call and nothing else). In a
  browser the text field stays.
- **Clearer model cards:** a recipe that does not fit says why in numbers ("measured with 120 GB RAM and a 32 GB GPU;
  this computer has 8 GB RAM shared with the GPU"), a long note shows its first sentence and unfolds the rest, and a
  download that stops for lack of disk space offers a folder on another drive. The first-run headline is one sentence
  per language, so Japanese, Korean and Chinese keep their word order.
- **The Studio in eight languages:** English, German, French, Spanish, Chinese (simplified), Japanese, Korean and
  Russian, from the browser's language or Settings → Appearance → Language. The pages a beginner sees are translated (the
  first-run view, chat, models, engine, settings, hints; German also most advanced settings); chat messages, code, logs
  and model descriptions stay as they are, and a text without a translation stays English.
- **Fewer things that stop a first try:** the macOS app is signed ad hoc (Apple Silicon opens it instead of calling it
  damaged; the installer avoids every warning, flelink.run says what a browser download asks); loading shows the time
  left; the Thinking chip says "No thinking in this model" for models without one; on a small machine the fit rule keeps
  a quarter of the RAM for the system (8 GiB before), so a 1 GB model no longer shows "too big" on an 8 GB Mac
  (DEVIATIONS.md D13); the big FLE quants fold away where none fits; the first-run view shows the free space and the way
  to another folder; a CUDA driver error names the driver needed; an engine the system killed for lack of memory says so.
- **A first-run view with three ways to a model:** download one that fits this computer (the smallest fitting recipes,
  one click), use one already on it (FLE Link lists what it finds in the models folder, the Hugging Face cache, LM Studio
  and Ollama, each with a Use button), or connect to a server that already runs. "Add folder" names a folder of GGUF
  files; it is searched from then on, by the Studio and by recipes. Ollama's models are found by their names.
- **A simpler first look:** the sidebar shows Chat, Models, Engine and Settings; Experiments, Expert cache and the plugin
  pages (Agent, Forge) sit in "Lab", folded until opened. Without a model the chat hides its Thinking, Tools and Sampling
  chips and the Engine page its tuner. The live numbers explain themselves on hover (drafts accepted, expert cache hits,
  prompt reading, slots).
- **Share on GitHub:** `flelink bench --task pagoda --share` and the Forge's "Share on GitHub" open a discussion in
  sirfyyn/flelink (Benchmarks, Community quants) with the result filled in: the machine, the server build, every run, or
  the portable recipe with its check. You read it and post it with your own account; FLE Link uploads nothing. A post too
  long for a link goes to the clipboard.
- **Forge, quants cut to your own use (first part):** reads an FLE usage profile, rewrites it for a new quant, and
  plans the bits per layer and role from the profile and your GPU cache budget: layers whose experts the cache serves keep
  more bits, layers read on the CPU fewer, at the error of a reference quant. The plan already keeps a type per expert for
  the split expert tensors FLE plans next. The page and the build follow.
- **Clearer words:** `flelink bench --task` says "Nothing answers at …" when no server runs, `flelink ask` without a
  question says so before loading the model (and reads one from a pipe), `flelink recipes` keeps its columns with long
  ids, and the DeepSeek recipe's title and note name the RAM expert store and the FLE Link number on v1.2.4.

## 0.1.5 (2026-11-04)

- **DeepSeek recipes read prompts in windows of 8 tokens instead of 16:** with 16, FLE v1.2.4 sends each window down a
  per-expert CUDA path that computes a repeated null slot with a real expert's row, so prompts came out slightly wrong
  (nothing crashed; found in FLE's code review, fixed in FLE v1.2.5). With 8 every window stays on the path that computes
  correctly, at practically the same speed (59 tokens in 1.56 s instead of 1.45 s). Update to get it.
- **A recipe runs the engine as it would run by hand:** the Studio no longer adds the model's suggested sampling
  (`--temp`, `--top-p`, `--top-k`, `--min-p`, `--presence-penalty`) or a large prompt cache in RAM (`--cache-ram`) to a
  recipe's command, and a flag the recipe sets appears once. Those sampling flags were the server's defaults for every
  `/v1` request that set none, so a client got other answers through FLE Link than from the engine itself. The Studio's
  chat sends the model's suggested values with each request instead ("Model defaults").
- **A recipe start no longer waits for checksums:** copies of the model already on this machine that FLE Link has not
  read before are checked in the background (120 GB take over a minute), and the recipe starts once they match. Before,
  the Studio's request waited for the whole read (seen with IQ1_M on 4 Nov 2026).
- **A practical test you can compare:** `flelink bench --task pagoda` measures a real answer (a three.js scene, up to
  8000 tokens) at temperature 0 without thinking, through any `/v1`: decode and prompt speed, length, whether the answer is
  complete, and the machine and server build in the result file. `--answers DIR` keeps the scenes.

- **A recipe that needs a newer FLE updates the engine itself in the Studio too:** starting it installs the newer
  release (progress on the Engine page) and starts the recipe once it is in, like `flelink run`. Before, the Studio
  refused with "Update the engine on the Engine page".

## 0.1.4 (2026-11-03)

- **DeepSeek-V4.1 ISTA on FLE v1.2.4** (`min_version v1.2.4`, older engines are refused with the reason): the RAM
  expert store (90 GB), the CPU pool and the prefill windows, exact (no cache bias). FLE Link waits for the store's warm
  start before it says ready. Measured through FLE Link on one 32 GB GPU with 120 GB RAM: a 3100-token three.js answer at
  **31.6 tok/s**, its 59-token prompt in 2.5 s (16.4 s before the windows). FLE's release measures 33.3 tok/s on the same
  kind of answer (n=6).
- **Two more DeepSeek recipes:** `deepseek-v41-ista-dspark` with the DSpark drafter (lossless at temperature 0; 41.9
  tok/s in FLE's release, one run) and `deepseek-v41-ista-iq1m`, a smaller quant (faster, less exact; not yet measured on
  v1.2.4). The cache-bonus recipe is gone: the bonus slows the store down.
- **The Studio installs engines without GitHub's API too:** when the hourly API limit is used up, the Engine page reads
  the release page and its checksums, like the CLI (it stopped with "Could not reach GitHub: Forbidden").
- **The chat hides a stray `</think>`** at the start of an answer without thinking.
- **Demo mode** (`flelink studio --demo`, `FLE_DEMO=1` for the app): `flelink demo chat|page|preview|new|scroll|wait` drives
  the real Studio from outside, the way a person would, and `flelink demo record start|stop` records the screen with the
  system's recorder. For videos of the Studio without a browser automation.
- **Recipes can set the chat's answer length** (`[chat] max_tokens`), like temperature and thinking.
- **The checksum decides, not the name:** a file FLE Link has read once (or downloaded and verified) is found again by
  its SHA-256 under any name, so two recipes that share a part (the DeepSeek Engram file of IQ2_XXS and IQ1_M) keep one
  copy instead of downloading 110 GB twice.
- **Recipes for measured settings:** `[run] unset_env` drops automatic values FLE Link would set, `[run] profile` brings
  a usage profile so the first start is warm, and `[run] ready_log` makes FLE Link wait for a log line (an expert store
  that fills after the server is up) before it says ready. Found in a benchmark through FLE Link on 3 Nov 2026: without the
  profile FLE started cold, and "ready" came before the 90 GB expert store was filled.
- **Says what it does when something gets in the way:** a download that picks up an earlier one says "Resuming the
  download … already here", a checked file says so, and when port 8080 is taken the engine's new port is named
  (all three ran silently before; seen while recording the video on 3 Nov 2026).
- **A data folder of its own keeps its own settings:** with `FLE_HOME` set, the config is `<FLE_HOME>/config.toml`
  instead of `~/.config/fle/config.toml` (`--config` and `FLE_CONFIG` still win). A test home or a container no longer
  reads or changes the user's settings.

## 0.1.3 (2026-11-03)

- **Upstream llama.cpp installs without GitHub's API too:** its releases have no `SHA256SUMS`, so when the hourly API
  limit is used up FLE Link reads the files and their sha256 from the release page instead. Before, a first run on a
  shared address stopped with "GitHub answered 403" (seen on a fresh Mac, 3 Nov 2026).
- **Installers** take the newest tag from the `/releases/latest` redirect, the API only as a fallback.

## 0.1.2 (2026-11-03)

- **DeepSeek-V4.1 ISTA on FLE v1.2.3:** the cache bonus only after layer 14, the CPU side scheduled asynchronously, two
  requests at once again (v1.2.3 fixes the q8_0 abort; the one-slot workaround is gone). Recipes can name the oldest
  engine they work with (`min_version`); the Studio refuses an older one with the reason, `flelink run` updates it.
- **MCP hub:** one hub address in Settings gives the chat and the agent their tools through a few meta tools, so many
  tools do not slow the model down.
- **GitHub sign-in:** a token in Settings, checked with GitHub and kept private; the agent works in your repos with it
  (`git`, `gh`), and the hub's GitHub plugin gets it.
- **Measured:** DeepSeek-V4.1 ISTA through FLE Link on FLE v1.2.3: 29.1 tok/s for one request, two at once about 39
  tok/s together (one 32 GB GPU, 120 GB RAM).
- **Engines install without GitHub's API** when its hourly limit is used up (a shared address): the release page and its
  `SHA256SUMS` give the files and checksums.
- **An attached server that comes back** no longer stays "not answering" when no page is open.
- **The chat sees only the hub's meta tools**, not every plugin tool a hub may list (136 on the FYOS hub); Settings shows
  whether the hub answers.

## 0.1.1 (2026-11-02)

- **Agent:** a new built-in page runs [FLE Durable](https://github.com/sirfyyn/fle-durable) next to your model, an always-on local agent that works from events: an
  agenda you and the agent plan (once, daily, on certain days, every few minutes), webhooks (`POST /api/p/agent/events`),
  one durable queue, approvals for destructive steps. FLE Link starts and stops it, gives it the engine's model and window,
  and keeps its token to itself. Needs Node 22.19+ and FLE Durable ([docs/AGENT.md](docs/AGENT.md)).

- **Coding agents on the local model:** the engine answers the OpenAI API (Chat Completions and Responses) and the
  Anthropic API (Messages) on one address. `flelink connect [claude|codex|opencode|pi|api|mcp]` finds the running model
  and prints the setting for each tool; the Engine page shows the same with a copy button. The desktop app takes port
  8642 first, so the address stays the same.
- **MCP server:** `flelink mcp` lets an agent run FLE Link: what fits, download, load (installing the engine first on a
  fresh machine), stop, recent requests, engine log, settings, connect, one test prompt. It finds the Studio or the app
  through `<data>/studio.json` (mode 0600) and starts a Studio when none runs.
- **Live preview in the chat:** HTML and SVG blocks get a Preview button; the page runs under the code in a sandboxed
  frame without access to the Studio.
- **Recent requests** on the Engine page: every answer from any program (the chat, Claude Code, Codex, apps) with API,
  tokens, speed and duration; Anthropic and Responses traffic now counts in the live numbers too.
- **First start on a fresh machine:** Start in the Studio installs the engine that fits by itself, then starts.
- **Downloads pick themselves up again:** a broken or stalled connection (60 s without data) resumes where it stopped,
  up to five tries in a row without progress. Checking a model already on disk shows its progress.
- **Looks:** the logo works while the engine starts or answers, live numbers count up, pages fade in, buttons answer;
  the terminal shows a bar with speed and time left and colours (not with `NO_COLOR`); the full-screen terminal uses the
  brand colours and rounded frames; new macOS 26 icon and the cube logo everywhere.
- **Calmer Models page:** it no longer rebuilds every second (clicks could get lost) and shows its recipes on the first
  visit. Small models whose tool call the engine cannot read answer without tools from then on, without a failed try first.
- **`flelink run` stops politely:** SIGTERM, ten seconds, then SIGKILL.
- **Docker:** `ghcr.io/sirfyyn/flelink`, the Studio on port 8642 with the data in `/data`, built and tested with every
  release.
- **No foreign update notice:** in a data folder taken over from FLE Studio, FLE Link showed the Python Studio's own
  update answer ("FLE Link 0.4.0 is available"). It keeps its answer in its own file now (`flelink-update-check.json`).
- **The installers offer the desktop app:** on a machine with a screen `install.sh` and `install.ps1` ask whether to
  add the app too (`--app` / `--no-app`), checked against `SHA256SUMS`, which every release now carries for all its files.
- **DeepSeek-V4.1 with the hot experts in RAM:** recipe `deepseek-v41-ista` (decision 735: 22 GB expert cache, hot experts
  locked in RAM after a profile from the first run, large batches); needs the FLE engine after v1.2.1. 29.3 tok/s on one 32 GB
  GPU with 120 GB RAM on tasks the profile has not seen; one request at a time, since FLE v1.2.2 aborts when two share the
  q8_0 cache. Recipes can name a
  per-recipe profile file (`{profile}`) and a lock size from the memory (`{hot_mlock_gb}`); FLE Link raises the limit for
  locked memory before such an engine starts and says in the engine log when the system does not allow enough.

## 0.1.0 (2026-11-01)

First version of FLE Link: the layer between an inference engine and the tools that use it.

- **One file, one command.** `flelink` (short name `fle`) looks at the machine, installs the engine that fits (FLE or plain
  llama.cpp, checked against SHA-256), downloads a model that fits (resumable, checked), chooses the start settings and opens a
  chat. Commands: `system`, `doctor`, `plan`, `models`, `run`, `ask`, `serve`, `engines`, `inspect`, `verify`, `config`,
  `fetch-sidecars`, `report`, `bench`, `studio`.
- **Browser interface** (`flelink studio`): the FLE Studio 0.4.1 page under the FLE Link name, served by a Rust server that answers the same `/api` and
  `/v1` as the Python original (compared request by request in the tests; deliberate differences in `DEVIATIONS.md`).
- **Speed test in the browser** (Experiments): the three requests of FLE Studio against the running engine, stored with the
  exact command, compared with the last run of the same setting (median and 95 % interval, the same numbers as the Python
  Studio). **Tuner** ("Best for my machine" on the Engine page): tries threads, expert cache or `--n-cpu-moe`, batch and
  context one at a time, keeps only what is faster with a 95 % interval and saves the winner as a launch profile.
  **A/B/A comparison** of two settings with drift check. **Flag help:** every part of the start command explained in
  one sentence on the Engine page. **Expert cache view:** hit rate over time and per layer, fill, hot experts, read
  from the FLE engine's log. **Quality next to speed:** KL divergence of a quantization
  against its reference (with the engine's `llama-perplexity`; the reference run is kept and reused) and a knowledge probe
  (48 own questions in English and German, CC0; MKQA can be imported on request), also right after a speed test.
- **MCP servers as chat tools:** the `mcpServers` JSON in Settings, stdio programs and Streamable HTTP servers; their tools
  appear as `server__tool`, ask before each call unless the server is trusted, and the last tool list is remembered so the
  prompt stays the same while a server starts. Servers of the older HTTP+SSE revision are found by themselves. **Sign
  in** to remote servers that want it (OAuth with PKCE, discovery and client registration; tokens in `<data>/oauth/`, mode
  0600, refreshed by themselves). **MCP Apps:** a tool with a `ui://` view shows it in the chat, in a frame under the
  policy its resource asks for; the app may call only its own server's tools, with the same approval as the model.
- **Updates from inside:** once a day FLE Link asks GitHub for a newer release (and a newer FLE engine), shows the notes as
  plain text and, for the file the installer put in place, updates in one click: archive checked against the release's
  SHA-256, the new program beside the old one, the same arguments again. The app, a cargo install, a source build or a
  system folder get the command or page that fits. Turn it off in Settings.
- **Remote access:** one FLE Link computes for another. The host shows a pairing code (Settings or `flelink pair-code`,
  10 minutes, one use); the client proves it with an HMAC bound to the certificate it pinned and gets a token of its own.
  Rights per client (chat, look and measure; admin for changes, installs confirmed on the client), revoke any time. Hosts
  by address (pinned TLS) or SSH target (`ssh -N -L`, keys only, kept alive); everything under `/h/<host>/` is passed on,
  streams included; a mirrored host shows its chats offline.
- **Forge** (its own page, `/forge`): build your own quant with the FLE recipe. Hybrids that take whole expert layers
  from other quants of the same model (the layer choice for a size budget is computed exactly, with a memory preview for
  your RAM and GPU), quantization with `llama-quantize` and an importance matrix, expert pruning (REAP, with the FLE
  engine's `llama-fle-reap` or from the importance matrix), the KL-divergence check against the reference, and a recipe
  file that others can rebuild. Jobs run in the background, survive a restart and resume where they stopped; a finished
  model goes into the library with a start profile. The built files are byte for byte those of the FLE Studio Forge.
- **Desktop app** (Tauri 2, `app/`): the same server inside the app on a free loopback port; closing the window stops the
  server and the model. On Windows the engine ends with the app, also after a crash.
- **Host mode:** `flelink studio --host 0.0.0.0` for another machine to look at: access key, https with a certificate of its
  own (fingerprint printed), `--no-tls` for a trusted network.
- **Recipes with a draft model:** `[draft]` downloads a draft model with the model and puts its path where `run.args`
  says `{draft}`; `{physical_cores}` is the core count without SMT; `model.save_as` stores a part under the name the
  loader expects. Built in: `deepseek-v41-ista-dspark`, DeepSeek-V4.1-Flash (ISTA IQ2_XXS) with FLE's DSpark draft model
  and the measured start command (FLE engine v1.2.1 or newer).
- **Models already on the machine are used:** before a download, a recipe looks in the models folder, `FLE_MODEL_DIRS`, the
  Hugging Face cache, LM Studio and Ollama for the same file (name, and SHA-256 where known) and links it instead.
- **Engine adapters:** `fle`, `upstream` and `custom` (any llama-server-compatible binary) behind one interface.
- **One data folder** for the terminal, the Studio and the app (`FLE Link` in the user's app data, `flelink` on Linux). A model
  `flelink ask` downloaded shows up in the Studio, and an engine is installed once. Until that folder exists, an older `FLE
  Studio` or `FLE` folder is used as it is.
- **Engines left behind are cleaned up.** Each running engine has a note in `<data>/run/`; before an engine starts, one whose
  program died (`kill -9`, a crash) is stopped instead of loading the model a second time next to it.
- `doctor`, `plan`, `report`, `fetch-sidecars` and `serve` take catalog names (`flelink doctor llama-3.2-1b`) and find the engines
  FLE Link installed; without an NVIDIA GPU or with a plain llama.cpp, `auto` means plain llama.cpp settings, not a failure.
- The Studio asks once more without tools when a small model writes a tool call the engine cannot read, and says so under the
  answer.
- **Recipes and plugins:** a recipe (TOML) is a model with its engine, start settings and chat defaults (also started from the
  Studio's Models page), shared as a file or
  URL (`flelink recipes`, `flelink run my.recipe.toml`, docs/RECIPES.md). A plugin is a folder that brings engines (from a
  GitHub release, your own build or a program on the PATH, with its own start template if it does not speak like
  llama-server) and recipes (`flelink plugins`, docs/PLUGINS.md); it is data, not code. Recipes with a plugin engine start
  from the terminal and from the Studio.
- **The FLE engine updates itself:** once a day FLE Link asks for a newer FLE release and installs it next to the old one
  (`FLE_NO_UPDATE=1` turns it off). The newest installed build of an engine is the one that runs.
- **Any GGUF from Hugging Face:** search, open a repo, see per quant whether it fits this machine, download (resumable,
  checked against the repo's SHA-256).
- GPU `auto` takes the card with the most free memory and keeps a `CUDA_VISIBLE_DEVICES` it was started with (D12, D13).
- Not in this version: pairing and per-client rights, the client that passes everything through to a host, systemd service
  control, MCP, Forge, Tuner, updates. They answer `501` instead of a 404 that looks like a bug; the Studio hides
  Experiments and Expert cache until the server has them.
