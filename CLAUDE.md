# HexaGames

HexaGames is sixteen small games (chess, solitaire, sudoku, mines, rolling rock, a drift race and others) for Windows, Android and the browser, written in Rust with egui/eframe.
It is one of the Hexa apps, which look and work alike. `README.md` says what it can do.

## Code
- `games/rules_*.rs`: the rules, which know nothing about the window. The other files in `games/` show them.
- `ui.rs`: the list, the bar, and everything that is saved. `art.rs`: pieces, suits and signs, drawn in code.
- `sound.rs`: the sounds, computed from tones. `Play::heard` of a game tells what changed, and `ui.rs` makes the sound.
- Rolling rock: `games/hill.rs` plays it, `hill_view.rs` draws it in 3D as one sorted list of triangles, and `hill_art.rs`
  computes its textures and the sky. No shaders, so it looks the same with wgpu and glow.
- `hands.rs`: how phones steer in the drift race (arrows or turning, gas button), the same file as in HexaPlay: change both. The sensor is in `web/bridge.js`.
- Drift race: `games/race.rs` plays it, `race_view.rs` draws it with the tools of `hill_view.rs`. Its tracks are `LEVELS` in `rules_tracks.rs`:
  new ones go to the end, because best times are kept under their numbers. Own maps are `OwnMap` there, made in `race_make.rs` and saved in `Save::race_maps`.
  Each cup takes the next four tracks.
  `race::key` names what is kept about a track; the best runs are in `Save::race_ghosts`.
- `theme.rs`: colours of boards and cards. `web.rs` with `web/bridge.js`: the browser.

## Checks
- Run `cargo test` before every commit and, after touching `#[cfg]` lines or web code, build the website.
- `tests/ui.rs` plays every game off-screen and leaves pictures in `target/tmp/shots`.
- Website: `web/build.sh` writes `dist/web`.

## Rules
- A new game: rules with tests in `games/rules_*.rs`, a view that implements `Play`, an entry in `ui::ALL`, a field in `Save`.
- Saved games must keep loading: give new fields a default. Check what was loaded, as `whole()` and `ready()` do.
- The look comes from `vendor/hexa-ui`, a copy of the shared `Software\Shared\hexa-ui`. Never edit the copy: change the
  shared one and run `Software\Shared\sync.ps1`. Without that folder, leave the shared look as it is and say so.
- For colours use `hexa_ui::Palette` or this app's own theme constants. Dark is the default and greys stay neutral.
- The Android app is its website in a small shell (`Software\Shared\android`); `release.ps1 -For android` makes it.
- Releases and the website are made only with `Software\release.ps1`. Raise the version in `Cargo.toml` first.
- Commit every finished change once its tests pass. Push and publish only when asked.
- The `target` folder holds only build output.
- The code is public, under 0BSD (`LICENSE`): commit no private data, addresses or keys. After changing a library or font, run
  `python -X utf8 Shared/licence/make.py <App>` in the `Software` folder, which renews `THIRD-PARTY.txt`.
- On the web, eframe draws with `glow` (see `Cargo.toml`), not wgpu, whose WebGL drawing stays empty in Safari on the iPhone simulator.
