# Sweeps

A minesweeper game for Mac, built with [Rune](https://github.com/anomalyco/rune).

- Easy (9 × 9, 10 mines), Medium (16 × 16, 40) and Hard (30 × 16, 99). The first click is always safe.
- Click to open, right-click or Control-click to flag. Click a number whose flags are all down to open the rest around it.
- From the keyboard: arrows move, Space opens, F flags, Return starts again after a game ends.
- ⌘, chooses the board (Modern or Classic) and any emoji for the mine.
- The sidebar (⌃⌘S) shows stats for the current difficulty and every finished game.

Everything is saved in `~/Library/Application Support/Sweeps`: `preferences.txt` has settings and best times, `history.txt` has one line per finished game.

## Download

[Download Sweeps](https://github.com/chrisbaswell/sweeps/releases/latest/download/Sweeps.zip), unzip it and move it to your Applications folder. It needs a Mac with Apple silicon on macOS 26 or later.

Apple hasn't notarized this build, so macOS blocks it the first time. Try to open it once, then go to System Settings > Privacy & Security and click Open Anyway.

## Before you build

You need a Mac on macOS 26 or later. Install these once:

1. Apple's Command Line Tools. The full Xcode app isn't needed.

   ```sh
   xcode-select --install
   ```

2. [Rust](https://rustup.rs). Sweeps is built with 1.99.1. Open a new terminal window afterwards so `cargo` is found.

   ```sh
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

3. Rune's command-line tool, which packages the app. Use the same revision as `rune` in `Cargo.toml`.

   ```sh
   cargo install --git https://github.com/anomalyco/rune --rev fe9b5cfd5409a32d66958d3ecad4645197ae2c75 rune-cli
   ```

Cargo downloads everything else during the first build. `rune doctor` checks the setup if something doesn't work.

## Build

From this folder:

```sh
cargo build --release
rune bundle --format app --min-macos 26.0 --sign-identity - --bin-path target/release/sweeps
open target/bundle/Sweeps.app
```

`rune dev` runs it and restarts it when the code changes. `cargo test` plays the game headlessly. To see one moment as a picture:

```sh
cargo run -- --snap lost.png --scene lost --theme dark --settle
```

## Layout

- `src/game.rs`: the rules, with no UI
- `src/state.rs`: what the window shows and how it changes
- `src/view.rs`, `src/ui/`: the window, both boards, counters and emoji picker
- `src/store.rs`: preferences on disk
- `src/history.rs`: past games on disk, and stats
- `website/`: the site, plain files with nothing to build. Its screenshots are the `website` scene at 1192 × 640
