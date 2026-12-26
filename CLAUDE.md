# 7-Minute Workout — working charter

A workout coach for phone and desktop: the classic 12-exercise, 7-minute circuit (or a
routine the user builds from a 26-exercise library) with a voice coach (speech synthesis or a
recorded voice pack), beeps, animated exercise pictures, and a history calendar saved locally
(or in the player's account, on a site that has accounts).
Built on agg-gui and shipped for desktop and WebAssembly. Run `cargo run -p workout-native`
to try the desktop app, or `bun run dev` in `web/` for the browser. Both use the same core.

## The pillars

**All UI through agg-gui.** The page is a bare canvas; every button, label and picture is painted
by agg-gui. The web shell (`workout-web`) only supplies browser services through the core's
`Platform` trait (speech, beeps, wake lock, localStorage, clock). Prefer stock agg-gui widgets
(`FlexColumn`, `Button`, `ToggleSwitch`, `SegmentedControl`, `ScrollView`, `Rebuilder`); write a
custom widget only where the app needs one (the workout view, calendar, figure, tiles).

**Improve agg-gui, don't work around it.** agg-gui is a path dependency on the sibling checkout.
When the app needs something agg-gui lacks, add it there.

**The figure is the seam for 3D.** `figure/` hands out "the skeleton of exercise X at time t"
and "paint it here". A 3D rig and renderer (agg-gui's GPU path) can replace the 2D one behind
those calls later.

**No stubs, test-first fixes.** Every function is complete. Reproduce a bug in a failing test,
fix it, keep the test. Never weaken or delete a test to make it pass.

**Icons are Font Awesome 4.7** by code point (`fonts::fa`). No image icons.

## Layout

```
workout-core/   rlib, everything testable (see src/lib.rs for the module map)
  src/exercises.rs the exercise library (stable keys) and the classic circuit
  src/session.rs  the running workout and the coach's cues (utterances, beeps)
  src/voice/      the coach's lines, voice packs (takes, per-exercise lines, funny takes),
                  coach picking by gender/accent; script.rs writes the actors' script
  src/sync.rs     account sync: the messages and the merge rules (pure)
  src/state/      AppState: screens, session, settings, history; coach.rs (voices),
                  routine.rs (routine editing, Settings tabs), sync.rs (the account)
  src/figure/     2D skeleton (FK + IK), motions (classic.rs, extras.rs), renderer:
                  render.rs (scene, room), body.rs (the athlete), brush.rs (shaded shapes)
  src/ui/         screens: home, workout, complete, history, settings/ (tabs), tab bar
  tests/ui.rs     headless UI tests (WORKOUT_SNAPSHOT_DIR=dir writes PNGs of each screen)
  examples/       figure_sheet (keyframes, --heroes, or one exercise's loop as a PNG),
                  figure_time (paint cost), make_icons (web/public icons),
                  voice_script (voices/SCRIPT.md + .csv)
workout-native/ desktop Platform (embedded MP3 coaches, speech, tones, wake lock, history)
workout-web/    cdylib: the browser Platform (speechSynthesis, Web Audio beeps and voice-pack
                playback, wake lock, localStorage, Date), ?demo history, pause when hidden
web/            index.html + vite bootstrap + manifest (installable on a phone home screen)
  voices-index.ts Vite plugin: indexes public/voices/<pack>/ into voices/index.json
  public/voices/  voice packs (laura, liam, charlie, alice: the built-in coaches); README.md
                  (how to record), SCRIPT.md/.csv (generated)
  scripts/        elevenlabs-voice.ts + coach-lines.ts: generate a coach pack with ElevenLabs
                  (key in web/.env.local, git-ignored)
```

## Playing on Great Friends Games

The site (greatfriendsgames.com, a separate repo) hosts this app and keeps a signed-in player's
history in its database. The page's bridge script and `workout-web` talk through window events:
`gfg:workouts` (a request, JSON), `gfg:workouts-reply`, `gfg:ready`, `gfg:signin`. Without the
bridge nobody answers and the app keeps everything in the browser, so the public build needs no
switch. `src/sync.rs` documents the messages; the site has the other half, so change both together.
The site builds with `bun install --frozen-lockfile`: keep `web/bun.lock` committed.

## Build, test, run

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p workout-web --target wasm32-unknown-unknown -- -D warnings
cargo fmt --package workout-core --package workout-web --package workout-native
wasm-pack build workout-web --target web --out-dir ../web/public/pkg --no-typescript --dev
cd web && bun install && bun run dev      # http://localhost:5173 (and your LAN IP for a phone)
```

`?demo` in the page URL shows a made-up history (and saves nothing). After changing a voice
line or adding an exercise, run `cargo run -p workout-core --example voice_script` (a test
fails while `web/public/voices/SCRIPT.*` are stale). Exercise keys are saved in routines and
name voice-pack folders: never rename one once shipped. Speech on a phone needs
one tap first (browsers require a gesture); the shell unlocks it on the first touch.
Run `scripts/pre-commit-check.ps1` (or `.sh`) before committing; it mirrors CI.

## Coding standards

- Files stay at or below 800 lines (`tests/file_line_count.rs`); split real modules.
- Every file starts with a comment saying what it is for and how it relates to the rest.
- No `unwrap()` outside tests; `expect` only for impossible states with a clear message.
- No `unsafe`.
