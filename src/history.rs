//! Finished games, one line each in a file that is only ever added to, and what they add up to.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

use chrono::{DateTime, Datelike, Days, Local, NaiveDate};

use crate::game::Difficulty;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Played {
    /// When it ended, in Unix seconds.
    pub ended: i64,
    pub difficulty: Difficulty,
    pub won: bool,
    pub ms: u64,
    /// How much of the safe ground was opened, in percent.
    pub cleared: u8,
    /// The emoji that stood for mines at the time.
    pub mine: String,
}

impl Played {
    fn format(&self) -> String {
        let result = if self.won { "won" } else { "lost" };
        format!("{}\t{}\t{result}\t{}\t{}\t{}\n", self.ended, self.difficulty.name(), self.ms, self.cleared, self.mine)
    }

    fn parse(line: &str) -> Option<Self> {
        let mut fields = line.split('\t');
        let mut next = || fields.next();
        Some(Self {
            ended: next()?.parse().ok()?,
            difficulty: next().and_then(|name| Difficulty::ALL.into_iter().find(|d| d.name() == name))?,
            won: match next()? {
                "won" => true,
                "lost" => false,
                _ => return None,
            },
            ms: next()?.parse().ok()?,
            cleared: next()?.parse().ok().filter(|&c| c <= 100)?,
            mine: next().filter(|e| emojis::get(e).is_some())?.into(),
        })
    }

    pub fn when(&self) -> DateTime<Local> {
        DateTime::from_timestamp(self.ended, 0).unwrap_or_default().with_timezone(&Local)
    }
}

/// Every game on file, oldest first. Lines that make no sense are passed over.
pub fn load(path: &Path) -> Vec<Played> {
    fs::read_to_string(path).map(|text| text.lines().filter_map(Played::parse).collect()).unwrap_or_default()
}

pub fn append(path: &Path, game: &Played) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    OpenOptions::new().create(true).append(true).open(path)?.write_all(game.format().as_bytes())
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub played: usize,
    pub won: usize,
    /// Mean time of the games that were won.
    pub average_ms: Option<u64>,
    /// Wins in a row up to now, and the most there have ever been.
    pub streak: usize,
    pub longest: usize,
}

impl Stats {
    pub fn of(games: &[Played], difficulty: Difficulty) -> Self {
        let mut stats = Self::default();
        let mut total = 0;
        for game in games.iter().filter(|g| g.difficulty == difficulty) {
            stats.played += 1;
            if game.won {
                stats.won += 1;
                stats.streak += 1;
                stats.longest = stats.longest.max(stats.streak);
                total += game.ms;
            } else {
                stats.streak = 0;
            }
        }
        stats.average_ms = (stats.won > 0).then(|| total / stats.won as u64);
        stats
    }

    pub fn win_rate(&self) -> Option<usize> {
        (self.played > 0).then(|| (self.won * 100 + self.played / 2) / self.played)
    }
}

/// The heading a day falls under, as Notes groups them.
pub fn heading(day: NaiveDate, today: NaiveDate) -> String {
    let ago = |days| today.checked_sub_days(Days::new(days)).unwrap_or(today);
    if day >= today {
        "Today".into()
    } else if day == ago(1) {
        "Yesterday".into()
    } else if day >= ago(7) {
        "Previous 7 Days".into()
    } else if day >= ago(30) {
        "Previous 30 Days".into()
    } else if day.year() == today.year() {
        day.format("%B").to_string()
    } else {
        day.year().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(difficulty: Difficulty, won: bool, ms: u64) -> Played {
        Played { ended: 1_798_000_000, difficulty, won, ms, cleared: if won { 100 } else { 40 }, mine: "☠️".into() }
    }

    #[test]
    fn games_are_added_to_the_file_and_damage_is_skipped() {
        let dir = std::env::temp_dir().join(format!("minesweeper-history-{}", std::process::id()));
        let path = dir.join("history.txt");
        let (a, b) = (game(Difficulty::Easy, true, 31_220), game(Difficulty::Hard, false, 9));
        append(&path, &a).unwrap();
        fs::OpenOptions::new().append(true).open(&path).unwrap().write_all(b"12\tEasy\tmaybe\n\nnonsense\n").unwrap();
        append(&path, &b).unwrap();
        assert_eq!(load(&path), [a, b]);
        fs::remove_dir_all(dir).unwrap();
        assert!(load(&path).is_empty());
    }

    #[test]
    fn stats_count_one_difficulty_at_a_time() {
        use Difficulty::{Easy, Hard};
        let games = [game(Easy, true, 10), game(Easy, true, 20), game(Hard, false, 5), game(Easy, false, 99), game(Easy, true, 60)];
        let stats = Stats::of(&games, Easy);
        assert_eq!(stats, Stats { played: 4, won: 3, average_ms: Some(30), streak: 1, longest: 2 });
        assert_eq!(stats.win_rate(), Some(75));
        assert_eq!(Stats::of(&games, Difficulty::Medium).win_rate(), None);
    }

    #[test]
    fn days_fall_under_the_right_heading() {
        let day = |y, m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap();
        let today = day(2027, 3, 2);
        for (when, name) in [
            (day(2027, 3, 2), "Today"),
            (day(2027, 3, 1), "Yesterday"),
            (day(2027, 2, 23), "Previous 7 Days"),
            (day(2027, 2, 22), "Previous 30 Days"),
            (day(2027, 1, 5), "January"),
            (day(2026, 12, 30), "2026"),
        ] {
            assert_eq!(heading(when, today), name);
        }
    }
}
