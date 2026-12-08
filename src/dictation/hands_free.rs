//! Labs › Hands-free: an open microphone that pastes a phrase after a wake
//! word. Energy voice activity decides where each utterance ends, and the
//! dictation model transcribes that clip. The wake word is matched on the
//! transcript, so no second model is loaded.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, Ordering};
use std::sync::{LazyLock, RwLock};

use crate::app_settings::LabsSettings;

/// The wake word a new install listens for. Empty hears every utterance.
pub(crate) const DEFAULT_WAKE_WORD: &str = "speak";
/// How long the mic must stay quiet before the phrase is transcribed.
pub(crate) const DEFAULT_SILENCE_MS: u32 = 700;
/// Press Enter after the paste unless the setting says not to.
pub(crate) const DEFAULT_PRESS_ENTER: bool = true;
pub(crate) const MIN_SILENCE_MS: u32 = 200;
pub(crate) const MAX_SILENCE_MS: u32 = 3_000;
const MAX_WAKE_CHARS: usize = 40;

const SAMPLE_RATE: u32 = 16_000;
const FRAME: usize = 320;
const PREROLL_FRAMES: usize = 15;
const START_FRAMES: u32 = 2;
const MIN_VOICED_FRAMES: u32 = 8;
const HANG_FRAMES: u32 = 4;
const MAX_FRAMES: usize = 20 * 50;
const SPEECH_FLOOR: f32 = 0.012;
const NOISE_RATIO: f32 = 3.5;

/// What the tray and overlay call the open microphone.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Visual {
    Off = 0,
    Armed = 1,
    Listening = 2,
}

impl Visual {
    fn from_byte(value: u8) -> Self {
        match value {
            1 => Self::Armed,
            2 => Self::Listening,
            _ => Self::Off,
        }
    }
}

static VISUAL: AtomicU8 = AtomicU8::new(0);
static ENABLED: AtomicBool = AtomicBool::new(false);
static ARMED: AtomicBool = AtomicBool::new(false);
static PRESS_ENTER: AtomicBool = AtomicBool::new(DEFAULT_PRESS_ENTER);
static SILENCE_MS: AtomicU32 = AtomicU32::new(DEFAULT_SILENCE_MS);
static GENERATION: AtomicU64 = AtomicU64::new(0);
static WAKE_WORD: LazyLock<RwLock<String>> =
    LazyLock::new(|| RwLock::new(DEFAULT_WAKE_WORD.to_owned()));

pub(crate) fn visual() -> Visual {
    Visual::from_byte(VISUAL.load(Ordering::Acquire))
}

#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) fn set_visual(visual: Visual) {
    VISUAL.store(visual as u8, Ordering::Release);
}

#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) fn set_armed(armed: bool) {
    ARMED.store(armed, Ordering::Release);
}

#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) fn hotkey_armed() -> bool {
    ARMED.load(Ordering::Acquire)
}

#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) fn hotkey_enabled() -> bool {
    ENABLED.load(Ordering::Acquire)
}

/// The switches the listener and the hotkey thread read. `enabled` is the
/// Labs gate after OS and policy checks, not the raw saved bool.
#[derive(Clone, Debug, Eq, PartialEq)]
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) struct Runtime {
    pub(crate) enabled: bool,
    pub(crate) wake_word: String,
    pub(crate) press_enter: bool,
    pub(crate) silence_ms: u32,
    pub(crate) generation: u64,
}

#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) fn runtime() -> Runtime {
    Runtime {
        enabled: ENABLED.load(Ordering::Acquire),
        wake_word: WAKE_WORD
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .clone(),
        press_enter: PRESS_ENTER.load(Ordering::Acquire),
        silence_ms: SILENCE_MS.load(Ordering::Acquire),
        generation: GENERATION.load(Ordering::Acquire),
    }
}

/// Records the saved switches. `enabled` is already gated for this OS.
pub(crate) fn publish(labs: &LabsSettings, enabled: bool) {
    let wake: String = labs
        .hands_free_wake_word
        .trim()
        .chars()
        .take(MAX_WAKE_CHARS)
        .collect();
    *WAKE_WORD.write().unwrap_or_else(|error| error.into_inner()) = wake;
    PRESS_ENTER.store(labs.hands_free_press_enter, Ordering::Release);
    SILENCE_MS.store(
        labs.hands_free_silence_ms
            .clamp(MIN_SILENCE_MS, MAX_SILENCE_MS),
        Ordering::Release,
    );
    ENABLED.store(enabled, Ordering::Release);
    GENERATION.fetch_add(1, Ordering::Release);
}

/// How a hands-free job pastes: the wake word to strip, and whether Enter
/// follows the paste.
#[derive(Clone, Debug, Eq, PartialEq)]
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) struct Paste {
    pub(crate) wake_word: String,
    pub(crate) press_enter: bool,
}

/// What the transcript was, once the wake word was looked for at its start.
#[derive(Clone, Debug, Eq, PartialEq)]
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) enum WakeMatch {
    /// The wake word was not the first words, so the utterance is dropped.
    Ignore,
    /// Nothing was said, or only the wake word.
    Empty,
    /// The phrase after the wake word, ready to paste.
    Phrase(String),
}

/// Strips a leading wake word. Matching is whole words, ignoring case and
/// the punctuation between them. An empty wake word keeps the utterance.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) fn phrase_after_wake(transcript: &str, wake: &str) -> WakeMatch {
    let transcript = transcript.trim();
    if transcript.is_empty() {
        return WakeMatch::Empty;
    }
    let wake = wake.trim();
    if wake.is_empty() {
        return WakeMatch::Phrase(transcript.to_owned());
    }
    let wake_words = crate::dictation::voice_prompt::words(wake);
    if wake_words.is_empty() {
        return WakeMatch::Phrase(transcript.to_owned());
    }
    let text_words = crate::dictation::voice_prompt::words(transcript);
    if text_words.len() < wake_words.len()
        || !text_words
            .iter()
            .zip(&wake_words)
            .all(|(word, wake)| word.key == wake.key)
    {
        return WakeMatch::Ignore;
    }
    if text_words.len() == wake_words.len() {
        return WakeMatch::Empty;
    }
    let rest = transcript[text_words[wake_words.len()].start..]
        .trim()
        .to_owned();
    if rest.is_empty() {
        WakeMatch::Empty
    } else {
        WakeMatch::Phrase(rest)
    }
}

/// Energy endpointing at 16 kHz. Speech starts after a couple of loud frames
/// and ends after the configured quiet stretch, keeping a short pre-roll.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) struct Endpoint {
    pending: Vec<f32>,
    preroll: VecDeque<Vec<f32>>,
    utterance: Vec<f32>,
    noise: f32,
    voiced_run: u32,
    silence_run: u32,
    voiced_frames: u32,
    speaking: bool,
    silence_frames: u32,
}

#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
impl Endpoint {
    pub(crate) fn new(silence_ms: u32) -> Self {
        Self {
            pending: Vec::new(),
            preroll: VecDeque::new(),
            utterance: Vec::new(),
            noise: 0.003,
            voiced_run: 0,
            silence_run: 0,
            voiced_frames: 0,
            speaking: false,
            silence_frames: silence_frames(silence_ms),
        }
    }

    pub(crate) fn set_silence(&mut self, silence_ms: u32) {
        self.silence_frames = silence_frames(silence_ms);
    }

    pub(crate) fn reset(&mut self) {
        self.pending.clear();
        self.preroll.clear();
        self.utterance.clear();
        self.voiced_run = 0;
        self.silence_run = 0;
        self.voiced_frames = 0;
        self.speaking = false;
    }

    pub(crate) fn speaking(&self) -> bool {
        self.speaking
    }

    /// Feeds one capture chunk. Returns the 16 kHz utterance when it ended.
    pub(crate) fn push(&mut self, samples: &[f32], sample_rate: u32) -> Option<Vec<f32>> {
        self.pending.extend(to_16k(samples, sample_rate));
        while self.pending.len() >= FRAME {
            let frame: Vec<f32> = self.pending.drain(..FRAME).collect();
            if let Some(segment) = self.take_frame(frame) {
                return Some(segment);
            }
        }
        None
    }

    fn take_frame(&mut self, frame: Vec<f32>) -> Option<Vec<f32>> {
        let level = rms(&frame);
        let threshold = self.noise.max(0.003) * NOISE_RATIO;
        let threshold = threshold.max(SPEECH_FLOOR);
        let voiced = level >= threshold;
        if !self.speaking {
            self.remember_preroll(frame);
            if voiced {
                self.voiced_run += 1;
                if self.voiced_run >= START_FRAMES {
                    self.speaking = true;
                    self.silence_run = 0;
                    self.voiced_frames = self.voiced_run;
                    self.utterance = self.preroll.drain(..).flatten().collect();
                }
            } else {
                self.voiced_run = 0;
                self.noise = self.noise * 0.98 + level * 0.02;
            }
            return None;
        }
        self.utterance.extend_from_slice(&frame);
        if voiced {
            self.silence_run = 0;
            self.voiced_frames += 1;
        } else {
            self.silence_run += 1;
        }
        let too_long = self.utterance.len() / FRAME >= MAX_FRAMES;
        if self.silence_run < self.silence_frames && !too_long {
            return None;
        }
        let voiced_frames = self.voiced_frames;
        let trailing = self.silence_run.saturating_sub(HANG_FRAMES) as usize * FRAME;
        let mut audio = std::mem::take(&mut self.utterance);
        self.speaking = false;
        self.voiced_run = 0;
        self.silence_run = 0;
        self.voiced_frames = 0;
        self.preroll.clear();
        if voiced_frames < MIN_VOICED_FRAMES && !too_long {
            return None;
        }
        if trailing > 0 && audio.len() > trailing {
            audio.truncate(audio.len() - trailing);
        }
        Some(audio)
    }

    fn remember_preroll(&mut self, frame: Vec<f32>) {
        self.preroll.push_back(frame);
        while self.preroll.len() > PREROLL_FRAMES {
            self.preroll.pop_front();
        }
    }
}

fn silence_frames(silence_ms: u32) -> u32 {
    (silence_ms.clamp(MIN_SILENCE_MS, MAX_SILENCE_MS) / 20).max(1)
}

fn rms(frame: &[f32]) -> f32 {
    if frame.is_empty() {
        return 0.0;
    }
    let energy: f32 = frame.iter().map(|sample| sample * sample).sum();
    (energy / frame.len() as f32).sqrt()
}

fn to_16k(samples: &[f32], sample_rate: u32) -> Vec<f32> {
    if samples.is_empty() || sample_rate == 0 || sample_rate == SAMPLE_RATE {
        return samples.to_vec();
    }
    let out_len = (samples.len() as u64 * u64::from(SAMPLE_RATE) / u64::from(sample_rate)) as usize;
    if out_len == 0 {
        return Vec::new();
    }
    let scale = sample_rate as f32 / SAMPLE_RATE as f32;
    let mut out = Vec::with_capacity(out_len);
    for index in 0..out_len {
        let position = index as f32 * scale;
        let left = position as usize;
        let frac = position - left as f32;
        let a = samples[left.min(samples.len() - 1)];
        let b = samples[(left + 1).min(samples.len() - 1)];
        out.push(a + (b - a) * frac);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(ms: u32, amplitude: f32) -> Vec<f32> {
        let count = SAMPLE_RATE as usize * ms as usize / 1000;
        (0..count)
            .map(|index| {
                let phase = index as f32 * 200.0 * std::f32::consts::TAU / SAMPLE_RATE as f32;
                phase.sin() * amplitude
            })
            .collect()
    }

    fn quiet(ms: u32) -> Vec<f32> {
        vec![0.0; SAMPLE_RATE as usize * ms as usize / 1000]
    }

    #[test]
    fn silence_never_ends_an_utterance() {
        let mut endpoint = Endpoint::new(DEFAULT_SILENCE_MS);
        assert!(endpoint.push(&quiet(2_000), SAMPLE_RATE).is_none());
        assert!(!endpoint.speaking());
    }

    #[test]
    fn a_phrase_ends_after_the_quiet_stretch() {
        let mut endpoint = Endpoint::new(DEFAULT_SILENCE_MS);
        let mut audio = quiet(500);
        audio.extend(tone(400, 0.2));
        audio.extend(quiet(900));
        let segment = endpoint
            .push(&audio, SAMPLE_RATE)
            .expect("the tone then the quiet stretch is one phrase");
        assert!(segment.len() > SAMPLE_RATE as usize * 400 / 1000);
        assert!(segment.len() < SAMPLE_RATE as usize);
        assert!(!endpoint.speaking());
    }

    #[test]
    fn a_short_blip_is_discarded() {
        let mut endpoint = Endpoint::new(DEFAULT_SILENCE_MS);
        let mut audio = tone(80, 0.2);
        audio.extend(quiet(900));
        assert!(endpoint.push(&audio, SAMPLE_RATE).is_none());
    }

    #[test]
    fn the_quiet_stretch_has_to_finish() {
        let mut endpoint = Endpoint::new(DEFAULT_SILENCE_MS);
        let mut audio = tone(400, 0.2);
        audio.extend(quiet(200));
        assert!(endpoint.push(&audio, SAMPLE_RATE).is_none());
        assert!(endpoint.speaking());
        assert!(endpoint.push(&quiet(700), SAMPLE_RATE).is_some());
    }

    #[test]
    fn other_sample_rates_are_heard_at_16_khz() {
        let mut endpoint = Endpoint::new(DEFAULT_SILENCE_MS);
        let frames = 8_000_usize * 400 / 1000;
        let tone: Vec<f32> = (0..frames)
            .map(|index| {
                let phase = index as f32 * 200.0 * std::f32::consts::TAU / 8_000.0;
                phase.sin() * 0.2
            })
            .collect();
        let mut audio = tone;
        audio.extend(vec![0.0; 8_000 * 900 / 1000]);
        assert!(endpoint.push(&audio, 8_000).is_some());
    }

    #[test]
    fn the_wake_word_must_lead_and_is_removed() {
        assert_eq!(
            phrase_after_wake("Speak, hello there.", "speak"),
            WakeMatch::Phrase("hello there.".into())
        );
        assert_eq!(
            phrase_after_wake("SPEAK hello", "Speak"),
            WakeMatch::Phrase("hello".into())
        );
        assert_eq!(
            phrase_after_wake("Hey speak, bank.", "hey speak"),
            WakeMatch::Phrase("bank.".into())
        );
        assert_eq!(
            phrase_after_wake("speaking of things", "speak"),
            WakeMatch::Ignore
        );
        assert_eq!(
            phrase_after_wake("please speak hello", "speak"),
            WakeMatch::Ignore
        );
        assert_eq!(phrase_after_wake("speak", "speak"), WakeMatch::Empty);
        assert_eq!(phrase_after_wake("   ", "speak"), WakeMatch::Empty);
        assert_eq!(
            phrase_after_wake("hello there", ""),
            WakeMatch::Phrase("hello there".into())
        );
        assert_eq!(
            phrase_after_wake("hello there", "   "),
            WakeMatch::Phrase("hello there".into())
        );
    }

    #[test]
    fn a_saved_file_without_the_keys_keeps_the_defaults() {
        let labs: LabsSettings = serde_json::from_str("{}").unwrap();
        assert!(!labs.hands_free);
        assert_eq!(labs.hands_free_wake_word, DEFAULT_WAKE_WORD);
        assert!(labs.hands_free_press_enter);
        assert_eq!(labs.hands_free_silence_ms, DEFAULT_SILENCE_MS);
        let explicit: LabsSettings =
            serde_json::from_str(r#"{"hands_free_wake_word":"","hands_free_press_enter":false}"#)
                .unwrap();
        assert!(explicit.hands_free_wake_word.is_empty());
        assert!(!explicit.hands_free_press_enter);
    }
}
