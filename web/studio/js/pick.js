// Which recipe FLE Link suggests first on this computer: the first run and the Models page both ask here.
//
// A recipe that needs more GPU memory and still fits was measured for a card like this one: Tess on 32 GB, the smaller
// Tess on 24 and 16 GB, Kate on 12 GB. So among the measured recipes that fit well, the one with the highest GPU
// requirement wins, then the higher RAM requirement, then the bigger file. Downloads of 60 GB and more (the big
// mixture-of-experts models with experts in RAM) are never the first suggestion: they are for people who look for them.
// Without a measured recipe that fits (no NVIDIA card, a small laptop) the smallest model that fits is suggested, so a
// first try works everywhere. Until 12 Dec 2026 the first run always offered the smallest model, Llama 3.2 1B even on a
// 32 GB card.
const FIRST_DOWNLOAD_MAX = 60e9;

const need = (r, k) => r.fit?.detail?.[k] || 0;

export function recommended(recipes) {
  const fits = (recipes || []).filter((r) => r.fit?.verdict === "good");
  const measured = fits.filter((r) => r.fit?.kind === "recipe" && (r.size || 0) < FIRST_DOWNLOAD_MAX);
  if (measured.length) {
    return [...measured].sort((a, b) => need(b, "vram_gib") - need(a, "vram_gib") || need(b, "ram_gib") - need(a, "ram_gib")
      || (b.size || 0) - (a.size || 0))[0];
  }
  return [...fits].sort((a, b) => (a.size || 0) - (b.size || 0))[0] || null;
}

// the smallest model that fits, to try FLE Link first (a quick download); null when it is the recommended one anyway
export function smallest(recipes, besides) {
  const s = (recipes || []).filter((r) => r.fit?.verdict === "good").sort((a, b) => (a.size || 0) - (b.size || 0))[0] || null;
  return s && s.id !== besides?.id ? s : null;
}
