//! `AppState`, the coach's voice: which voice speaks (the browser's automatic pick, one of its
//! voices, or a recorded voice pack), the voices the browser and the voices folder offer, and
//! saying an [`Utterance`] through the chosen one.
//!
//! A voice pack plays recordings when it has every one the utterance needs and falls back to
//! speech synthesis (the automatic voice) when it does not (`voice.rs`).

use agg_gui::animation::{request_draw, request_layout};

use super::AppState;
use crate::exercises::ExerciseId;
use crate::voice::{self, SystemVoice, Utterance, VoiceChoice, VoicePack};

impl AppState {
    /// The recorded voices found, or `None` while the voices index is still loading.
    pub fn voice_packs(&self) -> Option<Vec<VoicePack>> {
        self.inner.borrow().voice_packs.clone()
    }

    /// The browser's English speech-synthesis voices.
    pub fn system_voices(&self) -> Vec<SystemVoice> {
        self.inner.borrow().system_voices.clone()
    }

    /// The voices folder's index has loaded (the web shell parses `voices/index.json`).
    pub fn set_voice_packs(&self, packs: Vec<VoicePack>) {
        {
            let mut inner = self.inner.borrow_mut();
            inner.voice_packs = Some(packs);
            Self::bump_detail(&mut inner);
        }
        self.apply_coach();
    }

    /// The browser's voices have loaded or changed. Only English voices are kept: the coach's
    /// lines are English.
    pub fn set_system_voices(&self, mut voices: Vec<SystemVoice>) {
        voices.retain(|v| v.lang.to_ascii_lowercase().starts_with("en"));
        voices.sort_by(|a, b| a.lang.cmp(&b.lang).then_with(|| a.name.cmp(&b.name)));
        voices.dedup_by(|a, b| a.name == b.name);
        let mut inner = self.inner.borrow_mut();
        if inner.system_voices != voices {
            inner.system_voices = voices;
            Self::bump_detail(&mut inner);
        }
    }

    /// Make `choice` the coach and save it.
    pub fn select_coach(&self, choice: VoiceChoice) {
        self.update_settings(|s| s.coach = choice);
        {
            let mut inner = self.inner.borrow_mut();
            Self::bump_detail(&mut inner);
        }
        self.apply_coach();
    }

    /// Say the sample lines in `choice`'s voice (Settings ▸ Voice), whatever the voice
    /// setting, then go back to the chosen coach.
    pub fn preview_coach(&self, choice: &VoiceChoice) {
        let exercise = self.settings().routine[0];
        self.platform.hush();
        if let VoiceChoice::System(name) = choice {
            self.platform.use_system_voice(Some(name));
        } else {
            self.platform.use_system_voice(None);
        }
        for (i, utterance) in voice::preview(exercise).iter().enumerate() {
            self.say_as(choice, utterance, i == 0);
        }
        self.apply_coach();
        request_draw();
    }

    /// The pack that speaks for `choice`, once the voices have loaded: the named pack, or for
    /// the built-in coach the pack the Gender and Accent settings pick.
    pub fn pack_for(&self, choice: &VoiceChoice) -> Option<VoicePack> {
        let inner = self.inner.borrow();
        let packs = inner.voice_packs.as_ref()?;
        match choice {
            VoiceChoice::Pack(id) => packs.iter().find(|p| &p.id == id).cloned(),
            VoiceChoice::Automatic => voice::pick_coach(
                packs,
                inner.settings.coach_gender,
                inner.settings.coach_accent,
            )
            .cloned(),
            VoiceChoice::System(_) => None,
        }
    }

    /// Choose the built-in coach by gender and accent (and stop using an actor's pack).
    pub fn set_coach_voice(&self, gender: voice::Gender, accent: bool) {
        self.select_coach_with(|s| {
            s.coach = VoiceChoice::Automatic;
            s.coach_gender = gender;
            s.coach_accent = accent;
        });
    }

    fn select_coach_with(&self, f: impl FnOnce(&mut crate::settings::Settings)) {
        self.update_settings(f);
        {
            let mut inner = self.inner.borrow_mut();
            Self::bump_detail(&mut inner);
        }
        self.apply_coach();
    }

    /// Point the platform at the chosen voice: the browser voice to speak with, and the
    /// pack's recordings to fetch ahead of the workout.
    pub(super) fn apply_coach(&self) {
        let coach = self.settings().coach;
        match &coach {
            VoiceChoice::System(name) => self.platform.use_system_voice(Some(name)),
            _ => self.platform.use_system_voice(None),
        }
        if let Some(pack) = self.pack_for(&coach) {
            self.platform.preload_clips(&pack.all_urls());
        }
        request_layout();
    }

    /// Say `utterance` in the chosen coach's voice.
    pub(super) fn say(&self, utterance: &Utterance, interrupt: bool) {
        let coach = self.settings().coach;
        self.say_as(&coach, utterance, interrupt);
    }

    fn say_as(&self, choice: &VoiceChoice, utterance: &Utterance, interrupt: bool) {
        if let Some(pack) = self.pack_for(choice) {
            let platform = self.platform.clone();
            let humor = self.settings().humor;
            let urls = {
                let mut inner = self.inner.borrow_mut();
                inner
                    .takes
                    .resolve(&pack, utterance, humor, &mut || platform.random())
            };
            if let Some(urls) = urls {
                self.platform.play_clips(&urls, &utterance.text, interrupt);
                return;
            }
        }
        self.platform.speak(&utterance.text, interrupt);
    }

    /// What the chosen pack still lacks for the routine (empty for other voices).
    pub fn coach_missing(&self) -> Vec<String> {
        let settings = self.settings();
        self.pack_for(&settings.coach)
            .map(|p| p.missing_for(&settings.routine))
            .unwrap_or_default()
    }

    /// The exercise the voice preview talks about.
    pub fn preview_exercise(&self) -> ExerciseId {
        self.settings().routine[0]
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use crate::date::Date;
    use crate::platform::RecordingPlatform;
    use crate::state::AppState;
    use crate::voice::{SystemVoice, VoiceChoice, VoicePack, LINES};

    fn setup() -> (AppState, Rc<RecordingPlatform>) {
        let platform = Rc::new(RecordingPlatform::new(
            Date::new(2026, 12, 1).expect("valid"),
        ));
        (AppState::new(platform.clone()), platform)
    }

    /// A pack with every general line and the classic exercises' names.
    fn full_pack() -> Vec<VoicePack> {
        let mut files: Vec<String> = LINES.iter().map(|l| format!("{}.mp3", l.key)).collect();
        for id in crate::exercises::CLASSIC {
            files.push(format!("{}/name.mp3", id.info().key));
        }
        let json = serde_json::json!({ "packs": [{ "id": "sam", "files": files }] });
        VoicePack::parse_index(&json.to_string())
    }

    #[test]
    fn a_full_pack_plays_recordings_instead_of_speaking() {
        let (state, platform) = setup();
        state.set_voice_packs(full_pack());
        state.select_coach(VoiceChoice::Pack("sam".into()));
        assert!(!platform.calls_starting("preload").is_empty());
        assert!(state.coach_missing().is_empty());
        state.start_workout();
        assert_eq!(
            platform.calls_starting("clips!"),
            ["clips! voices/sam/get-ready.mp3 voices/sam/first-up.mp3 voices/sam/jumping-jacks/name.mp3"]
        );
        assert!(platform.calls_starting("say").is_empty());
        // The choice is saved.
        let again = AppState::new(platform.clone());
        assert_eq!(again.settings().coach, VoiceChoice::Pack("sam".into()));
    }

    #[test]
    fn a_pack_missing_a_line_speaks_that_utterance() {
        let (state, platform) = setup();
        let json = r#"{"packs":[{"id":"sam","files":["get-ready.mp3"]}]}"#;
        state.set_voice_packs(VoicePack::parse_index(json));
        state.select_coach(VoiceChoice::Pack("sam".into()));
        state.start_workout();
        assert_eq!(
            platform.calls_starting("say!"),
            ["say! Get ready. First up: Jumping jacks."]
        );
        assert!(state.coach_missing().contains(&"first-up".to_string()));
    }

    #[test]
    fn a_chosen_pack_that_has_not_loaded_falls_back_to_speech() {
        let (state, platform) = setup();
        state.select_coach(VoiceChoice::Pack("gone".into()));
        state.start_workout();
        assert_eq!(platform.calls_starting("say!").len(), 1);
    }

    #[test]
    fn previewing_a_browser_voice_switches_and_switches_back() {
        let (state, platform) = setup();
        state.set_system_voices(vec![
            SystemVoice {
                name: "Ava".into(),
                lang: "en-US".into(),
            },
            SystemVoice {
                name: "Amélie".into(),
                lang: "fr-CA".into(),
            },
        ]);
        assert_eq!(state.system_voices().len(), 1, "English voices only");
        platform.calls.borrow_mut().clear();
        state.preview_coach(&VoiceChoice::System("Ava".into()));
        let calls = platform.calls.borrow().clone();
        assert_eq!(calls[0], "hush");
        assert_eq!(calls[1], "voice Ava");
        assert_eq!(calls[2], "say! Get ready. First up: Jumping jacks.");
        assert_eq!(calls[3], "say Halfway there.");
        assert_eq!(calls[4], "voice auto", "back to the chosen coach");
    }
}
