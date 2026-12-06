//! Palettes, gradients and fonts, in one place, so no module has to know a colour literal.
//!
//! The catalogue is four tiers, and the tier is a *rendering* rule, not a label:
//!
//! | Tier | `Kind` | What it draws |
//! |---|---|---|
//! | Basic | `Flat` | one solid fill |
//! | Gradient | `Gradient` | 64 vertical bands between `bg` and `bg_to` |
//! | Animated | `Animated` | a 96-band ring cycling `bg → bg_to → bg_mid → bg`, slid by a phase |
//! | Retro | `Pixel` | 16 chunky bands, scanlines, square corners, a bitmap face |
//!
//! Motion is separate from the tier: every palette names a `cycle`, and the same surface moves in
//! the way that surface can. A flat theme breathes — one colour, lifted and settled, still flat.
//! A ramp becomes a ring. Retro keeps its sixteen bands and rolls its scanlines a cell per cycle.
//!
//! The classic build has exactly one theme (`MIDNIGHT`, today's look) and no menu. The Ultra build
//! lists the whole catalogue in a grouped Theme menu. `resolve` is the only lookup either of them
//! uses, so a theme name in a hand-edited config that no longer exists falls back to the classic
//! look instead of panicking.
//!
//! Two rules hold for every theme:
//! - `up` and `down` stay semantic (green rises, red falls, or their light-theme equivalents) and
//!   are set separately from `accent`, so no palette can make rising and falling hard to tell apart.
//! - Nothing here is cached on disk or in a bitmap. `Gradient` owns GDI brushes and is rebuilt when
//!   the theme changes, never per frame, so a gradient costs no allocation while the panel is open —
//!   including an animated one, which slides over pre-built brushes instead of rebuilding them.

use crate::model::{Calm, Link};
use crate::updown::UpDown;
use crate::contrast::SystemColours;
use std::sync::{Mutex, OnceLock};
use windows_sys::Win32::Foundation::{COLORREF, LPARAM, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    CreateSolidBrush, DeleteObject, EnumFontFamiliesExW, FillRect, GetDC, ReleaseDC, LOGFONTW,
    TEXTMETRICW, DEFAULT_CHARSET, HBRUSH, HDC,
};

/// The dot beside the title and the tray icon: the same three states, in the theme's colours.
pub fn link_color(t: &Theme, link: Link) -> COLORREF {
    match link {
        Link::Live => t.up,
        Link::Partial => t.amber,
        Link::Down => t.down,
    }
}

pub fn link_name(link: Link) -> &'static str {
    match link {
        Link::Live => "CNBC live",
        Link::Partial => "CNBC, some prices not fresh",
        Link::Down => "offline",
    }
}

/// [`link_color`], with a closed market given its own calm look: grey when every row is closed,
/// the live green when the rest are live. A fault keeps the link's colour.
pub fn calm_color(t: &Theme, link: Link, calm: Calm) -> COLORREF {
    match calm {
        Calm::No => link_color(t, link),
        Calm::Some(_) | Calm::QuietSome { .. } => t.up,
        Calm::All(_) | Calm::QuietAll { .. } => t.dim,
    }
}

/// [`link_name`], saying "closed" when that is the only reason a price is not fresh and every such
/// row reads closed. While some of them are still inside the calm window before that, the name gives
/// the closed count and the quiet count, the same numbers as [`crate::spoken::summary_line`].
pub fn calm_name(link: Link, calm: Calm) -> String {
    match calm {
        Calm::No => link_name(link).to_string(),
        Calm::Some(n) => format!("CNBC live, {n} closed"),
        Calm::All(1) => "CNBC, market closed".to_string(),
        Calm::All(_) => "CNBC, markets closed".to_string(),
        Calm::QuietSome { closed: 0, quiet } => format!("CNBC live, {quiet} quiet"),
        Calm::QuietSome { closed, quiet } => format!("CNBC live, {closed} closed, {quiet} quiet"),
        Calm::QuietAll { closed: 0, .. } => "CNBC, quiet".to_string(),
        Calm::QuietAll { closed, quiet } => format!("CNBC, {closed} closed, {quiet} quiet"),
    }
}

/// [`calm_name`] for a header with little room: a board with both closed and quiet cells gives one
/// combined count instead of two. The word is "idle", so a name that begins "CNBC live" does not also
/// say "not live".
pub fn calm_name_short(link: Link, calm: Calm) -> String {
    match calm {
        Calm::QuietSome { closed, quiet } if closed > 0 => format!("CNBC live, {} idle", closed + quiet),
        Calm::QuietAll { closed, quiet } if closed > 0 => format!("CNBC, {} idle", closed + quiet),
        _ => calm_name(link, calm),
    }
}

pub const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    r as u32 | (g as u32) << 8 | (b as u32) << 16
}

/// How a theme is painted. The menu groups by this, and `panel` reads it for corners, band count
/// and font quality.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Flat,
    Gradient,
    Animated,
    Pixel,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Flat, Kind::Gradient, Kind::Animated, Kind::Pixel];

    /// The title of the theme group.
    pub fn label(self) -> &'static str {
        match self {
            Kind::Flat => "Basic",
            Kind::Gradient => "Gradients",
            Kind::Animated => "Animated",
            Kind::Pixel => "Retro",
        }
    }

    pub fn note(self) -> &'static str {
        match self {
            Kind::Flat => "solid colour",
            Kind::Gradient => "two-colour ramp",
            Kind::Animated => "the ramp drifts",
            Kind::Pixel => "chunky, dithered, bitmap font",
        }
    }
}

/// One palette. `bg`, `bg_to` and `bg_mid` are the three stops of the background's cycle; a still
/// theme would set `cycle: None` and get `bg` alone. How those stops are *laid out* is the kind's
/// job: a flat fill uses `bg` at phase 0 and breathes through the rest, a ramp runs `bg` to `bg_to`
/// top to bottom, and a moving ramp wraps all three into a ring.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub name: &'static str,
    /// One line for the Theme menu, so the picker explains itself.
    pub note: &'static str,
    pub kind: Kind,
    /// One full motion cycle, in seconds. `None` is still. Motion is a field rather than a tier,
    /// so a palette can keep its surface (a flat fill, a two-colour ramp) and still move; `Kind`
    /// stays the rendering rule and the Theme menu still groups by it.
    pub cycle: Option<f64>,
    pub bg: COLORREF,
    pub bg_to: COLORREF,
    pub bg_mid: COLORREF,
    pub card: COLORREF,
    pub label: COLORREF,
    pub price: COLORREF,
    pub dim: COLORREF,
    pub up: COLORREF,
    pub down: COLORREF,
    pub amber: COLORREF,
    pub guide: COLORREF,
    /// Hovered button and picker chip background.
    pub btn: COLORREF,
    /// Selection, crosshair and the busy accents (never a replacement for up/down).
    pub accent: COLORREF,
    /// The panel face. The strip keeps `cfg.font` (its size comes from `dock_font_pt`/`font_pt`).
    pub font: &'static str,
    /// Built from the Windows contrast theme (`from_system`). The painter then draws outlines where
    /// a catalogue theme draws a fill, and a rise differs from a fall by shape, not only by colour.
    pub contrast: bool,
}

/// Build one catalogue theme from its 13 colours in fixed order: bg, bg_to, bg_mid, card, label,
/// price, dim, up, down, amber, guide, btn, accent. The catalogue below is one call per palette so
/// a whole theme reads on two lines; `ALL` order and the values are unchanged.
#[allow(clippy::too_many_arguments)]
const fn theme_of(
    name: &'static str,
    note: &'static str,
    kind: Kind,
    cycle: Option<f64>,
    font: &'static str,
    c: [u32; 13],
) -> Theme {
    Theme {
        name,
        note,
        kind,
        cycle,
        bg: c[0],
        bg_to: c[1],
        bg_mid: c[2],
        card: c[3],
        label: c[4],
        price: c[5],
        dim: c[6],
        up: c[7],
        down: c[8],
        amber: c[9],
        guide: c[10],
        btn: c[11],
        accent: c[12],
        font,
        contrast: false,
    }
}

// ---------------------------------------------------------------- basic: one solid fill

/// Today's look, byte for byte. The classic build uses only this.
pub const MIDNIGHT: Theme = theme_of("midnight", "the original dark", Kind::Flat, Some(16.0), "Bahnschrift", [rgb(18, 20, 24), rgb(23, 26, 33), rgb(15, 17, 21), rgb(28, 31, 37), rgb(140, 148, 160), rgb(235, 238, 242), rgb(129, 136, 147), rgb(80, 200, 120), rgb(235, 90, 90), rgb(240, 180, 60), rgb(52, 56, 64), rgb(52, 57, 66), rgb(150, 120, 255)]);

#[cfg(feature = "ultra")]
const INK: Theme = theme_of("ink", "near-black navy, cyan", Kind::Flat, Some(14.0), "Cascadia Mono", [rgb(12, 14, 22), rgb(17, 21, 35), rgb(9, 11, 17), rgb(20, 24, 36), rgb(128, 140, 164), rgb(230, 238, 250), rgb(119, 131, 154), rgb(72, 206, 168), rgb(236, 88, 104), rgb(240, 184, 72), rgb(40, 48, 68), rgb(42, 50, 70), rgb(88, 196, 236)]);

#[cfg(feature = "ultra")]
const SLATE: Theme = theme_of("slate", "cool grey, ice blue", Kind::Flat, Some(18.0), "Corbel", [rgb(34, 37, 42), rgb(40, 45, 53), rgb(30, 33, 38), rgb(46, 50, 57), rgb(158, 166, 178), rgb(242, 245, 249), rgb(148, 156, 168), rgb(96, 206, 142), rgb(236, 108, 108), rgb(236, 190, 86), rgb(66, 72, 82), rgb(62, 68, 78), rgb(120, 180, 255)]);

#[cfg(feature = "ultra")]
const MOSS: Theme = theme_of("moss", "deep green, soft", Kind::Flat, Some(16.0), "Candara", [rgb(18, 26, 22), rgb(23, 34, 28), rgb(14, 21, 18), rgb(28, 40, 33), rgb(144, 166, 150), rgb(232, 244, 236), rgb(126, 147, 132), rgb(110, 220, 140), rgb(232, 96, 96), rgb(238, 192, 88), rgb(44, 60, 50), rgb(46, 62, 52), rgb(132, 214, 150)]);

#[cfg(feature = "ultra")]
const OXBLOOD: Theme = theme_of("oxblood", "wine, warm cream", Kind::Flat, Some(18.0), "Constantia", [rgb(28, 14, 16), rgb(36, 18, 20), rgb(22, 11, 13), rgb(42, 22, 25), rgb(176, 148, 148), rgb(246, 232, 230), rgb(154, 126, 126), rgb(110, 208, 132), rgb(246, 112, 112), rgb(240, 186, 96), rgb(66, 36, 40), rgb(68, 38, 42), rgb(232, 148, 96)]);

#[cfg(feature = "ultra")]
const TAUPE: Theme = theme_of("taupe", "muted stone, sage", Kind::Flat, Some(20.0), "Franklin Gothic Medium", [rgb(40, 38, 34), rgb(46, 44, 39), rgb(33, 31, 28), rgb(54, 51, 46), rgb(172, 166, 152), rgb(244, 241, 233), rgb(162, 156, 142), rgb(142, 200, 128), rgb(226, 116, 104), rgb(230, 186, 100), rgb(72, 68, 60), rgb(70, 66, 58), rgb(196, 176, 128)]);

/// Light. Contrast is inverted here, so `price` is dark on light and the rises/falls are deepened
/// rather than brightened to stay legible on paper.
#[cfg(feature = "ultra")]
const PAPER: Theme = theme_of("paper", "light, low glare", Kind::Flat, Some(22.0), "Sitka Text", [rgb(247, 245, 240), rgb(241, 238, 231), rgb(250, 249, 245), rgb(255, 255, 252), rgb(96, 96, 92), rgb(24, 24, 26), rgb(108, 107, 103), rgb(20, 132, 76), rgb(186, 46, 46), rgb(155, 108, 8), rgb(210, 206, 198), rgb(226, 222, 214), rgb(52, 86, 196)]);

#[cfg(feature = "ultra")]
const SAND: Theme = theme_of("sand", "warm paper, clay", Kind::Flat, Some(20.0), "Palatino Linotype", [rgb(240, 234, 222), rgb(246, 240, 229), rgb(233, 226, 213), rgb(250, 246, 238), rgb(108, 98, 84), rgb(34, 30, 24), rgb(108, 98, 84), rgb(22, 128, 84), rgb(176, 52, 44), rgb(150, 104, 10), rgb(220, 210, 192), rgb(232, 222, 206), rgb(146, 83, 34)]);

#[cfg(feature = "ultra")]
const MONO: Theme = theme_of("mono", "black, white, one red", Kind::Flat, Some(14.0), "Cascadia Mono", [rgb(8, 8, 8), rgb(12, 12, 12), rgb(5, 5, 5), rgb(20, 20, 20), rgb(150, 150, 150), rgb(245, 245, 245), rgb(127, 127, 127), rgb(0, 210, 120), rgb(255, 70, 70), rgb(255, 200, 0), rgb(44, 44, 44), rgb(34, 34, 34), rgb(255, 255, 255)]);

// ---------------------------------------------------------------- gradients: two-stop ramp

#[cfg(feature = "ultra")]
const GRAPHITE: Theme = theme_of("graphite", "flat neutral grey, blue accent", Kind::Gradient, Some(14.0), "Bahnschrift", [rgb(28, 28, 30), rgb(19, 19, 21), rgb(24, 25, 30), rgb(38, 38, 41), rgb(150, 152, 158), rgb(240, 240, 243), rgb(140, 142, 148), rgb(88, 205, 130), rgb(238, 100, 100), rgb(238, 184, 72), rgb(58, 58, 63), rgb(56, 56, 61), rgb(90, 170, 255)]);

/// Violet to rose, the same ramp as the app icon's price line.
#[cfg(feature = "ultra")]
const AURORA: Theme = theme_of("aurora", "violet to rose", Kind::Gradient, Some(12.0), "Candara", [rgb(24, 18, 40), rgb(46, 22, 48), rgb(34, 20, 58), rgb(37, 30, 56), rgb(168, 156, 196), rgb(246, 240, 250), rgb(144, 133, 169), rgb(112, 226, 160), rgb(255, 112, 142), rgb(246, 190, 110), rgb(66, 52, 88), rgb(62, 50, 84), rgb(192, 124, 255)]);

#[cfg(feature = "ultra")]
const DUSK: Theme = theme_of("dusk", "indigo to plum", Kind::Gradient, Some(14.0), "Cambria", [rgb(22, 18, 46), rgb(58, 26, 58), rgb(40, 20, 66), rgb(36, 28, 62), rgb(164, 152, 196), rgb(244, 238, 252), rgb(148, 136, 179), rgb(108, 220, 164), rgb(255, 116, 140), rgb(246, 190, 110), rgb(64, 50, 90), rgb(60, 46, 86), rgb(190, 120, 255)]);

#[cfg(feature = "ultra")]
const OCEAN: Theme = theme_of("ocean", "teal to deep blue", Kind::Gradient, Some(16.0), "Corbel", [rgb(10, 34, 42), rgb(8, 18, 40), rgb(6, 30, 52), rgb(16, 44, 56), rgb(138, 172, 184), rgb(232, 246, 250), rgb(117, 150, 163), rgb(96, 222, 168), rgb(244, 104, 116), rgb(240, 190, 96), rgb(26, 58, 74), rgb(24, 54, 70), rgb(80, 208, 214)]);

#[cfg(feature = "ultra")]
const EMBER: Theme = theme_of("ember", "charcoal to rust", Kind::Gradient, Some(14.0), "Franklin Gothic Medium", [rgb(26, 20, 18), rgb(48, 22, 16), rgb(38, 18, 12), rgb(38, 28, 24), rgb(176, 152, 138), rgb(248, 238, 230), rgb(153, 130, 117), rgb(128, 216, 144), rgb(250, 118, 92), rgb(248, 180, 88), rgb(64, 44, 36), rgb(62, 42, 34), rgb(255, 150, 80)]);

#[cfg(feature = "ultra")]
const GLASS: Theme = theme_of("glass", "light, cool and airy", Kind::Gradient, Some(18.0), "Segoe UI Variable", [rgb(236, 242, 248), rgb(214, 226, 240), rgb(226, 236, 246), rgb(252, 254, 255), rgb(87, 100, 115), rgb(20, 28, 40), rgb(87, 100, 115), rgb(18, 132, 96), rgb(190, 52, 72), rgb(152, 106, 19), rgb(200, 214, 230), rgb(226, 236, 246), rgb(38, 95, 189)]);

// ---------------------------------------------------------------- animated: bg -> bg_to -> bg_mid

#[cfg(feature = "ultra")]
const DRIFT: Theme = theme_of("drift", "blue, indigo, violet", Kind::Animated, Some(12.0), "Bahnschrift", [rgb(16, 20, 44), rgb(30, 24, 62), rgb(44, 26, 58), rgb(26, 30, 58), rgb(152, 164, 200), rgb(236, 242, 255), rgb(125, 137, 173), rgb(96, 224, 180), rgb(244, 110, 140), rgb(244, 192, 104), rgb(48, 54, 90), rgb(44, 50, 86), rgb(120, 180, 255)]);

#[cfg(feature = "ultra")]
const PULSE: Theme = theme_of("pulse", "charcoal, violet breath", Kind::Animated, Some(16.0), "Segoe UI", [rgb(18, 18, 22), rgb(30, 26, 44), rgb(22, 20, 28), rgb(34, 34, 42), rgb(156, 156, 170), rgb(242, 242, 248), rgb(138, 138, 152), rgb(96, 214, 150), rgb(244, 104, 120), rgb(240, 186, 88), rgb(58, 56, 70), rgb(56, 54, 68), rgb(198, 130, 255)]);

#[cfg(feature = "ultra")]
const VAPOR: Theme = theme_of("vaporwave", "magenta and cyan", Kind::Animated, Some(6.0), "Cascadia Code", [rgb(30, 14, 42), rgb(14, 38, 58), rgb(52, 16, 48), rgb(44, 22, 58), rgb(196, 160, 214), rgb(255, 246, 255), rgb(160, 129, 181), rgb(110, 240, 214), rgb(255, 110, 190), rgb(255, 200, 120), rgb(66, 38, 84), rgb(62, 34, 80), rgb(90, 240, 255)]);

#[cfg(feature = "ultra")]
const AURORA_LIVE: Theme = theme_of("aurora-live", "green and violet", Kind::Animated, Some(10.0), "Candara", [rgb(10, 26, 26), rgb(30, 18, 48), rgb(14, 40, 34), rgb(22, 40, 42), rgb(146, 180, 182), rgb(236, 250, 246), rgb(112, 148, 150), rgb(116, 240, 176), rgb(250, 110, 132), rgb(244, 200, 110), rgb(34, 62, 64), rgb(32, 58, 60), rgb(150, 255, 200)]);

#[cfg(feature = "ultra")]
const SUNSET: Theme = theme_of("sunset", "amber through purple", Kind::Animated, Some(14.0), "Georgia", [rgb(40, 18, 14), rgb(46, 16, 44), rgb(70, 34, 12), rgb(52, 26, 24), rgb(200, 160, 140), rgb(255, 240, 226), rgb(179, 139, 120), rgb(130, 222, 150), rgb(255, 120, 100), rgb(255, 196, 92), rgb(74, 38, 32), rgb(72, 36, 30), rgb(255, 170, 90)]);

// ---------------------------------------------------------------- retro: chunky, bitmap faces

#[cfg(feature = "ultra")]
const EGA: Theme = theme_of("ega", "EGA 16-colour, cyan", Kind::Pixel, Some(8.0), "Terminal", [rgb(0, 0, 42), rgb(0, 0, 20), rgb(0, 0, 30), rgb(0, 0, 84), rgb(107, 107, 255), rgb(255, 255, 255), rgb(107, 107, 255), rgb(85, 255, 85), rgb(255, 85, 85), rgb(255, 255, 85), rgb(0, 0, 120), rgb(0, 0, 140), rgb(85, 255, 255)]);

#[cfg(feature = "ultra")]
const AMBER: Theme = theme_of("amber-crt", "amber phosphor", Kind::Pixel, Some(7.0), "Terminal", [rgb(18, 11, 2), rgb(10, 6, 1), rgb(14, 8, 1), rgb(30, 18, 3), rgb(190, 120, 30), rgb(255, 196, 96), rgb(179, 113, 28), rgb(255, 214, 120), rgb(214, 88, 24), rgb(255, 176, 48), rgb(46, 28, 6), rgb(44, 26, 5), rgb(255, 176, 48)]);

#[cfg(feature = "ultra")]
const PHOSPHOR: Theme = theme_of("phosphor", "green phosphor", Kind::Pixel, Some(7.0), "Lucida Console", [rgb(3, 10, 4), rgb(2, 6, 3), rgb(3, 8, 3), rgb(8, 20, 10), rgb(90, 160, 100), rgb(190, 255, 196), rgb(78, 139, 87), rgb(140, 255, 150), rgb(255, 96, 88), rgb(200, 255, 140), rgb(20, 44, 26), rgb(18, 40, 22), rgb(140, 255, 150)]);

#[cfg(feature = "ultra")]
const GAMEBOY: Theme = theme_of("gameboy", "four shades of green", Kind::Pixel, Some(10.0), "Fixedsys", [rgb(15, 56, 15), rgb(10, 38, 10), rgb(12, 47, 12), rgb(48, 98, 48), rgb(190, 220, 70), rgb(214, 232, 140), rgb(190, 220, 70), rgb(190, 230, 80), rgb(236, 145, 122), rgb(229, 207, 111), rgb(60, 110, 60), rgb(56, 112, 56), rgb(197, 216, 116)]);

#[cfg(feature = "ultra")]
const C64: Theme = theme_of("c64", "breadbin blue", Kind::Pixel, Some(9.0), "Fixedsys", [rgb(53, 40, 121), rgb(32, 24, 82), rgb(42, 32, 101), rgb(66, 50, 140), rgb(138, 172, 255), rgb(164, 190, 255), rgb(138, 172, 255), rgb(140, 230, 160), rgb(255, 120, 120), rgb(240, 220, 100), rgb(78, 62, 160), rgb(74, 58, 150), rgb(255, 255, 255)]);

/// The estate palette: PC-98's 16 colours with the canon's single gold accent.
#[cfg(feature = "ultra")]
const PC98: Theme = theme_of("pc98", "PC-98, gold accent", Kind::Pixel, Some(8.0), "MS Gothic", [rgb(6, 6, 10), rgb(0, 0, 4), rgb(3, 3, 7), rgb(20, 20, 30), rgb(170, 170, 170), rgb(255, 255, 255), rgb(127, 127, 135), rgb(85, 255, 85), rgb(255, 85, 85), rgb(255, 205, 90), rgb(60, 60, 80), rgb(40, 40, 60), rgb(255, 205, 90)]);

/// The whole catalogue, in menu order: basic, gradients, animated, retro.
/// The whole catalogue in the Ultra build; the lean Classic build links the classic palette only.
#[cfg(feature = "ultra")]
pub const ALL: [Theme; 26] = [
    MIDNIGHT, INK, SLATE, MOSS, OXBLOOD, TAUPE, PAPER, SAND, MONO, //
    GRAPHITE, AURORA, DUSK, OCEAN, EMBER, GLASS, //
    DRIFT, PULSE, VAPOR, AURORA_LIVE, SUNSET, //
    EGA, AMBER, PHOSPHOR, GAMEBOY, C64, PC98,
];

#[cfg(not(feature = "ultra"))]
pub const ALL: [Theme; 1] = [MIDNIGHT];

/// The catalogue entry a config names, or the classic look if the name is unknown.
pub fn resolve(name: &str) -> &'static Theme {
    ALL.iter().find(|t| t.name == name).unwrap_or(&MIDNIGHT)
}

pub fn index_of(name: &str) -> usize {
    ALL.iter().position(|t| t.name == name).unwrap_or(0)
}

/// The catalogue indices of one tier, in `ALL` order. The Display page's theme choices are built from this, so adding
/// a palette to `ALL` is all it takes for it to appear in the right group.
pub fn tier(kind: Kind) -> impl Iterator<Item = usize> {
    ALL.iter().enumerate().filter(move |(_, t)| t.kind == kind).map(|(i, _)| i)
}

/// The classic build's look: one palette, no menu.
pub fn classic() -> &'static Theme {
    &MIDNIGHT
}

/// `t` with the direction colours `mode` asks for, and nothing else changed. The default returns `t`
/// itself, so the classic build and a plain settings file draw exactly what they always drew. The
/// others come from a table built once, so the result is as `'static` as the catalogue and a theme
/// can still be compared by address.
pub fn with_updown(t: &'static Theme, mode: UpDown) -> &'static Theme {
    static TABLE: OnceLock<Vec<Theme>> = OnceLock::new();
    if mode == UpDown::GreenRed || t.contrast {
        return t;
    }
    let Some(i) = ALL.iter().position(|a| std::ptr::eq(a, t) || a.name == t.name) else {
        return t;
    };
    let table = TABLE.get_or_init(|| {
        let mut v = Vec::with_capacity(ALL.len() * 2);
        for mode in [UpDown::RedGreen, UpDown::BlueOrange] {
            for a in ALL.iter() {
                let (up, down) = mode.pair(a.up, a.down, is_light(a));
                v.push(Theme { up, down, ..*a });
            }
        }
        v
    });
    let slot = if mode == UpDown::RedGreen { 0 } else { 1 };
    &table[slot * ALL.len() + i]
}

impl Theme {
    /// The contrast theme: the panel drawn in the Windows contrast palette and nothing else.
    ///
    /// Every pair it can draw is a pair the system defines. All backgrounds (the panel, the card and
    /// the button) are the window colour, so the foregrounds are only the three the system pairs with
    /// it: window text for prices, labels, the fall colour and the lines; the hyperlink colour for
    /// the rise colour, the stale tag and level lines; the disabled-text colour for dim text. The
    /// accent is window text again, so a filled accent shape carrying window-coloured text is the same
    /// pair reversed. Direction is then told by the sign, and by hollow up candles (`contrast`).
    pub fn from_system(c: &SystemColours) -> Theme {
        Theme {
            name: "contrast",
            note: "the Windows contrast theme",
            kind: Kind::Flat,
            cycle: None,
            bg: c.window,
            bg_to: c.window,
            bg_mid: c.window,
            card: c.window,
            label: c.window_text,
            price: c.window_text,
            dim: c.gray_text,
            up: c.hotlight,
            down: c.window_text,
            amber: c.hotlight,
            guide: c.window_text,
            btn: c.window,
            accent: c.window_text,
            font: "Segoe UI",
            contrast: true,
        }
    }
}

/// The contrast theme for these colours, built once per distinct palette and kept: the Ui holds
/// `&'static Theme`, and a person changes the Windows contrast theme a handful of times in a session.
pub fn system(c: &SystemColours) -> &'static Theme {
    static MADE: Mutex<Vec<(SystemColours, &'static Theme)>> = Mutex::new(Vec::new());
    let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, t)) = made.iter().find(|(k, _)| k == c) {
        return t;
    }
    let t: &'static Theme = Box::leak(Box::new(Theme::from_system(c)));
    made.push((*c, t));
    t
}

/// A light theme: its cards are brighter than mid grey. Decides which blue and orange it gets.
pub fn is_light(t: &Theme) -> bool {
    crate::contrast::luminance(t.card) > 0.4
}

/// The theme in force. The classic build always gets `MIDNIGHT` whatever the config says, so a
/// hand-edited `theme` cannot restyle it — the one-theme promise is enforced here, not by convention.
pub fn pick(ultra: bool, name: &str) -> &'static Theme {
    if ultra {
        resolve(name)
    } else {
        classic()
    }
}

/// One selectable face. `group` names the font group the face is listed under on the Display page.
pub struct Face {
    pub name: &'static str,
    pub group: &'static str,
    pub note: &'static str,
}

pub const FACES: [Face; 22] = [
    Face { name: "Segoe UI", group: "System", note: "Windows' default" },
    Face { name: "Segoe UI Variable", group: "System", note: "Win11's default, airy" },
    Face { name: "Bahnschrift", group: "System", note: "DIN, instrument panel" },
    Face { name: "Tahoma", group: "System", note: "narrow, taskbar-ish" },
    Face { name: "Verdana", group: "System", note: "wide, very legible" },
    Face { name: "Calibri", group: "System", note: "soft, rounded" },
    Face { name: "Candara", group: "System", note: "humanist, organic" },
    Face { name: "Corbel", group: "System", note: "humanist, cool" },
    Face { name: "Franklin Gothic Medium", group: "System", note: "architectural, compact" },
    Face { name: "Consolas", group: "Mono", note: "tabular figures" },
    Face { name: "Cascadia Mono", group: "Mono", note: "modern terminal" },
    Face { name: "Cascadia Code", group: "Mono", note: "programmer's terminal" },
    Face { name: "Courier New", group: "Mono", note: "typewriter" },
    Face { name: "Lucida Console", group: "Mono", note: "soft terminal" },
    Face { name: "Constantia", group: "Serif", note: "editorial" },
    Face { name: "Georgia", group: "Serif", note: "warm, screen-safe" },
    Face { name: "Palatino Linotype", group: "Serif", note: "bookish" },
    Face { name: "Cambria", group: "Serif", note: "sturdy screen serif" },
    Face { name: "Sitka Text", group: "Serif", note: "reading serif" },
    Face { name: "Terminal", group: "Bitmap", note: "raster, never antialiased" },
    Face { name: "Fixedsys", group: "Bitmap", note: "the classic console face" },
    Face { name: "MS Gothic", group: "Bitmap", note: "crisp at small sizes" },
];

/// The groups the Font menu nests under, in order.
pub const FACE_GROUPS: [&str; 4] = ["System", "Mono", "Serif", "Bitmap"];

/// The panel face in force: the config's override when it names a face that exists, else the
/// theme's own. An override that names a font this machine lacks would silently fall back to a
/// system font at paint time, which is harder to notice than a refused config value.
pub fn font_of(t: &Theme, over: Option<&str>) -> &'static str {
    over.and_then(|n| FACES.iter().find(|f| f.name.eq_ignore_ascii_case(n)))
        .map(|f| f.name)
        .unwrap_or(t.font)
}

/// Every family this machine has, enumerated once. Empty means the query itself failed, and
/// callers read that as "do not hide anything": a Font menu emptied by one failed API call is worse
/// than a menu offering a face the system will substitute.
fn installed() -> &'static [String] {
    static LIST: OnceLock<Vec<String>> = OnceLock::new();
    LIST.get_or_init(|| unsafe {
        let dc = GetDC(std::ptr::null_mut());
        if dc.is_null() {
            return Vec::new();
        }
        let mut lf: LOGFONTW = std::mem::zeroed();
        lf.lfCharSet = DEFAULT_CHARSET;
        let mut out: Vec<String> = Vec::new();
        EnumFontFamiliesExW(dc, &lf, Some(collect_face), &mut out as *mut _ as LPARAM, 0);
        ReleaseDC(std::ptr::null_mut(), dc);
        out.sort_unstable();
        out.dedup();
        out
    })
}

unsafe extern "system" fn collect_face(
    lf: *const LOGFONTW,
    _tm: *const TEXTMETRICW,
    _kind: u32,
    p: LPARAM,
) -> i32 {
    let out = &mut *(p as *mut Vec<String>);
    let name = (*lf).lfFaceName;
    let end = name.iter().position(|&c| c == 0).unwrap_or(name.len());
    if end > 0 {
        out.push(String::from_utf16_lossy(&name[..end]));
    }
    1 // keep enumerating
}

/// Whether this machine can actually draw `name`. The catalogue ships faces that not every Windows
/// has — Bahnschrift is 1709+, Segoe UI Variable is 11-only, Cascadia arrives with Windows Terminal
/// — and GDI substitutes a missing family silently, which is the one failure the Font menu cannot
/// show. Asking is the only way to grey it out instead.
pub fn face_available(name: &str) -> bool {
    let list = installed();
    list.is_empty() || list.iter().any(|f| f.eq_ignore_ascii_case(name))
}

/// Flat themes paint one fill; pixel themes snap their ramp and draw scanlines.
impl Theme {
    pub fn is_pixel(&self) -> bool {
        self.kind == Kind::Pixel
    }

    /// Whether the background moves at all. A still palette answers 0 for any phase.
    pub fn animated(&self) -> bool {
        self.cycle.is_some()
    }
}

/// How many bands a gradient is drawn in. Enough that a dark-to-dark ramp shows no steps at 100 %
/// scaling, few enough that a repaint stays a handful of GDI calls.
const BANDS: usize = 64;
/// Pixel themes want visible steps, not a smooth ramp: sixteen is a 1980s dither, not a gradient.
const PIXEL_BANDS: usize = 16;
/// A moving ramp is three segments of this many bands. The last colour equals the first, so the
/// ring wraps without a seam at the top or bottom edge.
const RING_SEGMENT: usize = 32;
/// A breathing flat theme is one colour chosen from a ring this long: fine enough that a two-second
/// step at 10 fps cannot be seen as a jump.
const BREATH_BANDS: usize = 48;

fn mix(a: COLORREF, b: COLORREF, f: f64) -> COLORREF {
    let ch = |shift: u32| {
        let x = ((a >> shift) & 0xff) as f64;
        let y = ((b >> shift) & 0xff) as f64;
        ((x + (y - x) * f).round() as u32) & 0xff
    };
    ch(0) | ch(8) << 8 | ch(16) << 16
}

/// A colour pushed a quarter of the way towards black, for the CRT scanline.
fn darker(c: COLORREF) -> COLORREF {
    mix(c, 0, 0.28)
}

/// Vertical gradient brushes for one theme, built once when the theme is chosen.
///
/// The brushes are created up front rather than per paint: a panel repaint happens every poll
/// (3 s), on every hover move, and ten times a second while a moving background is open — and 64
/// `CreateSolidBrush`/`DeleteObject` pairs per frame is a lot of GDI churn for something that can
/// never change while the theme is fixed.
///
/// Motion is a field, not a tier, so one type covers all four surfaces: `slide` says whether the
/// phase picks a different brush, `bands` says how many rows the rect is cut into. A breathing
/// flat theme is a 48-brush ring shown as one band; a retro ring is the same idea squeezed into
/// sixteen chunky bands.
pub struct Gradient {
    brushes: Vec<HBRUSH>,
    /// The phase slides the index instead of drawing the brushes from the top.
    slide: bool,
    /// Bands across the rect. One band means the whole rect takes a single brush.
    bands: usize,
    /// Scanline colour for pixel themes, `None` for everything else.
    scan: Option<COLORREF>,
}

/// Sample the three-stop loop `bg → bg_to → bg_mid → bg` into `n` brushes. The ends meet, so the
/// wrap is invisible; the caller indexes them modulo `n`.
fn loop_ring(t: &Theme, seg: usize) -> Vec<HBRUSH> {
    let mut brushes = Vec::with_capacity(seg * 3 + 1);
    for (a, b) in [(t.bg, t.bg_to), (t.bg_to, t.bg_mid), (t.bg_mid, t.bg)] {
        for i in 0..seg {
            let f = i as f64 / seg as f64;
            brushes.push(unsafe { CreateSolidBrush(mix(a, b, f)) });
        }
    }
    // The ring closes on the colour it opened with, so the phase is continuous.
    brushes.push(unsafe { CreateSolidBrush(t.bg) });
    brushes
}

impl Gradient {
    pub fn new(t: &Theme) -> Self {
        let scan = if t.is_pixel() { Some(darker(t.bg)) } else { None };
        let moving = t.animated();
        let (brushes, bands) = match t.kind {
            // A flat theme keeps its flat fill; breath only lifts the single colour it uses.
            Kind::Flat if moving => (loop_ring(t, BREATH_BANDS), 1),
            Kind::Flat => (vec![unsafe { CreateSolidBrush(t.bg) }], 1),
            // Retro keeps its sixteen bands and its dither; the ring moves through them.
            Kind::Pixel if moving => (loop_ring(t, PIXEL_BANDS), PIXEL_BANDS),
            Kind::Pixel => {
                let n = PIXEL_BANDS;
                let b = (0..n)
                    .map(|i| {
                        let f = i as f64 / (n - 1) as f64;
                        unsafe { CreateSolidBrush(mix(t.bg, t.bg_to, f)) }
                    })
                    .collect();
                (b, n)
            }
            // A ramp that moves is a ring: three segments, slid by the phase.
            Kind::Gradient | Kind::Animated if moving => {
                (loop_ring(t, RING_SEGMENT), RING_SEGMENT * 3)
            }
            Kind::Gradient | Kind::Animated => {
                let n = BANDS;
                let b = (0..n)
                    .map(|i| {
                        let f = i as f64 / (n - 1) as f64;
                        unsafe { CreateSolidBrush(mix(t.bg, t.bg_to, f)) }
                    })
                    .collect();
                (b, n)
            }
        };
        Self { brushes, slide: moving, bands, scan }
    }

    /// Paint the background into `r`. `phase` (0..1) only slides a moving background; a still theme
    /// ignores it, so the caller can pass a clock without checking the theme first.
    pub fn paint(&self, dc: HDC, r: RECT, phase: f64) {
        let len = self.brushes.len();
        let offset = if self.slide {
            ((phase.rem_euclid(1.0) * len as f64) as usize) % len
        } else {
            0
        };
        if self.bands == 1 {
            unsafe { FillRect(dc, &r, self.brushes[offset]) };
            self.scanlines(dc, r, phase);
            return;
        }
        unsafe {
            let h = (r.bottom - r.top).max(1);
            let n = self.bands as i32;
            for i in 0..n {
                let top = r.top + h * i / n;
                let bottom = r.top + h * (i + 1) / n;
                let band = RECT { left: r.left, top, right: r.right, bottom: bottom.max(top + 1) };
                FillRect(dc, &band, self.brushes[(i as usize + offset) % len]);
            }
        }
        self.scanlines(dc, r, phase);
    }

    /// A CRT's dark line every third row, rolled one cell per cycle so the field crawls instead of
    /// sitting still. Skipped for every non-pixel theme, and it runs before the cards so it never
    /// crosses text.
    fn scanlines(&self, dc: HDC, r: RECT, phase: f64) {
        let Some(scan) = self.scan else { return };
        // Three pixels is the period of the pattern, so rolling by up to 3 wraps invisibly.
        let roll = if self.slide { (phase.rem_euclid(1.0) * 3.0) as i32 } else { 0 };
        let brush = unsafe { CreateSolidBrush(scan) };
        unsafe {
            let mut y = r.top + 2 + roll;
            while y < r.bottom {
                FillRect(dc, &RECT { left: r.left, top: y, right: r.right, bottom: y + 1 }, brush);
                y += 3;
            }
            DeleteObject(brush);
        }
    }
}

impl Drop for Gradient {
    fn drop(&mut self) {
        unsafe {
            for &b in &self.brushes {
                DeleteObject(b);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_closed_market_has_its_own_calm_words_and_colour_and_a_fault_keeps_the_links() {
        let t = &MIDNIGHT;
        assert_eq!(calm_color(t, Link::Partial, Calm::No), link_color(t, Link::Partial));
        assert_eq!(calm_color(t, Link::Partial, Calm::All(3)), t.dim);
        assert_eq!(calm_color(t, Link::Partial, Calm::Some(2)), t.up);
        assert_ne!(calm_color(t, Link::Partial, Calm::All(3)), link_color(t, Link::Partial), "not the amber of a fault");
        assert_eq!(calm_name(Link::Partial, Calm::No), link_name(Link::Partial));
        assert_eq!(calm_name(Link::Partial, Calm::Some(2)), "CNBC live, 2 closed");
        assert_eq!(calm_name(Link::Partial, Calm::All(1)), "CNBC, market closed");
        assert_eq!(calm_name(Link::Partial, Calm::All(6)), "CNBC, markets closed");
        assert_eq!(calm_name(Link::Partial, Calm::QuietSome { closed: 0, quiet: 2 }), "CNBC live, 2 quiet");
        assert_eq!(calm_name(Link::Partial, Calm::QuietAll { closed: 0, quiet: 2 }), "CNBC, quiet");
        assert_eq!(calm_name(Link::Partial, Calm::QuietSome { closed: 1, quiet: 1 }), "CNBC live, 1 closed, 1 quiet");
        assert_eq!(calm_name(Link::Partial, Calm::QuietAll { closed: 2, quiet: 1 }), "CNBC, 2 closed, 1 quiet");
        assert_eq!(calm_name_short(Link::Partial, Calm::QuietSome { closed: 1, quiet: 1 }), "CNBC live, 2 idle");
        assert_eq!(calm_name_short(Link::Partial, Calm::QuietAll { closed: 2, quiet: 1 }), "CNBC, 3 idle");
        for calm in [Calm::QuietSome { closed: 1, quiet: 1 }, Calm::QuietAll { closed: 2, quiet: 1 }] {
            assert!(!calm_name_short(Link::Partial, calm).contains("not live"), "the link word and its denial do not share a name");
        }
        assert_eq!(calm_name_short(Link::Partial, Calm::QuietSome { closed: 0, quiet: 2 }), "CNBC live, 2 quiet");
        assert_eq!(calm_color(t, Link::Partial, Calm::QuietAll { closed: 0, quiet: 2 }), t.dim);
        assert_eq!(calm_color(t, Link::Partial, Calm::QuietSome { closed: 1, quiet: 1 }), t.up);
    }

    #[test]
    fn unknown_theme_names_fall_back_to_the_classic_look() {
        assert_eq!(resolve("midnight").name, "midnight");
        #[cfg(feature = "ultra")]
        {
            assert_eq!(resolve("aurora").name, "aurora");
            assert_eq!(resolve("pc98").name, "pc98");
        }
        assert_eq!(resolve("no-such-theme").name, MIDNIGHT.name);
        assert_eq!(index_of("nonsense"), 0);
    }

    #[test]
    fn classic_is_todays_palette() {
        let t = classic();
        assert_eq!(t.bg, rgb(18, 20, 24));
        assert_eq!(t.card, rgb(28, 31, 37));
        assert_eq!(t.up, rgb(80, 200, 120));
        // Ultra lets midnight breathe, but the classic build never runs a clock: it holds the first
        // brush, which is exactly the colour it shipped with, drawn as one flat fill.
        assert_eq!(Gradient::new(t).bands, 1, "the classic build draws a flat fill");
        assert_eq!(t.kind, Kind::Flat);
    }

    #[test]
    fn every_theme_keeps_rises_and_falls_apart() {
        for t in ALL {
            assert_ne!(t.up, t.down, "{}: rise and fall must differ", t.name);
            assert_ne!(t.price, t.bg, "{}: price must not vanish into the background", t.name);
            assert_ne!(t.card, t.bg, "{}: cards must stand off the background", t.name);
            assert_ne!(t.accent, t.bg, "{}: the accent must be visible", t.name);
            assert!(!t.font.is_empty(), "{}: names no font", t.name);
        }
    }

    /// Every background a theme can show: its three stops, the mixes between them that the breath
    /// and the ring walk through, and the card. Text and direction colours are judged on all of
    /// them, because a cycle moves the background under fixed foreground colours.
    fn backgrounds(t: &Theme) -> Vec<COLORREF> {
        let mut out = vec![t.card];
        for (a, b) in [(t.bg, t.bg_to), (t.bg_to, t.bg_mid), (t.bg_mid, t.bg)] {
            for i in 0..=BREATH_BANDS {
                out.push(mix(a, b, i as f64 / BREATH_BANDS as f64));
            }
        }
        out
    }

    fn worst(fg: COLORREF, t: &Theme) -> f64 {
        backgrounds(t).into_iter().map(|b| crate::contrast::ratio(fg, b)).fold(f64::MAX, f64::min)
    }

    // The panel draws three more colours as text at 9 pt: `dim` (card tags, axis labels, the
    // footer, stale strip prices), `accent` (the chart note, the zone button, hover prices) and
    // `amber` (the stale tag on a card). `guide` draws lines only, so it keeps no floor. The
    // settings window already forces its hint text to the same floor (`settings::palette`); the
    // panel holds its palette data to it too.
    #[test]
    fn every_secondary_text_colour_reads_on_its_background() {
        use crate::contrast::{ratio, TEXT_MIN};
        let mut bad = Vec::new();
        for t in ALL {
            for (what, r) in [
                ("dim", worst(t.dim, &t)),
                ("accent", worst(t.accent, &t)),
                ("amber", ratio(t.amber, t.card)),
            ] {
                if r < TEXT_MIN {
                    bad.push(format!("{} {what} {r:.2} (needs {TEXT_MIN})", t.name));
                }
            }
        }
        assert!(bad.is_empty(), "below the text floor: {bad:?}");
    }

    #[test]
    fn every_theme_reads_text_and_direction_against_its_background() {
        use crate::contrast::{DIRECTION_MIN, TEXT_MIN};
        let mut bad = Vec::new();
        for t in ALL {
            for (what, fg, min) in [
                ("price", t.price, TEXT_MIN),
                ("label", t.label, TEXT_MIN),
                ("up", t.up, DIRECTION_MIN),
                ("down", t.down, DIRECTION_MIN),
            ] {
                let r = worst(fg, &t);
                if r < min {
                    bad.push(format!("{} {what} {r:.2} (needs {min})", t.name));
                }
            }
        }
        assert!(bad.is_empty(), "below the contrast floor: {bad:?}");
    }

    #[test]
    fn every_updown_palette_keeps_direction_readable_on_every_theme_and_changes_only_two_colours() {
        use crate::contrast::DIRECTION_MIN;
        let mut bad = Vec::new();
        for (i, t) in ALL.iter().enumerate() {
            assert!(std::ptr::eq(with_updown(&ALL[i], UpDown::GreenRed), &ALL[i]), "the default is the theme itself");
            for mode in [UpDown::RedGreen, UpDown::BlueOrange] {
                let v = with_updown(&ALL[i], mode);
                assert_eq!(Theme { up: t.up, down: t.down, ..*v }, *t, "{} {mode:?} touched more than up and down", t.name);
                assert_ne!(v.up, v.down, "{} {mode:?}", t.name);
                for (what, fg) in [("up", v.up), ("down", v.down)] {
                    let r = worst(fg, v);
                    if r < DIRECTION_MIN {
                        bad.push(format!("{} {mode:?} {what} {r:.2}", t.name));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "below 3 to 1: {bad:?}");
    }

    #[test]
    fn red_green_swaps_the_themes_own_two_colours() {
        let v = with_updown(&ALL[0], UpDown::RedGreen);
        assert_eq!((v.up, v.down), (ALL[0].down, ALL[0].up));
    }

    /// The contrast theme is built from the system's colours and from nothing else: every foreground
    /// it can draw sits on the window colour, in one of the three pairs the system defines for it
    /// (window text, the hyperlink colour, disabled text), whichever of the two fixed palettes it is
    /// made from; and every text colour reads on it at the contrast test's floor.
    #[test]
    fn the_contrast_theme_draws_only_pairs_the_system_defines() {
        use crate::contrast::{ratio, HC_BLACK, HC_WHITE, TEXT_MIN};
        for (which, c) in [("black", HC_BLACK), ("white", HC_WHITE)] {
            let t = Theme::from_system(&c);
            assert!(t.contrast && t.cycle.is_none() && t.kind == Kind::Flat, "{which}: a still, flat fill");
            let defined = [(c.window_text, c.window), (c.hotlight, c.window), (c.gray_text, c.window)];
            for bg in [t.bg, t.bg_to, t.bg_mid, t.card, t.btn] {
                assert_eq!(bg, c.window, "{which}: every background is the window colour");
            }
            for (what, fg) in [
                ("price", t.price), ("label", t.label), ("dim", t.dim), ("up", t.up), ("down", t.down),
                ("amber", t.amber), ("guide", t.guide), ("accent", t.accent),
            ] {
                assert!(defined.contains(&(fg, t.card)), "{which}: {what} on the window is not a pair the system defines");
                assert!(ratio(fg, t.card) >= TEXT_MIN, "{which}: {what} {:.2}", ratio(fg, t.card));
            }
            assert_ne!(t.up, t.down, "{which}: rise and fall differ in colour too");
            // Built from the system and nothing else: a different palette gives a different theme.
            assert_ne!(Theme::from_system(&HC_BLACK), Theme::from_system(&HC_WHITE));
        }
        // The same palette is the same theme object, so a repeat change message rebuilds nothing.
        assert!(std::ptr::eq(system(&HC_BLACK), system(&HC_BLACK)));
        assert!(!std::ptr::eq(system(&HC_BLACK), system(&HC_WHITE)));
    }

    /// Prints every ratio the note quotes: `cargo test print_the_contrast_table -- --nocapture`.
    #[test]
    fn print_the_contrast_table() {
        for t in ALL {
            println!(
                "{:12} price {:5.2} label {:5.2} dim {:5.2} up {:5.2} down {:5.2}",
                t.name, worst(t.price, &t), worst(t.label, &t), worst(t.dim, &t), worst(t.up, &t), worst(t.down, &t)
            );
        }
    }

    #[cfg(feature = "ultra")]
    #[test]
    fn names_are_unique_and_every_tier_is_populated() {
        for (i, t) in ALL.iter().enumerate() {
            assert!(!ALL[..i].iter().any(|o| o.name == t.name), "duplicate theme name {}", t.name);
        }
        for kind in Kind::ALL {
            let n = tier(kind).count();
            assert!(n >= 5, "{:?} has only {n} entries", kind);
        }
        // Menu order is tier order: the Theme menu walks ALL, and the tiers must be contiguous.
        let mut seen: Vec<Kind> = ALL.iter().map(|t| t.kind).collect();
        seen.dedup();
        assert_eq!(seen, Kind::ALL, "the catalogue is grouped by tier");
    }

    #[test]
    fn every_theme_moves_through_three_distinct_stops() {
        for t in ALL.iter() {
            assert!(t.animated(), "{}: every palette in this catalogue moves", t.name);
            assert_ne!(t.bg, t.bg_to, "{}: a cycle with one stop is still", t.name);
            assert_ne!(t.bg_mid, t.bg_to, "{}: two stops, so nothing to cycle through", t.name);
            assert_ne!(t.bg_mid, t.bg, "{}: two stops, so nothing to cycle through", t.name);
            // The surface may lift, but it must never lift into the cards that sit on it.
            for stop in [t.bg, t.bg_to, t.bg_mid] {
                assert_ne!(stop, t.card, "{}: the background would swallow a card", t.name);
                assert_ne!(stop, t.price, "{}: the background would swallow a price", t.name);
            }
            let c = t.cycle.unwrap();
            assert!((5.0..=24.0).contains(&c), "{}: a {c} s cycle is a flicker or a standstill", t.name);
        }
    }

    #[test]
    fn pixel_themes_ask_for_a_fixed_pitch_face() {
        // A retro theme is drawn with no antialiasing and a fixed pitch; a proportional face would
        // break the grid it is imitating. That leaves the bitmap faces and the monospaced ones —
        // c64 uses Consolas on purpose, since it is the closest thing to a PETSCII cell.
        for t in ALL.iter().filter(|t| t.is_pixel()) {
            let group = FACES.iter().find(|f| f.name == t.font).map(|f| f.group);
            assert!(
                matches!(group, Some("Bitmap") | Some("Mono")),
                "{}: {} is not a fixed-pitch face",
                t.name,
                t.font
            );
        }
    }

    #[test]
    fn a_font_override_only_wins_when_the_face_exists() {
        assert_eq!(font_of(&MIDNIGHT, None), "Bahnschrift");
        assert_eq!(font_of(&MIDNIGHT, Some("Georgia")), "Georgia");
        assert_eq!(font_of(&MIDNIGHT, Some("georgia")), "Georgia", "case does not matter");
        assert_eq!(font_of(&MIDNIGHT, Some("Comic Sans")), "Bahnschrift", "unknown faces are refused");
        #[cfg(feature = "ultra")]
        assert_eq!(font_of(&EGA, Some("Consolas")), "Consolas");
    }

    #[test]
    fn motion_is_a_ring_and_stillness_is_one_brush() {
        // A still theme — not in the catalogue any more, but the code path has to keep working.
        let still = Theme { cycle: None, ..MIDNIGHT };
        let s = Gradient::new(&still);
        assert_eq!(s.brushes.len(), 1);
        assert_eq!(s.bands, 1);
        assert!(!s.slide);

        // A breathing flat theme is a ring worn as one band: one visible colour, many steps.
        let breath = Gradient::new(&MIDNIGHT);
        assert_eq!(breath.bands, 1, "breath keeps the flat fill");
        assert_eq!(breath.brushes.len(), BREATH_BANDS * 3 + 1);
        assert!(breath.slide);

        // A moving ramp is the same ring, spread across 96 bands. (Ultra catalogue only.)
        #[cfg(feature = "ultra")]
        {
            let ring = Gradient::new(&DRIFT);
            assert_eq!(ring.bands, RING_SEGMENT * 3);
            assert_eq!(ring.brushes.len(), RING_SEGMENT * 3 + 1);
            assert!(ring.slide);
        }

        // Retro keeps sixteen chunky bands and slides the ring through them. (Ultra only.)
        #[cfg(feature = "ultra")]
        {
            let pixel = Gradient::new(&EGA);
            assert_eq!(pixel.bands, PIXEL_BANDS);
            assert_eq!(pixel.brushes.len(), PIXEL_BANDS * 3 + 1);
            assert!(pixel.slide);
        }
    }

    #[test]
    fn mixing_is_linear_in_each_channel() {
        assert_eq!(mix(rgb(0, 0, 0), rgb(255, 255, 255), 0.5), rgb(128, 128, 128));
        assert_eq!(mix(rgb(10, 20, 30), rgb(10, 20, 30), 0.7), rgb(10, 20, 30));
    }
}
