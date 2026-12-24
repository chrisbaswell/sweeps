//! Colours and type.

use rune::{Color, Family, TextStyle};

#[derive(Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub ink: Color,
    pub secondary: Color,
    /// The window's colour wherever the system draws no material behind it.
    pub window: Color,
    pub popover: Color,
    /// The sidebar's colour wherever it isn't glass.
    pub sidebar: Color,
    pub control: Color,
    pub thumb: Color,
    pub hairline: Color,
    pub accent: Color,
    pub red: Color,
    pub orange: Color,
    pub green: Color,
}

pub fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            dark,
            ink: Color::WHITE.alpha(0.92),
            secondary: Color::WHITE.alpha(0.62),
            window: Color::srgb(0x1E1E20),
            popover: Color::srgb(0x2A2A2D).alpha(0.86),
            sidebar: Color::srgb(0x29292C),
            control: Color::WHITE.alpha(0.09),
            thumb: Color::WHITE.alpha(0.20),
            hairline: Color::WHITE.alpha(0.12),
            accent: Color::srgb(0x0A84FF),
            red: Color::srgb(0xFF453A),
            orange: Color::srgb(0xFF9F0A),
            green: Color::srgb(0x30D158),
        }
    } else {
        Palette {
            dark,
            ink: Color::BLACK.alpha(0.86),
            secondary: Color::BLACK.alpha(0.58),
            window: Color::srgb(0xF2F2F5),
            popover: Color::srgb(0xFAFAFC).alpha(0.88),
            sidebar: Color::srgb(0xFBFBFD),
            control: Color::BLACK.alpha(0.06),
            thumb: Color::WHITE,
            hairline: Color::BLACK.alpha(0.10),
            accent: Color::srgb(0x007AFF),
            red: Color::srgb(0xFF3B30),
            orange: Color::srgb(0xFF9500),
            green: Color::srgb(0x34C759),
        }
    }
}

impl Palette {
    /// Number colours for the modern board: system hues, darkened in light mode to stay legible.
    pub fn number(&self, near: u8) -> Color {
        let light = [0x0066D6, 0x1F7A34, 0xD70015, 0x5B3FC4, 0xB25000, 0x00748A, 0x1D1D1F, 0x6E6E73];
        let dark = [0x5EB0FF, 0x4CD964, 0xFF6961, 0xB79CFF, 0xFFB340, 0x5DE6FF, 0xF5F5F7, 0xAEAEB2];
        Color::srgb(if self.dark { dark } else { light }[usize::from(near - 1)])
    }
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let f = |a: f32, b: f32| a + (b - a) * t;
    Color { r: f(a.r, b.r), g: f(a.g, b.g), b: f(a.b, b.b), a: f(a.a, b.a) }
}

pub fn ui(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight)
}

/// SF Rounded with figures of equal width, so counters don't jitter.
pub fn rounded(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight).family(Family::Named(".SF NS Rounded")).features("'tnum' 1")
}

/// `m:ss`, growing to `h:mm:ss`.
pub fn clock(seconds: u64) -> String {
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}
