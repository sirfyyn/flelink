//! `flelink bench`: how fast a model runs on this machine and whether it still knows simple things, as one record that
//! can go into the open quant database on flelink.run (Nr. 1802 of 07.12.2026, Nr. 2270 of 17.12.2026).
//!
//! The record names the machine (GPU, CPU, RAM, system), the engine, the model (file, quant types, size) and the results:
//! prompt reading (prefill) and writing (decode) in tokens per second, the share of draft tokens accepted, memory, and a
//! short knowledge probe (48 plain questions in English and German, CC0). It never holds a path, a host name or anything
//! else that names the person; [`public`] is exactly what `--share` shows before it asks and sends.
use crate::system::SysInfo;
use anyhow::{bail, Result};
use serde_json::{json, Map, Value};
use std::time::{Duration, Instant};

/// Version of the record; the receiver refuses others.
pub const SCHEMA: u32 = 1;
/// Where `--share` sends a record (FLE_BENCH_URL overrides it, for tests).
pub const SHARE_URL: &str = "https://flelink.run/api/bench";
/// The prompt for prefill: about 1,300 tokens of plain prose, written for FLE (CC0).
pub const TEXT: &str = include_str!("bench_data/text_cc0.txt");
const KNOWLEDGE: &str = include_str!("bench_data/knowledge_cc0.json");
const DECODE_PROMPT: &str =
    "Write a long, detailed essay about the history of bridges, from tree trunks over streams to modern suspension bridges.";
const PROBE_SYSTEM: &str =
    "Answer with the shortest correct answer only: a name, a number or a few words. No explanation.";

pub struct Params {
    pub runs: usize,
    pub warmup: usize,
    /// tokens to write per decode run
    pub max_tokens: u64,
    /// ask the knowledge questions too
    pub probe: bool,
    pub timeout: Duration,
}

impl Default for Params {
    fn default() -> Self {
        Params {
            runs: 3,
            warmup: 1,
            max_tokens: 256,
            probe: true,
            timeout: Duration::from_secs(900),
        }
    }
}

fn client(timeout: Duration, base: &str) -> Result<reqwest::blocking::Client> {
    Ok(reqwest::blocking::Client::builder()
        .timeout(timeout)
        .default_headers(crate::server::auth_headers_for(base))
        .build()?)
}

fn post(c: &reqwest::blocking::Client, base: &str, body: &Value) -> Result<Value> {
    let r = c
        .post(format!("{base}/v1/chat/completions"))
        .json(body)
        .send()?;
    let status = r.status();
    let text = r.text()?;
    if !status.is_success() {
        bail!(
            "the engine answered HTTP {}: {}",
            status.as_u16(),
            text.chars().take(300).collect::<String>()
        );
    }
    Ok(serde_json::from_str(&text)?)
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}

pub fn median(mut v: Vec<f64>) -> Option<f64> {
    v.retain(|x| x.is_finite() && *x > 0.0);
    if v.is_empty() {
        return None;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = v.len();
    Some(if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    })
}

fn round(x: f64, digits: i32) -> f64 {
    let m = 10f64.powi(digits);
    (x * m).round() / m
}

/// One request; prefill and decode speed from the engine's own timings (llama.cpp `timings`), the wall clock when an
/// engine gives none.
fn one(
    c: &reqwest::blocking::Client,
    base: &str,
    model: &str,
    prompt: &str,
    max_tokens: u64,
) -> Result<Value> {
    let body = json!({"model": model, "messages": [{"role": "user", "content": prompt}], "max_tokens": max_tokens,
        "temperature": 0, "stream": false, "cache_prompt": false, "chat_template_kwargs": {"enable_thinking": false}});
    let t0 = Instant::now();
    let r = post(c, base, &body)?;
    let wall = t0.elapsed().as_secs_f64();
    let (t, u) = (&r["timings"], &r["usage"]);
    let written = t["predicted_n"]
        .as_f64()
        .or(u["completion_tokens"].as_f64())
        .unwrap_or(0.0);
    let read = t["prompt_n"]
        .as_f64()
        .or(u["prompt_tokens"].as_f64())
        .unwrap_or(0.0);
    let decode = match f(&t["predicted_per_second"]) {
        x if x > 0.0 => x,
        _ if wall > 0.0 => written / wall,
        _ => 0.0,
    };
    let drafted = f(&t["draft_n"]);
    Ok(json!({
        "prompt_tokens": read, "prefill_tps": f(&t["prompt_per_second"]),
        "tokens": written, "decode_tps": decode, "wall_s": round(wall, 3),
        "accept": if drafted > 0.0 { json!(round(f(&t["draft_n_accepted"]) / drafted, 4)) } else { Value::Null },
        "finish": r["choices"][0]["finish_reason"].as_str().unwrap_or(""),
    }))
}

/// Measure: warm-up, then `runs` times a long prompt to read (prefill) and a long answer to write (decode).
pub fn measure(base: &str, model: &str, p: &Params, say: &mut dyn FnMut(&str)) -> Result<Value> {
    let c = client(p.timeout, base)?;
    let prefill_prompt = format!("Summarise this text in one sentence.\n\n{TEXT}");
    let mut prefill = vec![];
    let mut decode = vec![];
    for i in 0..p.warmup + p.runs.max(1) {
        let warm = i < p.warmup;
        say(&if warm {
            "warming up".to_string()
        } else {
            format!("run {}/{}", i + 1 - p.warmup, p.runs.max(1))
        });
        let a = one(&c, base, model, &prefill_prompt, 16)?;
        let b = one(&c, base, model, DECODE_PROMPT, p.max_tokens)?;
        if !warm {
            prefill.push(a);
            decode.push(b);
        }
    }
    let med = |v: &[Value], k: &str| median(v.iter().map(|x| f(&x[k])).collect());
    let accept = median(decode.iter().filter_map(|x| x["accept"].as_f64()).collect());
    let mut out = json!({
        "prefill_tps": med(&prefill, "prefill_tps").map(|x| round(x, 1)),
        "prefill_tokens": prefill.first().map(|x| x["prompt_tokens"].clone()),
        "decode_tps": med(&decode, "decode_tps").map(|x| round(x, 1)),
        "decode_tokens": med(&decode, "tokens"),
        "decode_min_tps": decode.iter().map(|x| f(&x["decode_tps"])).fold(f64::INFINITY, f64::min),
        "decode_max_tps": decode.iter().map(|x| f(&x["decode_tps"])).fold(0.0, f64::max),
        "accept": accept.map(|x| round(x, 3)),
        "runs": p.runs.max(1),
    });
    if let Some(m) = out["decode_min_tps"].as_f64() {
        out["decode_min_tps"] = json!(round(m, 1));
        out["decode_max_tps"] = json!(round(f(&out["decode_max_tps"]), 1));
    }
    if p.probe {
        out["knowledge"] = probe(&c, base, model, say)?;
    }
    Ok(out)
}

/// Lower case, accents gone, punctuation as spaces: `Zürich!` and `zurich` are the same.
pub fn normalize(text: &str) -> String {
    let mut s = String::with_capacity(text.len());
    for ch in text.to_lowercase().chars() {
        let plain = match ch {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => "a",
            'ç' => "c",
            'è' | 'é' | 'ê' | 'ë' => "e",
            'ì' | 'í' | 'î' | 'ï' => "i",
            'ñ' => "n",
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' => "o",
            'ù' | 'ú' | 'û' | 'ü' => "u",
            'ý' | 'ÿ' => "y",
            'ß' => "ss",
            c if c.is_alphanumeric() => {
                s.push(c);
                continue;
            }
            _ => " ",
        };
        s.push_str(plain);
    }
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// True when the answer holds one of the accepted answers as whole words.
pub fn is_correct(answer: &str, accepted: &[String]) -> bool {
    let hay = format!(" {} ", normalize(answer));
    accepted
        .iter()
        .map(|a| normalize(a))
        .filter(|n| !n.is_empty())
        .any(|n| hay.contains(&format!(" {n} ")))
}

/// 95 % interval of a share (Wilson score): honest for small n and for shares near 0 or 1.
pub fn wilson(correct: usize, n: usize) -> (f64, f64) {
    if n == 0 {
        return (0.0, 1.0);
    }
    let z = 1.96f64;
    let (nf, p) = (n as f64, correct as f64 / n as f64);
    let denom = 1.0 + z * z / nf;
    let centre = (p + z * z / (2.0 * nf)) / denom;
    let half = z * (p * (1.0 - p) / nf + z * z / (4.0 * nf * nf)).sqrt() / denom;
    ((centre - half).max(0.0), (centre + half).min(1.0))
}

/// The 48 built-in questions, one by one, at temperature 0 without thinking.
fn probe(
    c: &reqwest::blocking::Client,
    base: &str,
    model: &str,
    say: &mut dyn FnMut(&str),
) -> Result<Value> {
    let set: Value = serde_json::from_str(KNOWLEDGE)?;
    let qs = set["questions"].as_array().cloned().unwrap_or_default();
    let mut correct = 0;
    let mut empty = 0;
    for (i, q) in qs.iter().enumerate() {
        say(&format!("knowledge {}/{}", i + 1, qs.len()));
        let body = json!({"model": model, "messages": [{"role": "system", "content": PROBE_SYSTEM},
            {"role": "user", "content": q["q"]}], "max_tokens": 64, "temperature": 0, "seed": i, "stream": false,
            "chat_template_kwargs": {"enable_thinking": false}});
        let r = post(c, base, &body)?;
        let answer = r["choices"][0]["message"]["content"].as_str().unwrap_or("");
        if answer.trim().is_empty() {
            empty += 1;
        }
        let accepted: Vec<String> = q["a"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|a| a.as_str().map(String::from))
            .collect();
        if is_correct(answer, &accepted) {
            correct += 1;
        }
    }
    let (lo, hi) = wilson(correct, qs.len());
    Ok(
        json!({"set": "fle-knowledge-cc0-v1", "n": qs.len(), "correct": correct,
        "score": round(correct as f64 / qs.len().max(1) as f64, 4), "ci95": [round(lo, 4), round(hi, 4)],
        // a model that only thinks within 64 tokens answers nothing: then the score says nothing about the quant
        "empty_answers": empty}),
    )
}

/// The machine without anything personal: GPU names and memory, CPU name and cores, RAM, system.
pub fn hardware(s: &SysInfo) -> Value {
    json!({
        "os": s.os, "arch": s.arch, "cpu": s.cpu, "cores": s.cores, "ram_gib": round(s.ram_bytes as f64 / 1073741824.0, 1),
        "gpus": s.gpus.iter().map(|g| json!({"vendor": g.vendor, "name": g.name,
            "vram_gib": g.vram_bytes.map(|b| round(b as f64 / 1073741824.0, 1))})).collect::<Vec<_>>(),
    })
}

/// The model as its file says: name, architecture, size, quant types by bytes (largest first), experts. Only file names.
pub fn model_record(m: &crate::gguf::Model, sha256: Option<&str>) -> Value {
    let mut types: Vec<(String, u64)> = m
        .type_histogram
        .iter()
        .map(|(t, (_, b))| (t.clone(), *b))
        .collect();
    types.sort_by_key(|t| std::cmp::Reverse(t.1));
    let total: u64 = types.iter().map(|t| t.1).sum::<u64>().max(1);
    let mut mix = Map::new();
    for (t, b) in &types {
        mix.insert(t.clone(), json!(round(*b as f64 / total as f64, 3)));
    }
    let gib = |b: u64| round(b as f64 / 1073741824.0, 2);
    json!({
        "name": m.name, "arch": m.arch, "file": m.first.file_name().map(|n| n.to_string_lossy().to_string()),
        "parts": m.parts.len(), "size_gib": gib(m.size), "main_type": types.first().map(|t| t.0.clone()),
        "type_share": mix, "expert_gib": gib(m.expert_bytes), "experts": m.experts(),
        "sha256": sha256, "head_sha256": head_hash(&m.first),
    })
}

/// SHA-256 of the first 8 MiB and the size: tells two files apart without reading 60 GB. The header holds every tensor's
/// name, type and offset, so two quants of one model differ here.
pub fn head_hash(path: &std::path::Path) -> Option<String> {
    use sha2::Digest;
    use std::io::Read;
    let mut f = std::fs::File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    let mut buf = vec![0u8; 8 << 20];
    let mut n = 0;
    while n < buf.len() {
        match f.read(&mut buf[n..]) {
            Ok(0) => break,
            Ok(k) => n += k,
            Err(_) => return None,
        }
    }
    let mut h = sha2::Sha256::new();
    h.update(&buf[..n]);
    h.update(len.to_le_bytes());
    Some(hex::encode(h.finalize()))
}

/// What `--share` shows and sends: the record without anything local (no paths, no addresses), under CC0.
pub fn public(record: &Value) -> Value {
    let mut r = record.clone();
    if let Some(o) = r.as_object_mut() {
        o.remove("local");
    }
    r["schema"] = json!(SCHEMA);
    r["license"] = json!("CC0-1.0");
    r
}

/// Checks the receiver makes too, so a broken record is caught before it is sent.
pub fn plausible(r: &Value) -> Result<()> {
    if r["schema"] != json!(SCHEMA) {
        bail!("unknown record version");
    }
    let tps = |k: &str| r["results"][k].as_f64();
    match tps("decode_tps") {
        Some(x) if x > 0.0 && x < 5000.0 => {}
        _ => bail!("no plausible decode speed"),
    }
    if let Some(x) = tps("prefill_tps") {
        if !(0.0..200_000.0).contains(&x) {
            bail!("no plausible prefill speed");
        }
    }
    if r["model"]["head_sha256"]
        .as_str()
        .is_none_or(|s| s.len() != 64)
        && r["model"]["sha256"].is_null()
    {
        bail!("the model is not identified");
    }
    let text = r.to_string();
    if text.len() > 16_000 {
        bail!("record too large");
    }
    for bad in ["/Users/", "/home/", "C:\\\\", "\\\\Users\\\\"] {
        if text.contains(bad) {
            bail!("the record holds a local path");
        }
    }
    Ok(())
}

/// Send a record; the answer names where it will appear.
pub fn share(record: &Value) -> Result<Value> {
    plausible(record)?;
    let url = std::env::var("FLE_BENCH_URL").unwrap_or_else(|_| SHARE_URL.to_string());
    let r = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()?
        .post(&url)
        .json(record)
        .send()?;
    let status = r.status();
    let body: Value = r.json().unwrap_or(json!({}));
    if !status.is_success() {
        bail!(
            "flelink.run did not take it (HTTP {}): {}",
            status.as_u16(),
            body["error"].as_str().unwrap_or("")
        );
    }
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_are_matched_by_whole_words() {
        let a = vec!["Zürich".to_string()];
        assert!(is_correct("It is zurich.", &a));
        assert!(is_correct("ZÜRICH!", &a));
        assert!(!is_correct("Zurichsee", &a));
        assert_eq!(normalize("Straße, Köln"), "strasse koln");
    }

    #[test]
    fn the_knowledge_set_is_sound() {
        let set: Value = serde_json::from_str(KNOWLEDGE).unwrap();
        assert_eq!(set["license"], "CC0-1.0");
        let qs = set["questions"].as_array().unwrap();
        assert_eq!(qs.len(), 48);
        assert!(qs
            .iter()
            .all(|q| q["q"].is_string() && q["a"].as_array().is_some_and(|a| !a.is_empty())));
        assert!(TEXT.split_whitespace().count() > 900);
    }

    #[test]
    fn records_with_paths_or_nonsense_are_refused() {
        let ok = json!({"schema": SCHEMA, "results": {"decode_tps": 50.0, "prefill_tps": 900.0},
            "model": {"head_sha256": "a".repeat(64)}});
        plausible(&ok).unwrap();
        let mut path = ok.clone();
        path["model"]["file"] = json!("/Users/max/m.gguf");
        assert!(plausible(&path).is_err());
        let mut fast = ok.clone();
        fast["results"]["decode_tps"] = json!(99999.0);
        assert!(plausible(&fast).is_err());
        let mut anon = ok.clone();
        anon["model"]["head_sha256"] = Value::Null;
        assert!(plausible(&anon).is_err());
        let p = public(&json!({"local": {"path": "/x"}, "a": 1}));
        assert!(p.get("local").is_none() && p["license"] == "CC0-1.0");
    }

    #[test]
    fn median_ignores_empty_runs() {
        assert_eq!(median(vec![3.0, 0.0, 1.0, 2.0]), Some(2.0));
        assert_eq!(median(vec![]), None);
    }
}
