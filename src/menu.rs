//! The menu bar.

use rune::{MenuItem, Shortcut};

use crate::game::Difficulty;
use crate::state::State;
use crate::store::{Prefs, Theme};

fn keys(shortcut: &str) -> Shortcut {
    shortcut.parse().expect("menu shortcuts are written correctly")
}

/// The whole set of custom items, ticked to match `prefs`.
pub fn items(prefs: &Prefs) -> Vec<MenuItem<State>> {
    let mut items = vec![
        MenuItem::with_action("New Game", |s: &mut State, _| s.new_game()).id("new").menu("Game").key_equivalent(keys("mod+n")),
        MenuItem::separator().menu("Game"),
    ];
    for (d, shortcut) in Difficulty::ALL.into_iter().zip(["mod+1", "mod+2", "mod+3"]) {
        items.push(
            MenuItem::with_action(d.name(), move |s: &mut State, tx| s.set_difficulty(d, tx))
                .id(d.name())
                .menu("Game")
                .key_equivalent(keys(shortcut))
                .checked(prefs.difficulty == d),
        );
    }
    for theme in Theme::ALL {
        items.push(
            MenuItem::with_action(format!("{} Board", theme.name()), move |s: &mut State, _| s.set_theme(theme))
                .id(theme.name())
                .menu("Board")
                .checked(prefs.theme == theme),
        );
    }
    items.push(
        MenuItem::with_action("Show Sidebar", |s: &mut State, tx| s.toggle_sidebar(tx))
            .id("sidebar")
            .menu("View")
            .key_equivalent(keys("ctrl+cmd+s"))
            .checked(prefs.sidebar),
    );
    items.push(MenuItem::separator().menu("Board"));
    items.push(
        MenuItem::with_action("Board and Mine…", |s: &mut State, tx| s.toggle_panel(tx))
            .id("customise")
            .menu("Board")
            .key_equivalent(keys("mod+,")),
    );
    items
}
