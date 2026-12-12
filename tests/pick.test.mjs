// Run: node tests/pick.test.mjs
// Which recipe the first run and the Models page suggest (web/studio/js/pick.js). The recipes are the built-in ones with
// their measured requirements (crates/flelink-core/recipes, 12 Dec 2026); the verdicts are what the server says on each
// kind of machine. Until 12 Dec 2026 the first run offered Llama 3.2 1B on every machine, a 32 GB card included.
import { recommended, smallest } from "../web/studio/js/pick.js";

const R = (id, kind, size, vram, ram) => ({ id, size, fit: { kind, detail: kind === "recipe" ? { vram_gib: vram, ram_gib: ram } : {} } });
const ALL = [
  R("llama-3.2-1b", "split", 0.8e9), R("llama-3.2-1b-q8", "split", 1.3e9), R("fle-iq3-m", "split", 88.9e9),
  R("katy-27b-dflash", "recipe", 15.3e9, 12, 24), R("kate-27b-dspine", "recipe", 15.5e9, 12, 24),
  R("tess-35b-a3b", "recipe", 24.6e9, 30, 32), R("tess-35b-a3b-24gb", "recipe", 21.0e9, 16, 32),
  R("rin-deepseek-v41-dspark", "recipe", 237.9e9, 32, 120), R("deepseek-v41-ista-dspark", "recipe", 248.8e9, 32, 120),
];
// the server's verdict on a machine: an FLE recipe needs an NVIDIA card with its GPU and RAM minimum; the catalog by size
const on = (vram, ram, nvidia) => ALL.map((r) => {
  const d = r.fit.detail;
  const good = r.fit.kind === "recipe" ? nvidia && d.vram_gib <= vram && d.ram_gib <= ram
    : r.id.startsWith("llama") || (nvidia && r.size / 2 ** 30 < (vram + ram) * 0.8);
  return { ...r, fit: { ...r.fit, verdict: good ? "good" : "too_big" } };
});

let bad = 0;
const check = (name, got, want) => { if (got !== want) { bad += 1; console.log("FAIL", name, "got", got, "want", want); } };
check("32 GB card, 128 GB RAM", recommended(on(32, 128, true))?.id, "tess-35b-a3b");
check("24 GB card, 64 GB RAM", recommended(on(24, 64, true))?.id, "tess-35b-a3b-24gb");
check("16 GB card, 32 GB RAM", recommended(on(16, 32, true))?.id, "tess-35b-a3b-24gb");
check("12 GB card, 32 GB RAM", recommended(on(12, 32, true))?.id, "kate-27b-dspine");
check("Mac with 16 GB", recommended(on(0, 16, false))?.id, "llama-3.2-1b");
check("never a 200 GB download first", recommended(on(48, 256, true))?.id, "tess-35b-a3b");
check("nothing fits", recommended(ALL.map((r) => ({ ...r, fit: { ...r.fit, verdict: "too_big" } }))), null);
check("the small one next to the big one", smallest(on(32, 128, true), recommended(on(32, 128, true)))?.id, "llama-3.2-1b");
check("no second entry when the small one is the pick", smallest(on(0, 16, false), recommended(on(0, 16, false))), null);
console.log(bad ? `${bad} failed` : "pick: all passed");
process.exit(bad ? 1 : 0);
