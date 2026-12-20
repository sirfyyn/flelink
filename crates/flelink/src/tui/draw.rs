//! The look shared by every screen: the 256-colour palette (the macOS Terminal has no 24-bit colour), a cell grid to draw
//! on, the header and footer lines, big digits and bars.
//!
//! Pink (198, ff2d95 on flelink.run) only for what is running right now and for the main choice; green only for "fits"
//! and "done"; everything else white and greys.
use super::i18n::tr;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
};

pub const PINK: Color = Color::Indexed(198);
pub const PINK_DIM: Color = Color::Indexed(89);
pub const FG: Color = Color::Indexed(252);
pub const WHITE: Color = Color::Indexed(231);
pub const DIM: Color = Color::Indexed(244);
pub const FAINT: Color = Color::Indexed(240);
pub const LINE: Color = Color::Indexed(236);
pub const TRACK: Color = Color::Indexed(234);
pub const CYAN: Color = Color::Indexed(74);
pub const GREEN: Color = Color::Indexed(114);
pub const YELLOW: Color = Color::Indexed(221);
pub const RED: Color = Color::Indexed(203);
pub const METER: Color = Color::Indexed(241);
pub const DRAFT: Color = Color::Indexed(97);
pub const PANEL_BG: Color = Color::Indexed(235);

pub fn fg(c: Color) -> Style {
    Style::new().fg(c)
}

pub fn bold(c: Color) -> Style {
    Style::new().fg(c).add_modifier(Modifier::BOLD)
}

/// Text width in cells: Chinese, Japanese and Korean letters take two (as the terminal draws them, `unicode-width`
/// through ratatui).
pub fn width(s: &str) -> u16 {
    cells(s).min(u16::MAX as usize) as u16
}

fn cells(s: &str) -> usize {
    ratatui::text::Span::raw(s).width()
}

fn char_cells(c: char) -> usize {
    let mut b = [0u8; 4];
    cells(c.encode_utf8(&mut b))
}

/// `s` cut or padded to exactly `w` cells.
pub fn pad(s: &str, w: usize) -> String {
    let n = cells(s);
    if n <= w {
        return format!("{s}{}", " ".repeat(w - n));
    }
    let mut t = String::new();
    let mut used = 0;
    for c in s.chars() {
        let k = char_cells(c);
        if used + k > w.saturating_sub(1) {
            break;
        }
        t.push(c);
        used += k;
    }
    if w > 0 {
        t.push('…');
        used += 1;
    }
    t.push_str(&" ".repeat(w.saturating_sub(used)));
    t
}

/// The end of `s` that fits in `w` cells (a line one types into shows its end).
pub fn tail(s: &str, w: usize) -> String {
    let mut used = 0;
    let mut start = s.len();
    for (i, c) in s.char_indices().rev() {
        used += char_cells(c);
        if used > w {
            break;
        }
        start = i;
    }
    s[start..].to_string()
}

/// A grid of cells in `area`, drawn on with coordinates relative to its top left corner; everything outside is cut off.
pub struct G<'a> {
    pub buf: &'a mut Buffer,
    pub area: Rect,
}

impl G<'_> {
    pub fn w(&self) -> u16 {
        self.area.width
    }

    pub fn h(&self) -> u16 {
        self.area.height
    }

    /// Draw `s` from (x, y); returns the column after it.
    pub fn put(&mut self, x: u16, y: u16, s: &str, st: Style) -> u16 {
        let end = x.saturating_add(width(s));
        if y >= self.area.height || x >= self.area.width {
            return end;
        }
        let max = (self.area.width - x) as usize;
        self.buf
            .set_stringn(self.area.x + x, self.area.y + y, s, max, st);
        end
    }

    /// Draw `s` so that it ends just before `x_end`.
    pub fn right(&mut self, x_end: u16, y: u16, s: &str, st: Style) -> u16 {
        let x = x_end.saturating_sub(width(s));
        self.put(x, y, s, st)
    }

    pub fn hline(&mut self, x: u16, y: u16, w: u16) {
        self.put(x, y, &"─".repeat(w as usize), fg(LINE));
    }

    /// A bar of `w` cells, the share `f` in `on`, the rest in the track colour.
    pub fn meter(&mut self, x: u16, y: u16, w: u16, f: f64, on: Color) {
        let f = if f.is_finite() {
            f.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let n = (f * w as f64).round() as u16;
        self.put(x, y, &"█".repeat(n as usize), fg(on));
        self.put(x + n, y, &"█".repeat((w - n) as usize), fg(TRACK));
    }

    /// Columns `h` rows high, one per value, the newest on the right (values above `max` are cut).
    pub fn cols(&mut self, x: u16, y: u16, (w, h): (u16, u16), vals: &[f64], max: f64, st: Style) {
        const LV: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
        let v: Vec<f64> = vals
            .iter()
            .copied()
            .skip(vals.len().saturating_sub(w as usize))
            .collect();
        let padn = w as usize - v.len();
        for r in 0..h {
            let mut s = " ".repeat(padn);
            for a in &v {
                let f =
                    (a / max.max(1e-9) * h as f64 * 8.0).round() as i64 - (h - 1 - r) as i64 * 8;
                s.push(if f <= 0 {
                    ' '
                } else if f >= 8 {
                    '█'
                } else {
                    LV[(f - 1) as usize]
                });
            }
            self.put(x, y + r, &s, st);
        }
    }

    /// A number in digits three rows high; returns the column after it.
    pub fn big(&mut self, x: u16, y: u16, s: &str, st: Style) -> u16 {
        let mut x = x;
        for ch in s.chars() {
            let gl = big_glyph(ch);
            for (r, row) in gl.iter().enumerate() {
                self.put(x, y + r as u16, row, st);
            }
            x += width(gl[0]) + 1;
        }
        x
    }

    /// Fill a rectangle with a background (for the help box).
    pub fn fill(&mut self, x: u16, y: u16, w: u16, h: u16, bg: Color) {
        for r in 0..h {
            self.put(
                x,
                y + r,
                &" ".repeat(w as usize),
                Style::new().bg(bg).fg(FG),
            );
        }
    }
}

fn big_glyph(ch: char) -> [&'static str; 3] {
    match ch {
        '0' => ["█▀█", "█ █", "█▄█"],
        '1' => ["▄█ ", " █ ", "▄█▄"],
        '2' => ["▀▀█", "█▀▀", "█▄▄"],
        '3' => ["▀▀█", " ▀█", "▄▄█"],
        '4' => ["█ █", "▀▀█", "  █"],
        '5' => ["█▀▀", "▀▀█", "▄▄█"],
        '6' => ["█▀▀", "█▀█", "█▄█"],
        '7' => ["▀▀█", "  █", "  █"],
        '8' => ["█▀█", "█▀█", "█▄█"],
        '9' => ["█▀█", "▀▀█", "▄▄█"],
        '.' => [" ", " ", "▄"],
        '-' => ["   ", "▀▀▀", "   "],
        _ => ["  ", "  ", "  "],
    }
}

/// The first line: "FLE Link", the step, and on the right what this computer has (or another text).
pub fn header(g: &mut G, step: &str, right: &str) {
    let x = g.put(1, 0, "FLE Link", bold(WHITE));
    let x = g.put(x + 2, 0, step, fg(DIM));
    let w = g.w();
    // the right side only where it does not run into the step
    if x + 3 + width(right) < w {
        g.right(w.saturating_sub(1), 0, right, fg(DIM));
    }
    g.hline(0, 1, w);
}

/// The last line: the keys that work here, white, each with a grey word; on the right a quiet note.
pub fn footer(g: &mut G, keys: &[(&str, &str)], right: &str) {
    let y = g.h().saturating_sub(1);
    let mut x = 1;
    for (k, t) in keys {
        x = g.put(x, y, k, bold(WHITE));
        x = g.put(x + 1, y, t, fg(DIM));
        x += 3;
    }
    let w = g.w();
    if x + width(right) < w {
        g.right(w.saturating_sub(1), y, right, fg(FAINT));
    }
}

/// A box in the middle with the keys of the screen (`?`), drawn over it.
pub fn help_box(g: &mut G, title: &str, rows: &[(&str, &str)]) {
    let w = 80.min(g.w().saturating_sub(4));
    let h = (rows.len() as u16 + 4).min(g.h().saturating_sub(2));
    let x = (g.w().saturating_sub(w)) / 2;
    let y = (g.h().saturating_sub(h)) / 2;
    g.fill(x, y, w, h, PANEL_BG);
    let bg = |c: Color| Style::new().fg(c).bg(PANEL_BG);
    g.put(x + 2, y + 1, title, bg(WHITE).add_modifier(Modifier::BOLD));
    for (i, (k, t)) in rows.iter().enumerate() {
        let yy = y + 2 + i as u16;
        if yy + 1 >= y + h {
            break;
        }
        g.put(
            x + 2,
            yy,
            &pad(k, 18),
            bg(WHITE).add_modifier(Modifier::BOLD),
        );
        g.put(x + 21, yy, &pad(t, w.saturating_sub(23) as usize), bg(DIM));
    }
    g.right(x + w - 2, y + h - 1, tr("any key closes"), bg(FAINT));
}

/// Chinese and Japanese letters and signs: a line may break between any two (Korean puts spaces between words).
fn breaks_anywhere(c: char) -> bool {
    matches!(c as u32, 0x3000..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0xFF00..=0xFFEF)
}

/// Signs that do not begin a line in Chinese and Japanese.
const NO_LINE_START: &str = "、。，．！？：；）」』】〉》ー";

/// Words wrapped to `w` cells. A word longer than a line fills the rest of the line and goes on in the next: that is also
/// how Chinese and Japanese, written without spaces, wrap.
pub fn wrap(text: &str, w: usize) -> Vec<String> {
    let w = w.max(8);
    let mut out = vec![];
    for para in text.split('\n') {
        let mut line = String::new();
        let mut lw = 0;
        for word in para.split(' ') {
            let ww = cells(word);
            let gap = usize::from(!line.is_empty());
            if lw + gap + ww <= w {
                if gap == 1 {
                    line.push(' ');
                }
                line.push_str(word);
                lw += gap + ww;
                continue;
            }
            // a word goes to the next line whole, unless it is longer than a line or written in wide letters (Chinese
            // and Japanese break between any two)
            if ww <= w && !word.chars().any(breaks_anywhere) {
                out.push(std::mem::replace(&mut line, word.to_string()));
                lw = ww;
                continue;
            }
            if !line.is_empty() {
                line.push(' ');
                lw += 1;
            }
            for c in word.chars() {
                let k = char_cells(c);
                if lw + k > w {
                    // a comma or a full stop never starts a line: the letter before it goes along
                    let carry = if NO_LINE_START.contains(c) {
                        line.pop()
                            .filter(|p| !p.is_whitespace())
                            .map(String::from)
                            .unwrap_or_default()
                    } else {
                        String::new()
                    };
                    out.push(std::mem::replace(&mut line, carry).trim_end().to_string());
                    lw = cells(&line);
                }
                line.push(c);
                lw += k;
            }
        }
        out.push(line);
    }
    out
}

/// Bytes as decimal gigabytes ("27.5 GB"), as download sizes are named.
pub fn gb(b: u64) -> String {
    super::i18n::dec(format!("{:.1} GB", b as f64 / 1e9))
}

/// Memory as people name it, in whole GiB ("32 GB"), like the `[requires]` of a recipe.
pub fn mem(b: u64) -> String {
    format!("{:.0} GB", b as f64 / (1u64 << 30) as f64)
}

/// 9200 -> "9.2k", 950 -> "950"
pub fn kfmt(v: f64) -> String {
    if v >= 1000.0 {
        format!("{:.1}k", v / 1000.0)
    } else {
        format!("{}", v.round() as i64)
    }
}

/// 5087.3 -> "5,087"
pub fn thousands(v: f64) -> String {
    let n = v.round() as i64;
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// Seconds as "42 s", "3 min", "1 h 05 min".
pub fn dur(s: f64) -> String {
    let s = s.max(0.0).round() as u64;
    if s < 90 {
        format!("{s} s")
    } else if s < 3600 {
        format!("{} min", (s + 30) / 60)
    } else {
        format!("{} h {:02} min", s / 3600, (s % 3600) / 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_read_like_the_prototype() {
        assert_eq!(thousands(5087.3), "5,087");
        assert_eq!(thousands(239.5), "240");
        assert_eq!(kfmt(9200.0), "9.2k");
        assert_eq!(gb(27_500_000_000), "27.5 GB");
        assert_eq!(dur(42.0), "42 s");
        assert_eq!(dur(240.0), "4 min");
        assert_eq!(pad("abcdef", 4), "abc…");
        assert_eq!(pad("ab", 4), "ab  ");
        assert_eq!(wrap("one two three", 8), vec!["one two", "three"]);
    }

    /// Chinese, Japanese and Korean letters take two cells: cutting, padding and wrapping count cells, not letters.
    #[test]
    fn wide_letters_count_two_cells() {
        assert_eq!(width("モデル"), 6);
        assert_eq!(pad("モデル", 8), "モデル  ");
        assert_eq!(pad("このコンピューター", 7), "このコ…");
        assert_eq!(width(&pad("このコンピューター", 8)), 8);
        assert_eq!(tail("abcモデル", 5), "デル");
        // a Japanese sentence has no spaces: it is cut where the line is full
        let w = wrap(
            "こんにちは、FLE Link です。このコンピューターを確認しました。",
            20,
        );
        assert!(w.iter().all(|l| width(l) <= 20), "{w:?}");
        assert_eq!(
            w.concat().replace(' ', ""),
            "こんにちは、FLELinkです。このコンピューターを確認しました。"
        );
        assert!(w.iter().all(|l| !l.starts_with(['、', '。'])), "{w:?}");
        // ten cells a line: "、" would start the second one, so "は" goes along with it
        assert_eq!(wrap("こんにちは、世界", 10), vec!["こんにち", "は、世界"]);
        // Chinese fills each line instead of moving a whole sentence down; Korean keeps its words whole
        let zh = wrap(
            "大小为 0.8 GB，约需 2 min。现在就可以输入：关于设置的问题我来回答，其他问题我先记下",
            24,
        );
        assert!(zh[..zh.len() - 1].iter().all(|l| width(l) >= 22), "{zh:?}");
        assert_eq!(
            wrap("바로 입력해도 돼요", 13),
            vec!["바로 입력해도", "돼요"]
        );
    }
}
