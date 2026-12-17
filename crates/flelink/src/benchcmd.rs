//! `flelink bench [MODEL]`: measure a model on this machine (prefill, decode, drafts, memory, a short knowledge probe) and,
//! with `--share`, offer the record to the open quant database on flelink.run (Nr. 1802, Nr. 2270). Without a model it
//! measures what already serves here (the same search as `flelink status`).
use anyhow::Result;
use flelink_core::{bench, recipe::Recipe, system};
use serde_json::{json, Value};
use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};

pub struct Opts {
    pub url: Option<String>,
    pub runs: usize,
    pub quick: bool,
    pub json: bool,
    pub output: Option<PathBuf>,
    pub share: bool,
    pub yes: bool,
}

/// Today as YYYY-MM-DD (UTC); only the day goes into a record.
fn today() -> String {
    let days = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() / 86_400)
        .unwrap_or(0) as i64;
    // civil from days (Howard Hinnant)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

fn get(base: &str, path: &str) -> Option<reqwest::blocking::Response> {
    reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .default_headers(flelink_core::server::auth_headers_for(base))
        .build()
        .ok()?
        .get(format!("{base}{path}"))
        .send()
        .ok()
        .filter(|r| r.status().is_success())
}

/// Resident memory of a process in bytes (`ps`, macOS and Linux).
fn rss(pid: u32) -> Option<u64> {
    let o = std::process::Command::new("ps")
        .args(["-o", "rss=", "-p", &pid.to_string()])
        .output()
        .ok()?;
    String::from_utf8_lossy(&o.stdout)
        .trim()
        .parse::<u64>()
        .ok()
        .map(|k| k * 1024)
}

/// GPU memory a process holds on NVIDIA cards, in bytes.
fn gpu_mem(pid: u32) -> Option<u64> {
    let o = std::process::Command::new("nvidia-smi")
        .args([
            "--query-compute-apps=pid,used_memory",
            "--format=csv,noheader,nounits",
        ])
        .output()
        .ok()?;
    let mib: u64 = String::from_utf8_lossy(&o.stdout)
        .lines()
        .filter_map(|l| l.split_once(','))
        .filter(|(p, _)| p.trim() == pid.to_string())
        .filter_map(|(_, m)| m.trim().parse::<u64>().ok())
        .sum();
    (mib > 0).then_some(mib << 20)
}

fn gib(b: u64) -> f64 {
    (b as f64 / 1_073_741_824.0 * 100.0).round() / 100.0
}

pub fn run(
    home: &Path,
    started: Option<(Recipe, flelink_core::server::Server)>,
    o: &Opts,
) -> Result<i32> {
    let sys = system::detect(home);
    let (base, name, path, sha, recipe, pid) = match &started {
        Some((r, srv)) => {
            let file = r.model.files.first().cloned().unwrap_or_default();
            (
                srv.base.clone(),
                r.id.clone(),
                Some(r.file_path(home, &file)),
                r.model.sha256.get(&file).cloned(),
                Some(r),
                Some(srv.child.id()),
            )
        }
        None => {
            let Some(base) = super::statuscmd::find(home, o.url.as_deref()) else {
                eprintln!("Nothing is serving here. Give a model (`flelink bench llama-3.2-1b`, `flelink bench ./model.gguf`) or an address (`--url http://HOST:PORT`).");
                return Ok(1);
            };
            let name = super::tui::model_name(&base);
            let props: Value = get(&base, "/props")
                .and_then(|r| r.json().ok())
                .unwrap_or(json!({}));
            let path = props["model_path"]
                .as_str()
                .map(PathBuf::from)
                .filter(|p| p.is_file());
            (base, name, path, None, None, None)
        }
    };
    let props: Value = get(&base, "/props")
        .and_then(|r| r.json().ok())
        .unwrap_or(json!({}));
    let metrics = get(&base, "/metrics")
        .and_then(|r| r.text().ok())
        .unwrap_or_default();
    let model = match path.as_deref().map(flelink_core::gguf::read_model) {
        Some(Ok(m)) => bench::model_record(&m, sha.as_deref()),
        _ => json!({"name": name}),
    };
    eprintln!(
        "Measuring {} on {} …",
        model["name"].as_str().unwrap_or(&name),
        base
    );
    let p = bench::Params {
        runs: o.runs.max(1),
        probe: !o.quick,
        ..Default::default()
    };
    let tty = std::io::stderr().is_terminal();
    let results = bench::measure(&base, &name, &p, &mut |s| {
        if tty {
            eprint!("\r\x1b[2K  {s}");
            let _ = std::io::stderr().flush();
        }
    })?;
    if tty {
        eprint!("\r\x1b[2K");
    }
    let resident = pid.and_then(rss).or_else(|| {
        metrics
            .lines()
            .find(|l| {
                l.starts_with("process_resident_bytes") || l.contains(":process_resident_bytes")
            })
            .and_then(|l| l.split_whitespace().last()?.parse::<f64>().ok())
            .map(|x| x as u64)
    });
    let gpu = pid.and_then(gpu_mem);
    let gen = &props["default_generation_settings"];
    let record = json!({
        "schema": bench::SCHEMA,
        "date": today(),
        "flelink": env!("CARGO_PKG_VERSION"),
        "hardware": bench::hardware(&sys),
        "engine": {"build": props["build_info"].as_str().unwrap_or(""), "fle": metrics.contains("fle_")},
        "model": model,
        "settings": {"recipe": recipe.map(|r| r.id.clone()), "args": recipe.map(|r| r.run.args.clone()),
            "n_ctx": gen["n_ctx"].as_u64().or(props["n_ctx"].as_u64()), "slots": props["total_slots"]},
        "results": results,
        "memory": {"process_gib": resident.map(gib), "gpu_gib": gpu.map(gib)},
        "local": {"base": base, "path": path.map(|p| p.display().to_string())},
    });
    drop(started); // a model `bench` loaded stops here
    if let Some(out) = &o.output {
        std::fs::write(out, serde_json::to_string_pretty(&record)? + "\n")?;
    }
    if o.json {
        println!("{}", serde_json::to_string_pretty(&record)?);
    } else {
        println!("{}", text(&record));
    }
    if !o.share {
        if !o.json {
            eprintln!("Share it with the open quant database on flelink.run: `flelink bench … --share` (asks first, CC0).");
        }
        return Ok(0);
    }
    let public = bench::public(&record);
    if let Err(e) = bench::plausible(&public) {
        eprintln!("Not shared: {e}.");
        return Ok(1);
    }
    eprintln!("\nThis is everything that would be sent to flelink.run (no path, no address, no account):\n");
    eprintln!("{}", serde_json::to_string_pretty(&public)?);
    eprintln!("\nIt is published in the open FLE Link quant database (flelink.run/data, Hugging Face) under CC0: anyone may use it.");
    eprintln!("flelink.run keeps no IP address with it.");
    let yes = if o.yes {
        true
    } else if std::io::stdin().is_terminal() {
        eprint!("Publish it? [y/N] ");
        std::io::stderr().flush()?;
        let mut a = String::new();
        std::io::stdin().read_line(&mut a)?;
        matches!(a.trim(), "y" | "Y" | "yes" | "j" | "J" | "ja")
    } else {
        eprintln!("Not shared: no terminal to ask in (add --yes once you have read the record).");
        return Ok(1);
    };
    if !yes {
        eprintln!("Not shared.");
        return Ok(0);
    }
    let answer = bench::share(&public)?;
    eprintln!(
        "Thank you. It goes into the database with the next daily update{}.",
        answer["id"]
            .as_str()
            .map(|i| format!(" (record {i})"))
            .unwrap_or_default()
    );
    Ok(0)
}

/// The record as a few lines for people.
pub fn text(r: &Value) -> String {
    let res = &r["results"];
    let n = |v: &Value| v.as_f64().map(|x| format!("{x:.1}")).unwrap_or("-".into());
    let mut out = vec![];
    let m = &r["model"];
    out.push(format!(
        "{}{}",
        m["name"].as_str().unwrap_or("model"),
        m["main_type"]
            .as_str()
            .map(|t| format!("  ({t}, {} GiB)", m["size_gib"]))
            .unwrap_or_default()
    ));
    let gpus: Vec<String> = r["hardware"]["gpus"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|g| g["name"].as_str().unwrap_or("").to_string())
        .collect();
    out.push(format!(
        "  machine   {} · {} · {} GiB RAM",
        if gpus.is_empty() {
            "no GPU".into()
        } else {
            gpus.join(", ")
        },
        r["hardware"]["cpu"].as_str().unwrap_or(""),
        r["hardware"]["ram_gib"]
    ));
    out.push(format!(
        "  writing   {} tok/s (median of {}, {}–{})",
        n(&res["decode_tps"]),
        res["runs"],
        n(&res["decode_min_tps"]),
        n(&res["decode_max_tps"])
    ));
    out.push(format!(
        "  reading   {} tok/s ({} tokens of prompt)",
        n(&res["prefill_tps"]),
        res["prefill_tokens"]
            .as_f64()
            .map(|x| format!("{x:.0}"))
            .unwrap_or("-".into())
    ));
    if let Some(a) = res["accept"].as_f64() {
        out.push(format!("  drafts    {:.0} % accepted", a * 100.0));
    }
    let mem = &r["memory"];
    if mem["process_gib"].is_number() || mem["gpu_gib"].is_number() {
        out.push(format!(
            "  memory    {} GiB RAM{}",
            mem["process_gib"],
            mem["gpu_gib"]
                .as_f64()
                .map(|g| format!(", {g} GiB on the GPU"))
                .unwrap_or_default()
        ));
    }
    let k = &res["knowledge"];
    if k.is_object() {
        out.push(format!(
            "  knowledge {} of {} right (95 %: {:.0}–{:.0} %){}",
            k["correct"],
            k["n"],
            k["ci95"][0].as_f64().unwrap_or(0.0) * 100.0,
            k["ci95"][1].as_f64().unwrap_or(0.0) * 100.0,
            if k["empty_answers"].as_u64().unwrap_or(0) > 0 {
                format!(
                    " · {} empty answers (a thinking model?)",
                    k["empty_answers"]
                )
            } else {
                String::new()
            }
        ));
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    #[test]
    fn today_looks_like_a_date() {
        let d = super::today();
        assert_eq!(d.len(), 10);
        assert!(d.starts_with("20"));
    }
}
