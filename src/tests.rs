//! The app driven as a player would, with real pointer and key events but no window.

use std::path::PathBuf;

use rune::{Env, Key, KeyEvent, Mods, Runtime};

use crate::game::{Cover, Difficulty, Game, Phase};
use crate::state::State;
use crate::store::{Prefs, Theme};
use crate::ui::picker::search;
use crate::{app, ui};

struct Player {
    rt: Runtime<State>,
    dir: Option<PathBuf>,
}

impl Drop for Player {
    fn drop(&mut self) {
        if let Some(dir) = &self.dir {
            std::fs::remove_dir_all(dir).ok();
        }
    }
}

impl Player {
    fn at(path: Option<PathBuf>) -> Self {
        Self::sized(path, ui::window_size(&Prefs::default()))
    }

    fn sized(path: Option<PathBuf>, size: (f32, f32)) -> Self {
        let env = Env { system_dark: false, scale: 2.0 };
        let mut rt = app(path).headless_runtime(size, env);
        rt.frame(0.0);
        Self { rt, dir: None }
    }

    fn new() -> Self {
        Self::at(None)
    }

    fn wait(&mut self, seconds: f64) {
        for _ in 0..(seconds * 60.0).round() as usize {
            self.rt.frame(1.0 / 60.0);
        }
    }

    fn click(&mut self, key: &str) {
        let (x, y) = self.rt.find(key).unwrap_or_else(|| panic!("{key} is not on screen"));
        self.rt.pointer_down(x, y);
        self.rt.pointer_up(x, y);
        self.wait(0.05);
    }

    fn right_click(&mut self, cell: usize) {
        let (x, y) = self.rt.find(&format!("cell-{cell}")).unwrap();
        self.rt.secondary_down(x, y);
        self.rt.secondary_up(x, y);
        self.wait(0.05);
    }

    fn key(&mut self, key: Key) {
        self.rt.key(KeyEvent { key, mods: Mods::default() });
        self.wait(0.05);
    }

    fn type_text(&mut self, text: &str) {
        self.key(Key::Text(text.into()));
    }

    fn cover(&self, cell: usize) -> Cover {
        self.rt.state.game.cells[cell].cover
    }

    fn mine(&self) -> usize {
        self.rt.state.game.cells.iter().position(|c| c.mine).expect("mines are placed")
    }

    fn clear_board(&mut self) {
        for i in 0..self.rt.state.game.cells.len() {
            let cell = self.rt.state.game.cells[i];
            if !cell.mine && cell.cover == Cover::Hidden {
                self.click(&format!("cell-{i}"));
            }
        }
    }
}

#[test]
fn clicking_opens_and_right_clicking_flags() {
    let mut p = Player::new();
    p.click("cell-40");
    assert_eq!((p.cover(40), p.rt.state.game.phase), (Cover::Open, Phase::Playing));
    let mine = p.mine();
    p.right_click(mine);
    assert_eq!(p.cover(mine), Cover::Flagged);
    p.click(&format!("cell-{mine}"));
    assert_eq!(p.rt.state.game.phase, Phase::Playing, "a flag protects its cell");
    p.right_click(mine);
    p.click(&format!("cell-{mine}"));
    assert_eq!(p.rt.state.game.phase, Phase::Lost(mine));
    p.click("new-game");
    assert_eq!(p.rt.state.game.phase, Phase::Ready);
}

#[test]
fn every_cell_can_be_hit_in_both_themes_at_every_size() {
    for theme in Theme::ALL {
        for d in Difficulty::ALL {
            for sidebar in [true, false] {
              let prefs = Prefs { difficulty: d, sidebar, ..Prefs::default() };
              for size in [ui::window_size(&prefs), ui::min_window_size(&prefs), (1600.0, 1000.0)] {
                let mut p = Player::sized(None, size);
                p.rt.update(|s, tx| {
                    s.prefs.sidebar = sidebar;
                    s.set_theme(theme);
                    s.set_difficulty(d, tx);
                });
                p.wait(1.0);
                let count = d.cols() * d.rows();
                for cell in [0, d.cols() - 1, count - d.cols(), count - 1] {
                    p.right_click(cell);
                    assert_eq!(p.cover(cell), Cover::Flagged, "{theme:?} {d:?} sidebar {sidebar} {size:?} cell {cell}");
                }
              }
            }
        }
    }
}

#[test]
fn the_clock_starts_on_the_first_click_and_stops_at_the_end() {
    let mut p = Player::new();
    p.wait(2.0);
    assert_eq!(p.rt.state.elapsed, 0.0);
    p.click("cell-40");
    p.wait(3.0);
    assert!((p.rt.state.elapsed - 3.0).abs() < 0.2, "{}", p.rt.state.elapsed);
    let mine = p.mine();
    p.click(&format!("cell-{mine}"));
    let stopped = p.rt.state.elapsed;
    p.wait(2.0);
    assert_eq!(p.rt.state.elapsed, stopped);
}

#[test]
fn a_win_saves_the_best_time_and_a_slower_one_does_not_replace_it() {
    let dir = std::env::temp_dir().join(format!("minesweeper-best-{}", std::process::id()));
    let path = dir.join("preferences.txt");
    let mut p = Player::at(Some(dir.clone()));
    p.dir = Some(dir);
    p.click("cell-40");
    p.clear_board();
    assert_eq!(p.rt.state.game.phase, Phase::Won);
    assert!(p.rt.state.new_best);
    let best = Prefs::load(&path).best[0].expect("the time is on disk");

    p.click("new-game");
    p.click("cell-40");
    p.wait(20.0);
    p.clear_board();
    assert_eq!(p.rt.state.game.phase, Phase::Won);
    assert!(!p.rt.state.new_best);
    assert_eq!(Prefs::load(&path).best[0], Some(best));
}

#[test]
fn the_board_plays_from_the_keyboard() {
    let mut p = Player::new();
    p.key(Key::Right);
    assert_eq!(p.rt.state.cursor, Some(40), "the first arrow shows the cursor in the middle");
    p.key(Key::Up);
    p.key(Key::Left);
    assert_eq!(p.rt.state.cursor, Some(30));
    p.type_text("f");
    assert_eq!(p.cover(30), Cover::Flagged);
    p.type_text("f");
    p.type_text(" ");
    assert_eq!(p.cover(30), Cover::Open);
    for _ in 0..20 {
        p.key(Key::Left);
    }
    assert_eq!(p.rt.state.cursor, Some(27), "the cursor stops at the edge");
}

#[test]
fn any_emoji_can_be_the_mine() {
    let mut p = Player::new();
    p.click("customise");
    p.wait(0.5);
    p.type_text("octopus");
    p.wait(0.2);
    p.click("🐙");
    assert_eq!(p.rt.state.prefs.mine, "🐙");
    p.key(Key::Escape);
    assert!(!p.rt.state.panel_open);

    // One the list doesn't show, as if pasted, and chosen with Return.
    p.click("customise");
    p.wait(0.5);
    p.type_text("👩🏽‍🚀");
    p.key(Key::Enter);
    assert_eq!(p.rt.state.prefs.mine, "👩🏽‍🚀");
    assert!(!p.rt.state.panel_open);
}

#[test]
fn choosing_a_theme_keeps_the_game_and_the_board_in_place() {
    let mut p = Player::new();
    p.click("cell-40");
    let (cells, place) = (p.rt.state.game.cells.clone(), p.rt.find("cell-40"));
    p.click("customise");
    p.wait(0.5);
    p.click("Classic");
    assert_eq!(p.rt.state.prefs.theme, Theme::Classic);
    p.key(Key::Escape);
    p.wait(0.5);
    assert_eq!((&p.rt.state.game.cells, p.rt.find("cell-40")), (&cells, place));
}

#[test]
fn search_puts_the_obvious_emoji_first() {
    for (query, first) in [("bomb", "💣"), ("ghost", "👻"), ("fire", "🔥"), ("  Pizza ", "🍕"), ("🏴‍☠️", "🏴‍☠️")] {
        assert_eq!(search(query).first().map(|e| e.as_str()), Some(first), "{query}");
    }
    assert!(search("zzzz").is_empty());
}

#[test]
fn scenes_reach_the_moment_they_name() {
    for (name, setup) in ui::scenes::ALL {
        let mut s = State::default();
        setup(&mut s);
        if name.contains("lost") {
            assert!(matches!(s.game.phase, Phase::Lost(_)), "{name}");
        }
        if *name == "won" {
            assert_eq!(s.game.phase, Phase::Won);
        }
    }
    assert_eq!(Game::new(Difficulty::Hard, 1).unflagged(), 99);
}

#[test]
fn covers_ripple_away_from_the_press_over_still_numbers() {
    let mut p = Player::new();
    p.rt.update(|s, _| s.game = Game::new(Difficulty::Easy, 11));
    p.click("cell-0");
    let numbered = p.rt.state.game.cells.iter().position(|c| c.cover == Cover::Open && c.near > 0).unwrap();
    let face = |p: &Player| p.rt.presented(&format!("cell-{numbered}/face")).unwrap().0;
    let early = face(&p);
    p.wait(1.0);
    assert_eq!(early, face(&p), "the number is in its final place from the start");
}

#[test]
fn finished_games_are_listed_counted_and_kept() {
    let dir = std::env::temp_dir().join(format!("minesweeper-past-{}", std::process::id()));
    let mut p = Player::at(Some(dir.clone()));
    p.dir = Some(dir.clone());
    p.click("cell-40");
    p.clear_board();
    p.click("new-game");
    // Leaving a game unfinished doesn't count.
    p.click("cell-40");
    p.click("new-game");
    p.click("cell-40");
    let mine = p.mine();
    p.click(&format!("cell-{mine}"));
    p.wait(0.5);

    let history = p.rt.state.history.clone();
    assert_eq!(history.iter().map(|g| g.won).collect::<Vec<_>>(), [true, false]);
    assert_eq!(history[0].cleared, 100);
    assert!((1..100).contains(&history[1].cleared));
    let (newest, older) = (p.rt.find("game-1").unwrap(), p.rt.find("game-0").unwrap());
    assert!(newest.1 < older.1, "the newest game is on top");

    let reopened = Player::at(Some(dir));
    assert_eq!(reopened.rt.state.history, history);
}

#[test]
fn hiding_the_sidebar_keeps_the_game_and_is_remembered() {
    let dir = std::env::temp_dir().join(format!("minesweeper-sidebar-{}", std::process::id()));
    let mut p = Player::at(Some(dir.clone()));
    p.dir = Some(dir.clone());
    p.click("cell-40");
    let cells = p.rt.state.game.cells.clone();
    assert!(p.rt.find("sidebar").is_some());
    p.click("sidebar-toggle");
    p.wait(1.5);
    assert!(p.rt.find("sidebar").is_none());
    assert_eq!(p.rt.state.held_width, None, "the board fits the window again");
    assert_eq!(p.rt.state.game.cells, cells);
    assert!(!Prefs::load(&dir.join("preferences.txt")).sidebar);
    p.click("sidebar-toggle");
    p.wait(1.5);
    assert!(p.rt.find("sidebar").is_some());
}
