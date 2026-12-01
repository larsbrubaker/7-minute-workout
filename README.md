# 7 Minute Workout

[![7 Minute Workout](readme_hero.png)](https://larsbrubaker.github.io/7-minute-workout/)

The classic 7-minute workout as a web app for your phone or desktop: twelve exercises, 30
seconds each with 10 seconds of rest, a voice coach, animated pictures of every exercise, and a
history calendar of the days you worked out.

**[Open the app](https://larsbrubaker.github.io/7-minute-workout/)** — on a phone, use "Add to
Home Screen" to keep it one tap away.

## Features

- **The standard circuit** in its published order: jumping jacks, wall sit, push-ups, crunches,
  step-ups, squats, triceps dips, plank, high knees, lunges, push-up and rotation, side plank.
- **Voice coach**: "Get ready", each exercise by name, "Halfway there", "Switch sides", a
  3-2-1 countdown, "Rest. Next up: …", and a finish. Beeps on every countdown and start.
- **Animated pictures**: a figure demonstrates each exercise (with its wall or chair), flipping
  sides halfway through one-sided moves.
- **Big, glanceable timer**: a colour per phase (get ready, work, rest), a countdown ring and a
  progress strip of all twelve exercises. Pause, skip back or forward, or end early.
- **History**: workouts, current and best streak, active time, a month calendar (tap a day for
  its workouts) and your recent sessions. Kept in your browser on your device only.
- **Settings**: exercise and rest length, get-ready time, 1–3 rounds, voice, beeps, and keeping
  the screen awake during a workout.

## Built with

Rust, compiled to WebAssembly, with every pixel drawn by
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
