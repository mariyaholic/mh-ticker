//! Lean-build stand-in for `alerts` (compiled only without the `ultra` feature).
//!
//! The Classic build never checks, fires or posts alerts: every call site sits behind the runtime
//! `profile.ultra` checks, which are always false here. This module keeps those call sites
//! compiling with the same types and the same pure reads (levels, silence, log, formatting) as
//! `alerts.rs`; the engine functions (`check_with`, `spawn_post`, `balloon`, `accept_webhook`,
//! `overview`) return the empty answer and are unreachable. The webhook machinery (`retry`,
//! the post threads) is not linked in this build at all.

use crate::config::{Alert, Config};
use crate::model::{fmt_price, Board};
use windows_sys::Win32::Foundation::HWND;

/// One alert that fired. Mirrors `alerts::Fired`; the lean build never produces one.
pub struct Fired {
    #[allow(dead_code)]
    pub label: String,
    pub title: String,
    pub body: String,
    pub at: f64,
}

/// The title used for the "Send a test alert" log entry and note.
pub const TEST_TITLE: &str = "Test alert";

/// `(percent, window_seconds)` for the three fast-move presets.
pub const FAST_MOVES: [(f64, f64); 3] = [(1.0, 300.0), (2.0, 900.0), (3.0, 3_600.0)];

pub fn fast_of(a: &Alert) -> Option<(f64, f64)> {
    FAST_MOVES.get((a.fast as usize).checked_sub(1)?).copied()
}

/// `1 % in 5 min`, for the menu and the notices.
pub fn fast_label(k: usize) -> String {
    let (pct, secs) = FAST_MOVES[k];
    format!("{pct} % in {} min", secs / 60.0)
}

/// Does this alert have anything set that can fire?
pub fn has_level(a: &Alert) -> bool {
    a.above.is_some_and(f64::is_finite)
        || a.below.is_some_and(f64::is_finite)
        || a.day_move.is_some_and(|d| d.is_finite() && d > 0.0)
        || fast_of(a).is_some()
}

/// Is any alert armed?
pub fn armed(alerts: &[Alert]) -> bool {
    alerts.iter().any(has_level)
}

/// Only a fresh CNBC price may establish a threshold (same rule as `alerts::reference_price`).
pub fn reference_price(cell: &crate::model::Cell, cfg: &Config, governed_s: f64, now: f64) -> Option<f64> {
    let q = cell.quote.as_ref()?;
    let stale_after = crate::governor::stale_after(cfg.stale_after_s, governed_s);
    if cell.stale || !q.source.is_empty() || crate::model::is_stale(q, now, stale_after, cfg.delayed_grace_s) {
        return None;
    }
    Some(q.price)
}

/// The lean build checks nothing.
pub fn check_with(_cfg: &mut Config, _board: &Board, _now: f64, _series: &dyn Fn(&str) -> Vec<(f64, f64)>) -> Vec<Fired> {
    Vec::new()
}

/// What a menu preset asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Preset {
    Pct(f64),
    DayHigh,
    DayLow,
    PrevClose,
    DayMove(f64),
}

/// One menu entry. `group` changes where the menu draws a separator.
pub struct PresetDef {
    pub label: &'static str,
    pub group: u8,
    pub preset: Preset,
}

const fn pd(label: &'static str, group: u8, preset: Preset) -> PresetDef {
    PresetDef { label, group, preset }
}

/// The alert presets, in the order the Alerts page lists them (same table as `alerts::PRESETS`).
pub const PRESETS: [PresetDef; 15] = [
    pd("above 0.5 %", 0, Preset::Pct(0.5)),
    pd("above 1 %", 0, Preset::Pct(1.0)),
    pd("above 2 %", 0, Preset::Pct(2.0)),
    pd("above 5 %", 0, Preset::Pct(5.0)),
    pd("below 0.5 %", 0, Preset::Pct(-0.5)),
    pd("below 1 %", 0, Preset::Pct(-1.0)),
    pd("below 2 %", 0, Preset::Pct(-2.0)),
    pd("below 5 %", 0, Preset::Pct(-5.0)),
    pd("past today's high", 1, Preset::DayHigh),
    pd("past today's low", 1, Preset::DayLow),
    pd("back to the previous close", 1, Preset::PrevClose),
    pd("day move \u{b1}1 %", 2, Preset::DayMove(1.0)),
    pd("day move \u{b1}2 %", 2, Preset::DayMove(2.0)),
    pd("day move \u{b1}3 %", 2, Preset::DayMove(3.0)),
    pd("day move \u{b1}5 %", 2, Preset::DayMove(5.0)),
];

/// What a preset sets on an alert.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Level {
    Above(f64),
    Below(f64),
    DayMove(f64),
}

/// The level a preset means for this cell (same rule as `alerts::preset_level`).
pub fn preset_level(preset: Preset, cell: &crate::model::Cell, reference: f64) -> Option<Level> {
    let good = |v: Option<f64>| v.filter(|v| v.is_finite() && *v > 0.0);
    let q = cell.quote.as_ref();
    let reference = good(Some(reference));
    let tick = 10f64.powi(-(cell.digits as i32));
    match preset {
        Preset::Pct(p) => {
            let r = reference?;
            if !p.is_finite() || p == 0.0 {
                return None;
            }
            let level = r * (1.0 + p / 100.0);
            Some(if p > 0.0 { Level::Above(level) } else { Level::Below(level) })
        }
        Preset::DayHigh => good(q?.high).map(|h| Level::Above(h + tick)),
        Preset::DayLow => good(q?.low).and_then(|l| Some(l - tick).filter(|v| *v > 0.0)).map(Level::Below),
        Preset::PrevClose => {
            let (pc, r) = (good(q?.prev_close)?, reference?);
            if r < pc {
                Some(Level::Above(pc))
            } else if r > pc {
                Some(Level::Below(pc))
            } else {
                None
            }
        }
        Preset::DayMove(n) => (n.is_finite() && n > 0.0).then_some(Level::DayMove(n)),
    }
}

/// Set `level` on `a` and re-arm it (`last = 0`). Nothing else changes.
pub fn apply_level(a: &mut Alert, level: Level) {
    match level {
        Level::Above(v) => a.above = Some(v),
        Level::Below(v) => a.below = Some(v),
        Level::DayMove(v) => a.day_move = Some(v),
    }
    a.last = 0.0;
    a.latched = 0;
}

/// Typed levels are an Ultra prompt; the lean build has no such prompt.
pub fn parse_level_why(_text: &str) -> Result<f64, &'static str> {
    Err("alerts are not in this build")
}

/// Typed levels are an Ultra prompt; the lean build has no such prompt.
pub fn side_of(_level: f64, _reference: f64, _digits: u32) -> Result<Level, &'static str> {
    Err("alerts are not in this build")
}

/// The far-level confirmation is an Ultra prompt; the lean build has no such prompt.
pub fn far_level_question(_label: &str, _level: f64, _reference: f64, _digits: u32) -> Option<String> {
    None
}

/// `price` rounded to `digits` decimals (half away from zero).
pub fn round_level(price: f64, digits: u32) -> f64 {
    let k = 10f64.powi(digits.min(12) as i32);
    (price * k).round() / k
}

/// One line for the menu, greyed: what is set on this alert (same wording as `alerts::describe`).
pub fn describe(alert: &Alert, digits: u32) -> String {
    let mut parts = Vec::new();
    if let Some(v) = alert.above.filter(|v| v.is_finite()) {
        parts.push(format!("above {}", fmt_price(v, digits)));
    }
    if let Some(v) = alert.below.filter(|v| v.is_finite()) {
        parts.push(format!("below {}", fmt_price(v, digits)));
    }
    if let Some(d) = alert.day_move.filter(|d| d.is_finite() && *d > 0.0) {
        parts.push(format!("day \u{b1}{d} %"));
    }
    if let Some(k) = (alert.fast as usize).checked_sub(1).filter(|k| *k < FAST_MOVES.len()) {
        parts.push(format!("fast {}", fast_label(k)));
    }
    if parts.is_empty() {
        return "nothing set".into();
    }
    if alert.once {
        parts.push("once".into());
    } else if alert.crossing {
        parts.push("each crossing".into());
    }
    parts.join(" \u{b7} ")
}

/// Why an alert is not shown or posted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Silence {
    Muted,
    MutedUntil(f64),
    Quiet,
}

/// The quiet-hours presets in the menu, `[from, to)` in minutes of the local day.
pub const QUIET_CHOICES: [[u16; 2]; 3] = [[22 * 60, 7 * 60], [23 * 60, 8 * 60], [0, 9 * 60]];

/// Is `local_minute` (0..1440) inside `window = [from, to)`? `from == to` is off.
pub fn quiet(local_minute: u16, window: [u16; 2]) -> bool {
    let [from, to] = window;
    if from == to {
        false
    } else if from < to {
        from <= local_minute && local_minute < to
    } else {
        local_minute >= from || local_minute < to
    }
}

/// Whether an alert firing now should stay quiet (same order as `alerts::silence`).
pub fn silence(cfg: &Config, now_utc: f64, local_minute: u16) -> Option<Silence> {
    if let Some(m) = mute_state(cfg, now_utc) {
        return Some(m);
    }
    cfg.quiet_hours.filter(|w| quiet(local_minute, *w)).map(|_| Silence::Quiet)
}

/// The mute part of [`silence`] only: `Muted`, `MutedUntil(t)` or `None`.
pub fn mute_state(cfg: &Config, now_utc: f64) -> Option<Silence> {
    if cfg.alerts_muted {
        return Some(Silence::Muted);
    }
    if cfg.alerts_mute_until.is_finite() && cfg.alerts_mute_until > now_utc {
        return Some(Silence::MutedUntil(cfg.alerts_mute_until));
    }
    None
}

/// What the gap tracker needs from one feed tick: `(armed, fresh)`.
pub fn checkable(cfg: &Config, board: &Board, now: f64) -> (bool, bool) {
    let mut armed = false;
    for a in cfg.alerts.iter().filter(|a| has_level(a) && cfg.rows.iter().any(|r| r.label == a.label)) {
        armed = true;
        let fresh = board
            .cells
            .iter()
            .any(|c| c.label == a.label && (!c.stale || crate::model::calm_stale(c, board.link, now)) && c.quote.as_ref().is_some_and(|q| q.source.is_empty() && q.price.is_finite()));
        if fresh {
            return (true, true);
        }
    }
    (armed, false)
}

/// `HH:MM` for a minute of the day (24-hour). Out-of-range values wrap.
pub fn hhmm(minute: u16) -> String {
    let m = minute % 1440;
    format!("{:02}:{:02}", m / 60, m % 60)
}

/// The local clock time of the UTC instant `at`, on the offset in force at that instant.
pub fn local_hhmm(offset_at: &dyn Fn(f64) -> i32, now_utc: f64, at: f64) -> String {
    let t = if at.is_finite() { at } else { now_utc };
    let t = if t.is_finite() { t.clamp(-1e12, 1e12) } else { 0.0 };
    let local = ((t + offset_at(t) as f64) / 60.0).floor() as i64;
    hhmm(local.rem_euclid(1440) as u16)
}

/// What became of an alert.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Shown,
    Muted,
    Quiet,
    Sent,
    SentOnRetry,
    SendFailed,
    Gap,
}

/// One line of the log.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub seq: u64,
    pub at: f64,
    pub title: String,
    pub outcome: Outcome,
}

/// The last [`LOG_CAP`] (50) alerts and gaps, in memory only (same behaviour as `alerts::Log`).
#[derive(Default)]
pub struct Log {
    entries: std::collections::VecDeque<Entry>,
    next: u64,
}

pub const LOG_CAP: usize = 50;

impl Log {
    pub fn push(&mut self, at: f64, title: String, outcome: Outcome) -> u64 {
        self.next += 1;
        self.entries.push_back(Entry { seq: self.next, at, title, outcome });
        while self.entries.len() > LOG_CAP {
            self.entries.pop_front();
        }
        self.next
    }

    pub fn set_outcome(&mut self, seq: u64, outcome: Outcome) -> bool {
        match self.entries.iter_mut().find(|e| e.seq == seq) {
            Some(e) => {
                e.outcome = outcome;
                true
            }
            None => false,
        }
    }

    pub fn newest_first(&self) -> Vec<Entry> {
        self.entries.iter().rev().cloned().collect()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

/// The menu text for one log entry (same wording as `alerts::entry_line`).
pub fn entry_line(e: &Entry, offset_at: &dyn Fn(f64) -> i32, now_utc: f64) -> String {
    let word = match e.outcome {
        Outcome::Shown => "shown",
        Outcome::Muted => "muted",
        Outcome::Quiet => "quiet hours",
        Outcome::Sent => "sent",
        Outcome::SentOnRetry => "sent on retry",
        Outcome::SendFailed => "send failed",
        Outcome::Gap => return e.title.clone(),
    };
    format!("{}  {} \u{b7} {word}", local_hhmm(offset_at, now_utc, e.at), e.title)
}

/// What a mute or quiet hours swallowed since `since`, or `None` when nothing was.
pub fn digest(log: &[Entry], since: f64) -> Option<String> {
    let count = |o: Outcome| log.iter().filter(|e| e.outcome == o && e.at >= since).count();
    crate::watch::digest_text(count(Outcome::Muted), count(Outcome::Quiet))
}

/// The whole Recent list as text, newest first, one entry per line.
pub fn log_text(log: &[Entry], offset_at: &dyn Fn(f64) -> i32, now_utc: f64) -> String {
    log.iter().map(|e| entry_line(e, offset_at, now_utc)).collect::<Vec<_>>().join("\r\n")
}

/// One line of *Alerts at a glance*.
#[derive(Clone, Debug, PartialEq)]
pub struct OverviewLine {
    pub text: String,
    pub warn: bool,
}

/// The lean build computes no overview.
pub fn overview(_cfg: &Config, _board: &Board, _now: f64) -> Vec<OverviewLine> {
    Vec::new()
}

/// The lean build has no webhook prompt.
pub fn accept_webhook(_clipboard_text: &str) -> Result<String, &'static str> {
    Err("alerts are not in this build")
}

/// The lean build shows no balloons.
pub fn balloon(_hwnd: HWND, _id: u32, _title: &str, _body: &str) {}

/// The lean build has no webhook generation to bump.
pub fn webhook_changed() {}

/// The lean build has no posts in flight.
pub fn wait_for_posts() {}

/// The lean build posts nothing.
pub fn spawn_post(
    _url: String,
    _title: String,
    _body: String,
    _on_done: Box<dyn Fn(Option<String>, bool) + Send>,
) -> bool {
    false
}
