//! Writes the voice actors' recording script into `web/public/voices/`: `SCRIPT.md` (every
//! line, the file it goes in and when the coach says it) and `SCRIPT.csv` (the same as a
//! checklist). Both come from the catalogue in `workout_core::voice`; a test fails when the
//! committed copies are stale. Run after changing a line or adding an exercise:
//! `cargo run -p workout-core --example voice_script`.

use std::path::Path;

use workout_core::voice::{script_csv, script_markdown};

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../web/public/voices");
    std::fs::create_dir_all(&dir).expect("voices folder");
    for (name, text) in [
        ("SCRIPT.md", script_markdown()),
        ("SCRIPT.csv", script_csv()),
    ] {
        let path = dir.join(name);
        std::fs::write(&path, text).expect("script written");
        println!("wrote {}", path.display());
    }
}
