//! The sidebar: how you're doing at the current difficulty, over the games you've finished.

use std::borrow::Cow;
use std::rc::Rc;

use chrono::{Local, NaiveDate};
use rune::tok::motion;
use rune::{Color, El, GrowthSpec, LineCap, ScrollSpec, Shape, SystemMaterial, Transition, Tx, col, el, row, text};

use super::style::{Palette, clock, rounded, ui};
use super::{SIDEBAR, TOOLBAR, icons};
use crate::history::{Played, Stats, heading};
use crate::state::State;

/// The gap around the floating panel.
const EDGE: f32 = 8.0;
const WIDTH: f32 = SIDEBAR - 2.0 * EDGE;
const PAD: f32 = 14.0;
const INNER: f32 = WIDTH - 2.0 * PAD;

/// `day_hours` is whether the Mac shows times on a 24-hour clock.
pub fn panel(s: &State, p: &Palette, window_height: f32, day_hours: bool) -> El {
    col().key("sidebar").absolute(EDGE, EDGE).size(WIDTH, window_height - 2.0 * EDGE).pt(TOOLBAR - EDGE)
        .radius(18.0).continuous_corners().clip_rounded(18.0)
        .fill(p.sidebar).system_material(SystemMaterial::Glass)
        .transition(Transition::offset(-SIDEBAR, 0.0).combined(Transition::opacity()))
        .role("complementary").label("Stats and past games")
        .child(stats(s, p))
        .child(el().w_full().px(PAD).pt(12.0).child(el().w_full().h(1.0).fill(p.hairline)))
        .child(games(s, *p, day_hours))
}

/// Shows and hides the sidebar. It rides in the panel's corner, or beside the window's buttons.
pub fn toggle(s: &State, p: &Palette) -> El {
    let open = s.prefs.sidebar;
    let at = |x: f32, y: f32| [x, y];
    let icon = el().size(18.0, 14.0).radius(3.5).border(1.4, p.ink)
        .child(el().absolute(0.0, 0.0).size(18.0, 14.0).shape(Shape::new().line(at(6.4, 1.0), at(6.4, 13.0), 1.4, LineCap::Butt, p.ink)));
    let button = el().key("sidebar-toggle").absolute(if open { SIDEBAR - EDGE - 40.0 } else { 92.0 }, 9.0)
        .size(34.0, 34.0).center().radius(17.0)
        .role("button").label(if open { "Hide sidebar" } else { "Show sidebar" }).help("Stats and past games (⌃⌘S)").focusable(true)
        .press_scale(0.92).motion(motion::SNAPPY)
        .on_press(|s: &mut State, tx: &mut Tx| s.toggle_sidebar(tx))
        .child(icon);
    if open { button.hover(p.control) } else { button.fill(p.control).system_material(SystemMaterial::Glass) }
}

fn stats(s: &State, p: &Palette) -> El {
    let d = s.prefs.difficulty;
    let stats = Stats::of(&s.history, d);
    let time = |ms: Option<u64>| ms.map_or("–".into(), |ms| clock(ms / 1000));
    let figure = |name: &'static str, value: String| {
        col().w(INNER / 2.0).gap(1.0).role("text").label(format!("{name}: {value}"))
            .child(text(value).font(rounded(19.0, 600.0)).color(p.ink).a11y_hidden())
            .child(text(name).font(ui(11.0, 400.0)).color(p.secondary).a11y_hidden())
    };
    let pair = |a: El, b: El| row().child(a).child(b);
    col().w_full().px(PAD).gap(10.0)
        .child(text(d.name()).font(ui(17.0, 700.0)).color(p.ink))
        .child(pair(
            figure("Played", stats.played.to_string()),
            figure("Win rate", stats.win_rate().map_or("–".into(), |r| format!("{r}%"))),
        ))
        .child(pair(figure("Best time", time(s.prefs.best[d as usize])), figure("Average win", time(stats.average_ms))))
        .child(pair(figure("Win streak", stats.streak.to_string()), figure("Longest streak", stats.longest.to_string())))
}

enum Line {
    Heading(String),
    /// Where the game is in the history.
    Game(usize),
}

/// The history newest first, with a heading wherever the date moves to another group.
fn lines(history: &[Played], today: NaiveDate) -> Vec<Line> {
    let mut lines = Vec::with_capacity(history.len() + 8);
    let mut current = None;
    for (i, game) in history.iter().enumerate().rev() {
        let name = heading(game.when().date_naive(), today);
        if current.as_ref() != Some(&name) {
            lines.push(Line::Heading(name.clone()));
            current = Some(name);
        }
        lines.push(Line::Game(i));
    }
    lines
}

fn games(s: &State, p: Palette, day_hours: bool) -> El {
    if s.history.is_empty() {
        return col().w_full().grow(1.0).center().gap(4.0).px(PAD)
            .child(text("No past games").font(ui(13.0, 600.0)).color(p.ink))
            .child(text("Games you finish appear here").font(ui(12.0, 400.0)).color(p.secondary));
    }
    let today = Local::now().date_naive();
    let lines = Rc::new(lines(&s.history, today));
    let (count, keys) = (lines.len(), lines.clone());
    let items = col().key("past-games").w_full().pt(4.0).pb(10.0).growth(GrowthSpec::default()).virtual_rows(
        count,
        46.0,
        move |_: &State, i| match &keys[i] {
            Line::Heading(name) => Cow::Owned(format!("heading-{name}")),
            Line::Game(n) => Cow::Owned(format!("game-{n}")),
        },
        move |s: &State, i| match &lines[i] {
            Line::Heading(name) => row().w(WIDTH).h(34.0).px(PAD).pt(8.0).center_y().role("heading")
                .child(text(name.clone()).font(ui(12.0, 650.0)).color(p.secondary)),
            Line::Game(n) => past_game(&s.history[*n], &p, today, day_hours),
        },
    );
    col().key("past-games-scroll").w_full().grow(1.0).min_h(0.0).scroll(ScrollSpec { stick_bottom: false }).child(items)
}

fn past_game(game: &Played, p: &Palette, today: NaiveDate, day_hours: bool) -> El {
    let when = game.when();
    let recent = (today - when.date_naive()).num_days() <= 1;
    let when = when.format(if !recent { "%b %-d" } else if day_hours { "%H:%M" } else { "%-I:%M %p" }).to_string();
    let result = if game.won { "Won".into() } else { format!("Lost at {}%", game.cleared) };
    let time = clock(game.ms / 1000);
    let badge = el().size(28.0, 28.0).center().radius(8.0).continuous_corners();
    let badge = if game.won {
        badge.fill(p.green).child(icons::flag(15.0, Color::WHITE))
    } else {
        badge.fill(p.red.alpha(0.16)).child(text(game.mine.clone()).font(ui(16.0, 400.0)))
    };
    let label = format!("{result}, {}, {time}, {when}", game.difficulty.name());
    row().w(WIDTH).h(46.0).px(PAD).gap(10.0).center_y().role("listitem").label(label)
        .child(badge.a11y_hidden())
        .child(col().gap(1.0).a11y_hidden()
            .child(text(result).font(ui(13.0, 600.0)).color(p.ink))
            .child(text(game.difficulty.name()).font(ui(11.0, 400.0)).color(p.secondary)))
        .child(el().grow(1.0))
        .child(col().gap(1.0).items_end().a11y_hidden()
            .child(text(time).font(rounded(13.0, 500.0)).color(p.ink))
            .child(text(when).font(ui(11.0, 400.0)).color(p.secondary)))
}
