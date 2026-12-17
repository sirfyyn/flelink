//! The open quant database in the Models page (Nr. 2276): once a day FLE Link loads the published records
//! (`https://flelink.run/data/bench.json`, CC0) into `<data>/cache/quant-db.json` and shows next to a recipe what others
//! measured with it, on the same GPU when someone has. Nothing is sent but the request itself; it follows the update
//! check's switch in Settings (`updates.check`) and `FLE_NO_UPDATE`.
use serde_json::Value;
use std::path::{Path, PathBuf};

const URL: &str = "https://flelink.run/data/bench.json";
const EVERY: u64 = 24 * 3600;

fn file(home: &Path) -> PathBuf {
    home.join("cache").join("quant-db.json")
}

/// Load the records again when the copy is older than a day (or missing).
pub fn refresh(home: &Path, config: &Value) {
    if config["updates"]["check"] == false {
        return;
    }
    let f = file(home);
    let age = std::fs::metadata(&f)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
        .map(|d| d.as_secs());
    if age.is_some_and(|a| a < EVERY) {
        return;
    }
    let url = std::env::var("FLE_QUANT_DB_URL").unwrap_or_else(|_| URL.to_string());
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(20))
        .build();
    let Ok(resp) = agent.get(&url).call() else {
        return;
    };
    let Ok(text) = resp.into_string() else {
        return;
    };
    // only a document that reads as the database replaces the copy
    if serde_json::from_str::<Value>(&text).is_ok_and(|v| v["records"].is_array()) {
        if let Some(d) = f.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let tmp = f.with_extension("json.new");
        if std::fs::write(&tmp, text).is_ok() {
            let _ = std::fs::rename(&tmp, &f);
        }
    }
}

/// The records of the last copy (empty when there is none).
pub fn records(home: &Path) -> Vec<Value> {
    std::fs::read_to_string(file(home))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v["records"].as_array().cloned())
        .unwrap_or_default()
}
