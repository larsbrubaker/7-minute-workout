# Recorded voices

The coach can speak with a real voice instead of the device's speech synthesis. Each folder
here is one voice (a **voice pack**). Drop a folder of recordings in, reload the app, and pick
the voice on **Settings ▸ Voice**, where ▶ plays a sample.

[SCRIPT.md](SCRIPT.md) lists every line to record and the file each one goes in.
[SCRIPT.csv](SCRIPT.csv) has the same list as a spreadsheet, handy as a checklist in a
recording session.

## A voice pack

```
voices/
  sam/                     one folder per voice; the folder name is its id (lowercase, no spaces)
    pack.json              optional: {"name": "Sam", "about": "Warm and upbeat."}
                           (a built-in coach also has "gender": "female"/"male" and
                           "accent": "" or "British"; the app's Voice / Accent switches pick by them)
    get-ready.mp3          general lines, named after the line
    halfway.mp3
    halfway.2.mp3          a second take of the same line
    halfway.big-energy.mp3 a third (anything after the first dot is yours to name)
    next-up.mp3
    ...
    squats/                one folder per exercise, named as in SCRIPT.md
      name.mp3             the exercise's name: "Squats."
      halfway.mp3          optional: a line just for squats
      next-up.mp3          optional: "Next up: squats! Sit back like there's a chair."
    plank/
      name.mp3
  _template/               an example pack.json (folders starting with _ are ignored)
```

- **General lines** sit directly in the voice's folder: `rest.mp3`, `go.mp3`, `three.mp3` …
- **Exercise names** go in that exercise's folder as `name.mp3`. "Next up:" and "First up:"
  are recorded once and followed by the name, so the name should be said on its own, ending
  as if a full stop follows.
- **Takes.** Record a line as many times as you like: `halfway.mp3`, `halfway.2.mp3`,
  `halfway.3.mp3`. The coach draws one at random each time and never the one it played last
  time, so a workout night after night does not repeat the same words.
- **Funny takes.** Label a take `fun` (`halfway.fun.mp3`, `halfway.fun-2.mp3`) and it only plays
  while the listener has Humour switched on, so the jokes never stand between someone and a
  plain coach.
- **Lines for one exercise.** Any general line can also be recorded for a single exercise by
  putting it in the exercise's folder under the same name: `squats/halfway.mp3` → "You're
  halfway through your squats, hang in there!" These join the general takes in the hat the
  coach draws from. An exercise's own take of `next-up` or `first-up` must say the name
  itself ("Next up: squats!"); the coach adds the name only after the general ones.
- **Missing lines are fine.** Whatever a pack has not recorded is spoken by the device's
  voice, and Settings ▸ Voice lists what is still missing for the current routine. Files whose
  names it does not recognise are listed there too, to catch typos.

## Generated voices

`web/scripts/elevenlabs-voice.ts` renders a whole pack with ElevenLabs from the wordings in
`web/scripts/coach-lines.ts` (several per line, funny ones apart, and lines for each exercise).
See the header of that script for how to run it.

## Recording tips

- **Format.** MP3 or M4A (AAC) at 96–128 kbps mono plays everywhere, iPhones included. WAV,
  OGG, Opus, WebM and FLAC also work in most browsers but are larger or less portable.
- **Trim the silence** at both ends. Recordings that make up one sentence ("Rest." "Next up:"
  "Squats.") are played back to back with no gap, and the countdown ("Three." "Two." "One.")
  lands on each second, so every clip should start on the first sound.
- **Keep the counts short**, well under a second each.
- **Even loudness.** Normalise all the files of a pack to the same level (around -16 LUFS,
  or peaks at -1 dB) so no line jumps out.
- **Same room, same mic** for a whole pack, so the lines that play together match.

## Trying it

`bun run dev` in `web/` serves the app at http://localhost:5173 and indexes this folder on
every reload; a production build (`bun run build`) writes the index into the bundle as
`voices/index.json`. Recordings are published with the site, so only add voices whose
actors have agreed to that.
