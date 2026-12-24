//! The rules of Minesweeper, with no knowledge of how they are drawn.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Difficulty {
    #[default]
    Easy,
    Medium,
    Hard,
}

impl Difficulty {
    pub const ALL: [Self; 3] = [Self::Easy, Self::Medium, Self::Hard];

    pub fn cols(self) -> usize {
        match self {
            Self::Easy => 9,
            Self::Medium => 16,
            Self::Hard => 30,
        }
    }

    pub fn rows(self) -> usize {
        match self {
            Self::Easy => 9,
            Self::Medium | Self::Hard => 16,
        }
    }

    pub fn mines(self) -> usize {
        match self {
            Self::Easy => 10,
            Self::Medium => 40,
            Self::Hard => 99,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Easy => "Easy",
            Self::Medium => "Medium",
            Self::Hard => "Hard",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cover {
    #[default]
    Hidden,
    Flagged,
    Open,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cell {
    pub mine: bool,
    /// Mines in the eight surrounding cells.
    pub near: u8,
    pub cover: Cover,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// No cell opened yet, so the mines aren't placed either.
    Ready,
    Playing,
    Won,
    /// The mine that ended the game.
    Lost(usize),
}

pub struct Game {
    pub difficulty: Difficulty,
    pub cells: Vec<Cell>,
    pub phase: Phase,
    /// The cell the last move was made on; reveals ripple out from here.
    pub origin: usize,
    rng: u64,
}

impl Game {
    pub fn new(difficulty: Difficulty, seed: u64) -> Self {
        let count = difficulty.cols() * difficulty.rows();
        Self { difficulty, cells: vec![Cell::default(); count], phase: Phase::Ready, origin: 0, rng: seed }
    }

    pub fn is_over(&self) -> bool {
        matches!(self.phase, Phase::Won | Phase::Lost(_))
    }

    /// Mines left to flag. Negative when more flags are down than there are mines.
    pub fn unflagged(&self) -> i32 {
        let flags = self.cells.iter().filter(|c| c.cover == Cover::Flagged).count();
        self.difficulty.mines() as i32 - flags as i32
    }

    /// How much of the safe ground is open, in whole percent, reaching 100 only when all of it is.
    pub fn cleared(&self) -> u8 {
        let safe = self.cells.len() - self.difficulty.mines();
        let open = self.cells.iter().filter(|c| !c.mine && c.cover == Cover::Open).count();
        (open * 100 / safe) as u8
    }

    pub fn neighbours(&self, i: usize) -> impl Iterator<Item = usize> + use<> {
        let (cols, rows) = (self.difficulty.cols() as isize, self.difficulty.rows() as isize);
        let (x, y) = (i as isize % cols, i as isize / cols);
        (-1..=1).flat_map(move |dy| (-1..=1).map(move |dx| (dx, dy)))
            .filter(|&d| d != (0, 0))
            .map(move |(dx, dy)| (x + dx, y + dy))
            .filter(move |&(x, y)| x >= 0 && x < cols && y >= 0 && y < rows)
            .map(move |(x, y)| (y * cols + x) as usize)
    }

    /// Opens a hidden cell, or, on an open number whose flags are all down, its other neighbours.
    pub fn press(&mut self, i: usize) {
        if self.is_over() {
            return;
        }
        self.origin = i;
        match self.cells[i].cover {
            Cover::Flagged => {}
            Cover::Hidden => {
                if self.phase == Phase::Ready {
                    self.place_mines(i);
                    self.phase = Phase::Playing;
                }
                self.open(i);
            }
            Cover::Open => {
                let flags = self.neighbours(i).filter(|&n| self.cells[n].cover == Cover::Flagged).count();
                if self.cells[i].near > 0 && flags == usize::from(self.cells[i].near) {
                    for n in self.neighbours(i) {
                        self.open(n);
                    }
                }
            }
        }
        self.check_win();
    }

    pub fn toggle_flag(&mut self, i: usize) {
        if self.is_over() {
            return;
        }
        let cover = &mut self.cells[i].cover;
        *cover = match *cover {
            Cover::Hidden => Cover::Flagged,
            Cover::Flagged => Cover::Hidden,
            Cover::Open => return,
        };
    }

    /// The first press is always on a blank cell: it and its neighbours never hold a mine.
    fn place_mines(&mut self, first: usize) {
        let mut free: Vec<usize> = (0..self.cells.len()).filter(|&i| i != first).collect();
        for n in self.neighbours(first) {
            free.retain(|&i| i != n);
        }
        for _ in 0..self.difficulty.mines() {
            let mine = free.swap_remove(self.random(free.len()));
            self.cells[mine].mine = true;
            for n in self.neighbours(mine) {
                self.cells[n].near += 1;
            }
        }
    }

    /// Opens `start`, flooding across blank cells with a stack, so big boards can't recurse deep.
    fn open(&mut self, start: usize) {
        let mut stack = vec![start];
        while let Some(i) = stack.pop() {
            if self.cells[i].cover != Cover::Hidden {
                continue;
            }
            self.cells[i].cover = Cover::Open;
            if self.cells[i].mine {
                if !self.is_over() {
                    self.phase = Phase::Lost(i);
                }
            } else if self.cells[i].near == 0 {
                stack.extend(self.neighbours(i));
            }
        }
    }

    fn check_win(&mut self) {
        if self.phase != Phase::Playing || self.cells.iter().any(|c| !c.mine && c.cover != Cover::Open) {
            return;
        }
        self.phase = Phase::Won;
        for cell in self.cells.iter_mut().filter(|c| c.mine) {
            cell.cover = Cover::Flagged;
        }
    }

    /// SplitMix64, reduced to `0..bound` without modulo bias worth noticing at these sizes.
    fn random(&mut self, bound: usize) -> usize {
        self.rng = self.rng.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((u128::from(z ^ (z >> 31)) * bound as u128) >> 64) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An easy board with mines exactly where asked.
    fn board(mines: &[usize]) -> Game {
        let mut g = Game::new(Difficulty::Easy, 0);
        for &m in mines {
            g.cells[m].mine = true;
            for n in g.neighbours(m) {
                g.cells[n].near += 1;
            }
        }
        g.phase = Phase::Playing;
        g
    }

    #[test]
    fn first_press_is_blank_and_the_mine_count_is_right_everywhere() {
        for d in Difficulty::ALL {
            for first in 0..d.cols() * d.rows() {
                let mut g = Game::new(d, first as u64 * 7919);
                g.press(first);
                assert_eq!(g.cells.iter().filter(|c| c.mine).count(), d.mines());
                assert_eq!((g.cells[first].near, g.cells[first].cover), (0, Cover::Open));
                assert!(!matches!(g.phase, Phase::Lost(_)));
                for i in 0..g.cells.len() {
                    let near = g.neighbours(i).filter(|&n| g.cells[n].mine).count();
                    assert_eq!(near, usize::from(g.cells[i].near));
                }
            }
        }
    }

    #[test]
    fn neighbours_stop_at_the_edges() {
        let g = Game::new(Difficulty::Easy, 0);
        assert_eq!(g.neighbours(0).collect::<Vec<_>>(), [1, 9, 10]);
        assert_eq!(g.neighbours(8).count(), 3);
        assert_eq!(g.neighbours(4).count(), 5);
        assert_eq!(g.neighbours(40).count(), 8);
    }

    #[test]
    fn a_flood_stops_at_numbers_and_leaves_flags() {
        // A wall of mines down column 4 splits the board.
        let mut g = board(&[4, 13, 22, 31, 40, 49, 58, 67, 76]);
        g.toggle_flag(1);
        g.press(0);
        assert_eq!(g.cells[1].cover, Cover::Flagged);
        assert_eq!(g.cells[3].cover, Cover::Open);
        assert_eq!(g.cells[5].cover, Cover::Hidden);
        assert_eq!(g.phase, Phase::Playing);
    }

    #[test]
    fn flags_protect_and_count() {
        let mut g = board(&[0]);
        g.toggle_flag(0);
        g.press(0);
        assert_eq!((g.phase, g.unflagged()), (Phase::Playing, 9));
        g.toggle_flag(0);
        g.press(0);
        assert_eq!(g.phase, Phase::Lost(0));
        g.toggle_flag(5);
        assert_eq!(g.cells[5].cover, Cover::Hidden, "a finished game is frozen");
    }

    #[test]
    fn chording_needs_the_right_number_of_flags() {
        let mut g = board(&[0, 80]);
        g.press(10);
        g.press(10);
        assert_eq!(g.cells[1].cover, Cover::Hidden, "no flag, no chord");
        g.toggle_flag(0);
        g.press(10);
        assert_eq!(g.cells[1].cover, Cover::Open);

        let mut g = board(&[0, 80]);
        g.press(10);
        g.toggle_flag(1);
        g.press(10);
        assert_eq!(g.phase, Phase::Lost(0), "a wrong flag costs the game");
    }

    #[test]
    fn opening_every_safe_cell_wins_and_flags_the_rest() {
        let mut g = Game::new(Difficulty::Hard, 42);
        g.press(100);
        for i in 0..g.cells.len() {
            if !g.cells[i].mine && g.cells[i].cover == Cover::Hidden {
                g.press(i);
            }
        }
        assert_eq!((g.phase, g.unflagged()), (Phase::Won, 0));
    }

    #[test]
    fn different_seeds_make_different_boards() {
        let mines = |seed| {
            let mut g = Game::new(Difficulty::Easy, seed);
            g.press(40);
            g.cells.iter().map(|c| c.mine).collect::<Vec<_>>()
        };
        assert_eq!(mines(1), mines(1));
        assert_ne!(mines(1), mines(2));
    }
}
