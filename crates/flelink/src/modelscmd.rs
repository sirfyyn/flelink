//! `flelink models` (its second half: what is on this computer and how much room it takes) and `flelink rm` (delete a
//! downloaded model). The same library the Studio's "Your library" shows (flelink_api::library), so both agree on what
//! is there and what a delete removes: the model's own files in the models folder, never a file added by path.
use anyhow::Result;
use flelink_api::library::Library;
use flelink_api::settings::Config;
use flelink_core::system;
use serde_json::Value;
use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};

fn models_dir(home: &Path) -> PathBuf {
    Config::load(&home.join("settings.json")).models_dir()
}

fn lib_err(e: flelink_api::library::LibError) -> anyhow::Error {
    match e {
        flelink_api::library::LibError::NotFound => anyhow::anyhow!("that model is gone already"),
        flelink_api::library::LibError::Invalid(m) => anyhow::anyhow!(m),
    }
}

/// The name, and where two share it, the file's place in the models folder too (that also works with `flelink rm`).
fn label(m: &Value, dir: &Path, all: &[Value]) -> String {
    let name = m["name"].as_str().unwrap_or("");
    if all.iter().filter(|o| o["name"] == m["name"]).count() < 2 {
        return name.to_string();
    }
    let path = m["path"].as_str().unwrap_or("");
    let rel = Path::new(path)
        .strip_prefix(dir)
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| path.to_string());
    format!("{name} · {rel}")
}

fn size(m: &Value) -> u64 {
    m["size"].as_u64().unwrap_or(0)
}

/// The models on this computer, biggest first, with the room they take and what is left.
pub fn list_local(home: &Path) {
    let dir = models_dir(home);
    let lib = Library::new(home);
    let mut all = lib.scan(&dir);
    // a newer file on Hugging Face under the same name: checked at most once a day, like the Studio does
    if std::env::var_os("FLE_NO_UPDATE").is_none_or(|v| v.is_empty()) {
        let config = Value::Object(Config::load(&home.join("settings.json")).data);
        let token = config["hf_token"].as_str().unwrap_or("").to_string();
        flelink_api::freshness::refresh(home, &dir, &config, &token);
    }
    flelink_api::freshness::mark(&mut all, home);
    all.sort_by_key(|m| std::cmp::Reverse(size(m)));
    let free = system::free_bytes(&dir);
    println!("\nOn this computer ({}):", dir.display());
    if all.is_empty() {
        println!("  nothing yet. Download one: flelink run llama-3.2-1b");
    }
    let labels: Vec<String> = all.iter().map(|m| label(m, &dir, &all)).collect();
    let w = labels
        .iter()
        .map(|l| l.chars().count())
        .max()
        .unwrap_or(10)
        .clamp(10, 72);
    for (m, name) in all.iter().zip(&labels) {
        let kind = m["kind"].as_str().unwrap_or("model");
        let mut notes = vec![];
        if kind != "model" {
            notes.push(match kind {
                "draft" => "draft head".to_string(),
                "mmproj" => "image part".to_string(),
                k => k.to_string(),
            });
        }
        if m["complete"] == Value::Bool(false) {
            notes.push("incomplete".into());
        }
        if m["source"] == "import" {
            notes.push("added by path, stays when removed".into());
        }
        if m.get("newer_upstream").is_some() {
            notes.push("newer version on Hugging Face: update in the Studio, or flelink rm and download again".into());
        }
        println!(
            "  {:<w$} {:>9}  {}",
            name,
            system::gib(size(m)),
            if notes.is_empty() {
                String::new()
            } else {
                format!("[{}]", notes.join(", "))
            },
            w = w
        );
    }
    let total: u64 = all
        .iter()
        .filter(|m| m["source"] != "import")
        .map(size)
        .sum();
    println!(
        "  {} in the models folder, {} free there. Delete one: flelink rm NAME",
        system::gib(total),
        system::gib(free)
    );
}

/// Which library entries a word means: the exact id, path or file name; else the name, ignoring case; else every name
/// that contains it.
fn matches<'a>(all: &'a [Value], what: &str) -> Vec<&'a Value> {
    // the place in the models folder as `flelink models` shows it for two of the same name
    let tail = |m: &Value| {
        let p = m["path"].as_str().unwrap_or("").replace('\\', "/");
        !what.is_empty() && p.ends_with(&format!("/{}", what.replace('\\', "/")))
    };
    let exact: Vec<&Value> = all
        .iter()
        .filter(|m| m["id"] == what || m["path"] == what || tail(m))
        .collect();
    if exact.len() == 1 {
        return exact;
    }
    let exact = if exact.is_empty() {
        all.iter().filter(|m| m["file"] == what).collect()
    } else {
        exact
    };
    if !exact.is_empty() {
        return exact;
    }
    let lw = what.to_lowercase();
    let named: Vec<&Value> = all
        .iter()
        .filter(|m| m["name"].as_str().unwrap_or("").to_lowercase() == lw)
        .collect();
    if !named.is_empty() {
        return named;
    }
    all.iter()
        .filter(|m| {
            m["name"]
                .as_str()
                .unwrap_or("")
                .to_lowercase()
                .contains(&lw)
        })
        .collect()
}

/// Delete a downloaded model's files (all its parts, and a half-finished download of it), after one yes.
pub fn rm(home: &Path, what: &str, yes: bool) -> Result<()> {
    let dir = models_dir(home);
    let mut lib = Library::new(home);
    let all = lib.scan(&dir);
    let hits = matches(&all, what);
    let m = match hits.as_slice() {
        [] => {
            return Err(flelink_core::FleError::new(
                format!("No model named \"{what}\" here."),
                "flelink models lists them",
            )
            .into())
        }
        [one] => (*one).clone(),
        many => {
            let names: Vec<String> = many
                .iter()
                .map(|m| format!("  {}", label(m, &dir, &all)))
                .collect();
            return Err(flelink_core::FleError::new(
                format!(
                    "\"{what}\" fits {} models:\n{}",
                    many.len(),
                    names.join("\n")
                ),
                "name one by the part after the dot: flelink rm FOLDER/FILE.gguf",
            )
            .into());
        }
    };
    let name = m["name"].as_str().unwrap_or("").to_string();
    let path = m["path"].as_str().unwrap_or("").to_string();
    if m["source"] == "import" {
        lib.remove(&dir, &path, false).map_err(lib_err)?;
        println!(
            "Removed {name} from the list. The file stays where it is: {}",
            m["path"].as_str().unwrap_or("")
        );
        return Ok(());
    }
    if !yes {
        if !std::io::stdin().is_terminal() {
            return Err(flelink_core::FleError::new(
                format!(
                    "Not deleted: {name} ({}) needs a yes.",
                    system::gib(size(&m))
                ),
                "flelink rm NAME --yes",
            )
            .into());
        }
        eprint!(
            "Delete {name} ({}) from {}? It can be downloaded again. [y/N] ",
            system::gib(size(&m)),
            dir.display()
        );
        let _ = std::io::stderr().flush();
        let mut answer = String::new();
        std::io::stdin().read_line(&mut answer)?;
        if !matches!(
            answer.trim().to_lowercase().as_str(),
            "y" | "yes" | "j" | "ja"
        ) {
            println!("Nothing deleted.");
            return Ok(());
        }
    }
    let free_before = system::free_bytes(&dir);
    lib.remove(&dir, &path, true).map_err(lib_err)?;
    let freed = system::free_bytes(&dir).saturating_sub(free_before);
    println!(
        "Deleted {name}.{}",
        if freed > 0 {
            format!(" {} more free.", system::gib(freed))
        } else {
            String::new()
        }
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_word_finds_the_exact_one_first_then_by_name() {
        let all = vec![
            json!({"id": "a", "name": "Llama-3.2-1B-Instruct-Q4_K_M", "file": "Llama-3.2-1B-Instruct-Q4_K_M.gguf", "path": "/m/l.gguf"}),
            json!({"id": "b", "name": "Llama-3.2-1B-Instruct-Q8_0", "file": "Llama-3.2-1B-Instruct-Q8_0.gguf", "path": "/m/l8.gguf"}),
        ];
        assert_eq!(matches(&all, "b").len(), 1);
        assert_eq!(matches(&all, "llama-3.2-1b-instruct-q8_0")[0]["id"], "b");
        assert_eq!(matches(&all, "llama").len(), 2);
        assert!(matches(&all, "qwen").is_empty());
    }
}
