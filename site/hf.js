// "Any model on Hugging Face" on flelink.run: the search FLE Link itself runs (in the terminal and in the Studio), ported
// so the page finds the same repos and the same files. Source: crates/flelink-api/src/hf.rs (search, tree, parse_repo,
// quant_label, gguf_groups). tests/site-hf.test.mjs repeats the Rust tests against this file; when hf.rs changes, change
// it here and there.
//
// Nothing here runs on its own. The page calls search() and files() only after the visitor asks for it; both go from the
// browser straight to huggingface.co (its public API, no token, no cookie).
(function (root) {
  "use strict";
  const HF = "https://huggingface.co";
  const SPLIT = /^(.+)-(\d{5})-of-(\d{5})\.gguf$/i;
  const QUANT = "(?:^|[-_.])((?:UD-)?(?:I?Q\\d(?:_[A-Z0-9]+)*|BF16|F16|F32|MXFP4(?:_MOE)?|TQ\\d_\\d)(?:-REAP\\d+)?)(?:$|[-_.])";

  // hf.rs search: GGUF repos only, most downloaded first.
  function searchUrl(query, limit) {
    const p = new URLSearchParams({ search: query, filter: "gguf", sort: "downloads", direction: "-1", limit: String(limit) });
    return `${HF}/api/models?${p}`;
  }

  // hf.rs tree: every file of a repo; the API pages the answer and names the next page in the Link header.
  function treeUrl(repo, revision) {
    return `${HF}/api/models/${repo}/tree/${encodeURIComponent(revision || "main")}?recursive=true&expand=false`;
  }

  function nextLink(header) {
    const m = /<([^>]+)>;\s*rel="next"/.exec(header || "");
    return m ? m[1] : null;
  }

  // hf.rs parse_repo: `owner/name`, a huggingface.co URL or `hf.co/owner/name:Q4_K_M` → {repo, revision, hint}, or null.
  function parseRepo(text) {
    let t = String(text || "").trim().replace(/^\/+|\/+$/g, "").replace(/^(https?:\/\/)?(www\.)?(huggingface\.co|hf\.co)\//, "");
    let hint = "";
    const colon = t.indexOf(":");
    if (colon > 0 && t.slice(0, colon).includes("/")) {
      hint = t.slice(colon + 1);
      t = t.slice(0, colon);
    }
    const m = /^([^/]+\/[^/]+)(?:\/(?:tree|blob|resolve)\/([^/]+)(?:\/(.*))?)?$/.exec(t);
    if (!m || !/^[A-Za-z0-9][\w.-]*\/[\w.-]+$/.test(m[1])) return null;
    return { repo: m[1], revision: m[2] || "main", hint: hint || m[3] || "" };
  }

  // hf.rs quant_label: the last quantisation label in a file name, without the split suffix; the whole stem if there is none.
  function quantLabel(filename) {
    const stem = filename.replace(SPLIT, "$1").replace(/\.gguf$/i, "");
    const re = new RegExp(QUANT, "gi");
    let last = null;
    let at = 0;
    for (;;) {
      re.lastIndex = at;
      const m = re.exec(stem);
      if (!m) break;
      last = m[1].toUpperCase();
      // the separator after a label may start the next one: go on right behind the label, not behind the separator
      at = m.index + (/^[-_.]/.test(m[0]) ? 1 : 0) + m[1].length;
      if (at >= stem.length) break;
    }
    return last === null ? stem : last;
  }

  // hf.rs gguf_groups: what can be downloaded as one model. Split parts belong together; projectors and MTP heads are
  // marked and come last. Model files are sorted by size; a hint (a quantisation or a folder) moves its groups to the top.
  function ggufGroups(files, hint) {
    const order = [];
    const groups = new Map();
    for (const f of files || []) {
      const path = String(f.path || "");
      const name = path.split("/").pop();
      if (!name.toLowerCase().endsWith(".gguf")) continue;
      const cut = path.lastIndexOf("/");
      const folder = cut < 0 ? "" : path.slice(0, cut);
      const split = SPLIT.exec(name);
      const key = split ? `${folder}/${split[1]}` : path;
      const low = name.toLowerCase();
      const kind = low.includes("mmproj") ? "mmproj" : low.startsWith("mtp-") ? "draft" : "model";
      if (!groups.has(key)) {
        order.push(key);
        groups.set(key, { key, name: quantLabel(name), kind, files: [], size: 0 });
      }
      const size = Number.isFinite(f.size) ? f.size : Number.isFinite(f.lfs && f.lfs.size) ? f.lfs.size : 0;
      const g = groups.get(key);
      g.files.push({ path, size });
      g.size += Number.isFinite(f.size) ? f.size : 0;
    }
    const rank = (g) => (g.kind !== "model" ? 1 : 0);
    let out = order.map((k) => groups.get(k));
    out = out.map((g, i) => [g, i]).sort((a, b) => rank(a[0]) - rank(b[0]) || a[0].size - b[0].size || a[1] - b[1]).map((x) => x[0]);
    for (const g of out) {
      g.files.sort((a, b) => (a.path < b.path ? -1 : a.path > b.path ? 1 : 0));
      g.first = g.files[0].path;
      g.parts = g.files.length;
    }
    if (hint) {
      const h = hint.toLowerCase();
      const miss = (g) => (g.key.toLowerCase().includes(h) || g.name.toLowerCase().includes(h) ? 0 : 1);
      out = out.map((g, i) => [g, i]).sort((a, b) => miss(a[0]) - miss(b[0]) || rank(a[0]) - rank(b[0]) || a[1] - b[1]).map((x) => x[0]);
    }
    return out;
  }

  // What the page lists as a model: the model groups without importance matrices. A file named `imatrix….gguf` is a GGUF
  // too, and gguf_groups, like the program, counts it as a model. Only the start of the file name decides: a model
  // quantised with a matrix may carry the word further back (…-iMatrix-NVFP4.gguf).
  function modelFiles(groups) {
    return (groups || []).filter((g) => g.kind === "model" && g.size > 0 && !/(^|\/)imatrix[^/]*$/i.test(g.key));
  }

  // The page's pick for a machine. `verdict(size)` is fit.js fitAny for the visitor's machine ("fits", "tight", "too big").
  // Like the program's search (tui.rs pick_group) Q4_K_M comes first, here also under a prefix (Unsloth's UD-Q4_K_M).
  // Then the largest quantised file that fits; the unquantised ones (BF16, F16, F32) only when nothing else does. What is
  // tight comes after everything that fits.
  function choose(groups, verdict) {
    const models = modelFiles(groups).map((g) => ({ g, fit: verdict(g.size), raw: /^(BF16|F16|F32)$/i.test(g.name) }));
    const largest = (fit, raw) => models.filter((x) => x.fit === fit && x.raw === raw).sort((a, b) => b.g.size - a.g.size)[0] || null;
    const q4 = (exact) => models.find((x) => x.fit === "fits" && (exact ? /^Q4_K_M$/i : /(^|-)Q4_K_M$/i).test(x.g.name));
    const pick = q4(true) || q4(false) || largest("fits", false) || largest("fits", true) || largest("tight", false) || largest("tight", true);
    return pick ? { group: pick.g, fit: pick.fit } : null;
  }

  // One request, read as JSON. An error carries what a person can do about it (the wording of hf.rs get_json).
  async function getJson(url, fetchFn) {
    let r;
    try {
      r = await fetchFn(url, { headers: { Accept: "application/json" }, credentials: "omit", referrerPolicy: "no-referrer" });
    } catch (e) {
      throw new Error("Hugging Face could not be reached");
    }
    if (!r.ok) {
      // the Hub answers 401 for a repo that does not exist as well, so a typo and a gated repo look the same from here
      const why = { 401: "not found, or gated or private (those need a Hugging Face account)", 403: "not allowed", 404: "not found", 429: "too many requests, try again in a few minutes" }[r.status];
      throw new Error(why || `Hugging Face answered ${r.status}`);
    }
    return { data: await r.json(), link: r.headers.get("Link") || "" };
  }

  // hf.rs search → [{id, downloads, likes, updated}]
  async function search(query, limit, fetchFn) {
    const { data } = await getJson(searchUrl(query, limit), fetchFn || root.fetch.bind(root));
    return (Array.isArray(data) ? data : []).filter((d) => d && typeof d.id === "string" && d.id)
      .map((d) => ({ id: d.id, downloads: d.downloads || 0, likes: d.likes || 0, updated: d.lastModified || null }));
  }

  // hf.rs tree → the files of a repo. At most `pages` pages (a repo with thousands of files is not a model to pick here).
  async function files(repo, revision, fetchFn, pages) {
    const get = fetchFn || root.fetch.bind(root);
    let url = treeUrl(repo, revision);
    const out = [];
    for (let i = 0; url && i < (pages || 5); i += 1) {
      const { data, link } = await getJson(url, get);
      for (const f of Array.isArray(data) ? data : []) if (f && f.type === "file") out.push(f);
      url = nextLink(link);
    }
    return out;
  }

  const api = { HF, searchUrl, treeUrl, nextLink, parseRepo, quantLabel, ggufGroups, modelFiles, choose, search, files };
  if (typeof module !== "undefined" && module.exports) module.exports = api;
  else root.FLEHF = api;
})(typeof window !== "undefined" ? window : globalThis);
