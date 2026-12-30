// "Does it fit?" on flelink.run: the rule FLE Link itself uses, ported line by line so the page and the program give the
// same verdict. Sources: crates/flelink-core/src/catalog.rs (fit_size, fit_fle), crates/flelink-core/src/recipe.rs
// (Recipe::fit, the measured `[requires]`) and, for any other GGUF, crates/flelink-api/src/catalog.rs (fit, the Studio's
// rule). tests/site-fit.test.mjs repeats the Rust tests against this file; when the rule
// changes in Rust, change it here and there. The disk is left out: the page cannot know it, the program checks it.
//
// Sizes are bytes, like in the catalog and the recipes. A machine is {vendor, gpu, ram}: `gpu` is the memory the GPU may
// use (on Apple Silicon two thirds of the unified memory, see system.rs), 0 without a GPU.
(function (root) {
  "use strict";
  const GIB = 2 ** 30;

  // Models the page offers: the built-in catalog and the built-in recipes (ids, sizes and requirements copied from them).
  // `fle`: needs the FLE engine, which has an NVIDIA CUDA build only (engines.rs: "fle-cuda").
  const MODELS = [
    { id: "llama-3.2-1b", title: "Llama 3.2 1B", what: "1B, a first try on any laptop", size: 807694464, fle: false },
    { id: "katy-27b-dflash", title: "Katy 27B + DFlash2", what: "dense 27B with a draft model", size: 15309039680, draft: 2056414112, fle: true, line01: true,
      requires: { ram_gib: 24, vram_gib: 12, vram_is_minimum: true } },
    { id: "kate-27b-dspine", title: "Kate 27B + DSpine", what: "Katy without the refusal direction, v2", size: 15475951648, draft: 1257892896, mmproj: 931146400, fle: true,
      requires: { ram_gib: 24, vram_gib: 12, vram_is_minimum: true } },
    // Muse Glimmer 1.5 (FLE 2.2.0): Meta's dense 30B, both files from unsloth's repository, text only (no projector).
    // `onRequest`: listed, but never the first suggestion here or on the card pages. The two Muse recipes say so themselves
    // (`on_request`). The recipe of the fast Tess file below does not; there the program puts the accurate file first because it
    // is bigger. It has the mark here so that no order of this list can change that.
    { id: "muse-glimmer-1.5-30b", title: "Muse Glimmer 1.5 30B", what: "Meta's dense 30B for programming and agents, text only", size: 15678766368, draft: 1883991360,
      fle: true, onRequest: true, requires: { ram_gib: 20, vram_gib: 23, vram_is_minimum: true } },
    { id: "muse-glimmer-1.5-30b-nvfp4", title: "Muse Glimmer 1.5 30B, fast prompts", what: "the same model in NVFP4, for long prompts on a Blackwell card, text only", size: 16358746144, draft: 1883991360,
      fle: true, onRequest: true, requires: { ram_gib: 20, vram_gib: 23, vram_is_minimum: true } },
    // Tess v2 (FLE 2.0, 20 Dec 2026): the recipes in the FLE v2.0.0 package (FastLocalExperts recipes/, the same ids as
    // Tess v1 had). `extra`: the n-gram (PLE) table, 40,960,920,384 bytes read from the disk, and the draft vocabulary.
    // `line01`: the models FLE 2.0 has no recipe for run through FLE Link 0.1.x, which the installer keeps as flelink-0.1.
    { id: "tess-35b-a3b", title: "Tess v2 35B-A3B (Qwen 4)", what: "Qwen 4 mixture of experts trained for agents, own draft head", size: 24640475328,
      draft: 2006806272, mmproj: 902822112, extra: 40961324978, fle: true, requires: { ram_gib: 32, vram_gib: 30, vram_is_minimum: true } },
    // the fast file (FLE 2.2.0): the experts in 4-bit NVFP4, its own draft head. `extra`: the same table and vocabulary plus the
    // window file with 4-bit matrices for decoding (660,618,912 bytes, on the card)
    { id: "tess-35b-a3b-32gb-fast", title: "Tess v2 35B-A3B (Qwen 4), fast", what: "the fast file: coarser, needs Linux and a Blackwell card with 32 GB", size: 22157578240,
      draft: 2006807872, mmproj: 902822112, extra: 41621943890, extraWhat: "for the n-gram table (on the disk, or in RAM when about 55 GB are free) and a small file with 4-bit matrices for decoding",
      fle: true, onRequest: true, requires: { ram_gib: 32, vram_gib: 30, vram_is_minimum: true } },
    { id: "tess-35b-a3b-24gb", title: "Tess v2 35B-A3B (Qwen 4), 24 GB", what: "the smaller quant, everything on the card",
      size: 20461275328, draft: 2006806272, mmproj: 902822112, extra: 40961324978, fle: true, requires: { ram_gib: 32, vram_gib: 23 } },
    { id: "tess-35b-a3b-16gb", title: "Tess v2 35B-A3B (Qwen 4), 16 GB", what: "3-bit, part of the experts in RAM, draft head in the file",
      size: 15537914112, mmproj: 902822112, extra: 40961324978, draftInFile: true, fle: true,
      requires: { ram_gib: 32, vram_gib: 16, vram_is_minimum: true } },
    // Qwen 4 ganz auf einer 16-GB-Karte (Newsticker #2, 12.12.2026): ISTAs GSQ-RCO IQ3_XXS und UkisAIs Swift in derselben
    // Dateiform, Rezepte qwen4-35b-a3b-ista und swift-qwen4-35b-a3b. Der Entwurfskopf (MTP) steckt in der Modelldatei
    // (`draftInFile`); `extra`: n-Gramm-Tabelle und Vokabelliste von Tess (40.960.920.384 + 404.594 Byte, von der Platte).
    { id: "qwen4-35b-a3b-ista", title: "Qwen 4 35B-A3B, ISTA 3-bit", what: "Qwen 4 entirely on a 16 GB card, draft head in the file",
      size: 15537914144, extra: 40961324978, extraWhat: "that stay on the disk (the n-gram table)", draftInFile: true, fle: true, line01: true,
      requires: { ram_gib: 16, vram_gib: 16, vram_is_minimum: true } },
    { id: "swift-qwen4-35b-a3b", title: "Swift Qwen 4 35B-A3B (UkisAI), 3-bit", what: "Qwen 4 retrained to think less, the same file layout",
      size: 15537914080, extra: 40961324978, extraWhat: "that stay on the disk (the n-gram table)", draftInFile: true, fle: true, line01: true,
      requires: { ram_gib: 16, vram_gib: 16, vram_is_minimum: true } },
    { id: "fle-iq3-m", title: "Qwen3.8-Flash-Next", what: "125B mixture of experts, 88.9 GB", size: 88872241728, fle: true, expertsInRam: true },
    { id: "deepseek-v41-ista-dspark", title: "DeepSeek V4.1 Flash + DSpark", what: "763B mixture of experts, 232 GiB", size: 248834257920, draft: 5216519072, fle: true, line01: true,
      requires: { ram_gib: 120, vram_gib: 32 } },
    { id: "rin-deepseek-v41-dspark", title: "Rin (DeepSeek V4.1 Flash, split)", what: "763B, hot half on the GPU", size: 237857494656, draft: 5216519072, fle: true, line01: true,
      requires: { ram_gib: 120, vram_gib: 32 } },
  ];

  // Speeds that were measured, and only on the machine they were measured on. `at(m)` says whether a machine is that one.
  // Sources are named so every number can be found: the recipe notes in crates/flelink-core/recipes, the catalog note,
  // the README, and the first-run recording on this page.
  const MEASURED = [
    { id: "llama-3.2-1b", tok: 91.0, at: (m) => m.vendor === "apple" && m.ram === 8 * GIB,
      note: "MacBook Air M2, 8 GB, llama.cpp b11540 (Metal): the first-run recording on the main page (3 Nov 2026)" },
    { id: "katy-27b-dflash", tok: 104, at: (m) => m.vendor === "nvidia" && m.gpu >= 20 * GIB,
      note: "from 20 GB up all 66 layers are on the card; one run, engine direct, context 32768, in a machine with 128 GB RAM" },
    { id: "katy-27b-dflash", tok: 19.4, at: (m) => m.vendor === "nvidia" && m.gpu === 16 * GIB,
      note: "16 GB card, 51 of 66 layers on it; one run, Ryzen 9 9950X3D with 128 GB RAM; a slower CPU will be slower" },
    { id: "katy-27b-dflash", tok: 11.2, at: (m) => m.vendor === "nvidia" && m.gpu === 12 * GIB,
      note: "12 GB, 33 of 66 layers; one run, memory limited on a larger card to simulate the size" },
    // 2 Dec 2026: the recipe of FLE Link 0.1.21 (variant from 30 GiB: KV f16, 64k context) on engine v1.4.1 (release package),
    // paired against the 0.1.20 recipe in the same run: 160.8 -> 174.0, 23 agent tasks x 4 runs (all with seed 42; 164.8 with
    // 0.1.20 and 2 runs; 163.6 through 0.1.19, 135.7 with 0.1.18 and engine v1.3.1). Not measured
    // again: 16 and 12 GB, an earlier measurement (FLE v1.3.0 source) with the memory limit simulated.
    { id: "kate-27b-dspine", tok: 174.0, at: (m) => m.vendor === "nvidia" && m.gpu >= 32 * GIB,
      note: "on engine FLE v1.4.1 with the recipe of 2 Dec 2026 (KV f16, 64k context), a 32 GB card and 128 GB RAM: agent tasks, temperature 1.0, 23 tasks, 4 runs each" },
    { id: "kate-27b-dspine", tok: 37.3, at: (m) => m.vendor === "nvidia" && m.gpu === 16 * GIB,
      note: "16 GB, 55 of 66 layers on the card; an earlier measurement (FLE v1.3.0 source, Nov 2026), simulated on a 32 GB card in a Ryzen 9 9950X3D with 128 GB RAM; a slower CPU will be slower" },
    { id: "kate-27b-dspine", tok: 14.1, at: (m) => m.vendor === "nvidia" && m.gpu === 12 * GIB,
      note: "12 GB, 37 of 66 layers; an earlier measurement (FLE v1.3.0 source, Nov 2026), memory limited on a larger card to simulate the size" },
    // Muse Glimmer 1.5 on FLE 2.2.0 (README and release notes of v2.2.0, 26 Dec 2026).
    { id: "muse-glimmer-1.5-30b", tok: 126, at: (m) => m.vendor === "nvidia" && m.gpu >= 30 * GIB,
      note: "FLE 2.2.0 (pre-release build) on one 32 GB RTX PRO 4500 with 128 GB RAM, Linux, text only, thinking set to high: 24 agent tasks, temperature 1.0, 2 runs, 26 Dec 2026; prompts at 1,927 tok/s" },
    { id: "muse-glimmer-1.5-30b-nvfp4", tok: 123, at: (m) => m.vendor === "nvidia" && m.gpu >= 30 * GIB,
      note: "the same build, card and tasks, 26 Dec 2026; prompts at 3,180 tok/s" },
    // Tess v2 on FLE 2.2.0. 32 GB: the table of the release notes, one series on 28 Dec 2026 (24 agent tasks with 8k to 33k token
    // prompts, temperature 1.0, answers of up to 300 tokens, thinking on, two runs of 3 seeds) with llama.cpp and Basalt in the same
    // evening. 24 and 16 GB: another test (up to 600 tokens, thinking off), so do not compare them with the 32 GB numbers.
    // 16 GB: a real RTX PRO 2000, 16 tasks of up to 18k tokens, 27 Dec 2026. The fast file's number needs its n-gram table in RAM, so it is shown for 128 GB only.
    { id: "tess-35b-a3b", tok: 340, at: (m) => m.vendor === "nvidia" && m.gpu >= 30 * GIB,
      note: "FLE 2.2.0 through this recipe on one 32 GB RTX PRO 4500 with 128 GB RAM, Linux: 24 agent tasks, answers of up to 300 tokens, temperature 1.0, 2 runs of 3 seeds, 28 Dec 2026; llama.cpp b13753 with unsloth's UD-Q4_K_XL and its best of 14 settings 198 on the same card and tasks, the same evening" },
    { id: "tess-35b-a3b-32gb-fast", tok: 508, at: (m) => m.vendor === "nvidia" && m.gpu >= 30 * GIB && m.ram >= 120 * GIB,
      note: "the same card, tasks and evening, FLE 2.2.0, with the n-gram table in RAM (about 55 GB of free memory); coarser than the accurate file" },
    { id: "tess-35b-a3b-24gb", tok: 407, at: (m) => m.vendor === "nvidia" && m.gpu >= 23 * GIB && m.gpu < 30 * GIB,
      note: "24 GB simulated on a 32 GB card (RTX PRO 4500 limited to 24,564 MiB; we have no real 24 GB card), Linux, FLE 2.2.0, 26 Dec 2026; with another 1 GB taken for a desktop 372" },
    { id: "tess-35b-a3b-16gb", tok: 141, at: (m) => m.vendor === "nvidia" && m.gpu === 16 * GIB,
      note: "16 GB RTX PRO 2000 on PCIe x4 with 128 GB RAM, part of the experts in RAM, Linux: 16 agent tasks, answers of up to 600 tokens, thinking off, temperature 1.0, two runs of 3 seeds, FLE 2.2.0, 27 Dec 2026" },
    // Qwen 4 ganz auf 16 GB, recipe notes (qwen4-35b-a3b-ista, swift-qwen4-35b-a3b): FLE v1.5.0, 12 agent tasks without
    // thinking, temperature 1.0, 4 runs each, A-B-B-A ISTA against Swift on 12 Dec; ISTA 124.6 against Tess on 11 Dec.
    { id: "qwen4-35b-a3b-ista", tok: 123.5, at: (m) => m.vendor === "nvidia" && m.gpu === 16 * GIB,
      note: "16 GB RTX PRO 2000, all 40 layers and the draft head on the card, engine v1.5.0, Ryzen 9 9950X3D with 128 GB RAM: agent tasks without thinking, temperature 1.0, A → B → B → A against Swift, 12 Dec 2026; 124.6 paired against Tess on 11 Dec" },
    { id: "swift-qwen4-35b-a3b", tok: 120.0, at: (m) => m.vendor === "nvidia" && m.gpu === 16 * GIB,
      note: "the same card and settings, paired A → B → B → A against the ISTA quant (123.5): −2.9 %, within the noise (95 % −12.2 to +4.9), 12 Dec 2026" },
    { id: "fle-iq3-m", tok: 91, at: (m) => m.vendor === "nvidia" && m.gpu >= 32 * GIB && m.ram >= 120 * GIB,
      note: "32 GB card, 128 GB RAM, with the engine's MTP draft head started by hand; fle run starts it without the head so far" },
    { id: "fle-iq3-m", tok: 15, about: true, at: (m) => m.vendor === "nvidia" && m.gpu === 16 * GIB && m.ram === 64 * GIB,
      note: "16 GB card, 64 GB RAM (8 Nov 2026)" },
    { id: "deepseek-v41-ista-dspark", tok: 49.9, at: (m) => m.vendor === "nvidia" && m.gpu >= 32 * GIB && m.ram >= 120 * GIB,
      note: "32 GB card, 128 GB RAM (120 GB for the model, 8 GB left to the system), FLE v1.2.5 through FLE Link, median of three (5 Nov 2026); 37.2 without the draft" },
    { id: "rin-deepseek-v41-dspark", tok: 53.4, at: (m) => m.vendor === "nvidia" && m.gpu >= 32 * GIB && m.ram >= 120 * GIB,
      note: "32 GB card, 128 GB RAM, FLE v1.2.6; lossy, see the model card" },
  ];

  // catalog.rs fit_size: weights plus KV cache and compute buffers against what the GPU may use, or half the RAM.
  function fitSize(size, expertsInRam, m) {
    if (expertsInRam) return fitFle(size, m);
    const need = Math.floor(size * 1.25);
    const have = Math.max(m.gpu, Math.floor(m.ram / 2));
    if (need <= Math.floor((have * 8) / 10)) return "fits";
    if (need <= have) return "tight";
    return "too big";
  }

  // catalog.rs fit_fle: FLE pins about 0.55 of the file in RAM; the card holds the dense part and the KV cache first.
  function fitFle(size, m) {
    const pinned = Math.floor(size / 100) * 55;
    if (m.gpu > 0 && m.gpu < 10 * GIB) return "too big";
    if (m.ram >= pinned + 16 * GIB && m.gpu >= 16 * GIB) return "fits";
    if (m.ram >= pinned + 6 * GIB) return "tight";
    return "too big";
  }

  // crates/flelink-api/src/catalog.rs fit: the rule the Studio applies to any GGUF, and so to every file of a Hugging Face
  // repo (server.rs hf_repo). The file plus 4 GiB for the runtime, against RAM and GPU memory together: the system keeps
  // 8 GiB (on a small machine a quarter of the RAM), the card 2 GiB. On Apple Silicon against the Metal limit first
  // (system.rs metal_limit without a raised sysctl: 0.67 of the memory, 0.75 from 64 GiB up). "good" there is "fits" here.
  function fitAny(size, m) {
    const need = size + 4 * GIB;
    const reserve = Math.min(8 * GIB, Math.floor(m.ram / 4));
    if (m.vendor === "apple") {
      const limit = Math.floor(m.ram * (m.ram >= 64 * GIB ? 0.75 : 0.67));
      if (need <= limit * 0.95) return "fits";
      return need <= m.ram - reserve ? "tight" : "too big";
    }
    const usable = Math.max(m.ram - reserve, 0) + Math.max(m.gpu - 2 * GIB, 0);
    if (need <= usable * 0.9) return "fits";
    return need <= usable ? "tight" : "too big";
  }

  // recipe.rs: what the recipe was measured with comes before the rule; up to a fifth less is tight.
  function measured(needGib, have) {
    if (needGib == null) return null;
    const need = needGib * GIB;
    if (have >= Math.floor((need * 98) / 100)) return "fits";
    if (have >= Math.floor((need * 8) / 10)) return "tight";
    return "too big";
  }

  function fitRecipe(model, m) {
    const req = model.requires || {};
    const ram = measured(req.ram_gib, m.ram);
    let vram = measured(req.vram_gib, m.gpu);
    if (vram === "tight" && req.vram_is_minimum) vram = "too big";
    if (ram === null && vram === null) return fitSize(model.size + (model.draft || 0) + (model.mmproj || 0), !!model.expertsInRam, m);
    const both = [ram, vram].filter((x) => x !== null);
    if (both.includes("too big")) return "too big";
    if (both.includes("tight")) return "tight";
    return "fits";
  }

  // The verdict for the page: the engine first (an FLE recipe needs an NVIDIA card), then the memory rule.
  function verdict(model, m) {
    if (model.fle && m.vendor !== "nvidia") return { fit: "no engine", why: "needs the FLE engine, which has an NVIDIA CUDA build only" };
    return { fit: fitRecipe(model, m), why: "" };
  }

  function speed(id, m) {
    return MEASURED.find((x) => x.id === id && x.at(m)) || null;
  }

  // A machine from the page's two choices. Apple Silicon: the GPU may use two thirds of the unified memory.
  function machine(vendor, gpuGib, ramGib) {
    const ram = ramGib * GIB;
    if (vendor === "apple") return { vendor, ram, gpu: Math.floor((ram * 2) / 3) };
    if (vendor === "none") return { vendor, ram, gpu: 0 };
    return { vendor, ram, gpu: gpuGib * GIB };
  }

  // The GPU the browser reports (WebGL's renderer string, read in the visitor's browser and never sent anywhere) as one of
  // the page's choices. Memory is the card's, rounded down to the next choice (8, 12, 16, 24, 32, 48), and where a model
  // comes in two sizes, the smaller one. The RAM cannot be read by a page: a usual amount for that class of card.
  // null when the string names nothing we know (an integrated GPU, a browser that hides it).
  // First match wins, so the longer names come before the shorter ones they contain (5070 Ti before 5070).
  const CARDS = [
    [/RTX PRO 6000|RTX 6000|A6000|RTX 8000|RTX PRO 5000|RTX 5000 Ada|L40|A40/i, 48],
    [/RTX PRO 4500|RTX 5090/i, 32],
    [/RTX PRO 4000|A5000|RTX 4500 Ada|RTX 4090|RTX 3090/i, 24],
    [/RTX 4000 Ada|RTX PRO 2000|A4000|RTX 2000 Ada|RTX 5080|RTX 5070 Ti|RTX 4080|RTX 4070 Ti SUPER/i, 16],
    [/RTX 5070|RTX 4070|RTX 3080 Ti|RTX 3060(?! Ti)/i, 12],
    [/RTX 5060|RTX 4060|RTX 3080|RTX 3070|RTX 3060 Ti|RTX 20[0-9]0/i, 8],
  ];
  function guessGpu(renderer) {
    const r = String(renderer || "");
    if (/Apple M\d|Apple GPU/i.test(r)) {
      const m = r.match(/Apple M\d( (Pro|Max|Ultra))?/i);
      return { vendor: "apple", gpu: 0, ram: 16, label: m ? m[0] : "Apple Silicon Mac" };
    }
    if (!/NVIDIA|GeForce|RTX|Quadro/i.test(r)) return null;
    const hit = CARDS.find(([re]) => re.test(r));
    if (!hit) return null;
    let gpu = hit[1];
    // a laptop's card of the same name has less memory: 5090 24, 4090 and 5080 16, 4080 12, the rest 8
    if (/Laptop/i.test(r)) gpu = /5090/.test(r) ? 24 : /4090|5080/.test(r) ? 16 : /4080/.test(r) ? 12 : 8;
    const name = (r.match(/(RTX|Quadro|GeForce)[^,()]*/i) || [r])[0]
      .replace(/\s*(\/PCIe.*|Direct3D.*)$/i, "").trim();
    return { vendor: "nvidia", gpu, ram: gpu >= 24 ? 64 : 32, label: name };
  }

  // What a recipe downloads: the model with its draft and vision parts, and the extra files that stay on the disk.
  function download(model) {
    return { main: model.size + (model.draft || 0) + (model.mmproj || 0), extra: model.extra || 0 };
  }

  // Minutes to download `bytes` at `mbit` Mbit/s, at least one.
  function minutes(bytes, mbit) {
    return Math.max(1, Math.ceil((bytes * 8) / (mbit * 1e6) / 60));
  }

  // The command for a model (decision 2064 E1: `fle run <recipe>`): FLE Link 2.0 (`fle`, from FLE 2.0) runs its recipes, FLE Link 0.1.x (`flelink-0.1`, which
  // the installer puts beside it, and on machines without FLE 2.0 a second name of `flelink`) the models of the 1.x engines.
  function command(model) {
    return (model.line01 ? "flelink-0.1" : "fle") + " run " + model.id;
  }

  const api = { GIB, MODELS, MEASURED, fitSize, fitFle, fitAny, fitRecipe, verdict, speed, machine, guessGpu, download, minutes, command };
  if (typeof module !== "undefined" && module.exports) module.exports = api;
  else root.FLEFit = api;
})(typeof window !== "undefined" ? window : globalThis);
