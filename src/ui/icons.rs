//! Small vector drawings, in points on a square of side `s`.

use rune::{Color, El, LineCap, Shape, el};

fn icon(s: f32, shape: Shape) -> El {
    el().size(s, s).shape(shape)
}

pub fn flag(s: f32, color: Color) -> El {
    let at = |x: f32, y: f32| [x * s, y * s];
    icon(s, Shape::new()
        .fill([at(0.30, 0.12), at(0.86, 0.34), at(0.30, 0.58)], color)
        .stroke([at(0.30, 0.12), at(0.86, 0.34), at(0.30, 0.58), at(0.30, 0.12)], s * 0.07, color)
        .line(at(0.27, 0.10), at(0.27, 0.90), s * 0.11, LineCap::Round, color))
}

/// The red pennant on a black stand.
pub fn classic_flag(s: f32) -> El {
    let at = |x: f32, y: f32| [x * s, y * s];
    icon(s, Shape::new()
        .fill([at(0.58, 0.10), at(0.58, 0.56), at(0.14, 0.33)], Color::srgb(0xFF0000))
        .rect([0.52 * s, 0.10 * s, 0.08 * s, 0.68 * s], Color::BLACK)
        .rect([0.32 * s, 0.72 * s, 0.42 * s, 0.08 * s], Color::BLACK)
        .rect([0.20 * s, 0.79 * s, 0.66 * s, 0.11 * s], Color::BLACK))
}

pub fn cross(s: f32, width: f32, color: Color) -> El {
    icon(s, Shape::new()
        .line([0.0, 0.0], [s, s], width, LineCap::Round, color)
        .line([s, 0.0], [0.0, s], width, LineCap::Round, color))
}

pub fn magnifier(s: f32, color: Color) -> El {
    let (c, r) = (0.42 * s, 0.30 * s);
    let ring: Vec<[f32; 2]> = (0..=24)
        .map(|k| (k as f32 / 24.0 * std::f32::consts::TAU).sin_cos())
        .map(|(sin, cos)| [c + r * cos, c + r * sin])
        .collect();
    icon(s, Shape::new()
        .stroke(ring, 1.5, color)
        .line([0.64 * s, 0.64 * s], [0.88 * s, 0.88 * s], 1.7, LineCap::Round, color))
}

/// A bevelled edge `b` thick with mitred corners: `top` on the top and left, `bottom` opposite.
pub fn bevel(w: f32, h: f32, b: f32, top: Color, bottom: Color) -> El {
    el().absolute(0.0, 0.0).size(w, h).shape(Shape::new()
        .fill_crisp([[0.0, 0.0], [w, 0.0], [w - b, b], [b, b], [b, h - b], [0.0, h]], top)
        .fill_crisp([[w, h], [0.0, h], [b, h - b], [w - b, h - b], [w - b, b], [w, 0.0]], bottom))
}

/// One seven-segment digit; `None` leaves every segment dim, and `Some(10)` is a minus sign.
pub fn led_digit(w: f32, h: f32, digit: Option<usize>) -> El {
    // Bits, low to high: top, top right, bottom right, bottom, bottom left, top left, middle.
    const LIT: [u8; 11] = [0x3F, 0x06, 0x5B, 0x4F, 0x66, 0x6D, 0x7D, 0x07, 0x7F, 0x6F, 0x40];
    let lit = digit.map_or(0, |d| LIT[d]);
    let (t, mid) = (w * 0.2, h / 2.0);
    let gap = 0.6;
    let across = |y: f32| {
        let (l, r, k) = (t / 2.0 + gap, w - t / 2.0 - gap, t / 2.0);
        vec![[l, y], [l + k, y - k], [r - k, y - k], [r, y], [r - k, y + k], [l + k, y + k]]
    };
    let down = |x: f32, from: f32, to: f32| {
        let (a, b, k) = (from + gap, to - gap, t / 2.0);
        vec![[x, a], [x + k, a + k], [x + k, b - k], [x, b], [x - k, b - k], [x - k, a + k]]
    };
    let (left, right, top, bottom) = (t / 2.0, w - t / 2.0, t / 2.0, h - t / 2.0);
    let segments = [
        across(top), down(right, top, mid), down(right, mid, bottom), across(bottom),
        down(left, mid, bottom), down(left, top, mid), across(mid),
    ];
    let shape = segments.into_iter().enumerate().fold(Shape::new(), |shape, (k, points)| {
        shape.fill(points, Color::srgb(if lit >> k & 1 == 1 { 0xFF1A0A } else { 0x3A0200 }))
    });
    el().size(w, h).shape(shape)
}
