//! The counters and the new-game face above the board.

use rune::tok::motion;
use rune::{Color, El, SystemMaterial, el, row, text};

use super::board::{FACE, SHADE};
use super::style::{Palette, clock, rounded, ui};
use super::{HUD, icons};
use crate::game::Phase;
use crate::state::State;

pub const MIN_WIDTH: f32 = 290.0;

fn face(s: &State) -> &'static str {
    match s.game.phase {
        Phase::Won => "😎",
        Phase::Lost(_) => "😵",
        _ if s.held.is_some() => "😮",
        _ => "🙂",
    }
}

fn new_game(button: El) -> El {
    button.key("new-game").role("button").label("New game").help("New game (⌘N)").focusable(true)
        .on_press(|s: &mut State| s.new_game())
}

pub fn modern(s: &State, p: &Palette, width: f32) -> El {
    let reading = |label: &str, value: String| {
        text(value).label(label).font(rounded(24.0, 600.0)).color(p.ink)
    };
    let left = row().w(110.0).gap(6.0).center_y()
        .child(icons::flag(20.0, p.orange))
        .child(reading("Mines left", s.game.unflagged().to_string()));
    let right = row().w(110.0).center_y().child(el().grow(1.0))
        .child(reading("Time", clock(s.elapsed as u64)));
    let button = new_game(el().size(44.0, 44.0).center().radius(22.0).fill(p.control).system_material(SystemMaterial::Glass))
        .press_scale(0.92).motion(motion::SNAPPY)
        .child(text(face(s)).font(ui(25.0, 400.0)));
    row().w(width).h(HUD - 8.0).center_y().px(4.0)
        .child(left).child(el().grow(1.0)).child(button).child(el().grow(1.0)).child(right)
}

/// Three red digits on black, holding at the most they can show.
fn led(label: &str, value: i64) -> El {
    let value = value.clamp(-99, 999);
    let (n, minus) = (value.unsigned_abs() as usize, value < 0);
    let digits = [if minus { 10 } else { n / 100 }, n / 10 % 10, n % 10];
    row().size(58.0, 34.0).center().gap(3.0).fill(Color::BLACK).role("text").label(format!("{label}: {value}"))
        .child(icons::bevel(58.0, 34.0, 1.0, *SHADE, Color::WHITE))
        .children(digits.map(|d| icons::led_digit(14.0, 26.0, Some(d))))
}

/// The grey case around the classic board, `edge` points wider than it on every side.
pub fn classic_case(s: &State, (w, h): (f32, f32), edge: f32) -> El {
    let (cw, ch) = (w + 2.0 * edge, HUD + h + edge);
    let sunk = |x: f32, y: f32, w: f32, h: f32, b: f32| el().absolute(x, y).size(w, h).child(icons::bevel(w, h, b, *SHADE, Color::WHITE));
    let button = new_game(el().size(36.0, 36.0).center().fill(*FACE))
        .child(icons::bevel(36.0, 36.0, 3.0, Color::WHITE, *SHADE))
        .child(text(face(s)).font(ui(22.0, 400.0)));
    let readings = row().absolute(edge, 8.0).size(w, 46.0).px(7.0).center_y()
        .child(led("Mines left", s.game.unflagged().into()))
        .child(el().grow(1.0)).child(button).child(el().grow(1.0))
        .child(led("Time", s.elapsed as i64));
    el().size(cw, ch).fill(*FACE)
        .child(icons::bevel(cw, ch, 3.0, Color::WHITE, *SHADE))
        .child(sunk(edge - 3.0, 7.0, w + 6.0, 48.0, 2.0))
        .child(sunk(edge - 3.0, HUD - 3.0, w + 6.0, h + 6.0, 3.0))
        .child(readings)
}
