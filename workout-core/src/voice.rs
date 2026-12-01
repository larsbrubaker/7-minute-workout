//! What the coach says, and recorded voice packs that say it.
//!
//! Every line the coach can say is in [`LINES`] under a stable key (`halfway`, `next-up` …),
//! plus each exercise's name. The session (`session.rs`) builds an [`Utterance`]: the text for
//! speech synthesis, and the same words as [`Phrase`]s (line keys in the context of an
//! exercise) for a recorded voice.
//!
//! A **voice pack** is a folder of recordings in `web/public/voices/<pack>/`, one file per line
//! named after its key (`halfway.mp3`), exercise names and exercise-specific lines in a folder
//! per exercise (`squats/name.mp3`, `squats/halfway.mp3`), and extra takes of any line as
//! `halfway.2.mp3`, `halfway.lars-tuesday.mp3` … (everything after the first dot but the
//! extension is free). The web build indexes the folders into `voices/index.json`, which
//! [`VoicePack::parse_index`] reads.
//!
//! Playing a phrase draws one take from every recording that fits: the general takes of the
//! line and that exercise's own takes, never the one it drew last time when there is a choice
//! ([`TakePicker`]). A general take of a line that leads into the exercise's name (`next-up`,
//! `first-up`) is followed by the name; an exercise's own take of it says the name itself.
//! When a pack lacks a recording an utterance needs, the whole utterance falls back to speech
//! synthesis, so a half-recorded pack still coaches every moment.
//!
//! [`script_markdown`] and [`script_csv`] write the recording script (`voices/SCRIPT.md`,
//! `voices/SCRIPT.csv`) from this catalogue; `examples/voice_script.rs` regenerates them and a
//! test keeps the committed copies in step.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::exercises::{ExerciseId, LIBRARY};

/// Who coaches.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "lowercase")]
pub enum VoiceChoice {
    /// The browser's speech synthesis with an English voice it picks.
    #[default]
    Automatic,
    /// One of the browser's speech-synthesis voices, by name.
    System(String),
    /// A recorded voice pack, by folder name.
    Pack(String),
}

/// A speech-synthesis voice the browser offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SystemVoice {
    pub name: String,
    /// BCP 47 language tag ("en-US").
    pub lang: String,
}

/// One line of the script.
#[derive(Clone, Copy, Debug)]
pub struct Line {
    /// File name without the extension.
    pub key: &'static str,
    /// What to say.
    pub text: &'static str,
    /// When the coach says it.
    pub when: &'static str,
    /// The exercise's name follows it ("Next up:" … "Squats").
    pub leads_into_name: bool,
}

const fn line(key: &'static str, text: &'static str, when: &'static str) -> Line {
    Line {
        key,
        text,
        when,
        leads_into_name: false,
    }
}

const fn lead_in(key: &'static str, text: &'static str, when: &'static str) -> Line {
    Line {
        key,
        text,
        when,
        leads_into_name: true,
    }
}

/// The key of an exercise's name recording (in its folder: `squats/name.mp3`).
pub const NAME: &str = "name";

/// Every general line, in the order a workout reaches them.
pub const LINES: [Line; 22] = [
    line("get-ready", "Get ready.", "The workout starts."),
    line(
        "get-ready-2-rounds",
        "Get ready for two rounds.",
        "The workout starts, set to two rounds.",
    ),
    line(
        "get-ready-3-rounds",
        "Get ready for three rounds.",
        "The workout starts, set to three rounds.",
    ),
    line(
        "get-ready-4-rounds",
        "Get ready for four rounds.",
        "The workout starts, set to four rounds.",
    ),
    line(
        "get-ready-5-rounds",
        "Get ready for five rounds.",
        "The workout starts, set to five rounds.",
    ),
    lead_in(
        "first-up",
        "First up:",
        "Right after \"Get ready\"; the first exercise's name follows.",
    ),
    line("three", "Three.", "Three seconds before any exercise or rest ends."),
    line("two", "Two.", "Two seconds before the end."),
    line("one", "One.", "One second before the end."),
    line(
        "go",
        "Go!",
        "An exercise starts. (With no rest between exercises, the name comes first: \"Squats. Go!\")",
    ),
    line("halfway", "Halfway there.", "Halfway through an exercise."),
    line(
        "switch-sides",
        "Switch sides.",
        "Halfway through a one-sided exercise (the side plank), instead of \"Halfway there\".",
    ),
    line(
        "ten-seconds",
        "Ten seconds left.",
        "Ten seconds before the end of exercises 40 seconds or longer.",
    ),
    line("rest", "Rest.", "An exercise ends and a rest begins."),
    lead_in(
        "next-up",
        "Next up:",
        "Right after \"Rest\" or a round break; the next exercise's name follows.",
    ),
    line(
        "round-1-done",
        "Round one done! Take a minute.",
        "The break after round one.",
    ),
    line(
        "round-2-done",
        "Round two done! Take a minute.",
        "The break after round two.",
    ),
    line(
        "round-3-done",
        "Round three done! Take a minute.",
        "The break after round three.",
    ),
    line(
        "round-4-done",
        "Round four done! Take a minute.",
        "The break after round four.",
    ),
    line(
        "complete",
        "Workout complete! Great job.",
        "The last exercise ends.",
    ),
    line("resume", "Resume.", "The workout is un-paused."),
    line(
        "voice-on",
        "Voice on.",
        "The speaker button on the workout screen turns the voice back on.",
    ),
];

/// The line with `key`.
pub fn line_by_key(key: &str) -> Option<&'static Line> {
    LINES.iter().find(|l| l.key == key)
}

/// One recorded phrase: line `key` said in the context of exercise `exercise` (whose folder
/// may hold its own takes of the line).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Phrase {
    pub key: &'static str,
    pub exercise: Option<ExerciseId>,
}

impl Phrase {
    /// Line `key` about `exercise`.
    pub fn about(key: &'static str, exercise: ExerciseId) -> Self {
        Self {
            key,
            exercise: Some(exercise),
        }
    }

    /// The name of `exercise`.
    pub fn name(exercise: ExerciseId) -> Self {
        Self::about(NAME, exercise)
    }
}

/// Something the coach says: the text for speech synthesis and the phrases for a voice pack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Utterance {
    pub text: String,
    pub phrases: Vec<Phrase>,
}

impl Utterance {
    pub fn new(text: impl Into<String>, phrases: Vec<Phrase>) -> Self {
        Self {
            text: text.into(),
            phrases,
        }
    }
}

/// What the voice preview says: the start of a workout and its halfway call.
pub fn preview(exercise: ExerciseId) -> Vec<Utterance> {
    let ex = exercise.info();
    vec![
        Utterance::new(
            format!("Get ready. First up: {}.", ex.spoken),
            vec![
                Phrase::about("get-ready", exercise),
                Phrase::about("first-up", exercise),
            ],
        ),
        Utterance::new("Halfway there.", vec![Phrase::about("halfway", exercise)]),
    ]
}

/// Audio file extensions a pack may use.
pub const AUDIO_EXTENSIONS: [&str; 9] = [
    "mp3", "m4a", "aac", "ogg", "oga", "opus", "wav", "webm", "flac",
];

/// The pack index the web build writes (`voices/index.json`).
#[derive(Deserialize)]
struct IndexFile {
    #[serde(default)]
    packs: Vec<IndexPack>,
}

#[derive(Deserialize)]
struct IndexPack {
    id: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    about: Option<String>,
    #[serde(default)]
    files: Vec<String>,
}

/// One recorded voice.
#[derive(Clone, Debug, PartialEq)]
pub struct VoicePack {
    /// Folder name.
    pub id: String,
    /// Display name (`pack.json`'s `name`, else the folder name).
    pub name: String,
    /// One line about the voice (`pack.json`'s `about`).
    pub about: String,
    /// Takes by (exercise folder, line key): URLs relative to the page.
    takes: HashMap<(Option<ExerciseId>, String), Vec<String>>,
    /// Files whose names match no line or exercise (shown so a typo is easy to spot).
    pub unrecognized: Vec<String>,
}

impl VoicePack {
    /// Read the packs out of `voices/index.json`. Unreadable JSON gives no packs.
    pub fn parse_index(json: &str) -> Vec<VoicePack> {
        let Ok(index) = serde_json::from_str::<IndexFile>(json) else {
            return Vec::new();
        };
        let mut packs: Vec<VoicePack> = index
            .packs
            .into_iter()
            .filter(|p| !p.id.is_empty())
            .map(|p| {
                let mut pack = VoicePack {
                    name: p
                        .name
                        .filter(|n| !n.trim().is_empty())
                        .unwrap_or_else(|| p.id.clone()),
                    about: p.about.unwrap_or_default(),
                    id: p.id,
                    takes: HashMap::new(),
                    unrecognized: Vec::new(),
                };
                for file in &p.files {
                    pack.add_file(file);
                }
                for takes in pack.takes.values_mut() {
                    takes.sort();
                }
                pack
            })
            .collect();
        packs.sort_by_key(|p| p.name.to_lowercase());
        packs
    }

    /// File `path` (relative to the pack folder, `/`-separated).
    fn add_file(&mut self, path: &str) {
        let parts: Vec<&str> = path.split('/').collect();
        let (folder, file) = match parts.as_slice() {
            [file] => (None, *file),
            [folder, file] => (Some(*folder), *file),
            _ => {
                self.unrecognized.push(path.to_string());
                return;
            }
        };
        let Some((rest, ext)) = file.rsplit_once('.') else {
            self.unrecognized.push(path.to_string());
            return;
        };
        if !AUDIO_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()) {
            self.unrecognized.push(path.to_string());
            return;
        }
        let key = rest.split('.').next().unwrap_or(rest).to_ascii_lowercase();
        let exercise = match folder {
            None => None,
            Some(f) => match ExerciseId::from_key(&f.to_ascii_lowercase()) {
                Some(id) => Some(id),
                None => {
                    self.unrecognized.push(path.to_string());
                    return;
                }
            },
        };
        let known = line_by_key(&key).is_some() || (key == NAME && exercise.is_some());
        if !known {
            self.unrecognized.push(path.to_string());
            return;
        }
        let url = format!("voices/{}/{}", self.id, path);
        self.takes.entry((exercise, key)).or_default().push(url);
    }

    /// The takes of `key` recorded for `exercise` (or general ones for `None`).
    pub fn takes(&self, exercise: Option<ExerciseId>, key: &str) -> &[String] {
        self.takes
            .get(&(exercise, key.to_string()))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// Every recording's URL (for preloading).
    pub fn all_urls(&self) -> Vec<String> {
        let mut urls: Vec<String> = self.takes.values().flatten().cloned().collect();
        urls.sort();
        urls
    }

    /// Number of recordings.
    pub fn file_count(&self) -> usize {
        self.takes.values().map(Vec::len).sum()
    }

    /// What `routine` needs that this pack lacks: general lines and exercise names, as file
    /// names (`halfway`, `squats/name`). A line recorded for every exercise of the routine
    /// counts as present.
    pub fn missing_for(&self, routine: &[ExerciseId]) -> Vec<String> {
        let mut missing = Vec::new();
        for l in &LINES {
            let general = !self.takes(None, l.key).is_empty();
            let everywhere = !routine.is_empty()
                && routine
                    .iter()
                    .all(|&ex| !self.takes(Some(ex), l.key).is_empty());
            if !general && !everywhere {
                missing.push(l.key.to_string());
            }
        }
        let mut seen = Vec::new();
        for &ex in routine {
            if seen.contains(&ex) {
                continue;
            }
            seen.push(ex);
            if self.takes(Some(ex), NAME).is_empty() {
                missing.push(format!("{}/{NAME}", ex.info().key));
            }
        }
        missing
    }
}

/// Draws takes so the same recording does not play twice in a row when there is a choice.
#[derive(Clone, Debug, Default)]
pub struct TakePicker {
    last: HashMap<String, String>,
}

impl TakePicker {
    /// Pick one of `candidates` for the pool `pool`; `random` is in 0..1.
    fn pick<'a>(&mut self, pool: &str, candidates: &[&'a str], random: f64) -> &'a str {
        let last = self.last.get(pool).map(String::as_str);
        let fresh: Vec<&'a str> = candidates
            .iter()
            .copied()
            .filter(|c| Some(*c) != last)
            .collect();
        let from = if fresh.is_empty() {
            candidates
        } else {
            &fresh[..]
        };
        let i = ((random.clamp(0.0, 1.0) * from.len() as f64) as usize).min(from.len() - 1);
        let chosen = from[i];
        self.last.insert(pool.to_string(), chosen.to_string());
        chosen
    }

    /// The recordings `pack` plays for `utterance`, in order, or `None` when it lacks one.
    pub fn resolve(
        &mut self,
        pack: &VoicePack,
        utterance: &Utterance,
        random: &mut dyn FnMut() -> f64,
    ) -> Option<Vec<String>> {
        let mut urls = Vec::new();
        for phrase in &utterance.phrases {
            let own = match phrase.exercise {
                Some(ex) => pack.takes(Some(ex), phrase.key),
                None => &[],
            };
            let general = if phrase.key == NAME {
                &[]
            } else {
                pack.takes(None, phrase.key)
            };
            let needs_name = line_by_key(phrase.key).is_some_and(|l| l.leads_into_name);
            let name_takes = match phrase.exercise {
                Some(ex) if needs_name => pack.takes(Some(ex), NAME),
                _ => &[],
            };
            // A general lead-in is only usable when the name it leads into is recorded.
            let general_ok = !needs_name || !name_takes.is_empty();
            let mut candidates: Vec<&str> = own.iter().map(String::as_str).collect();
            if general_ok {
                candidates.extend(general.iter().map(String::as_str));
            }
            if candidates.is_empty() {
                return None;
            }
            let pool = match phrase.exercise {
                Some(ex) => format!("{}/{}", ex.info().key, phrase.key),
                None => phrase.key.to_string(),
            };
            let chosen = self.pick(&pool, &candidates, random());
            urls.push(chosen.to_string());
            let was_general = general.iter().any(|g| g == chosen);
            if needs_name && was_general {
                let names: Vec<&str> = name_takes.iter().map(String::as_str).collect();
                let name_pool = format!("{pool}/{NAME}");
                urls.push(self.pick(&name_pool, &names, random()).to_string());
            }
        }
        Some(urls)
    }
}

/// The recording script as Markdown (`voices/SCRIPT.md`).
pub fn script_markdown() -> String {
    let mut s = String::new();
    s.push_str(
        "# Voice script\n\n\
         Everything the coach says, and the file each recording goes in. This file is generated \
         from `workout-core/src/voice.rs` (`cargo run -p workout-core --example voice_script`); \
         edit that, not this. How to record and where the files go: [README.md](README.md).\n\n\
         File names are shown without an extension: save `halfway.mp3`, `halfway.m4a`, \
         `halfway.wav` … whichever format you export. More takes of any line go beside it as \
         `halfway.2.mp3`, `halfway.3.mp3` (anything after the first dot is yours to name); the \
         coach picks a different take each time.\n\n\
         ## General lines\n\n\
         These go straight in your voice folder. Record all of them; any that are missing are \
         spoken by the device's voice instead.\n\n\
         | File | Say | When |\n|---|---|---|\n",
    );
    for l in &LINES {
        let say = if l.leads_into_name {
            format!("{} *(the exercise name follows)*", l.text)
        } else {
            l.text.to_string()
        };
        s.push_str(&format!("| `{}` | {} | {} |\n", l.key, say, l.when));
    }
    s.push_str(
        "\n## Exercise names\n\n\
         One folder per exercise, named exactly as below, with the name recording in it \
         (`squats/name.mp3`). Record the names of every exercise you want coached; the classic \
         circuit is the first twelve. Say the name on its own, ending as if a full stop \
         follows: it plays after \"Next up:\" and \"First up:\", and before \"Go!\" when there \
         is no rest.\n\n\
         | File | Say | Exercise |\n|---|---|---|\n",
    );
    for ex in &LIBRARY {
        let classic = if ex.id.is_classic() { " (classic)" } else { "" };
        s.push_str(&format!(
            "| `{}/{NAME}` | {}. | {}{classic} |\n",
            ex.key, ex.spoken, ex.name
        ));
    }
    s.push_str(
        "\n## Lines for one exercise (optional)\n\n\
         Any general line can also be recorded for a single exercise: put it in that exercise's \
         folder under the same file name. `squats/halfway.mp3` might say \"You're halfway \
         through your squats, hang in there!\" Exercise takes join the general takes of that \
         line in the hat the coach draws from, so mix as many as you like.\n\n\
         An exercise's own take of a line that leads into the name says the name itself: \
         `squats/next-up.mp3` is \"Next up: squats!\" (the coach does not add the name after \
         it). The lines most worth personalising:\n\n\
         | File | For example |\n|---|---|\n\
         | `<exercise>/next-up` | \"Next up, the plank. Hold strong!\" |\n\
         | `<exercise>/first-up` | \"We're starting with jumping jacks!\" |\n\
         | `<exercise>/go` | \"Squats, let's go!\" |\n\
         | `<exercise>/halfway` | \"Halfway through your squats, hang in there.\" |\n\
         | `<exercise>/ten-seconds` | \"Ten more seconds of plank, you've got this.\" |\n",
    );
    s
}

/// The recording script as CSV (`voices/SCRIPT.csv`): one row per file, for a recording
/// checklist or a spreadsheet.
pub fn script_csv() -> String {
    fn field(s: &str) -> String {
        format!("\"{}\"", s.replace('"', "\"\""))
    }
    let mut s = String::from("file,say,when,required\n");
    for l in &LINES {
        let say = if l.leads_into_name {
            format!("{} (the exercise name follows)", l.text)
        } else {
            l.text.to_string()
        };
        s.push_str(&format!(
            "{},{},{},yes\n",
            field(l.key),
            field(&say),
            field(l.when)
        ));
    }
    for ex in &LIBRARY {
        let required = if ex.id.is_classic() { "yes" } else { "if used" };
        s.push_str(&format!(
            "{},{},{},{required}\n",
            field(&format!("{}/{NAME}", ex.key)),
            field(&format!("{}.", ex.spoken)),
            field(&format!("The name of {}.", ex.name)),
        ));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack(files: &[&str]) -> VoicePack {
        let json = serde_json::json!({
            "packs": [{ "id": "sam", "name": "Sam", "about": "Warm and upbeat", "files": files }]
        });
        VoicePack::parse_index(&json.to_string())
            .pop()
            .expect("one pack")
    }

    /// A random source cycling through `values`.
    fn cycle(values: &[f64]) -> impl FnMut() -> f64 + '_ {
        let mut i = 0;
        move || {
            let v = values[i % values.len()];
            i += 1;
            v
        }
    }

    fn next_up_squats() -> Utterance {
        Utterance::new(
            "Rest. Next up: Squats.",
            vec![
                Phrase::about("rest", ExerciseId::Squats),
                Phrase::about("next-up", ExerciseId::Squats),
            ],
        )
    }

    #[test]
    fn line_keys_are_distinct_file_names() {
        for (i, l) in LINES.iter().enumerate() {
            assert_ne!(l.key, NAME);
            assert!(l
                .key
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'));
            assert!(LINES[i + 1..].iter().all(|o| o.key != l.key));
        }
    }

    #[test]
    fn the_index_sorts_files_into_lines_exercises_and_takes() {
        let p = pack(&[
            "halfway.mp3",
            "halfway.2.mp3",
            "Squats/halfway.take-a.m4a",
            "squats/name.wav",
            "notes.txt",
            "halfwya.mp3",
            "moonwalk/name.mp3",
            "name.mp3",
        ]);
        assert_eq!(p.name, "Sam");
        assert_eq!(p.about, "Warm and upbeat");
        assert_eq!(p.takes(None, "halfway").len(), 2);
        assert_eq!(
            p.takes(Some(ExerciseId::Squats), "halfway"),
            ["voices/sam/Squats/halfway.take-a.m4a"]
        );
        assert_eq!(p.takes(Some(ExerciseId::Squats), NAME).len(), 1);
        assert_eq!(
            p.unrecognized,
            ["notes.txt", "halfwya.mp3", "moonwalk/name.mp3", "name.mp3"]
        );
        assert_eq!(p.file_count(), 4);
    }

    #[test]
    fn unreadable_index_gives_no_packs_and_names_default_to_the_folder() {
        assert!(VoicePack::parse_index("not json").is_empty());
        let packs = VoicePack::parse_index(r#"{"packs":[{"id":"lee","files":[]}]}"#);
        assert_eq!(packs[0].name, "lee");
    }

    #[test]
    fn a_general_lead_in_is_followed_by_the_name() {
        let p = pack(&["rest.mp3", "next-up.mp3", "squats/name.mp3"]);
        let urls = TakePicker::default()
            .resolve(&p, &next_up_squats(), &mut cycle(&[0.0]))
            .expect("resolves");
        assert_eq!(
            urls,
            [
                "voices/sam/rest.mp3",
                "voices/sam/next-up.mp3",
                "voices/sam/squats/name.mp3"
            ]
        );
    }

    #[test]
    fn an_exercise_take_of_a_lead_in_says_the_name_itself() {
        let p = pack(&["rest.mp3", "squats/next-up.mp3"]);
        let urls = TakePicker::default()
            .resolve(&p, &next_up_squats(), &mut cycle(&[0.0]))
            .expect("the exercise's own take covers the name");
        assert_eq!(
            urls,
            ["voices/sam/rest.mp3", "voices/sam/squats/next-up.mp3"]
        );
    }

    #[test]
    fn a_missing_recording_falls_back_to_speech() {
        let p = pack(&["rest.mp3", "next-up.mp3"]);
        // No squats/name: the general "Next up:" cannot be finished.
        assert!(TakePicker::default()
            .resolve(&p, &next_up_squats(), &mut cycle(&[0.0]))
            .is_none());
    }

    #[test]
    fn takes_do_not_repeat_back_to_back() {
        let p = pack(&["halfway.mp3", "halfway.2.mp3", "squats/halfway.mp3"]);
        let u = Utterance::new(
            "Halfway there.",
            vec![Phrase::about("halfway", ExerciseId::Squats)],
        );
        let mut picker = TakePicker::default();
        // The same random draw every time would pick the same take without the rule.
        let mut random = cycle(&[0.0]);
        let mut played = Vec::new();
        for _ in 0..6 {
            let urls = picker.resolve(&p, &u, &mut random).expect("resolves");
            played.push(urls[0].clone());
        }
        for pair in played.windows(2) {
            assert_ne!(pair[0], pair[1]);
        }
        // General and exercise takes share one hat.
        assert!(played.iter().any(|u| u.contains("/squats/")));
        assert!(played.iter().any(|u| !u.contains("/squats/")));
    }

    #[test]
    fn missing_lists_what_a_routine_still_needs() {
        let mut files: Vec<String> = LINES.iter().map(|l| format!("{}.mp3", l.key)).collect();
        files.retain(|f| f != "halfway.mp3");
        files.push("squats/name.mp3".into());
        files.push("squats/halfway.mp3".into());
        let refs: Vec<&str> = files.iter().map(String::as_str).collect();
        let p = pack(&refs);
        // Halfway is recorded for squats only, so a squats-only routine is covered…
        assert!(p.missing_for(&[ExerciseId::Squats]).is_empty());
        // …but adding burpees needs a general halfway and the burpees name.
        assert_eq!(
            p.missing_for(&[ExerciseId::Squats, ExerciseId::Burpees]),
            ["halfway", "burpees/name"]
        );
    }

    #[test]
    fn voice_choices_save_as_tagged_json() {
        let json = serde_json::to_string(&VoiceChoice::Pack("sam".into())).expect("serializes");
        assert_eq!(json, r#"{"kind":"pack","id":"sam"}"#);
        let auto = serde_json::to_string(&VoiceChoice::Automatic).expect("serializes");
        assert_eq!(
            serde_json::from_str::<VoiceChoice>(&auto).expect("parses"),
            VoiceChoice::Automatic
        );
    }

    #[test]
    fn the_committed_script_matches_the_catalogue() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../web/public/voices");
        let md = std::fs::read_to_string(dir.join("SCRIPT.md")).unwrap_or_default();
        let csv = std::fs::read_to_string(dir.join("SCRIPT.csv")).unwrap_or_default();
        let fix = "regenerate with `cargo run -p workout-core --example voice_script`";
        assert_eq!(
            md.replace("\r\n", "\n"),
            script_markdown(),
            "SCRIPT.md is stale: {fix}"
        );
        assert_eq!(
            csv.replace("\r\n", "\n"),
            script_csv(),
            "SCRIPT.csv is stale: {fix}"
        );
    }
}
