//! The candle pane's arithmetic: what is drawn where, and which bar a pointer is over.
//!
//! Pure and portable. This module depends on `crate::model::Bar` and `std` and on nothing else: no
//! `windows_sys`, no device context, no clock. `panel::candles` measures its text, builds ONE
//! [`Layout`] per paint, draws everything in the plot from it, and stores it (`Scene::layout`);
//! `WM_MOUSEMOVE` then answers "which bar, which price" from that stored layout, so the pointer can
//! never disagree with the pixels. Nothing here is recomputed from a second formula.
//!
//! Also here, moved from `panel.rs` unchanged apart from the time-zone argument: `candle_metrics`,
//! `nice_ticks`, `tick_interval`, `fitted`, `fold`, `clock`.

#[cfg(any(feature = "ultra", test))]
use crate::model::Bar;

/// A pixel rectangle, `right` and `bottom` exclusive (the same convention as Win32 `RECT`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    #[cfg(any(feature = "ultra", test))]
    pub fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Rect { left, top, right, bottom }
    }

    /// `(x, y)` is inside: `left <= x < right` and `top <= y < bottom`.
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
}

/// The clock a series is read on: seconds east of UTC, which can change once inside the series (a
/// daylight-saving change in the middle of a 5D window). `before` holds up to the instant
/// `change_at` (UTC seconds), `after` from it on. [`Zone::fixed`] never changes. Every fold, tick
/// and legend asks `at(t)` for the instant it is about, so bars on both sides of a change are each
/// read on their own local clock instead of one offset applied to all.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zone {
    pub before: i32,
    pub change_at: f64,
    pub after: i32,
}

impl Zone {
    pub const fn fixed(offset_s: i32) -> Zone {
        Zone { before: offset_s, change_at: f64::INFINITY, after: offset_s }
    }

    /// Seconds east of UTC at the UTC instant `t`.
    #[cfg(any(feature = "ultra", test))]
    pub fn at(&self, t: f64) -> i32 {
        if t >= self.change_at { self.after } else { self.before }
    }

    /// The offset the series started on (the one a daily series and the header use).
    #[cfg(any(feature = "ultra", test))]
    pub fn first(&self) -> i32 {
        self.before
    }

    /// The zone over `[first, last]` (UTC seconds) given a function that says the local offset at any
    /// instant: fixed when the two ends agree, otherwise the instant of the change found to the
    /// minute by bisection (at most 20 calls, and only when the ends differ). A zone that changes
    /// more than once inside the window is read as one change.
    pub fn spanning(first: f64, last: f64, offset_at: &dyn Fn(f64) -> i32) -> Zone {
        let (a, b) = (offset_at(first), offset_at(last));
        if a == b || !(first.is_finite() && last.is_finite() && last > first) {
            return Zone::fixed(a);
        }
        let (mut lo, mut hi) = (first, last);
        for _ in 0..24 {
            if hi - lo <= 60.0 {
                break;
            }
            let mid = ((lo + hi) / 2.0 / 60.0).floor() * 60.0;
            if mid <= lo || mid >= hi {
                break;
            }
            if offset_at(mid) == a { lo = mid } else { hi = mid }
        }
        Zone { before: a, change_at: hi, after: b }
    }
}

impl From<i32> for Zone {
    fn from(offset_s: i32) -> Zone {
        Zone::fixed(offset_s)
    }
}

/// Where the pointer is on the pane: the candle (index into the bars as drawn, after folding) and a
/// y in pane pixels already quantised by [`Layout::pointer_at`], so equality means "nothing to repaint".
#[derive(Clone, Copy, Debug)]
pub struct Pointer {
    pub bar: usize,
    pub y: i32,
    /// The pointer's x in pane pixels. A later frame can fold the candles differently, so the painter
    /// answers the candle again from this point (see [`settle_aim`]) instead of trusting `bar`. It is
    /// left out of the comparison: a move inside one candle's slot is still nothing to repaint.
    #[cfg_attr(not(feature = "ultra"), allow(dead_code))]
    pub x: i32,
    /// For a crosshair set by key: the start of its candle in UTC seconds, filled in by the painter
    /// from the frame it first drew the crosshair on. A refold then keeps the crosshair on that candle.
    pub t: Option<i64>,
}

impl PartialEq for Pointer {
    fn eq(&self, other: &Self) -> bool {
        (self.bar, self.y, self.t) == (other.bar, other.y, other.t)
    }
}

impl Eq for Pointer {}

/// The crosshair `p` as it stands in the frame of `lay`, or `None` when no candle is there any more.
/// `start_of(i)` is the start of candle `i` in UTC seconds, ascending. A crosshair set by the pointer
/// (`key` false) names the candle under its x in this frame's layout, so a refold between two frames
/// (more bars, a coarser bucket, a new scale) cannot leave it on another candle. A keyed one names the
/// candle that holds its start time, and is dropped when that candle is gone; before it has a time
/// (its first frame) it names its index.
#[cfg(any(feature = "ultra", test))]
pub fn settle_aim(p: Pointer, key: bool, lay: &Layout, start_of: impl Fn(usize) -> i64) -> Option<Pointer> {
    if lay.bars == 0 {
        return None;
    }
    if !key {
        return Some(Pointer { bar: lay.index_at(p.x)?, t: None, ..p });
    }
    let bar = match p.t {
        Some(t) => {
            let i = (0..lay.bars).rev().find(|&i| start_of(i) <= t)?;
            if ((t - start_of(i)) as f64) >= lay.bucket_s {
                return None;
            }
            i
        }
        None if p.bar < lay.bars => p.bar,
        None => return None,
    };
    Some(Pointer { bar, x: lay.x_of(bar), t: Some(start_of(bar)), ..p })
}

/// Everything the painter and the pointer share about one frame of the pane.
///
/// Built by the painter after it has measured its text (the axis width decides `plot`), used for
/// every coordinate it draws in the plot, and stored so the pointer code reads the same numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    /// The whole pane (the card the candles sit on).
    pub pane: Rect,
    /// Where candles are drawn. Price gridlines span exactly its width; ticks hang under `bottom`.
    pub plot: Rect,
    /// Whole, odd pixels from `candle_metrics`: the slot each candle owns, its body, its wick.
    pub step: i32,
    pub body: i32,
    pub wick: i32,
    /// How many candles are drawn (after folding), left-aligned from `plot.left`.
    pub bars: usize,
    /// The padded price window the plot spans: `lo` at `plot.bottom`, `hi` at `plot.top`.
    pub lo: f64,
    pub hi: f64,
    /// Seconds per candle (60, 300, 900, 1800 or 3600).
    pub bucket_s: f64,
    /// The zone name in the header, which is a button (flips `Config::chart_utc`).
    pub zone_btn: Rect,
    /// The six range tabs on the header's second line, in `Range::ALL` order. `Rect::default()`
    /// (which contains nothing) for a tab that was not drawn.
    pub tabs: [Rect; 6],
    /// The volume strip under the price plot, when a displayed candle has volume. Its `left` and
    /// `right` are the plot's; time ticks hang under its `bottom`, not under `plot.bottom`.
    /// `plot` is then the PRICE plot (shortened), so `y_of` and `price_at` mean what they always did.
    pub vol: Option<Rect>,
    /// The candle and price the painter drew the crosshair at this frame (`None` with no crosshair).
    /// Written by the painter after it has resolved a keyed crosshair onto its candle's close, so
    /// *Alert at the crosshair* asks for the price on screen, not for one the key handler guessed.
    pub cross: Option<(usize, f64)>,
    /// The crosshair as the painter settled it onto this frame's candles (`settle_aim`), which the
    /// pointer state takes over after the frame so it never outlives the layout it was answered from.
    pub aim: Option<Pointer>,
}

impl Layout {
    /// The x of candle `i`'s wick (the middle pixel of its slot).
    pub fn x_of(&self, i: usize) -> i32 {
        self.plot.left + i as i32 * self.step + self.step / 2
    }

    /// The candle whose slot holds `x`. `None` left of the plot, right of the last candle (the open
    /// edge of a session in progress, and any leftover under one slot), and when there are no bars.
    pub fn index_at(&self, x: i32) -> Option<usize> {
        if self.step < 1 || self.bars == 0 || x < self.plot.left {
            return None;
        }
        let i = ((x - self.plot.left) / self.step) as usize;
        (i < self.bars).then_some(i)
    }

    /// The pixel row of `price`: `plot.bottom` at `lo`, `plot.top` at `hi`, rounded to a whole pixel.
    /// Not clamped: a finite price outside the window lands outside the plot, and the painter
    /// decides. A price that is not a number sits mid-plot (it has no place, and the bottom edge is
    /// outside the plot), and an infinite one is held a bounded distance away so the sum cannot
    /// overflow.
    pub fn y_of(&self, price: f64) -> i32 {
        let span_px = (self.plot.bottom - self.plot.top) as f64;
        if price.is_nan() {
            return self.plot.top + (self.plot.bottom - self.plot.top) / 2;
        }
        let span = (self.hi - self.lo).max(f64::EPSILON);
        let up = (((price - self.lo) / span) * span_px).round().clamp(-16_777_216.0, 16_777_216.0);
        self.plot.bottom - up as i32
    }

    /// The price at pixel row `y`. `None` unless `plot.top <= y <= plot.bottom`.
    /// Inverse of [`Layout::y_of`] to within one pixel of price.
    pub fn price_at(&self, y: i32) -> Option<f64> {
        if y < self.plot.top || y > self.plot.bottom {
            return None;
        }
        let span_px = ((self.plot.bottom - self.plot.top) as f64).max(1.0);
        Some(self.lo + (self.plot.bottom - y) as f64 / span_px * (self.hi - self.lo))
    }

    /// The range tab under `(x, y)`, as an index into `Range::ALL`.
    pub fn tab_at(&self, x: i32, y: i32) -> Option<usize> {
        self.tabs.iter().position(|t| t.contains(x, y))
    }

    /// The pixel row the time axis hangs from: the bottom of the volume strip when there is one,
    /// else the bottom of the plot.
    #[cfg(any(feature = "ultra", test))]
    pub fn base(&self) -> i32 {
        self.vol.map_or(self.plot.bottom, |v| v.bottom)
    }

    /// The pointer for client position `(x, y)`, or `None` when it is not over a candle's slot inside
    /// the plot. `y` is snapped down to a multiple of `quant` pixels counted from `plot.top`
    /// (`quant < 1` is treated as 1), so a mouse move inside one band does not change the `Pointer`.
    /// The crosshair for candle `bar` set by a key: the pointer a mouse over that candle's slot, at the
    /// height of `price` (clamped into the plot), would give, so a keyed crosshair and a pointer one name
    /// the same layout index. `None` for a candle that is not drawn.
    pub fn pointer_for_bar(&self, bar: usize, price: f64, quant: i32) -> Option<Pointer> {
        if bar >= self.bars {
            return None;
        }
        let y = self.y_of(price).clamp(self.plot.top, (self.plot.bottom - 1).max(self.plot.top));
        self.pointer_at(self.x_of(bar), y, quant)
    }

    pub fn pointer_at(&self, x: i32, y: i32, quant: i32) -> Option<Pointer> {
        let bar = self.index_at(x)?;
        if !self.plot.contains(x, y) {
            return None;
        }
        let q = quant.max(1);
        Some(Pointer { bar, y: self.plot.top + (y - self.plot.top) / q * q, x, t: None })
    }
}

/// The name of the pane's clock, as the header shows it.
pub fn zone_label(utc: bool) -> &'static str {
    if utc {
        "UTC"
    } else {
        "local"
    }
}

/// A quote field the pane may draw: `Some(v)` only when `v` is finite and above zero. CNBC sends
/// `0.00` for a value a symbol does not have, and a reference line at zero is a lie.
pub fn positive(v: Option<f64>) -> Option<f64> {
    v.filter(|x| x.is_finite() && *x > 0.0)
}

/// `price` if it lies inside the window `[lo, hi]` (both ends inclusive) and is finite, else `None`.
/// The painter draws a reference line (previous close, day high, day low) only for `Some`.
#[cfg(any(feature = "ultra", test))]
pub fn in_window(price: Option<f64>, lo: f64, hi: f64) -> Option<f64> {
    price.filter(|p| p.is_finite() && *p >= lo && *p <= hi)
}

/// Where the locked symbol's alert levels go on one frame of the pane.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg(any(feature = "ultra", test))]
pub struct LevelMarks {
    /// The levels inside the price window (`in_window`), each with its pixel row (`Layout::y_of`), in
    /// the order given. Drawn as a dashed line across the plot with the price at its right end.
    pub lines: Vec<(f64, i32)>,
    /// The nearest level above the window and how many levels lie above it in all. Drawn as a small
    /// marker on the plot's top edge.
    pub above: Option<(f64, usize)>,
    /// The nearest level below the window and how many lie below it. A marker on the bottom edge.
    pub below: Option<(f64, usize)>,
}

/// Place alert `levels` on the frame `lay` describes. A level that is not positive and finite is
/// skipped (it can never trip). The painter draws exactly what this returns.
#[cfg(any(feature = "ultra", test))]
pub fn level_marks(lay: &Layout, levels: &[f64]) -> LevelMarks {
    let mut out = LevelMarks::default();
    for &p in levels.iter().filter(|p| p.is_finite() && **p > 0.0) {
        if in_window(Some(p), lay.lo, lay.hi).is_some() {
            out.lines.push((p, lay.y_of(p)));
        } else if p > lay.hi {
            let (near, n) = out.above.unwrap_or((p, 0));
            out.above = Some((near.min(p), n + 1));
        } else {
            let (near, n) = out.below.unwrap_or((p, 0));
            out.below = Some((near.max(p), n + 1));
        }
    }
    out
}

/// The change over the bars on screen, in percent: the last close against the first open,
/// `(c_last - o_first) / o_first * 100`. `None` for no bars, and, by P2's rule (`bar_change_pct`), for a
/// first open that is zero or not finite, or a last close that is not finite: a number built on those
/// would be nonsense, so the header shows none rather than one.
#[cfg(any(feature = "ultra", test))]
pub fn range_change(bars: &[Bar]) -> Option<f64> {
    let (first, last) = (bars.first()?, bars.last()?);
    bar_change_pct(&Bar { c: last.c, ..*first })
}

/// The header's range change: `5Y +182 %`, `1M -3.4 %`, `6M +0.52 %`. The label, a space, the signed
/// percent with a space before the sign of the percent (two decimals under 10 %, one under 100 %, none
/// from 100 %), so a huge move stays short. A zero change is `+0.00 %`.
#[cfg(any(feature = "ultra", test))]
pub fn range_change_text(label: &str, pct: f64) -> String {
    // The thresholds sit where the rounded text changes length (9.995 prints as 10.00).
    let decimals = if pct.abs() < 9.995 { 2 } else if pct.abs() < 99.95 { 1 } else { 0 };
    format!("{label} {pct:+.decimals$} %")
}

/// The highest high and the lowest low among the bars on screen, as `((index, price), (index, price))`
/// (the first bar that holds each). Bars with a non-finite high or low are skipped. `None` for no usable
/// bar, and when the high does not exceed the low (one flat bar, or all flat): there is nothing to mark.
#[cfg(any(feature = "ultra", test))]
pub fn extremes(bars: &[Bar]) -> Option<((usize, f64), (usize, f64))> {
    let mut hi: Option<(usize, f64)> = None;
    let mut lo: Option<(usize, f64)> = None;
    for (i, b) in bars.iter().enumerate() {
        let (h, l) = (b.h as f64, b.l as f64);
        if h.is_finite() && hi.is_none_or(|(_, v)| h > v) {
            hi = Some((i, h));
        }
        if l.is_finite() && lo.is_none_or(|(_, v)| l < v) {
            lo = Some((i, l));
        }
    }
    let (hi, lo) = (hi?, lo?);
    (hi.1 > lo.1).then_some((hi, lo))
}

/// Do two rectangles share any pixel?
#[cfg(any(feature = "ultra", test))]
pub fn overlaps(a: Rect, b: Rect) -> bool {
    a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom
}

/// Where a `size` label for the mark at `anchor` goes: inside `bounds`, clear of every rectangle in
/// `avoid` (alert level lines and their prices, the last-price line), `gap` pixels from the anchor.
/// Tried in order: above (for a high) or below (for a low) the anchor, centred, then pushed left and
/// right; then beside it, left and right; then on the other side. `None` when nowhere fits, and then
/// the painter draws the marker without its text. Never returns a rectangle that leaves `bounds` or
/// touches `avoid`.
#[cfg(any(feature = "ultra", test))]
pub fn place_label(anchor: (i32, i32), size: (i32, i32), above: bool, bounds: Rect, avoid: &[Rect], gap: i32) -> Option<Rect> {
    let (x, y) = anchor;
    let (w, h) = size;
    let up = y - gap - h;
    let down = y + gap;
    let (near, far) = if above { (up, down) } else { (down, up) };
    let centred = x - w / 2;
    let spots = [
        (centred, near),
        (x - w, near),
        (x, near),
        (x - w - gap, y - h / 2),
        (x + gap, y - h / 2),
        (centred, far),
        (x - w, far),
        (x, far),
    ];
    spots.iter().map(|&(l, t)| Rect::new(l, t, l + w, t + h)).find(|r| {
        r.left >= bounds.left && r.right <= bounds.right && r.top >= bounds.top && r.bottom <= bounds.bottom && !avoid.iter().any(|a| overlaps(*r, *a))
    })
}

/// Indices of the drawn candles that start a new session: `i >= 1` where
/// `bars[i].dt - bars[i - 1].dt > 1.5 * bucket_s`. Bars are in time order; `bars` are the folded
/// candles, so a candle's `dt` is already on a bucket boundary. Empty for fewer than two bars or a
/// non-positive/NaN bucket. The painter draws a faint dotted line half a slot left of each index.
#[cfg(any(feature = "ultra", test))]
pub fn gaps(bars: &[Bar], bucket_s: f64) -> Vec<usize> {
    // A zero, negative or NaN bucket would make every step look like a break: refuse it.
    if !(bucket_s > 0.0 && bucket_s.is_finite()) {
        return Vec::new();
    }
    let limit = 1.5 * bucket_s;
    bars.windows(2)
        .enumerate()
        .filter(|(_, w)| (w[1].dt as f64 - w[0].dt as f64) > limit)
        .map(|(i, _)| i + 1)
        .collect()
}

/// The candle's own change in percent, `(c - o) / o * 100`; `None` when `o` is zero or not finite.
#[cfg(any(feature = "ultra", test))]
pub fn bar_change_pct(b: &Bar) -> Option<f64> {
    let (o, c) = (b.o as f64, b.c as f64);
    if !o.is_finite() || o == 0.0 {
        return None;
    }
    // A NaN close gives no change either, rather than a NaN in the legend.
    Some((c - o) / o * 100.0).filter(|p| p.is_finite())
}

/// The legend line shown in the pane's header while a candle is hovered.
///
/// `full` (`compact == false`): `"13:35  O 4,150.20  H 4,151.00  L 4,149.50  C 4,150.80  +0.01%"`:
/// the candle's start time on the pane's clock (`clock(b.t(t0), tz_offset_s)`), two spaces, then
/// O, H, L, C each as a letter, a space and `fmt(value)`, separated by two spaces, then two spaces and
/// the change from [`bar_change_pct`] formatted `{:+.2}%` (`+0.01%`, `-1.30%`; a zero change is
/// `+0.00%`), or nothing when the change is `None`.
/// `compact`: `"13:35  C 4,150.80  +0.01%"` (time, close, change), for a pane too narrow for the full
/// line. `fmt` formats a price the way the axis does (the caller passes `fmt_price` with its digits).
#[cfg(test)]
#[cfg(any(feature = "ultra", test))]
pub fn readout(b: &Bar, t0: f64, tz_offset_s: i32, fmt: &dyn Fn(f64) -> String, compact: bool) -> String {
    readout_with(b, t0, tz_offset_s, fmt, compact, Stamp::Clock)
}

/// How the legend names a candle's moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg(any(feature = "ultra", test))]
pub enum Stamp {
    /// `13:35`: the 1D pane, as it always was.
    Clock,
    /// `Nov 12 13:35`: intraday candles over several days (5D).
    DayClock,
    /// `Nov 12 2026`: candles of a day or more, which have no time.
    Day,
}

/// [`readout`] with the moment named by `stamp` instead of always the clock.
#[cfg(any(feature = "ultra", test))]
pub fn readout_with(b: &Bar, t0: f64, tz: impl Into<Zone>, fmt: &dyn Fn(f64) -> String, compact: bool, stamp: Stamp) -> String {
    let change = bar_change_pct(b).map(|p| format!("  {p:+.2}%")).unwrap_or_default();
    let t = b.t(t0);
    let tz_offset_s = tz.into().at(t);
    let time = match stamp {
        Stamp::Clock => clock(t, tz_offset_s),
        Stamp::DayClock => format!("{} {}", date_label(t, tz_offset_s, DateStyle::DayMonth), clock(t, tz_offset_s)),
        // A bucket of a day or more starts on a boundary that f32 may have put a few seconds early.
        Stamp::Day => date_label(t + BIAS_S, tz_offset_s, DateStyle::Full),
    };
    if compact {
        return format!("{time}  C {}{change}", fmt(b.c as f64));
    }
    format!(
        "{time}  O {}  H {}  L {}  C {}{change}",
        fmt(b.o as f64),
        fmt(b.h as f64),
        fmt(b.l as f64),
        fmt(b.c as f64)
    )
}

/// `(step, body, wick)` in whole pixels for `n` candles across `plot_w`: the slot each candle owns,
/// the width of its body and the width of its wick. The step and body are odd and the wick is odd, so
/// the wick is exactly the middle pixel of the body and of the slot; and they are the same for every
/// candle in the row, which is the whole of the difference between a chart and a bar code.
#[cfg(any(feature = "ultra", test))]
pub(crate) fn candle_metrics(plot_w: i32, n: i32, dpi: u32) -> (i32, i32, i32) {
    let s = |v: i32| v * dpi as i32 / 96;
    let mut step = (plot_w / n.max(1)).clamp(1, s(15) | 1);
    if step >= MIN_BAR && step % 2 == 0 {
        step -= 1;
    }
    let wick = s(1) | 1;
    // About 70 % of the step, made odd so it is symmetric about the wick, and never thinner than it.
    let mut body = ((step as f32 * 0.7).round() as i32).max(wick);
    if body % 2 == 0 {
        body -= 1;
    }
    (step, body.clamp(1, step.max(1)), wick)
}

/// Round gridline values inside `[lo, hi]`, about `want` of them, and how many decimals they need.
/// The newest of `bars` that fit the plot, one slot each at the metrics `candle_metrics` gives for
/// that many: when even one-pixel slots are fewer than the candles (a narrow pane over a long
/// series), the oldest are left off, so no candle is drawn past the plot's right edge.
#[cfg(any(feature = "ultra", test))]
pub(crate) fn newest_that_fit(bars: Vec<Bar>, plot_w: i32, dpi: u32) -> Vec<Bar> {
    let (step, _, _) = candle_metrics(plot_w, bars.len() as i32, dpi);
    let room = (plot_w / step.max(1)).max(1) as usize;
    if bars.len() <= room {
        return bars;
    }
    let skip = bars.len() - room;
    bars.into_iter().skip(skip).collect()
}

/// The step is 1, 2, 2.5 or 5 times a power of ten — the spacings a reader can subtract in their
/// head — so a day that runs 6,655 to 6,733 is gridded at 6,680 / 6,700 / 6,720, not at the
/// arbitrary quarters of its own range.
#[cfg(any(feature = "ultra", test))]
pub(crate) fn nice_ticks(lo: f64, hi: f64, want: usize) -> (Vec<f64>, u32) {
    let span = hi - lo;
    if span <= 0.0 || !span.is_finite() || want == 0 {
        return (Vec::new(), 0);
    }
    let raw = span / want as f64;
    let mag = 10f64.powf(raw.log10().floor());
    let norm = raw / mag;
    let step = mag * [1.0, 2.0, 2.5, 5.0, 10.0].iter().copied().find(|m| *m >= norm - 1e-9).unwrap_or(10.0);
    let mut out = Vec::new();
    let mut v = (lo / step).ceil() * step;
    while v <= hi + step * 1e-9 && out.len() < 16 {
        // Strip the float drift (0.30000000000000004) so the label and the line agree.
        out.push((v / step).round() * step);
        v += step;
    }
    let decimals = (0..=6u32).find(|d| {
        let f = step * 10f64.powi(*d as i32);
        (f - f.round()).abs() < 1e-6
    });
    (out, decimals.unwrap_or(6))
}

/// The smallest round clock interval (15 min .. 12 h) whose ticks are at least `min_px` apart when a
/// second is `px_per_s` wide. A day of 5-minute candles ticks hourly; a pane stretched wide enough
/// to hold the minute ticks every half hour.
#[cfg(any(feature = "ultra", test))]
pub(crate) fn tick_interval(px_per_s: f64, min_px: f64) -> f64 {
    const LADDER: [f64; 8] = [900.0, 1_800.0, 3_600.0, 7_200.0, 10_800.0, 14_400.0, 21_600.0, 43_200.0];
    LADDER.iter().copied().find(|s| s * px_per_s >= min_px).unwrap_or(86_400.0)
}

/// The narrowest candle that still reads as one. Below five pixels a body is a scratch between two
/// wicks, whatever the colour, and an odd width is what lets the wick be exactly the middle pixel.
#[cfg(any(feature = "ultra", test))]
pub(crate) const MIN_BAR: i32 = 5;

/// A week and a calendar month as bucket sizes. A month is not a fixed length: `MONTH_S` is only the
/// nominal value that NAMES a calendar-month bucket (`fold` cuts it on the calendar), and `gaps` and
/// the axis treat anything of a day or more as "no session breaks".
pub(crate) const DAY_S: f64 = 86_400.0;
#[cfg(any(feature = "ultra", test))]
pub(crate) const WEEK_S: f64 = 604_800.0;
#[cfg(any(feature = "ultra", test))]
pub(crate) const MONTH_S: f64 = 2_629_800.0;
/// Candle starts are stored as `f32` offsets, which are 16 s coarse five years out. A bucket of a day
/// or more is therefore decided 30 s after the instant it names, so a bar stamped exactly on a local
/// midnight is not filed under the day before.
#[cfg(any(feature = "ultra", test))]
const BIAS_S: f64 = 30.0;

/// The finest bucket on the ladder whose candles still have `MIN_BAR` pixels each, at one-minute
/// bars and no coarser than an hour: the 1D pane. Buckets are cut on the clock `tz_offset_s` seconds
/// east of UTC.
#[cfg(test)]
pub(crate) fn fitted(bars: &[Bar], plot_w: i32, t0: f64, tz: impl Into<Zone>) -> (Vec<Bar>, f64) {
    fitted_to(bars, plot_w, t0, tz, 60.0, 3_600.0)
}

/// The bucket ladder: 1, 5, 15, 30, 60 minutes, 4 hours, a day, a week, a calendar month.
#[cfg(any(feature = "ultra", test))]
pub(crate) const LADDER: [f64; 9] = [60.0, 300.0, 900.0, 1_800.0, 3_600.0, 14_400.0, DAY_S, WEEK_S, MONTH_S];

/// [`fitted`] for data of `bar_s` seconds a bar (the series' inferred spacing; 0 when unknown),
/// climbing no higher than `coarsest`. The ladder starts at the first rung that is not finer than the
/// data (a rung within 5 % under `bar_s` counts as equal), so a daily series starts at a day. The
/// finest rung that fits wins; if none does, `coarsest` is used rather than a comb. If `coarsest` is
/// finer than the starting rung the starting rung is used.
#[cfg(any(feature = "ultra", test))]
pub(crate) fn fitted_to(bars: &[Bar], plot_w: i32, t0: f64, tz: impl Into<Zone>, bar_s: f64, coarsest: f64) -> (Vec<Bar>, f64) {
    let zone = tz.into();
    let from = LADDER.iter().position(|r| *r >= bar_s * 0.95).unwrap_or(LADDER.len() - 1);
    let (mut best, mut bucket) = (fold(bars, LADDER[from], t0, zone), LADDER[from]);
    // The finest bucket that fits wins; if none does, the coarsest is still better than a comb.
    if best.len() as i32 * MIN_BAR > plot_w {
        for b in LADDER[from + 1..].iter().take_while(|b| **b <= coarsest) {
            best = fold(bars, *b, t0, zone);
            bucket = *b;
            if best.len() as i32 * MIN_BAR <= plot_w {
                break;
            }
        }
    }
    (best, bucket)
}

/// Which bucket of size `bucket_s` the local instant `local` (seconds on the zone's clock) is in:
/// `floor(local / bucket_s)`, except a week (cut on Monday) and a calendar month (`year * 12 + month`).
#[cfg(any(feature = "ultra", test))]
fn bucket_key(local: f64, bucket_s: f64) -> i64 {
    if bucket_s >= MONTH_S - 1.0 {
        let (y, m, _) = civil_from_days(((local + BIAS_S) / DAY_S).floor() as i64);
        y * 12 + (m as i64 - 1)
    } else if bucket_s == WEEK_S {
        // Day 0 (1970-01-01) was a Thursday, so Monday is day 4 and weeks turn over at 7k - 3.
        let days = ((local + BIAS_S) / DAY_S).floor() as i64;
        (days + 3).div_euclid(7)
    } else if bucket_s >= DAY_S {
        ((local + BIAS_S) / bucket_s).floor() as i64
    } else {
        (local / bucket_s).floor() as i64
    }
}

/// The local instant a bucket starts at: the inverse of [`bucket_key`] on the boundary itself.
#[cfg(any(feature = "ultra", test))]
fn bucket_start(key: i64, bucket_s: f64) -> f64 {
    if bucket_s >= MONTH_S - 1.0 {
        days_from_civil(key.div_euclid(12), key.rem_euclid(12) as u32 + 1, 1) as f64 * DAY_S
    } else if bucket_s == WEEK_S {
        (key * 7 - 3) as f64 * DAY_S
    } else {
        key as f64 * bucket_s
    }
}

/// Fold bars into `bucket_s`-second candles: the open of the first bar in a bucket, the extreme high
/// and low of all of them, the close of the last, the volumes added. Buckets are cut on the UTC clock
/// (`t0` is the absolute time of `dt == 0`), shifted by `tz_offset_s` so a +05:30 zone gets its
/// candles on local half-hours (0 is the UTC clock, and the output is then exactly what it was before
/// zones), not from the first bar and not by counting bars: a day that opens at 13:31 still has its
/// five-minute candles start at 13:30, which is what the time axis labels say, and a break in the
/// session stays a gap instead of being papered over. A day is cut on local midnight, a week
/// ([`WEEK_S`]) on local Monday 00:00, a month ([`MONTH_S`]) on the 1st.
#[cfg(any(feature = "ultra", test))]
pub(crate) fn fold(bars: &[Bar], bucket_s: f64, t0: f64, tz: impl Into<Zone>) -> Vec<Bar> {
    let zone = tz.into();
    let mut out: Vec<Bar> = Vec::new();
    let mut key: Option<i64> = None;
    for b in bars {
        // Each bar is read on the clock in force at its own instant; a bucket starts on the clock of
        // the bar that opened it.
        let tz = zone.at(t0 + b.dt as f64) as f64;
        let k = bucket_key(t0 + b.dt as f64 + tz, bucket_s);
        if key == Some(k) {
            if let Some(last) = out.last_mut() {
                last.h = last.h.max(b.h);
                last.l = last.l.min(b.l);
                last.c = b.c;
                last.v += b.v;
                continue;
            }
        }
        key = Some(k);
        out.push(Bar { dt: (bucket_start(k, bucket_s) - tz - t0) as f32, o: b.o, h: b.h, l: b.l, c: b.c, v: b.v });
    }
    out
}

/// Days since 1970-01-01 of the civil date `y-m-d` (proleptic Gregorian; `m` 1..=12).
pub(crate) fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Seconds since 1970-01-01 00:00 of the civil time `y-m-d h:mi:s`, read as if it were UTC: the
/// difference of a local and a UTC reading of one instant is that instant's offset.
pub(crate) fn civil_secs(y: i64, m: u32, d: u32, h: u32, mi: u32, s: u32) -> i64 {
    days_from_civil(y, m, d) * 86_400 + h as i64 * 3_600 + mi as i64 * 60 + s as i64
}

/// The civil date `(year, month 1..=12, day 1..=31)` of `days` since 1970-01-01.
pub(crate) fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + (m <= 2) as i64, m, d)
}

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// The date forms the axis and the legend use.
#[cfg_attr(not(feature = "ultra"), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateStyle {
    /// `Nov 12`
    DayMonth,
    /// `Oct`
    Month,
    /// `2025`
    Year,
    /// `Nov 12 2026`
    Full,
}

/// The local date of the absolute time `t` (UTC seconds) on the clock `tz_offset_s` east of UTC.
pub fn date_label(t: f64, tz_offset_s: i32, style: DateStyle) -> String {
    let (y, m, d) = civil_from_days(((t + tz_offset_s as f64) / DAY_S).floor() as i64);
    let mon = MONTHS[(m as usize - 1).min(11)];
    match style {
        DateStyle::DayMonth => format!("{mon} {d}"),
        DateStyle::Month => mon.to_string(),
        DateStyle::Year => y.to_string(),
        DateStyle::Full => format!("{mon} {d} {y}"),
    }
}

/// The local calendar day number (days since 1970-01-01) of `t`; two instants on the same local
/// date have the same number.
#[cfg(any(feature = "ultra", test))]
pub fn local_day(t: f64, tz_offset_s: i32) -> i64 {
    ((t + tz_offset_s as f64) / DAY_S).floor() as i64
}

/// Is a series of `bar_s` seconds a bar made of trading DAYS (daily bars or longer) rather than of
/// instants? The same 5 % tolerance as the bucket ladder.
#[cfg(any(feature = "ultra", test))]
pub fn daily(bar_s: f64) -> bool {
    bar_s >= DAY_S * 0.95
}

/// The clock offset a series' buckets, axis and legend are read on.
///
/// Intraday bars are instants and are read on the viewer's clock (`tz_offset_s`). A daily or longer
/// bar is a trading day, stamped at midnight on its exchange's clock. That instant is within 12 hours
/// of the UTC midnight of the same calendar date wherever the exchange is (UTC-12 to UTC+12), so read
/// 12 hours east of UTC it comes out as the exchange's own date for every viewer. Read on the
/// viewer's clock instead, every candle would be dated a day early for anyone west of the exchange
/// (a Tokyo session seen from Manila, a New York one from Los Angeles) and weeks would be cut on the
/// wrong day. The midnight stamp is an assumption, unverified live: `--probe` prints the stamps.
#[cfg(test)]
pub fn date_zone(bar_s: f64, tz_offset_s: i32) -> i32 {
    if daily(bar_s) {
        43_200
    } else {
        tz_offset_s
    }
}

/// [`date_zone`] for a viewer clock that may change inside the series.
#[cfg(any(feature = "ultra", test))]
pub fn date_zone_of(bar_s: f64, viewer: Zone) -> Zone {
    if daily(bar_s) { Zone::fixed(43_200) } else { viewer }
}

/// Axis ticks for candles of a day or more: `(candle index, label)` at each candle that starts a new
/// local month, labelled `Oct` (`2026` for a January, which starts a year). When the month labels
/// would not fit (two consecutive ticks closer than the widest label plus `gap_px`, with candles
/// `step_px` apart and `width` measuring a label), only year starts are labelled (`2025`), thinned
/// from the left so no two are closer than their width plus `gap_px`. With fewer than two ticks
/// either way (a one-month window) it falls back to `Nov 12` style labels on candles spaced as far
/// as the labels need. Never labels index 0 as a month start. Candle starts may be a few seconds
/// early (f32); the date is read 30 s later.
#[cfg(any(feature = "ultra", test))]
pub fn date_ticks(bars: &[Bar], t0: f64, tz_offset_s: i32, step_px: i32, width: &dyn Fn(&str) -> i32, gap_px: i32) -> Vec<(usize, String)> {
    let ymd = |i: usize| civil_from_days(local_day(bars[i].t(t0) + BIAS_S, tz_offset_s));
    // Keep a tick only when it clears the previous kept one.
    let thin = |cands: Vec<(usize, String)>| -> Vec<(usize, String)> {
        let mut out: Vec<(usize, String)> = Vec::new();
        for (i, label) in cands {
            let clear = out.last().is_none_or(|(j, prev)| {
                ((i - j) as i32 * step_px) >= width(prev).max(width(&label)) + gap_px
            });
            if clear {
                out.push((i, label));
            }
        }
        out
    };
    let mut months = Vec::new();
    let mut years = Vec::new();
    #[allow(clippy::needless_range_loop)] // `i` also names the candle in the result
    for i in 1..bars.len() {
        let ((py, pm, _), (y, m, _)) = (ymd(i - 1), ymd(i));
        if (y, m) != (py, pm) {
            let t = bars[i].t(t0) + BIAS_S;
            months.push((i, date_label(t, tz_offset_s, if m == 1 { DateStyle::Year } else { DateStyle::Month })));
        }
        if y != py {
            years.push((i, date_label(bars[i].t(t0) + BIAS_S, tz_offset_s, DateStyle::Year)));
        }
    }
    let kept = thin(months.clone());
    if kept.len() == months.len() && months.len() >= 2 {
        return kept;
    }
    let yearly = thin(years);
    if yearly.len() >= 2 {
        return yearly;
    }
    if months.len() >= 2 {
        return kept;
    }
    thin((0..bars.len()).map(|i| (i, date_label(bars[i].t(t0) + BIAS_S, tz_offset_s, DateStyle::DayMonth))).collect())
}

/// Split a plot into the price plot and, when `has_volume`, a volume strip under it: the strip is the
/// bottom fifth of `plot`'s height, the price plot is the rest above it, and `gap_px` pixels are left
/// between them. Without volume the price plot is `plot` itself and there is no strip, so a series
/// with no volume lays out exactly as before volume existed. A plot too short for both (a strip
/// under 4 px, or a price plot under 3 times the strip) gets no strip.
#[cfg(any(feature = "ultra", test))]
pub fn split_plot(plot: Rect, has_volume: bool, gap_px: i32) -> (Rect, Option<Rect>) {
    let h = plot.bottom - plot.top;
    let strip = h / 5;
    if !has_volume || strip < 4 || h - strip - gap_px < 3 * strip {
        return (plot, None);
    }
    let price = Rect { bottom: plot.bottom - strip - gap_px, ..plot };
    (price, Some(Rect { top: plot.bottom - strip, ..plot }))
}

/// The pixel height of a volume bar: 0 for `v` that is not positive and finite (or `max` that is
/// not), at least 1 for any positive volume, at most `strip_h`, linear in between.
#[cfg(any(feature = "ultra", test))]
pub fn volume_px(v: f32, max: f32, strip_h: i32) -> i32 {
    if !(v > 0.0 && v.is_finite() && max > 0.0 && max.is_finite()) || strip_h < 1 {
        return 0;
    }
    (((v / max) as f64 * strip_h as f64).round() as i32).clamp(1, strip_h)
}

/// The header's name for a candle size: `1 m` .. `1 h`, `4 h`, `1 d`, `1 w`, `1 mo`.
#[cfg(any(feature = "ultra", test))]
pub fn bucket_name(bucket_s: f64) -> &'static str {
    match bucket_s as i64 {
        60 => "1 m",
        300 => "5 m",
        900 => "15 m",
        1_800 => "30 m",
        3_600 => "1 h",
        14_400 => "4 h",
        86_400 => "1 d",
        604_800 => "1 w",
        b if b >= MONTH_S as i64 - 1 => "1 mo",
        _ => "1 h",
    }
}

/// Does a pane at candles of `bucket_s` mark session breaks? Only for candles shorter than a day:
/// every weekend is not a break.
#[cfg(any(feature = "ultra", test))]
pub fn marks_breaks(bucket_s: f64) -> bool {
    bucket_s < DAY_S
}

/// What the legend names a candle with: the date alone for candles of a day or more, the clock alone
/// on the 1D pane (`is_1d`), date and clock on the other intraday ranges.
#[cfg(any(feature = "ultra", test))]
pub fn stamp_for(is_1d: bool, bucket_s: f64) -> Stamp {
    if bucket_s >= DAY_S {
        Stamp::Day
    } else if is_1d {
        Stamp::Clock
    } else {
        Stamp::DayClock
    }
}

/// HH:MM on the clock `tz_offset_s` seconds east of UTC, for the absolute time `t` (UTC seconds).
/// Wraps at midnight in both directions. Offset 0 is plain UTC, as before zones existed.
pub(crate) fn clock(t: f64, tz_offset_s: i32) -> String {
    let m = ((((t as i64) + tz_offset_s as i64) % 86_400) + 86_400) % 86_400 / 60;
    format!("{:02}:{:02}", m / 60, m % 60)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_of_minutes_folds_into_candles_that_read() {
        let bars: Vec<Bar> = (0..390)
            .map(|i| {
                let o = 100.0 + (i as f32 % 7.0);
                Bar { dt: (i * 60) as f32, o, h: o + 1.0, l: o - 1.0, c: o + 0.5, v: 0.0 }
            })
            .collect();
        // 390 bars in 650 px is 1.6 px a bar: fold to five minutes, 78 of them at 8 px.
        let (folded, bucket) = fitted(&bars, 650, 0.0, 0);
        assert_eq!(bucket, 300.0);
        assert_eq!(folded.len(), 78);
        // Open from the first bar of the bucket, extremes across the bucket, close from the last.
        assert_eq!(folded[0].o, bars[0].o);
        assert_eq!(folded[0].c, bars[4].c);
        assert_eq!(folded[0].h, bars[0..5].iter().fold(f32::MIN, |m, b| m.max(b.h)));
        assert_eq!(folded[0].l, bars[0..5].iter().fold(f32::MAX, |m, b| m.min(b.l)));
        // A pane wide enough for the minute keeps the minute.
        let (fine, b1) = fitted(&bars, 2_000, 0.0, 0);
        assert_eq!((b1, fine.len()), (60.0, 390));
    }

    #[test]
    fn a_break_in_the_session_is_not_closed_by_folding() {
        let bars = vec![
            Bar { dt: 0.0, o: 1.0, h: 1.0, l: 1.0, c: 1.0, v: 0.0 },
            Bar { dt: 60.0, o: 1.0, h: 1.0, l: 1.0, c: 1.0, v: 0.0 },
            // An hour later: the market was shut, and five-minute buckets must not merge across it.
            Bar { dt: 3_660.0, o: 2.0, h: 2.0, l: 2.0, c: 2.0, v: 0.0 },
        ];
        let folded = fold(&bars, 300.0, 0.0, 0);
        assert_eq!(folded.len(), 2);
        assert_eq!((folded[0].c, folded[1].o), (1.0, 2.0));
    }

    #[test]
    fn candles_start_on_the_utc_clock_even_when_the_day_opens_off_it() {
        // A session that opens at 13:31:00 UTC: `dt` counts from there, `t0` places it on the clock.
        let t0 = 13.0 * 3_600.0 + 31.0 * 60.0 + 86_400.0 * 20_000.0;
        let bars: Vec<Bar> = (0..14)
            .map(|i| Bar { dt: (i * 60) as f32, o: i as f32, h: i as f32 + 1.0, l: i as f32 - 1.0, c: i as f32, v: 0.0 })
            .collect();
        let folded = fold(&bars, 300.0, t0, 0);
        // 13:31-13:34 | 13:35-13:39 | 13:40-13:44: three candles, cut at :30 / :35 / :40, not at :31.
        assert_eq!(folded.len(), 3);
        for b in &folded {
            assert_eq!(((t0 + b.dt as f64) % 300.0).abs(), 0.0, "bucket starts on a five-minute boundary");
        }
        assert_eq!(clock(folded[0].t(t0), 0), "13:30");
        assert_eq!(clock(folded[1].t(t0), 0), "13:35");
        // The first candle holds only the four minutes the session actually traded.
        assert_eq!(folded[0].o, bars[0].o);
        assert_eq!(folded[0].c, bars[3].c);
    }

    #[test]
    fn candles_are_whole_pixels_with_the_wick_in_the_middle() {
        for dpi in [96, 120, 144, 192] {
            for plot_w in [296, 400, 650, 720, 1_200, 2_000] {
                for n in [1, 4, 8, 24, 78, 96, 390] {
                    let (step, body, wick) = candle_metrics(plot_w, n, dpi);
                    assert!(step >= 1 && body >= 1 && wick >= 1);
                    // Same parity all round: the wick is the middle pixel of the body and the slot.
                    assert_eq!(body % 2, 1, "dpi {dpi} w {plot_w} n {n}: body {body} not odd");
                    assert_eq!(wick % 2, 1, "wick {wick} not odd");
                    assert!(body <= step, "a body wider than its slot overlaps the next candle");
                    if step >= MIN_BAR {
                        assert_eq!(step % 2, 1, "step {step} not odd");
                        assert!(body < step, "candles that fit keep a gap between bodies");
                        assert!(n * step <= plot_w, "{n} candles of {step}px overflow {plot_w}");
                    }
                }
            }
        }
    }

    #[test]
    fn gridlines_land_on_round_prices() {
        // The case from the screenshot: S&P over 6,655 .. 6,733 used to grid at 6,709.47 / 6,686.35.
        let (ticks, decimals) = nice_ticks(6_655.0, 6_733.0, 4);
        assert_eq!(ticks, [6_660.0, 6_680.0, 6_700.0, 6_720.0]);
        assert_eq!(decimals, 0);
        // A narrow range steps in quarters and says so in the label.
        let (q, d) = nice_ticks(0.0, 1.0, 4);
        assert_eq!((q.len(), d), (5, 2));
        assert!((q[1] - 0.25).abs() < 1e-12 && (q[4] - 1.0).abs() < 1e-12);
        // Spot gold: two decimals only when the step needs them.
        let (g, gd) = nice_ticks(4_150.0, 4_162.0, 4);
        assert!(g.iter().all(|v| *v >= 4_150.0 && *v <= 4_162.0), "{g:?}");
        assert_eq!(gd, 0, "a 2-dollar step prints whole dollars");
        // Nothing to grid: no span, no ticks, and no panic.
        assert_eq!(nice_ticks(5.0, 5.0, 4).0.len(), 0);
        assert_eq!(nice_ticks(f64::NAN, 1.0, 4).0.len(), 0);
    }

    #[test]
    fn time_ticks_are_round_clock_times_that_do_not_collide() {
        // Five-minute candles 9 px wide: 0.03 px a second, so an hourly tick is ~108 px apart.
        assert_eq!(tick_interval(9.0 / 300.0, 80.0), 3_600.0);
        // A wide pane of one-minute candles can afford every quarter hour.
        assert_eq!(tick_interval(15.0 / 60.0, 80.0), 900.0);
        // A hopelessly narrow one falls back to a day rather than dividing by nothing.
        assert_eq!(tick_interval(0.0, 80.0), 86_400.0);
        // The clock labels are what they say, in UTC, wrapping past midnight.
        assert_eq!(clock(13.0 * 3_600.0, 0), "13:00");
        assert_eq!(clock(86_400.0 + 30.0 * 60.0, 0), "00:30");
    }

    fn lay() -> Layout {
        // 40 candles of a 7 px slot in a 280 x 100 plot at (20, 50); window 100..200.
        Layout {
            pane: Rect::new(10, 10, 400, 200),
            plot: Rect::new(20, 50, 300, 150),
            step: 7,
            body: 5,
            wick: 1,
            bars: 40,
            lo: 100.0,
            hi: 200.0,
            bucket_s: 300.0,
            zone_btn: Rect::new(60, 12, 100, 28),
            tabs: [Rect::default(); 6],
            vol: None,
            cross: None,
            aim: None,
        }
    }

    /// Three days of half-hour bars from 2026-03-28 00:00 UTC (a Saturday), on a made-up zone that is
    /// UTC+1 until 2026-03-29 02:00 UTC and UTC+2 after (a spring-forward in the middle of the series).
    fn across_a_change() -> (Vec<Bar>, f64, Zone) {
        let t0 = days_from_civil(2026, 3, 28) as f64 * DAY_S;
        let change = t0 + DAY_S + 2.0 * 3_600.0;
        let bars = (0..144).map(|i| bar(i as f32 * 1_800.0, 1.0, 1.0, 1.0, 1.0)).collect();
        (bars, t0, Zone { before: 3_600, change_at: change, after: 7_200 })
    }

    #[test]
    fn a_fold_across_a_clock_change_cuts_each_day_on_its_own_local_midnight() {
        let (bars, t0, zone) = across_a_change();
        let days = fold(&bars, DAY_S, t0, zone);
        // The window holds the local 28th, 29th, 30th and the first hour of the 31st; the 30th
        // starts at 22:00 UTC on the 29th (at +2), an hour earlier than a +1 midnight would.
        let starts: Vec<f64> = days.iter().map(|d| d.t(t0)).collect();
        assert_eq!(days.len(), 4, "{starts:?}");
        for d in &days {
            let t = d.t(t0);
            let local = t + zone.at(t) as f64;
            assert_eq!(local.rem_euclid(DAY_S), 0.0, "a candle starts on its own local midnight, got {}", clock(t, zone.at(t)));
        }
        // The old way, one offset for the whole series, cuts the second midnight an hour late.
        let one = fold(&bars, DAY_S, t0, zone.before);
        let bad = one.iter().any(|d| {
            let t = d.t(t0);
            (t + zone.at(t) as f64).rem_euclid(DAY_S) != 0.0
        });
        assert!(bad, "one offset puts a post-change candle off its local midnight");
        // The bars on each side keep their own local hour in the legend.
        let hour = |i: usize| readout_with(&bars[i], t0, zone, &|v| format!("{v}"), true, Stamp::Clock);
        let (i_before, i_after) = (2 * 24 - 4, 2 * 24 + 6); // 22:00 UTC on the 28th, 03:00 UTC on the 29th
        assert!(hour(i_before).starts_with("23:00"), "{}", hour(i_before));
        assert!(hour(i_after).starts_with("05:00"), "{}", hour(i_after));
    }

    #[test]
    fn zone_spanning_finds_the_change_to_the_minute() {
        let (_, _, zone) = across_a_change();
        let rule = |t: f64| zone.at(t);
        let found = Zone::spanning(zone.change_at - 3.0 * DAY_S, zone.change_at + 3.0 * DAY_S, &rule);
        assert_eq!((found.before, found.after), (3_600, 7_200));
        assert!((found.change_at - zone.change_at).abs() <= 60.0, "{} vs {}", found.change_at, zone.change_at);
        // No change inside the window: fixed, and the offset is asked for twice only.
        let calls = std::cell::Cell::new(0);
        let flat = Zone::spanning(0.0, DAY_S, &|_| { calls.set(calls.get() + 1); 3_600 });
        assert_eq!((flat, calls.get()), (Zone::fixed(3_600), 2));
        assert_eq!(Zone::spanning(5.0, 5.0, &|_| 0), Zone::fixed(0));
        assert_eq!(civil_secs(1970, 1, 2, 1, 1, 1), 86_400 + 3_661);
    }

    #[test]
    fn y_of_a_non_finite_price_stays_inside_the_plot() {
        let l = lay();
        for p in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let y = l.y_of(p);
            assert!(y >= l.plot.top - (1 << 24) && y <= l.plot.bottom + (1 << 24), "{p}: {y}");
        }
        let y = l.y_of(f64::NAN);
        assert!(l.plot.contains(l.plot.left, y), "NaN lands at {y}, plot {:?}", l.plot);
        // Finite prices keep their old, unclamped meaning.
        assert_eq!(l.y_of(100.0), l.plot.bottom);
        assert_eq!(l.y_of(200.0), l.plot.top);
        assert!(l.y_of(250.0) < l.plot.top);
    }

    #[test]
    fn no_candle_lies_past_the_plots_right_edge() {
        // 5D at one-hour candles (120 of them) in the narrowest pane the painter draws (a 40 px plot).
        let hours: Vec<Bar> = (0..120).map(|i| bar((i * 3_600) as f32, 1.0, 2.0, 0.5, 1.5)).collect();
        for dpi in [96, 120, 144, 192] {
            for plot_w in [40, 61, 100, 250] {
                let kept = newest_that_fit(hours.clone(), plot_w, dpi);
                let l = layout_for(plot_w, kept.len(), dpi);
                assert!(!kept.is_empty());
                let last = l.x_of(kept.len() - 1);
                assert!(last + l.step / 2 < l.plot.right + 1 && last < l.plot.right, "dpi {dpi} w {plot_w}: last wick {last}, right {}", l.plot.right);
                assert_eq!(kept.last().map(|b| b.dt), hours.last().map(|b| b.dt), "the newest stays");
            }
        }
        // Bars that already fit are left alone.
        assert_eq!(newest_that_fit(hours[..5].to_vec(), 400, 96).len(), 5);
    }

    #[test]
    fn index_at_inverts_x_of() {
        let l = lay();
        for i in 0..l.bars {
            assert_eq!(l.index_at(l.x_of(i)), Some(i));
            // Anywhere in the slot is the same candle.
            assert_eq!(l.index_at(l.plot.left + i as i32 * l.step), Some(i));
            assert_eq!(l.index_at(l.plot.left + (i as i32 + 1) * l.step - 1), Some(i));
        }
        assert_eq!(l.index_at(l.plot.left - 1), None);
        assert_eq!(l.index_at(l.plot.left + l.bars as i32 * l.step), None, "the open edge is no candle");
        assert_eq!(Layout { bars: 0, ..l }.index_at(l.plot.left), None);
    }

    #[test]
    fn price_at_inverts_y_of_within_a_pixel() {
        let l = lay();
        let per_px = (l.hi - l.lo) / (l.plot.bottom - l.plot.top) as f64;
        for p in [100.0, 112.5, 150.0, 163.3, 199.9, 200.0] {
            let back = l.price_at(l.y_of(p)).unwrap();
            assert!((back - p).abs() <= per_px, "{p} came back as {back}");
        }
        assert_eq!(l.y_of(100.0), l.plot.bottom);
        assert_eq!(l.y_of(200.0), l.plot.top);
        assert_eq!(l.price_at(l.plot.top - 1), None);
        assert_eq!(l.price_at(l.plot.bottom + 1), None);
    }

    #[test]
    fn alert_levels_are_lines_inside_and_markers_outside() {
        let l = lay();
        let m = level_marks(&l, &[150.0, 260.0, 230.0]);
        assert_eq!(m.lines, vec![(150.0, l.y_of(150.0))]);
        assert_eq!(m.above, Some((230.0, 2)), "the nearest above, and how many");
        assert_eq!(m.below, None);
        // The window's own ends are lines, at the bottom and top of the plot.
        let e = level_marks(&l, &[100.0, 200.0]);
        assert_eq!(e.lines, vec![(100.0, l.plot.bottom), (200.0, l.plot.top)]);
        assert_eq!((e.above, e.below), (None, None));
        // One tick below the window is a bottom marker and no line.
        let b = level_marks(&l, &[99.0]);
        assert!(b.lines.is_empty());
        assert_eq!(b.below, Some((99.0, 1)));
        // Levels that cannot trip are skipped, the rest are kept.
        let s = level_marks(&l, &[f64::NAN, f64::INFINITY, 0.0, -150.0, 150.0]);
        assert_eq!(s.lines, vec![(150.0, l.y_of(150.0))]);
        assert_eq!((s.above, s.below), (None, None));
        assert_eq!(level_marks(&l, &[]), LevelMarks::default());
        // The lines keep the order given, not the price order.
        let o = level_marks(&l, &[180.0, 120.0]);
        assert_eq!(o.lines.iter().map(|(p, _)| *p).collect::<Vec<_>>(), [180.0, 120.0]);
    }

    #[test]
    fn the_pointer_is_a_bar_and_a_quantised_row_or_nothing() {
        let l = lay();
        let a = l.pointer_at(l.x_of(3), 71, 2).unwrap();
        let b = l.pointer_at(l.x_of(3) + 1, 70, 2).unwrap();
        assert_eq!(a, b, "one band, one pointer: no repaint");
        assert_eq!((a.bar, a.y), (3, 70));
        assert_ne!(Some(a), l.pointer_at(l.x_of(3), 72, 2));
        assert_eq!(l.pointer_at(l.x_of(3), l.plot.top - 1, 2), None, "above the plot");
        assert_eq!(l.pointer_at(l.x_of(3), l.plot.bottom, 2), None, "bottom is exclusive");
        assert_eq!(l.pointer_at(l.plot.right + 50, 70, 2), None, "past the last candle");
        assert_eq!(l.pointer_at(l.x_of(3), 71, 0).map(|p| p.y), Some(71), "quant < 1 is 1");
    }

    fn bar(dt: f32, o: f32, h: f32, l: f32, c: f32) -> Bar {
        Bar { dt, o, h, l, c, v: 0.0 }
    }

    fn two_decimals(v: f64) -> String {
        format!("{v:.2}")
    }

    /// The same shape as `a_day_of_minutes_folds_into_candles_that_read`: 390 one-minute bars.
    fn minute_day() -> Vec<Bar> {
        (0..390)
            .map(|i| {
                let o = 100.0 + (i as f32 % 7.0);
                bar((i * 60) as f32, o, o + 1.0, o - 1.0, o + 0.5)
            })
            .collect()
    }

    /// The fold as it was before zones existed: buckets cut on the UTC clock and nothing else.
    fn fold_before_zones(bars: &[Bar], bucket_s: f64, t0: f64) -> Vec<Bar> {
        let mut groups: Vec<(f64, Vec<&Bar>)> = Vec::new();
        for b in bars {
            let k = ((t0 + b.dt as f64) / bucket_s).floor();
            match groups.last_mut() {
                Some((gk, g)) if *gk == k => g.push(b),
                _ => groups.push((k, vec![b])),
            }
        }
        groups
            .iter()
            .map(|(k, g)| Bar {
                dt: (k * bucket_s - t0) as f32,
                o: g[0].o,
                h: g.iter().fold(f32::MIN, |m, b| m.max(b.h)),
                l: g.iter().fold(f32::MAX, |m, b| m.min(b.l)),
                c: g[g.len() - 1].c,
                v: g.iter().map(|b| b.v).sum(),
            })
            .collect()
    }

    #[test]
    fn a_reference_outside_the_window_is_not_drawn() {
        let (lo, hi) = (100.0, 200.0);
        assert_eq!(in_window(Some(150.0), lo, hi), Some(150.0));
        assert_eq!(in_window(Some(lo), lo, hi), Some(lo), "the lower end is inside");
        assert_eq!(in_window(Some(hi), lo, hi), Some(hi), "the upper end is inside");
        assert_eq!(in_window(Some(99.99), lo, hi), None);
        assert_eq!(in_window(Some(200.01), lo, hi), None);
        assert_eq!(in_window(None, lo, hi), None);
        assert_eq!(in_window(Some(f64::NAN), lo, hi), None);
        assert_eq!(in_window(Some(f64::INFINITY), lo, hi), None);
        assert_eq!(in_window(Some(f64::NEG_INFINITY), lo, hi), None);
        for p in [lo, 150.0, hi] {
            assert_eq!(in_window(Some(p), hi, lo), None, "an inverted window holds no price");
        }
    }

    #[test]
    fn positive_drops_zero_and_non_finite() {
        assert_eq!(positive(Some(0.0)), None);
        assert_eq!(positive(Some(-0.0)), None);
        assert_eq!(positive(Some(-1.0)), None);
        assert_eq!(positive(Some(f64::NAN)), None);
        assert_eq!(positive(Some(f64::INFINITY)), None);
        assert_eq!(positive(Some(0.01)), Some(0.01));
        assert_eq!(positive(None), None);
    }

    #[test]
    fn gaps_mark_the_candle_after_a_session_break() {
        let at = |dts: &[f32]| -> Vec<Bar> { dts.iter().map(|d| bar(*d, 1.0, 1.0, 1.0, 1.0)).collect() };
        assert_eq!(gaps(&at(&[0.0, 300.0, 600.0, 4_200.0, 4_500.0]), 300.0), vec![3]);
        // Exactly 1.5 buckets later is not a break; a little more is.
        assert!(gaps(&at(&[0.0, 450.0]), 300.0).is_empty());
        assert_eq!(gaps(&at(&[0.0, 451.0]), 300.0), vec![1]);
        // A contiguous day has none.
        let contiguous: Vec<f32> = (0..100).map(|i| i as f32 * 300.0).collect();
        assert!(gaps(&at(&contiguous), 300.0).is_empty());
        // Empty input, one bar, and a bucket that cannot mean anything: nothing, and no panic.
        assert!(gaps(&[], 300.0).is_empty());
        assert!(gaps(&at(&[0.0]), 300.0).is_empty());
        let breaks = at(&[0.0, 300.0, 4_200.0]);
        for bucket in [0.0, -300.0, f64::NAN, f64::INFINITY] {
            assert!(gaps(&breaks, bucket).is_empty(), "bucket {bucket}");
        }
        // Two breaks come back in order.
        assert_eq!(gaps(&at(&[0.0, 300.0, 3_000.0, 3_300.0, 9_000.0]), 300.0), vec![2, 4]);
        // A day with an hour missing: the raw minutes break once, and so does the folded day, at the
        // same candle.
        let holed: Vec<Bar> = (0..390)
            .filter(|i| !(120..180).contains(i))
            .map(|i| bar((i * 60) as f32, 100.0, 100.0, 100.0, 100.0))
            .collect();
        assert_eq!(gaps(&holed, 60.0), vec![120]);
        let folded = fold(&holed, 300.0, 0.0, 0);
        assert_eq!(folded.len(), 66);
        assert_eq!(gaps(&folded, 300.0), vec![24]);
    }

    #[test]
    fn a_candles_change_is_close_over_open() {
        let c = |o: f32, close: f32| bar(0.0, o, o.max(close), o.min(close), close);
        assert!((bar_change_pct(&c(100.0, 101.0)).unwrap() - 1.0).abs() < 1e-9);
        assert!((bar_change_pct(&c(100.0, 99.0)).unwrap() + 1.0).abs() < 1e-9);
        assert_eq!(bar_change_pct(&c(100.0, 100.0)), Some(0.0));
        assert_eq!(bar_change_pct(&c(0.0, 5.0)), None, "a zero open has no change");
        assert_eq!(bar_change_pct(&c(-0.0, 5.0)), None, "nor has a negative zero open");
        assert_eq!(bar_change_pct(&c(f32::NAN, 5.0)), None);
        assert_eq!(bar_change_pct(&c(f32::INFINITY, 5.0)), None);
        assert_eq!(bar_change_pct(&c(100.0, f32::NAN)), None, "a NaN close gives no change either");
    }

    #[test]
    fn the_readout_names_time_ohlc_and_change() {
        let t0 = 20_000.0 * 86_400.0 + 13.0 * 3_600.0 + 35.0 * 60.0;
        let b = bar(0.0, 4_150.2, 4_151.0, 4_149.5, 4_150.8);
        assert_eq!(
            readout(&b, t0, 0, &two_decimals, false),
            "13:35  O 4150.20  H 4151.00  L 4149.50  C 4150.80  +0.01%"
        );
        assert!(readout(&b, t0, 19_800, &two_decimals, false).starts_with("19:05  O 4150.20"));
        // A falling candle takes a minus; a flat one reads +0.00%.
        let falling = bar(0.0, 100.0, 100.0, 98.7, 98.7);
        assert_eq!(
            readout(&falling, t0, 0, &two_decimals, false),
            "13:35  O 100.00  H 100.00  L 98.70  C 98.70  -1.30%"
        );
        let flat = bar(0.0, 100.0, 100.0, 100.0, 100.0);
        assert!(readout(&flat, t0, 0, &two_decimals, false).ends_with("  C 100.00  +0.00%"));
        // A zero open has no change: no percent and no trailing spaces.
        let no_open = bar(0.0, 0.0, 5.0, 0.0, 5.0);
        let line = readout(&no_open, t0, 0, &two_decimals, false);
        assert!(!line.contains('%') && line.ends_with("C 5.00"), "{line}");
        // A NaN close shows as NaN and no change.
        let nan_close = bar(0.0, 100.0, 100.0, 100.0, f32::NAN);
        assert!(!readout(&nan_close, t0, 0, &two_decimals, false).contains('%'));
    }

    #[test]
    fn the_compact_readout_keeps_time_close_and_change() {
        let t0 = 20_000.0 * 86_400.0 + 13.0 * 3_600.0 + 35.0 * 60.0;
        let b = bar(0.0, 4_150.2, 4_151.0, 4_149.5, 4_150.8);
        let full = readout(&b, t0, 0, &two_decimals, false);
        let compact = readout(&b, t0, 0, &two_decimals, true);
        assert_eq!(compact, "13:35  C 4150.80  +0.01%");
        assert!(compact.len() < full.len());
        assert!(!compact.contains(" O ") && !compact.contains(" H ") && !compact.contains(" L "));
        assert!(readout(&b, t0, 19_800, &two_decimals, true).starts_with("19:05  C 4150.80"));
        // No change to show: time and close only.
        let no_open = bar(0.0, 0.0, 5.0, 0.0, 5.0);
        assert_eq!(readout(&no_open, t0, 0, &two_decimals, true), "13:35  C 5.00");
    }

    #[test]
    fn folding_lands_candles_on_local_boundaries() {
        let t0 = 20_000.0 * 86_400.0; // 00:00 UTC
        // Bar i opens at i, so a candle's open and close name its first and last bar.
        let bars: Vec<Bar> = (0..300)
            .map(|i| {
                let v = i as f32;
                bar(v * 60.0, v, v + 0.5, v - 0.5, v)
            })
            .collect();
        // +05:30: the day starts at 05:30 local. The first candle is 05:00 and holds only 30 bars.
        let plus = fold(&bars, 3_600.0, t0, 19_800);
        assert_eq!(plus.len(), 6, "05, 06, 07, 08, 09 and 10 o'clock");
        assert_eq!(clock(plus[0].t(t0), 19_800), "05:00");
        assert_eq!((plus[0].o, plus[0].c), (0.0, 29.0));
        assert_eq!(plus[1].o, 30.0, "06:00 local is bar 30");
        assert_eq!(clock(plus[5].t(t0), 19_800), "10:00");
        assert_eq!((plus[5].o, plus[5].c), (270.0, 299.0));
        // -03:30: the day starts at 20:30 the evening before. The first candle is 20:00.
        let minus = fold(&bars, 3_600.0, t0, -12_600);
        assert_eq!(minus.len(), 6, "20, 21, 22, 23, 00 and 01 o'clock");
        assert_eq!(clock(minus[0].t(t0), -12_600), "20:00");
        assert_eq!((minus[0].o, minus[0].c), (0.0, 29.0));
        assert_eq!(clock(minus[4].t(t0), -12_600), "00:00");
        assert_eq!(clock(minus[5].t(t0), -12_600), "01:00");
        assert_eq!((minus[5].o, minus[5].c), (270.0, 299.0));
        for (tz, candles) in [(19_800, &plus), (-12_600, &minus)] {
            for b in candles.iter() {
                assert_eq!((t0 + b.dt as f64 + tz as f64) % 3_600.0, 0.0, "zone {tz}");
            }
        }
        // Offset 0 is exactly the output from before zones, on a day that opens off the clock too.
        for start in [t0, t0 + 13.0 * 3_600.0 + 31.0 * 60.0] {
            let day = minute_day();
            for bucket in [300.0, 900.0, 3_600.0] {
                assert_eq!(fold(&day, bucket, start, 0), fold_before_zones(&day, bucket, start), "bucket {bucket}");
            }
        }
    }

    #[test]
    fn the_clock_reads_the_zone_and_wraps_midnight() {
        assert_eq!(clock(13.0 * 3_600.0, 19_800), "18:30");
        assert_eq!(clock(23.0 * 3_600.0, 7_200), "01:00", "wraps forward past midnight");
        assert_eq!(clock(1.0 * 3_600.0, -7_200), "23:00", "wraps back past midnight");
        assert_eq!(clock(0.0, -12_600), "20:30");
        // Offset 0 is the old UTC clock: the edges of the day, and a negative time.
        assert_eq!(clock(0.0, 0), "00:00");
        assert_eq!(clock(86_399.0, 0), "23:59");
        assert_eq!(clock(-60.0, 0), "23:59");
        assert_eq!(clock(86_400.0 * 20_000.0 + 45.0 * 60.0, 0), "00:45");
    }

    #[test]
    fn fitted_with_an_offset_chooses_the_same_bucket() {
        let bars = minute_day();
        let (zero, bucket0) = fitted(&bars, 650, 0.0, 0);
        assert_eq!((bucket0, zero.len()), (300.0, 78));
        let (plus, bucket_plus) = fitted(&bars, 650, 0.0, 19_800);
        assert_eq!(bucket_plus, bucket0);
        // The count can differ by one when the day's first bar falls mid-bucket, never by more.
        assert!((plus.len() as i64 - 78).abs() <= 1, "{}", plus.len());
        // A session that opens at 13:31 UTC and is shown on a half-hour zone: still five-minute candles.
        let t0 = 20_000.0 * 86_400.0 + 13.0 * 3_600.0 + 31.0 * 60.0;
        for tz in [19_800, -12_600, 0] {
            let (candles, bucket) = fitted(&bars, 650, t0, tz);
            assert_eq!(bucket, 300.0, "zone {tz}");
            assert!((candles.len() as i64 - 78).abs() <= 1, "zone {tz}: {}", candles.len());
            for b in &candles {
                assert_eq!((t0 + b.dt as f64 + tz as f64) % 300.0, 0.0, "zone {tz}");
            }
        }
    }

    #[test]
    fn fitting_handles_no_bars_one_bar_and_a_pane_too_narrow_for_anything() {
        // No bars: no candles, and the finest bucket is the default.
        assert_eq!(fitted(&[], 650, 0.0, 0), (Vec::new(), 60.0));
        assert!(fold(&[], 300.0, 0.0, 19_800).is_empty());
        // One bar: one candle, whatever the zone.
        let one = [bar(0.0, 1.0, 2.0, 0.5, 1.5)];
        assert_eq!(fitted(&one, 650, 0.0, -12_600).0.len(), 1);
        assert!(gaps(&fold(&one, 300.0, 0.0, 0), 300.0).is_empty());
        // A pane with no width: nothing fits, so the coarsest bucket is used rather than a comb.
        assert_eq!(fitted(&minute_day(), 0, 0.0, 0).1, 3_600.0);
    }

    #[test]
    fn identical_bars_fold_flat_with_no_break_and_no_change() {
        let flat: Vec<Bar> = (0..390).map(|i| bar((i * 60) as f32, 50.0, 50.0, 50.0, 50.0)).collect();
        let (candles, bucket) = fitted(&flat, 650, 0.0, 0);
        assert_eq!((candles.len(), bucket), (78, 300.0));
        assert!(gaps(&candles, bucket).is_empty());
        for c in &candles {
            assert!(c.o == c.c && c.h == c.l && c.o == 50.0);
            assert_eq!(bar_change_pct(c), Some(0.0));
        }
        assert!(readout(&candles[0], 0.0, 0, &two_decimals, false).ends_with("+0.00%"));
    }

    #[test]
    fn fold_and_fitted_keep_the_same_bucket_for_every_zone_count_scale() {
        // The count decides the bucket: with the same bars, every zone picks the same one.
        for n in [1, 5, 60, 390, 1_000] {
            let bars: Vec<Bar> = (0..n).map(|i| bar((i * 60) as f32, 1.0, 1.0, 1.0, 1.0)).collect();
            let buckets: Vec<f64> = [0, 19_800, -12_600].iter().map(|tz| fitted(&bars, 650, 0.0, *tz).1).collect();
            assert!(buckets.iter().all(|b| *b == buckets[0]), "n {n}: {buckets:?}");
        }
    }

    /// A layout built the way the painter builds one: metrics from `candle_metrics` for `n` candles
    /// across a `plot_w` pixel plot.
    fn layout_for(plot_w: i32, n: usize, dpi: u32) -> Layout {
        let (step, body, wick) = candle_metrics(plot_w, n as i32, dpi);
        Layout {
            pane: Rect::new(0, 0, plot_w + 40, 200),
            plot: Rect::new(20, 50, 20 + plot_w, 150),
            step,
            body,
            wick,
            bars: n,
            lo: 6_655.0,
            hi: 6_733.0,
            bucket_s: 300.0,
            zone_btn: Rect::default(),
            tabs: [Rect::default(); 6],
            vol: None,
            cross: None,
            aim: None,
        }
    }

    /// The painter used to clamp the stored index to the new bar count (`bar.min(n - 1)`); the answer
    /// under the pointer and the one the clamp gives differ as soon as the step changes.
    fn old_aim(p: Pointer, lay: &Layout) -> usize {
        p.bar.min(lay.bars - 1)
    }

    #[test]
    fn a_still_pointer_names_the_candle_under_it_after_the_candles_refold() {
        // Early in a session: 46 one-minute candles, then a feed tick adds the 47th and the step shrinks.
        let before = layout_for(600, 46, 96);
        let after = layout_for(600, 47, 96);
        assert_ne!(before.step, after.step, "the tick changes the step");
        let x = before.x_of(30);
        let p = before.pointer_at(x, 100, 2).unwrap();
        assert_eq!(p.bar, 30);
        let start = |i: usize| 60 * i as i64;
        let now = settle_aim(p, false, &after, start).expect("the pointer is still over a candle");
        assert_eq!(Some(now.bar), after.index_at(x), "the candle under the pointer in the new frame");
        assert_ne!(now.bar, old_aim(p, &after), "the stored index would name another candle");
        // The pointer now sits over empty plot (the list shrank): no crosshair, not the last candle.
        let shrunk = layout_for(600, 10, 96);
        assert_eq!(settle_aim(p, false, &shrunk, start), None);
        assert_eq!(old_aim(p, &shrunk), 9, "the clamp used to pin it to the last candle");
        assert_eq!(settle_aim(p, false, &Layout { bars: 0, ..after }, start), None);
    }

    #[test]
    fn a_keyed_crosshair_stays_on_its_candle_in_time_when_the_candles_refold() {
        // Candle 30 of 46 one-minute candles, then the day folds to five-minute candles.
        let fine = layout_for(600, 46, 96);
        let key = Pointer { bar: 30, y: 100, x: fine.x_of(30), t: None };
        let first = settle_aim(key, true, &fine, |i| 60 * i as i64).unwrap();
        assert_eq!((first.bar, first.t), (30, Some(1_800)), "the first frame records the candle's time");
        let coarse = Layout { bucket_s: 300.0, ..layout_for(600, 12, 96) };
        let at = settle_aim(first, true, &coarse, |i| 300 * i as i64).unwrap();
        assert_eq!(at.bar, 6, "the candle that holds 1800 s, not candle 30 clamped to the last");
        assert_eq!(at.t, Some(1_800));
        assert_eq!(at.x, coarse.x_of(6));
        assert_eq!(old_aim(first, &coarse), 11);
        // Its candle has rolled out of the left edge: the crosshair goes.
        assert_eq!(settle_aim(first, true, &coarse, |i| 300 * i as i64 + 3_600), None);
        // A gap: the time falls after the last candle that starts before it by a whole bucket.
        assert_eq!(settle_aim(first, true, &coarse, |i| 300 * (i as i64).min(2)), None);
    }

    /// A crosshair set by key and one set by the pointer give the same layout index, at every width and
    /// scale, and a keyed one is always inside the plot.
    #[test]
    fn a_keyed_crosshair_and_a_pointer_one_name_the_same_candle() {
        for dpi in [96, 120, 144, 192] {
            for plot_w in [296, 650, 1_200] {
                for n in [1, 8, 78, 390] {
                    let l = layout_for(plot_w, n, dpi);
                    // The painter draws only the candles that fit (`newest_that_fit`).
                    if n as i32 * l.step > plot_w {
                        continue;
                    }
                    let mut at = None;
                    for _ in 0..n + 2 {
                        at = crate::keys::step_candle(at, n, -1);
                        let i = at.unwrap();
                        let keyed = l.pointer_for_bar(i, 6_700.0, 2).unwrap();
                        let by_pointer = l.pointer_at(l.x_of(i), keyed.y, 2).unwrap();
                        assert_eq!(keyed, by_pointer, "dpi {dpi} w {plot_w} n {n} candle {i}");
                        assert_eq!(keyed.bar, i);
                        assert!(l.plot.contains(l.x_of(i), keyed.y));
                    }
                    assert_eq!(at, Some(0), "walking left ends on the oldest candle");
                    assert_eq!(l.pointer_for_bar(n, 6_700.0, 2), None, "past the last candle");
                    // A price off the top or bottom of the window is held inside the plot.
                    assert!(l.pointer_for_bar(0, 1e9, 2).is_some() && l.pointer_for_bar(0, -1e9, 2).is_some());
                }
            }
        }
    }

    /// Zoom is a DPI multiplier (`zoom::effective_dpi`), so P2's `index_at(x_of(i)) == i` must hold at the
    /// effective DPI of every zoom step, on every real DPI.
    #[test]
    fn every_candle_round_trips_at_every_zoom_step() {
        for dpi in [96, 120, 144, 192] {
            for z in crate::zoom::STEPS {
                let eff = crate::zoom::effective_dpi(dpi, z);
                for plot_w in [296, 650, 1_200, 2_000] {
                    for n in [1, 4, 8, 24, 78, 96, 390] {
                        let l = layout_for(plot_w, n, eff);
                        for i in 0..n {
                            assert_eq!(l.index_at(l.x_of(i)), Some(i), "dpi {dpi} zoom {z} ({eff}) w {plot_w} n {n} candle {i}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn every_candle_round_trips_through_x_at_several_widths_and_dpis() {
        for dpi in [96, 120, 144, 192] {
            for plot_w in [296, 400, 650, 720, 1_200, 2_000] {
                for n in [1, 4, 8, 24, 78, 96, 390] {
                    let l = layout_for(plot_w, n, dpi);
                    for i in 0..n {
                        assert_eq!(l.index_at(l.x_of(i)), Some(i), "dpi {dpi} w {plot_w} n {n} candle {i}");
                    }
                    assert_eq!(l.index_at(l.plot.left - 1), None, "one pixel left of the plot");
                    // When the candles fit, the plot's last pixel is the last candle and the next is nothing.
                    if n as i32 * l.step <= plot_w {
                        let end = l.plot.left + n as i32 * l.step;
                        assert_eq!(l.index_at(end - 1), Some(n - 1), "dpi {dpi} w {plot_w} n {n}");
                        assert_eq!(l.index_at(end), None, "dpi {dpi} w {plot_w} n {n}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_pointer_on_the_plot_edges_and_one_pixel_outside() {
        // 40 candles of 7 px fill the 280 px plot exactly.
        let l = lay();
        assert_eq!(l.index_at(l.plot.left), Some(0));
        assert_eq!(l.index_at(l.plot.left - 1), None);
        assert_eq!(l.index_at(l.plot.right - 1), Some(39));
        assert_eq!(l.index_at(l.plot.right), None);
        assert_eq!(l.pointer_at(l.plot.left, l.plot.top, 2), Some(Pointer { bar: 0, y: l.plot.top, x: l.plot.left, t: None }));
        assert_eq!(l.pointer_at(l.plot.left - 1, 70, 2), None);
        assert_eq!(l.pointer_at(l.plot.right - 1, l.plot.bottom - 1, 2).map(|p| p.bar), Some(39));
        assert_eq!(l.pointer_at(l.plot.right, 70, 2), None);
        assert_eq!(l.pointer_at(l.plot.left, l.plot.bottom - 1, 1).map(|p| p.y), Some(l.plot.bottom - 1));
        assert_eq!(l.pointer_at(l.plot.left, l.plot.bottom, 1), None);
    }

    #[test]
    fn price_round_trips_through_y_within_a_pixel_at_several_sizes() {
        for (lo, hi) in [(6_655.0, 6_733.0), (0.5, 0.75), (4_150.0, 4_162.0)] {
            for px in [40, 100, 333] {
                let mut l = layout_for(650, 78, 96);
                l.lo = lo;
                l.hi = hi;
                l.plot = Rect::new(20, 50, 670, 50 + px);
                let per_px = (hi - lo) / px as f64;
                for k in 0..=50 {
                    let p = lo + (hi - lo) * k as f64 / 50.0;
                    let y = l.y_of(p);
                    assert!(y >= l.plot.top && y <= l.plot.bottom, "{p} at {y}");
                    let back = l.price_at(y).unwrap();
                    assert!((back - p).abs() <= per_px + 1e-9, "{p} came back as {back} at {px} px");
                }
            }
        }
    }

    #[test]
    fn a_flat_window_and_an_empty_layout_do_not_divide_by_zero() {
        let mut l = lay();
        l.lo = 100.0;
        l.hi = 100.0;
        assert_eq!(l.y_of(100.0), l.plot.bottom);
        assert_eq!(l.price_at(l.plot.top), Some(100.0));
        let empty = Layout { bars: 0, ..lay() };
        assert_eq!(empty.index_at(empty.plot.left), None);
        assert_eq!(empty.pointer_at(empty.plot.left, 70, 2), None);
        let no_step = Layout { step: 0, ..lay() };
        assert_eq!(no_step.index_at(no_step.plot.left), None);
    }

    // The zone button is part of the layout, so a click can be answered from it.
    #[test]
    fn the_zone_button_is_a_hit_rectangle() {
        let z = lay().zone_btn;
        assert!(z.contains(z.left, z.top) && !z.contains(z.right, z.top) && !z.contains(z.left, z.bottom));
    }

    // ---- ranges and volume (P4) ----

    #[test]
    fn civil_dates_round_trip_and_know_the_calendar() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2000, 3, 1), 11_017);
        assert_eq!(civil_from_days(11_016), (2000, 2, 29), "2000 was a leap year");
        assert_eq!(civil_from_days(days_from_civil(2100, 3, 1) - 1), (2100, 2, 28), "2100 was not");
        for d in (-800_000..800_000).step_by(997) {
            let (y, m, dd) = civil_from_days(d);
            assert_eq!(days_from_civil(y, m, dd), d);
        }
    }

    #[test]
    fn days_weeks_and_months_are_cut_on_the_local_calendar() {
        // 2026-10-15 (a Thursday) 12:00 UTC, one bar a day for 70 days.
        let t0 = days_from_civil(2026, 10, 15) as f64 * DAY_S + 12.0 * 3_600.0;
        let bars: Vec<Bar> = (0..70).map(|i| bar((i as f32) * 86_400.0, i as f32, i as f32 + 1.0, i as f32 - 1.0, i as f32 + 0.5)).collect();
        // Weeks begin on Monday: the first bucket is Mon 2026-10-12 and holds Thu, Fri, Sat, Sun.
        let weeks = fold(&bars, WEEK_S, t0, 0);
        let start = weeks[0].t(t0);
        assert_eq!(civil_from_days(local_day(start, 0)), (2026, 10, 12));
        assert_eq!(((local_day(start, 0) + 3) % 7), 0, "a Monday");
        assert_eq!((weeks[0].o, weeks[0].c), (0.0, 3.5));
        assert_eq!(weeks[1].o, 4.0, "Monday 2026-10-19 is bar 4");
        // Months are cut on the 1st: October holds bars 0..=16, November starts at bar 17.
        let months = fold(&bars, MONTH_S, t0, 0);
        assert_eq!(civil_from_days(local_day(months[0].t(t0), 0)), (2026, 10, 1));
        assert_eq!(civil_from_days(local_day(months[1].t(t0), 0)), (2026, 11, 1));
        assert_eq!(months[1].o, 17.0);
        assert_eq!(months.len(), 3, "Oct, Nov and Dec");
        // A +05:30 zone moves local midnight: 12:00 UTC is 17:30 local, still the same day, but a bar
        // at 20:00 UTC would be the next local day.
        let days = fold(&bars, DAY_S, t0, 19_800);
        assert_eq!(days.len(), 70);
        assert_eq!((t0 + days[0].dt as f64 + 19_800.0) % DAY_S, 0.0, "on a local midnight");
        // 17:00 and 19:00 UTC are 22:30 and 00:30 at +05:30: two local days.
        let late = [bar(5.0 * 3_600.0, 1.0, 1.0, 1.0, 1.0), bar(7.0 * 3_600.0, 2.0, 2.0, 2.0, 2.0)];
        assert_eq!(fold(&late, DAY_S, t0, 19_800).len(), 2);
        assert_eq!(fold(&late, DAY_S, t0, 0).len(), 1);
    }

    #[test]
    fn a_bar_exactly_on_a_local_midnight_stays_on_that_day_despite_f32() {
        // Five years out the f32 offset is 16 s coarse; the day must still be the right one.
        let t0 = days_from_civil(2021, 11, 15) as f64 * DAY_S;
        let dt = (5.0 * 365.0 * DAY_S) as f32;
        let b = [Bar { dt: dt - 8.0, o: 1.0, h: 1.0, l: 1.0, c: 1.0, v: 0.0 }];
        let day = fold(&b, DAY_S, t0, 0);
        assert_eq!(local_day(day[0].t(t0) + 30.0, 0), local_day(t0 + dt as f64, 0));
    }

    #[test]
    fn the_ladder_never_goes_finer_than_the_data() {
        let daily: Vec<Bar> = (0..250).map(|i| bar(i as f32 * 86_400.0, 1.0, 2.0, 0.5, 1.5)).collect();
        // 250 daily bars at 5 px each is 1,250 px: a 650 px plot gets weeks (36 x 5 = 180).
        let (c, b) = fitted_to(&daily, 650, 0.0, 0, 86_400.0, MONTH_S);
        assert_eq!(b, WEEK_S);
        assert!(c.len() <= 130);
        let (_, b) = fitted_to(&daily, 2_000, 0.0, 0, 86_400.0, MONTH_S);
        assert_eq!(b, DAY_S, "room for days: days, not minutes");
        // Weekly data starts at a week; a narrow plot climbs to a month.
        let weekly: Vec<Bar> = (0..260).map(|i| bar(i as f32 * WEEK_S as f32, 1.0, 2.0, 0.5, 1.5)).collect();
        assert_eq!(fitted_to(&weekly, 2_000, 0.0, 0, WEEK_S, MONTH_S).1, WEEK_S);
        assert_eq!(fitted_to(&weekly, 650, 0.0, 0, WEEK_S, MONTH_S).1, MONTH_S);
        // The 1D wrapper keeps its old ladder: nothing coarser than an hour.
        assert_eq!(fitted(&minute_day(), 0, 0.0, 0).1, 3_600.0);
    }

    #[test]
    fn volume_is_summed_when_candles_fold() {
        let bars: Vec<Bar> = (0..10).map(|i| Bar { dt: i as f32 * 60.0, o: 1.0, h: 1.0, l: 1.0, c: 1.0, v: 10.0 }).collect();
        let folded = fold(&bars, 300.0, 0.0, 0);
        assert_eq!(folded.iter().map(|b| b.v).collect::<Vec<_>>(), [10.0 * 5.0, 10.0 * 5.0]);
    }

    #[test]
    fn the_volume_strip_is_the_bottom_fifth_and_price_still_round_trips() {
        let plot = Rect::new(20, 50, 320, 250);
        let (price, vol) = split_plot(plot, true, 3);
        let vol = vol.expect("a strip");
        assert_eq!((vol.top, vol.bottom, vol.left, vol.right), (210, 250, 20, 320));
        assert_eq!(price, Rect::new(20, 50, 320, 207));
        assert_eq!(split_plot(plot, false, 3), (plot, None), "no volume, no change");
        assert_eq!(split_plot(Rect::new(0, 0, 100, 15), true, 3).1, None, "too short for both");
        let mut l = lay();
        l.plot = price;
        l.vol = Some(vol);
        assert_eq!(l.base(), 250);
        let per_px = (l.hi - l.lo) / (price.bottom - price.top) as f64;
        for p in [100.0, 133.3, 199.9] {
            assert!((l.price_at(l.y_of(p)).unwrap() - p).abs() <= per_px);
        }
        assert_eq!(l.price_at(vol.top), None, "the strip is not the price plot");
        assert_eq!(volume_px(0.0, 10.0, 40), 0);
        assert_eq!(volume_px(f32::NAN, 10.0, 40), 0);
        assert_eq!(volume_px(0.001, 10.0, 40), 1, "any volume shows");
        assert_eq!(volume_px(10.0, 10.0, 40), 40);
        assert_eq!(volume_px(5.0, 10.0, 40), 20);
    }

    #[test]
    fn date_ticks_take_months_then_years_then_days() {
        let t0 = days_from_civil(2026, 1, 1) as f64 * DAY_S;
        let at = |days: &[i64]| -> Vec<Bar> { days.iter().map(|d| bar((*d as f64 * DAY_S) as f32, 1.0, 1.0, 1.0, 1.0)).collect() };
        let w = |s: &str| s.len() as i32 * 7;
        // Daily bars across Oct-Dec 2026 at 4 px a bar: month starts, labelled by name.
        let t0b = days_from_civil(2026, 10, 1) as f64 * DAY_S;
        let all: Vec<i64> = (0..92).collect();
        let ticks = date_ticks(&at(&all), t0b, 0, 8, &w, 8);
        assert_eq!(ticks.iter().map(|(_, l)| l.as_str()).collect::<Vec<_>>(), ["Nov", "Dec"]);
        assert_eq!(ticks[0].0, 31);
        // A January is labelled with its year.
        let t0c = days_from_civil(2026, 12, 1) as f64 * DAY_S;
        let ticks = date_ticks(&at(&(0..70).collect::<Vec<_>>()), t0c, 0, 8, &w, 8);
        assert_eq!(ticks.iter().map(|(_, l)| l.as_str()).collect::<Vec<_>>(), ["2027", "Feb"]);
        // Months too close for their labels: years only.
        let weekly: Vec<i64> = (0..260).map(|i| i * 7).collect();
        let ticks = date_ticks(&at(&weekly), t0, 0, 1, &w, 8);
        assert!(ticks.iter().all(|(_, l)| l.len() == 4), "{ticks:?}");
        // A window inside one month: dates, spaced by their width.
        let ticks = date_ticks(&at(&(0..20).collect::<Vec<_>>()), t0, 0, 10, &w, 8);
        assert!(ticks.len() >= 2 && ticks[0].1 == "Jan 1", "{ticks:?}");
        assert!(date_ticks(&[], t0, 0, 8, &w, 8).is_empty());
    }

    #[test]
    fn dates_read_in_the_zone() {
        let t = days_from_civil(2026, 11, 12) as f64 * DAY_S + 23.0 * 3_600.0;
        assert_eq!(date_label(t, 0, DateStyle::DayMonth), "Nov 12");
        assert_eq!(date_label(t, 7_200, DateStyle::DayMonth), "Nov 13", "23:00 UTC is already tomorrow at +02:00");
        assert_eq!(date_label(t, 0, DateStyle::Month), "Nov");
        assert_eq!(date_label(t, 0, DateStyle::Year), "2026");
        assert_eq!(date_label(t, 0, DateStyle::Full), "Nov 12 2026");
        assert_eq!(bucket_name(DAY_S), "1 d");
        assert_eq!(bucket_name(WEEK_S), "1 w");
        assert_eq!(bucket_name(MONTH_S), "1 mo");
        assert_eq!(bucket_name(300.0), "5 m");
        assert!(marks_breaks(3_600.0) && !marks_breaks(DAY_S));
    }

    #[test]
    fn the_legend_dates_long_candles() {
        // 12 Nov 2026 13:35 UTC.
        let t0 = days_from_civil(2026, 11, 12) as f64 * DAY_S + 13.0 * 3_600.0 + 35.0 * 60.0;
        let b = bar(0.0, 4_150.2, 4_151.0, 4_149.5, 4_150.8);
        let dm = readout_with(&b, t0, 0, &two_decimals, false, Stamp::DayClock);
        assert!(dm.starts_with("Nov 12 13:35  O 4150.20"), "{dm}");
        let day = readout_with(&b, t0, 0, &two_decimals, false, Stamp::Day);
        assert!(day.starts_with("Nov 12 2026  O 4150.20"), "{day}");
        assert!(!day.contains(':'), "a day has no clock: {day}");
        assert_eq!(readout_with(&b, t0, 0, &two_decimals, false, Stamp::Clock), readout(&b, t0, 0, &two_decimals, false));
        // The zone moves the date too: 13:35 UTC at +11:00 is 00:35 on the 13th.
        assert!(readout_with(&b, t0, 11 * 3_600, &two_decimals, false, Stamp::DayClock).starts_with("Nov 13 00:35"));
        // Which stamp a range gets.
        assert_eq!(stamp_for(true, 300.0), Stamp::Clock);
        assert_eq!(stamp_for(false, 900.0), Stamp::DayClock);
        assert_eq!(stamp_for(false, DAY_S), Stamp::Day);
        assert_eq!(stamp_for(false, WEEK_S), Stamp::Day);
    }

    #[test]
    fn a_series_with_no_volume_lays_out_as_before() {
        let plot = Rect::new(20, 50, 320, 150);
        // Without volume the plot is untouched, whatever the gap.
        assert_eq!(split_plot(plot, false, 3), (plot, None));
        let mut l = layout_for(300, 20, 96);
        l.plot = plot;
        l.vol = None;
        assert_eq!(l.base(), plot.bottom, "the time axis hangs from the plot");
        // Volume-less bars fold to zero volume everywhere.
        let bars: Vec<Bar> = (0..10).map(|i| bar(i as f32 * 60.0, 1.0, 2.0, 0.5, 1.5)).collect();
        let folded = fold(&bars, 300.0, 0.0, 0);
        assert!(!folded.is_empty());
        assert!(folded.iter().all(|b| b.v == 0.0));
        // And with volume the strip takes the bottom fifth, and base() follows it.
        let (price, strip) = split_plot(plot, true, 3);
        let strip = strip.expect("a strip when there is volume");
        assert_eq!(strip.bottom, plot.bottom);
        assert_eq!(price.bottom, strip.top - 3);
        l.plot = price;
        l.vol = Some(strip);
        assert_eq!(l.base(), plot.bottom);
    }

    #[test]
    fn tab_at_finds_the_tab_under_the_pointer() {
        let mut l = layout_for(300, 20, 96);
        // Six adjacent rectangles, 10 px wide.
        for (i, tab) in l.tabs.iter_mut().enumerate() {
            *tab = Rect::new(i as i32 * 10, 0, i as i32 * 10 + 10, 10);
        }
        for i in 0..6 {
            let x = i as i32 * 10;
            assert_eq!(l.tab_at(x, 0), Some(i), "left edge of tab {i}");
            assert_eq!(l.tab_at(x + 9, 9), Some(i), "last pixel of tab {i}");
        }
        assert_eq!(l.tab_at(60, 5), None, "right of the last tab");
        assert_eq!(l.tab_at(5, 10), None, "below the tabs");
        assert_eq!(l.tab_at(-1, 5), None, "left of the first tab");
        // With a gap between them, the gap belongs to no tab.
        for (i, tab) in l.tabs.iter_mut().enumerate() {
            *tab = Rect::new(i as i32 * 12, 0, i as i32 * 12 + 10, 10);
        }
        assert_eq!(l.tab_at(10, 5), None, "the gap");
        assert_eq!(l.tab_at(12, 5), Some(1));
        // A default Rect (a tab not drawn) hits nothing.
        l.tabs = [Rect::default(); 6];
        assert_eq!(l.tab_at(0, 0), None);
    }

    #[test]
    fn daily_bars_are_dated_by_their_exchange_not_by_the_viewer() {
        let nov12 = days_from_civil(2026, 11, 12) as f64 * DAY_S;
        // The same trading day stamped at midnight in New York (05:00 UTC), Tokyo (15:00 UTC the day
        // before), London (00:00 UTC) and Auckland in winter (12:00 UTC the day before).
        for stamp in [nov12 + 5.0 * 3_600.0, nov12 - 9.0 * 3_600.0, nov12, nov12 - 12.0 * 3_600.0] {
            for viewer in [-8 * 3_600, 0, 8 * 3_600] {
                let zone = date_zone(DAY_S, viewer);
                assert_eq!(date_label(stamp, zone, DateStyle::Full), "Nov 12 2026", "stamp {stamp} viewer {viewer}");
            }
        }
        // Weekly bars count as daily-or-longer; a daily series a shade under 24 h (the tolerance) too.
        assert_eq!(date_zone(WEEK_S, -8 * 3_600), 43_200);
        assert!(daily(DAY_S * 0.96) && !daily(DAY_S * 0.9));
        // Intraday bars are instants: the viewer's clock, whatever it is.
        for viewer in [-8 * 3_600, 0, 19_800] {
            assert_eq!(date_zone(60.0, viewer), viewer);
            assert_eq!(date_zone(14_400.0, viewer), viewer);
        }
        assert_eq!(date_zone(0.0, 3_600), 3_600, "unknown spacing is treated as intraday");
    }

    #[test]
    fn a_week_of_daily_bars_is_one_candle_for_a_viewer_west_of_the_exchange() {
        // Two weeks of New York daily bars (Mon Nov 2 .. Fri Nov 13 2026), each stamped 05:00 UTC.
        let mon = days_from_civil(2026, 11, 2);
        assert_eq!((mon + 3).rem_euclid(7), 0, "Nov 2 2026 is a Monday");
        let t0 = mon as f64 * DAY_S + 5.0 * 3_600.0;
        let bars: Vec<Bar> = (0..12)
            .filter(|d| d % 7 < 5)
            .map(|d| Bar { dt: d as f32 * 86_400.0, o: 1.0, h: 2.0, l: 0.5, c: 1.5, v: 10.0 })
            .collect();
        assert_eq!(bars.len(), 10);
        let viewer = -8 * 3_600; // Los Angeles: 05:00 UTC is 21:00 the evening before
        let weeks = fold(&bars, WEEK_S, t0, date_zone(DAY_S, viewer));
        assert_eq!(weeks.len(), 2, "Monday to Friday is one candle");
        assert_eq!(weeks[0].v, 50.0);
        assert_eq!(weeks[1].v, 50.0);
        // The viewer's own clock would have filed each Monday under the week before: three candles.
        assert_eq!(fold(&bars, WEEK_S, t0, viewer).len(), 3);
        // And each daily candle keeps its exchange date.
        let days = fold(&bars, DAY_S, t0, date_zone(DAY_S, viewer));
        assert_eq!(days.len(), 10);
        assert_eq!(date_label(days[0].t(t0) + BIAS_S, date_zone(DAY_S, viewer), DateStyle::Full), "Nov 2 2026");
        assert_eq!(date_label(days[9].t(t0) + BIAS_S, date_zone(DAY_S, viewer), DateStyle::Full), "Nov 13 2026");
    }

    #[test]
    fn range_change_is_the_last_close_against_the_first_open() {
        let bars = [bar(0.0, 100.0, 120.0, 90.0, 110.0), bar(0.0, 110.0, 300.0, 100.0, 282.0)];
        assert!((range_change(&bars).unwrap() - 182.0).abs() < 1e-9);
        assert!((range_change(&[bar(0.0, 200.0, 200.0, 100.0, 100.0)]).unwrap() + 50.0).abs() < 1e-9, "one bar: its own change");
        assert_eq!(range_change(&[bar(0.0, 100.0, 100.0, 100.0, 100.0)]), Some(0.0));
    }

    #[test]
    fn range_change_returns_nothing_for_a_zero_or_non_finite_first_open_and_a_bad_close() {
        assert_eq!(range_change(&[]), None);
        assert_eq!(range_change(&[bar(0.0, 0.0, 5.0, 0.0, 5.0), bar(0.0, 5.0, 6.0, 5.0, 6.0)]), None, "zero open");
        assert_eq!(range_change(&[bar(0.0, f32::NAN, 5.0, 1.0, 5.0)]), None);
        assert_eq!(range_change(&[bar(0.0, f32::INFINITY, 5.0, 1.0, 5.0)]), None);
        assert_eq!(range_change(&[bar(0.0, 5.0, 5.0, 1.0, 5.0), bar(0.0, 5.0, 5.0, 1.0, f32::NAN)]), None, "a NaN close");
        // A later zero open is nobody's business: only the first bar's open counts.
        assert!(range_change(&[bar(0.0, 10.0, 12.0, 9.0, 11.0), bar(0.0, 0.0, 1.0, 0.0, 12.0)]).is_some());
    }

    #[test]
    fn the_header_text_names_the_range_and_keeps_big_moves_short() {
        assert_eq!(range_change_text("5Y", 182.4), "5Y +182 %");
        assert_eq!(range_change_text("1M", -13.449), "1M -13.4 %");
        assert_eq!(range_change_text("6M", 0.517), "6M +0.52 %");
        assert_eq!(range_change_text("1Y", 0.0), "1Y +0.00 %");
        assert_eq!(range_change_text("5Y", -99.96), "5Y -100 %");
        assert_eq!(range_change_text("5Y", 9.999), "5Y +10.0 %");
    }

    #[test]
    fn extremes_find_the_first_highest_high_and_lowest_low_and_skip_what_is_not_a_number() {
        let bars = [bar(0.0, 10.0, 12.0, 9.0, 11.0), bar(0.0, 11.0, 15.0, 10.0, 14.0), bar(0.0, 14.0, 15.0, 8.0, 9.0), bar(0.0, 9.0, f32::NAN, f32::NAN, 9.0)];
        assert_eq!(extremes(&bars), Some(((1, 15.0), (2, 8.0))), "the first of equal highs");
        assert_eq!(extremes(&[]), None);
        assert_eq!(extremes(&[bar(0.0, 5.0, 5.0, 5.0, 5.0)]), None, "all flat: nothing to mark");
        assert_eq!(extremes(&[bar(0.0, 1.0, f32::NAN, f32::NAN, 1.0)]), None);
    }

    #[test]
    fn a_label_goes_above_a_high_and_below_a_low_inside_the_plot() {
        let plot = Rect::new(0, 0, 400, 200);
        let r = place_label((200, 100), (60, 12), true, plot, &[], 4).unwrap();
        assert_eq!((r.left, r.top, r.right, r.bottom), (170, 84, 230, 96), "centred, above");
        let r = place_label((200, 100), (60, 12), false, plot, &[], 4).unwrap();
        assert_eq!((r.top, r.bottom), (104, 116), "centred, below");
    }

    #[test]
    fn a_label_at_an_edge_is_moved_inside_and_never_leaves_the_plot() {
        let plot = Rect::new(0, 0, 400, 200);
        // At the top the label cannot go above: it goes below the anchor.
        let top = place_label((200, 5), (60, 12), true, plot, &[], 4).unwrap();
        assert!(top.top >= 5, "{top:?}");
        // At the right edge it is pushed left, so it ends at or before the plot's edge.
        let right = place_label((399, 100), (60, 12), true, plot, &[], 4).unwrap();
        assert!(right.right <= 400 && right.left >= 0, "{right:?}");
        for x in [0, 1, 30, 200, 399] {
            for y in [0, 6, 100, 194, 199] {
                for above in [true, false] {
                    if let Some(r) = place_label((x, y), (60, 12), above, plot, &[], 4) {
                        assert!(r.left >= 0 && r.top >= 0 && r.right <= 400 && r.bottom <= 200, "({x},{y}) {r:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_label_never_lands_on_an_alert_level_or_its_price() {
        let plot = Rect::new(0, 0, 400, 200);
        // A level line across the plot just above the anchor, and its price label at the right end.
        let line = Rect::new(0, 82, 400, 86);
        let price = Rect::new(340, 70, 396, 82);
        let r = place_label((200, 100), (60, 12), true, plot, &[line, price], 4).unwrap();
        assert!(!overlaps(r, line) && !overlaps(r, price), "{r:?}");
        // Boxed in on every side: nothing fits, so there is no label (the marker still is).
        let wall = [Rect::new(0, 0, 400, 200)];
        assert_eq!(place_label((200, 100), (60, 12), true, plot, &wall, 4), None);
        // Whatever the obstacles, the answer clears them.
        for y in (10..190).step_by(7) {
            let avoid = [Rect::new(0, y, 400, y + 3), Rect::new(330, y - 14, 396, y)];
            if let Some(r) = place_label((350, 100), (60, 12), true, plot, &avoid, 4) {
                assert!(avoid.iter().all(|a| !overlaps(r, *a)), "y {y}: {r:?}");
            }
        }
    }
    /// A spot-metal 5D file that crosses a weekend: the Saturday and Sunday repeats of Friday's close
    /// are gone, the break is marked once where the market reopens, and every candle still reads back
    /// from its own pixel.
    #[test]
    fn a_weekend_of_repeats_leaves_one_marked_break_and_exact_pixels() {
        let fri = 1_793_998_200_i64; // Fri 21:48 UTC
        let mut priced: Vec<(i64, [f64; 4])> =
            (0..8).map(|i| (fri - 300 * (7 - i), [4065.0, 4066.0 + i as f64, 4064.0, 4065.5 + i as f64])).collect();
        let close = priced[7].1[3];
        priced.push((fri + 8_100, [close; 4]));
        priced.push((fri + 108_000, [close; 4]));
        for i in 0..8 {
            priced.push((fri + 180_600 + 300 * i, [4066.0, 4067.0 + i as f64, 4065.0, 4066.5 + i as f64]));
        }
        let rows: Vec<_> = priced
            .iter()
            .map(|(t, p)| serde_json::json!({"open": p[0].to_string(), "high": p[1].to_string(), "low": p[2].to_string(), "close": p[3].to_string(), "volume": 0, "tradeTimeinMills": t * 1000}))
            .collect();
        let series = crate::source::parse_series(&serde_json::json!({"barData": {"priceBars": rows}}), 1_794_606_600.0);
        assert_eq!(series.bars.len(), 16, "the two repeats are gone");
        assert_eq!(series.bar_s, 300.0);
        let (bars, bucket) = fitted_to(&series.bars, 650, series.t0, 0, series.bar_s, MONTH_S);
        assert_eq!((bars.len(), bucket), (16, 300.0));
        assert_eq!(gaps(&bars, bucket), [8], "one break, at the reopening");
        assert!(bars.iter().all(|b| b.h > b.l), "no candle without a range");
        let l = layout_for(650, bars.len(), 96);
        for i in 0..bars.len() {
            assert_eq!(l.index_at(l.x_of(i)), Some(i));
        }
        // The last price and a level line sit where the price says, whatever the candle count is.
        let last = bars[bars.len() - 1].c as f64;
        let level = Layout { lo: 4_060.0, hi: 4_080.0, ..l };
        assert!(level.y_of(last) > level.plot.top && level.y_of(last) < level.plot.bottom);
        assert_eq!(level.price_at(level.y_of(last)).map(|p| (p - last).abs() < 0.5), Some(true));
    }
}
