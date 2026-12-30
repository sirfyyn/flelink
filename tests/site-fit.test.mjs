// The fit rule on flelink.run (site/fit.js) must give the same verdicts as the program. These are the Rust tests of
// crates/flelink-core/src/catalog.rs and recipe.rs, repeated against the page's copy of the rule.
//   node --test tests/site-fit.test.mjs
import { test } from "node:test";
import assert from "node:assert/strict";
import { createRequire } from "node:module";

const fit = createRequire(import.meta.url)("../site/fit.js");
const { GIB, MODELS, fitSize, fitRecipe, verdict, speed, machine } = fit;
const model = (id) => MODELS.find((m) => m.id === id);
const nvidia = (gpuGib, ramGib) => machine("nvidia", gpuGib, ramGib);

test("small model fits a laptop and the big one does not (catalog.rs)", () => {
  const mac = machine("apple", 0, 8);
  assert.equal(mac.gpu, Math.floor((8 * GIB * 2) / 3));
  assert.equal(fitRecipe(model("llama-3.2-1b"), mac), "fits");
  assert.equal(fitRecipe(model("fle-iq3-m"), mac), "too big");
});

test("an FLE model needs the RAM, not the VRAM (catalog.rs)", () => {
  const q = model("fle-iq3-m");
  assert.equal(fitRecipe(q, nvidia(32, 32)), "too big");
  assert.equal(fitRecipe(q, nvidia(32, 48)), "too big");
  assert.equal(fitRecipe(q, nvidia(32, 56)), "tight");
  assert.equal(fitRecipe(q, nvidia(32, 64)), "fits");
  assert.equal(fitRecipe(q, nvidia(32, 128)), "fits");
});

test("an FLE model on a small GPU (catalog.rs)", () => {
  const q = model("fle-iq3-m");
  assert.equal(fitRecipe(q, nvidia(16, 64)), "fits");
  assert.equal(fitRecipe(q, nvidia(12, 64)), "tight");
  assert.equal(fitRecipe(q, nvidia(8, 64)), "too big");
});

test("measured requirements decide, up to a fifth less is tight (recipe.rs)", () => {
  const d = model("deepseek-v41-ista-dspark");
  // the machine it was measured on: 120.9 GiB RAM, 32 GiB VRAM
  assert.equal(fitRecipe(d, { vendor: "nvidia", ram: 129_800_000_000, gpu: 32 * GIB }), "fits");
  assert.equal(fitRecipe(d, nvidia(32, 100)), "tight");
  assert.equal(fitRecipe(d, machine("apple", 0, 8)), "too big");
  assert.equal(fitRecipe(d, nvidia(32, 64)), "too big");
});

test("a minimum VRAM is a minimum: tight becomes too big (recipe.rs, vram_is_minimum)", () => {
  const k = model("katy-27b-dflash");
  assert.equal(fitRecipe(k, nvidia(12, 32)), "fits");
  assert.equal(fitRecipe(k, nvidia(10, 32)), "too big"); // 10 of 12 GB would be tight without the minimum
  assert.equal(fitRecipe(k, nvidia(12, 20)), "tight"); // RAM: 20 of 24 GB
  assert.equal(fitRecipe(k, nvidia(12, 16)), "too big");
});

test("a plain GGUF: 1.25 times its size against the GPU or half the RAM (catalog.rs fit_size)", () => {
  const eightGb = 8 * GIB; // needs 10 GiB
  assert.equal(fitSize(eightGb, false, nvidia(16, 16)), "fits"); // 10 <= 12.8
  assert.equal(fitSize(eightGb, false, nvidia(12, 16)), "tight"); // 10 > 9.6, <= 12
  assert.equal(fitSize(eightGb, false, nvidia(8, 16)), "too big");
  assert.equal(fitSize(eightGb, false, machine("none", 0, 32)), "fits"); // half of 32 GiB RAM
});

test("FLE recipes need an NVIDIA card; measured speeds only on the measured machine", () => {
  assert.equal(verdict(model("katy-27b-dflash"), machine("apple", 0, 64)).fit, "no engine");
  assert.equal(verdict(model("llama-3.2-1b"), machine("apple", 0, 8)).fit, "fits");
  assert.equal(speed("llama-3.2-1b", machine("apple", 0, 8)).tok, 91.0);
  assert.equal(speed("llama-3.2-1b", nvidia(32, 128)), null);
  assert.equal(speed("katy-27b-dflash", nvidia(12, 32)).tok, 11.2);
  assert.equal(speed("katy-27b-dflash", nvidia(16, 32)).tok, 19.4);
  assert.equal(speed("katy-27b-dflash", nvidia(24, 32)).tok, 104);
  assert.equal(speed("deepseek-v41-ista-dspark", nvidia(32, 128)).tok, 49.9);
  assert.equal(speed("deepseek-v41-ista-dspark", nvidia(32, 64)), null);
  assert.equal(speed("fle-iq3-m", nvidia(16, 64)).tok, 15);
  // Qwen 4 entirely on a 16 GB card: 16 GB is the floor (vram_is_minimum), the speeds were measured on 16 GB only
  for (const id of ["qwen4-35b-a3b-ista", "swift-qwen4-35b-a3b"]) {
    assert.equal(fitRecipe(model(id), nvidia(16, 32)), "fits");
    assert.equal(fitRecipe(model(id), nvidia(12, 128)), "too big");
    assert.equal(verdict(model(id), machine("apple", 0, 128)).fit, "no engine");
    assert.equal(speed(id, nvidia(32, 128)), null);
  }
  assert.equal(speed("qwen4-35b-a3b-ista", nvidia(16, 32)).tok, 123.5);
  assert.equal(speed("swift-qwen4-35b-a3b", nvidia(16, 128)).tok, 120.0);
});

test("the models offered on request: they fit where the recipe says, and carry the mark that keeps them from being suggested first", () => {
  assert.deepEqual(MODELS.filter((m) => m.onRequest).map((m) => m.id),
    ["muse-glimmer-1.5-30b", "muse-glimmer-1.5-30b-nvfp4", "tess-35b-a3b-32gb-fast"]);
  for (const id of ["muse-glimmer-1.5-30b", "muse-glimmer-1.5-30b-nvfp4"]) {
    assert.equal(fitRecipe(model(id), nvidia(24, 32)), "fits");
    assert.equal(fitRecipe(model(id), nvidia(16, 128)), "too big"); // vram_is_minimum
    assert.equal(speed(id, nvidia(24, 128)), null); // measured on 32 GB only
  }
  const fast = "tess-35b-a3b-32gb-fast";
  assert.equal(fitRecipe(model(fast), nvidia(32, 64)), "fits");
  assert.equal(fitRecipe(model(fast), nvidia(24, 128)), "too big");
  assert.equal(speed(fast, nvidia(32, 128)).tok, 508);
  assert.equal(speed(fast, nvidia(32, 32)), null); // measured with the n-gram table in RAM
});

test("any GGUF: the Studio's rule (crates/flelink-api/src/catalog.rs fit_tests)", () => {
  const { fitAny } = fit;
  // an 8 GB Mac: its Metal limit is 0.67 of the memory (5,755,256,176 bytes in the Rust test)
  const mac = machine("apple", 0, 8);
  assert.notEqual(fitAny(1_320_000_000, mac), "too big", "Llama 3.2 1B Q8");
  assert.equal(fitAny(6 * GIB, mac), "too big");
  // the machine of the measurements: 121 GiB RAM seen by the system, a 32 GiB card
  const titan = { vendor: "nvidia", ram: 121 * GIB, gpu: 32 * GIB };
  assert.equal(fitAny(89 * GIB, titan), "fits");
  // the three verdicts on one machine: 16 GB card and 32 GB RAM make 38 GiB usable (24 + 14)
  assert.equal(fitAny(30 * GIB, nvidia(16, 32)), "fits");    // needs 34 ≤ 34.2
  assert.equal(fitAny(33 * GIB, nvidia(16, 32)), "tight");   // needs 37 ≤ 38
  assert.equal(fitAny(35 * GIB, nvidia(16, 32)), "too big"); // needs 39
  // without a GPU only the RAM counts, less what the system keeps (a quarter on a small machine)
  assert.equal(fitAny(1 * GIB, machine("none", 0, 8)), "fits");  // needs 5 ≤ 5.4
  assert.equal(fitAny(3 * GIB, machine("none", 0, 8)), "too big");
});
