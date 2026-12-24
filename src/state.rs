//! Everything the window shows, and every way it can change.

use std::cell::Cell;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rune::{AppHandle, Haptic, ImpactStrength, Key, KeyEvent, LiveRegion, MenuError, TextEdit, Tx};

use crate::game::{Cover, Difficulty, Game, Phase};
use crate::history::{self, Played};
use crate::store::{Prefs, Theme};
use crate::{menu, ui};

pub struct State {
    pub game: Game,
    pub prefs: Prefs,
    /// Bumped for every new game, so the board is drawn afresh instead of un-opening.
    pub round: u32,
    /// Seconds on the clock, frozen when the game ends.
    pub elapsed: f64,
    /// When the clock started, in the app's frame time.
    pub started: Option<f64>,
    /// The finished game's time is already recorded.
    recorded: bool,
    pub new_best: bool,
    /// The cell the keyboard is on, once an arrow key has been used.
    pub cursor: Option<usize>,
    /// The cell the mouse button is held on.
    pub held: Option<usize>,
    pub panel_open: bool,
    pub query: TextEdit,
    /// Where preferences are saved. `None` in tests and snapshots, which must not touch them.
    pub path: Option<PathBuf>,
    /// Every finished game, oldest first.
    pub history: Vec<Played>,
    pub history_path: Option<PathBuf>,
    /// The window's size as last drawn. The view notes it for handlers, which aren't told it.
    pub window: Cell<(f32, f32)>,
    /// While the window grows or shrinks around the sidebar: the width the board's side keeps,
    /// so the board slides over instead of being resized on the way.
    pub held_width: Option<f32>,
    release_at: Option<f64>,
    pub handle: Option<AppHandle<State>>,
}

impl Default for State {
    fn default() -> Self {
        Self::new(Prefs::default())
    }
}

impl State {
    pub fn new(prefs: Prefs) -> Self {
        Self {
            game: Game::new(prefs.difficulty, seed()),
            prefs,
            round: 0,
            elapsed: 0.0,
            started: None,
            recorded: false,
            new_best: false,
            cursor: None,
            held: None,
            panel_open: false,
            query: TextEdit::default(),
            path: None,
            history: Vec::new(),
            history_path: None,
            window: Cell::default(),
            held_width: None,
            release_at: None,
            handle: None,
        }
    }

    pub fn new_game(&mut self) {
        self.game = Game::new(self.prefs.difficulty, seed());
        self.round = self.round.wrapping_add(1);
        (self.elapsed, self.started, self.recorded, self.new_best) = (0.0, None, false, false);
        (self.cursor, self.held) = (None, None);
    }

    pub fn set_difficulty(&mut self, difficulty: Difficulty, tx: &mut Tx) {
        if self.prefs.difficulty == difficulty {
            return;
        }
        self.prefs.difficulty = difficulty;
        self.new_game();
        tx.set_window_size_limits(Some(ui::min_window_size(&self.prefs)), None);
        (self.held_width, self.release_at) = (None, None);
        tx.resize_window(ui::window_size(&self.prefs));
        self.prefs_changed();
    }

    pub fn toggle_sidebar(&mut self, tx: &mut Tx) {
        let (w, h) = self.window.get();
        let board_side = self.held_width.unwrap_or(w - ui::sidebar_width(&self.prefs));
        self.prefs.sidebar = !self.prefs.sidebar;
        (self.held_width, self.release_at) = (Some(board_side), None);
        tx.set_window_size_limits(Some(ui::min_window_size(&self.prefs)), None);
        tx.resize_window((board_side + ui::sidebar_width(&self.prefs), h));
        self.prefs_changed();
    }

    pub fn set_theme(&mut self, theme: Theme) {
        self.prefs.theme = theme;
        self.prefs_changed();
    }

    pub fn set_mine(&mut self, emoji: &str) {
        self.prefs.mine = emoji.into();
        self.prefs_changed();
    }

    pub fn toggle_panel(&mut self, tx: &mut Tx) {
        self.panel_open = !self.panel_open;
        if self.panel_open {
            self.query.clear();
            tx.focus_when_shown("emoji-search", true);
        } else {
            tx.blur();
        }
    }

    pub fn close_panel(&mut self, tx: &mut Tx) {
        if self.panel_open {
            self.toggle_panel(tx);
        }
    }

    pub fn press(&mut self, i: usize, tx: &mut Tx) {
        let before = self.game.phase;
        self.game.press(i);
        self.after_move(before, tx);
    }

    pub fn flag(&mut self, i: usize, tx: &mut Tx) {
        let before = self.game.phase;
        self.game.toggle_flag(i);
        if !self.game.is_over() && self.game.cells[i].cover != Cover::Open {
            tx.haptic(Haptic::Selection);
        }
        self.after_move(before, tx);
    }

    fn after_move(&mut self, before: Phase, tx: &mut Tx) {
        if before == self.game.phase {
            return;
        }
        match self.game.phase {
            Phase::Won => tx.announce("You cleared the board", LiveRegion::Assertive),
            Phase::Lost(_) => {
                tx.haptic(Haptic::Impact(ImpactStrength::Heavy));
                tx.announce("You hit a mine", LiveRegion::Assertive);
            }
            Phase::Ready | Phase::Playing => {}
        }
    }

    /// Runs at the start of every frame and after every input: keeps the clock, and records the
    /// result once the game ends. Returns whether anything on screen changed.
    pub fn tick(&mut self, now: f64, tx: &mut Tx) -> bool {
        let released = self.release_width(now, tx);
        self.tick_game(now, tx) || released
    }

    /// Lets the board fit the window again once the sidebar's move is over. In full screen, or
    /// on a small display, the window couldn't change size and the board makes room here.
    fn release_width(&mut self, now: f64, tx: &mut Tx) -> bool {
        const MOVE: f64 = 0.7;
        if self.held_width.is_none() {
            return false;
        }
        let at = *self.release_at.get_or_insert(now + MOVE);
        if now < at {
            tx.wake_after(Duration::from_secs_f64(at - now));
            return false;
        }
        (self.held_width, self.release_at) = (None, None);
        true
    }

    fn tick_game(&mut self, now: f64, tx: &mut Tx) -> bool {
        match self.game.phase {
            Phase::Ready => false,
            Phase::Playing => {
                let shown = self.elapsed as u64;
                self.elapsed = now - *self.started.get_or_insert(now);
                tx.wake_after(Duration::from_secs_f64(1.001 - self.elapsed.fract()));
                shown != self.elapsed as u64
            }
            Phase::Won | Phase::Lost(_) if self.recorded => false,
            Phase::Won | Phase::Lost(_) => {
                self.recorded = true;
                self.elapsed = self.started.map_or(0.0, |started| now - started);
                let ms = (self.elapsed * 1000.0) as u64;
                self.record(ms);
                if self.game.phase == Phase::Won {
                    let best = &mut self.prefs.best[self.prefs.difficulty as usize];
                    if best.is_none_or(|b| ms < b) {
                        *best = Some(ms);
                        self.new_best = true;
                        self.save();
                    }
                }
                true
            }
        }
    }

    fn record(&mut self, ms: u64) {
        let game = Played {
            ended: SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64),
            difficulty: self.game.difficulty,
            won: self.game.phase == Phase::Won,
            ms,
            cleared: self.game.cleared(),
            mine: self.prefs.mine.clone(),
        };
        if let Some(path) = &self.history_path
            && let Err(error) = history::append(path, &game)
        {
            eprintln!("minesweeper: could not save to {}: {error}", path.display());
        }
        self.history.push(game);
    }

    /// Keys nothing else wanted: play the board without a mouse.
    pub fn key(&mut self, event: &KeyEvent, tx: &mut Tx) -> bool {
        if self.panel_open || event.mods.cmd || event.mods.ctrl || event.mods.alt {
            return false;
        }
        let (cols, rows) = (self.game.difficulty.cols(), self.game.difficulty.rows());
        let at = self.cursor.unwrap_or(rows / 2 * cols + cols / 2);
        let (x, y) = (at % cols, at / cols);
        let to = match &event.key {
            // The first arrow only shows where the cursor is.
            Key::Left | Key::Right | Key::Up | Key::Down if self.cursor.is_none() => at,
            Key::Left => at - usize::from(x > 0),
            Key::Right => at + usize::from(x + 1 < cols),
            Key::Up => at - if y > 0 { cols } else { 0 },
            Key::Down => at + if y + 1 < rows { cols } else { 0 },
            Key::Enter if self.game.is_over() => {
                self.new_game();
                return true;
            }
            Key::Text(t) if t == " " && self.cursor.is_some() => {
                self.press(at, tx);
                at
            }
            Key::Enter if self.cursor.is_some() => {
                self.press(at, tx);
                at
            }
            Key::Text(t) if t.eq_ignore_ascii_case("f") && self.cursor.is_some() => {
                self.flag(at, tx);
                at
            }
            _ => return false,
        };
        self.cursor = Some(to);
        if !self.game.is_over() {
            tx.announce(ui::board::describe(self, to), LiveRegion::Polite);
        }
        true
    }

    fn prefs_changed(&mut self) {
        self.save();
        if let Some(handle) = &self.handle
            && let Err(error) = handle.set_menu(menu::items(&self.prefs))
            && error != MenuError::NotRunning
        {
            eprintln!("minesweeper: could not update the menu bar: {error:?}");
        }
    }

    fn save(&self) {
        if let Some(path) = &self.path
            && let Err(error) = self.prefs.save(path)
        {
            eprintln!("minesweeper: could not save {}: {error}", path.display());
        }
    }
}

fn seed() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64)
}
