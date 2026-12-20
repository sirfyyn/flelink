//! Recipes: a model, the engine it wants, its start settings and chat defaults, as one file people can share.
//!
//! A recipe is TOML (see docs/RECIPES.md). FLE Link finds them in four places, later ones win on equal ids:
//! built in (the catalog), `<data>/recipes/*.toml`, `<data>/plugins/<plugin>/recipes/*.toml`, and a file or URL given
//! on the command line. A recipe never runs code: it only names files to download and values to pass to the engine.
use crate::catalog;
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    /// Stable name, also the command argument: `flelink run <id>`. Letters, digits, `.`, `_`, `-`.
    pub id: String,
    pub title: String,
    /// A short name for lists ("Tess 35B-A3B"); the title stays the full name. Empty: lists show the title.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// One plain sentence for the normal view ("Our fastest model for a 32 GB card: …"); the note keeps the details for the
    /// expert view. Empty: the normal view shows the note.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub summary: String,
    /// The model's licence as its publisher names it (an SPDX id such as `Apache-2.0`, or the licence's name), shown
    /// before the download and at every start. Empty: the lists point to the model page.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub license: String,
    /// What it is good for, so a list can be filtered by it (`uses = ["code", "agent"]`): `code`, `agent`, `knowledge`
    /// (a very large model that knows more), `quick` (thinks little, answers soon), `open` (does not refuse). `images`
    /// comes from `[mmproj]` by itself (`Recipe::uses()`). Unknown words are kept and shown as they are.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub uses: Vec<String>,
    pub model: ModelSpec,
    /// A small model the engine drafts tokens with (speculative decoding); downloaded with the model, its path is
    /// `{draft}` in `run.args` (`args = ["-md", "{draft}", ...]`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub draft: Option<DraftSpec>,
    /// The model's vision encoder (mmproj) for image input; downloaded with the model, its path is `{mmproj}` in
    /// `run.args` (`args = ["-mm", "{mmproj}", ...]`). Same fields as `[draft]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mmproj: Option<DraftSpec>,
    /// Further files the engine needs next to the model (`[[extra]]`): a separate n-gram/PLE table, a draft vocabulary
    /// (the vision encoder has `[mmproj]`). Downloaded with the model; the path of one is `{extra:<key>}` in `run.args` and
    /// `run.env`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<ExtraFile>,
    #[serde(default, skip_serializing_if = "EngineSpec::is_default")]
    pub engine: EngineSpec,
    #[serde(default, skip_serializing_if = "RunSpec::is_default")]
    pub run: RunSpec,
    #[serde(default, skip_serializing_if = "Requires::is_default")]
    pub requires: Requires,
    #[serde(default, skip_serializing_if = "ChatSpec::is_default")]
    pub chat: ChatSpec,
    /// Speeds measured with this recipe (`[[measured]]`), each for a range of GPU memory. The Models page shows the one
    /// that matches the machine, with where and how it was measured; a recipe without one shows no speed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub measured: Vec<Measured>,
    /// Where it came from: "builtin", a file path, a plugin id. Filled in by the loader, never read from the file.
    #[serde(skip)]
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ModelSpec {
    /// Hugging Face repo, `owner/name`.
    pub repo: String,
    #[serde(default = "main_rev", skip_serializing_if = "is_main")]
    pub revision: String,
    /// Every file of the model (all parts of a split GGUF), paths inside the repo; the first one is passed to the engine.
    pub files: Vec<String>,
    /// SHA-256 per file, when known (path -> hex). Files without one are checked by size only.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sha256: BTreeMap<String, String>,
    /// Total bytes of all files, for the fit check before anything is downloaded.
    #[serde(default)]
    pub size: u64,
    /// Bytes per file (path -> bytes), when known: with them the fit check counts only the parts that are still missing, so a model
    /// of which five of six parts are on the disk is not turned down for the disk space of all six.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sizes: BTreeMap<String, u64>,
    /// A file stored under another name than in the repo (path in the repo -> file name next to the other parts), for
    /// a split model whose last part the publisher uploaded under a name of its own.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub save_as: BTreeMap<String, String>,
    /// Bytes of the routed expert tensors of a mixture-of-experts model (`expert_bytes` of `flelink inspect --json`):
    /// with them the fit check knows before the download that the experts can stay in RAM while the rest runs on the
    /// GPU, instead of calling a 35B-A3B model too big for a 16 GB card. 0: dense, or not known.
    #[serde(default, skip_serializing_if = "is_zero_u64")]
    pub expert_size: u64,
    /// KV cache bytes per token at f16 (`kv_bytes_per_token_f16` of `flelink inspect --json`), for the fit check
    /// before the download. 0: not known (a rule of thumb is used).
    #[serde(default, skip_serializing_if = "is_zero_u64")]
    pub kv_per_token: u64,
}

fn is_zero_u64(x: &u64) -> bool {
    *x == 0
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DraftSpec {
    /// Hugging Face repo, `owner/name`; empty: the model's repo.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub repo: String,
    #[serde(default = "main_rev", skip_serializing_if = "is_main")]
    pub revision: String,
    /// The `.gguf` path inside the repo.
    pub file: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sha256: String,
    #[serde(default)]
    pub size: u64,
}

/// One `[[extra]]` file: downloaded with the model into the same folder, its path is `{extra:<key>}`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ExtraFile {
    /// Name for the placeholder `{extra:<key>}`: letters, digits, `_`, `-`.
    pub key: String,
    /// Hugging Face repo, `owner/name`; empty: the model's repo.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub repo: String,
    #[serde(default = "main_rev", skip_serializing_if = "is_main")]
    pub revision: String,
    /// The path inside the repo (any file type: `.gguf`, `.txt`).
    pub file: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sha256: String,
    #[serde(default)]
    pub size: u64,
}

/// One file to download: from where, to which path under the models folder, checked against what.
#[derive(Debug, Clone, PartialEq)]
pub struct Fetch {
    pub repo: String,
    pub revision: String,
    /// path inside the repo
    pub file: String,
    /// path under the models folder
    pub local: PathBuf,
    pub sha256: Option<String>,
    pub size: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct EngineSpec {
    /// Engine ids in order of preference (`fle`, `upstream`, or one a plugin brings). Empty: the best for this machine.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub prefer: Vec<String>,
    /// Only these engines may run it (for a model that needs FLE's expert offloading).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub strict: bool,
    /// The oldest engine release the settings work with (`v1.2.3`): an older installed FLE is refused with the reason
    /// instead of starting with settings it does not know.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_version: Option<String>,
    /// The FLE engine line the recipe belongs to (`moe` or `dense`, see [`EngineLine`]); FLE Link installs, updates and
    /// starts only FLE releases of this line for it. Missing: `moe`.
    #[serde(default, skip_serializing_if = "EngineLine::is_default")]
    pub line: EngineLine,
    /// The newest engine release the settings work with (`v1.2.9`), an emergency brake within the line: newer releases
    /// are neither installed nor started for this recipe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_version: Option<String>,
}

/// The two lines of the FLE engine. They share no code (each sits on its own upstream base), so a recipe's numbers belong
/// to one of them:
///
/// - `moe` (v1.2.x): expert cache, split experts, `/fle/status`; for mixture-of-experts models such as Rin.
/// - `dense` (v1.3.0 and newer): DSpine, GDN replay, the fast sampler path; for dense models such as Kate and Katy.
///
/// A release belongs to a line by its version number alone (see [`EngineLine::of`]): every tag and every installed folder
/// (`fle-cuda-v1.2.6`) carries it, offline too, without an extra download, and the releases before the split need no
/// marker added afterwards.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum EngineLine {
    #[default]
    Moe,
    Dense,
}

/// The first release of the dense line; everything before it is the moe line.
pub const DENSE_FROM: (u32, u32, u32) = (1, 3, 0);

impl EngineLine {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            EngineLine::Moe => "moe",
            EngineLine::Dense => "dense",
        }
    }

    /// The versions of the line, in words for messages.
    pub fn range(&self) -> &'static str {
        match self {
            EngineLine::Moe => "v1.2.x",
            EngineLine::Dense => "v1.3.0 or newer",
        }
    }

    /// The line of a release tag, an installed engine's folder or the path of its llama-server (`v1.2.6`,
    /// `fle-cuda-v1.3.0`, `.../fle-cuda-v1.3.1/bin/llama-server`). Before v1.3.0: moe; from v1.3.0 on: dense. None
    /// when no version can be read (an own build).
    pub fn of(path_or_tag: &str) -> Option<EngineLine> {
        let v = path_or_tag.rsplit(['/', '\\']).find_map(engine_version)?;
        if v.0 >= 2 {
            return None; // FLE 2.x is a package of its own, not a build of either line (see `is_fle2`)
        }
        Some(if v >= DENSE_FROM {
            EngineLine::Dense
        } else {
            EngineLine::Moe
        })
    }

    /// Does the release (tag, folder or path) belong to this line? An unknown version (an own build) is not refused.
    pub fn admits(&self, path_or_tag: &str) -> bool {
        !is_fle2(path_or_tag) && EngineLine::of(path_or_tag).is_none_or(|l| l == *self)
    }
}

impl std::fmt::Display for EngineLine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl EngineSpec {
    /// May this recipe use the FLE release (tag, folder or path)? Its line and, when set, `max_version`. (`min_version`
    /// is checked on its own: an older engine is refused with the reason, see [`engine_too_old`].)
    pub fn admits(&self, path_or_tag: &str) -> bool {
        self.line.admits(path_or_tag)
            && !self
                .max_version
                .as_deref()
                .is_some_and(|max| engine_too_new(path_or_tag, max))
    }
}

/// Is the engine at `path_or_tag` newer than `max`? Unknown versions (an own build) are not refused.
pub fn engine_too_new(path_or_tag: &str, max: &str) -> bool {
    let found = path_or_tag.rsplit(['/', '\\']).find_map(engine_version);
    match (found, engine_version(max)) {
        (Some(have), Some(top)) => have > top,
        _ => false,
    }
}

/// `v1.2.3` (or the folder of an installed engine that contains it, `fle-cuda-v1.2.3`) as numbers.
pub fn engine_version(text: &str) -> Option<(u32, u32, u32)> {
    let i = text.rfind('v')?;
    let mut it = text[i + 1..]
        .split(|c: char| !c.is_ascii_digit() && c != '.')
        .next()?
        .split('.');
    Some((
        it.next()?.parse().ok()?,
        it.next()?.parse().ok()?,
        it.next().and_then(|x| x.parse().ok()).unwrap_or(0),
    ))
}

/// Is `path_or_tag` (a tag, an installed engine's folder or the path of its llama-server) a FLE 2.x release? FLE 2.0 is
/// one package with its own installer; FLE Link 0.1.x never installs it as an engine build and never picks one as "the
/// newest" (the bridge to it is in `flelink-api/src/updates.rs`).
pub fn is_fle2(path_or_tag: &str) -> bool {
    path_or_tag
        .rsplit(['/', '\\'])
        .find_map(engine_version)
        .is_some_and(|v| v.0 >= 2)
}

/// Is the engine at `path_or_tag` older than `min`? Unknown versions (an own build) are not refused.
pub fn engine_too_old(path_or_tag: &str, min: &str) -> bool {
    let found = path_or_tag.rsplit(['/', '\\']).find_map(engine_version);
    match (found, engine_version(min)) {
        (Some(have), Some(want)) => have < want,
        _ => false,
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RunSpec {
    /// Context in tokens; default: sized from the memory the model leaves free.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<u32>,
    /// The least context the recipe's use needs, in tokens: a start that gets less (a variant, a small card) says so.
    /// Default: [`crate::plan::AGENT_MIN_CONTEXT`] (agent use); a recipe meant for short chats can set less.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_context: Option<u32>,
    /// Extra engine arguments, appended after the automatic ones (the engine takes the last value of a flag).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub args: Vec<String>,
    /// Environment for the engine; overrides the automatic values.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub env: BTreeMap<String, String>,
    /// Automatic environment values FLE Link would set that this recipe does not want (names), e.g. a measured
    /// setting that runs without FLE Link's expert-cache defaults.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unset_env: Vec<String>,
    /// A usage profile to start from (absolute path): copied to `{profile}` when this recipe has none yet, so the
    /// first start is warm instead of cold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    /// The same, for a profile that is a file of the model's repo (fetched with the model, checked by
    /// `model.sha256`): copied to `{profile}` the first time, never over a saved one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_file: Option<String>,
    /// A line the engine log must show before the engine counts as ready (after its health check answers), e.g.
    /// "[fle-store] warm start" when a RAM expert store fills after the server is up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ready_log: Option<String>,
    /// Start values for bigger GPUs (`[[run.variant]]`): on a GPU with at least `vram_gib`, the variant with the
    /// largest such floor goes over the values above. Every smaller card keeps them as they are.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variant: Vec<RunVariant>,
}

/// One `[[run.variant]]` of a recipe: what changes from the base `run` on a GPU with at least `vram_gib` (see
/// [`Recipe::for_gpu`]).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RunVariant {
    /// GPU memory in GiB from which the variant applies (the GPU's memory as FLE Link detects it).
    pub vram_gib: u32,
    /// Context in tokens instead of `run.context`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<u32>,
    /// Flags with their value: a flag `run.args` already has gets this value, any other is added.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub args: Vec<String>,
    /// Environment on top of `run.env`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub env: BTreeMap<String, String>,
    /// Names from `run.env` this variant does not set.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub drop_env: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Requires {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ram_gib: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vram_gib: Option<u32>,
    /// `vram_gib` is a floor: a smaller card is too small, not tight.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub vram_is_minimum: bool,
}

fn is_zero(x: &f64) -> bool {
    *x == 0.0
}

/// One measured decode speed (`[[measured]]`): it holds on a machine whose largest NVIDIA card has at least `gpu_gib`
/// (and less than `gpu_gib_max`, when given) and at least `ram_gib` of RAM. `on` says where and how it was measured
/// (card, RAM, tasks, temperature, engine, date), so every number can be traced.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Measured {
    pub tok_s: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub gpu_gib: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub gpu_gib_max: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub ram_gib: f64,
    pub on: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ChatSpec {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub system: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thinking: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tools: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f32>,
    /// answer length limit for the chat (Settings → Answer length limit; 0 = no limit)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
}

fn main_rev() -> String {
    "main".into()
}
fn is_main(s: &String) -> bool {
    s == "main"
}
impl EngineSpec {
    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}
impl RunSpec {
    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}
impl Requires {
    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}
impl ChatSpec {
    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

impl Recipe {
    /// What it is good for: the `uses` of the file, plus `images` when it has an image part.
    pub fn uses(&self) -> Vec<String> {
        let mut u = self.uses.clone();
        if self.mmproj.is_some() && !u.iter().any(|x| x == "images") {
            u.insert(0, "images".into());
        }
        u
    }

    /// Read and check a recipe from TOML text.
    pub fn parse(text: &str, source: &str) -> Result<Recipe> {
        let mut r: Recipe =
            toml::from_str(text).with_context(|| format!("not a valid recipe: {source}"))?;
        r.source = source.to_string();
        r.check()?;
        Ok(r)
    }

    pub fn to_toml(&self) -> String {
        toml::to_string_pretty(self).unwrap_or_default()
    }

    fn check(&self) -> Result<()> {
        // starts with a letter or digit, so never `.` or `..`
        let slug = |s: &str| {
            s.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
                && s.chars()
                    .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
        };
        if !slug(&self.id) {
            bail!(
                "recipe id '{}' may only use letters, digits, '.', '_' and '-'",
                self.id
            );
        }
        let repo_ok = self
            .model
            .repo
            .split_once('/')
            .is_some_and(|(a, b)| slug(a) && slug(b));
        if !repo_ok {
            bail!("recipe {}: model.repo must look like owner/name", self.id);
        }
        if self.model.files.is_empty() {
            bail!("recipe {}: model.files lists no file", self.id);
        }
        for m in &self.measured {
            if !(m.tok_s > 0.0 && m.tok_s.is_finite()) || m.on.trim().is_empty() {
                bail!(
                    "recipe {}: every [[measured]] needs tok_s above 0 and `on` (where and how it was measured)",
                    self.id
                );
            }
            if m.gpu_gib_max != 0.0 && m.gpu_gib_max <= m.gpu_gib {
                bail!(
                    "recipe {}: [[measured]] gpu_gib_max must be above gpu_gib",
                    self.id
                );
            }
        }
        let gguf_path = |f: &str| {
            Path::new(f)
                .components()
                .all(|c| matches!(c, std::path::Component::Normal(_)))
                && f.to_lowercase().ends_with(".gguf")
        };
        for f in &self.model.files {
            if !gguf_path(f) {
                bail!(
                    "recipe {}: '{f}' is not a .gguf path inside the repo",
                    self.id
                );
            }
        }
        for (from, to) in &self.model.save_as {
            if !self.model.files.contains(from) {
                bail!(
                    "recipe {}: model.save_as names '{from}', which is not in model.files",
                    self.id
                );
            }
            if !gguf_path(to) || to.contains('/') || to.contains('\\') {
                bail!(
                    "recipe {}: model.save_as '{to}' must be a plain .gguf file name",
                    self.id
                );
            }
        }
        let env_name = |k: &str| {
            k.chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
                && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        };
        if let Some(k) = self.run.unset_env.iter().find(|k| !env_name(k)) {
            bail!(
                "recipe {}: run.unset_env '{k}' is not an environment name",
                self.id
            );
        }
        if let Some(pf) = &self.run.profile {
            if !Path::new(pf).is_absolute() || pf.contains("..") {
                bail!("recipe {}: run.profile must be an absolute path", self.id);
            }
        }
        if let Some(k) = self
            .model
            .sizes
            .keys()
            .find(|k| !self.model.files.contains(k))
        {
            bail!(
                "recipe {}: model.sizes names '{k}', which is not in model.files",
                self.id
            );
        }
        if let Some(f) = &self.run.profile_file {
            if f.is_empty()
                || !Path::new(f)
                    .components()
                    .all(|c| matches!(c, std::path::Component::Normal(_)))
            {
                bail!(
                    "recipe {}: run.profile_file must be a path inside the repo",
                    self.id
                );
            }
        }
        if let Some(l) = &self.run.ready_log {
            if l.trim().is_empty() || l.len() > 200 {
                bail!(
                    "recipe {}: run.ready_log must be a short, non-empty text",
                    self.id
                );
            }
        }
        for (name, side) in [("draft", &self.draft), ("mmproj", &self.mmproj)] {
            let Some(d) = side else { continue };
            if !d.repo.is_empty()
                && !d
                    .repo
                    .split_once('/')
                    .is_some_and(|(a, b)| slug(a) && slug(b))
            {
                bail!("recipe {}: {name}.repo must look like owner/name", self.id);
            }
            if !gguf_path(&d.file) {
                bail!(
                    "recipe {}: '{}' is not a .gguf path inside the repo",
                    self.id,
                    d.file
                );
            }
        }
        for (name, side) in [
            ("draft", self.draft.is_some()),
            ("mmproj", self.mmproj.is_some()),
        ] {
            let mark = format!("{{{name}}}");
            if !side && self.run.args.iter().any(|a| a.contains(&mark)) {
                bail!(
                    "recipe {}: run.args uses {mark}, but the recipe has no [{name}]",
                    self.id
                );
            }
            if !side
                && self
                    .run
                    .variant
                    .iter()
                    .any(|v| v.args.iter().any(|a| a.contains(&mark)))
            {
                bail!(
                    "recipe {}: a run.variant uses {mark}, but the recipe has no [{name}]",
                    self.id
                );
            }
        }
        let mut keys = std::collections::BTreeSet::new();
        for x in &self.extra {
            if x.key.is_empty()
                || !x
                    .key
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
            {
                bail!(
                    "recipe {}: extra key '{}' must be letters, digits, _ or -",
                    self.id,
                    x.key
                );
            }
            if !keys.insert(x.key.as_str()) {
                bail!("recipe {}: extra key '{}' is used twice", self.id, x.key);
            }
            if !x.repo.is_empty()
                && !x
                    .repo
                    .split_once('/')
                    .is_some_and(|(a, b)| slug(a) && slug(b))
            {
                bail!("recipe {}: extra.repo must look like owner/name", self.id);
            }
            if x.file.is_empty()
                || !Path::new(&x.file)
                    .components()
                    .all(|c| matches!(c, std::path::Component::Normal(_)))
            {
                bail!(
                    "recipe {}: extra file '{}' must be a path inside the repo",
                    self.id,
                    x.file
                );
            }
        }
        // every {extra:<key>} must name a listed file, in the base run and in every variant
        let texte = self.run.args.iter().chain(self.run.env.values()).chain(
            self.run
                .variant
                .iter()
                .flat_map(|v| v.args.iter().chain(v.env.values())),
        );
        for t in texte {
            let mut rest = t.as_str();
            while let Some(i) = rest.find("{extra:") {
                let nach = &rest[i + 7..];
                let Some(j) = nach.find('}') else {
                    bail!("recipe {}: '{t}' has an unclosed {{extra:", self.id);
                };
                if !keys.contains(&nach[..j]) {
                    bail!(
                        "recipe {}: '{t}' uses {{extra:{}}}, but no [[extra]] has that key",
                        self.id,
                        &nach[..j]
                    );
                }
                rest = &nach[j..];
            }
        }
        // a variant's environment is checked like the recipe's own: it ends up in the same engine process
        let variant_env = self.run.variant.iter().flat_map(|v| v.env.keys());
        for k in self.run.env.keys().chain(variant_env) {
            if !env_allowed(k) {
                bail!(
                    "recipe {}: environment name '{k}' is not allowed (only the engine's own: FLE_, GGML_, LLAMA_, CUDA_VISIBLE_DEVICES, CUDA_DEVICE_ORDER)",
                    self.id
                );
            }
        }
        for v in &self.run.variant {
            if let Some(c) = v.context.filter(|c| !(512..=1_048_576).contains(c)) {
                bail!(
                    "recipe {}: run.variant context {c} is outside 512 to 1048576",
                    self.id
                );
            }
        }
        // the version bounds must name a release, and one of the recipe's line (v1.3.0 with line = "moe" never starts)
        for (field, v) in [
            ("min_version", &self.engine.min_version),
            ("max_version", &self.engine.max_version),
        ] {
            if let Some(v) = v {
                let Some(l) = EngineLine::of(v) else {
                    bail!(
                        "recipe {}: engine.{field} '{v}' is not a version like v1.2.6",
                        self.id
                    );
                };
                if l != self.engine.line {
                    bail!(
                        "recipe {}: engine.{field} {v} belongs to the {l} line, but the recipe says line = \"{}\" ({})",
                        self.id,
                        self.engine.line,
                        self.engine.line.range()
                    );
                }
            }
        }
        if let (Some(min), Some(max)) = (&self.engine.min_version, &self.engine.max_version) {
            if engine_too_old(max, min) {
                bail!(
                    "recipe {}: engine.max_version {max} is older than engine.min_version {min}",
                    self.id
                );
            }
        }
        if let Some(c) = self.run.context {
            if !(512..=1_048_576).contains(&c) {
                bail!(
                    "recipe {}: run.context {c} is outside 512 to 1048576",
                    self.id
                );
            }
        }
        Ok(())
    }

    /// Where the files go: `<data>/models/<owner>__<name>/<path>`, like the catalog.
    pub fn file_path(&self, home: &Path, file: &str) -> PathBuf {
        home.join("models").join(self.local_path(file))
    }

    /// The path of a model file under the models folder (`model.save_as` applied).
    pub fn local_path(&self, file: &str) -> PathBuf {
        let dir = PathBuf::from(self.model.repo.replace('/', "__"));
        match self.model.save_as.get(file) {
            Some(name) => dir
                .join(Path::new(file).parent().unwrap_or(Path::new("")))
                .join(name),
            None => dir.join(file),
        }
    }

    /// A side file (draft model or vision encoder) as a download: from its repo (empty: the model's), stored under
    /// `<owner>__<name>/<file>`.
    fn side_fetch(&self, d: &DraftSpec) -> Fetch {
        let repo = if d.repo.is_empty() {
            self.model.repo.clone()
        } else {
            d.repo.clone()
        };
        Fetch {
            local: PathBuf::from(repo.replace('/', "__")).join(&d.file),
            repo,
            revision: d.revision.clone(),
            file: d.file.clone(),
            sha256: (!d.sha256.is_empty()).then(|| d.sha256.clone()),
            size: d.size,
        }
    }

    /// Bytes of the model, the draft model, the vision encoder and the `[[extra]]` files together, as the recipe gives them.
    fn total_size(&self) -> u64 {
        self.model.size
            + self.draft.as_ref().map_or(0, |d| d.size)
            + self.mmproj.as_ref().map_or(0, |d| d.size)
            + self.extra.iter().map(|x| x.size).sum::<u64>()
    }

    /// Every file to download, the model's parts first, then the draft model, the vision encoder and the `[[extra]]` files.
    pub fn fetches(&self) -> Vec<Fetch> {
        let mut out: Vec<Fetch> = self
            .model
            .files
            .iter()
            .map(|f| Fetch {
                repo: self.model.repo.clone(),
                revision: self.model.revision.clone(),
                file: f.clone(),
                local: self.local_path(f),
                sha256: self.model.sha256.get(f).cloned(),
                size: 0,
            })
            .collect();
        if let Some(f) = &self.run.profile_file {
            out.push(Fetch {
                repo: self.model.repo.clone(),
                revision: self.model.revision.clone(),
                file: f.clone(),
                local: self.local_path(f),
                sha256: self.model.sha256.get(f).cloned(),
                size: 0,
            });
        }
        out.extend(self.draft.iter().map(|d| self.side_fetch(d)));
        out.extend(self.mmproj.iter().map(|d| self.side_fetch(d)));
        for x in &self.extra {
            out.push(Fetch {
                local: self.extra_local(x),
                repo: if x.repo.is_empty() {
                    self.model.repo.clone()
                } else {
                    x.repo.clone()
                },
                revision: x.revision.clone(),
                file: x.file.clone(),
                sha256: (!x.sha256.is_empty()).then(|| x.sha256.clone()),
                size: x.size,
            });
        }
        out
    }

    /// Where an `[[extra]]` file goes under the models folder: next to the model when it comes from the model's repo,
    /// else in `<owner>__<name>/` of its own repo.
    pub fn extra_local(&self, x: &ExtraFile) -> PathBuf {
        if x.repo.is_empty() || x.repo == self.model.repo {
            self.local_path(&x.file)
        } else {
            PathBuf::from(x.repo.replace('/', "__")).join(&x.file)
        }
    }

    /// The draft model's path under `models`, when the recipe has one.
    pub fn draft_path(&self, models: &Path) -> Option<PathBuf> {
        self.draft
            .as_ref()
            .map(|d| models.join(self.side_fetch(d).local))
    }

    /// The vision encoder's path under `models`, when the recipe has one.
    pub fn mmproj_path(&self, models: &Path) -> Option<PathBuf> {
        self.mmproj
            .as_ref()
            .map(|d| models.join(self.side_fetch(d).local))
    }

    /// A file the engine keeps between starts for this recipe (an expert usage profile): `<models>/profiles/<id>.prof`.
    pub fn profile_path(&self, models: &Path) -> PathBuf {
        models.join("profiles").join(format!("{}.prof", self.id))
    }

    /// Fill the placeholders of `run.args` and `run.env`: `{draft}` (the draft model's path), `{mmproj}` (the vision
    /// encoder's path), `{physical_cores}`, `{physical_cores_up_to_8}`, `{profile}` (profile_path; its folder is created)
    /// and `{hot_mlock_gb}` (memory minus 60 GiB, at most 75, at least 0: how much of the hot experts may be locked in RAM).
    pub fn fill(&self, text: &str, models: &Path) -> String {
        let mut t = text.to_string();
        for x in &self.extra {
            let ph = format!("{{extra:{}}}", x.key);
            if t.contains(&ph) {
                t = t.replace(&ph, &models.join(self.extra_local(x)).to_string_lossy());
            }
        }
        if t.contains("{draft}") {
            let draft = self
                .draft_path(models)
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();
            t = t.replace("{draft}", &draft);
        }
        if t.contains("{mmproj}") {
            let mmproj = self
                .mmproj_path(models)
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();
            t = t.replace("{mmproj}", &mmproj);
        }
        if t.contains("{physical_cores}") {
            t = t.replace(
                "{physical_cores}",
                &crate::system::physical_cores().to_string(),
            );
        }
        if t.contains("{physical_cores_up_to_8}") {
            t = t.replace(
                "{physical_cores_up_to_8}",
                &crate::system::physical_cores().min(8).to_string(),
            );
        }
        if t.contains("{profile}") {
            let p = self.profile_path(models);
            if let Some(d) = p.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            // a recipe that brings a profile starts warm the first time (never over one the engine already saved)
            if let Some(src) = self.run.profile.as_deref().filter(|_| !p.exists()) {
                let _ = std::fs::copy(src, &p);
            }
            if let Some(f) = self.run.profile_file.as_deref().filter(|_| !p.exists()) {
                let _ = std::fs::copy(models.join(self.local_path(f)), &p);
            }
            t = t.replace("{profile}", &p.to_string_lossy());
        }
        if t.contains("{hot_mlock_gb}") {
            let gib = crate::system::detect(models).ram_bytes >> 30;
            t = t.replace(
                "{hot_mlock_gb}",
                &gib.saturating_sub(60).min(75).to_string(),
            );
        }
        t
    }

    /// This recipe as it runs on a GPU with `gpu_bytes` of memory: the `[[run.variant]]` with the largest `vram_gib`
    /// the GPU reaches goes over `run` (context, flag values, environment), and the result has no variants left. Without
    /// a fitting variant it is the recipe unchanged.
    pub fn for_gpu(&self, gpu_bytes: u64) -> Recipe {
        let mut r = self.clone();
        let variants = std::mem::take(&mut r.run.variant);
        let Some(v) = variants
            .iter()
            .filter(|v| gpu_bytes >= u64::from(v.vram_gib) << 30)
            .max_by_key(|v| v.vram_gib)
        else {
            return r;
        };
        if v.context.is_some() {
            r.run.context = v.context;
        }
        let mut i = 0;
        while i < v.args.len() {
            let flag = &v.args[i];
            let value = v
                .args
                .get(i + 1)
                .filter(|x| !x.starts_with('-') || x.parse::<f64>().is_ok());
            match (r.run.args.iter().position(|a| a == flag), value) {
                (Some(p), Some(val)) if p + 1 < r.run.args.len() => r.run.args[p + 1] = val.clone(),
                (Some(_), None) => {}
                (_, Some(val)) => r.run.args.extend([flag.clone(), val.clone()]),
                (None, None) => r.run.args.push(flag.clone()),
            }
            i += if value.is_some() { 2 } else { 1 };
        }
        for k in &v.drop_env {
            r.run.env.remove(k);
        }
        r.run.env.extend(v.env.clone());
        r
    }

    /// `run.args` with the placeholders filled in (see `fill`).
    pub fn run_args(&self, models: &Path) -> Vec<String> {
        self.run.args.iter().map(|a| self.fill(a, models)).collect()
    }

    /// `run.env` with the placeholders filled in (see `fill`).
    pub fn run_env(&self, models: &Path) -> Vec<(String, String)> {
        self.run
            .env
            .iter()
            .map(|(k, v)| (k.clone(), self.fill(v, models)))
            .collect()
    }

    /// The file passed to the engine (the first part of a split model).
    pub fn main_file(&self, home: &Path) -> PathBuf {
        self.file_path(home, &self.model.files[0])
    }

    pub fn needs_fle(&self) -> bool {
        self.engine.strict && self.engine.prefer.iter().all(|e| e == "fle")
    }

    /// Bytes still to download into `models` (a model part whose size the recipe does not give counts as the model's
    /// whole size, once).
    pub fn missing_bytes(&self, models: &Path) -> u64 {
        let fetches = self.fetches();
        let parts = self.model.files.len();
        let missing: Vec<&Fetch> = fetches[..parts]
            .iter()
            .filter(|x| !models.join(&x.local).exists())
            .collect();
        let model_missing = !missing.is_empty();
        // per-file sizes known for every missing part: count exactly those
        let known: Option<u64> = missing
            .iter()
            .map(|x| self.model.sizes.get(&x.file).copied())
            .sum();
        let draft_missing = fetches[parts..]
            .iter()
            .filter(|x| !models.join(&x.local).exists())
            .map(|x| x.size)
            .sum::<u64>();
        let model_bytes = match (model_missing, known) {
            (false, _) => 0,
            (true, Some(k)) => k,
            (true, None) => self.model.size,
        };
        model_bytes + draft_missing
    }

    /// Does it fit this machine. Disk: only what is still to download. Memory: what the recipe says it was measured
    /// with (`[requires]`; up to a fifth less is tight: it runs, slower) or, without that, the size rule of the catalog.
    pub fn fit(&self, models: &Path, sys: &crate::system::SysInfo) -> crate::catalog::Fit {
        use crate::catalog::Fit;
        let missing = self.missing_bytes(models);
        if missing > 0 && sys.disk_free_bytes > 0 && missing + (512 << 20) > sys.disk_free_bytes {
            return Fit::TooBig;
        }
        let measured = |need_gib: Option<u32>, have: u64| {
            need_gib.map(|g| {
                let need = u64::from(g) << 30;
                if have >= need * 98 / 100 {
                    Fit::Fits
                } else if have >= need * 8 / 10 {
                    Fit::Tight
                } else {
                    Fit::TooBig
                }
            })
        };
        let ram = measured(self.requires.ram_gib, sys.ram_bytes);
        let vram = measured(self.requires.vram_gib, sys.gpu_usable_bytes).map(|f| {
            if self.requires.vram_is_minimum && f == Fit::Tight {
                Fit::TooBig
            } else {
                f
            }
        });
        if ram.is_none() && vram.is_none() {
            // a mixture-of-experts model whose expert bytes the recipe gives: the experts may stay in RAM. When that does
            // not fit either, the size rule below still decides (it never judges harder than before)
            if self
                .fit_check(sys)
                .is_some_and(|c| c.verdict != crate::fitcheck::Verdict::No)
            {
                return Fit::Fits;
            }
            let size = self.total_size();
            if size == 0 {
                return Fit::Fits;
            }
            // the disk was checked above with what is missing; the rule only judges memory here
            let mut s = sys.clone();
            s.disk_free_bytes = 0;
            return crate::catalog::fit_size(size, self.needs_fle(), &s);
        }
        [ram, vram]
            .into_iter()
            .flatten()
            .fold(Fit::Fits, |a, b| match (a, b) {
                (Fit::TooBig, _) | (_, Fit::TooBig) => Fit::TooBig,
                (Fit::Tight, _) | (_, Fit::Tight) => Fit::Tight,
                _ => Fit::Fits,
            })
    }

    /// Why it does not simply fit, in one sentence with the numbers (None when it fits): the list only says "tight" or
    /// "too big", and a person wants to know whether it is the disk, the memory or the GPU.
    pub fn fit_reason(&self, models: &Path, sys: &crate::system::SysInfo) -> Option<String> {
        use crate::catalog::Fit;
        use crate::system::gib;
        if self.fit(models, sys) == Fit::Fits {
            return None;
        }
        let missing = self.missing_bytes(models);
        if missing > 0 && sys.disk_free_bytes > 0 && missing + (512 << 20) > sys.disk_free_bytes {
            return Some(format!(
                "Needs {} of disk for the download; {} are free.",
                gib(missing),
                gib(sys.disk_free_bytes)
            ));
        }
        if self.requires.ram_gib.is_some() || self.requires.vram_gib.is_some() {
            let mut with = vec![];
            if let Some(r) = self.requires.ram_gib {
                with.push(format!("{r} GB of memory"));
            }
            if let Some(v) = self.requires.vram_gib {
                with.push(format!("a {v} GB GPU"));
            }
            return Some(format!(
                "Measured with {}; this machine has {} of memory and {} for the GPU.",
                with.join(" and "),
                gib(sys.ram_bytes),
                gib(sys.gpu_usable_bytes)
            ));
        }
        if let Some(c) = self.fit_check(sys) {
            return Some(c.line());
        }
        let size = self.total_size();
        Some(crate::catalog::size_reason(size, self.needs_fle(), sys))
    }

    /// One line on the model's licence: the recipe's `license`, or where to read it when the recipe names none.
    pub fn license_line(&self) -> String {
        // a file of your own (`flelink run ./model.gguf`) has no model page: the licence is what its header names
        if self.model.repo.starts_with("local/") {
            return match self.license.trim() {
                "" => "Licence: not named in the file".to_string(),
                l => format!("Licence: {l} (as the file names it)"),
            };
        }
        let page = format!("https://huggingface.co/{}", self.model.repo);
        if self.license.trim().is_empty() {
            format!("Licence: not stated in the recipe, see {page}")
        } else {
            format!("Licence: {} (model page: {page})", self.license.trim())
        }
    }

    /// The least context this recipe's use needs (`run.min_context`, else the agent minimum).
    pub fn min_context(&self) -> u32 {
        self.run
            .min_context
            .unwrap_or(crate::plan::AGENT_MIN_CONTEXT)
    }

    /// The model's shape for the fit check before the download, when the recipe gives its expert bytes or KV cache
    /// per token (`model.expert_size`, `model.kv_per_token`); None otherwise.
    pub fn shape(&self) -> Option<crate::fitcheck::Shape> {
        // only a mixture-of-experts model takes the new way; a dense one keeps the size rule of the catalog
        (self.model.expert_size > 0).then(|| {
            crate::fitcheck::Shape {
                // the draft model sits on the GPU next to the dense part
                total: self.model.size + self.draft.as_ref().map_or(0, |d| d.size),
                experts: self.model.expert_size.min(self.model.size),
                kv_per_token: self.model.kv_per_token as f64,
            }
        })
    }

    /// Whole on the GPU, experts in RAM or no, at the recipe's context (32768 when it sets none), from the shape the
    /// recipe gives; None without one. The draft model counts on the GPU; the vision encoder and extra files (an n-gram
    /// table read from disk) do not: a measured `[requires]` is the answer for recipes that bring them.
    pub fn fit_check(&self, sys: &crate::system::SysInfo) -> Option<crate::fitcheck::FitCheck> {
        let shape = self.shape()?;
        let ctx = self.run.context.unwrap_or(crate::fitcheck::DEFAULT_CTX);
        Some(crate::fitcheck::check(&shape, ctx, sys))
    }

    /// Put the recipe's start values over an automatic plan; `models` is the models folder (for `{draft}`).
    pub fn apply(&self, plan: &mut crate::plan::Plan, models: &Path) {
        if let Some(c) = self.run.context {
            plan.ctx = c;
            if let Some(i) = plan.args.iter().position(|a| a == "-c") {
                if i + 1 < plan.args.len() {
                    plan.args[i + 1] = c.to_string();
                }
            }
        }
        plan.args.extend(self.run_args(models));
        for (k, v) in self.run_env(models) {
            match plan.env.iter_mut().find(|(a, _)| *a == k) {
                Some(e) => e.1 = v,
                None => plan.env.push((k, v)),
            }
        }
        self.drop_unset(&mut plan.env);
    }

    /// Remove the automatic values the recipe does not want (`run.unset_env`); its own `run.env` stays.
    pub fn drop_unset(&self, env: &mut Vec<(String, String)>) {
        env.retain(|(k, _)| !self.run.unset_env.contains(k) || self.run.env.contains_key(k));
    }
}

/// Recipes that ship as TOML because the catalog's fields do not cover them (a draft model, engine flags).
const BUILTIN_TOML: [&str; 10] = [
    include_str!("../recipes/deepseek-v41-ista.toml"),
    include_str!("../recipes/deepseek-v41-ista-dspark.toml"),
    include_str!("../recipes/deepseek-v41-ista-iq1m.toml"),
    include_str!("../recipes/rin-deepseek-v41-dspark.toml"),
    include_str!("../recipes/katy-27b-dflash.toml"),
    include_str!("../recipes/kate-27b-dspine.toml"),
    include_str!("../recipes/tess-35b-a3b.toml"),
    include_str!("../recipes/tess-35b-a3b-24gb.toml"),
    include_str!("../recipes/qwen4-35b-a3b-ista.toml"),
    include_str!("../recipes/swift-qwen4-35b-a3b.toml"),
];

/// The built-in catalog as recipes, then the built-in TOML recipes.
pub fn builtin() -> Vec<Recipe> {
    let mut out = builtin_catalog();
    out.extend(
        BUILTIN_TOML
            .iter()
            .map(|t| Recipe::parse(t, "builtin").expect("a built-in recipe is valid")),
    );
    out
}

fn builtin_catalog() -> Vec<Recipe> {
    catalog::builtin()
        .into_iter()
        .map(|m| {
            let mut sha = BTreeMap::new();
            if let Some(s) = m.sha256 {
                sha.insert(m.file.to_string(), s.to_string());
            }
            // short names for lists; the catalog's Qwen3.8 quants already have short titles
            let name = match m.id {
                "llama-3.2-1b" => "Llama 3.2 1B",
                "llama-3.2-1b-q8" => "Llama 3.2 1B (Q8_0)",
                _ => "",
            };
            Recipe {
                id: m.id.into(),
                title: m.title.into(),
                name: name.into(),
                note: m.note.into(),
                // the catalog's notes are one plain sentence already
                summary: m.note.into(),
                license: m.license.into(),
                // the small Llamas answer at once; the big FLE quants know a lot and call tools
                uses: if m.id.starts_with("fle-") {
                    vec!["code".into(), "agent".into(), "knowledge".into()]
                } else {
                    vec!["quick".into()]
                },
                model: ModelSpec {
                    repo: m.repo.into(),
                    revision: "main".into(),
                    files: m.files.iter().map(|f| f.to_string()).collect(),
                    sha256: sha,
                    size: m.size,
                    sizes: BTreeMap::new(),
                    save_as: BTreeMap::new(),
                    expert_size: 0,
                    kv_per_token: 0,
                },
                draft: None,
                mmproj: None,
                extra: Vec::new(),
                engine: EngineSpec {
                    prefer: if m.fle_only {
                        vec!["fle".into()]
                    } else {
                        vec![]
                    },
                    strict: m.fle_only,
                    ..EngineSpec::default()
                },
                run: RunSpec::default(),
                requires: Requires::default(),
                chat: ChatSpec::default(),
                // the catalog's speeds were measured by hand or on a Mac (flelink.run), not through a recipe on a card
                measured: Vec::new(),
                source: "builtin".into(),
            }
        })
        .collect()
}

fn read_dir_recipes(dir: &Path, source: &str, out: &mut Vec<Recipe>, problems: &mut Vec<String>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut files: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .collect();
    files.sort();
    for p in files {
        let text = std::fs::read_to_string(&p).unwrap_or_default();
        let src = if source.is_empty() {
            p.to_string_lossy().to_string()
        } else {
            format!(
                "{source}: {}",
                p.file_name().unwrap_or_default().to_string_lossy()
            )
        };
        match Recipe::parse(&text, &src) {
            Ok(r) => out.push(r),
            Err(e) => problems.push(format!("{e:#}")),
        }
    }
}

/// Every recipe this data folder knows, later sources replacing earlier ones with the same id, and the files that could
/// not be read (shown, never fatal).
pub fn load_all(home: &Path) -> (Vec<Recipe>, Vec<String>) {
    let mut all = builtin();
    let mut problems = vec![];
    read_dir_recipes(&home.join("recipes"), "", &mut all, &mut problems);
    if let Ok(rd) = std::fs::read_dir(home.join("plugins")) {
        let mut dirs: Vec<PathBuf> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        dirs.sort();
        for d in dirs {
            let id = d
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            read_dir_recipes(
                &d.join("recipes"),
                &format!("plugin {id}"),
                &mut all,
                &mut problems,
            );
        }
    }
    let mut out: Vec<Recipe> = vec![];
    for r in all {
        match out.iter_mut().find(|x| x.id == r.id) {
            Some(x) => *x = r,
            None => out.push(r),
        }
    }
    (out, problems)
}

/// What a recipe may set in the engine's environment: the engine's own switches. Not `LD_PRELOAD` and its kin
/// (`GGML_BACKEND_PATH`, `CUDA_INJECTION64_PATH`), which would load code from a file the recipe brought.
fn env_allowed(k: &str) -> bool {
    !k.is_empty()
        && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && k != "GGML_BACKEND_PATH"
        && (k.starts_with("FLE_")
            || k.starts_with("GGML_")
            || k.starts_with("LLAMA_")
            || k == "CUDA_VISIBLE_DEVICES"
            || k == "CUDA_DEVICE_ORDER")
}

/// A recipe this machine already has, by id.
pub fn find(home: &Path, what: &str) -> Result<Recipe> {
    let (all, _) = load_all(home);
    all.into_iter()
        .find(|r| r.id == what)
        .with_context(|| format!("no recipe '{what}' (try: flelink recipes)"))
}

/// Does this name a recipe from outside: a URL or a file someone may have sent?
pub fn is_foreign(what: &str) -> bool {
    what.starts_with("https://") || what.ends_with(".toml")
}

/// A recipe as a person types it: the full id, a part of an id only one recipe has (`flelink run katy`), a `.toml` file
/// or an `https://` URL.
pub fn find_typed(home: &Path, what: &str) -> Result<Recipe> {
    if what.starts_with("https://") {
        let text = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()?
            .get(what)
            .send()
            .and_then(|r| r.error_for_status())
            .with_context(|| format!("could not fetch {what}"))?
            .text()?;
        return Recipe::parse(&text, what);
    }
    if what.ends_with(".toml") {
        let text =
            std::fs::read_to_string(what).with_context(|| format!("could not read {what}"))?;
        return Recipe::parse(&text, what);
    }
    if is_gguf_path(what) {
        return from_gguf(home, Path::new(what));
    }
    pick_typed(load_all(home).0, what)
}

/// Does this name a model file on this machine: a `.gguf` file, or a folder with one (only when it is written as a path,
/// so a recipe id is never taken for a folder of the same name)?
pub fn is_gguf_path(what: &str) -> bool {
    let p = Path::new(what);
    let named = p
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("gguf"));
    named || (what.contains(['/', '\\']) && p.is_dir())
}

/// `flelink run ./model.gguf` (Max 17.12.2026, "für Experten und Anfänger"): a model file that is already here, as a
/// recipe. All parts of a split model and a vision encoder (`mmproj*.gguf`) next to it come along; they are linked into
/// `<data>/models/local__<name>/` like a found copy (`locate`), never moved or copied. The engine is the one that fits
/// this machine, the fit check counts the real bytes and the experts of a mixture-of-experts model.
pub fn from_gguf(home: &Path, path: &Path) -> Result<Recipe> {
    let m = crate::gguf::read_model(path)?;
    if !m.missing.is_empty() {
        let names: Vec<String> = m
            .missing
            .iter()
            .map(|p| {
                p.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string()
            })
            .collect();
        return Err(crate::FleError::new(
            format!(
                "{} parts of this model are missing: {}",
                names.len(),
                names.join(", ")
            ),
            "Put every part next to the first one, or wait for the download to finish.",
        )
        .into());
    }
    let first_name = m
        .first
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let stem: String = first_name
        .trim_end_matches(".gguf")
        .trim_end_matches(".GGUF")
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches(['-', '.'])
        .chars()
        .take(80)
        .collect();
    let stem = if stem.is_empty() {
        "model".to_string()
    } else {
        stem
    };
    let repo = format!("local/{stem}");
    let dir = home.join("models").join(format!("local__{stem}"));
    let mut files = vec![];
    for part in &m.parts {
        let name = part
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        link_here(part, &dir.join(&name))?;
        files.push(name);
    }
    let side = crate::gguf::sidecars(&m.first);
    let mmproj = side["mmproj"]
        .as_str()
        .map(PathBuf::from)
        .filter(|p| p.is_file());
    let mut text = format!(
        "id = {id}\ntitle = {title}\nnote = {note}\n",
        id = toml_str(&format!("local-{stem}")),
        title = toml_str(&m.name),
        note = toml_str(&format!("On this machine: {}", m.first.display())),
    );
    if let Some(l) = m.license() {
        text += &format!("license = {}\n", toml_str(&l));
    }
    text += &format!(
        "[model]\nrepo = {}\nfiles = [{}]\nsize = {}\nexpert_size = {}\n",
        toml_str(&repo),
        files
            .iter()
            .map(|f| toml_str(f))
            .collect::<Vec<_>>()
            .join(", "),
        m.size,
        m.expert_bytes
    );
    if let Some(mm) = mmproj {
        let name = mm
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        link_here(&mm, &dir.join(&name))?;
        let size = std::fs::metadata(&mm).map(|x| x.len()).unwrap_or(0);
        text += &format!("[mmproj]\nfile = {}\nsize = {size}\n", toml_str(&name));
        text += "[run]\nargs = [\"-mm\", \"{mmproj}\"]\n";
    }
    let mut r = Recipe::parse(&text, &m.first.to_string_lossy())?;
    r.source = m.first.to_string_lossy().to_string();
    Ok(r)
}

fn toml_str(s: &str) -> String {
    toml::Value::String(s.to_string()).to_string()
}

/// A link from the models folder to a file that stays where it is; an older link of the same name is replaced, a real
/// file of the same name and size is kept.
fn link_here(from: &Path, to: &Path) -> Result<()> {
    let from = std::fs::canonicalize(from)
        .with_context(|| format!("could not read {}", from.display()))?;
    if let Ok(meta) = std::fs::symlink_metadata(to) {
        if meta.file_type().is_symlink() {
            if std::fs::canonicalize(to).ok().as_deref() == Some(from.as_path()) {
                return Ok(());
            }
            std::fs::remove_file(to)?;
        } else if std::fs::canonicalize(to).ok().as_deref() == Some(from.as_path())
            || meta.len()
                == std::fs::metadata(&from)
                    .map(|m| m.len())
                    .unwrap_or(u64::MAX)
        {
            return Ok(());
        } else {
            bail!(
                "{} is taken by another file; move it away or rename the model file",
                to.display()
            );
        }
    }
    crate::locate::link(&from, to).map_err(|e| {
        crate::FleError::new(
            format!("could not link {} into {}: {e}", from.display(), to.display()),
            if cfg!(windows) {
                "On Windows the model has to be on the same drive as the FLE Link data folder (a hard link), or copy it there."
            } else {
                "Check that the models folder is writable."
            },
        )
        .into()
    })
}

fn pick_typed(all: Vec<Recipe>, what: &str) -> Result<Recipe> {
    if let Some(r) = all.iter().find(|r| r.id == what) {
        return Ok(r.clone());
    }
    let part = what.to_lowercase();
    let mut hits: Vec<Recipe> = all
        .into_iter()
        .filter(|r| r.id.to_lowercase().contains(&part))
        .collect();
    match hits.len() {
        0 => bail!("no recipe '{what}' (try: flelink recipes)"),
        1 => Ok(hits.remove(0)),
        _ => {
            let ids: Vec<&str> = hits.iter().map(|r| r.id.as_str()).collect();
            bail!("'{what}' fits several recipes: {}", ids.join(", "))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every file in recipes/ ships in the binary. kate-27b-dspine.toml lay there from 0.1.16 on but was missing from
    /// BUILTIN_TOML, so `flelink run kate-27b-dspine` answered "no recipe" in 0.1.16 and 0.1.17.
    #[test]
    fn every_recipe_file_is_built_in() {
        let ids: std::collections::BTreeSet<String> = builtin().into_iter().map(|r| r.id).collect();
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recipes");
        let mut n = 0;
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().and_then(|e| e.to_str()) != Some("toml") {
                continue;
            }
            let r = Recipe::parse(&std::fs::read_to_string(&path).unwrap(), "test").unwrap();
            assert!(
                ids.contains(&r.id),
                "{} is in recipes/ but not in BUILTIN_TOML",
                path.display()
            );
            n += 1;
        }
        assert_eq!(n, BUILTIN_TOML.len(), "BUILTIN_TOML and recipes/ differ");
        assert!(ids.contains("kate-27b-dspine"));
    }

    /// `[[extra]]`: downloaded after the draft and the vision encoder, `{extra:<key>}` becomes the file's path, and
    /// Tess' 24/16 GB recipe keeps the experts in RAM on 16 GB but on the card from 23 GiB.
    #[test]
    fn extra_files_and_tess_variants() {
        let all = builtin();
        let tess = all.iter().find(|r| r.id == "tess-35b-a3b").unwrap();
        let f = tess.fetches();
        let files: Vec<&str> = f.iter().map(|x| x.file.as_str()).collect();
        assert_eq!(
            files,
            [
                "Tess-Qwen4-35B-A3B-32GB.gguf",
                "Tess-Qwen4-35B-A3B-MTPv2-Q8_0.gguf",
                "mmproj-Qwen4-35B-A3B-BF16.gguf",
                "Tess-Qwen4-35B-A3B-PLE-BF16.gguf",
                "tess-mtp-vocab.txt"
            ]
        );
        assert_eq!(f[3].size, 40960920384);
        let models = std::path::Path::new("/m");
        let args = tess.run_args(models);
        // compared as paths: on Windows the joined path has backslashes
        let i = args.iter().position(|a| a == "--ple").unwrap();
        assert_eq!(
            std::path::Path::new(&args[i + 1]),
            models.join("sirfyyn__Tess-Qwen4-35B-A3B-FLE-GGUF/Tess-Qwen4-35B-A3B-PLE-BF16.gguf")
        );
        let mm = args.iter().position(|a| a == "-mm").unwrap();
        assert_eq!(
            std::path::Path::new(&args[mm + 1]).file_name().unwrap(),
            "mmproj-Qwen4-35B-A3B-BF16.gguf"
        );
        assert!(args
            .iter()
            .all(|a| !a.contains("{extra:") && !a.contains("{mmproj}")));
        assert!(tess
            .run_env(models)
            .iter()
            .any(|(k, v)| k == "FLE_MTP_VOCAB"
                && std::path::Path::new(v).file_name().unwrap() == "tess-mtp-vocab.txt"));
        assert_eq!(
            tess.draft_path(models).unwrap().file_name().unwrap(),
            "Tess-Qwen4-35B-A3B-MTPv2-Q8_0.gguf"
        );
        let klein = all.iter().find(|r| r.id == "tess-35b-a3b-24gb").unwrap();
        let ncmoe = |r: &Recipe| {
            let a = &r.run.args;
            a[a.iter().position(|x| x == "-ncmoe").unwrap() + 1].clone()
        };
        assert_eq!(ncmoe(&klein.for_gpu(16 << 30)), "41");
        let g24 = klein.for_gpu(24 << 30);
        assert_eq!(ncmoe(&g24), "0");
        assert_eq!(g24.run.context, Some(65536));
        // a placeholder without a matching [[extra]] is refused
        let mut bad = tess.clone();
        bad.run.args.push("{extra:fehlt}".into());
        assert!(bad.check().is_err());
    }

    /// Qwen 4 entirely on a 16 GB card (ISTA's IQ3_XXS, and UkisAI's Swift in the same layout): the MTP layer in the model
    /// file drafts (no `[draft]`, no `-md`), and the n-gram table and the draft vocabulary are Tess' files, as measured, so
    /// the Qwen 4 recipes keep one copy of the 41 GB table.
    #[test]
    fn qwen4_on_16gb_drafts_from_the_model_file_and_shares_tess_tables() {
        let all = builtin();
        let models = std::path::Path::new("/m");
        let after = |args: &[String], flag: &str| {
            args[args.iter().position(|a| a == flag).unwrap() + 1].clone()
        };
        let tess = all.iter().find(|r| r.id == "tess-35b-a3b").unwrap();
        let tess_args = tess.run_args(models);
        for id in ["qwen4-35b-a3b-ista", "swift-qwen4-35b-a3b"] {
            let r = all.iter().find(|r| r.id == id).unwrap();
            assert!(r.draft.is_none() && r.mmproj.is_none(), "{id}");
            let args = r.run_args(models);
            assert_eq!(after(&args, "--spec-type"), "draft-mtp", "{id}");
            assert!(!args.iter().any(|a| a == "-md"), "{id}");
            assert_eq!(after(&args, "-ngl"), "99", "{id}");
            assert_eq!(
                after(&args, "--ple"),
                after(&tess_args, "--ple"),
                "{id}: Tess' n-gram table"
            );
            assert_eq!(r.run_env(models), tess.run_env(models), "{id}");
            assert_eq!(r.run.context, Some(32768));
            assert_eq!(r.requires.vram_gib, Some(16));
            assert!(r.requires.vram_is_minimum);
            let f = r.fetches();
            assert_eq!(f.len(), 3, "{id}: model, n-gram table, vocabulary");
            assert_eq!(f[1].repo, "sirfyyn/Tess-Qwen4-35B-A3B-FLE-GGUF");
            assert_eq!(f[1].size, 40960920384);
        }
    }

    /// `[[run.variant]]`: the largest floor the GPU reaches wins, flags keep one value, smaller cards keep the base.
    #[test]
    fn for_gpu_takes_the_largest_variant_the_gpu_reaches() {
        let kate = builtin()
            .into_iter()
            .find(|r| r.id == "kate-27b-dspine")
            .unwrap();
        assert!(!kate.run.variant.is_empty());
        let small = kate.for_gpu(16 << 30);
        assert_eq!(small.run.context, kate.run.context);
        assert_eq!(small.run.args, kate.run.args);
        assert_eq!(small.run.env, kate.run.env);
        assert!(small.run.variant.is_empty());
        let big = kate.for_gpu(32 << 30);
        assert!(big.run.variant.is_empty());
        assert!(big.run.context > kate.run.context);
        for flag in ["-ctk", "-ctv"] {
            let at: Vec<usize> = big
                .run
                .args
                .iter()
                .enumerate()
                .filter(|(_, a)| *a == flag)
                .map(|(i, _)| i)
                .collect();
            assert_eq!(at.len(), 1, "{flag} once");
            assert_eq!(big.run.args[at[0] + 1], "f16");
        }
        assert!(!big.run.env.contains_key("LLAMA_ATTN_ROT_DISABLE"));
        assert_eq!(
            big.run.env.get("FLE_RS_VIEW").map(String::as_str),
            Some("1")
        );

        let mut r = kate.clone();
        r.run.variant = vec![
            RunVariant {
                vram_gib: 20,
                args: vec!["-ub".into(), "256".into(), "--no-mmap".into()],
                ..Default::default()
            },
            RunVariant {
                vram_gib: 40,
                args: vec!["-ub".into(), "1024".into()],
                ..Default::default()
            },
        ];
        let mid = r.for_gpu(24 << 30);
        assert!(mid.run.args.windows(2).any(|w| w == ["-ub", "256"]));
        assert!(mid.run.args.iter().any(|a| a == "--no-mmap"));
        let top = r.for_gpu(48 << 30);
        assert!(top.run.args.windows(2).any(|w| w == ["-ub", "1024"]));
        assert!(!top.run.args.iter().any(|a| a == "--no-mmap"));
        // a variant's environment is checked like the recipe's own
        let mut bad = kate.clone();
        bad.run.variant[0]
            .env
            .insert("LD_PRELOAD".into(), "/tmp/x.so".into());
        assert!(Recipe::parse(&bad.to_toml(), "test").is_err());
    }

    #[test]
    fn a_recipe_cannot_set_what_loads_code() {
        let base = builtin()
            .into_iter()
            .find(|r| r.id == "katy-27b-dflash")
            .unwrap();
        let with = |k: &str| {
            let mut r = base.clone();
            r.run.env.insert(k.to_string(), "1".into());
            Recipe::parse(&r.to_toml(), "test")
        };
        for bad in [
            "LD_PRELOAD",
            "LD_LIBRARY_PATH",
            "DYLD_INSERT_LIBRARIES",
            "CUDA_INJECTION64_PATH",
            "GGML_BACKEND_PATH",
            "PATH",
        ] {
            assert!(with(bad).is_err(), "{bad}");
        }
        for ok in [
            "FLE_MOE_POOL",
            "GGML_CUDA_GRAPH_OPT",
            "LLAMA_ARG_THREADS",
            "CUDA_VISIBLE_DEVICES",
        ] {
            assert!(with(ok).is_ok(), "{ok}");
        }
    }

    #[test]
    fn only_a_url_or_a_file_counts_as_foreign() {
        assert!(is_foreign("https://example.com/r.toml"));
        assert!(is_foreign("shared.toml"));
        assert!(!is_foreign("katy"));
    }

    #[test]
    fn a_part_of_an_id_is_enough_when_only_one_recipe_has_it() {
        assert_eq!(pick_typed(builtin(), "KATY").unwrap().id, "katy-27b-dflash");
        assert_eq!(
            pick_typed(builtin(), "deepseek-v41-ista").unwrap().id,
            "deepseek-v41-ista",
            "the full id wins over longer ids that contain it"
        );
        let many = pick_typed(builtin(), "deepseek").unwrap_err().to_string();
        assert!(many.contains("deepseek-v41-ista-dspark"), "{many}");
        let none = pick_typed(builtin(), "nothing").unwrap_err().to_string();
        assert!(none.contains("flelink recipes"), "{none}");
    }

    const EXAMPLE: &str = r#"
id = "qwen-coder-long"
title = "Qwen coder with a long context"
[model]
repo = "owner/Qwen-Coder-GGUF"
files = ["Q4/qwen-Q4_K_M-00001-of-00002.gguf", "Q4/qwen-Q4_K_M-00002-of-00002.gguf"]
size = 20000000000
[engine]
prefer = ["fle", "upstream"]
[run]
context = 65536
args = ["--cache-reuse", "256"]
env = { FLE_MOE_CACHE_BIAS = "0.002" }
[chat]
thinking = false
temperature = 0.2
"#;

    #[test]
    fn a_recipe_carries_a_short_name_and_its_measured_speeds() {
        let text = EXAMPLE.replacen(
            "title = \"Qwen coder with a long context\"",
            "title = \"Qwen coder with a long context\"\nname = \"Qwen coder\"",
            1,
        ) + "[[measured]]\ntok_s = 120.5\ngpu_gib = 30\non = \"32 GB card, agent tasks\"\n\n\
             [[measured]]\ntok_s = 40\ngpu_gib = 15\ngpu_gib_max = 20\nram_gib = 32\non = \"16 GB card\"\n";
        let r = Recipe::parse(&text, "test").unwrap();
        assert_eq!(r.name, "Qwen coder");
        assert_eq!(r.measured.len(), 2);
        assert_eq!(r.measured[1].gpu_gib_max, 20.0);
        // shared as TOML and read again, nothing is lost
        assert_eq!(Recipe::parse(&r.to_toml(), "test").unwrap(), r);
        // a speed without where it was measured, or a range the wrong way round, is refused
        let no_on = EXAMPLE.to_string() + "[[measured]]\ntok_s = 1\non = \" \"\n";
        assert!(Recipe::parse(&no_on, "test").is_err());
        let upside_down = EXAMPLE.to_string()
            + "[[measured]]\ntok_s = 1\ngpu_gib = 20\ngpu_gib_max = 16\non = \"x\"\n";
        assert!(Recipe::parse(&upside_down, "test").is_err());
        // the built-in Tess recipe brings its 32 GB measurement
        let tess = find(std::path::Path::new("/nonexistent"), "tess-35b-a3b").unwrap();
        assert!(!tess.name.is_empty());
        assert!(tess
            .measured
            .iter()
            .any(|m| m.tok_s == 239.5 && m.gpu_gib == 30.0));
    }

    #[test]
    fn an_engine_older_than_the_recipe_wants_is_recognised_by_its_folder() {
        assert!(engine_too_old(
            "/d/engines/fle-cuda-v1.2.2/fle-b70fc06e-bin/llama-server",
            "v1.2.3"
        ));
        assert!(!engine_too_old(
            "/d/engines/fle-cuda-v1.2.3/fle-d90513f3-bin/llama-server",
            "v1.2.3"
        ));
        assert!(!engine_too_old(
            "/d/engines/fle-cuda-v1.10.0/x/llama-server",
            "v1.2.3"
        ));
        assert!(
            !engine_too_old("/usr/local/bin/llama-server", "v1.2.3"),
            "an own build is not refused"
        );
        let r = find(std::path::Path::new("/nonexistent"), "deepseek-v41-ista").unwrap();
        assert_eq!(r.engine.min_version.as_deref(), Some("v1.2.5"));
    }

    #[test]
    fn a_release_belongs_to_its_line_by_its_version() {
        use EngineLine::*;
        for (t, l) in [
            ("v1.2.1", Moe),
            ("v1.2.6", Moe),
            ("v1.2.7", Moe),
            ("v1.2.12", Moe),
            ("v1.3.0", Dense),
            ("v1.3.0-rc1", Dense),
            ("v1.3.4", Dense),
            ("v1.4.0", Dense),
            ("v1.10.0", Dense),
            ("fle-cuda-v1.2.6", Moe),
            ("fle-cuda-v1.3.0", Dense),
            (
                "/d/engines/fle-cuda-v1.2.6/fle-d90513f3-bin/llama-server",
                Moe,
            ),
            ("/d/engines/fle-cuda-v1.3.1/bin/llama-server", Dense),
        ] {
            assert_eq!(EngineLine::of(t), Some(l), "{t}");
        }
        assert_eq!(EngineLine::of("/usr/local/bin/llama-server"), None);
        // FLE 2.x is a package of its own: in neither line, and no line admits it
        assert_eq!(EngineLine::of("v2.0.0"), None);
        assert!(!Dense.admits("v2.0.0") && !Moe.admits("fle-cuda-v2.1.0"));
        assert!(
            Dense.admits("/usr/local/bin/llama-server"),
            "an own build is not refused"
        );
        assert!(Moe.admits("v1.2.9") && !Moe.admits("v1.3.0"));
        assert!(Dense.admits("v1.3.0") && !Dense.admits("v1.2.6"));
        let spec = EngineSpec {
            max_version: Some("v1.2.8".into()),
            ..EngineSpec::default()
        };
        assert!(spec.admits("fle-cuda-v1.2.8") && !spec.admits("fle-cuda-v1.2.9"));
    }

    #[test]
    fn the_line_defaults_to_moe_and_must_agree_with_the_version_bounds() {
        let base = "id = \"x\"\ntitle = \"X\"\n[model]\nrepo = \"a/b\"\nfiles = [\"m.gguf\"]\n[engine]\nprefer = [\"fle\"]\n";
        let r = Recipe::parse(base, "t").unwrap();
        assert_eq!(r.engine.line, EngineLine::Moe);
        assert!(
            !r.to_toml().contains("line"),
            "the default is not written out"
        );
        let dense = format!("{base}line = \"dense\"\nmin_version = \"v1.3.0\"\n");
        let r = Recipe::parse(&dense, "t").unwrap();
        assert_eq!(r.engine.line, EngineLine::Dense);
        assert!(r.to_toml().contains("line = \"dense\""));
        let e = Recipe::parse(&format!("{base}min_version = \"v1.3.0\"\n"), "t").unwrap_err();
        assert!(format!("{e:#}").contains("dense line"), "{e:#}");
        let e = Recipe::parse(
            &format!("{base}line = \"dense\"\nmax_version = \"v1.2.6\"\n"),
            "t",
        )
        .unwrap_err();
        assert!(format!("{e:#}").contains("moe line"), "{e:#}");
        assert!(Recipe::parse(&format!("{base}line = \"big\"\n"), "t").is_err());
        let e = Recipe::parse(
            &format!("{base}min_version = \"v1.2.6\"\nmax_version = \"v1.2.5\"\n"),
            "t",
        )
        .unwrap_err();
        assert!(format!("{e:#}").contains("older than"), "{e:#}");
    }

    #[test]
    fn every_builtin_recipe_names_its_line() {
        for r in builtin().into_iter().filter(|r| r.source == "builtin") {
            if let Some(min) = &r.engine.min_version {
                assert_eq!(EngineLine::of(min), Some(r.engine.line), "{}", r.id);
            }
        }
        for id in [
            "rin-deepseek-v41-dspark",
            "katy-27b-dflash",
            "deepseek-v41-ista",
        ] {
            let r = find(std::path::Path::new("/nonexistent"), id).unwrap();
            assert_eq!(r.engine.line, EngineLine::Moe, "{id}");
        }
    }

    #[test]
    fn a_recipe_drops_automatic_values_brings_a_profile_and_names_a_ready_line() {
        let dir = std::env::temp_dir().join(format!("flelink-recipe-run-{}", std::process::id()));
        let models = dir.join("models");
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("measured.prof");
        std::fs::write(&src, b"profile").unwrap();
        let text = EXAMPLE.replace(
            "env = { FLE_MOE_CACHE_BIAS = \"0.002\" }",
            &format!(
                "env = {{ FLE_MOE_CACHE_BIAS = \"0.002\", FLE_MOE_PROFILE = \"{{profile}}\", FLE_MOE_OBS_MAXTOK = \"4\" }}\n\
                 unset_env = [\"FLE_MOE_ADMIT_FREQ\", \"FLE_MOE_OBS_MAXTOK\"]\nprofile = '{}'\nready_log = \"[fle-store] warm start\"",
                src.display()
            ),
        );
        let r = Recipe::parse(&text, "test").unwrap();
        let mut plan = crate::plan::Plan {
            env: vec![
                ("FLE_MOE_ADMIT_FREQ".into(), "2000".into()),
                ("FLE_MOE_EVICT_OLDEST".into(), "32".into()),
            ],
            args: vec!["-c".into(), "8192".into()],
            port: 1,
            ctx: 8192,
        };
        r.apply(&mut plan, &models);
        let keys: Vec<&str> = plan.env.iter().map(|(k, _)| k.as_str()).collect();
        assert!(
            !keys.contains(&"FLE_MOE_ADMIT_FREQ"),
            "an automatic value the recipe unsets is gone"
        );
        assert!(keys.contains(&"FLE_MOE_EVICT_OLDEST"), "the others stay");
        assert!(
            keys.contains(&"FLE_MOE_OBS_MAXTOK"),
            "a value the recipe sets itself stays, though it is listed"
        );
        assert_eq!(
            std::fs::read(r.profile_path(&models)).unwrap(),
            b"profile",
            "the profile was copied in"
        );
        assert_eq!(r.run.ready_log.as_deref(), Some("[fle-store] warm start"));
        // a saved profile is never overwritten by the recipe's
        std::fs::write(r.profile_path(&models), b"saved").unwrap();
        r.apply(&mut plan, &models);
        assert_eq!(std::fs::read(r.profile_path(&models)).unwrap(), b"saved");
        // checks
        assert!(Recipe::parse(
            &EXAMPLE.replace("context = 65536", "context = 65536\nprofile = \"rel.prof\""),
            "t"
        )
        .is_err());
        assert!(Recipe::parse(
            &EXAMPLE.replace("context = 65536", "context = 65536\nunset_env = [\"A B\"]"),
            "t"
        )
        .is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn parse_check_and_round_trip() {
        let r = Recipe::parse(EXAMPLE, "test").unwrap();
        assert_eq!(r.model.files.len(), 2);
        assert_eq!(r.run.context, Some(65536));
        let again = Recipe::parse(&r.to_toml(), "again").unwrap();
        assert_eq!(again.model, r.model);
        assert_eq!(again.run, r.run);
        assert_eq!(again.chat, r.chat);
    }

    #[test]
    fn refuses_bad_values() {
        let bad = |from: &str, to: &str| Recipe::parse(&EXAMPLE.replace(from, to), "t").is_err();
        assert!(bad("qwen-coder-long", "../evil"));
        assert!(bad(
            "Q4/qwen-Q4_K_M-00001-of-00002.gguf",
            "../../etc/passwd.gguf"
        ));
        assert!(bad("owner/Qwen-Coder-GGUF", "not a repo"));
        assert!(bad("owner/Qwen-Coder-GGUF", "../x"));
        assert!(bad("FLE_MOE_CACHE_BIAS", "\"BAD NAME\""));
        assert!(bad("context = 65536", "context = 10"));
        assert!(bad("temperature = 0.2", "temperature = 0.2\nunknown = 1"));
    }

    #[test]
    fn apply_overrides_the_plan() {
        let r = Recipe::parse(EXAMPLE, "test").unwrap();
        let mut p = crate::plan::Plan {
            env: vec![("FLE_MOE_CACHE_BIAS".into(), "0.001".into())],
            args: vec!["-c".into(), "8192".into(), "--jinja".into()],
            port: 8080,
            ctx: 8192,
        };
        r.apply(&mut p, Path::new("/m"));
        assert_eq!(p.ctx, 65536);
        assert_eq!(p.args, ["-c", "65536", "--jinja", "--cache-reuse", "256"]);
        assert_eq!(
            p.env,
            [("FLE_MOE_CACHE_BIAS".to_string(), "0.002".to_string())]
        );
    }

    #[test]
    fn builtin_split_model_lists_every_part() {
        let fle = builtin().into_iter().find(|r| r.id == "fle-iq3-m").unwrap();
        assert!(fle.model.files.len() > 1, "{:?}", fle.model.files);
        assert!(fle.needs_fle());
    }

    #[test]
    fn a_draft_model_is_fetched_and_named_in_the_arguments() {
        let r = builtin()
            .into_iter()
            .find(|r| r.id == "deepseek-v41-ista-dspark")
            .unwrap();
        assert!(r.needs_fle());
        let f = r.fetches();
        assert_eq!(f.len(), 7);
        // the Engram file is stored as the sixth part of the split
        assert_eq!(
            f[5].local,
            PathBuf::from("ISTA-DASLab__DeepSeek-V4.1-Flash-1017-GSQ-RCO-GGUF/DeepSeek-V4.1-Flash-1017-GSQ-RCO-IQ2_XXS-00006-of-00006.gguf")
        );
        assert_eq!(f[5].file, "DeepSeek-V4.1-Flash-Engram-IQ4_NL.gguf");
        assert_eq!(
            f[6].repo,
            "sirfyyn/DeepSeek-V4.1-Flash-1017-DSpark-FLE-GGUF"
        );
        assert_eq!(f[6].size, 5_216_519_072);
        let models = Path::new("/m");
        let args = r.run_args(models);
        let md = args.iter().position(|a| a == "-md").unwrap();
        assert_eq!(
            Path::new(&args[md + 1]),
            models.join("sirfyyn__DeepSeek-V4.1-Flash-1017-DSpark-FLE-GGUF/FLE-DSpark-V4.1-1017-Q2K-Q8.gguf")
        );
        let t = args.iter().position(|a| a == "-t").unwrap();
        assert_eq!(args[t + 1], crate::system::physical_cores().to_string());
        // the TOML that `flelink recipe` prints reads back the same
        assert_eq!(Recipe::parse(&r.to_toml(), "builtin").unwrap(), r);
    }

    #[test]
    fn rin_fetches_its_usage_profile_and_starts_warm_from_it() {
        let r = builtin()
            .into_iter()
            .find(|r| r.id == "rin-deepseek-v41-dspark")
            .unwrap();
        let f = r.fetches();
        // six parts, the profile, then the draft model (draft_path reads the last one)
        assert_eq!(f.len(), 8);
        assert_eq!(f[6].file, "fle-usage-profile-ista-iq2_xxs.prof");
        assert_eq!(f[7].file, "FLE-DSpark-V4.1-1017-Q2K-Q8.gguf");
        let dir = std::env::temp_dir().join(format!("fle-rin-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let src = dir.join(&f[6].local);
        std::fs::create_dir_all(src.parent().unwrap()).unwrap();
        std::fs::write(&src, b"hot-profile").unwrap();
        let args = r.run_args(&dir);
        assert!(!args.iter().any(|a| a.contains("cache-budget")), "{args:?}");
        let env = r.fill("{profile}", &dir);
        assert_eq!(std::fs::read(&env).unwrap(), b"hot-profile");
        // a profile the engine saved is never overwritten
        std::fs::write(&env, b"saved").unwrap();
        r.fill("{profile}", &dir);
        assert_eq!(std::fs::read(&env).unwrap(), b"saved");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn with_per_file_sizes_only_the_missing_parts_count() {
        let mut r = builtin()
            .into_iter()
            .find(|r| r.id == "rin-deepseek-v41-dspark")
            .unwrap();
        let dir = std::env::temp_dir().join(format!("fle-sizes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        // nothing there: the whole model plus the drafter
        let all = r.missing_bytes(&dir);
        assert!(all > 230_000_000_000, "{all}");
        // all parts there except the first (5.8 MB): only that part counts
        for f in &r.model.files[1..] {
            let p = dir.join(r.local_path(f));
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, b"x").unwrap();
        }
        let d = r.draft_path(&dir).unwrap();
        std::fs::create_dir_all(d.parent().unwrap()).unwrap();
        std::fs::write(&d, b"x").unwrap();
        assert_eq!(r.missing_bytes(&dir), r.model.sizes[&r.model.files[0]]);
        // without the sizes the old rule: the whole model counts once
        r.model.sizes.clear();
        assert_eq!(r.missing_bytes(&dir), r.model.size);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn fit_counts_what_is_missing_and_the_measured_requirements() {
        use crate::catalog::Fit;
        use crate::system::{Gpu, SysInfo};
        let r = builtin()
            .into_iter()
            .find(|r| r.id == "deepseek-v41-ista-dspark")
            .unwrap();
        let titan = SysInfo {
            os: "linux".into(),
            arch: "x64".into(),
            cpu: String::new(),
            cores: 32,
            ram_bytes: 129_800_000_000, // 120.9 GiB
            disk_free_bytes: 166_000_000_000,
            avx2: true,
            gpus: vec![Gpu {
                vendor: "nvidia".into(),
                name: "RTX PRO 4500".into(),
                vram_bytes: Some(32 << 30),
            }],
            gpu_usable_bytes: 32 << 30,
        };
        let models = std::env::temp_dir().join(format!("fle-fit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&models);
        // nothing there yet: 248 GB to download do not fit 166 GB of free disk
        assert_eq!(r.fit(&models, &titan), Fit::TooBig);
        for x in r.fetches() {
            let p = models.join(&x.local);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, b"").unwrap();
        }
        assert_eq!(r.missing_bytes(&models), 0);
        // all there: the measured 120 GB RAM and 32 GB VRAM decide, not the size of the files
        assert_eq!(r.fit(&models, &titan), Fit::Fits);
        let less = SysInfo {
            ram_bytes: 100 << 30,
            ..titan.clone()
        };
        assert_eq!(r.fit(&models, &less), Fit::Tight);
        let mac = SysInfo {
            ram_bytes: 8 << 30,
            gpus: vec![],
            gpu_usable_bytes: 5 << 30,
            ..titan
        };
        assert_eq!(r.fit(&models, &mac), Fit::TooBig);
        let _ = std::fs::remove_dir_all(&models);
    }

    #[test]
    fn no_built_in_recipe_warns_about_its_own_context() {
        for r in builtin() {
            if let Some(c) = r.run.context {
                assert_eq!(
                    crate::plan::context_warning(c, r.min_context()),
                    None,
                    "{}",
                    r.id
                );
            }
        }
    }

    #[test]
    fn every_recipe_has_a_licence_line_and_the_checked_ones_name_it() {
        let all = builtin();
        let get = |id: &str| all.iter().find(|r| r.id == id).unwrap();
        for id in ["tess-35b-a3b", "tess-35b-a3b-24gb"] {
            assert_eq!(get(id).license, "Apache-2.0");
        }
        assert!(get("kate-27b-dspine")
            .license
            .contains("Swift Open License"));
        assert!(get("llama-3.2-1b").license.contains("Llama 3.2"));
        let l = get("tess-35b-a3b").license_line();
        assert!(
            l.contains("Apache-2.0") && l.contains("huggingface.co/sirfyyn/"),
            "{l}"
        );
        // a recipe that names none points to the model page instead of saying nothing
        let l = get("fle-iq3-m").license_line();
        assert!(
            l.contains("not stated") && l.contains("huggingface.co/"),
            "{l}"
        );
        // the field survives a round trip
        let tess = get("tess-35b-a3b");
        assert_eq!(&Recipe::parse(&tess.to_toml(), "builtin").unwrap(), tess);
    }

    #[test]
    fn a_moe_recipe_with_its_expert_bytes_fits_a_16_gb_card_with_the_experts_in_ram() {
        use crate::catalog::Fit;
        use crate::system::{Gpu, SysInfo};
        let text = r#"
id = "my-a3b"
title = "A 35B-A3B quant"
[model]
repo = "someone/a3b-gguf"
files = ["a3b.gguf"]
size = 22548578304
expert_size = 19327352832
kv_per_token = 20480
[run]
context = 32768
"#;
        let r = Recipe::parse(text, "test").unwrap();
        assert_eq!(Recipe::parse(&r.to_toml(), "test").unwrap(), r);
        let mut sys = SysInfo {
            os: "linux".into(),
            arch: "x64".into(),
            cpu: String::new(),
            cores: 16,
            ram_bytes: 32 << 30,
            disk_free_bytes: 500 << 30,
            avx2: true,
            gpus: vec![Gpu {
                vendor: "nvidia".into(),
                name: "RTX PRO 2000".into(),
                vram_bytes: Some(16 << 30),
            }],
            gpu_usable_bytes: 16 << 30,
        };
        let models = std::env::temp_dir().join(format!("fle-moe-fit-{}", std::process::id()));
        // by the file size alone (21 GiB * 1.25 against 16 GiB of GPU or half of 32 GiB RAM) it was "too big"
        let mut dense = r.clone();
        dense.model.expert_size = 0;
        dense.model.kv_per_token = 0;
        assert_eq!(dense.fit(&models, &sys), Fit::TooBig);
        assert_eq!(r.fit(&models, &sys), Fit::Fits);
        let c = r.fit_check(&sys).unwrap();
        assert_eq!(c.verdict, crate::fitcheck::Verdict::ExpertsInRam);
        assert_eq!(c.ctx, 32768);
        // too little RAM for the experts: it does not fit, and the reason says both ways
        sys.ram_bytes = 16 << 30;
        assert_eq!(r.fit(&models, &sys), Fit::TooBig);
        let why = r.fit_reason(&models, &sys).unwrap();
        assert!(why.contains("with the experts in RAM"), "{why}");
    }

    #[test]
    fn the_katy_recipe_leaves_room_for_the_draft_on_a_small_gpu() {
        let r = builtin()
            .into_iter()
            .find(|r| r.id == "katy-27b-dflash")
            .unwrap();
        assert!(r.draft.is_some());
        assert_eq!(r.requires.vram_gib, Some(12));
        assert_eq!(r.requires.ram_gib, Some(24));
        let mut sys = crate::system::SysInfo {
            os: "linux".into(),
            arch: "x64".into(),
            cpu: String::new(),
            cores: 8,
            ram_bytes: 64 << 30,
            disk_free_bytes: 500 << 30,
            avx2: true,
            gpus: vec![],
            gpu_usable_bytes: 12 << 30,
        };
        let models = std::env::temp_dir();
        assert_eq!(r.fit(&models, &sys), crate::catalog::Fit::Fits);
        sys.gpu_usable_bytes = 10 << 30;
        assert_eq!(r.fit(&models, &sys), crate::catalog::Fit::TooBig);
        assert_eq!(Recipe::parse(&r.to_toml(), "builtin").unwrap(), r);
        let args = r.run_args(&std::env::temp_dir());
        // comes after the plan's "-ngl 99", and the last value counts
        assert!(args.windows(2).any(|w| w == ["-ngl", "auto"]));
        assert!(args.windows(2).any(|w| w == ["--fit-target", "3100"]));
        let t = args.iter().position(|a| a == "-t").unwrap();
        let cores = crate::system::physical_cores().min(8);
        assert_eq!(args[t + 1], cores.to_string());
    }

    #[test]
    fn the_ista_recipe_uses_the_expert_store_and_waits_for_it() {
        let r = builtin()
            .into_iter()
            .find(|r| r.id == "deepseek-v41-ista")
            .unwrap();
        assert!(r.draft.is_none());
        let models = std::env::temp_dir().join(format!("fle-hot-{}", std::process::id()));
        let env: std::collections::HashMap<_, _> = r.run_env(&models).into_iter().collect();
        assert_eq!(
            Path::new(&env["FLE_MOE_PROFILE"]),
            models.join("profiles/deepseek-v41-ista.prof")
        );
        assert!(
            models.join("profiles").is_dir(),
            "the profile folder is made"
        );
        // v1.2.4: the RAM expert store replaces the locked hot experts; exact, and ready only once the store is warm
        assert_eq!(env["FLE_MOE_STORE_GB"], "90");
        assert!(
            !env.contains_key("FLE_MOE_HOT_MLOCK_GB") && !env.contains_key("FLE_MOE_CACHE_BIAS")
        );
        assert!(r.run.unset_env.iter().any(|k| k == "FLE_MOE_CACHE_BIAS"));
        assert_eq!(r.run.ready_log.as_deref(), Some("[fle-store] warm start"));
        assert!(r.run_args(&models).windows(2).any(|w| w == ["-ub", "4096"]));
        let _ = std::fs::remove_dir_all(&models);
    }

    #[test]
    fn draft_and_save_as_are_checked() {
        let base = "id = \"x\"\ntitle = \"x\"\n[model]\nrepo = \"a/b\"\nfiles = [\"m.gguf\"]\n";
        let e = Recipe::parse(
            &format!("{base}[run]\nargs = [\"-md\", \"{{draft}}\"]\n"),
            "t",
        )
        .unwrap_err();
        assert!(format!("{e:#}").contains("no [draft]"), "{e:#}");
        let e = Recipe::parse(
            &format!("{base}[model.save_as]\n\"m.gguf\" = \"../n.gguf\"\n"),
            "t",
        )
        .unwrap_err();
        assert!(format!("{e:#}").contains("plain .gguf file name"), "{e:#}");
        let e = Recipe::parse(
            &format!("{base}[model.save_as]\n\"o.gguf\" = \"n.gguf\"\n"),
            "t",
        )
        .unwrap_err();
        assert!(format!("{e:#}").contains("not in model.files"), "{e:#}");
        let ok = Recipe::parse(&format!("{base}[draft]\nfile = \"d/x.gguf\"\n"), "t").unwrap();
        assert_eq!(ok.fetches()[1].local, PathBuf::from("a__b/d/x.gguf"));
    }

    #[test]
    fn a_vision_encoder_is_fetched_after_the_draft_and_named_in_the_arguments() {
        let base =
            "id = \"x\"\ntitle = \"x\"\n[model]\nrepo = \"a/b\"\nfiles = [\"m.gguf\"]\nsize = 100\n";
        let e = Recipe::parse(
            &format!("{base}[run]\nargs = [\"-mm\", \"{{mmproj}}\"]\n"),
            "t",
        )
        .unwrap_err();
        assert!(format!("{e:#}").contains("no [mmproj]"), "{e:#}");
        let e = Recipe::parse(&format!("{base}[mmproj]\nfile = \"v.txt\"\n"), "t").unwrap_err();
        assert!(format!("{e:#}").contains("not a .gguf path"), "{e:#}");
        let r = Recipe::parse(
            &format!(
                "{base}[draft]\nfile = \"d.gguf\"\nsize = 10\n[mmproj]\nrepo = \"c/v\"\nfile = \"mmproj.gguf\"\nsize = 5\n\
                 [run]\nargs = [\"-md\", \"{{draft}}\", \"-mm\", \"{{mmproj}}\"]\n"
            ),
            "t",
        )
        .unwrap();
        let f = r.fetches();
        assert_eq!(f.len(), 3);
        assert_eq!(f[2].local, PathBuf::from("c__v/mmproj.gguf"));
        assert_eq!(f[2].size, 5);
        assert_eq!(r.total_size(), 115);
        let models = Path::new("/m");
        let args = r.run_args(models);
        // the draft keeps its own path although it is no longer the last download
        assert_eq!(Path::new(&args[1]), models.join("a__b/d.gguf"));
        assert_eq!(Path::new(&args[3]), models.join("c__v/mmproj.gguf"));
        assert_eq!(Recipe::parse(&r.to_toml(), "t").unwrap(), r);
    }

    #[test]
    fn kate_brings_her_vision_encoder() {
        let r = builtin()
            .into_iter()
            .find(|r| r.id == "kate-27b-dspine")
            .unwrap();
        let m = r.mmproj.as_ref().unwrap();
        assert_eq!(m.file, "mmproj-kate-BF16.gguf");
        assert_eq!(m.sha256.len(), 64);
        let models = Path::new("/m");
        let args = r.run_args(models);
        let mm = args.iter().position(|a| a == "-mm").unwrap();
        assert_eq!(
            Path::new(&args[mm + 1]),
            models.join("sirfyyn__Kate-Qwen-27B-GGUF-SpedUp-Abliterated/mmproj-kate-BF16.gguf")
        );
        // the encoder stays on the CPU below 20 GB (on a 16 GB card it cost -26.9 % decode on the GPU) and goes on the
        // card from a 20 GB card on, which reports just under 20 GiB; the last of the two flags wins in the engine
        let last_offload = |gpu_mib: u64| {
            r.for_gpu(gpu_mib << 20)
                .run
                .args
                .iter()
                .rev()
                .find(|a| a.ends_with("mmproj-offload"))
                .cloned()
                .unwrap()
        };
        assert_eq!(last_offload(16_311), "--no-mmproj-offload");
        assert_eq!(last_offload(20_475), "--mmproj-offload");
        assert_eq!(last_offload(24_564), "--mmproj-offload");
        assert_eq!(last_offload(32_607), "--mmproj-offload");
    }

    #[test]
    fn user_recipe_replaces_builtin_and_bad_files_are_reported() {
        let home = std::env::temp_dir().join(format!("fle-recipes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(home.join("recipes")).unwrap();
        std::fs::write(
            home.join("recipes/a.toml"),
            EXAMPLE.replace("qwen-coder-long", "llama-3.2-1b"),
        )
        .unwrap();
        std::fs::write(home.join("recipes/b.toml"), "id = 'x'").unwrap();
        let (all, problems) = load_all(&home);
        let l = all.iter().find(|r| r.id == "llama-3.2-1b").unwrap();
        assert!(l.source.ends_with("a.toml"));
        assert_eq!(problems.len(), 1);
        let _ = std::fs::remove_dir_all(&home);
    }
}
