// The Hugging Face search on flelink.run (site/hf.js) must find and group files like the program. These are the Rust tests
// of crates/flelink-api/src/hf.rs, repeated against the page's copy, and the page's own pick for a machine.
//   node --test tests/site-hf.test.mjs
import { test } from "node:test";
import assert from "node:assert/strict";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const hf = require("../site/hf.js");
const fit = require("../site/fit.js");
const { parseRepo, quantLabel, ggufGroups, choose, searchUrl, treeUrl, nextLink, search, files } = hf;

test("repo forms (hf.rs repo_forms)", () => {
  assert.deepEqual(parseRepo("owner/name"), { repo: "owner/name", revision: "main", hint: "" });
  assert.deepEqual(parseRepo("https://huggingface.co/owner/name/tree/dev/sub"), { repo: "owner/name", revision: "dev", hint: "sub" });
  assert.deepEqual(parseRepo("hf.co/owner/name:Q4_K_M"), { repo: "owner/name", revision: "main", hint: "Q4_K_M" });
  assert.equal(parseRepo("not a repo"), null);
  assert.equal(parseRepo("qwen"), null);
  assert.equal(parseRepo(""), null);
});

test("labels and groups (hf.rs labels_and_groups)", () => {
  assert.equal(quantLabel("Model-UD-IQ2_XXS-00001-of-00003.gguf"), "UD-IQ2_XXS");
  assert.equal(quantLabel("Llama-3.2-1B-Instruct-Q4_K_M.gguf"), "Q4_K_M");
  assert.equal(quantLabel("mmproj-model-f16.gguf"), "F16");
  const list = [
    { path: "Q2/m-Q2_K-00002-of-00002.gguf", size: 5, lfs: { oid: "b", size: 5 } },
    { path: "Q2/m-Q2_K-00001-of-00002.gguf", size: 4, lfs: { oid: "a", size: 4 } },
    { path: "m-Q8_0.gguf", size: 20 },
    { path: "mmproj-m-f16.gguf", size: 1 },
    { path: "README.md", size: 1 },
  ];
  const g = ggufGroups(list, "");
  assert.equal(g.length, 3);
  assert.equal(g[0].name, "Q2_K");
  assert.equal(g[0].parts, 2);
  assert.equal(g[0].size, 9);
  assert.equal(g[0].first, "Q2/m-Q2_K-00001-of-00002.gguf");
  assert.equal(g[2].kind, "mmproj");
  assert.equal(ggufGroups(list, "q8")[0].name, "Q8_0");
});

test("labels the page meets on the Hub", () => {
  assert.equal(quantLabel("Llama-3.2-1B-Instruct-f16.gguf"), "F16");
  assert.equal(quantLabel("Llama-3.2-1B-Instruct-Q4_0_4_4.gguf"), "Q4_0_4_4");
  assert.equal(quantLabel("model-IQ4_XS.gguf"), "IQ4_XS");
  assert.equal(quantLabel("Qwen3.8-27B-Q5_K_M-00001-of-00002.gguf"), "Q5_K_M");
  assert.equal(quantLabel("just-a-name.gguf"), "just-a-name");
  assert.equal(ggufGroups([{ path: "mtp-head.gguf", size: 3 }, { path: "m-Q4_K_M.gguf", size: 9 }], "")[1].kind, "draft");
});

test("the same addresses as the program", () => {
  assert.equal(searchUrl("llama 3", 12), "https://huggingface.co/api/models?search=llama+3&filter=gguf&sort=downloads&direction=-1&limit=12");
  assert.equal(treeUrl("owner/name"), "https://huggingface.co/api/models/owner/name/tree/main?recursive=true&expand=false");
  assert.equal(treeUrl("owner/name", "dev/x"), "https://huggingface.co/api/models/owner/name/tree/dev%2Fx?recursive=true&expand=false");
  assert.equal(nextLink('<https://huggingface.co/api/models/o/n/tree/main?cursor=abc>; rel="next"'), "https://huggingface.co/api/models/o/n/tree/main?cursor=abc");
  assert.equal(nextLink(""), null);
});

test("the page's pick: Q4_K_M when it fits, else the largest that fits, else the largest that is tight", () => {
  const G = fit.GIB;
  const groups = ggufGroups([
    { path: "m-Q2_K.gguf", size: 3 * G },
    { path: "m-Q4_K_M.gguf", size: 5 * G },
    { path: "m-Q8_0.gguf", size: 9 * G },
    { path: "m-f16.gguf", size: 16 * G },
    { path: "mmproj-m-f16.gguf", size: 1 * G },
  ], "");
  const on = (m) => choose(groups, (size) => fit.fitAny(size, m));
  // 24 GB card, 32 GB RAM (46 GiB usable): the larger files would fit too, Q4_K_M is the one to take
  assert.equal(on(fit.machine("nvidia", 24, 32)).group.name, "Q4_K_M");
  // 8 GB card, 16 GB RAM (18 GiB usable): Q4_K_M needs 9 → fits
  assert.deepEqual([on(fit.machine("nvidia", 8, 16)).group.name, on(fit.machine("nvidia", 8, 16)).fit], ["Q4_K_M", "fits"]);
  // no GPU, 10 GB RAM (7.5 GiB usable): Q2_K needs 7 → tight; nothing fits
  assert.deepEqual([on(fit.machine("none", 0, 10)).group.name, on(fit.machine("none", 0, 10)).fit], ["Q2_K", "tight"]);
  // no GPU, 8 GB RAM (6 GiB usable): even the smallest needs 7
  assert.equal(on(fit.machine("none", 0, 8)), null);
  // a repo without a Q4_K_M: the largest quantised file that fits (16 GB card, 32 GB RAM: 38 GiB usable); F16 would fit
  // too (needs 20) but is not what anybody runs
  const noQ4 = groups.filter((g) => g.name !== "Q4_K_M");
  assert.equal(choose(noQ4, (size) => fit.fitAny(size, fit.machine("nvidia", 16, 32))).group.name, "Q8_0");
  // only unquantised files in the repo: then one of those
  assert.equal(choose(groups.filter((g) => g.name === "F16"), () => "fits").group.name, "F16");
  // nothing fits at all, and the projector is never the pick
  assert.equal(choose(groups, () => "too big"), null);
  assert.equal(choose(groups.filter((g) => g.kind !== "model"), () => "fits"), null);
});

test("the page's pick on a repo as Unsloth names its files (seen on the Hub, 1 Dec 2026)", () => {
  const G = 1e9;
  const groups = ggufGroups([
    { path: "imatrix_unsloth.gguf", size: 0.01 * G },
    { path: "M-UD-IQ1_S.gguf", size: 6.2 * G },
    { path: "M-UD-Q4_K_M.gguf", size: 16.6 * G },
    { path: "M-UD-Q8_K_XL.gguf", size: 31.5 * G },
    { path: "BF16/M-BF16-00001-of-00002.gguf", size: 30 * G },
    { path: "BF16/M-BF16-00002-of-00002.gguf", size: 24.7 * G },
  ], "");
  // the importance matrix is a GGUF, and the program's grouping calls it a model; the page does not list it
  assert.equal(groups[0].name, "imatrix_unsloth");
  assert.deepEqual(hf.modelFiles(groups).map((g) => g.name), ["UD-IQ1_S", "UD-Q4_K_M", "UD-Q8_K_XL", "BF16"]);
  const on = (m) => choose(groups, (size) => fit.fitAny(size, m));
  // 32 GB card, 128 GB RAM: everything fits, also the 54.7 GB BF16; the pick is the Q4_K_M under its prefix
  assert.equal(on(fit.machine("nvidia", 32, 128)).group.name, "UD-Q4_K_M");
  // a plain Q4_K_M next to it wins
  const both = ggufGroups([{ path: "M-UD-Q4_K_M.gguf", size: 16.6 * G }, { path: "M-Q4_K_M.gguf", size: 16.5 * G }], "");
  assert.equal(choose(both, () => "fits").group.name, "Q4_K_M");
  // 8 GB card, 16 GB RAM (18 GiB usable): only the smallest fits
  assert.equal(on(fit.machine("nvidia", 8, 16)).group.name, "UD-IQ1_S");
  // no GPU, 8 GB RAM: nothing, and the matrix does not count as "the smallest file"
  assert.equal(on(fit.machine("none", 0, 8)), null);
  assert.equal(hf.modelFiles(groups)[0].name, "UD-IQ1_S");
  // a model quantised with a matrix is a model; a matrix in a folder is not
  const named = ggufGroups([{ path: "Qwen3.8-27B-iMatrix-NVFP4-MTP.gguf", size: 17.1 * G }, { path: "extra/imatrix-qwen.gguf", size: 0.02 * G }], "");
  assert.deepEqual(hf.modelFiles(named).map((g) => g.first), ["Qwen3.8-27B-iMatrix-NVFP4-MTP.gguf"]);
});

test("search and files: one request each, pages followed, errors a person can read", async () => {
  const seen = [];
  const answer = (status, body, link = "") => ({ ok: status >= 200 && status < 300, status, json: async () => body, headers: { get: (k) => (k === "Link" ? link : null) } });
  const fake = (pages) => async (url, opt) => {
    seen.push([url, opt.credentials, opt.referrerPolicy]);
    return pages[url] || answer(404, {});
  };
  const hits = await search("llama", 3, fake({
    [searchUrl("llama", 3)]: answer(200, [{ id: "a/b-GGUF", downloads: 7, likes: 1, lastModified: "2026-01-01T00:00:00.000Z" }, { id: "" }, null]),
  }));
  assert.deepEqual(hits, [{ id: "a/b-GGUF", downloads: 7, likes: 1, updated: "2026-01-01T00:00:00.000Z" }]);
  assert.deepEqual(seen[0].slice(1), ["omit", "no-referrer"]);

  const second = "https://huggingface.co/api/models/a/b-GGUF/tree/main?cursor=2";
  const list = await files("a/b-GGUF", "main", fake({
    [treeUrl("a/b-GGUF")]: answer(200, [{ type: "file", path: "m-Q4_K_M.gguf", size: 5 }, { type: "directory", path: "sub" }], `<${second}>; rel="next"`),
    [second]: answer(200, [{ type: "file", path: "sub/m-Q8_0.gguf", size: 9 }]),
  }));
  assert.deepEqual(list.map((f) => f.path), ["m-Q4_K_M.gguf", "sub/m-Q8_0.gguf"]);

  await assert.rejects(files("gone/repo", "main", fake({})), /not found/);
  await assert.rejects(files("a/b", "main", fake({ [treeUrl("a/b")]: answer(401, {}) })), /not found, or gated or private/);
  await assert.rejects(search("x", 3, fake({ [searchUrl("x", 3)]: answer(429, {}) })), /too many requests/);
  await assert.rejects(search("x", 3, async () => { throw new TypeError("failed to fetch"); }), /could not be reached/);
});
