// The open quant database: reads /data/bench.json (published daily) and draws one row per record, fastest first.
(() => {
  const status = document.getElementById("q-status");
  const table = document.getElementById("q-table");
  const body = table.querySelector("tbody");
  const input = document.getElementById("q");
  let rows = [];

  const el = (tag, text, cls) => {
    const e = document.createElement(tag);
    if (text != null) e.textContent = text;
    if (cls) e.className = cls;
    return e;
  };
  const num = (x, d = 1) => (typeof x === "number" ? x.toFixed(d) : "–");

  function machine(r) {
    const h = r.hardware || {};
    const gpus = (h.gpus || []).map((g) => g.name + (g.vram_gib ? ` ${Math.round(g.vram_gib)} GB` : "")).join(" + ");
    return [gpus || "no GPU", h.ram_gib ? `${Math.round(h.ram_gib)} GB RAM` : "", h.os || ""].filter(Boolean).join(" · ");
  }

  function line(r) {
    const m = r.model || {}, res = r.results || {}, k = res.knowledge || {};
    const tr = el("tr");
    const name = el("th", m.name || "?");
    if (m.file) name.append(el("small", m.file));
    tr.append(name);
    const q = el("td", m.main_type || "–");
    if (m.size_gib) q.append(el("small", `${num(m.size_gib, 1)} GiB`));
    tr.append(q);
    tr.append(el("td", machine(r)));
    const w = el("td");
    w.append(el("b", num(res.decode_tps)), "tok/s");
    if (typeof res.accept === "number") w.append(el("small", `drafts ${Math.round(res.accept * 100)} % accepted`));
    tr.append(w);
    tr.append(el("td", typeof res.prefill_tps === "number" ? `${Math.round(res.prefill_tps)} tok/s` : "–"));
    tr.append(el("td", k.n ? `${k.correct} of ${k.n}` : "–"));
    const e = r.engine || {};
    tr.append(el("td", `${e.fle ? "FLE" : "llama.cpp"} ${e.build || ""}`.trim()));
    tr.dataset.text = [m.name, m.file, m.main_type, machine(r), m.arch].join(" ").toLowerCase();
    return tr;
  }

  function draw() {
    const words = input.value.toLowerCase().split(/\s+/).filter(Boolean);
    let shown = 0;
    for (const tr of rows) {
      const hit = words.every((w) => tr.dataset.text.includes(w));
      tr.hidden = !hit;
      if (hit) shown++;
    }
    status.textContent = rows.length ? `${shown} of ${rows.length} records` : status.textContent;
  }

  fetch("../data/bench.json", { cache: "no-cache" })
    .then((r) => (r.ok ? r.json() : Promise.reject(new Error(r.status))))
    .then((doc) => {
      const recs = (doc.records || []).slice().sort((a, b) => (b.results?.decode_tps || 0) - (a.results?.decode_tps || 0));
      if (!recs.length) {
        status.textContent = "No records yet. Be the first: flelink bench MODEL --share";
        return;
      }
      rows = recs.map(line);
      body.append(...rows);
      table.hidden = false;
      status.textContent = `${recs.length} records, updated ${String(doc.updated || "").replace("T", " ")}`;
      draw();
    })
    .catch(() => {
      status.textContent = "No records yet. Be the first: flelink bench MODEL --share";
    });
  input.addEventListener("input", draw);
})();
