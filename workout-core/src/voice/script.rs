//! The recording script for voice actors, written from the line catalogue in `voice/mod.rs`
//! and the exercise library: `voices/SCRIPT.md` (what to say, the file it goes in, when the
//! coach says it) and `voices/SCRIPT.csv` (the same as a checklist).
//! `examples/voice_script.rs` regenerates both; the test below keeps the committed copies in
//! step.

use super::{LINES, NAME};
use crate::exercises::LIBRARY;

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
         coach picks a different take each time. Label a funny take `fun` (`halfway.fun.mp3`, \
         `halfway.fun-2.mp3`): it only plays while the listener has Humour switched on.\n\n\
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
         follows: it plays after \"Next up:\" and \"First up:\", and before \"Begin!\" when there \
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
         | `<exercise>/encourage` | \"Sit back like there's a chair. There isn't. Don't sit.\" |\n\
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
