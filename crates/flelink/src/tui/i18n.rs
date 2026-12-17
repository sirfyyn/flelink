//! The terminal screens in the eight languages of the Studio (en, de, es, fr, ja, ko, ru, zh). The code keeps writing
//! English; `tr("English text")` gives the text in the language of this computer, `trf` does the same for a text with
//! `{name}` places that are filled after the translation (so each language may put them where it needs them). A text
//! missing from the table stays English.
//!
//! The table (`i18n/words.rs`) has one row per English text with its seven translations side by side, taken from the
//! Studio (`web/studio/js/i18n-*.js`, `guide.js`) where the same English text is there, so both say the same.
//!
//! The language is decided once, at the first text: `FLE_LANG=de` wins, then the locale of the terminal (`LC_ALL`,
//! `LC_MESSAGES`, `LANG`: `de_DE.UTF-8` is German), on Windows without those the user's locale
//! (`GetUserDefaultLocaleName`). Anything else is English. The Studio's own choice lives in the browser only
//! (localStorage), so the terminal cannot follow it.
use std::collections::HashMap;
use std::sync::OnceLock;

mod steps;
mod words;
pub(super) use steps::STEPS;
pub(super) use words::WORDS;

/// The languages, in the order of the translations in a row of `WORDS` (English first, it is the key).
pub(super) const LANGS: [&str; 8] = ["en", "de", "es", "fr", "ja", "ko", "ru", "zh"];

/// The language of a locale or language name: `de_DE.UTF-8`, `de-DE`, `de` → German; `C`, `POSIX`, `pt_BR` → none.
pub(super) fn code_of(v: &str) -> Option<usize> {
    let two: String = v
        .trim()
        .chars()
        .take_while(|c| c.is_ascii_alphabetic())
        .collect::<String>()
        .to_ascii_lowercase();
    LANGS.iter().position(|l| *l == two)
}

/// `FLE_LANG`, else the first locale variable that is set, else (Windows) the user's locale; English otherwise.
fn detect(var: &dyn Fn(&str) -> Option<String>, os: &dyn Fn() -> Option<String>) -> usize {
    let var = |k: &str| var(k).filter(|v| !v.trim().is_empty());
    if let Some(i) = var("FLE_LANG").and_then(|v| code_of(&v)) {
        return i;
    }
    if let Some(v) = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|k| var(k))
    {
        return code_of(&v).unwrap_or(0);
    }
    os().and_then(|v| code_of(&v)).unwrap_or(0)
}

/// The locale the user chose in Windows ("de-DE"); a terminal there rarely sets `LANG`.
#[cfg(windows)]
#[cfg_attr(test, allow(dead_code))]
fn os_locale() -> Option<String> {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserDefaultLocaleName(name: *mut u16, len: i32) -> i32;
    }
    let mut buf = [0u16; 85]; // LOCALE_NAME_MAX_LENGTH
                              // SAFETY: the buffer is as long as the length given; the call writes at most that many UTF-16 units
    let n = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
    (n > 1).then(|| String::from_utf16_lossy(&buf[..(n - 1) as usize]))
}

#[cfg(not(windows))]
#[cfg_attr(test, allow(dead_code))]
fn os_locale() -> Option<String> {
    None
}

/// The language of this window: an index into `LANGS`. Tests are English unless one says otherwise (`force`).
fn current() -> usize {
    #[cfg(test)]
    {
        FORCED.with(|c| c.get())
    }
    #[cfg(not(test))]
    {
        static LANG: OnceLock<usize> = OnceLock::new();
        *LANG.get_or_init(|| detect(&|k| std::env::var(k).ok(), &os_locale))
    }
}

#[cfg(test)]
thread_local! {
    static FORCED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Tests: draw this thread's screens in `lang` ("de", …).
#[cfg(test)]
pub(super) fn force(lang: &str) {
    FORCED.with(|c| c.set(code_of(lang).unwrap_or(0)));
}

/// The row of each English text in `WORDS`, built once.
fn index() -> &'static HashMap<&'static str, usize> {
    static IX: OnceLock<HashMap<&'static str, usize>> = OnceLock::new();
    IX.get_or_init(|| {
        WORDS
            .iter()
            .enumerate()
            .map(|(i, (en, _))| (*en, i))
            .collect()
    })
}

/// `en` in language `lang` (index into `LANGS`), English when the table has no row for it.
pub(super) fn lookup(lang: usize, en: &str) -> Option<&'static str> {
    if lang == 0 {
        return None;
    }
    index().get(en).map(|&i| WORDS[i].1[lang - 1])
}

/// `en` in the language of this window (a `&'static str` stays one).
pub(super) fn tr(en: &str) -> &str {
    lookup(current(), en).unwrap_or(en)
}

/// The text of row `key` in the language of this window, `en` in English: for an English word that other languages say
/// in two ways ("Start" the screen, "Start" the loading step).
pub(super) fn tr_as<'a>(key: &str, en: &'a str) -> &'a str {
    lookup(current(), key).unwrap_or(en)
}

/// A number written with a decimal point, in the way of this window's language: German, Spanish, French and Russian
/// write `0,8`, the others `0.8`.
pub(super) fn dec(s: String) -> String {
    dec_as(current(), s)
}

fn dec_as(lang: usize, s: String) -> String {
    if !matches!(LANGS[lang], "de" | "es" | "fr" | "ru") {
        return s;
    }
    let b = s.as_bytes();
    s.char_indices()
        .map(|(i, c)| {
            let digit =
                |j: Option<usize>| j.and_then(|j| b.get(j)).is_some_and(|x| x.is_ascii_digit());
            if c == '.' && digit(i.checked_sub(1)) && digit(Some(i + 1)) {
                ','
            } else {
                c
            }
        })
        .collect()
}

/// A step line of flelink-core (`Event::Step`) in the language of this window: the first pattern of `STEPS` that fits,
/// its `{}` values carried over; the line as it is when none fits.
pub(super) fn tr_step(line: &str) -> String {
    step_as(current(), line)
}

fn step_as(lang: usize, line: &str) -> String {
    if lang == 0 {
        return line.to_string();
    }
    for (en, tr) in STEPS {
        if let Some(vals) = match_places(en, line) {
            let mut out = String::new();
            let mut it = vals.into_iter();
            let mut parts = tr[lang - 1].split("{}").peekable();
            while let Some(p) = parts.next() {
                out.push_str(p);
                if parts.peek().is_some() {
                    out.push_str(it.next().unwrap_or_default());
                }
            }
            return out;
        }
    }
    line.to_string()
}

/// The values where `pattern` has `{}`, when `line` fits it (literal parts in order, the last value runs to the end).
fn match_places<'a>(pattern: &str, line: &'a str) -> Option<Vec<&'a str>> {
    let parts: Vec<&str> = pattern.split("{}").collect();
    let mut rest = line.strip_prefix(parts[0])?;
    let mut vals = vec![];
    for (i, lit) in parts.iter().enumerate().skip(1) {
        let last = i == parts.len() - 1;
        let at = if lit.is_empty() {
            if last {
                rest.len()
            } else {
                return None;
            }
        } else if last {
            if !rest.ends_with(lit) {
                return None;
            }
            rest.len() - lit.len()
        } else {
            rest.find(lit)?
        };
        vals.push(&rest[..at]);
        rest = &rest[at + lit.len()..];
    }
    rest.is_empty().then_some(vals)
}

/// `en` in the language of this window, its `{name}` places filled from `vals`.
pub(super) fn trf(en: &str, vals: &[(&str, &str)]) -> String {
    fill(tr(en), vals)
}

/// Each `{name}` of `vals` in `t` replaced by its value, in one pass (a value is never read again); other braces stay.
fn fill(t: &str, vals: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(t.len() + 32);
    let mut rest = t;
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        match after.find('}').and_then(|j| {
            vals.iter()
                .find(|(k, _)| *k == &after[..j])
                .map(|v| (j, v.1))
        }) {
            Some((j, v)) => {
                out.push_str(v);
                rest = &after[j + 1..];
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// The `{name}` places of a text, sorted (to compare a translation with its English text).
#[cfg(test)]
fn places(t: &str) -> Vec<String> {
    let mut v = vec![];
    let mut rest = t;
    while let Some(i) = rest.find('{') {
        let after = &rest[i + 1..];
        match after.find('}') {
            Some(j) => {
                v.push(after[..j].to_string());
                rest = &after[j + 1..];
            }
            None => break,
        }
    }
    v.sort();
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_language_comes_from_fle_lang_then_the_locale() {
        let env = |pairs: &'static [(&'static str, &'static str)]| {
            move |k: &str| {
                pairs
                    .iter()
                    .find(|(n, _)| *n == k)
                    .map(|(_, v)| v.to_string())
            }
        };
        let none = || None;
        assert_eq!(LANGS[detect(&env(&[("LANG", "de_DE.UTF-8")]), &none)], "de");
        assert_eq!(
            LANGS[detect(&env(&[("LANG", "de_DE.UTF-8"), ("FLE_LANG", "ja")]), &none)],
            "ja"
        );
        // LC_ALL before LANG; a locale of no language of ours is English, not the next variable
        assert_eq!(
            LANGS[detect(
                &env(&[("LANG", "fr_FR.UTF-8"), ("LC_ALL", "ko_KR.UTF-8")]),
                &none
            )],
            "ko"
        );
        assert_eq!(
            LANGS[detect(&env(&[("LANG", "fr_FR.UTF-8"), ("LC_ALL", "C")]), &none)],
            "en"
        );
        assert_eq!(LANGS[detect(&env(&[("LANG", "pt_BR.UTF-8")]), &none)], "en");
        // an unknown FLE_LANG is ignored; nothing set: the system's locale (Windows), else English
        assert_eq!(
            LANGS[detect(&env(&[("FLE_LANG", "xx"), ("LANG", "ru_RU.UTF-8")]), &none)],
            "ru"
        );
        assert_eq!(LANGS[detect(&env(&[]), &|| Some("zh-CN".into()))], "zh");
        assert_eq!(LANGS[detect(&env(&[("LANG", "")]), &none)], "en");
    }

    #[test]
    fn decimals_follow_the_language() {
        let de = code_of("de").unwrap();
        assert_eq!(
            dec_as(de, "0.8 GB · 76.1 tok/s".into()),
            "0,8 GB · 76,1 tok/s"
        );
        assert_eq!(dec_as(code_of("ja").unwrap(), "0.8 GB".into()), "0.8 GB");
    }

    #[test]
    fn step_lines_are_translated_with_their_values() {
        let de = code_of("de").unwrap();
        assert_eq!(
            step_as(de, "Starting the engine (context 32768 tokens)"),
            "Starte die Engine (Kontext 32768 Token)"
        );
        assert_eq!(
            step_as(
                de,
                "Resuming the download of model.gguf: 1.2 GB already here"
            ),
            "Setze den Download von model.gguf fort: 1.2 GB sind schon da"
        );
        assert_eq!(step_as(de, "Something new"), "Something new");
        assert_eq!(step_as(0, "Downloading x"), "Downloading x");
        for (en, tr) in STEPS {
            let n = en.matches("{}").count();
            assert!(tr.iter().all(|t| t.matches("{}").count() == n), "{en}");
        }
    }

    #[test]
    fn places_are_filled_after_the_translation() {
        assert_eq!(
            fill("{a} and {b}, {a}", &[("a", "x"), ("b", "{a}")]),
            "x and {a}, x"
        );
        assert_eq!(fill("{nope} {", &[("a", "x")]), "{nope} {");
        force("de");
        assert_eq!(tr("this help"), "diese Hilfe");
        assert_eq!(tr("not in the table"), "not in the table");
        force("en");
        assert_eq!(tr("this help"), "this help");
    }

    /// Every language has a text for every row, with the same `{places}` as the English one, and each English text is
    /// there once.
    #[test]
    fn every_language_has_every_text_with_the_same_places() {
        let mut seen = std::collections::HashSet::new();
        for (en, tr) in WORDS {
            assert!(seen.insert(*en), "twice in the table: {en}");
            for (k, t) in tr.iter().enumerate() {
                let lang = LANGS[k + 1];
                assert!(!t.trim().is_empty(), "{lang}: empty for {en}");
                assert_eq!(
                    places(t),
                    places(en),
                    "{lang}: places differ for {en:?}: {t:?}"
                );
            }
        }
    }

    /// Every text the screens pass to `tr`/`trf` has a row in the table (so no language falls back to English).
    #[test]
    fn every_text_on_the_screens_is_in_the_table() {
        let sources = [
            include_str!("../tui.rs"),
            include_str!("start.rs"),
            include_str!("models.rs"),
            include_str!("loading.rs"),
            include_str!("running.rs"),
            include_str!("guide.rs"),
            include_str!("recent.rs"),
            include_str!("draw.rs"),
        ];
        let mut missing = vec![];
        let mut n = 0;
        // texts kept in a list and passed to `tr` later (the step labels of the Loading screen)
        let listed = super::super::loading::LABELS.map(|(key, _)| key.to_string());
        for src in sources {
            for key in called_with(src).into_iter().chain(listed.clone()) {
                n += 1;
                if !index().contains_key(key.as_str()) {
                    missing.push(key);
                }
            }
        }
        assert!(n > 100, "only {n} texts found");
        assert!(missing.is_empty(), "not in i18n/words.rs: {missing:#?}");
    }

    /// The string literals right after `tr(` and `trf(` in a source file.
    fn called_with(src: &str) -> Vec<String> {
        let mut out = vec![];
        for pat in ["tr(", "trf("] {
            let mut rest = src;
            while let Some(i) = rest.find(pat) {
                let before = rest[..i].chars().last();
                rest = &rest[i + pat.len()..];
                if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                    continue; // another function's name ending in tr
                }
                let s = rest.trim_start();
                let Some(body) = s.strip_prefix('"') else {
                    continue;
                };
                let mut lit = String::new();
                let mut chars = body.chars();
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => match chars.next() {
                            Some('n') => lit.push('\n'),
                            Some(o) => lit.push(o),
                            None => break,
                        },
                        _ => lit.push(c),
                    }
                }
                out.push(lit);
            }
        }
        out
    }

    /// Texts drawn into a fixed column stay within it in every language (CJK letters take two cells).
    #[test]
    fn texts_in_fixed_columns_fit_in_every_language() {
        use super::super::draw::width;
        /// a text, its places filled with long values, the cells the column has
        type Col = (&'static str, &'static [(&'static str, &'static str)], u16);
        let cols: &[Col] = &[
            ("on disk", &[], 9),
            ("DOWNLOAD", &[], 9),
            ("GPU + RAM", &[], 17),
            ("ON THIS COMPUTER", &[], 21),
            ("DOWNLOADS", &[], 10),
            ("{word} · recommended", &[("word", "fits")], 20),
            ("measured on {card}", &[("card", "20+ GB")], 20),
            ("on a {card} card", &[("card", "20+ GB")], 20),
            ("yours · {when}", &[("when", "3 days ago")], 20),
            ("{n} days ago", &[("n", "12")], 14),
            ("~{n} GB memory", &[("n", "120")], 17),
            ("Engine", &[], 12),
            ("Model", &[], 12),
            ("Draft head", &[], 12),
            ("Start (loading step)", &[], 12),
            ("Warm up", &[], 12),
            // the key column of the help box
            ("↑ ↓, wheel", &[], 18),
            ("Enter, click", &[], 18),
            ("type, Enter", &[], 18),
            ("PgUp PgDn, wheel", &[], 18),
            ("Shift+drag", &[], 18),
            ("Prefill", &[], 9),
            ("Context", &[], 9),
            ("API", &[], 9),
            ("Apps", &[], 9),
            ("Key", &[], 9),
            ("Draft", &[], 9),
            ("Processor", &[], 13),
            ("Memory", &[], 13),
            ("GPU may use", &[], 13),
            ("Disk free", &[], 13),
            ("Best engine", &[], 13),
            ("Installed", &[], 13),
            ("Running now", &[], 13),
            ("writing a reply", &[], 37),
            ("reading the prompt", &[], 37),
            ("no live numbers yet", &[], 37),
            ("Ctrl+O: address and start command", &[], 38),
        ];
        let mut bad = vec![];
        let mut check = |lang: usize, t: String, max: u16| {
            if width(&t) > max {
                bad.push(format!("{}: {t:?} ({} > {max})", LANGS[lang], width(&t)));
            }
        };
        for (en, vals, max) in cols {
            for lang in 0..LANGS.len() {
                let shown = if *en == "Start (loading step)" {
                    "Start"
                } else {
                    en
                };
                check(lang, fill(lookup(lang, en).unwrap_or(shown), vals), *max);
            }
        }
        // the draft line of the live column: speed per step and the acceptance, after the label (28 cells)
        for lang in 0..LANGS.len() {
            let t = |en: &str, vals: &[(&str, &str)]| fill(lookup(lang, en).unwrap_or(en), vals);
            let line = format!(
                "{} · {}",
                t("{n} tok / step", &[("n", "2.3")]),
                t("{pct} % acc.", &[("pct", "78")])
            );
            check(lang, line, 28);
        }
        assert!(bad.is_empty(), "too wide: {bad:#?}");
    }
}
