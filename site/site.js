// Small things only: the install tabs, the copy buttons, "your machine" (with fit.js) and the engine slot.
// The recordings are played by player.js. The page reads fine without any of it.
(() => {
  const still = matchMedia("(prefers-reduced-motion: reduce)").matches;

  // install command: macOS/Linux or Windows; Windows visitors start on their tab. Every copy of the command on the page
  // follows the tab (hero and the closing call).
  const cmds = [...document.querySelectorAll("code[data-unix]")];
  const tabs = [...document.querySelectorAll("[data-os]")];
  const pick = (os) => {
    tabs.forEach((t) => t.setAttribute("aria-selected", String(t.dataset.os === os)));
    cmds.forEach((c) => (c.textContent = c.dataset[os]));
  };
  tabs.forEach((t) => t.addEventListener("click", () => pick(t.dataset.os)));
  if (/Windows/.test(navigator.userAgent)) pick("win");

  document.querySelectorAll("[data-copy]").forEach((b) => b.addEventListener("click", async () => {
    const text = document.querySelector(b.dataset.copy).textContent;
    try {
      await navigator.clipboard.writeText(text);
      b.textContent = "Copied";
    } catch {
      const r = document.createRange();
      r.selectNodeContents(document.querySelector(b.dataset.copy));
      getSelection().removeAllRanges();
      getSelection().addRange(r);
      b.textContent = "Selected";
    }
    setTimeout(() => (b.textContent = "Copy"), 1600);
  }));

  // "What runs on your machine?": two choices, the verdict from fit.js (the program's own rule), a speed only where one
  // was measured on that hardware. The table in the page is the answer for the machine everything was measured on.
  const form = document.querySelector("[data-fit]");
  const F = window.FLEFit;
  if (form && F) {
    const rows = document.getElementById("fit-rows");
    const big = document.getElementById("fit-b");
    const what = document.getElementById("fit-what");
    const nameEl = document.getElementById("fit-name"), tokEl = document.getElementById("fit-tok"), cmdEl = document.getElementById("fit-cmd");
    const anySize = document.getElementById("any-size");
    const anyOut = document.getElementById("any-out");
    const PARAMS = { "llama-3.2-1b": 1, "katy-27b-dflash": 27, "kate-27b-dspine": 27, "muse-glimmer-1.5-30b": 30, "muse-glimmer-1.5-30b-nvfp4": 30, "tess-35b-a3b": 35, "tess-35b-a3b-32gb-fast": 35, "tess-35b-a3b-24gb": 35, "tess-35b-a3b-16gb": 35, "qwen4-35b-a3b-ista": 35, "swift-qwen4-35b-a3b": 35, "fle-iq3-m": 125, "deepseek-v41-ista-dspark": 763, "rin-deepseek-v41-dspark": 763 };
    const WORD = { fits: "fits", tight: "tight: runs, slower", "too big": "too big", "no engine": "needs an NVIDIA card" };
    const CLS = { fits: "v-fits", tight: "v-tight", "too big": "v-big", "no engine": "v-none" };
    const esc = (s) => s.replace(/[&<>]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;" })[c]);
    const num = (x) => (Number.isInteger(x) ? String(x) : x.toFixed(1));
    const badge = (fit) => `<span class="v ${CLS[fit]}">${WORD[fit]}</span>`;

    const machine = () => {
      const [vendor, gpu] = form.elements.gpu.value.split(":");
      return { m: F.machine(vendor, Number(gpu), Number(form.elements.ram.value)), vendor, gpu: Number(gpu), ram: Number(form.elements.ram.value) };
    };

    const costEl = document.getElementById("fit-cost");
    const heroFit = document.getElementById("hero-fit");
    const guessEl = document.getElementById("fit-guess");
    const gbText = (b) => { const x = b / 1e9; return x >= 10 ? x.toFixed(0) : x.toFixed(1); };
    const timeText = (min) => (min >= 90 ? (min / 60).toFixed(1) + " h" : min + " min");
    let guessed = null;

    // The browser names its GPU (WebGL). Read here, used here, sent nowhere. Only a name we know changes the sentence.
    try {
      const gl = document.createElement("canvas").getContext("webgl");
      const ext = gl && gl.getExtension("WEBGL_debug_renderer_info");
      // a phone names an Apple or Arm GPU too, and FLE Link does not run there: no guess
      const phone = /iPhone|iPad|Android/i.test(navigator.userAgent);
      const g = ext && !phone ? F.guessGpu(gl.getParameter(ext.UNMASKED_RENDERER_WEBGL)) : null;
      const opt = g && form.elements.gpu.querySelector(`option[value="${g.vendor}:${g.gpu}"]`);
      if (opt) {
        form.elements.gpu.value = opt.value;
        form.elements.ram.value = String(g.ram);
        guessed = g;
        guessEl.textContent = `Guessed from your browser: ${g.label}. Nothing is sent; change it if it is wrong.`;
        guessEl.hidden = false;
      }
    } catch (e) { /* no WebGL: the sentence keeps its default */ }

    const render = () => {
      const { m, vendor, gpu, ram } = machine();
      const cands = [];
      rows.innerHTML = F.MODELS.map((model) => {
        const v = F.verdict(model, m);
        const s = v.fit === "fits" || v.fit === "tight" ? F.speed(model.id, m) : null;
        // on request only (fit.js `onRequest`: Muse, the fast Tess file): a row in the table, never the first suggestion
        if ((v.fit === "fits" || v.fit === "tight") && !model.onRequest) cands.push({ model, s, fit: v.fit });
        const speed = s
          ? `<b>${s.about ? "~" : ""}${num(s.tok)}</b> tok/s<small>${esc(s.note)}</small>`
          : v.fit === "fits" || v.fit === "tight" ? "not measured on this size" : "";
        return `<tr class="${v.fit === "fits" || v.fit === "tight" ? "" : "off"}"><th scope="row">${esc(model.title)}<small>${esc(model.what)}</small></th>` +
          `<td>${badge(v.fit)}${v.why ? `<small>${esc(v.why)}</small>` : ""}</td>` +
          `<td class="${s ? "" : "none"}">${speed}</td><td><code>${F.command(model)}</code></td></tr>`;
      }).join("");

      // The same model the program suggests first (crates/flelink/src/tui/pick.rs `recommended`, pick.js): among the recipes
      // measured with `requires` that fit well and download less than 60 GB, the highest GPU requirement wins, then the
      // higher RAM requirement, then the bigger file; without one, the smallest model that fits. Not the biggest model:
      // that named a 763B model for a 32 GB card where the program suggests Tess (Max, 13 Dec 2026).
      const good = cands.filter((c) => c.fit === "fits");
      const measured = good.filter((c) => c.model.requires && c.model.size < 60e9);
      measured.sort((a, b) => ((b.model.requires.vram_gib || 0) - (a.model.requires.vram_gib || 0)) ||
        ((b.model.requires.ram_gib || 0) - (a.model.requires.ram_gib || 0)) || (b.model.size - a.model.size));
      const smallest = (list) => list.slice().sort((a, b) => a.model.size - b.model.size)[0] || null;
      const best = measured[0] || smallest(good) || smallest(cands);
      const name = vendor === "apple" ? `Apple Silicon with ${ram} GB` : vendor === "none" ? `no GPU and ${ram} GB RAM` : `an NVIDIA card with ${gpu} GB and ${ram} GB RAM`;
      // the scene: a huge number, the model, its speed where one was measured, the command; and the cubes (cubes.js):
      // a pile as big as the model, a card as big as the memory the GPU may use
      const cardGib = Math.round(m.gpu / F.GIB);
      if (best) {
        big.textContent = (PARAMS[best.model.id] || "?") + "B";
        nameEl.textContent = best.model.title;
        tokEl.innerHTML = best.s ? `<b>${best.s.about ? "~" : ""}${num(best.s.tok)}</b> tok/s, measured on this hardware` : "Nobody has measured this size yet.";
        cmdEl.textContent = F.command(best.model);
        what.textContent = `What FLE Link suggests first on ${name}${best.fit === "tight" ? " (tight: runs, slower)" : ""}. Bigger ones that fit are in the list below.` + (best.s ? " " + best.s.note + "." : "");
        // what it costs before it runs: the download, how long at a common home line, and what stays on the disk
        const d = F.download(best.model);
        const all = `${gbText(d.main + d.extra)} GB to download, about ${timeText(F.minutes(d.main + d.extra, 100))} at 100 Mbit/s`;
        costEl.textContent = d.extra
          ? `${all}: ${gbText(d.main)} GB for the model, ${gbText(d.extra)} GB ${best.model.extraWhat || "that stay on the disk (the n-gram table)"}.`
          : `${all}.`;
        costEl.hidden = false;
        // the hero's line: only for a machine the browser named, so it never claims to know what it guessed
        if (guessed) {
          // the browser's name only while the sentence still says that machine; after a change, the machine chosen
          const same = vendor === guessed.vendor && (vendor === "apple" || gpu === guessed.gpu);
          const chosen = vendor === "apple" ? "Apple Silicon" : vendor === "none" ? "a computer without a GPU" : `a ${gpu} GB NVIDIA card`;
          document.getElementById("hero-fit-on").textContent = same
            ? `On your ${vendor === "apple" ? guessed.label : `${guessed.label} (${gpu} GB)`}:`
            : `On ${chosen}:`;
          document.getElementById("hero-fit-model").textContent = best.model.title;
          document.getElementById("hero-fit-tok").textContent = best.s ? `, ${best.s.about ? "~" : ""}${num(best.s.tok)} tok/s` : "";
          heroFit.hidden = false;
        }
        if (window.FLECubes) window.FLECubes.fit(Math.max(1, Math.round(best.model.size / F.GIB)), cardGib);
      } else {
        big.textContent = "–";
        nameEl.textContent = "None of the five";
        tokEl.textContent = "A smaller GGUF may fit: open the list below and try a size.";
        cmdEl.textContent = "fle models";
        costEl.hidden = true;
        heroFit.hidden = true;
        what.textContent = `Nothing in the catalog fits on ${name}.`;
        if (window.FLECubes) window.FLECubes.fit(0, cardGib);
      }
      any(m);
    };

    const any = (m) => {
      const gb = parseFloat(anySize.value);
      if (!(gb > 0)) { anyOut.textContent = "enter a size"; return; }
      const fit = F.fitSize(gb * F.GIB, false, m || machine().m);
      anyOut.innerHTML = `needs about ${num(Math.round(gb * 12.5) / 10)} GB: ${badge(fit)}`;
    };

    // "Any other model: search Hugging Face" (hf.js, the program's own search). One request for the search, one per repo
    // for its files, all only after the visitor pressed Search. The verdict is the rule the Studio applies to any GGUF, for
    // the machine chosen above; changing the machine re-reads what is already there and asks nobody. Everything that comes from the Hub is written
    // as text, never as HTML.
    const H = window.FLEHF;
    const hfForm = document.querySelector("[data-hf]");
    const hfOut = document.getElementById("hf-out");
    const HITS = 12; // like the search in the terminal (tui.rs)
    const hf = { run: 0, query: "", hits: [], repos: new Map(), note: "" };
    const el = (tag, attrs, ...kids) => {
      const e = document.createElement(tag);
      for (const [k, v] of Object.entries(attrs || {})) if (v !== null && v !== undefined && v !== false) e.setAttribute(k, v === true ? "" : v);
      for (const k of kids) if (k !== null && k !== undefined && k !== false) e.append(k);
      return e;
    };
    const gb = (bytes) => { const x = bytes / 1e9; return x >= 100 ? String(Math.round(x)) : x >= 1 ? x.toFixed(1) : x.toFixed(2); };
    const count = (n) => (n >= 1e6 ? (n / 1e6).toFixed(1).replace(/\.0$/, "") + "M" : n >= 1e3 ? Math.round(n / 1e3) + "k" : String(n));
    const mark = (fit) => el("span", { class: "v " + CLS[fit] }, WORD[fit]);

    const hfRow = (hit, m) => {
      const repo = hf.repos.get(hit.id);
      const name = el("th", { scope: "row" }, el("a", { href: `${H.HF}/${hit.id}`, rel: "noopener" }, hit.id),
        hit.downloads ? el("small", null, `${count(hit.downloads)} downloads last month`) : null);
      if (!repo || repo.state === "loading") return el("tr", null, name, el("td", { class: "none", colspan: "2" }, "looking at its files …"));
      if (repo.state === "error") return el("tr", { class: "off" }, name, el("td", { class: "none", colspan: "2" }, repo.error));
      const models = H.modelFiles(repo.groups);
      if (!models.length) return el("tr", { class: "off" }, name, el("td", { class: "none", colspan: "2" }, "no GGUF model file in this repo"));
      // the Studio's rule for any GGUF (fit.js fitAny): the file plus 4 GiB, against RAM and GPU memory together
      const verdictOf = (size) => F.fitAny(size, m);
      const needs = (size) => gb(size + 4 * F.GIB);
      const pick = H.choose(repo.groups, verdictOf);
      const smallest = models[0];
      const best = pick
        ? el("td", null, mark(pick.fit), el("small", null, `${pick.group.name}, ${gb(pick.group.size)} GB${pick.group.parts > 1 ? ` in ${pick.group.parts} parts` : ""}; needs about ${needs(pick.group.size)} GB of memory`))
        : el("td", null, mark("too big"), el("small", null, `the smallest file, ${smallest.name}, is ${gb(smallest.size)} GB and needs about ${needs(smallest.size)} GB of memory`));
      const list = el("ul", { class: "hf-files" }, ...models.map((g) => el("li", { class: pick && g === pick.group ? "pick" : null },
        el("code", null, g.name), ` ${gb(g.size)} GB `, mark(verdictOf(g.size)))));
      const extra = repo.groups.length - models.length;
      const all = el("td", null, el("details", null, el("summary", null, `${models.length} ${models.length === 1 ? "file" : "files"}`), list,
        extra ? el("small", null, `plus ${extra} helper ${extra === 1 ? "file" : "files"} (vision projector, draft head or importance matrix)`) : null));
      return el("tr", { class: pick ? null : "off" }, name, best, all);
    };

    const hfRender = () => {
      if (!hfOut || hfOut.hidden) return;
      const { m } = machine();
      const open = new Set([...hfOut.querySelectorAll("details[open]")].map((d) => d.closest("tr").dataset.repo));
      hfOut.replaceChildren();
      if (hf.note) hfOut.append(el("p", { class: "hf-msg" }, hf.note));
      if (!hf.hits.length) return;
      const body = el("tbody");
      for (const hit of hf.hits) {
        const tr = hfRow(hit, m);
        tr.dataset.repo = hit.id;
        if (open.has(hit.id)) tr.querySelector("details")?.setAttribute("open", "");
        body.append(tr);
      }
      hfOut.append(
        el("div", { class: "fit-scroll" }, el("table", { class: "fit-table hf-table" },
          el("thead", null, el("tr", null, el("th", { scope: "col" }, "On Hugging Face"), el("th", { scope: "col" }, "The file for this machine"), el("th", { scope: "col" }, "Every file"))), body)),
        el("p", { class: "hf-how" }, "To get one: run ", el("code", null, "flelink"), " and choose “Search Hugging Face”, or open ", el("code", null, "flelink studio"),
          ", Models, “Any GGUF from Hugging Face”, and paste the name. Nobody has measured a speed for these on this page."));
    };

    const hfLoad = async (run, id, revision, hint) => {
      hf.repos.set(id, { state: "loading" });
      try {
        const groups = H.ggufGroups(await H.files(id, revision), hint || "");
        hf.repos.set(id, { state: "ready", groups });
      } catch (e) {
        hf.repos.set(id, { state: "error", error: e.message });
      }
      if (run === hf.run) hfRender();
    };

    const hfSearch = async (text) => {
      const q = text.trim();
      const run = ++hf.run;
      hfOut.hidden = false;
      hf.hits = [];
      hf.note = "";
      if (!q) { hf.note = "Type a model name first."; hfRender(); return; }
      hf.query = q;
      const direct = H.parseRepo(q); // owner/name or a link: straight to its files, no search
      const button = hfForm.querySelector("button");
      button.disabled = true;
      try {
        if (direct) hf.hits = [{ id: direct.repo, downloads: 0 }];
        else {
          hf.note = "Searching Hugging Face …";
          hfRender();
          const hits = await H.search(q, HITS);
          if (run !== hf.run) return;
          hf.hits = hits;
          hf.note = hits.length ? "" : `Hugging Face has no GGUF model for “${q}”.`;
        }
        hfRender();
        // the files of every hit, four repos at a time; a repo looked at before is not asked again
        const todo = hf.hits.filter((h) => direct || hf.repos.get(h.id)?.state !== "ready");
        const worker = async () => {
          for (let h = todo.shift(); h && run === hf.run; h = todo.shift()) await hfLoad(run, h.id, direct ? direct.revision : "main", direct ? direct.hint : "");
        };
        await Promise.all([worker(), worker(), worker(), worker()]);
      } catch (e) {
        if (run === hf.run) { hf.note = `${e.message}. The size field below still works: type the size of the file.`; hfRender(); }
      } finally {
        if (run === hf.run) button.disabled = false;
      }
    };

    // the search needs fitAny (fit.js from the same version); an old fit.js from the browser cache has none
    if (H && hfForm && hfOut && window.fetch && typeof F.fitAny === "function") {
      hfForm.hidden = false;
      hfForm.addEventListener("submit", (e) => { e.preventDefault(); hfSearch(hfForm.elements.q.value); });
    }

    form.addEventListener("change", () => { render(); hfRender(); });
    anySize.addEventListener("input", () => any());
    render();
  }

  // fade in: what carries .rv appears when it scrolls into view (style.css hides it only under html.js)
  const rv = [...document.querySelectorAll(".rv")];
  if (still || !("IntersectionObserver" in window)) rv.forEach((el) => el.classList.add("in"));
  else {
    const io = new IntersectionObserver((es) => es.forEach((e) => { if (e.isIntersecting) { e.target.classList.add("in"); io.unobserve(e.target); } }), { threshold: 0.12 });
    rv.forEach((el) => io.observe(el));
  }

  // the engine slot: the layer stays, the engine underneath changes
  const engines = [...document.querySelectorAll("#engines .engine")];
  if (engines.length && !still) {
    let i = 0;
    setInterval(() => {
      engines[i].classList.remove("on");
      i = (i + 1) % engines.length;
      engines[i].classList.add("on");
    }, 2400);
  }
})();
