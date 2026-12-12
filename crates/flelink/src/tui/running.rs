//! Screen 4, Running: the chat on the left, a narrow live column on the right (state, decode big with its history,
//! draft, prefill, context, GPU memory, API address). The numbers come from the engine's `/metrics` and `/slots`, read
//! about twice a second by a thread of their own (`poll`), with the same parsing as the web page's cockpit
//! (`flelink_api::live`).
use super::draw::{
    self, bold, fg, pad, CYAN, DIM, DRAFT, FAINT, FG, G, LINE, METER, PINK, PINK_DIM, RED, WHITE,
};
use super::{App, Msg};
use serde_json::{Map, Value};
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Phase {
    #[default]
    Unknown,
    Idle,
    Reading,
    Writing,
}

/// One reading of the engine.
pub struct Sample {
    counters: HashMap<String, f64>,
    detail: Map<String, Value>,
    phase: Option<Phase>,
}

#[derive(Default)]
pub struct Live {
    prev: Option<HashMap<String, f64>>,
    pub phase: Phase,
    dec_now: f64,
    hist: VecDeque<f64>,
    /// decode of the last answer: the mean while it was written, or what the chat measured
    pub last_reply: Option<f64>,
    writing: Vec<f64>,
    prefill: Option<f64>,
    /// tokens per step with the draft, and the acceptance per draft position
    tok_step: Option<f64>,
    pos: Vec<f64>,
    kv: Option<(f64, f64)>,
    gpu: Option<(String, f64, f64)>,
}

/// The model name a server reports (`/v1/models`), else its alias in `/props`, else "model".
pub fn model_name(base: &str) -> String {
    if let Some(m) = flelink_core::connect::model_at(base) {
        return m;
    }
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_millis(1500))
        .build()
        .ok()
        .and_then(|c| c.get(format!("{base}/props")).send().ok())
        .and_then(|r| r.json::<Value>().ok())
        .and_then(|v| v["model_alias"].as_str().map(String::from))
        .unwrap_or_else(|| "model".into())
}

/// Read `/metrics` and `/slots` about twice a second until `gen` moves on from `my`.
pub fn poll(base: &str, gen: &AtomicU64, my: u64, tx: &Sender<Msg>) {
    let Ok(c) = reqwest::blocking::Client::builder()
        .timeout(Duration::from_millis(1500))
        .build()
    else {
        return;
    };
    while gen.load(Ordering::SeqCst) == my {
        let text = c
            .get(format!("{base}/metrics"))
            .send()
            .ok()
            .filter(|r| r.status().is_success())
            .and_then(|r| r.text().ok());
        let phase = c
            .get(format!("{base}/slots"))
            .send()
            .ok()
            .filter(|r| r.status().is_success())
            .and_then(|r| r.json::<Value>().ok())
            .and_then(|v| slot_phase(&v));
        if let Some(t) = text {
            let s = Sample {
                counters: flelink_api::live::parse_prometheus(&t),
                detail: flelink_api::live::fle_detail(&t),
                phase,
            };
            if gen.load(Ordering::SeqCst) != my || tx.send(Msg::Live(s)).is_err() {
                return;
            }
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

/// Reading or writing, from the busy slot of `/slots`.
fn slot_phase(v: &Value) -> Option<Phase> {
    let slots = v.as_array()?;
    let busy = slots.iter().find(|s| s["is_processing"] == true);
    Some(match busy {
        None => Phase::Idle,
        Some(s) => {
            let decoded = s["next_token"]
                .get(0)
                .and_then(|t| t["n_decoded"].as_f64())
                .unwrap_or(0.0);
            if decoded > 0.0 {
                Phase::Writing
            } else {
                Phase::Reading
            }
        }
    })
}

impl Live {
    pub fn update(&mut self, s: Sample) {
        let rates = flelink_api::live::rates(self.prev.as_ref(), &s.counters);
        let g = |m: &HashMap<String, f64>, k: &str| {
            m.get(&format!("llamacpp:{k}")).copied().unwrap_or(0.0)
        };
        let busy = rates.get("busy") == Some(&Value::Bool(true));
        let decode = rates.get("decode").and_then(Value::as_f64);
        let phase = s.phase.unwrap_or(match (busy, decode) {
            (false, _) => Phase::Idle,
            (true, Some(_)) => Phase::Writing,
            (true, None) => Phase::Reading,
        });
        if phase == Phase::Writing {
            if let Some(d) = decode {
                self.dec_now = d;
            }
            if self.dec_now > 0.0 {
                self.writing.push(self.dec_now);
            }
        } else {
            if self.phase == Phase::Writing && !self.writing.is_empty() {
                self.last_reply =
                    Some(self.writing.iter().sum::<f64>() / self.writing.len() as f64);
            }
            self.writing.clear();
            self.dec_now = 0.0;
        }
        self.phase = phase;
        self.hist.push_back(if phase == Phase::Writing {
            self.dec_now
        } else {
            0.0
        });
        while self.hist.len() > 120 {
            self.hist.pop_front();
        }
        if let Some(p) = rates.get("prefill").and_then(Value::as_f64) {
            self.prefill = Some(p);
        }
        // tokens per step: one from the model plus the accepted draft tokens per draft
        if let Some(prev) = &self.prev {
            let drafts = g(&s.counters, "spec_decode_num_drafts_total")
                - g(prev, "spec_decode_num_drafts_total");
            let acc = g(&s.counters, "spec_decode_num_accepted_tokens_total")
                - g(prev, "spec_decode_num_accepted_tokens_total");
            if drafts > 0.0 && acc >= 0.0 {
                self.tok_step = Some(1.0 + acc / drafts);
            }
        }
        let drafts_total = g(&s.counters, "spec_decode_num_drafts_total");
        if drafts_total > 0.0 {
            self.pos = s
                .detail
                .get("accept_pos")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_f64)
                        .map(|v| v / drafts_total)
                        .collect()
                })
                .unwrap_or_default();
        }
        if let (Some(u), Some(t)) = (
            s.detail.get("kv_used").and_then(Value::as_f64),
            s.detail.get("kv_total").and_then(Value::as_f64),
        ) {
            self.kv = Some((u, t));
        }
        self.gpu = s
            .detail
            .get("devices")
            .and_then(Value::as_array)
            .and_then(|d| {
                d.iter().find(|x| x["type"] == "gpu").map(|x| {
                    (
                        x["name"]
                            .as_str()
                            .unwrap_or("GPU")
                            .replace("CUDA", "GPU")
                            .replace("Vulkan", "GPU"),
                        x["used"].as_f64().unwrap_or(0.0),
                        x["total"].as_f64().unwrap_or(0.0),
                    )
                })
            });
        self.prev = Some(s.counters);
    }

    fn state(&self) -> (&'static str, ratatui::style::Style) {
        match self.phase {
            Phase::Writing => ("writing a reply", bold(PINK)),
            Phase::Reading => ("reading the prompt", bold(CYAN)),
            Phase::Idle => ("idle", fg(DIM)),
            Phase::Unknown => ("no live numbers yet", fg(FAINT)),
        }
    }
}

impl App {
    pub(super) fn draw_chat(&mut self, g: &mut G) {
        let Some(r) = &self.ready else { return };
        let short = r.base.trim_start_matches("http://").to_string();
        let model = r.model.clone();
        let owned = r.owned;
        let machine = self.machine_line.clone();
        draw::header(g, &format!("{model} · {short}"), &machine);
        let (w, h) = (g.w(), g.h());
        let side = w >= 90;
        let cw = if side { w - 40 } else { w };
        self.draw_turns(g, cw, h, &model);
        if side {
            for y in 2..h.saturating_sub(1) {
                g.put(cw, y, "│", fg(LINE));
            }
            self.draw_live(g, cw + 1, &short);
        }
        let right = if owned {
            format!("Ctrl+C quits and stops {model}")
        } else {
            format!("Ctrl+C closes · {model} keeps running")
        };
        draw::footer(
            g,
            &[
                ("Enter", "send"),
                ("Esc", "back"),
                ("Ctrl+O", "API"),
                ("Ctrl+E", "other model"),
                ("?", "help"),
            ],
            &right,
        );
    }

    fn draw_turns(&mut self, g: &mut G, cw: u16, h: u16, model: &str) {
        let tw = cw.saturating_sub(3) as usize;
        let mut lines: Vec<(String, ratatui::style::Style)> = vec![];
        // the quiet part after a name line ("· thought for 2.1 s"), by line number
        let mut tails: Vec<(usize, String)> = vec![];
        let n = self.turns.len();
        for (k, t) in self.turns.iter().enumerate() {
            if t.user {
                lines.push(("you".into(), bold(CYAN)));
            } else {
                if let Some(s) = t.thought {
                    tails.push((lines.len(), format!(" · thought for {s:.1} s")));
                }
                lines.push((model.to_string(), bold(WHITE)));
            }
            let last = k + 1 == n;
            if !t.user && t.text.is_empty() && last && self.busy {
                if self.reasoning.is_empty() {
                    lines.push(("…".into(), fg(DIM)));
                } else {
                    lines.push(("thinking …".into(), fg(DIM)));
                    let wr = draw::wrap(self.reasoning.trim(), tw);
                    for l in wr[wr.len().saturating_sub(3)..].iter() {
                        lines.push((l.clone(), fg(FAINT)));
                    }
                }
            }
            let mut wr = draw::wrap(t.text.trim_end(), tw);
            if t.text.is_empty() {
                wr.clear();
            }
            if !t.user && last && self.busy && !t.text.is_empty() {
                if let Some(l) = wr.last_mut() {
                    l.push('▌'); // the cursor of the answer that is being written
                }
            }
            for l in wr {
                lines.push((l, fg(FG)));
            }
            lines.push((String::new(), fg(FG)));
        }
        if let Some(e) = &self.err {
            for l in draw::wrap(e, tw) {
                lines.push((l, fg(RED)));
            }
        }
        if self.turns.is_empty() {
            lines.push(("Type a message and press Enter.".into(), fg(DIM)));
            lines.push((
                "The same model answers other apps through its API (Ctrl+O shows the address)."
                    .into(),
                fg(FAINT),
            ));
        }
        // the start command and the API, over the end of the chat (Ctrl+O)
        if self.show_cmd {
            if let Some(r) = &self.ready {
                lines.push((
                    format!("API  {}/v1  (OpenAI and Anthropic)", r.base),
                    fg(WHITE),
                ));
                lines.push((
                    "`flelink connect` sets up Claude Code, Codex, OpenCode and pi for it.".into(),
                    fg(DIM),
                ));
                if !r.command.is_empty() {
                    lines.push(("Start command:".into(), fg(DIM)));
                    for l in draw::wrap(&r.command, tw) {
                        lines.push((l, fg(FAINT)));
                    }
                } else if !r.engine.is_empty() {
                    lines.push((format!("Engine: {}", r.engine), fg(FAINT)));
                }
            }
        }
        let room = h.saturating_sub(3 + 4) as usize;
        let max_scroll = lines.len().saturating_sub(room);
        self.chat_scroll = self.chat_scroll.min(max_scroll);
        let end = lines.len() - self.chat_scroll;
        let start = end.saturating_sub(room);
        for (k, (l, st)) in lines[start..end].iter().enumerate() {
            let y = 3 + k as u16;
            let xe = match l.strip_suffix('▌') {
                Some(stripped) => {
                    let xe = g.put(1, y, stripped, *st);
                    g.put(xe, y, "▌", fg(PINK))
                }
                None => g.put(1, y, l, *st),
            };
            if let Some((_, t)) = tails.iter().find(|(i, _)| *i == start + k) {
                g.put(xe, y, t, fg(FAINT));
            }
        }
        if self.chat_scroll > 0 {
            g.right(
                cw.saturating_sub(1),
                3,
                &format!("↑ {} more below", self.chat_scroll),
                fg(FAINT),
            );
        }
        // the line to type in
        let yi = h.saturating_sub(4);
        g.hline(0, yi, cw);
        g.put(1, yi + 1, "›", bold(PINK));
        if self.busy {
            g.put(3, yi + 1, "answering …", fg(DIM));
        } else {
            let shown: String = {
                let n = self.input.chars().count();
                let room = cw.saturating_sub(6) as usize;
                self.input.chars().skip(n.saturating_sub(room)).collect()
            };
            let x = g.put(3, yi + 1, &shown, fg(FG));
            g.put(x, yi + 1, "_", fg(DIM));
        }
    }

    fn draw_live(&mut self, g: &mut G, sx: u16, short: &str) {
        let l = &self.live;
        let (word, st) = l.state();
        g.put(sx + 1, 3, &format!("● {word}"), st);
        let writing = l.phase == Phase::Writing;
        let (num, label) = if writing {
            (Some(l.dec_now), "now")
        } else {
            (l.last_reply, "last reply")
        };
        let digits = num.map(|v| format!("{}", v.round() as i64));
        let bx = g.big(
            sx + 1,
            5,
            digits.as_deref().unwrap_or("-"),
            fg(if writing { PINK } else { FAINT }),
        );
        g.put(bx + 1, 5, "tok/s", bold(WHITE));
        g.put(bx + 1, 6, label, fg(DIM));
        let hist: Vec<f64> = l.hist.iter().copied().collect();
        let max = hist.iter().copied().fold(0.0, f64::max).max(1.0) * 1.1;
        g.cols(sx + 1, 9, (36, 3), &hist, max, fg(PINK_DIM));
        let row = |g: &mut G, y: u16, k: &str, v: &str| {
            g.put(sx + 1, y, &pad(k, 10), fg(DIM));
            g.put(sx + 11, y, v, fg(FG));
        };
        match l.tok_step {
            Some(t) => {
                row(g, 13, "Draft", &format!("{t:.1} tok / step"));
                let mut x = sx + 11;
                for (i, p) in l.pos.iter().take(4).enumerate() {
                    x = g.put(x, 14, &format!("{} ", i + 1), fg(FAINT));
                    g.meter(x, 14, 4, *p, DRAFT);
                    x += 5;
                }
            }
            None => row(g, 13, "Draft", "–"),
        }
        row(
            g,
            15,
            "Prefill",
            &l.prefill
                .map(|p| format!("{} tok/s", draw::thousands(p)))
                .unwrap_or_else(|| "–".into()),
        );
        g.put(sx + 1, 17, &pad("Context", 10), fg(DIM));
        match l.kv {
            Some((u, t)) if t > 0.0 => {
                g.meter(sx + 11, 17, 14, u / t, METER);
                g.put(
                    sx + 26,
                    17,
                    &format!("{}/{}", draw::kfmt(u), draw::kfmt(t)),
                    fg(FG),
                );
            }
            _ => {
                g.put(sx + 11, 17, "–", fg(FG));
            }
        }
        match &l.gpu {
            Some((name, u, t)) if *t > 0.0 => {
                g.put(sx + 1, 18, &pad(name, 10), fg(DIM));
                g.meter(sx + 11, 18, 14, u / t, METER);
                g.put(
                    sx + 26,
                    18,
                    &format!("{:.1} GB", u / (1u64 << 30) as f64),
                    fg(FG),
                );
            }
            _ => {
                g.put(sx + 1, 18, &pad("GPU", 10), fg(DIM));
                g.put(sx + 11, 18, "–", fg(FG));
            }
        }
        row(g, 20, "API", &format!("{short}/v1"));
        row(g, 21, "Apps", "flelink connect");
        g.put(sx + 1, 23, "Ctrl+O: address and start command", fg(FAINT));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_busy_slot_says_reading_or_writing() {
        assert_eq!(
            slot_phase(&json!([{"is_processing": false}])),
            Some(Phase::Idle)
        );
        assert_eq!(
            slot_phase(&json!([{"is_processing": true, "next_token": [{"n_decoded": 0}]}])),
            Some(Phase::Reading)
        );
        assert_eq!(
            slot_phase(&json!([{"is_processing": true, "next_token": [{"n_decoded": 12}]}])),
            Some(Phase::Writing)
        );
        assert_eq!(slot_phase(&json!({"error": "no slots"})), None);
    }
}
