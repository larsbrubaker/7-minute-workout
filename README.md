# 7 Minute Workout

[![7 Minute Workout](readme_hero.png)](https://larsbrubaker.github.io/7-minute-workout/)

The classic 7-minute workout on your phone or desktop: twelve exercises (or your
own routine), 30 seconds each with 10 seconds of rest, a voice coach, animated pictures of every exercise, and a
history calendar of the days you worked out.

**[Open the app](https://larsbrubaker.github.io/7-minute-workout/)** — on a phone, use "Add to
Home Screen" to keep it one tap away.

## Desktop

Choose **Install** on the 7-Minute Workout card in [Rust Apps Launcher](https://github.com/larsbrubaker/Launcher/releases/latest)
0.1.8 or later, or download the [macOS, Windows or Linux package](https://github.com/larsbrubaker/7-minute-workout/releases/latest).
The desktop app includes the four recorded coaches for offline use. On Linux, install
`espeak` for optional system speech. Settings and history live in `7MinuteWorkout/history.json`
under the user's local application data directory.

From the sibling checkouts described below, run `cargo run -p workout-native`.
Linux builds need ALSA development headers (`libasound2-dev` on Ubuntu).

## Features

- **The standard circuit** in its published order: jumping jacks, wall sit, push-ups, crunches,
  step-ups, squats, triceps dips, plank, high knees, lunges, push-up and rotation, side plank.
- **Your own routine**: swap any exercise, add more at the end, reorder or remove them, from a
  library of 26 (the classic twelve plus bicep curls, plié squats, burpees, mountain climbers,
  butt kicks, glute bridges, calf raises, bicycle crunches, superman, leg raises, jump squats,
  shoulder press, lateral raises and flutter kicks). Reset to the classic circuit any time.
- **Voice coach**: "Get ready", each exercise by name, "Halfway there", "Switch sides", a
  3-2-1 countdown, "Rest. Next up: …", and a finish. Beeps on every countdown and start.
  Choose any of your device's voices, with a preview.
- **Recorded voices**: drop a voice actor's recordings into `web/public/voices/<name>/` and they
  become a coach on Settings ▸ Voice. Lines can be recorded per exercise and in several takes,
  so the coach varies what it says. [What to record and how](web/public/voices/README.md).
- **Animated pictures**: a figure demonstrates each exercise (with its wall, chair or dumbbells), flipping
  sides halfway through one-sided moves.
- **Big, glanceable timer**: a colour per phase (get ready, work, rest), a countdown ring and a
  progress strip of every exercise. Pause, skip back or forward, or end early.
- **History**: workouts, current and best streak, active time, a month calendar (tap a day for
  its workouts) and your recent sessions. Saved locally, separately for the desktop app and browser. On Great Friends Games, a
  signed-in player's history and settings are kept in their account and follow them between devices.
- **Settings**, in tabs: the routine; exercise and rest length, get-ready time and 1–3 rounds;
  the coach's voice and beeps; keeping the screen awake and your data.

## Built with

Rust, built for desktop and WebAssembly, with every pixel drawn by
[agg-gui](https://github.com/larsbrubaker/agg-gui). The exercise figure is a small 2D skeleton
with keyframed motions — the groundwork for a 3D model that demonstrates each move.

## Develop

```sh
wasm-pack build workout-web --target web --out-dir ../web/public/pkg --no-typescript --dev
cd web
bun install
bun run dev
```

The workspace expects the [agg-gui](https://github.com/larsbrubaker/agg-gui) checkout (and its
siblings agg-rust and tess2-rust) next to this repository, as in
[rust-apps](https://github.com/larsbrubaker/rust-apps). See `CLAUDE.md` for tests and checks.

The exercise protocol is from Klika & Jordan, "High-intensity circuit training using body
weight: Maximum results with minimal investment", ACSM's Health & Fitness Journal, 2013. This
app is not medical advice; check with a doctor before starting a new exercise program.

## License

MIT. The Nunito font is under the SIL Open Font License 1.1
(`workout-core/assets/fonts/Nunito-LICENSE-OFL.txt`).
