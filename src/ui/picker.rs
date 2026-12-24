//! The panel that chooses the board's theme and the emoji used for mines.

use std::borrow::Cow;
use std::rc::Rc;
use std::sync::LazyLock;

use emojis::{Emoji, Group};
use rune::tok::motion;
use rune::{Color, El, GrowthSpec, Key, ScrollSpec, Shape, Transition, Tx, col, el, row, text, text_input};

use super::board::{FACE, SHADE};
use super::icons;
use super::style::{Palette, mix, rounded, ui};
use crate::state::State;
use crate::store::Theme;

const COLUMNS: usize = 8;
const WIDTH: f32 = 320.0;
const INNER: f32 = WIDTH - 32.0;
const SUGGESTED: [&str; 16] =
    ["💣", "💥", "🧨", "🔥", "☠️", "👾", "👻", "🦠", "💩", "🐙", "🦈", "🌶️", "🍄", "🎃", "🪩", "🌋"];

#[derive(Clone)]
enum Row {
    Title(&'static str),
    Emoji(Vec<&'static Emoji>),
}

/// Emoji newer than this have no artwork in macOS yet and would show as blanks.
fn drawable(e: &&'static Emoji) -> bool {
    e.emoji_version().major() <= 17
}

fn rows_of(emoji: impl IntoIterator<Item = &'static Emoji>) -> Vec<Row> {
    let all: Vec<_> = emoji.into_iter().collect();
    all.chunks(COLUMNS).map(|c| Row::Emoji(c.to_vec())).collect()
}

/// Every emoji, under the headings the system picker uses.
static EVERYTHING: LazyLock<Vec<Row>> = LazyLock::new(|| {
    let mut rows = vec![Row::Title("Suggested")];
    rows.extend(rows_of(SUGGESTED.iter().filter_map(|e| emojis::get(e))));
    for group in Group::iter() {
        rows.push(Row::Title(match group {
            Group::SmileysAndEmotion => "Smileys & Emotion",
            Group::PeopleAndBody => "People & Body",
            Group::AnimalsAndNature => "Animals & Nature",
            Group::FoodAndDrink => "Food & Drink",
            Group::TravelAndPlaces => "Travel & Places",
            Group::Activities => "Activities",
            Group::Objects => "Objects",
            Group::Symbols => "Symbols",
            Group::Flags => "Flags",
        }));
        rows.extend(rows_of(group.emojis().filter(drawable)));
    }
    rows
});

/// Emoji matching every word typed, best first. An emoji typed or pasted in finds itself, even
/// one with a skin tone that the list doesn't show.
pub fn search(query: &str) -> Vec<&'static Emoji> {
    let query = query.trim().to_lowercase();
    if let Some(exact) = emojis::get(&query) {
        return vec![exact];
    }
    let words: Vec<&str> = query.split_whitespace().collect();
    let mut found: Vec<(u8, &Emoji)> = emojis::iter()
        .filter(drawable)
        .filter_map(|e| {
            let name = e.name().to_lowercase();
            let has = |w: &&str| name.contains(*w) || e.shortcodes().any(|c| c.contains(*w));
            words.iter().all(has).then(|| {
                let whole_word = name.split(|c: char| !c.is_alphanumeric()).any(|w| w == query);
                let rank = if name == query { 0 } else if whole_word { 1 } else if name.starts_with(&query) { 2 } else { 3 };
                (rank, e)
            })
        })
        .collect();
    found.sort_by_key(|(rank, _)| *rank);
    found.into_iter().map(|(_, e)| e).collect()
}

fn emoji_row(s: &State, p: &Palette, emoji: &[&'static Emoji]) -> El {
    row().w(INNER).h(36.0).children(emoji.iter().map(|&e| {
        let chosen = s.prefs.mine == e.as_str();
        el().key(e.as_str()).size(36.0, 36.0).center().radius(10.0).continuous_corners()
            .role("button").label(e.name()).help(e.name()).checked(chosen)
            .fill(if chosen { p.accent.alpha(0.28) } else { Color::TRANSPARENT })
            .border(1.5, if chosen { p.accent } else { Color::TRANSPARENT })
            .hover(if chosen { p.accent.alpha(0.34) } else { p.control })
            .press_scale(0.9)
            .on_press(move |s: &mut State| s.set_mine(e.as_str()))
            .child(text(e.as_str()).font(ui(23.0, 400.0)))
    }))
}

fn list(s: &State, p: Palette) -> El {
    let rows: Rc<Vec<Row>> = if s.query.text.trim().is_empty() {
        Rc::new(EVERYTHING.clone())
    } else {
        Rc::new(rows_of(search(&s.query.text)))
    };
    if rows.is_empty() {
        return col().w_full().grow(1.0).center().gap(4.0)
            .child(text("No emoji found").font(ui(13.0, 600.0)).color(p.ink))
            .child(text("Try another word, or paste one in").font(ui(12.0, 400.0)).color(p.secondary));
    }
    let (count, keys) = (rows.len(), rows.clone());
    let items = col().key("emoji-rows").w_full().growth(GrowthSpec::default()).virtual_rows(
        count,
        36.0,
        move |_: &State, i| match &keys[i] {
            Row::Title(t) => Cow::Borrowed(*t),
            // An emoji can be both suggested and in its group, so its row number is part of the key.
            Row::Emoji(e) => Cow::Owned(format!("{i}-{}", e[0].as_str())),
        },
        move |s: &State, i| match &rows[i] {
            Row::Title(t) => row().w(INNER).h(30.0).pl(6.0).center_y()
                .child(text(*t).font(ui(11.0, 600.0)).color(p.secondary)),
            Row::Emoji(e) => emoji_row(s, &p, e),
        },
    );
    // Keyed by query, so each search starts at the top.
    col().key(format!("emoji-list-{}", s.query.text)).w_full().grow(1.0).min_h(0.0).scroll(ScrollSpec { stick_bottom: false }).child(items)
}

/// A few cells of a theme, as its picture.
fn preview(theme: Theme, p: &Palette) -> El {
    const S: f32 = 24.0;
    let cells = (0..10).map(|i| {
        let (x, y) = ((i % 5) as f32 * S, (i / 5) as f32 * S);
        let open = [2, 3, 4, 8, 9].contains(&i);
        let number = match i { 2 => Some(1), 3 => Some(2), 8 => Some(1), _ => None };
        let cell = el().absolute(x, y).size(S, S).center();
        match theme {
            Theme::Modern => {
                let blue = mix(Color::srgb(0x4DA3FF), Color::srgb(0x6259EE), (x + y) / (6.0 * S));
                let fill = if i == 6 { p.orange } else if open { p.control } else { blue };
                cell.child(el().size(S - 2.0, S - 2.0).center().radius(5.5).continuous_corners().fill(fill)
                    .children((i == 6).then(|| icons::flag(12.0, Color::WHITE)))
                    .children(number.map(|n| text(n.to_string()).font(rounded(13.0, 700.0)).color(p.number(n)))))
            }
            Theme::Classic => {
                let cell = cell.fill(*FACE);
                let cell = if open {
                    cell.child(el().absolute(0.0, 0.0).size(S, S).shape(Shape::new().rect([0.0, 0.0, S, 1.0], *SHADE).rect([0.0, 0.0, 1.0, S], *SHADE)))
                } else {
                    cell.child(icons::bevel(S, S, 2.0, Color::WHITE, *SHADE))
                };
                let ink = |n| Color::srgb(if n == 1 { 0x0000FF } else { 0x008000 });
                cell.children((i == 6).then(|| icons::classic_flag(15.0)))
                    .children(number.map(|n| text(n.to_string()).font(ui(15.0, 800.0)).color(ink(n))))
            }
        }
    });
    el().size(5.0 * S, 2.0 * S).children(cells).a11y_hidden()
}

fn theme_card(theme: Theme, chosen: bool, p: &Palette) -> El {
    col().key(theme.name()).w((INNER - 10.0) / 2.0).py(10.0).gap(8.0).center_y().radius(14.0).continuous_corners()
        .role("radio").label(format!("{} board", theme.name())).checked(chosen).focusable(true)
        .fill(if chosen { p.accent.alpha(0.14) } else { p.control })
        .border(2.0, if chosen { p.accent } else { Color::TRANSPARENT })
        .press_scale(0.97).motion(motion::SNAPPY)
        .on_press(move |s: &mut State| s.set_theme(theme))
        .child(preview(theme, p))
        .child(text(theme.name()).font(ui(12.0, if chosen { 600.0 } else { 500.0 })).color(p.ink))
}

pub fn panel(s: &State, p: &Palette, window_height: f32) -> El {
    let title = |t: &str| text(t).font(ui(13.0, 650.0)).color(p.ink);
    let field = row().w_full().h(32.0).px(9.0).gap(6.0).center_y().radius(10.0).continuous_corners()
        .fill(p.control).border(1.0, p.hairline)
        .child(icons::magnifier(15.0, p.secondary))
        .child(text_input(&s.query, ui(13.0, 400.0)).single_line().key("emoji-search").label("Search emoji")
            .grow(1.0).color(p.ink).placeholder("Search or paste any emoji", p.secondary)
            .on_edit(|s: &mut State| &mut s.query)
            .on_input_key(|s: &mut State, event, tx: &mut Tx| match event.key {
                Key::Enter => {
                    if !s.query.text.trim().is_empty() && let Some(first) = search(&s.query.text).first() {
                        s.set_mine(first.as_str());
                        s.close_panel(tx);
                    }
                    true
                }
                Key::Escape => {
                    s.close_panel(tx);
                    true
                }
                _ => false,
            }));
    let name = emojis::get(&s.prefs.mine).map_or("", |e| e.name());
    col().key("panel").pin(None, Some(super::TOOLBAR - 4.0), Some(12.0), None)
        .size(WIDTH, (window_height - super::TOOLBAR - 8.0).min(500.0))
        .pt(14.0).px(16.0).gap(10.0).radius(24.0).continuous_corners().clip_rounded(24.0)
        .fill(p.popover).backdrop_blur(36.0).border(1.0, p.hairline)
        .shadow(14.0, 40.0, Color::BLACK.alpha(0.30))
        .transition(Transition::opacity().combined(Transition::scale(0.95)))
        .role("dialog").label("Board and mine")
        .modal_tx(true, |s: &mut State, tx| s.close_panel(tx))
        .child(title("Board"))
        .child(row().gap(10.0).role("radiogroup").label("Board").children(Theme::ALL.map(|t| theme_card(t, s.prefs.theme == t, p))))
        .child(row().w_full().pt(4.0).gap(6.0).center_y()
            .child(title("Mine")).child(el().grow(1.0))
            .child(text(s.prefs.mine.clone()).font(ui(14.0, 400.0)).color(p.ink).a11y_hidden())
            .child(text(name).font(ui(12.0, 400.0)).color(p.secondary)))
        .child(field)
        .child(list(s, *p))
}
