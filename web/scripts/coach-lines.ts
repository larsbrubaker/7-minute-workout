// The words a generated coach voice says, with variety: several wordings for each line of the
// script (public/voices/SCRIPT.csv), funny ones kept apart so the app's Humour switch can drop
// them, and lines written for single exercises (next-up teasers, mid-exercise cheers).
//
// elevenlabs-voice.ts renders each wording as its own take, named the way the app reads them:
//   plain[0] -> halfway.mp3, plain[1] -> halfway.2.mp3 ...
//   fun[0]   -> halfway.fun.mp3, fun[1] -> halfway.fun-2.mp3 ...
//   an exercise's lines -> squats/encourage.mp3, squats/next-up.fun.mp3 ...
// A line with no entry here is spoken as SCRIPT.csv words it.
//
// Rules the app relies on (public/voices/README.md):
// - "first-up" and "next-up" (general) lead into the exercise name, which plays next: end them
//   as a lead-in ("Next up:"). An exercise's own next-up / first-up says the name itself.
// - Countdown words stay short. "go" is the start call ("Begin!"); "last-go" starts the final
//   exercise.

export interface Wordings {
  plain?: string[];
  fun?: string[];
}

/** General lines, by line key. */
export const general: Record<string, Wordings> = {
  "get-ready": {
    plain: ["Get ready.", "Alright, get ready.", "Let's get ready."],
    fun: ["Get ready. Stretch your face too. Smiling burns calories. Probably."],
  },
  "first-up": {
    plain: ["First up:", "We're starting with:", "Up first:"],
  },
  three: { plain: ["Three."] },
  two: { plain: ["Two."] },
  one: { plain: ["One."] },
  go: { plain: ["Begin!", "Begin!", "And begin!"] },
  "last-go": {
    plain: ["Last one! Give it everything. Begin!", "Final exercise. Leave nothing behind. Begin!"],
    fun: ["Last one! The couch can see the finish line. Begin!"],
  },
  halfway: {
    plain: ["Halfway there.", "Halfway! Keep it up.", "That's half. Stay strong."],
    fun: ["Halfway there. The other half is basically the same, but shorter in your memory."],
  },
  "switch-sides": { plain: ["Switch sides.", "Other side!"] },
  "ten-seconds": {
    plain: ["Ten seconds left.", "Ten more seconds!", "Last ten seconds. Push!"],
    fun: ["Ten seconds. You can do anything for ten seconds. Except maybe this. But try."],
  },
  encourage: {
    plain: [
      "You've got this!",
      "Looking strong!",
      "Keep breathing. You're doing great.",
      "Nice form. Stay with it!",
      "Push through!",
      "That's the way!",
    ],
    fun: [
      "Sweat is just your fat crying. Let it cry.",
      "Your future self is already bragging about this.",
      "If this were easy, it would be called a nap.",
    ],
  },
  rest: {
    plain: ["Rest.", "Nice work. Rest.", "And rest. Breathe."],
    fun: ["Rest. Try to look cool while you gasp."],
  },
  "next-up": { plain: ["Next up:", "Coming up:", "Get ready for:"] },
  "round-1-done": { plain: ["Round one done! Take a minute."] },
  "round-2-done": { plain: ["Round two done! Take a minute."] },
  "round-3-done": { plain: ["Round three done! Take a minute."] },
  "round-4-done": { plain: ["Round four done! Take a minute."] },
  complete: {
    plain: [
      "Workout complete! Great job.",
      "And done! Fantastic work today.",
      "That's a wrap. You crushed it!",
    ],
    fun: ["Workout complete! You may now collapse gracefully."],
  },
  resume: { plain: ["Resume.", "And we're back."] },
  "voice-on": { plain: ["Voice on.", "I'm back!"] },
};

/** Lines for single exercises, by exercise key, then line key. */
export const exercises: Record<string, Record<string, Wordings>> = {
  "jumping-jacks": {
    "first-up": { fun: ["First up: jumping jacks. Flap like you mean it!"] },
    encourage: { plain: ["Big arms, light feet!"], fun: ["Jump like nobody's watching. Because they're not. Probably."] },
  },
  "wall-sit": {
    "next-up": { plain: ["Next up: wall sit. Find a wall, any wall."], fun: ["Next up: wall sit. The chair is imaginary. The burn is not."] },
    encourage: { plain: ["Thighs parallel. Hold it!"], fun: ["The wall believes in you. Walls are very supportive."] },
  },
  "push-ups": {
    "next-up": { plain: ["Next up: push-ups. Hands under shoulders."] },
    encourage: { plain: ["Chest to the floor, body straight!"], fun: ["Push the floor away. It had it coming."] },
  },
  crunches: {
    "next-up": { plain: ["Next up: crunches. On your back."] },
    encourage: { plain: ["Shoulders up, squeeze those abs!"], fun: ["Somewhere under there, a six-pack is taking notes."] },
  },
  "step-ups": {
    "next-up": { plain: ["Next up: step-ups. Grab a sturdy chair."] },
    encourage: { plain: ["Stand tall at the top!"], fun: ["Up, down, up, down. Like an elevator with feelings."] },
  },
  squats: {
    "next-up": { plain: ["Next up: squats. Feet shoulder-width."] },
    encourage: { plain: ["Hips back, chest up!"], fun: ["Sit back like there's a chair. There isn't. Don't sit."] },
  },
  "triceps-dips": {
    "next-up": { plain: ["Next up: triceps dips. Back to the chair."] },
    encourage: { plain: ["Elbows back, nice and slow!"], fun: ["Waving goodbye to arm jiggle. Bye, jiggle!"] },
  },
  plank: {
    "next-up": { plain: ["Next up: plank. Forearms down."], fun: ["Next up: plank. Become a very determined table."] },
    encourage: { plain: ["Body straight, squeeze your core!"], fun: ["Be the plank. Planks don't complain."] },
  },
  "high-knees": {
    "next-up": { plain: ["Next up: high knees. Get those knees up!"] },
    encourage: { plain: ["Knees to hip height, pump those arms!"], fun: ["Run like there's a free buffet. Going nowhere."] },
  },
  lunges: {
    "next-up": { plain: ["Next up: lunges. Big steps."] },
    encourage: { plain: ["Back knee toward the floor!"], fun: ["Lunge with purpose. Like you saw a dropped cookie."] },
  },
  "push-up-rotation": {
    "next-up": { plain: ["Next up: push-up and rotation."] },
    encourage: { plain: ["Push, rotate, reach for the sky!"], fun: ["Push up, rotate, and wave to your fans."] },
  },
  "side-plank": {
    "next-up": { plain: ["Next up: side plank. Hips high."] },
    encourage: { plain: ["Hips up, don't let them sag!"], fun: ["Stay strong. You're a very fancy kickstand."] },
  },
  "bicep-curls": {
    "next-up": { plain: ["Next up: bicep curls. Grab your weights."] },
    encourage: { plain: ["Elbows tucked, slow on the way down!"], fun: ["Curl it up. Sleeves everywhere are getting nervous."] },
  },
  "plie-squats": {
    "next-up": { plain: ["Next up: plié squats. Wide stance, toes out."] },
    encourage: { plain: ["Sink straight down, knees over toes!"], fun: ["Very elegant. The ballet is calling."] },
  },
  burpees: {
    "next-up": { plain: ["Next up: burpees. You've got this."], fun: ["Next up: burpees. I'm sorry. I'm not sorry."] },
    encourage: { plain: ["Down, back, in, jump. Keep moving!"], fun: ["Nobody likes burpees. Everybody likes having done burpees."] },
  },
  "mountain-climbers": {
    "next-up": { plain: ["Next up: mountain climbers. High plank."] },
    encourage: { plain: ["Drive those knees, keep your hips low!"], fun: ["No mountain was harmed in this exercise."] },
  },
  "butt-kicks": {
    "next-up": { plain: ["Next up: butt kicks. Jog in place."] },
    encourage: { plain: ["Heels up to your seat!"], fun: ["Kick your own butt, before life does it for you."] },
  },
  "glute-bridge": {
    "next-up": { plain: ["Next up: glute bridge. On your back, knees bent."] },
    encourage: { plain: ["Press through your heels, squeeze at the top!"], fun: ["Lift those hips. Build a bridge. Get over it."] },
  },
  "calf-raises": {
    "next-up": { plain: ["Next up: calf raises."] },
    encourage: { plain: ["All the way up, slow on the way down!"], fun: ["Up on your toes. Look taller. Feel taller. Be taller."] },
  },
  "bicycle-crunches": {
    "next-up": { plain: ["Next up: bicycle crunches."] },
    encourage: { plain: ["Elbow to knee, keep it controlled!"], fun: ["Pedal faster. This bike has no brakes and no seat."] },
  },
  superman: {
    "next-up": { plain: ["Next up: superman. Face down."] },
    encourage: { plain: ["Lift your arms, chest and legs!"], fun: ["Fly, superhero. The cape is optional."] },
  },
  "leg-raises": {
    "next-up": { plain: ["Next up: leg raises. On your back, legs straight."] },
    encourage: { plain: ["Slow and controlled, don't touch down!"], fun: ["Raise those legs. Gravity is not the boss of you."] },
  },
  "jump-squats": {
    "next-up": { plain: ["Next up: jump squats. Land softly."] },
    encourage: { plain: ["Explode up, land soft!"], fun: ["Jump! The ceiling is not a target. Probably."] },
  },
  "shoulder-press": {
    "next-up": { plain: ["Next up: shoulder press. Weights at your shoulders."] },
    encourage: { plain: ["Press it up, arms straight!"], fun: ["Raise the roof. Not literally. Rent is expensive."] },
  },
  "lateral-raises": {
    "next-up": { plain: ["Next up: lateral raises."] },
    encourage: { plain: ["Up to shoulder height, nice and controlled!"], fun: ["Arms out. You're a majestic airplane."] },
  },
  "flutter-kicks": {
    "next-up": { plain: ["Next up: flutter kicks. On your back."] },
    encourage: { plain: ["Small, quick kicks, legs long!"], fun: ["Kick, kick, kick. You're swimming. On dry land. Nailed it."] },
  },
};
