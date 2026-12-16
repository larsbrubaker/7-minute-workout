//! A single playback worker keeps MP3 decoding and system speech off the animation thread.
use rodio::{buffer::SamplesBuffer, source::SineWave, Decoder, OutputStream, Sink, Source};
use std::{
    collections::{HashMap, VecDeque},
    io::Cursor,
    process::{Child, Command},
    sync::mpsc::{self, RecvTimeoutError},
    thread,
    time::Duration,
};
use workout_core::{
    session::Beep,
    voice::{SystemVoice, VoicePack},
};

include!(concat!(env!("OUT_DIR"), "/voices.rs"));
pub fn packs() -> Vec<VoicePack> {
    VoicePack::parse_index(INDEX)
}

pub enum Cue {
    Tone(Beep),
    Hush,
    Prepare(Vec<String>),
    Play(Vec<String>, String, Option<String>),
}

pub struct Audio {
    tx: Option<mpsc::Sender<Cue>>,
    worker: Option<thread::JoinHandle<()>>,
}
impl Audio {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            tx: Some(tx),
            worker: Some(thread::spawn(move || playback(rx))),
        }
    }
    pub fn send(&self, cue: Cue) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(cue);
        }
    }
}
impl Drop for Audio {
    fn drop(&mut self) {
        self.tx.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn decode(url: &str) -> Option<rodio::source::Buffered<SamplesBuffer<i16>>> {
    let (_, data) = CLIPS.iter().find(|(key, _)| *key == url)?;
    let decoder = Decoder::new(Cursor::new(*data)).ok()?;
    Some(
        SamplesBuffer::new(
            decoder.channels(),
            decoder.sample_rate(),
            decoder.collect::<Vec<_>>(),
        )
        .buffered(),
    )
}

fn stop(child: &mut Option<Child>, sink: &mut Option<Sink>) {
    if let Some(mut process) = child.take() {
        let _ = process.kill();
        let _ = process.wait();
    }
    if let Some(s) = sink.take() {
        s.stop();
    }
}

fn playback(rx: mpsc::Receiver<Cue>) {
    let output = OutputStream::try_default().ok();
    let sink = || {
        output
            .as_ref()
            .and_then(|(_, handle)| Sink::try_new(handle).ok())
    };
    let mut speech: Option<Sink> = None;
    let mut child: Option<Child> = None;
    let mut pending = VecDeque::new();
    let mut cache = HashMap::new();
    let mut prepare = Vec::<String>::new();
    loop {
        let next = if !prepare.is_empty() {
            rx.recv_timeout(Duration::ZERO)
        } else if pending.is_empty() && child.is_none() {
            rx.recv().map_err(|_| RecvTimeoutError::Disconnected)
        } else {
            rx.recv_timeout(Duration::from_millis(15))
        };
        match next {
            Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => {
                if let Some(url) = prepare.pop() {
                    if let Some(clip) = decode(&url) {
                        cache.insert(url, clip);
                    }
                }
            }
            Ok(Cue::Prepare(urls)) => {
                cache.clear();
                prepare = urls;
            }
            Ok(Cue::Hush) => {
                pending.clear();
                stop(&mut child, &mut speech);
            }
            Ok(Cue::Tone(beep)) => {
                if let Some(s) = sink() {
                    let notes: &[(f32, u64)] = match beep {
                        Beep::Tick => &[(880., 140)],
                        Beep::Go => &[(1320., 420)],
                        Beep::Stop => &[(520., 380)],
                        Beep::Fanfare => &[(784., 140), (988., 140), (1175., 140), (1568., 600)],
                    };
                    for &(hz, ms) in notes {
                        s.append(
                            SineWave::new(hz)
                                .take_duration(Duration::from_millis(ms))
                                .amplify(0.25),
                        );
                    }
                    s.detach();
                }
            }
            Ok(cue @ Cue::Play(..)) => pending.push_back(cue),
        }
        if child
            .as_mut()
            .is_some_and(|c| !matches!(c.try_wait(), Ok(None)))
        {
            child = None;
        }
        if child.is_some() || speech.as_ref().is_some_and(|s| !s.empty()) {
            continue;
        }
        if let Some(Cue::Play(urls, text, voice)) = pending.pop_front() {
            if !urls.is_empty() {
                let clips: Option<Vec<_>> = urls
                    .iter()
                    .map(|u| cache.get(u).cloned().or_else(|| decode(u)))
                    .collect();
                if let (Some(clips), Some(s)) = (clips, sink()) {
                    for clip in clips {
                        s.append(clip);
                    }
                    speech = Some(s);
                    continue;
                }
            }
            child = speak(&text, voice.as_deref());
        }
    }
    stop(&mut child, &mut speech);
}

#[cfg(windows)]
fn powershell(script: &str) -> Command {
    use std::os::windows::process::CommandExt;
    let mut cmd = Command::new("powershell.exe");
    cmd.creation_flags(0x08000000).args(["-NoProfile","-NonInteractive","-Command"])
        .arg(format!("Add-Type -AssemblyName System.Speech; $s=New-Object System.Speech.Synthesis.SpeechSynthesizer; {script}"));
    cmd
}

fn speak(text: &str, voice: Option<&str>) -> Option<Child> {
    #[cfg(windows)]
    return powershell(
        "if ($env:WORKOUT_VOICE) {$s.SelectVoice($env:WORKOUT_VOICE)}; $s.Speak($env:WORKOUT_TEXT)",
    )
    .env("WORKOUT_TEXT", text)
    .env("WORKOUT_VOICE", voice.unwrap_or_default())
    .spawn()
    .ok();
    #[cfg(not(windows))]
    {
        let mut cmd = Command::new(if cfg!(target_os = "macos") {
            "say"
        } else {
            "espeak"
        });
        if let Some(v) = voice {
            cmd.args(["-v", v]);
        }
        cmd.args(["--", text]).spawn().ok()
    }
}

pub fn voices() -> Vec<SystemVoice> {
    #[cfg(windows)]
    let output=powershell("$s.GetInstalledVoices() | ForEach-Object { $_.VoiceInfo.Name + [char]9 + $_.VoiceInfo.Culture.Name }").output();
    #[cfg(target_os = "macos")]
    let output = Command::new("say").args(["-v", "?"]).output();
    #[cfg(target_os = "linux")]
    let output = Command::new("espeak").arg("--voices=en").output();
    let Ok(out) = output else { return Vec::new() };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|line| {
            #[cfg(windows)]
            let (name, lang) = line.split_once('\t')?;
            #[cfg(target_os = "macos")]
            let (name, lang) = line
                .split('#')
                .next()?
                .trim()
                .rsplit_once(char::is_whitespace)?;
            #[cfg(target_os = "linux")]
            let (name, lang) = {
                let mut fields = line.split_whitespace();
                fields.next()?.parse::<u32>().ok()?;
                let lang = fields.next()?;
                (fields.nth(2)?, lang)
            };
            Some(SystemVoice {
                name: name.trim().into(),
                lang: lang.replace('_', "-"),
            })
        })
        .collect()
}

#[test]
fn offline_coaches_have_decodable_audio() {
    assert!(packs().len() >= 4);
    for pack in packs() {
        let urls = pack.all_urls();
        assert!(!urls.is_empty());
        for url in urls {
            assert!(
                decode(&url).is_some_and(|mut s| s.next().is_some()),
                "{url}"
            );
        }
    }
    assert!(decode("missing").is_none());
}
