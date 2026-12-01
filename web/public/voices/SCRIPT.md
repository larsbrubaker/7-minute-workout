# Voice script

Everything the coach says, and the file each recording goes in. This file is generated from `workout-core/src/voice.rs` (`cargo run -p workout-core --example voice_script`); edit that, not this. How to record and where the files go: [README.md](README.md).

File names are shown without an extension: save `halfway.mp3`, `halfway.m4a`, `halfway.wav` … whichever format you export. More takes of any line go beside it as `halfway.2.mp3`, `halfway.3.mp3` (anything after the first dot is yours to name); the coach picks a different take each time. Label a funny take `fun` (`halfway.fun.mp3`, `halfway.fun-2.mp3`): it only plays while the listener has Humour switched on.

## General lines

These go straight in your voice folder. Record all of them; any that are missing are spoken by the device's voice instead.

| File | Say | When |
|---|---|---|
| `get-ready` | Get ready. | The workout starts. |
| `get-ready-2-rounds` | Get ready for two rounds. | The workout starts, set to two rounds. |
| `get-ready-3-rounds` | Get ready for three rounds. | The workout starts, set to three rounds. |
| `get-ready-4-rounds` | Get ready for four rounds. | The workout starts, set to four rounds. |
| `get-ready-5-rounds` | Get ready for five rounds. | The workout starts, set to five rounds. |
| `first-up` | First up: *(the exercise name follows)* | Right after "Get ready"; the first exercise's name follows. |
| `three` | Three. | Three seconds before any exercise or rest ends. |
| `two` | Two. | Two seconds before the end. |
| `one` | One. | One second before the end. |
| `go` | Begin! | An exercise starts. (With no rest between exercises, the name comes first: "Squats. Begin!") |
| `last-go` | Last one! Give it everything. Begin! | The last exercise of the workout starts, instead of "Begin!". |
| `halfway` | Halfway there. | Halfway through an exercise. |
| `encourage` | You've got this! | A cheer during an exercise when Encouragement is on: two-thirds of the way through, and also a quarter of the way in exercises of 40 seconds or more. Record lots of takes, and funny ones for single exercises. |
| `switch-sides` | Switch sides. | Halfway through a one-sided exercise (the side plank), instead of "Halfway there". |
| `ten-seconds` | Ten seconds left. | Ten seconds before the end of exercises 40 seconds or longer. |
| `rest` | Rest. | An exercise ends and a rest begins. |
| `next-up` | Next up: *(the exercise name follows)* | Right after "Rest" or a round break; the next exercise's name follows. |
| `round-1-done` | Round one done! Take a minute. | The break after round one. |
| `round-2-done` | Round two done! Take a minute. | The break after round two. |
| `round-3-done` | Round three done! Take a minute. | The break after round three. |
| `round-4-done` | Round four done! Take a minute. | The break after round four. |
| `complete` | Workout complete! Great job. | The last exercise ends. |
| `resume` | Resume. | The workout is un-paused. |
| `voice-on` | Voice on. | The speaker button on the workout screen turns the voice back on. |

## Exercise names

One folder per exercise, named exactly as below, with the name recording in it (`squats/name.mp3`). Record the names of every exercise you want coached; the classic circuit is the first twelve. Say the name on its own, ending as if a full stop follows: it plays after "Next up:" and "First up:", and before "Begin!" when there is no rest.

| File | Say | Exercise |
|---|---|---|
| `jumping-jacks/name` | Jumping jacks. | Jumping Jacks (classic) |
| `wall-sit/name` | Wall sit. | Wall Sit (classic) |
| `push-ups/name` | Push ups. | Push-ups (classic) |
| `crunches/name` | Abdominal crunches. | Abdominal Crunches (classic) |
| `step-ups/name` | Step ups onto a chair. | Step-ups onto Chair (classic) |
| `squats/name` | Squats. | Squats (classic) |
| `triceps-dips/name` | Triceps dips on a chair. | Triceps Dips on Chair (classic) |
| `plank/name` | Plank. | Plank (classic) |
| `high-knees/name` | High knees, running in place. | High Knees Running in Place (classic) |
| `lunges/name` | Lunges. | Lunges (classic) |
| `push-up-rotation/name` | Push up and rotation. | Push-up and Rotation (classic) |
| `side-plank/name` | Side plank. | Side Plank (classic) |
| `bicep-curls/name` | Bicep curls. | Bicep Curls |
| `plie-squats/name` | Plié squats. | Plié Squats |
| `burpees/name` | Burpees. | Burpees |
| `mountain-climbers/name` | Mountain climbers. | Mountain Climbers |
| `butt-kicks/name` | Butt kicks. | Butt Kicks |
| `glute-bridge/name` | Glute bridge. | Glute Bridge |
| `calf-raises/name` | Calf raises. | Calf Raises |
| `bicycle-crunches/name` | Bicycle crunches. | Bicycle Crunches |
| `superman/name` | Superman. | Superman |
| `leg-raises/name` | Leg raises. | Leg Raises |
| `jump-squats/name` | Jump squats. | Jump Squats |
| `shoulder-press/name` | Shoulder press. | Shoulder Press |
| `lateral-raises/name` | Lateral raises. | Lateral Raises |
| `flutter-kicks/name` | Flutter kicks. | Flutter Kicks |

## Lines for one exercise (optional)

Any general line can also be recorded for a single exercise: put it in that exercise's folder under the same file name. `squats/halfway.mp3` might say "You're halfway through your squats, hang in there!" Exercise takes join the general takes of that line in the hat the coach draws from, so mix as many as you like.

An exercise's own take of a line that leads into the name says the name itself: `squats/next-up.mp3` is "Next up: squats!" (the coach does not add the name after it). The lines most worth personalising:

| File | For example |
|---|---|
| `<exercise>/next-up` | "Next up, the plank. Hold strong!" |
| `<exercise>/first-up` | "We're starting with jumping jacks!" |
| `<exercise>/go` | "Squats, let's go!" |
| `<exercise>/halfway` | "Halfway through your squats, hang in there." |
| `<exercise>/encourage` | "Sit back like there's a chair. There isn't. Don't sit." |
| `<exercise>/ten-seconds` | "Ten more seconds of plank, you've got this." |
