//! "Measure this machine" in the Studio (Nr. 2276): the same measurement as `flelink bench` (flelink_core::bench), on the
//! engine the Studio runs, in the background. The page starts it (POST /api/bench), polls it (GET /api/bench), shows the
//! record that would be sent and shares it only when the person presses the button (POST /api/bench/share).
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct Job {
    /// idle, running, done, failed
    state: String,
    step: String,
    record: Option<Value>,
    error: String,
    shared: Option<Value>,
}

#[derive(Clone, Default)]
pub struct Bench(Arc<Mutex<Job>>);

impl Bench {
    pub fn status(&self) -> Value {
        let j = self.0.lock().unwrap();
        json!({
            "state": if j.state.is_empty() { "idle" } else { j.state.as_str() },
            "step": j.step,
            "error": j.error,
            // what --share would send: no paths, no addresses
            "record": j.record.as_ref().map(flelink_core::bench::public),
            "shared": j.shared,
        })
    }

    /// Start measuring the running engine; `engine` is the Studio's engine status.
    pub fn start(&self, home: PathBuf, engine: &Value, quick: bool) -> Result<Value, String> {
        let base = engine["base_url"].as_str().unwrap_or("").to_string();
        if base.is_empty() || !matches!(engine["state"].as_str(), Some("ready" | "attached")) {
            return Err("Load a model first; the measurement uses the model that runs.".into());
        }
        {
            let mut j = self.0.lock().unwrap();
            if j.state == "running" {
                return Err("A measurement is already running.".into());
            }
            *j = Job {
                state: "running".into(),
                step: "starting".into(),
                ..Default::default()
            };
        }
        let m = &engine["model"];
        let id = m["catalog_id"]
            .as_str()
            .or(m["id"].as_str())
            .unwrap_or("")
            .to_string();
        let recipe = flelink_core::recipe::find(&home, &id).ok();
        let path = m["path"]
            .as_str()
            .map(PathBuf::from)
            .filter(|p| p.is_file())
            .or_else(|| flelink_core::bench::served_model_path(&base));
        let sha = recipe.as_ref().and_then(|r| {
            r.model
                .files
                .first()
                .and_then(|f| r.model.sha256.get(f).cloned())
        });
        let target = flelink_core::bench::Target {
            base,
            name: if id.is_empty() { "model".into() } else { id },
            path,
            sha256: sha,
            recipe: recipe.map(|r| (r.id.clone(), r.run.args.clone())),
            pid: engine["pid"].as_u64().map(|p| p as u32),
        };
        let job = self.0.clone();
        std::thread::spawn(move || {
            let sys = flelink_core::system::detect(&home);
            let p = flelink_core::bench::Params {
                probe: !quick,
                ..Default::default()
            };
            let say_job = job.clone();
            let out = flelink_core::bench::record(&sys, &target, &p, &mut |s| {
                say_job.lock().unwrap().step = s.to_string();
            });
            let mut j = job.lock().unwrap();
            match out {
                Ok(r) => {
                    j.state = "done".into();
                    j.record = Some(r);
                }
                Err(e) => {
                    j.state = "failed".into();
                    j.error = format!("{e:#}");
                }
            }
        });
        Ok(self.status())
    }

    /// Send the finished record to flelink.run.
    pub fn share(&self) -> Result<Value, String> {
        let record = {
            let j = self.0.lock().unwrap();
            if j.shared.is_some() {
                return Err("This measurement is shared already.".into());
            }
            j.record
                .as_ref()
                .map(flelink_core::bench::public)
                .ok_or("Measure first.")?
        };
        let answer = flelink_core::bench::share(&record).map_err(|e| format!("{e:#}"))?;
        self.0.lock().unwrap().shared = Some(answer.clone());
        Ok(answer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_needs_a_running_model_and_a_record() {
        let b = Bench::default();
        assert_eq!(b.status()["state"], "idle");
        let e = b
            .start(
                std::env::temp_dir(),
                &json!({"state": "stopped", "base_url": ""}),
                true,
            )
            .unwrap_err();
        assert!(e.contains("Load a model"));
        assert!(b.share().unwrap_err().contains("Measure first"));
    }
}
