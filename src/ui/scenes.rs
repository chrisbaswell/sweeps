//! Named moments for snapshots: `sweeps --snap out.png --scene lost`.

use crate::game::{Cover, Difficulty, Game, Phase};
use crate::history::Played;
use crate::state::State;
use crate::store::Theme;

type Scene = (&'static str, fn(&mut State));

pub const ALL: &[Scene] = &[
    ("ready", |s| s.prefs.sidebar = false),
    ("history", |s| {
        play(s, Difficulty::Easy);
        past(s);
    }),
    // The pictures on the website.
    ("website", |s| {
        play(s, Difficulty::Hard);
        past(s);
        for (i, game) in s.history.iter_mut().enumerate().filter(|(i, _)| i % 3 != 2) {
            game.difficulty = Difficulty::Hard;
            game.ms = 163_000 + (i as u64 * 23_417) % 90_000;
        }
        s.prefs.best[2] = s.history.iter().filter(|g| g.won && g.difficulty == Difficulty::Hard).map(|g| g.ms).min();
    }),
    ("classic-history", |s| {
        classic(s, play);
        past(s);
    }),
    ("playing", |s| play(s, Difficulty::Easy)),
    ("medium", |s| play(s, Difficulty::Medium)),
    ("hard", |s| play(s, Difficulty::Hard)),
    ("lost", |s| lose(s, Difficulty::Easy)),
    ("won", |s| win(s, Difficulty::Easy)),
    ("panel", |s| {
        play(s, Difficulty::Easy);
        s.panel_open = true;
    }),
    ("search", |s| {
        s.panel_open = true;
        s.query = rune::TextEdit::new("fire");
    }),
    ("classic", |s| classic(s, play)),
    ("classic-lost", |s| classic(s, lose)),
    ("classic-hard", |s| {
        s.prefs.theme = Theme::Classic;
        play(s, Difficulty::Hard);
    }),
    ("cursor", |s| {
        play(s, Difficulty::Easy);
        s.cursor = Some(40);
    }),
];

/// A few weeks of finished games.
fn past(s: &mut State) {
    let now = chrono::Local::now().timestamp();
    let hours = [900, 800, 300, 120, 100, 76, 50, 27, 25, 3, 1, 0];
    s.history = hours.iter().enumerate().map(|(i, h)| {
        let won = i % 3 != 1;
        Played {
            ended: now - h * 3600,
            difficulty: if i % 4 == 2 { Difficulty::Medium } else { Difficulty::Easy },
            won,
            ms: 41_000 + (i as u64 * 7_919) % 60_000,
            cleared: if won { 100 } else { 23 + 5 * i as u8 },
            mine: if i % 2 == 0 { "💣" } else { "👻" }.into(),
        }
    }).collect();
    s.prefs.best[0] = Some(41_000);
}

fn classic(s: &mut State, then: fn(&mut State, Difficulty)) {
    s.prefs.theme = Theme::Classic;
    then(s, Difficulty::Easy);
}

/// About half way through a fixed board, with a few flags down.
fn play(s: &mut State, d: Difficulty) {
    s.prefs.difficulty = d;
    s.game = Game::new(d, 11);
    s.started = Some(-83.0);
    let n = s.game.cells.len();
    s.game.press(n / 2 + d.cols() / 3);
    for i in (0..n).step_by(7) {
        if !s.game.cells[i].mine && i > n / 3 {
            s.game.press(i);
        }
    }
    for i in 0..n {
        let known = s.game.neighbours(i).filter(|&k| s.game.cells[k].cover == Cover::Open).count() > 3;
        if s.game.cells[i].mine && known {
            s.game.toggle_flag(i);
        }
    }
}

fn lose(s: &mut State, d: Difficulty) {
    play(s, d);
    let hidden = |s: &State, mine| {
        (0..s.game.cells.len()).find(|&i| s.game.cells[i].cover == Cover::Hidden && s.game.cells[i].mine == mine)
    };
    if let Some(wrong) = hidden(s, false) {
        s.game.toggle_flag(wrong);
    }
    if let Some(mine) = hidden(s, true) {
        s.game.press(mine);
    }
    debug_assert!(matches!(s.game.phase, Phase::Lost(_)));
}

fn win(s: &mut State, d: Difficulty) {
    play(s, d);
    for i in 0..s.game.cells.len() {
        if !s.game.cells[i].mine && s.game.cells[i].cover == Cover::Hidden {
            s.game.press(i);
        }
    }
}
