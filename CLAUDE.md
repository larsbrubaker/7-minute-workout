# 7-Minute Workout — working charter

A browser workout coach for phone and desktop: the classic 12-exercise, 7-minute circuit with a
voice coach, beeps, animated exercise pictures, and a history calendar kept in the browser.
Built on agg-gui and shipped as WebAssembly on GitHub Pages. There is no native app: run it in
a local browser (`bun run dev` in `web/`) to try changes.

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
  src/session.rs  the running workout and the coach's cues (voice lines, beeps)
  src/state.rs    AppState: screens, session, settings, history; cues -> Platform
  src/figure/     2D skeleton (FK + IK), keyframed motions per exercise, renderer
  src/ui/         screens: home, workout, complete, history, settings, tab bar
  tests/ui.rs     headless UI tests (WORKOUT_SNAPSHOT_DIR=dir writes PNGs of each screen)
  examples/       figure_sheet (all keyframes in one PNG), make_icons (web/public icons)
workout-web/    cdylib: the browser Platform (speechSynthesis, Web Audio, wake lock,
                localStorage, Date), ?demo history, pause when the page is hidden
web/            index.html + vite bootstrap + manifest (installable on a phone home screen)
```

## Build, test, run

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p workout-web --target wasm32-unknown-unknown -- -D warnings
cargo fmt --package workout-core --package workout-web
wasm-pack build workout-web --target web --out-dir ../web/public/pkg --no-typescript --dev
cd web && bun install && bun run dev      # http://localhost:5173 (and your LAN IP for a phone)
```

`?demo` in the page URL shows a made-up history (and saves nothing). Speech on a phone needs
one tap first (browsers require a gesture); the shell unlocks it on the first touch.
Run `scripts/pre-commit-check.ps1` (or `.sh`) before committing; it mirrors CI.

## Coding standards

- Files stay at or below 800 lines (`tests/file_line_count.rs`); split real modules.
- Every file starts with a comment saying what it is for and how it relates to the rest.
- No `unwrap()` outside tests; `expect` only for impossible states with a clear message.
- No `unsafe`.
