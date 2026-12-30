#!/usr/bin/env node
// Writes the sub-pages of flelink.run: one per model (site/models/) and one per GPU size (site/gpu/).
//
//   node site/seiten_bauen.mjs            write the pages
//   node site/seiten_bauen.mjs --pruefen  write nothing; exit 1 if a page on disk differs from what this script would write
//
// Every verdict comes from site/fit.js (the rule FLE Link itself uses) and every speed from its MEASURED list, so the
// sub-pages cannot say something else than the main page or the program. The texts below add only what the recipes and
// the catalog state (crates/flelink-core/recipes, catalog.rs). site/pruefen.py runs the --pruefen mode before a roll-out.
// No inline script or style: the server's Content-Security-Policy allows files from itself only.
import { createRequire } from "node:module";
import { readFileSync, writeFileSync, mkdirSync, existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const SITE = dirname(fileURLToPath(import.meta.url));
const fit = createRequire(import.meta.url)("./fit.js");
const BASE = "https://flelink.run/";
const CARDS = [12, 16, 24, 32];
const RAMS = [32, 64, 128];
const VCLASS = { fits: "v-fits", tight: "v-tight", "too big": "v-big", "no engine": "v-none" };

const esc = (s) => String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
const model = (id) => fit.MODELS.find((m) => m.id === id);
const gib = (bytes) => (bytes / fit.GIB).toFixed(bytes < 10 * fit.GIB ? 1 : 0);
const verdict = (id, vendor, gpu, ram) => fit.verdict(model(id), fit.machine(vendor, gpu, ram)).fit;
const mark = (v) => `<span class="v ${VCLASS[v]}">${v}</span>`;
// a measured speed on a 16 GB card with 128 GB RAM, from MEASURED (written like the tables write it: 120, not 120.0)
const tok16 = (id) => fit.MEASURED.find((x) => x.id === id && x.at(fit.machine("nvidia", 16, 128))).tok;
const tok32 = (id) => fit.MEASURED.find((x) => x.id === id && x.at(fit.machine("nvidia", 32, 128))).tok;
// the biggest model the card pages name: the last in the list that fits with 128 GB of RAM, never one that is on request only
const biggest = (c) => [...fit.MODELS].reverse().find((m) => !m.onRequest && verdict(m.id, "nvidia", c, 128) === "fits");

// What the pages say beyond the rule. Sources: the recipe notes, the catalog notes and the main page.
const PAGES = [
  {
    slug: "deepseek-v4.1-flash", ids: ["deepseek-v41-ista-dspark", "rin-deepseek-v41-dspark"],
    name: "DeepSeek V4.1 Flash",
    title: "Run DeepSeek V4.1 Flash on one 32 GB GPU",
    desc: "DeepSeek V4.1 Flash (763B) on one 32 GB GPU with 128 GB RAM: about 50 tokens/s with FLE. One command, JSON and tool calls tested at 2 bit.",
    lead: "DeepSeek V4.1 Flash is a mixture-of-experts model with 763 billion parameters. As a 2-bit GGUF it is 232 GiB, seven times the memory of a 32 GB card. FLE runs it anyway: the FLE engine keeps the experts in RAM, puts the busiest ones on the GPU and lets a small draft model (DSpark) propose tokens that the big model checks.",
    needs: "One NVIDIA card with 32 GB, 128 GB of RAM and about 260 GB on a fast NVMe. Of the 128 GB the model takes 120 GB, pinned so it cannot be swapped out; 8 GB stay with the system. Both recipes run on the 1.2 line of the FLE engine (v1.2.5 or newer, Rin v1.2.6 or newer), which FLE 2 brings along in its package.",
    more: [
      "The recipe <code>deepseek-v41-ista-dspark</code> uses ISTA DASLab's GSQ-RCO quant (IQ2_XXS) with the DSpark draft model. The draft does not change the answer: the model checks every drafted token.",
      "<b>Rin</b> (<code>rin-deepseek-v41-dspark</code>) is the same model split into a hot half that stays on the GPU and a cold half served from RAM. It is a little faster and a little worse than the quant it is made from; the model card has the numbers.",
      "The 2-bit quant itself is lossy: its next token agrees with the original weights 83.5 to 85.2 % of the time.",
    ],
    // Measured by Max on 11 Nov 2026 (ISTA IQ2_XXS, thinking on), asked for in r/LocalLLaMA. Small sample: say so.
    extra: `<h2>Structured output and tool calls</h2>
<p>A 2-bit quant that agrees with the original on 83.5 % of next tokens: do strict formats break? Measured on 11 Nov 2026 with the same quant (ISTA IQ2_XXS), thinking on, and for the JSON rows without a grammar or JSON mode:</p>
<div class="fit-scroll"><table class="fit-table"><thead><tr><th scope="col">Task</th><th scope="col">Result</th><th scope="col">Details</th></tr></thead><tbody>
<tr><th scope="row">JSON to a given schema</th><td><b>26/26</b> valid</td><td>nested objects, enums, escaped strings; no markdown fences, no extra text</td></tr>
<tr><th scope="row">Long strict output</th><td><b>20</b> and <b>40</b> rows valid</td><td>no repeated rows; the 60-row case hit the 4000-token cap at row 51, clean up to there</td></tr>
<tr><th scope="row">Single tool calls, 8 tools</th><td><b>16/16</b></td><td>right tool and valid arguments</td></tr>
<tr><th scope="row">Short agent loops</th><td><b>5/5</b> solved</td><td>2 to 3 tool steps with simulated tools; 11 calls, none invalid, none repeated</td></tr>
</tbody></table></div>
<p class="fine">A small sample: short loops, English only, and it was not checked whether the server constrains the tool-call syntax itself. Agent runs over hours are not covered; that is where a 2-bit quant would be expected to show it first.</p>`,
    links: [
      ["https://huggingface.co/sirfyyn/Rin-Deepseek-V4.1-Flash-1017-FLE-GGUF", "Rin on Hugging Face"],
      ["https://huggingface.co/sirfyyn/DeepSeek-V4.1-Flash-1017-DSpark-FLE-GGUF", "DSpark draft model"],
      ["https://huggingface.co/ISTA-DASLab/DeepSeek-V4.1-Flash-1017-GSQ-RCO-GGUF", "ISTA DASLab's quant"],
      ["https://sirfyyn.de/en/fle/", "How FLE was measured"],
    ],
  },
  {
    slug: "qwen3.8-flash-next", ids: ["fle-iq3-m"],
    name: "Qwen3.8-Flash-Next",
    title: "Run Qwen3.8-Flash-Next locally on one GPU",
    desc: "Qwen3.8-Flash-Next (125B MoE, 88.9 GB GGUF) with FLE: about 90 tokens/s on one 32 GB GPU, about 15 on a 16 GB card with 64 GB RAM. One command.",
    lead: "Qwen3.8-Flash-Next is a mixture-of-experts model with 125 billion parameters. The FLE quant (FLE-IQ3_M) is an 88.9 GB file, far more than a graphics card holds. The FLE engine keeps the experts in RAM and the busiest ones on the GPU, so the model runs from a 16 GB card and 64 GB of RAM.",
    needs: "One NVIDIA card from 16 GB and 64 GB of RAM; the top speed was measured with 32 GB and 128 GB of RAM.",
    more: [
      "On the same file and the same 32 GB card the FLE engine decoded at 91 tokens/s, Strata at 74 and llama.cpp at 36 (median over six tasks, 6 Oct 2026).",
      "The 91 tokens/s were measured with the engine's MTP draft head started by hand; <code>fle run</code> starts the model without the head so far.",
    ],
    links: [
      ["https://huggingface.co/sirfyyn/Qwen3.8-Flash-Next-FLE-GGUF", "The FLE quant on Hugging Face"],
      ["https://github.com/sirfyyn/FastLocalExperts", "The FLE engine"],
      ["https://sirfyyn.de/en/fle/", "How FLE was measured"],
    ],
  },
  {
    slug: "katy-27b", ids: ["katy-27b-dflash"],
    name: "Katy 27B",
    title: "Run Katy 27B on a 12 to 32 GB GPU",
    desc: "Katy 27B (IQ4_XS, DFlash2 draft) with FLE: 104 tokens/s from 20 GB of GPU memory, 19.4 on a 16 GB card, 11.2 on 12 GB. One command.",
    lead: "Katy is a quantization of Swift-1.5-Qwen3.8-27B, a dense 27B model, as IQ4_XS with the DFlash2 draft model. From 20 GB of GPU memory all 66 layers are on the card; below that the rest runs on the CPU, which is slower.",
    needs: "One NVIDIA card from 12 GB and 24 GB of RAM. A 12 GB card is the minimum the recipe was measured with.",
    more: [
      "Below 20 GB the speed depends on the CPU and the RAM: the numbers were measured on a Ryzen 9 9950X3D with 128 GB RAM, and a slower machine will be slower.",
      "Licence of the model: Swift Open License v1.0, see the model page.",
    ],
    links: [
      ["https://huggingface.co/sirfyyn/Katy-27B-GGUF", "Katy on Hugging Face"],
      ["https://sirfyyn.de/en/katy/", "Katy: size, quality and speed"],
    ],
  },
  {
    slug: "kate-27b", ids: ["kate-27b-dspine"],
    name: "Kate 27B",
    title: "Run Kate 27B (abliterated) on 12–32 GB",
    desc: "Kate 27B (abliterated, IQ4_XS, DSpine draft head) with FLE: 174.0 tokens/s on a 32 GB card, 37.3 on 16 GB, 14.1 on 12 GB. One command.",
    lead: "Kate is Katy (Swift-1.5-Qwen3.8-27B) with the refusal direction removed from the weights, as IQ4_XS in bartowski's tensor layout with our own importance matrix, plus the public DSpine b16 draft head. Version 2 heals that quant block by block against Kate's BF16: same size and speed, KL divergence on held-out text −4.0 %, better on 5 of 8 kinds of text, worse on none. Requests that only sound unsafe are no longer refused (OR-Bench hard: 88 of 100 for Katy, 1 for Kate); clearly harmful ones still are, 70 of 100.",
    needs: "One NVIDIA card from 12 GB and 24 GB of RAM, and FLE v1.4.1 or newer (the dense engine line, which continues as FLE 2 and comes in its package).",
    more: [
      "Kate no longer refuses requests the original model refused for safety reasons. You are responsible for what you do with it.",
      "Kate v2 against v1 on the same build: ARC-Challenge 94.5 % (94.2), GSM8K 96.8 % (97.6), LiveCodeBench without thinking 49 (44); no difference is significant. v1 against Katy: ARC-Challenge 94.2 % (94.3), GSM8K 97.6 % (97.2).",
      "The 32 GB number was measured on engine FLE v1.4.1 (release package) with the recipe of 2 Dec 2026 (from 30 GiB of GPU memory it keeps the KV cache in f16 with 64k context; agent tasks, temperature 1.0, 23 tasks, 4 runs each), paired against the recipe before it at 160.8 in the same run; earlier recipes measured 164.8 (2 runs), 163.6 and, with engine v1.3.1, 135.7. The 16 and 12 GB numbers are an earlier measurement (FLE v1.3.0 source) with the memory limit simulated on a 32 GB card, in a Ryzen 9 9950X3D with 128 GB RAM: below 20 GB the speed depends on the CPU and the RAM, and a slower machine will be slower.",
      "Kate reads images: the recipe downloads her vision encoder (931 MB) and starts her with it. On 900 public image questions (MMMU and ChartQA, temperature 0, 5 Dec 2026) she answered 85.8 % correctly at reasoning effort low and 87.0 % at medium. Below 20 GB of GPU memory the encoder runs on the CPU: on a 16 GB card it would cost 27 % of the speed on the GPU, on the CPU an image takes about 0.6 s longer (6 Dec 2026).",
      "Licence of the model: Swift Open License v1.0, the DSpine head Apache-2.0, see the model page.",
    ],
    links: [
      ["https://huggingface.co/sirfyyn/Kate-Qwen-27B-GGUF-SpedUp-Abliterated", "Kate on Hugging Face"],
      ["https://youtu.be/6BXT-xaonhU", "Why Kate writes about 160 tokens/s: speculative decoding and DSpine, explained"],
      ["https://youtu.be/C-rdeBlBsNo", "Kate v2 as a video: healing the quant, and 16 % faster"],
      ["https://youtu.be/Bye6WPpkxA4", "The first Kate report as a video"],
      ["https://github.com/sirfyyn/FastLocalExperts", "The FLE engine"],
    ],
  },
  // Muse Glimmer 1.5 (FLE 2.2.0, Nr. 2556 und 2559): Zahlen, Vergleich mit Kate und Grenzen aus der README von v2.2.0, Größen und
  // Lizenz aus den zwei Rezepten. Nur Text: der Bildteil läuft nicht, nie andeuten.
  {
    slug: "muse-glimmer-1.5-30b", ids: ["muse-glimmer-1.5-30b", "muse-glimmer-1.5-30b-nvfp4"],
    name: "Muse Glimmer 1.5 30B",
    title: "Run Muse Glimmer 1.5 30B on a 24 or 32 GB GPU",
    desc: "Muse Glimmer 1.5 30B by Meta, text only, with FLE: 126 tokens/s on a 32 GB card, long prompts at 3,180 tokens/s. From 24 GB. One command.",
    lead: "Muse Glimmer 1.5 is Meta's dense 30B model for programming and agents. FLE 2.2 runs it from unsloth's GGUF files with Meta's DFlash-2 draft head in NVFP4. There are two recipes: <code>muse-glimmer-1.5-30b</code> with unsloth's UD-IQ4_XS quant for everyday use, and <code>muse-glimmer-1.5-30b-nvfp4</code> for long prompts on Blackwell cards, with Meta's own NVFP4 version (trained for 4 bits, converted by unsloth). Both are text only. We publish no model files of our own for it.",
    needs: "One NVIDIA card with 24 GB or more, 20 GB of RAM and FLE 2.2. All layers run on the card, with 64k tokens of context on 24 GB and 128k on 32 GB; we simulated 24 GB on a 32 GB card. FLE Link downloads 17.6 GB for the first recipe and 18.2 GB for the NVFP4 one, the draft head included.",
    extra: `<h2>The two recipes compared</h2>
<div class="fit-scroll"><table class="fit-table"><thead><tr><th scope="col">One RTX PRO 4500 (32 GB), Linux, thinking set to high</th><th scope="col">UD-IQ4_XS</th><th scope="col">NVFP4</th></tr></thead><tbody>
<tr><th scope="row">Prompt reading on 24 agent tasks</th><td>1,927 tok/s</td><td><b>3,180</b> tok/s</td></tr>
<tr><th scope="row">Decode on the same tasks<small>temperature 1.0, 2 runs</small></th><td>${tok32("muse-glimmer-1.5-30b")} tok/s</td><td>${tok32("muse-glimmer-1.5-30b-nvfp4")} tok/s</td></tr>
<tr><th scope="row">100 LiveCodeBench tasks solved<small>temperature 0</small></th><td>81</td><td>81</td></tr>
<tr><th scope="row">Tokens per LiveCodeBench task</th><td>10,262</td><td>9,892</td></tr>
<tr><th scope="row">Decode on the LiveCodeBench tasks</th><td>149 tok/s</td><td>140 tok/s</td></tr>
</tbody></table></div>
<p class="fine">The LiveCodeBench numbers for UD-IQ4_XS were measured on a development build (FLE 2.1 with the Muse patch), those for NVFP4 on the FLE 2.2 pre-release build. Each file solved 6 tasks that the other did not. The 100 tasks are drawn at random from LiveCodeBench v6 (January to April 2025) and scored in our own sandbox, so do not compare the numbers with published scores.</p>
<h2>Muse or Kate?</h2>
<p><a href="kate-27b.html">Kate v2</a>, our dense 27B model, solved 62 of the same 100 tasks with the same limit of 36,864 tokens per answer, thinking included. The gap comes mostly from the length of its reasoning: Kate ran out of tokens on 31 tasks and Muse (UD-IQ4_XS) on 7. On the 69 tasks both finished, each solved 62. With its thinking capped at 8,000 tokens Kate solved 73. Both Kate runs are from November 2026 on older engines, and newer engines change its output slightly, so read the gaps as approximate.</p>
<p>Kate stays ahead elsewhere. In a small tool-choice test of our own, whose expected answers come from Kate's predecessor and so suit Kate, Kate got 23 of 40 right at temperature 1 (26 at temperature 0, both on older engines) and Muse with thinking on high 14 to 15 (on a development build). On the same 24 agent tasks on 26 December 2026, Kate with thinking off decoded 185 tok/s (our own production settings on an older engine, not the recipe) and Muse at its lowest thinking level 151. With thinking on, on the LiveCodeBench tasks, Muse was the faster one: 149 against 107 tok/s, Kate on the older engine.</p>`,
    more: [
      "Take the NVFP4 recipe for long prompts on a Blackwell card, otherwise the first one. FLE Link lists both, but does not suggest them first.",
      "Both recipes are text only: images are not supported.",
      "Thinking is set to <code>high</code>; Meta's own default, <code>xhigh</code>, thinks longer. For shorter thinking send <code>\"reasoning_effort\": \"low\"</code> with the request.",
      "We measured on one Blackwell card on Linux. Other cards, a real 24 GB card and Windows are not tested.",
      "Licence of the model: Apache-2.0. Meta also publishes a usage policy, see its model page.",
    ],
    links: [
      ["https://huggingface.co/meta-models/Muse-Glimmer-1.5-30B", "Muse Glimmer 1.5 30B by Meta on Hugging Face"],
      ["https://huggingface.co/unsloth/Muse-Glimmer-1.5-30B-GGUF", "The GGUF files by unsloth"],
      ["https://github.com/sirfyyn/FastLocalExperts/releases/tag/v2.2.0", "FLE 2.2.0, the release notes"],
      ["https://github.com/sirfyyn/FastLocalExperts", "The FLE engine"],
    ],
  },
  // Tess (Qwen4-35B-A3B), Entwurf 07.12.2026 für den Release Fr 11.12. (Max „Ja, vorbereiten“, SEO-Auswertung: „qwen 4 16gb“
  // wird gesucht). Zahlen [M] aus der Quant-Karte von „Model und Speedup“ (Stand 07.12. 09:50); vor dem Release auf den dann
  // neuesten Stand bringen. {…}-Platzhalter: Rezept-Id, RAM (requires je Variante, Do abends), Video – pruefen.py bleibt rot, solange
  // einer steht, und ohne das Rezept in fit.js baut das Skript die Seite gar nicht.
  // 12.12.2026 (Newsticker #2, Max „1-4“, Punkt 4): ISTAs GSQ-RCO IQ3_XXS und UkisAIs Swift ganz auf 16 GB dazu. Zahlen [M] aus den
  // Rezeptnotizen (qwen4-35b-a3b-ista, swift-qwen4-35b-a3b); die Beschreibung nannte 241,9 für 32 GB, wofür es im Repo keine
  // Quelle gibt, jetzt 239,5 wie Einleitung, MEASURED und README.
  {
    // 13.12.2026: Konflikt mit main (#133, kürzere Titel) aufgelöst: Inhalt dieses PRs, Titel ≤ 49 und Beschreibung ≤ 155 Zeichen.
    // 20.12.2026: Tess v2 auf FLE 2.0 (Release v2.0.0, Rezeptnotizen im Paket); ISTA und Swift bleiben Rezepte von FLE Link 0.1.x.
    // FLE 2.2.0: schnelle, gröbere Datei für 32 GB dazu (nie der erste Vorschlag). Die 16-GB-Zahlen der RTX PRO 2000 (141, 83)
    // sind vom 27.12.2026, 16 Aufgaben.
    slug: "qwen4-35b", ids: ["tess-35b-a3b", "tess-35b-a3b-32gb-fast", "tess-35b-a3b-24gb", "tess-35b-a3b-16gb", "qwen4-35b-a3b-ista", "swift-qwen4-35b-a3b"],
    name: "Qwen 4 35B (Tess v2, ISTA, Swift)",
    title: "Run Qwen 4 35B on a 16, 24 or 32 GB GPU",
    desc: "Tess v2, Qwen 4 35B-A3B trained for agents: 340 tokens/s on a 32 GB card, 508 with the coarser fast file. One command.",
    lead: "Qwen 4 35B-A3B is a mixture-of-experts model with 35 billion parameters, of which about 3 billion work on each token. Tess v2 is Swift Qwen 4 trained further for agents, as our own quant with our own draft head (MTP v3), and it runs on FLE 2.2, whose Basalt kernels compute the prompt and the decode on Linux with a Blackwell card. On a 32 GB card it writes 1.7 times as fast as llama.cpp with unsloth's quant of the same card class, 2.6 times with the fast file. For 32 GB cards there is also a <a href=\"#fast\">fast file</a>, which is coarser. Since FLE 2.0.4 the 16 GB recipe keeps part of the experts in system memory, so it runs with a monitor on the card and 64k of context (<a href=\"#on-16gb\">below</a>).",
    needs: "For Tess v2 one NVIDIA card from 16 GB, 32 GB of RAM and FLE 2.2: the install line puts it in place on Linux and Windows with an NVIDIA driver of release 580 or newer. The fast recipe also needs Linux and a Blackwell card with 32 GB, and about 55 GB of free memory for its full speed. Each recipe also brings a 41 GB n-gram table that is read from the disk, not held on the card, so 57 to 69 GB go to the models folder: put it on a fast NVMe. The 3-bit recipes (ISTA, Swift) run on FLE Link 0.1.x (<code>flelink-0.1</code>) and need about 57 GB on a fast NVMe; they share the n-gram table with Tess.",
    more: [
      "How close to its full model (mean KL divergence over four kinds of text against the BF16 it was quantized from, lower is closer): 32 GB 0.0129 against 0.0415 for unsloth's UD-Q4_K_XL (v3.5 of 28 Dec 2026), 24 GB 0.0226 against 0.0653 for UD-IQ4_XS, 16 GB 0.0676 against 0.1106 for UD-Q2_K_XL. For unsloth's files the reference is Qwen 4's BF16. The fast file is not in this list: it is measured in another way (<a href=\"#fast\">above</a>).",
      "Speeds on a 32 GB card, one series on 28 Dec 2026 (RTX PRO 4500, Linux, 24 agent tasks with 8k to 33k token prompts, temperature 1.0, answers of up to 300 tokens, two runs of three seeds): FLE 2.2.0 writes 340 tok/s with the accurate file and 508 with the fast one, llama.cpp b13753 with unsloth's UD-Q4_K_XL 198 with the best of 14 settings we tried. Prompts are read at 11,780, 20,326 and 6,400 tok/s. The files are different ones, so this compares packages, not engines alone.",
      "The 24 GB recipe, in another test (answers of up to 600 tokens, thinking off, 26 Dec 2026): 407 tok/s with FLE 2.2.0 (2.1.0: 357) on an RTX PRO 4500 limited to 24,564 MiB, prompts at 9,304 tok/s; with another 1 GB taken for a desktop 372 and 8,766 (2.1.0: 342 and 4,552). In that test the accurate 32 GB recipe writes 388 and the fast one 591: compare numbers only within one test.",
      "On rented cards (28 Dec 2026, Linux, one evening): RTX 5090 757 tok/s with the fast recipe and 533 with the accurate one, RTX 4090 173 and RTX 3090 149 with the 24 GB recipe. RTX 40 and 30 cards run without the Basalt kernels in this version, which is why they are so much slower.",
      "On a real 16 GB card, an RTX PRO 2000 (70 W, PCIe x4), FLE 2.2.0 writes 141 tok/s and reads prompts at 2,472 (2.1.0 in the same run: 136 and 1,305), on 16 of these tasks with up to 18k tokens, 27 Dec 2026.",
      "The Basalt kernels run on Linux with a Blackwell card (RTX 50, RTX PRO Blackwell); elsewhere FLE computes alone and is much slower.",
      "Known issue: Tess sometimes repeats itself while thinking until it reaches the token limit, in 14 of 100 tasks of our agent test (LiveCodeBench tasks in Qwen Code, temperature 1.0, 24 Dec 2026). The Qwen 4 model it comes from did so in 7 of 98. Set a token or step limit in your agent. We are working on it.",
      "On a 16 GB card with enough system RAM, <code>fle run tess-35b-a3b-16gb-quality</code> runs the 24 GB file with the experts in RAM: closer to the original (0.0226). With FLE 2.2.0, on an RTX PRO 4500 limited to 16 GB with another 1 GB taken for a desktop: 282 tok/s and prompts at 6,570 tok/s, against 372 and 8,536 for the default 16 GB recipe. On an RTX PRO 2000 on PCIe x4: 83 and 1,118, against 141 and 2,472.",
      "A second line, Tess v2 SpedUp Abliterated, has its own recipes for 32, 24 and 16 GB with <code>-abliterated</code> at the end (<code>fle run tess-35b-a3b-abliterated</code>). It no longer refuses requests the original refused for safety reasons: you are responsible for what you do with it. FLE Link never suggests it on its own.",
      "Tess v1 (FLE 1.5) stays on Hugging Face and runs with FLE Link 0.1.x: <code>flelink-0.1 run tess-35b-a3b</code> (239.5 tok/s on 32 GB, 76.1 on 16 GB with the experts in RAM, Dec 2026).",
      "Licence: Apache-2.0, like Qwen 4; the draft head (MTP v2, trained on to v3) is ours and started from beanscrack's CodeMTP (Apache-2.0). The fast file has its own head (MTP v4), which we trained from Qwen's own MTP head of 7 December on Tess's own answers. The training data and their credits are listed in the NOTICE file of the model.",
      "The 3-bit recipes run other people's files unchanged: <code>qwen4-35b-a3b-ista</code> ISTA DASLab's GSQ-RCO IQ3_XXS of Qwen 4, <code>swift-qwen4-35b-a3b</code> UkisAI's Swift Qwen 4 in the same layout. Both are Apache-2.0 (Swift: see the NOTICE in its repo). They draft with the MTP layer inside the model file and use Tess' n-gram table and draft vocabulary, as they were measured, and run on FLE Link 0.1.x: <code>flelink-0.1 run qwen4-35b-a3b-ista</code>.",
    ],
    // Messungen [M] 10.–12.12.2026 auf Titan GPU1 (Rezeptnotizen): Tempo abba-swift/abba-ista-2, Denken denk/ista|swift.out,
    // KLD kld.log/swift-kld.log (Mittel aus E/W/K/Agent), Grafikspeicher Titan-Telemetrie.
    extra: `<h2 id="fast">The fast file for 32 GB cards</h2>
<p>Since FLE 2.2 Tess v2 has a second file for 32 GB cards: <code>fle run tess-35b-a3b-32gb-fast</code>. It rounds the routed experts to 4 bits (NVFP4), and its recipe also computes other parts of the model in coarser formats. So it is faster, and further from the original weights than the accurate file. FLE Link keeps suggesting the accurate recipe: take that one when quality matters more than speed.</p>
<div class="fit-scroll"><table class="fit-table"><thead><tr><th scope="col">On one RTX PRO 4500 (32 GB), Linux</th><th scope="col">Decode</th><th scope="col">Prompt reading</th><th scope="col">KL divergence, reading</th><th scope="col">KL divergence, writing</th></tr></thead><tbody>
<tr><th scope="row">Accurate<small><code>fle run tess-35b-a3b</code></small></th><td><b>${tok32("tess-35b-a3b")}</b> tok/s</td><td>11,780 tok/s</td><td>0.0225</td><td>0.0225</td></tr>
<tr><th scope="row">Fast, coarser<small><code>fle run tess-35b-a3b-32gb-fast</code></small></th><td><b>${tok32("tess-35b-a3b-32gb-fast")}</b> tok/s</td><td>20,326 tok/s</td><td>0.047</td><td>0.037</td></tr>
</tbody></table></div>
<p class="fine">Lower KL divergence is closer. Both files are compared with Tess v2 in BF16 on the answers of 417 conversations from Basalt's public quality suite; "reading" means the prompt kernels computed the text, "writing" the decode kernels. Do not compare these values with the 0.0129 further down: that is the same accurate file, measured in another way on four kinds of plain text. The speeds are from the test described there.</p>
<p>The fast recipe needs Linux and a Blackwell card with 32 GB (RTX 5090, RTX PRO 4500 Blackwell). We measured it on the RTX PRO 4500 only; elsewhere the accurate recipe is the better choice. The speed above was measured with the 41 GB n-gram table in RAM: FLE reads it there in the background after the start if about 55 GB are available. With less it reads the rows from the SSD, which is slower. The card is nearly full: about 1.5 GB stay free with 64k of context and the vision projector loaded. We gave the fast file two agent tasks in Qwen Code, one run each, and both passed; that is a smoke test. On 100 LiveCodeBench tasks with two seeds each (temperature 1, thinking on, up to 36,864 tokens per answer) the fast file solved 128 of 200 and the accurate file 132. That is no measurable difference, but 100 tasks are few: the 95 % interval runs from 8.5 points worse to 4.5 points better.</p>
<h2 id="on-16gb">Qwen 4 entirely on a 16 GB card</h2>
<p>The Tess v2 recipe up to FLE 2.0.3 put everything on the card and left no room for a monitor: on a larger chip limited to 16 GB it ran out of memory. Since FLE 2.0.4 it keeps part of the experts in system memory and fills the rest of the card with a cache, with 64k of context. On an RTX PRO 4500 limited to 16 GB, with another 1 GB taken for a desktop, it writes 372 tok/s and reads prompts at 8,536 with FLE 2.2.0 (24 agent tasks, 26 Dec 2026). With FLE 2.1.0, 50 requests of up to 64,842 prompt tokens ran there without a failure. On a small card on PCIe x4, an RTX PRO 2000, FLE 2.2.0 writes 141 tok/s and reads prompts at 2,472. ISTA DASLab's 3-bit quant (GSQ-RCO IQ3_XXS, 15.5 GB) is small enough to put all 40 layers on the card, and it carries Qwen's MTP layer as its own draft head, which proposes three tokens at a time. UkisAI's Swift Qwen 4, Qwen 4 retrained to think less, comes in the same layout. This is the setup of <a href="https://youtu.be/HCzIV8wGINM">Newsticker #2</a> (<a href="https://sirfyyn.de/en/blog/newsticker-2/">the article</a>).</p>
<div class="fit-scroll"><table class="fit-table"><thead><tr><th scope="col">On one 16 GB card</th><th scope="col">Decode, no thinking</th><th scope="col">Thinking per agent task, median</th><th scope="col">Drift from the original</th></tr></thead><tbody>
<tr><th scope="row">ISTA IQ3_XXS<small><code>flelink-0.1 run qwen4-35b-a3b-ista</code></small></th><td><b>${tok16("qwen4-35b-a3b-ista")}</b> tok/s</td><td>822 tokens</td><td>0.140</td></tr>
<tr><th scope="row">Swift IQ3_XXS (UkisAI)<small><code>flelink-0.1 run swift-qwen4-35b-a3b</code></small></th><td><b>${tok16("swift-qwen4-35b-a3b")}</b> tok/s</td><td>396 tokens</td><td>0.143</td></tr>
<tr><th scope="row">Tess v1, experts in RAM<small><code>flelink-0.1 run tess-35b-a3b-24gb</code></small></th><td><b>76.1</b> tok/s</td><td>not measured</td><td>not comparable: abliterated</td></tr>
</tbody></table></div>
<p class="fine">One RTX PRO 2000 (16 GB, no screen attached) in a Ryzen 9 9950X3D with 128 GB RAM, FLE engine v1.5.0, 10 to 12 Dec 2026. Decode: 12 agent tasks without thinking, temperature 1.0, four runs each, paired A → B → B → A, 24k context. ISTA against Swift: −2.9 % for Swift, within the noise (95 % −12.2 to +4.9). ISTA against Tess v1 (11 Dec): 124.6 against 76.1 tok/s, +63.6 %. Thinking: the same 12 tasks with thinking at the default effort, one run with one seed, so a hint, not a verdict; the means were 2,128 and 1,609 tokens. Drift: mean KL divergence over four kinds of text against Qwen's original BF16, lower is closer; for Swift it includes the changes its retraining made on purpose. Both recipes start with the 32k context of the video: model, context and draft head then took about 15,600 of the card's 16,311 MiB. On a card that also drives your screen, close other programs that use the GPU first.</p>
<p>At 3 bits the quant drifts further from the original than Tess' 4-bit quants (above). ISTA's model card reports this build at 100.2 % of the original's average over five benchmarks (AIME25, GPQA-Diamond, LiveCodeBench v6, Terminal-Bench 2.1, DeepSWE 1.1); UkisAI's card reports 54 % fewer thinking tokens for Swift on Terminal-Bench 2.1 (median). We did not repeat those benchmarks.</p>`,
    links: [
      ["https://sirfyyn.de/en/blog/tess-v2/", "Qwen 4 35B on a 16 GB card: Tess v2 measured, the article"],
      ["https://youtu.be/XP4FzW6jUqo", "Tess v2 and FLE 2.0 as a video"],
      ["https://youtu.be/HCzIV8wGINM", "Qwen 4 entirely on a 16 GB card and Swift Qwen 4 tested: Newsticker #2 as a video"],
      ["https://sirfyyn.de/en/blog/newsticker-2/", "Newsticker #2, the article"],
      ["https://huggingface.co/ISTA-DASLab/Qwen4-35B-A3B-GSQ-RCO-GGUF", "ISTA DASLab's GSQ-RCO quants of Qwen 4"],
      ["https://huggingface.co/ukisai/Swift-Qwen4-35B-A3B-GSQ-RCO-GGUF", "Swift Qwen 4 by UkisAI, GSQ-RCO layout"],
      ["https://huggingface.co/sirfyyn/Tess-Qwen4-35B-A3B-GGUF-SpedUp", "Tess v2 on Hugging Face"],
      ["https://huggingface.co/sirfyyn/Tess-Qwen4-35B-A3B-GGUF-SpedUp-Abliterated", "Tess v2 SpedUp Abliterated on Hugging Face"],
      ["https://github.com/sirfyyn/FastLocalExperts/releases/tag/v2.2.0", "FLE 2.2.0, the release notes"],
      ["https://github.com/sirfyyn/FastLocalExperts/releases/tag/v2.1.0", "FLE 2.1.0, the release notes"],
      ["https://github.com/sirfyyn/FastLocalExperts/releases/tag/v2.0.0", "FLE 2.0, the release with Tess v2"],
      ["https://huggingface.co/sirfyyn/Tess-Qwen4-35B-A3B-FLE-GGUF", "Tess v1 on Hugging Face"],
      ["https://youtu.be/ebNRToIBq8o", "How Tess was made and measured, as a video"],
      ["https://youtu.be/koLnr6Ov_io", "Qwen 4 tested on day one: 16 GB GPU, public benchmarks, and 12 scenes it built"],
      ["https://sirfyyn.de/en/blog/qwen4-35b/", "Qwen 4 on day one, the article"],
      ["https://github.com/sirfyyn/FastLocalExperts", "The FLE engine"],
    ],
  },
  {
    slug: "llama-3.2-1b", ids: ["llama-3.2-1b"],
    name: "Llama 3.2 1B",
    title: "Run Llama 3.2 1B locally on any laptop",
    desc: "Llama 3.2 1B (Q4_K_M, 0.8 GiB): 68 seconds from an empty laptop to the first answer, 91 tokens/s on a MacBook Air M2 with 8 GB (Metal). One command.",
    lead: "Llama 3.2 1B Instruct is the smallest model in the catalog: a 0.8 GiB file that runs on any laptop, with or without a GPU. It is the model of the first-run recording on the main page: 68 seconds from an empty home folder to the first answer.",
    needs: "Any machine: macOS, Linux or Windows, no GPU required. On a Mac and on a machine without a GPU it runs on llama.cpp (Metal or CPU); the FLE engine needs an NVIDIA card.",
    more: ["Good for trying FLE out before a download of tens of gigabytes."],
    links: [["https://huggingface.co/bartowski/Llama-3.2-1B-Instruct-GGUF", "The GGUF on Hugging Face"]],
  },
];

const head = (title, desc, path, ld) => `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
<title>${esc(title)} · FLE</title>
<meta name="description" content="${esc(desc)}">
<meta name="theme-color" content="#ffffff">
<link rel="canonical" href="${BASE}${path}">
<link rel="icon" href="../favicon.svg?v=2" type="image/svg+xml"><link rel="icon" href="../favicon-32.png?v=2" type="image/png" sizes="32x32"><link rel="icon" href="../favicon-64.png?v=2" type="image/png" sizes="64x64">
<meta property="og:title" content="${esc(title)} · FLE">
<meta property="og:description" content="${esc(desc)}">
<meta property="og:url" content="${BASE}${path}">
<meta property="og:type" content="article">
<meta property="og:site_name" content="FLE">
<meta property="og:image" content="${BASE}og.png">
<meta property="og:image:width" content="1200"><meta property="og:image:height" content="630">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:image" content="${BASE}og.png">
<script type="application/ld+json">${JSON.stringify(ld)}</script>
<link rel="stylesheet" href="../style.css?v=15">
</head>
<body>
<header class="top"><div class="wrap top-in">
  <a class="brand" href="../" aria-label="FLE home"><img src="../logo-mark.svg" alt="" width="34" height="34"><span><b>FLE</b></span></a>
  <nav class="top-nav" aria-label="Main"><a href="../models/">Models</a><a href="../gpu/">Your card</a><a class="btn ghost" href="../#install">Install</a></nav>
</div></header>
`;

const foot = `<h2>Install FLE</h2>
<div class="cmd"><code>curl -fsSL https://flelink.run/install.sh | sh</code></div>
<p>Windows: <code>irm https://flelink.run/install.ps1 | iex</code>. On Linux and Windows with an NVIDIA card one package: the engine, FLE Link and a status monitor; on a Mac and without an NVIDIA card, FLE Link 0.1.x with llama.cpp. Open source, MIT. No account, no tracking. <a href="../">What FLE does →</a></p>
</main>
<footer class="foot"><div class="wrap foot-in">
  <div class="brand"><img src="../logo-mark.svg" alt="" width="26" height="26"><span><b>FLE</b></span></div>
  <nav aria-label="Links"><a href="../">FLE</a><a href="../models/">Models</a><a href="../gpu/">Your card</a><a href="../compare/llama-cpp-vs-ollama.html">vs llama.cpp and Ollama</a><a href="https://github.com/sirfyyn/FastLocalExperts">Source</a><a href="https://sirfyyn.de/en/#newsletter">Weekly email</a><a href="https://sirfyyn.de/en/">sirfyyn.de</a></nav>
  <nav aria-label="Legal"><a href="../impressum.html">Impressum</a><a href="../privacy.html">Privacy</a><a href="../terms.html">Terms</a><a href="../datenschutz.html">Datenschutz</a></nav>
  <p class="fine">MIT licence · no cookies, no third-party trackers · © 2026 Max Bitzer</p>
</div></footer>
</body>
</html>
`;

const crumbs = (items) => ({
  "@type": "BreadcrumbList",
  itemListElement: items.map(([name, path], i) => ({ "@type": "ListItem", position: i + 1, name, item: BASE + path })),
});
const article = (title, desc, path) => ({
  "@type": "TechArticle", headline: title, description: desc, url: BASE + path, inLanguage: "en",
  author: { "@type": "Person", name: "Max Bitzer", url: "https://sirfyyn.de/" },
  about: { "@type": "SoftwareApplication", name: "FLE", url: BASE },
});
const ld = (title, desc, path, trail) => ({ "@context": "https://schema.org", "@graph": [article(title, desc, path), crumbs(trail)] });

const RULE = `<p class="fine">The verdicts are the rule FLE Link applies before it downloads anything (<a href="https://github.com/sirfyyn/flelink/blob/main/docs/HOW-IT-WORKS.md">the rules in full</a>). A speed is shown only for the hardware it was measured on.</p>`;

function modelPage(p) {
  const path = `models/${p.slug}.html`;
  const ms = p.ids.map(model);
  let h = head(p.title, p.desc, path, ld(p.title, p.desc, path, [["FLE", ""], ["Models", "models/"], [p.name, path]]));
  h += `<main class="wrap legal doc"><p class="crumb"><a href="../">FLE</a> / <a href="./">Models</a></p>\n<h1>${esc(p.title)}</h1>\n<p>${p.lead}</p>\n`;
  for (const m of ms) h += `<div class="cmd"><code>${fit.command(m)}</code></div>\n`;
  h += `<h2>What you need</h2>\n<p>${p.needs}</p>\n`;
  h += `<h2>Measured speed</h2>\n<div class="fit-scroll"><table class="fit-table"><thead><tr><th scope="col">Recipe</th><th scope="col">Decode</th><th scope="col">Measured on</th></tr></thead><tbody>\n`;
  for (const m of ms)
    for (const s of fit.MEASURED.filter((x) => x.id === m.id))
      h += `<tr><th scope="row">${esc(m.title)}<small>${esc(m.what)}</small></th><td><b>${s.about ? "about " : ""}${s.tok}</b> tok/s</td><td>${esc(s.note)}</td></tr>\n`;
  h += `</tbody></table></div>\n`;
  for (const m of ms) {
    h += `<h2>Does ${esc(m.title)} fit my card?</h2>\n<div class="fit-scroll"><table class="fit-table"><thead><tr><th scope="col">Graphics</th>${RAMS.map((r) => `<th scope="col">${r} GB RAM</th>`).join("")}</tr></thead><tbody>\n`;
    for (const c of CARDS) h += `<tr><th scope="row"><a href="../gpu/${c}gb.html">${c} GB NVIDIA card</a></th>${RAMS.map((r) => `<td>${mark(verdict(m.id, "nvidia", c, r))}</td>`).join("")}</tr>\n`;
    h += `<tr><th scope="row">Apple Silicon Mac</th>${RAMS.map((r) => `<td>${mark(verdict(m.id, "apple", 0, r))}</td>`).join("")}</tr>\n`;
    h += `<tr><th scope="row">No GPU</th>${RAMS.map((r) => `<td>${mark(verdict(m.id, "none", 0, r))}</td>`).join("")}</tr>\n`;
    h += `</tbody></table></div>\n`;
    if (m.fle) h += `<p class="fine">"no engine": this recipe needs the FLE engine, which has an NVIDIA CUDA build only. File size ${gib(m.size + (m.draft || 0) + (m.mmproj || 0))} GiB including the draft ${m.draftInFile ? "head, which is part of the model file" : "model"}${m.mmproj ? " and the vision encoder" : ""}${m.extra ? `, plus ${gib(m.extra)} GiB ${m.extraWhat || "that stay on the disk (the n-gram table) or go to the CPU (the vision projector)"}` : ""}.</p>\n`;
  }
  h += RULE + `\n${p.extra ? p.extra + "\n" : ""}<h2>Good to know</h2>\n<ul>${p.more.map((x) => `<li>${x}</li>`).join("")}</ul>\n`;
  h += `<h2>Sources</h2>\n<ul>${p.links.map(([u, t]) => `<li><a href="${u}">${esc(t)}</a></li>`).join("")}</ul>\n`;
  return [path, h + foot];
}

// What a card page says beyond the rule. 16 GB: Qwen 4 entirely on the card, as in Newsticker #2 (12 Dec 2026); the speeds
// come from MEASURED like everywhere else.
const CARD_NOTE = {
  16: () =>
    `<p>Qwen 4 35B-A3B runs on a 16 GB card: Tess v2 (<code>fle run tess-35b-a3b-16gb</code>) wrote <b>${tok16("tess-35b-a3b-16gb")}</b> tokens/s on agent tasks with FLE 2.2.0, 2.2 times as fast as llama.cpp with unsloth's UD-Q2_K_XL on the same card. The recipe keeps part of the experts in RAM, so it also fits with a monitor on the card. In 3 bits, ISTA DASLab's GSQ-RCO quant writes <b>${tok16("qwen4-35b-a3b-ista")}</b> tokens/s without thinking and UkisAI's Swift Qwen 4 in the same layout was as fast within the noise; both run on FLE Link 0.1.x (<code>flelink-0.1 run qwen4-35b-a3b-ista</code>, shown in <a href="https://youtu.be/HCzIV8wGINM">Newsticker #2</a>). <a href="../models/qwen4-35b.html#on-16gb">How they were measured →</a></p>`,
};

function gpuPage(c) {
  const path = `gpu/${c}gb.html`;
  const title = `What runs on a ${c} GB GPU: local AI models`;
  const best = biggest(c);
  const desc = `Local AI models for a ${c} GB NVIDIA card: what FLE fits with 32–128 GB RAM, measured speed, one command. Biggest: ${best.title}.`;
  let h = head(title, desc, path, ld(title, desc, path, [["FLE", ""], ["Your card", "gpu/"], [`${c} GB`, path]]));
  h += `<main class="wrap legal doc"><p class="crumb"><a href="../">FLE</a> / <a href="./">Your card</a></p>\n<h1>${esc(title)}</h1>\n`;
  h += `<p>A ${c} GB NVIDIA card runs more than its memory suggests. For mixture-of-experts models the FLE engine keeps the experts in RAM and only the busiest ones on the GPU, so the RAM decides which model fits. With 128 GB of RAM the biggest model in the catalog that fits a ${c} GB card is <a href="../models/${PAGES.find((p) => p.ids.includes(best.id)).slug}.html">${esc(best.title)}</a>.</p>\n`;
  if (CARD_NOTE[c]) h += CARD_NOTE[c]() + "\n";
  for (const r of RAMS) {
    h += `<h2>${c} GB card with ${r} GB of RAM</h2>\n<div class="fit-scroll"><table class="fit-table"><thead><tr><th scope="col">Model</th><th scope="col">Does it fit?</th><th scope="col">Measured on this hardware</th><th scope="col">One command</th></tr></thead><tbody>\n`;
    for (const m of fit.MODELS) {
      const mach = fit.machine("nvidia", c, r);
      const v = fit.verdict(m, mach).fit;
      const s = fit.speed(m.id, mach);
      const slug = PAGES.find((p) => p.ids.includes(m.id)).slug;
      h += `<tr${v === "too big" ? ' class="off"' : ""}><th scope="row"><a href="../models/${slug}.html">${esc(m.title)}</a><small>${esc(m.what)}</small></th><td>${mark(v)}</td>`;
      h += s ? `<td><b>${s.about ? "about " : ""}${s.tok}</b> tok/s<small>${esc(s.note)}</small></td>` : `<td class="none">not measured on this size</td>`;
      h += `<td><code>${fit.command(m)}</code></td></tr>\n`;
    }
    h += `</tbody></table></div>\n`;
  }
  h += RULE + `\n<p>Other sizes: ${CARDS.filter((x) => x !== c).map((x) => `<a href="${x}gb.html">${x} GB</a>`).join(" · ")}. Any other GGUF on Hugging Face can be searched, checked for fit and downloaded in FLE Link, in the terminal or in the browser (<code>fle studio</code>); the <a href="../#fit">calculator on the main page</a> takes any size, an Apple Silicon Mac or no GPU.</p>\n`;
  return [path, h + foot];
}

function indexPage(dir, title, desc, crumbName, body) {
  const path = `${dir}/`;
  let h = head(title, desc, path, ld(title, desc, path, [["FLE", ""], [crumbName, path]]));
  h += `<main class="wrap legal doc"><p class="crumb"><a href="../">FLE</a></p>\n<h1>${esc(title)}</h1>\n${body}\n`;
  return [`${dir}/index.html`, h + foot];
}

// The comparison page. Every cell comes from the project's own README or docs at the versions named in VERSIONS (sources in
// COMPARE_SOURCES; the collected quotes with line numbers were checked on 1 Dec 2026). "Not in the docs" says only that, not
// that a thing cannot be done. No speed duel: Ollama was not measured, and the last llama.cpp comparison predates v1.0.
// For FLE 2.0 (Dec 2026) the column is named FLE, and what 2.0 drops from FLE Link 0.1.21 (the tuner) is left out.
const LC = "https://github.com/ggml-org/llama.cpp/blob/v1.1.0/";
const OL = "https://github.com/ollama/ollama/blob/v0.40.19/";
const FL = "https://github.com/sirfyyn/flelink/blob/main/";
const VERSIONS = "llama.cpp v1.1.0 and Ollama v0.40.19 (both 26 Nov 2026), FLE Link 0.1.21 (2 Dec 2026)";
const COMPARE_ROWS = [
  ["Install",
    "Script (curl or PowerShell), winget, Homebrew, MacPorts, Nix, conda-forge, Docker or release binaries",
    "Script or installer on macOS and Windows, script or archive on Linux, Docker",
    "Script (curl or PowerShell) for one package with the engine, a desktop app for macOS, Linux and Windows, Docker"],
  ["Getting a model",
    "Straight from Hugging Face (<code>-hf user/model:quant</code>) or a file (<code>-m</code>)",
    "Its own library at ollama.com; your own GGUF through a Modelfile (<code>FROM</code>) and <code>ollama create</code>",
    "Built-in catalog and recipes (<code>fle run kate-27b-dspine</code>); any GGUF on Hugging Face from the terminal or the browser interface; finds the GGUF files already on disk, Ollama's and LM Studio's included"],
  ["API",
    "OpenAI (chat, completions, responses, embeddings, speech) and Anthropic Messages",
    "Its own API, OpenAI (chat, completions, responses, embeddings, audio) and a subset of Anthropic Messages",
    "OpenAI (chat completions, responses) and Anthropic Messages"],
  ["Draft models (speculative decoding)",
    "Yes, many kinds: EAGLE-3, DFlash, DFlash2, DSpark, MTP, n-gram. You choose and set them",
    "Yes: a draft model or the model's own MTP head (<code>draft_num_predict</code>). Other kinds are not in the docs",
    "Chosen by the recipe: the DSpine head for Kate, DFlash2 for Katy, DSpark for DeepSeek V4.1"],
  ["Mixture-of-experts weights in RAM",
    "Yes: <code>--cpu-moe</code>, <code>--n-cpu-moe N</code>, <code>-ot</code> and a MoE cache",
    "Not in the docs; it splits the whole model between CPU and GPU",
    "Yes: the FLE engine keeps the experts in RAM and the busy ones on the card"],
  ["Fitting your memory",
    "<code>--fit</code>, on by default, fits the options you did not set to the device memory",
    "Picks the context length by VRAM (4k, 32k or 256k) and splits the model across CPU and GPU",
    "Checks the fit before the download and sizes the context to the free memory"],
  ["Interface",
    "A built-in web chat (Llama Chat)",
    "A desktop app for macOS and Windows; web interfaces come from other projects",
    "FLE Link: a terminal interface, a browser interface and a desktop app for macOS, Linux and Windows"],
  ["Licence", "MIT", "MIT", "MIT"],
];
const COMPARE_SOURCES = [
  ["llama.cpp", [[`${LC}README.md`, "README"], [`${LC}tools/server/README.md`, "server options and API"],
    [`${LC}docs/speculative.md`, "speculative decoding"], [`${LC}docs/moe-cache.md`, "MoE cache"],
    ["https://github.com/ggml-org/llama.cpp/blob/master/docs/install.md", "install"]]],
  ["Ollama", [[`${OL}README.md`, "README"], [`${OL}docs/import.mdx`, "importing a GGUF"],
    [`${OL}docs/api/openai-compatibility.mdx`, "OpenAI compatibility"], [`${OL}docs/api/anthropic-compatibility.mdx`, "Anthropic compatibility"],
    [`${OL}docs/modelfile.mdx`, "Modelfile (draft_num_predict)"], [`${OL}docs/context-length.mdx`, "context length"],
    [`${OL}docs/faq.mdx`, "FAQ (CPU/GPU split)"]]],
  ["FLE Link", [[`${FL}README.md`, "README"], [`${FL}docs/HOW-IT-WORKS.md`, "how it works"], [`${FL}docs/RECIPES.md`, "recipes"],
    [`${FL}CHANGELOG.md`, "changelog"]]],
];

function comparePage() {
  const path = "compare/llama-cpp-vs-ollama.html";
  const title = "llama.cpp vs Ollama vs FLE, compared";
  const desc = "llama.cpp, Ollama and FLE compared from their own docs: install, models, API, draft models, experts in RAM, fitting your memory, app, licence.";
  const kate = fit.MEASURED.find((x) => x.id === "kate-27b-dspine" && x.tok > 100);
  let h = head(title, desc, path, ld(title, desc, path, [["FLE", ""], ["llama.cpp vs Ollama", path]]));
  h += `<main class="wrap legal doc"><p class="crumb"><a href="../">FLE</a></p>\n<h1>${esc(title)}</h1>\n`;
  h += `<p>All three run GGUF models on your own computer, all three answer the OpenAI API, and all three are MIT licensed. They differ in who chooses the settings. <b>llama.cpp</b> is the engine and gives you every switch. <b>Ollama</b> wraps an engine in a model library and an app and chooses for you. <b>FLE</b> brings its own engine and the FLE Link app in one package, picks the model, the draft model and the switches from a recipe that was measured, and checks before the download that it fits.</p>\n`;
  h += `<p class="fine">FLE is my project (Max Bitzer), so read this with that in mind. Every cell comes from the project's own README and docs, read at ${VERSIONS}; for FLE, what version 2.0 drops is left out. The links are at the end. "Not in the docs" means it is not described there, not that it cannot be done.</p>\n`;
  h += `<h2>Side by side</h2>\n<div class="fit-scroll"><table class="fit-table"><thead><tr><th scope="col"></th><th scope="col">llama.cpp</th><th scope="col">Ollama</th><th scope="col">FLE</th></tr></thead><tbody>\n`;
  for (const [what, ...cells] of COMPARE_ROWS) h += `<tr><th scope="row">${esc(what)}</th>${cells.map((c) => `<td>${c}</td>`).join("")}</tr>\n`;
  h += `</tbody></table></div>\n`;
  h += `<h2>What runs underneath</h2>\n<p>FLE is one package: the FLE engine, the FLE Link app and a status monitor. The FLE engine is built on llama.cpp: upstream llama.cpp v1.1.0 plus our changes. It needs an NVIDIA card (CUDA); on a Mac (Metal) and on a machine without a GPU, FLE runs plain llama.cpp. Your own llama-server compatible build works too. DeepSeek V4.1 Flash and Rin run on the older 1.2 line of the engine, which keeps the experts in RAM and comes along in the package.</p>\n`;
  h += `<h2>Which one to pick</h2>\n<ul>`;
  h += `<li><b>llama.cpp</b> if you want every switch and the newest model support first. The FLE engine builds on it.</li>`;
  h += `<li><b>Ollama</b> if you want a large model library, a desktop app on a Mac or Windows PC and the many tools that already talk to it.</li>`;
  h += `<li><b>FLE</b> if you want one command that brings settings someone measured, a mixture-of-experts model far bigger than your card, or a draft model set up for you. Looking for an Ollama alternative but keeping your downloads? FLE Link finds the models Ollama and LM Studio already stored.</li>`;
  h += `</ul>\n`;
  h += `<h2>Speed: what we measured, and what not</h2>\n<p>Kate, a 27B model with the DSpine draft head, writes <b>${kate.tok} tokens/s</b>. Measured ${esc(kate.note)}. We have not measured Ollama, and our last comparison with llama.cpp (6 Oct 2026) is older than llama.cpp v1.0, which has since gained <code>--fit</code>, a MoE cache and DSpark and DFlash drafts. So this page shows no head-to-head numbers. <a href="../models/">Every measured model →</a></p>\n`;
  h += `<h2>Sources</h2>\n<ul>${COMPARE_SOURCES.map(([who, links]) => `<li><b>${who}</b>: ${links.map(([u, t]) => `<a href="${u}">${esc(t)}</a>`).join(" · ")}</li>`).join("")}</ul>\n`;
  return [path, h + foot];
}

function allPages() {
  const out = PAGES.map(modelPage).concat(CARDS.map(gpuPage));
  out.push(comparePage());
  // Überschrift „Open Weights“ (Max 07.12., Nr. 1800), die Adresse bleibt /models/
  out.push(indexPage("models", "Local AI models you can run in one command",
    "FLE's models, from a 1B model for any laptop to DeepSeek V4.1 Flash (763B) on one 32 GB GPU: size, measured speed and the command for each.",
    "Models",
    `<p>FLE reads your machine, checks what fits and downloads the model. The FLE engine comes in the same package and runs on an NVIDIA card; on a Mac (Metal) or without a GPU, FLE runs llama.cpp. These are the models of the built-in catalog and recipes; any other GGUF on Hugging Face can be searched, checked for fit and downloaded in FLE Link, in the terminal or in the browser (<code>fle studio</code>), and the GGUF files you already have are found there too.</p>\n<ul class="doc-list">${PAGES.map((p) => `<li><a href="${p.slug}.html"><b>${esc(p.name)}</b></a> ${esc(p.ids.map((id) => model(id).what).join("; "))}</li>`).join("")}</ul>\n<p>Not sure what fits? <a href="../gpu/">Start from your card →</a></p>`));
  out.push(indexPage("gpu", "Which local AI model fits your GPU",
    "Pick your NVIDIA card size (12, 16, 24 or 32 GB) and see which local AI models FLE runs on it, with measured tokens per second and one command.",
    "Your card",
    `<p>FLE checks the memory before it downloads anything. These pages show the same verdict for the common card sizes; the <a href="../#fit">calculator on the main page</a> takes any size, an Apple Silicon Mac or a machine without a GPU.</p>\n<ul class="doc-list">${CARDS.map((c) => `<li><a href="${c}gb.html"><b>${c} GB NVIDIA card</b></a> biggest that fits with 128 GB of RAM: ${esc(biggest(c).title)}</li>`).join("")}</ul>\n<p><a href="../models/">All models →</a></p>`));
  return out;
}

const check = process.argv.includes("--pruefen");
let diff = 0;
for (const [path, html] of allPages()) {
  const file = join(SITE, path);
  if (check) {
    if (!existsSync(file) || readFileSync(file, "utf8") !== html) {
      console.log(`${path}: differs from site/seiten_bauen.mjs (run: node site/seiten_bauen.mjs)`);
      diff++;
    }
  } else {
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, html);
    console.log(path);
  }
}
process.exit(diff ? 1 : 0);
