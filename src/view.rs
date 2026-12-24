//! The window: a toolbar, the board under its counters, and a line of status.
//! Under `rune dev`, edits to function bodies here and in `ui/` patch live without restarting.

use rune::tok::motion;
use rune::{Cx, El, SystemMaterial, el, row, text};

use crate::game::{Difficulty, Phase};
use crate::state::State;
use crate::store::Theme;
use crate::ui::style::{Palette, clock, palette, ui};
use crate::ui::{FOOTER, HUD, TOOLBAR, board, cell_size, hud, picker, sidebar, sidebar_width};

/// How far the classic case reaches past the board.
const CASE: f32 = 10.0;
/// Room kept clear for the window's own buttons and the sidebar's.
const LIGHTS: f32 = 120.0;

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let p = palette(cx.system_dark());
    let (full, h) = cx.window_size();
    s.window.set((full, h));
    // The board's side of the window: its width, and where it starts.
    let w = s.held_width.unwrap_or(full - sidebar_width(&s.prefs));
    let x0 = full - w;
    let d = s.game.difficulty;
    let cell = cell_size(d, (w, h));
    let (bw, bh) = (d.cols() as f32 * cell, d.rows() as f32 * cell);
    let left = (x0 + (w - bw) / 2.0).round();
    let top = TOOLBAR + ((h - TOOLBAR - FOOTER - HUD - bh) / 2.0).max(0.0).round();

    let counters = match s.prefs.theme {
        Theme::Modern => {
            // On a board too narrow for the counters they reach past it on both sides.
            let width = bw.max(hud::MIN_WIDTH);
            hud::modern(s, &p, width).absolute((x0 + (w - width) / 2.0).round(), top)
        }
        Theme::Classic => hud::classic_case(s, (bw, bh), CASE).absolute(left - CASE, top),
    };
    let still = cx.is_reduced_motion();
    el().key("window").w_full().h_full().fill(p.window).system_material(SystemMaterial::Sidebar)
        .children(s.prefs.sidebar.then(|| sidebar::panel(s, &p, h, cx.uses_24_hour_time())))
        .child(toolbar(s, &p, x0, w))
        .child(counters.key(if s.prefs.theme == Theme::Modern { "counters" } else { "case" }))
        .child(board::board(s, &p, cell, still).absolute(left, top + HUD))
        .child(footer(s, &p, x0).key("footer"))
        .children(s.panel_open.then(|| picker::panel(s, &p, h)))
}

fn toolbar(s: &State, p: &Palette, x0: f32, width: f32) -> El {
    const SEGMENT: f32 = 60.0;
    let chosen = s.prefs.difficulty;
    let segments = Difficulty::ALL.map(|d| {
        el().key(d.name()).size(SEGMENT, 28.0).center().radius(14.0)
            .role("radio").label(d.name()).checked(d == chosen).focusable(true)
            .help(format!("{} × {}, {} mines", d.cols(), d.rows(), d.mines()))
            .on_press(move |s: &mut State, tx: &mut rune::Tx| s.set_difficulty(d, tx))
            .child(text(d.name()).font(ui(13.0, if d == chosen { 600.0 } else { 500.0 })).color(p.ink))
    });
    let thumb = el().key("thumb").absolute(3.0 + chosen as usize as f32 * SEGMENT, 3.0).size(SEGMENT, 28.0).radius(14.0)
        .fill(p.thumb).shadow(1.0, 3.0, rune::Color::BLACK.alpha(0.14)).motion(motion::SNAPPY);
    let seg_w = 3.0 * SEGMENT + 6.0;
    let picker = row().key("difficulty").absolute((x0 + (width - seg_w) / 2.0).round().max(LIGHTS), 9.0).size(seg_w, 34.0).px(3.0).center_y().radius(17.0)
        .role("radiogroup").label("Difficulty")
        .fill(p.control).system_material(SystemMaterial::Glass)
        .child(thumb).children(segments);
    let customise = el().key("customise").pin(None, Some(9.0), Some(12.0), None).size(34.0, 34.0).center().radius(17.0)
        .role("button").label("Board and mine").help("Board and mine (⌘,)").focusable(true)
        .fill(p.control).system_material(SystemMaterial::Glass)
        .press_scale(0.92).motion(motion::SNAPPY)
        .on_press(|s: &mut State, tx: &mut rune::Tx| s.toggle_panel(tx))
        .child(text(s.prefs.mine.clone()).font(ui(18.0, 400.0)));
    el().key("toolbar").absolute(0.0, 0.0).w_full().h(TOOLBAR).window_drag().child(picker).child(customise).child(sidebar::toggle(s, p))
}

fn footer(s: &State, p: &Palette, x0: f32) -> El {
    let time = clock(s.elapsed as u64);
    let status = match s.game.phase {
        Phase::Ready => "Click to open, right-click to flag".into(),
        Phase::Playing => String::new(),
        Phase::Won if s.new_best => format!("Cleared in {time}, your best yet"),
        Phase::Won => format!("Cleared in {time}"),
        Phase::Lost(_) => format!("You hit a {}", s.prefs.mine),
    };
    let best = s.prefs.best[s.prefs.difficulty as usize].filter(|_| !s.new_best).map(|ms| format!("Best {}", clock(ms / 1000)));
    let line = |t: String, strong: bool| {
        text(t).font(ui(12.0, if strong { 600.0 } else { 400.0 })).color(if strong { p.ink } else { p.secondary })
    };
    row().key("footer").pin(Some(x0), None, Some(0.0), Some(0.0)).h(FOOTER).px(28.0).pt(6.0).center_y()
        .child(line(status, s.game.is_over()))
        .child(el().grow(1.0))
        .children(best.map(|b| line(b, false)))
}
