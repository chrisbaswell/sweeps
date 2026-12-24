//! The two boards. They share one grid and the same input, and differ only in how a cell looks.

use std::sync::LazyLock;

use rune::tok::motion;
use rune::{Anim, Color, Curve, El, PointerPress, Shadow, Tx, el, text};

use super::icons;
use super::style::{Palette, mix, rounded, ui};
use crate::game::{Cover, Phase};
use crate::state::State;
use crate::store::Theme;

/// The classic grey, and the shadow side of its bevels.
pub static FACE: LazyLock<Color> = LazyLock::new(|| Color::srgb(0xC0C0C0));
pub static SHADE: LazyLock<Color> = LazyLock::new(|| Color::srgb(0x808080));

/// What a cell shows, once the end of the game has had its say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Look {
    Covered,
    Flagged,
    /// A flag on a cell that turned out to be safe.
    WrongFlag,
    Open(u8),
    Mine,
    /// The mine that ended the game.
    Hit,
}

fn look(s: &State, i: usize) -> Look {
    let cell = s.game.cells[i];
    let lost = matches!(s.game.phase, Phase::Lost(_));
    match cell.cover {
        _ if s.game.phase == Phase::Lost(i) => Look::Hit,
        Cover::Open if cell.mine => Look::Hit,
        Cover::Open => Look::Open(cell.near),
        Cover::Flagged if lost && !cell.mine => Look::WrongFlag,
        Cover::Flagged => Look::Flagged,
        Cover::Hidden if lost && cell.mine => Look::Mine,
        Cover::Hidden => Look::Covered,
    }
}

/// How a screen reader names a cell.
pub fn describe(s: &State, i: usize) -> String {
    let cols = s.game.difficulty.cols();
    let what = match look(s, i) {
        Look::Covered => "covered".into(),
        Look::Flagged => "flagged".into(),
        Look::WrongFlag => "wrongly flagged".into(),
        Look::Open(0) => "clear".into(),
        Look::Open(1) => "1 mine nearby".into(),
        Look::Open(n) => format!("{n} mines nearby"),
        Look::Mine | Look::Hit => "mine".into(),
    };
    format!("Row {}, column {}, {what}", i / cols + 1, i % cols + 1)
}

/// The whole grid, `size` points to a cell. `still` leaves out the ripple.
pub fn board(s: &State, p: &Palette, size: f32, still: bool) -> El {
    let d = s.game.difficulty;
    let (w, h) = (d.cols() as f32 * size, d.rows() as f32 * size);
    let cells = (0..s.game.cells.len()).map(|i| {
        let (x, y) = ((i % d.cols()) as f32, (i / d.cols()) as f32);
        let face = match s.prefs.theme {
            Theme::Modern => modern(s, p, i, size, still),
            Theme::Classic => classic(s, i, size),
        };
        let ring = (s.cursor == Some(i)).then(|| {
            let (inset, radius) = if s.prefs.theme == Theme::Modern { (0.0, size * 0.26) } else { (1.0, 0.0) };
            el().absolute(inset, inset).size(size - 2.0 * inset, size - 2.0 * inset).radius(radius)
                .border(2.5, if s.prefs.theme == Theme::Modern { p.ink } else { Color::srgb(0x0000FF) })
        });
        let pressable = !s.game.is_over() && !matches!(look(s, i), Look::Flagged | Look::Open(0));
        el().key(format!("cell-{i}")).absolute(x * size, y * size).size(size, size)
            .role("button").label(describe(s, i))
            .on_press(move |s: &mut State, tx: &mut Tx| {
                s.cursor = None;
                s.press(i, tx);
            })
            .on_secondary_press(move |s: &mut State, _: PointerPress, tx: &mut Tx| {
                s.cursor = None;
                s.flag(i, tx);
            })
            .on_pressing_change(move |s: &mut State, down, _| s.held = (down && pressable).then_some(i))
            .child(face)
            .children(ring)
    });
    // Keyed by round and theme: a new game is a new board, not the old one closing up again.
    el().key(format!("board-{}-{}", s.prefs.theme.name(), s.round)).size(w, h).children(cells)
}

fn mine(s: &State, size: f32) -> El {
    text(s.prefs.mine.clone()).font(ui(size, 400.0)).a11y_hidden()
}

fn modern(s: &State, p: &Palette, i: usize, size: f32, still: bool) -> El {
    let d = s.game.difficulty;
    let (x, y) = ((i % d.cols()) as f32, (i / d.cols()) as f32);
    let (ox, oy) = ((s.game.origin % d.cols()) as f32, (s.game.origin / d.cols()) as f32);
    let gap = if size >= 28.0 { 3.0 } else { 2.0 };
    let side = size - gap;
    let radius = side * 0.24;
    let look = look(s, i);
    let covered = matches!(look, Look::Covered | Look::Flagged | Look::WrongFlag);

    let ground = match look {
        Look::Hit => p.red,
        Look::Mine => p.red.alpha(0.16),
        _ if p.dark => Color::WHITE.alpha(0.055),
        _ => Color::BLACK.alpha(0.045),
    };
    let content = match look {
        Look::Open(n) if n > 0 => Some(text(n.to_string()).font(rounded(side * 0.56, 700.0)).color(p.number(n)).a11y_hidden()),
        Look::Mine | Look::Hit => Some(mine(s, side * 0.56)),
        _ => None,
    };

    // One wash of colour runs corner to corner over the whole board.
    let along = (x / d.cols() as f32 + y / d.rows() as f32) / 2.0;
    let base = match look {
        Look::Flagged if s.game.phase == Phase::Won => p.green,
        Look::Flagged => p.orange,
        Look::WrongFlag => Color::srgb(0x8E8E93),
        _ if p.dark => mix(Color::srgb(0x3D8BF2), Color::srgb(0x5A4FDB), along),
        _ => mix(Color::srgb(0x55AEFF), Color::srgb(0x6A62F2), along),
    };
    let mark = match look {
        Look::Flagged => Some(icons::flag(side * 0.54, Color::WHITE)),
        Look::WrongFlag => Some(el().size(side * 0.54, side * 0.54).center()
            .child(icons::flag(side * 0.54, Color::WHITE.alpha(0.55)).absolute(0.0, 0.0))
            .child(icons::cross(side * 0.42, 2.5, p.red))),
        _ => None,
    };
    // Covers leave in a ripple from the cell that was pressed; mines follow more slowly.
    let distance = (x - ox).hypot(y - oy);
    let delay = if still { 0.0 } else { distance * if look == Look::Mine { 0.045 } else { 0.016 } };
    let lift = Anim { delay, ..Anim::new(Curve::ease_in_out(0.16)) };
    // Keyed, or a number appearing before it would take over the cover's place and motion.
    let mut cover = el().key("cover").absolute(0.0, 0.0).size(side, side).center().radius(radius).continuous_corners()
        .gradient(mix(base, Color::WHITE, 0.10), mix(base, Color::BLACK, 0.04))
        .box_shadow(Shadow { x: 0.0, y: 1.0, blur: 0.0, spread: 0.0, color: Color::WHITE.alpha(if p.dark { 0.20 } else { 0.34 }), inset: true })
        .motion(motion::SNAPPY)
        .opacity(if covered { 1.0 } else { 0.0 })
        .opacity_motion(lift)
        .children(mark);
    if s.held == Some(i) && look == Look::Covered {
        cover = cover.scale(0.9);
    } else if covered && !s.game.is_over() {
        cover = cover.hover_brightness(1.09);
    }
    el().absolute(gap / 2.0, gap / 2.0).size(side, side).center().radius(radius).continuous_corners()
        .fill(ground)
        .children(content.map(|c| c.key("face")))
        .child(cover)
}

fn classic(s: &State, i: usize, size: f32) -> El {
    const NUMBERS: [u32; 8] = [0x0000FF, 0x008000, 0xFF0000, 0x000080, 0x800000, 0x008080, 0x000000, 0x808080];
    let look = look(s, i);
    let raised = matches!(look, Look::Covered | Look::Flagged) && s.held != Some(i);
    let tile = el().absolute(0.0, 0.0).size(size, size).center()
        .fill(if look == Look::Hit { Color::srgb(0xFF0000) } else { *FACE });
    let tile = if raised {
        tile.child(icons::bevel(size, size, (size * 0.1).round().max(2.0), Color::WHITE, *SHADE))
    } else {
        tile.child(el().absolute(0.0, 0.0).size(size, 1.0).fill(*SHADE)).child(el().absolute(0.0, 0.0).size(1.0, size).fill(*SHADE))
    };
    match look {
        Look::Flagged => tile.child(icons::classic_flag(size * 0.62)),
        Look::Open(n) if n > 0 => {
            tile.child(text(n.to_string()).font(ui(size * 0.66, 800.0)).color(Color::srgb(NUMBERS[usize::from(n) - 1])).a11y_hidden())
        }
        Look::Mine | Look::Hit => tile.child(mine(s, size * 0.6)),
        Look::WrongFlag => tile.child(mine(s, size * 0.6)).child(
            el().absolute(0.0, 0.0).size(size, size).center().child(icons::cross(size * 0.6, 2.5, Color::srgb(0xFF0000))),
        ),
        Look::Covered | Look::Open(_) => tile,
    }
}
