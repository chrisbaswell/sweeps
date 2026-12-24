//! The window's parts, and the measurements they share.

pub mod board;
pub mod hud;
pub mod icons;
pub mod picker;
pub mod scenes;
pub mod sidebar;
pub mod style;

use crate::game::Difficulty;
use crate::store::Prefs;

pub const TOOLBAR: f32 = 52.0;
/// The strip above the board with the counters. Both themes use it, so switching theme never
/// moves the board or resizes the window.
pub const HUD: f32 = 64.0;
pub const FOOTER: f32 = 44.0;
pub const MARGIN: f32 = 24.0;
/// The width the sidebar adds to the window.
pub const SIDEBAR: f32 = 244.0;
const CELL: std::ops::RangeInclusive<f32> = 20.0..=56.0;

fn window_for(d: Difficulty, cell: f32) -> (f32, f32) {
    let width = d.cols() as f32 * cell + 2.0 * MARGIN;
    (width.max(368.0), d.rows() as f32 * cell + TOOLBAR + HUD + FOOTER)
}

/// What the sidebar adds to the window's width right now.
pub fn sidebar_width(prefs: &Prefs) -> f32 {
    if prefs.sidebar { SIDEBAR } else { 0.0 }
}

/// The size a window opens at, with comfortable cells.
pub fn window_size(prefs: &Prefs) -> (f32, f32) {
    let d = prefs.difficulty;
    let (w, h) = window_for(d, match d {
        Difficulty::Easy => 42.0,
        Difficulty::Medium => 34.0,
        Difficulty::Hard => 30.0,
    });
    (w + sidebar_width(prefs), h)
}

pub fn min_window_size(prefs: &Prefs) -> (f32, f32) {
    let (w, h) = window_for(prefs.difficulty, *CELL.start());
    (w + sidebar_width(prefs), h.max(400.0))
}

/// The largest whole-point cell that fits a space this big, sidebar left out.
pub fn cell_size(d: Difficulty, (w, h): (f32, f32)) -> f32 {
    let across = (w - 2.0 * MARGIN) / d.cols() as f32;
    let down = (h - TOOLBAR - HUD - FOOTER) / d.rows() as f32;
    across.min(down).floor().clamp(*CELL.start(), *CELL.end())
}
