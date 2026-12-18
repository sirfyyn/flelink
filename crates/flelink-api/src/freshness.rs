//! Newer files on Hugging Face for models downloaded from there (Nr. 2289, point 6). A publisher often uploads a fixed
//! file under the same name (a repaired chat template, a better imatrix); nothing tells the person who downloaded the old
//! one. Once a day FLE Link asks Hugging Face for the file list of each repo it downloaded from and compares.
//!
//! What was downloaded is noted next to the files (`<models>/<org>/<repo>/.flelink-source.json`: repo, revision, and per
//! file its SHA-256 from Hugging Face); a file is newer upstream when its SHA-256 there differs. Downloads from before this
//! note have no SHA-256 in it; for them the folder names the repo, and a different size counts. The answer is kept in
//! `<data>/cache/model-updates.json`; the Models page and `flelink models` read it. One request per repo and day, the same
//! switch as the update check (`updates.check`, `FLE_NO_UPDATE`).
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

pub const SOURCE: &str = ".flelink-source.json";
const EVERY: u64 = 24 * 3600;
const MAX_REPOS: usize = 40;

fn cache(home: &Path) -> PathBuf {
    home.join("cache").join("model-updates.json")
}

fn read_json(p: &Path) -> Option<Value> {
    serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok()
}

/// Note what a download from Hugging Face brings: `files` are (path in the repo, SHA-256, size).
pub fn remember(
    repo_dir: &Path,
    repo: &str,
    revision: &str,
    files: &[(String, Option<String>, u64)],
) {
    let p = repo_dir.join(SOURCE);
    let mut doc = read_json(&p)
        .filter(|d| d["repo"] == repo)
        .unwrap_or_else(|| json!({"repo": repo, "files": {}}));
    doc["revision"] = json!(revision);
    if !doc["files"].is_object() {
        doc["files"] = json!({});
    }
    for (path, sha, size) in files {
        doc["files"][path] = json!({"sha256": sha, "size": size});
    }
    let _ = std::fs::create_dir_all(repo_dir);
    let tmp = p.with_extension("json.new");
    if std::fs::write(&tmp, serde_json::to_string_pretty(&doc).unwrap_or_default()).is_ok() {
        let _ = std::fs::rename(&tmp, &p);
    }
}

/// The GGUF files below `dir`, as paths relative to it with `/`.
fn ggufs(dir: &Path, base: &Path, out: &mut Vec<String>, depth: usize) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() && depth < 3 {
            ggufs(&p, base, out, depth + 1);
        } else if p
            .extension()
            .is_some_and(|x| x.eq_ignore_ascii_case("gguf"))
        {
            if let Ok(rel) = p.strip_prefix(base) {
                out.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
}

/// One repo folder: (repo, revision, files as path -> (sha256, size)).
type Local = (String, String, Vec<(String, Option<String>, u64)>);

fn local_repos(models: &Path) -> Vec<(PathBuf, Local)> {
    let mut out = vec![];
    let Ok(orgs) = std::fs::read_dir(models) else {
        return out;
    };
    for org in orgs.flatten() {
        let op = org.path();
        let Some(oname) = op.file_name().map(|n| n.to_string_lossy().to_string()) else {
            continue;
        };
        // a recipe's own folder (local__…), the engine's and hidden ones are not Hugging Face repos
        if !op.is_dir() || oname.starts_with('.') || oname.starts_with("local__") {
            continue;
        }
        let Ok(names) = std::fs::read_dir(&op) else {
            continue;
        };
        for n in names.flatten() {
            let dir = n.path();
            if !dir.is_dir() {
                continue;
            }
            let mut files = vec![];
            ggufs(&dir, &dir, &mut files, 0);
            if files.is_empty() {
                continue;
            }
            let src = read_json(&dir.join(SOURCE));
            let repo = src
                .as_ref()
                .and_then(|s| s["repo"].as_str().map(String::from))
                .unwrap_or_else(|| {
                    format!(
                        "{oname}/{}",
                        dir.file_name().unwrap_or_default().to_string_lossy()
                    )
                });
            let revision = src
                .as_ref()
                .and_then(|s| s["revision"].as_str().map(String::from))
                .unwrap_or_else(|| "main".into());
            let list = files
                .into_iter()
                .map(|f| {
                    let size = std::fs::metadata(dir.join(&f))
                        .map(|m| m.len())
                        .unwrap_or(0);
                    let sha = src
                        .as_ref()
                        .and_then(|s| s["files"][&f]["sha256"].as_str().map(String::from));
                    (f, sha, size)
                })
                .collect();
            out.push((dir, (repo, revision, list)));
        }
    }
    out.truncate(MAX_REPOS);
    out
}

/// Which local files differ from the same path in the repo's file list, with the repo's SHA-256 of each.
pub fn compare(
    local: &[(String, Option<String>, u64)],
    tree: &[Value],
) -> Vec<(String, Option<String>)> {
    let mut out = vec![];
    for (path, sha, size) in local {
        let Some(t) = tree.iter().find(|t| t["path"].as_str() == Some(path)) else {
            continue;
        };
        let up_sha = t["lfs"]["oid"].as_str();
        let up_size = t["lfs"]["size"].as_u64().or_else(|| t["size"].as_u64());
        let newer = match (sha, up_sha) {
            (Some(a), Some(b)) => !a.eq_ignore_ascii_case(b),
            _ => up_size.is_some_and(|s| s != *size && *size > 0),
        };
        if newer {
            out.push((path.clone(), up_sha.map(String::from)));
        }
    }
    out
}

/// Ask Hugging Face again when the last answer is older than a day.
pub fn refresh(home: &Path, models: &Path, config: &Value, token: &str) {
    if config["updates"]["check"] == false {
        return;
    }
    let f = cache(home);
    let fresh = std::fs::metadata(&f)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
        .is_some_and(|d| d.as_secs() < EVERY);
    if fresh {
        return;
    }
    let mut newer = vec![];
    for (dir, (repo, revision, files)) in local_repos(models) {
        let Ok(tree) = crate::hf::tree(&repo, &revision, token) else {
            continue;
        };
        for (path, sha) in compare(&files, &tree) {
            newer.push(
                json!({"repo": repo, "revision": revision, "file": path, "sha256": sha,
                "path": dir.join(&path).to_string_lossy()}),
            );
        }
    }
    if let Some(d) = f.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(
        &f,
        serde_json::to_string_pretty(
            &json!({"checked": crate::report_time::stamp(), "newer": newer}),
        )
        .unwrap_or_default(),
    );
}

/// The files with a newer version on Hugging Face, from the last check (empty when there was none).
pub fn newer(home: &Path) -> Vec<Value> {
    read_json(&cache(home))
        .and_then(|v| v["newer"].as_array().cloned())
        .unwrap_or_default()
}

/// Mark the library entries whose file is newer upstream (`newer_upstream: {repo, file}`).
pub fn mark(models: &mut [Value], home: &Path) {
    let list = newer(home);
    if list.is_empty() {
        return;
    }
    for m in models.iter_mut() {
        // an entry whose file was updated since (its note has the repo's hash now) is current again
        let current = |n: &Value| {
            let (Some(path), Some(up)) = (m["path"].as_str(), n["sha256"].as_str()) else {
                return false;
            };
            // the note sits in the repo's folder, which a file in a subfolder of the repo is deeper in
            let file = n["file"].as_str().unwrap_or("");
            let repo_dir = path
                .replace('\\', "/")
                .strip_suffix(file)
                .map(PathBuf::from);
            let note = repo_dir.and_then(|d| read_json(&d.join(SOURCE)));
            note.is_some_and(|s| {
                s["files"][file]["sha256"]
                    .as_str()
                    .is_some_and(|h| h.eq_ignore_ascii_case(up))
            })
        };
        if let Some(n) = list.iter().find(|n| n["path"] == m["path"] && !current(n)) {
            if let Some(o) = m.as_object_mut() {
                let mut x = Map::new();
                x.insert("repo".into(), n["repo"].clone());
                x.insert("file".into(), n["file"].clone());
                o.insert("newer_upstream".into(), Value::Object(x));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_hash_or_size_is_newer() {
        let tree = vec![
            json!({"path": "a.gguf", "size": 10, "lfs": {"oid": "aa", "size": 10}}),
            json!({"path": "b.gguf", "size": 12, "lfs": {"oid": "bb", "size": 12}}),
            json!({"path": "c.gguf", "size": 5, "lfs": {"oid": "cc", "size": 5}}),
        ];
        let local = vec![
            ("a.gguf".to_string(), Some("AA".to_string()), 10), // same hash, other case
            ("b.gguf".to_string(), Some("b0".to_string()), 12), // same size, other hash
            ("c.gguf".to_string(), None, 4),                    // no hash noted, other size
            ("gone.gguf".to_string(), None, 4), // not in the repo any more: says nothing
        ];
        let got: Vec<String> = compare(&local, &tree).into_iter().map(|x| x.0).collect();
        assert_eq!(got, ["b.gguf", "c.gguf"]);
    }

    #[test]
    fn remember_keeps_other_files_of_the_repo() {
        let d = std::env::temp_dir().join(format!("fresh-{}", std::process::id()));
        remember(
            &d,
            "o/r",
            "main",
            &[("x.gguf".into(), Some("11".into()), 1)],
        );
        remember(
            &d,
            "o/r",
            "main",
            &[("y.gguf".into(), Some("22".into()), 2)],
        );
        let doc = read_json(&d.join(SOURCE)).unwrap();
        assert_eq!(doc["files"]["x.gguf"]["sha256"], "11");
        assert_eq!(doc["files"]["y.gguf"]["sha256"], "22");
        let _ = std::fs::remove_dir_all(d);
    }
}
