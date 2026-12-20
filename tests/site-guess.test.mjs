// flelink.run guesses the visitor's card from the GPU name the browser reports (site/fit.js guessGpu) and says what a
// recipe costs to download (download, minutes). Real renderer strings from Chrome on Windows, Linux and macOS.
//   node --test tests/site-guess.test.mjs
import { test } from "node:test";
import assert from "node:assert/strict";
import { createRequire } from "node:module";

const { guessGpu, download, minutes, MODELS } = createRequire(import.meta.url)("../site/fit.js");

test("NVIDIA cards land on the right memory choice", () => {
  const cases = [
    ["ANGLE (NVIDIA, NVIDIA GeForce RTX 4080 Direct3D11 vs_5_0 ps_5_0, D3D11)", 16, "GeForce RTX 4080"],
    ["NVIDIA GeForce RTX 3060/PCIe/SSE2", 12, "GeForce RTX 3060"],
    ["NVIDIA GeForce RTX 3060 Ti/PCIe/SSE2", 8, "GeForce RTX 3060 Ti"],
    ["ANGLE (NVIDIA, NVIDIA GeForce RTX 4090 Direct3D11 vs_5_0 ps_5_0, D3D11)", 24, "GeForce RTX 4090"],
    ["ANGLE (NVIDIA, NVIDIA GeForce RTX 4070 Ti SUPER Direct3D11 vs_5_0 ps_5_0, D3D11)", 16, "GeForce RTX 4070 Ti SUPER"],
    ["ANGLE (NVIDIA, NVIDIA GeForce RTX 5070 Ti Direct3D11 vs_5_0 ps_5_0, D3D11)", 16, "GeForce RTX 5070 Ti"],
    ["ANGLE (NVIDIA, NVIDIA GeForce RTX 5070 Direct3D11 vs_5_0 ps_5_0, D3D11)", 12, "GeForce RTX 5070"],
    ["NVIDIA RTX PRO 4500 Blackwell/PCIe/SSE2", 32, "RTX PRO 4500 Blackwell"],
    ["NVIDIA RTX PRO 2000 Blackwell/PCIe/SSE2", 16, "RTX PRO 2000 Blackwell"],
    ["ANGLE (NVIDIA, NVIDIA GeForce RTX 4090 Laptop GPU Direct3D11 vs_5_0 ps_5_0, D3D11)", 16, "GeForce RTX 4090 Laptop GPU"],
    ["ANGLE (NVIDIA, NVIDIA GeForce RTX 4060 Laptop GPU Direct3D11 vs_5_0 ps_5_0, D3D11)", 8, "GeForce RTX 4060 Laptop GPU"],
  ];
  for (const [r, gpu, label] of cases) {
    const g = guessGpu(r);
    assert.ok(g, r);
    assert.equal(g.vendor, "nvidia", r);
    assert.equal(g.gpu, gpu, r);
    assert.equal(g.label, label, r);
  }
});

test("Apple Silicon is a Mac; other GPUs and hidden names give no guess", () => {
  const m = guessGpu("ANGLE (Apple, ANGLE Metal Renderer: Apple M2 Pro, Unspecified Version)");
  assert.deepEqual([m.vendor, m.label], ["apple", "Apple M2 Pro"]);
  assert.equal(guessGpu("Apple GPU").label, "Apple Silicon Mac");
  for (const r of ["ANGLE (Intel, Intel(R) UHD Graphics 620 Direct3D11 vs_5_0 ps_5_0, D3D11)", "AMD Radeon RX 7900 XTX", "", undefined, "Mali-G78"]) {
    assert.equal(guessGpu(r), null, String(r));
  }
});

test("the download of Tess v2 counts the model, its draft head, the vision part and the n-gram table", () => {
  const tess = MODELS.find((m) => m.id === "tess-35b-a3b");
  const d = download(tess);
  assert.equal(d.main, 24640475328 + 2006806272 + 902822112);
  assert.equal(d.extra, 40960920384 + 404594);
  assert.equal(minutes(d.main + d.extra, 100), 92);
  assert.equal(minutes(1, 100), 1);
});
