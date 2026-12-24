#![forbid(unsafe_code)]

mod game;
mod history;
mod menu;
mod state;
mod store;
mod ui;
mod view;

#[cfg(test)]
mod tests;

use std::path::PathBuf;

use rune::{App, AppSpec, ColorScheme, Titlebar, WindowOptions};

use state::State;
use store::Prefs;

fn main() {
    // Snapshots and scripts render without a window, and must not read or write real scores.
    let dir = if rune::is_headless() { None } else { store::default_dir() };
    rune::set_app_id("local.minesweeper");
    app(dir).run();
}

/// The app, with its preferences and history kept in `dir`.
fn app(dir: Option<PathBuf>) -> App<State> {
    let path = dir.as_ref().map(|d| d.join("preferences.txt"));
    let history_path = dir.as_ref().map(|d| d.join("history.txt"));
    let prefs = path.as_deref().map(Prefs::load).unwrap_or_default();
    let history = history_path.as_deref().map(history::load).unwrap_or_default();
    let spec = AppSpec::<State> {
        scenes: ui::scenes::ALL,
        poll: Some(State::tick),
        on_key: Some(State::key),
        min_size: Some(ui::min_window_size(&prefs)),
        // San Francisco, from the system. Rune's own default is Inter.
        families: ("\".SF NS\", Inter", "ui-monospace"),
        ..AppSpec::new("Minesweeper", ui::window_size(&prefs), State::default, view::view)
    };
    let app = App::new(spec)
        .color_scheme(ColorScheme::System)
        .window_options(WindowOptions::default().transparent(true))
        // The window, the sidebar, and the four controls on glass.
        .max_native_materials(6)
        .titlebar(Titlebar::new(ui::TOOLBAR).traffic_lights(19.0, 19.0));
    let app = menu::items(&prefs).into_iter().fold(app, App::menu_item);
    let handle = app.handle();
    app.init(move || {
        let mut state = State::new(prefs);
        (state.path, state.handle) = (path, Some(handle));
        (state.history_path, state.history) = (history_path, history);
        state
    })
}
