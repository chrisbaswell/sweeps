# Minesweeper

A Minesweeper for Mac, built with [Rune](https://github.com/anomalyco/rune).

- Easy (9 × 9, 10 mines), Medium (16 × 16, 40) and Hard (30 × 16, 99). The first click is always safe.
- Click to open, right-click or Control-click to flag. Click a number whose flags are all down to open the rest around it.
- From the keyboard: arrows move, Space opens, F flags, Return starts again after a game ends.
- ⌘, chooses the board (Modern or Classic) and any emoji for the mine.
- The sidebar (⌃⌘S) shows stats for the current difficulty and every finished game.

Everything is saved in `~/Library/Application Support/Minesweeper`: `preferences.txt` has settings and best times, `history.txt` has one line per finished game.

## Build

```sh
cargo build --release
rune bundle --format app --min-macos 26.0 --sign-identity - --bin-path target/release/minesweeper
open target/bundle/Minesweeper.app
```

`rune dev` runs it with live reload. `cargo test` plays the game headlessly. To see one moment as a picture:

```sh
cargo run -- --snap lost.png --scene lost --theme dark --settle
```

## Layout

- `src/game.rs`: the rules, with no UI
- `src/state.rs`: what the window shows and how it changes
- `src/view.rs`, `src/ui/`: the window, both boards, counters and emoji picker
- `src/store.rs`: preferences on disk
- `src/history.rs`: past games on disk, and stats
