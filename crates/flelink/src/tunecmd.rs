//! `flelink tune MODEL`: tries the start settings that change how fast a model runs on this computer but never what it
//! answers (threads, flash attention, prompt batch size), each against the best so far in A-B-B-A blocks with
//! `bench`, and keeps a change only when it is clearly faster: at least 1 % more writing speed, or 5 % more reading
//! speed without writing slower. What won is saved as a recipe of its own (`<id>-tuned` in <data>/recipes), so the
//! built-in one stays as it was and the tuned one starts with `flelink run <id>-tuned`.
//!
//! Nothing lossy is tried: no smaller cache type, no other quant, no shorter context. Every candidate restarts the
//! model, so a big model takes a while; the time is estimated after the first measurement.
use anyhow::Result;
use flelink_core::{bench, recipe::Recipe, server::Server, system};
use serde_json::{json, Value};
use std::path::Path;
use std::time::Instant;

/// One setting and the values worth trying. A value is a list of (flag, value) pairs set together.
struct Knob {
    name: &'static str,
    choices: Vec<Vec<(&'static str, String)>>,
}

/// Set `flag value` in `args`: replace the value where the flag is, else append it.
pub fn set_flag(args: &mut Vec<String>, flag: &str, value: &str) {
    match args.iter().position(|a| a == flag) {
        Some(p) if p + 1 < args.len() => args[p + 1] = value.to_string(),
        _ => args.extend([flag.to_string(), value.to_string()]),
    }
}

fn with(r: &Recipe, extra: &[(&str, String)]) -> Recipe {
    let mut v = r.clone();
    for (f, val) in extra {
        set_flag(&mut v.run.args, f, val);
    }
    v
}

fn knobs(r: &Recipe, sys: &system::SysInfo) -> Vec<Knob> {
    let mut out = vec![];
    // threads matter where a part of the model runs on the CPU: no GPU, or a model whose experts stay in RAM
    let cpu_part = sys.gpus.is_empty()
        || r.fit_check(sys)
            .is_some_and(|c| c.verdict != flelink_core::fitcheck::Verdict::Whole);
    if cpu_part {
        let phys = system::physical_cores().max(1);
        let mut t: Vec<usize> = vec![phys, phys.saturating_sub(2).max(1), (phys / 2).max(1)];
        t.dedup();
        out.push(Knob {
            name: "threads",
            choices: t.into_iter().map(|n| vec![("-t", n.to_string())]).collect(),
        });
    }
    out.push(Knob {
        name: "flash attention",
        choices: vec![vec![("-fa", "on".into())], vec![("-fa", "off".into())]],
    });
    out.push(Knob {
        name: "prompt batch",
        choices: vec![
            vec![("-b", "2048".into()), ("-ub", "1024".into())],
            vec![("-b", "2048".into()), ("-ub", "2048".into())],
            vec![("-b", "1024".into()), ("-ub", "256".into())],
        ],
    });
    out
}

fn runs_of(rec: &Value, key: &str) -> Vec<f64> {
    rec["results"][key]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_f64)
        .collect()
}

/// One block: start the recipe, measure it (speed only), stop it. Returns (writing runs, reading runs).
fn block(
    home: &Path,
    sys: &system::SysInfo,
    r: &Recipe,
    runs: usize,
    start: &mut dyn FnMut(&Recipe) -> Result<Server>,
) -> Result<(Vec<f64>, Vec<f64>)> {
    let srv = start(r)?;
    let file = r.model.files.first().cloned().unwrap_or_default();
    let t = bench::Target {
        base: srv.base.clone(),
        name: r.id.clone(),
        path: Some(r.file_path(home, &file)),
        sha256: None,
        recipe: Some((r.id.clone(), r.run.args.clone())),
        pid: Some(srv.child.id()),
    };
    let p = bench::Params {
        runs: runs.max(2),
        probe: false,
        ..Default::default()
    };
    let rec = bench::record(sys, &t, &p, &mut |_| {})?;
    drop(srv);
    Ok((runs_of(&rec, "decode_runs"), runs_of(&rec, "prefill_runs")))
}

fn pct(c: &Value) -> f64 {
    c["diff_pct"].as_f64().unwrap_or(0.0)
}

/// The decision for one candidate against the best so far.
pub fn verdict(decode: &Value, prefill: Option<&Value>) -> Option<&'static str> {
    let clear = |c: &Value| c["clear"] == true;
    if clear(decode) && pct(decode) >= 1.0 {
        return Some("writes faster");
    }
    let decode_worse = clear(decode) && pct(decode) < 0.0;
    if let Some(p) = prefill {
        if clear(p) && pct(p) >= 5.0 && !decode_worse && pct(decode) > -1.0 {
            return Some("reads faster");
        }
    }
    None
}

pub fn run(
    home: &Path,
    base: &Recipe,
    runs: usize,
    as_json: bool,
    start: &mut dyn FnMut(&Recipe) -> Result<Server>,
) -> Result<i32> {
    let sys = system::detect(home);
    // the recipe's values for this GPU (`[[run.variant]]`) first: a variant applied at start would otherwise set its
    // own value over a tried one, and the tuned recipe is for this computer anyway
    let resolved = base.for_gpu(sys.gpu_usable_bytes);
    let base = &resolved;
    let ks = knobs(base, &sys);
    let n_cand: usize = ks.iter().map(|k| k.choices.len()).sum();
    eprintln!(
        "Tuning {} on this computer: {} settings, {} candidates, each in four blocks (A-B-B-A). Only settings that do not change the answers.",
        base.id,
        ks.len(),
        n_cand
    );
    let t0 = Instant::now();
    eprintln!("\n== the recipe as it is");
    let (mut best_dec, mut best_pre) = block(home, &sys, base, runs, start)?;
    let first_dec = bench::median(best_dec.clone()).unwrap_or(0.0);
    let per_block = t0.elapsed().as_secs_f64();
    let total_min = (per_block * (n_cand * 4) as f64 / 60.0).ceil();
    eprintln!(
        "  writing {:.1} tok/s, reading {:.0} tok/s. About {} min for the rest (Ctrl+C stops; nothing is saved before the end).",
        bench::median(best_dec.clone()).unwrap_or(0.0),
        bench::median(best_pre.clone()).unwrap_or(0.0),
        total_min
    );
    let mut best: Vec<(&'static str, String)> = vec![];
    let mut kept: Vec<Value> = vec![];
    let mut tried: Vec<Value> = vec![];
    for k in &ks {
        for choice in &k.choices {
            let mut cand = best.clone();
            for (f, v) in choice {
                match cand.iter_mut().find(|(g, _)| g == f) {
                    Some(e) => e.1 = v.clone(),
                    None => cand.push((f, v.clone())),
                }
            }
            if cand == best {
                continue;
            }
            let label: Vec<String> = choice.iter().map(|(f, v)| format!("{f} {v}")).collect();
            let label = label.join(" ");
            eprintln!("\n== {}: {label}", k.name);
            let ra = with(base, &best);
            let rb = with(base, &cand);
            let (mut ad, mut ap, mut bd, mut bp) = (vec![], vec![], vec![], vec![]);
            let mut failed = None;
            for (i, (r, is_a)) in [(&ra, true), (&rb, false), (&rb, false), (&ra, true)]
                .into_iter()
                .enumerate()
            {
                eprint!(
                    "  block {} of 4 ({}) ",
                    i + 1,
                    if is_a { "best so far" } else { "candidate" }
                );
                match block(home, &sys, r, runs, start) {
                    Ok((d, p)) => {
                        eprintln!("{:.1} tok/s", bench::median(d.clone()).unwrap_or(0.0));
                        if is_a {
                            ad.extend(d);
                            ap.extend(p);
                        } else {
                            bd.extend(d);
                            bp.extend(p);
                        }
                    }
                    Err(e) => {
                        eprintln!("did not run: {e}");
                        failed = Some(e.to_string());
                        break;
                    }
                }
            }
            if let Some(e) = failed {
                tried.push(
                    json!({"setting": k.name, "args": label, "result": "did not run", "error": e}),
                );
                continue;
            }
            let Some(dc) = bench::compare(&ad, &bd) else {
                continue;
            };
            let pc = bench::compare(&ap, &bp);
            let v = verdict(&dc, pc.as_ref());
            eprintln!(
                "  writing {:+.1} % (95 %: {:+.1} to {:+.1}){}{}",
                pct(&dc),
                dc["ci95_pct"][0].as_f64().unwrap_or(0.0),
                dc["ci95_pct"][1].as_f64().unwrap_or(0.0),
                pc.as_ref()
                    .map(|p| format!(", reading {:+.1} %", pct(p)))
                    .unwrap_or_default(),
                match v {
                    Some(w) => format!("  -> kept, {w}"),
                    None => "  -> not clearly better, left out".into(),
                }
            );
            let entry = json!({"setting": k.name, "args": label, "writing": dc, "reading": pc,
                "kept": v.is_some()});
            tried.push(entry.clone());
            // the newest numbers of what is best now (a computer that warms up gets slower over a long tune)
            if v.is_some() {
                best = cand;
                best_dec = bd;
                best_pre = bp;
                kept.push(entry);
            } else {
                best_dec = ad;
                best_pre = ap;
            }
        }
    }
    let last_dec = bench::median(best_dec.clone()).unwrap_or(0.0);
    let base_line = format!(
        "{:.1} tok/s writing, {:.0} tok/s reading in the last blocks",
        last_dec,
        bench::median(best_pre.clone()).unwrap_or(0.0)
    );
    // each comparison is fair (A-B-B-A), but the level moved: say so, it explains numbers that differ from `bench`
    if first_dec > 0.0 && (last_dec - first_dec).abs() / first_dec > 0.15 && !as_json {
        eprintln!(
            "\nNote: the same settings wrote {first_dec:.1} tok/s at the start and {last_dec:.1} at the end. The computer \
             got slower (warm, or other programs); the comparisons stay fair because each one measures both sides twice."
        );
    }
    let mut saved = None;
    if !best.is_empty() {
        let tuned = tuned_recipe(base, &best, &kept);
        let dir = home.join("recipes");
        std::fs::create_dir_all(&dir)?;
        let path = dir.join(format!("{}.toml", tuned.id));
        std::fs::write(&path, tuned.to_toml())?;
        saved = Some((tuned.id.clone(), path));
    }
    if as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "recipe": base.id, "tried": tried,
                "args": best.iter().flat_map(|(f, v)| [f.to_string(), v.clone()]).collect::<Vec<_>>(),
                "saved": saved.as_ref().map(|(id, p)| json!({"id": id, "path": p})),
                "minutes": (t0.elapsed().as_secs_f64() / 60.0 * 10.0).round() / 10.0,
            }))?
        );
        return Ok(0);
    }
    println!();
    match saved {
        Some((id, path)) => {
            let args: Vec<String> = best.iter().map(|(f, v)| format!("{f} {v}")).collect();
            println!("Faster here with: {}  ({base_line})", args.join(" "));
            println!("Saved as recipe {id} ({}).", path.display());
            println!(
                "Start it: flelink run {id}   (the Studio lists it under Recipes as \"yours\")"
            );
        }
        None => println!(
            "The recipe as it is was already the fastest here ({base_line}). Nothing saved."
        ),
    }
    Ok(0)
}

/// The recipe with the settings that won, under its own id, with a note on what was measured.
fn tuned_recipe(base: &Recipe, best: &[(&'static str, String)], kept: &[Value]) -> Recipe {
    let mut t = with(base, best);
    let id = base.id.trim_end_matches("-tuned").to_string();
    t.id = format!("{id}-tuned");
    let short = if base.name.is_empty() {
        base.title.clone()
    } else {
        base.name.clone()
    };
    t.name = format!("{short} (tuned)");
    t.title = format!(
        "{} (tuned on this computer)",
        base.title.trim_end_matches(" (tuned on this computer)")
    );
    let wins: Vec<String> = kept
        .iter()
        .map(|k| {
            format!(
                "{} ({}: writing {:+.1} %{})",
                k["args"].as_str().unwrap_or(""),
                k["setting"].as_str().unwrap_or(""),
                k["writing"]["diff_pct"].as_f64().unwrap_or(0.0),
                k["reading"]["diff_pct"]
                    .as_f64()
                    .map(|p| format!(", reading {p:+.1} %"))
                    .unwrap_or_default()
            )
        })
        .collect();
    t.note = format!(
        "Tuned on this computer on {} by flelink tune, A-B-B-A each: {}. {}",
        bench::today(),
        wins.join("; "),
        base.note
    )
    .trim()
    .to_string();
    // the speeds in the built-in recipe were measured elsewhere; this one's are in the note
    t.measured.clear();
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flag_is_replaced_where_it_is() {
        let mut a: Vec<String> = ["-t", "4", "-c", "8192"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        set_flag(&mut a, "-t", "8");
        set_flag(&mut a, "-fa", "on");
        assert_eq!(a, ["-t", "8", "-c", "8192", "-fa", "on"]);
    }

    #[test]
    fn the_tuned_recipe_is_its_own_and_reads_back() {
        let base = flelink_core::recipe::builtin()
            .into_iter()
            .find(|r| r.id == "llama-3.2-1b")
            .unwrap();
        let kept = vec![
            json!({"setting": "threads", "args": "-t 6", "writing": {"diff_pct": 3.2}, "reading": {"diff_pct": 0.4}}),
        ];
        let t = tuned_recipe(&base, &[("-t", "6".into())], &kept);
        assert_eq!(t.id, "llama-3.2-1b-tuned");
        assert!(t.run.args.windows(2).any(|w| w == ["-t", "6"]));
        assert!(t
            .note
            .contains("-t 6 (threads: writing +3.2 %, reading +0.4 %)"));
        let back = Recipe::parse(&t.to_toml(), "test").unwrap();
        assert_eq!(back.id, t.id);
        assert_eq!(back.run.args, t.run.args);
        // tuning the tuned one again keeps one suffix
        assert_eq!(tuned_recipe(&t, &[], &[]).id, "llama-3.2-1b-tuned");
    }

    #[test]
    fn only_a_clear_gain_is_kept() {
        let c = |d: f64, clear: bool| json!({"diff_pct": d, "clear": clear});
        assert_eq!(verdict(&c(3.0, true), None), Some("writes faster"));
        assert_eq!(verdict(&c(0.5, true), None), None); // clear, but under 1 %
        assert_eq!(verdict(&c(4.0, false), None), None); // not clear
        assert_eq!(
            verdict(&c(0.2, false), Some(&c(12.0, true))),
            Some("reads faster")
        );
        // reading faster does not buy writing clearly slower
        assert_eq!(verdict(&c(-2.0, true), Some(&c(12.0, true))), None);
    }
}
