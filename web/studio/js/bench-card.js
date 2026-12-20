// "Measure this machine" on the Engine page (Nr. 2276): the same measurement as `flelink bench`, on the model that runs.
// The record is shown in full before it can be shared with the open quant database on flelink.run (CC0, no address kept).
import { get, post } from "./api.js";
import { engineUp } from "./app.js";
import { clear, h, icon, toast } from "./ui.js";

export function createBenchCard() {
  const el = h("div", { class: "card" });
  let job = { state: "idle" };
  let timer = null;
  let showRecord = false;

  async function poll() {
    clearTimeout(timer);
    try { job = await get("/api/bench"); } catch { /* the next poll */ }
    render();
    if (job.state === "running") timer = setTimeout(poll, 1500);
  }

  async function start(quick) {
    try { job = await post("/api/bench", { quick }); showRecord = false; render(); timer = setTimeout(poll, 1000); }
    catch (e) { toast(e.message, "bad"); }
  }

  async function share() {
    try { const r = await post("/api/bench/share", {}); job.shared = r; render(); }
    catch (e) { toast(e.message, "bad"); }
  }

  const num = (x, d = 1) => (typeof x === "number" ? x.toFixed(d) : "–");

  function results(rec) {
    const r = rec.results || {}, k = r.knowledge || {}, m = rec.memory || {};
    const tile = (label, value, unit) => h("div", { class: "bench-tile" }, h("span", { class: "small faint" }, label),
      h("b", { class: "mono" }, value), unit ? h("span", { class: "small faint" }, unit) : null);
    return h("div", { class: "bench-tiles" },
      tile("Writing", num(r.decode_tps), "tok/s"),
      tile("Reading", num(r.prefill_tps, 0), "tok/s"),
      typeof r.accept === "number" ? tile("Drafts accepted", `${Math.round(r.accept * 100)} %`) : null,
      k.n ? tile("Knowledge", `${k.correct} / ${k.n}`) : null,
      typeof m.process_gib === "number" ? tile("Memory", num(m.process_gib, 1), "GiB") : null);
  }

  function render() {
    const up = engineUp();
    const head = h("div", { class: "card-head" }, icon("live"), h("div", { class: "grow" }, h("h3", null, "Measure this machine"),
      h("p", null, "Reading and writing speed, memory and 48 plain questions with the model that runs, in about two minutes.")));
    const body = [];
    if (job.state === "running") {
      body.push(h("div", { class: "small muted" }, job.step || "starting"), h("div", { class: "bar indet" }, h("i")));
    } else if (job.state === "failed") {
      body.push(h("div", { class: "callout bad small" }, job.error || "The measurement stopped."));
    }
    if (job.state === "done" && job.record) {
      body.push(results(job.record));
      if (job.shared) {
        body.push(h("div", { class: "callout good small" }, h("span", null, "Shared. It appears on flelink.run/quants with the next daily update."),
          " ", h("span", { class: "mono" }, job.shared.id || "")));
      } else {
        body.push(h("p", { class: "small muted" },
          "Share it with the open quant database: it helps others pick a model for their card. This is exactly what is sent; no path, no address, no account. Public domain (CC0)."));
        body.push(h("button", { class: "btn ghost", onclick: () => { showRecord = !showRecord; render(); } },
          showRecord ? "Hide the record" : "Show the record"));
        if (showRecord) body.push(h("pre", { class: "code" }, JSON.stringify(job.record, null, 2)));
        body.push(h("div", { class: "row wrap" }, h("button", { class: "btn primary", onclick: share }, icon("send", "sm"), "Share (CC0)")));
      }
    }
    if (job.state !== "running") {
      body.push(h("div", { class: "row wrap" },
        h("button", { class: job.state === "done" ? "btn" : "btn primary", disabled: !up, onclick: () => start(false) }, icon("play", "sm"),
          job.state === "done" ? "Measure again" : "Measure"),
        h("button", { class: "btn ghost", disabled: !up, onclick: () => start(true) }, "Speed only"),
        up ? null : h("span", { class: "small faint" }, "Load a model first.")));
    }
    clear(el, head, h("div", { class: "stack" }, ...body));
  }

  poll();
  return { el, render, stop() { clearTimeout(timer); } };
}
