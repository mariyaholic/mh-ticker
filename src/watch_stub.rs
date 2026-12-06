//! Lean-build stand-in for `watch` (compiled only without the `ultra` feature).
//!
//! The gap tracker watches alert checking, which the Classic build never runs: its only live
//! caller in this build is the tray tooltip, and with no alerts armed the real tracker stays
//! silent too. `step` therefore reports nothing, while the pure text helpers keep their real
//! wording for the paths that still compile against them.

/// A gap shorter than this is not worth a line, however fast the polls are.
pub const MIN_GAP_S: f64 = 300.0;
/// A gap shorter than this many polls is not worth a line either (the larger of the two wins).
pub const GAP_POLLS: f64 = 10.0;

/// The longest span without a good check that goes unmentioned.
pub fn threshold(interval_s: f64) -> f64 {
    if interval_s.is_finite() && interval_s > 0.0 { MIN_GAP_S.max(GAP_POLLS * interval_s) } else { MIN_GAP_S }
}

/// What a tick found. The lean tracker never produces either event.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Blind { since: f64 },
    Back { from: f64, to: f64, jump: bool },
}

/// The gap tracker shell: same shape as `watch::Watch`, always silent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Watch {
    _private: (),
}

impl Watch {
    pub fn step(&mut self, _now: f64, _fresh: bool, _armed: bool, _threshold_s: f64) -> Option<Event> {
        None
    }

    pub fn blind_since(&self) -> Option<f64> {
        None
    }
}

pub fn gap_line(from: &str, to: &str, jump: bool) -> String {
    let why = if jump { "no checks ran, the PC slept" } else { "no fresh price" };
    format!("{from} to {to} not checked ({why})")
}

/// The tooltip line while a gap lasts.
pub fn blind_tip(since: &str) -> String {
    format!("alerts not checked since {since} (no fresh price)")
}

/// The optional webhook notice, once per gap. Times only.
pub fn gap_notice(from: &str, to: &str) -> String {
    format!("Alerts could not be checked from {from} to {to}.")
}

/// Has a mute or quiet hours just ended? Stepped by the feed tick.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hush {
    since: Option<f64>,
}

impl Hush {
    pub fn step(&mut self, now: f64, silenced: bool) -> Option<f64> {
        match (self.since, silenced) {
            (None, true) => {
                self.since = Some(now);
                None
            }
            (Some(_), false) => self.since.take(),
            _ => None,
        }
    }
}

/// The balloon text for what a silence swallowed. Nothing for zero.
pub fn digest_text(muted: usize, quiet: usize) -> Option<String> {
    let n = muted + quiet;
    if n == 0 {
        return None;
    }
    let what = match (muted > 0, quiet > 0) {
        (true, true) => "muted or in quiet hours",
        (true, false) => "muted",
        _ => "in quiet hours",
    };
    let alerts = if n == 1 { "alert" } else { "alerts" };
    Some(format!("{n} {alerts} while {what}. See Alerts > Recent."))
}
