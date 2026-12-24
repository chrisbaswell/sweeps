//! Preferences and best times, kept in one small text file of `key=value` lines.

use std::path::{Path, PathBuf};
use std::{fs, io};

use crate::game::Difficulty;

pub const DEFAULT_MINE: &str = "💣";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    #[default]
    Modern,
    Classic,
}

impl Theme {
    pub const ALL: [Self; 2] = [Self::Modern, Self::Classic];

    pub fn name(self) -> &'static str {
        match self {
            Self::Modern => "Modern",
            Self::Classic => "Classic",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prefs {
    pub difficulty: Difficulty,
    pub theme: Theme,
    pub mine: String,
    /// Fastest win per difficulty, in milliseconds.
    pub best: [Option<u64>; 3],
    pub sidebar: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Self { difficulty: Difficulty::Easy, theme: Theme::Modern, mine: DEFAULT_MINE.into(), best: [None; 3], sidebar: true }
    }
}

impl Prefs {
    /// Reads what it can: a missing file, or a line that makes no sense, leaves the default.
    pub fn load(path: &Path) -> Self {
        fs::read_to_string(path).map(|text| Self::parse(&text)).unwrap_or_default()
    }

    /// Writes beside the file and renames over it, so a crash can't leave half a file.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let temp = path.with_extension("tmp");
        fs::write(&temp, self.format())?;
        fs::rename(temp, path)
    }

    fn parse(text: &str) -> Self {
        let mut prefs = Self::default();
        for (key, value) in text.lines().filter_map(|line| line.split_once('=')) {
            if key == "difficulty" {
                prefs.difficulty = Difficulty::ALL.into_iter().find(|d| d.name() == value).unwrap_or_default();
            } else if key == "theme" {
                prefs.theme = Theme::ALL.into_iter().find(|t| t.name() == value).unwrap_or_default();
            } else if key == "mine" && emojis::get(value).is_some() {
                prefs.mine = value.into();
            } else if key == "sidebar" {
                prefs.sidebar = value != "hidden";
            } else if let Some(name) = key.strip_prefix("best.")
                && let Some(d) = Difficulty::ALL.into_iter().find(|d| d.name() == name)
            {
                prefs.best[d as usize] = value.parse().ok();
            }
        }
        prefs
    }

    fn format(&self) -> String {
        let mut out = format!("difficulty={}\ntheme={}\nmine={}\n", self.difficulty.name(), self.theme.name(), self.mine);
        out += if self.sidebar { "sidebar=shown\n" } else { "sidebar=hidden\n" };
        for d in Difficulty::ALL {
            if let Some(ms) = self.best[d as usize] {
                out += &format!("best.{}={ms}\n", d.name());
            }
        }
        out
    }
}

/// The folder everything is saved in.
pub fn default_dir() -> Option<PathBuf> {
    let home = std::env::home_dir()?;
    Some(home.join("Library/Application Support/Minesweeper"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferences_survive_a_round_trip() {
        let prefs = Prefs {
            difficulty: Difficulty::Hard,
            theme: Theme::Classic,
            mine: "👩🏽‍🚀".into(),
            best: [Some(4_210), None, Some(99_000)],
            sidebar: false,
        };
        let dir = std::env::temp_dir().join(format!("minesweeper-test-{}", std::process::id()));
        let path = dir.join("nested/preferences.txt");
        prefs.save(&path).unwrap();
        assert_eq!(Prefs::load(&path), prefs);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn damaged_preferences_fall_back_to_defaults() {
        assert_eq!(Prefs::load(Path::new("/nonexistent/preferences.txt")), Prefs::default());
        assert_eq!(Prefs::parse("difficulty=Impossible\nmine=not an emoji\nbest.Easy=soon\n\0garbage"), Prefs::default());
    }
}
