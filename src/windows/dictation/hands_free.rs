//! The Windows open-mic listener: a hotkey arms it, voice activity cuts
//! phrases, and each phrase is one ordinary dictation job.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, TrySendError};
use std::sync::{Arc, RwLock};
use std::thread::{self, JoinHandle};

use color_eyre::eyre::{Result, eyre};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, RegisterHotKey, UnregisterHotKey,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetMessageW, KillTimer, PostThreadMessageW, SetTimer, WM_HOTKEY, WM_QUIT, WM_TIMER,
};

use crate::desktop::events::{DictationPhase, EventLog};
use crate::dictation::hands_free::{self, Endpoint, Paste, Visual};
use crate::rune_hud::HudSender;
use crate::transcription::engine::TranscriptionEngine;

use super::{Job, OutputJob};

const ID_TOGGLE: i32 = 0x4854;
const ID_DISARM: i32 = 0x4845;
const VK_H: u32 = 0x48;
const VK_ESCAPE: u32 = 0x1B;
const HOTKEY_MODS: u32 = MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT;

enum Command {
    Toggle,
    Disarm,
}

/// What the listener passes when a phrase is ready to transcribe.
pub(super) struct Host<'a> {
    pub(super) engine: &'a TranscriptionEngine,
    pub(super) jobs: &'a std::sync::mpsc::SyncSender<OutputJob>,
    pub(super) events: &'a mut EventLog,
    pub(super) pending: &'a mut usize,
    pub(super) next_job_id: &'a mut u64,
    pub(super) job_ids: &'a mut std::collections::VecDeque<u64>,
    pub(super) mode_runtime: &'a Arc<RwLock<crate::dictation::modes::ModeRuntime>>,
    pub(super) indicator: Option<&'a HudSender>,
}

pub(super) struct Session {
    endpoint: Endpoint,
    commands: Receiver<Command>,
    // Held so its Drop unregisters the hotkeys and joins the thread. Nothing
    // else reads it.
    #[allow(dead_code)]
    hotkeys: HotkeyThread,
    enabled: bool,
    armed: bool,
    wake_word: String,
    press_enter: bool,
    silence_ms: u32,
    generation: u64,
    busy: bool,
    held: Option<Vec<f32>>,
    hud_shown: bool,
}

impl Session {
    pub(super) fn start() -> Self {
        let (tx, commands) = mpsc::channel();
        let runtime = hands_free::runtime();
        Self {
            endpoint: Endpoint::new(runtime.silence_ms),
            commands,
            hotkeys: HotkeyThread::spawn(tx),
            enabled: runtime.enabled,
            armed: false,
            wake_word: runtime.wake_word,
            press_enter: runtime.press_enter,
            silence_ms: runtime.silence_ms,
            generation: runtime.generation,
            busy: false,
            held: None,
            hud_shown: false,
        }
    }

    pub(super) fn wants_microphone(&self) -> bool {
        self.armed && self.enabled
    }

    pub(super) fn armed(&self) -> bool {
        self.armed && self.enabled
    }

    /// Applies a settings change, a hotkey, and the overlay. A capture that
    /// is already recording owns the overlay until it finishes.
    pub(super) fn poll(&mut self, capture_active: bool, indicator: Option<&HudSender>) {
        self.refresh();
        while let Ok(command) = self.commands.try_recv() {
            match command {
                Command::Toggle => {
                    if self.armed {
                        self.disarm();
                    } else {
                        self.arm();
                    }
                }
                Command::Disarm => self.disarm(),
            }
        }
        if !self.enabled && self.armed {
            self.disarm();
        }
        if capture_active {
            self.endpoint.reset();
            if hands_free::visual() == Visual::Listening && self.armed {
                hands_free::set_visual(Visual::Armed);
            }
            self.hud_shown = false;
            return;
        }
        if self.armed && !self.hud_shown {
            self.hud_shown = true;
            if hands_free::visual() == Visual::Off {
                hands_free::set_visual(Visual::Armed);
            }
            if let Some(indicator) = indicator {
                indicator.send(crate::rune_hud::HudEvent::Started);
                indicator.send(crate::rune_hud::HudEvent::Holding(false));
            }
        } else if !self.armed && self.hud_shown {
            self.hud_shown = false;
            if let Some(indicator) = indicator {
                indicator.send(crate::rune_hud::HudEvent::Cancelled);
            }
        }
    }

    /// Hands the chunk to voice activity. A finished phrase is queued when
    /// the engine is free, and held when a phrase is already transcribing.
    pub(super) fn on_audio(
        &mut self,
        samples: &[f32],
        sample_rate: u32,
        paused: bool,
        host: &mut Host<'_>,
    ) -> Result<()> {
        if !self.armed || paused {
            self.endpoint.reset();
            if hands_free::visual() == Visual::Listening && self.armed {
                hands_free::set_visual(Visual::Armed);
            }
            return Ok(());
        }
        if let Some(segment) = self.endpoint.push(samples, sample_rate) {
            hands_free::set_visual(Visual::Armed);
            self.submit(segment, host)?;
        } else if self.endpoint.speaking() {
            hands_free::set_visual(Visual::Listening);
            if let Some(indicator) = host.indicator {
                indicator.meter(samples);
            }
        } else if hands_free::visual() == Visual::Listening {
            hands_free::set_visual(Visual::Armed);
        }
        Ok(())
    }

    /// A hands-free job left the worker. The phrase that ended while it ran
    /// goes next.
    pub(super) fn on_job(&mut self, hands_free_job: bool, host: &mut Host<'_>) -> Result<()> {
        if !hands_free_job {
            return Ok(());
        }
        self.busy = false;
        if let Some(segment) = self.held.take() {
            self.submit(segment, host)?;
        }
        Ok(())
    }

    fn submit(&mut self, samples: Vec<f32>, host: &mut Host<'_>) -> Result<()> {
        if self.busy {
            self.held = Some(samples);
            return Ok(());
        }
        if self.enqueue(&samples, host)? {
            self.busy = true;
        }
        Ok(())
    }

    fn enqueue(&mut self, samples: &[f32], host: &mut Host<'_>) -> Result<bool> {
        let language = host
            .engine
            .held_selection()
            .unwrap_or_else(|| crate::app_settings::transcription_selection().1)
            .language;
        let audio_ms = (samples.len() as u64).saturating_mul(1_000) / 16_000;
        let recording = crate::history::Recording::keep(samples);
        let reads_page = host
            .mode_runtime
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .reads_page();
        let stream: Option<crate::transcription::engine::LiveStream> = None;
        let pauses: Option<crate::transcription::engine::PauseChunks> = None;
        let transcript = match host.engine.finish(stream, pauses, samples.to_vec()) {
            Ok(transcript) => transcript,
            Err(error) => {
                tracing::warn!(%error, "hands-free phrase was not queued");
                return Ok(false);
            }
        };
        let job = OutputJob::Dictation(Box::new(Job {
            context: crate::windows::context::begin_capture(reads_page),
            transcript,
            audio_ms,
            language,
            recording,
            flavour: crate::dictation::DictationFlavour::Normal,
            print: None,
            by_shortcut: false,
            stop_phrase: None,
            return_to: crate::windows::paste::CaptureWindow::read(),
            hands_free: Some(Paste {
                wake_word: self.wake_word.clone(),
                press_enter: self.press_enter,
            }),
        }));
        match host.jobs.try_send(job) {
            Ok(()) => {
                *host.pending += 1;
                *host.next_job_id += 1;
                host.job_ids.push_back(*host.next_job_id);
                host.events.dictation(DictationPhase::Transcribing, "")?;
                Ok(true)
            }
            Err(TrySendError::Full(_)) => {
                tracing::warn!("hands-free phrase dropped because the dictation queue is full");
                Ok(false)
            }
            Err(TrySendError::Disconnected(_)) => {
                Err(eyre!("Windows dictation worker is unavailable"))
            }
        }
    }

    fn refresh(&mut self) {
        let runtime = hands_free::runtime();
        if runtime.generation == self.generation {
            return;
        }
        self.generation = runtime.generation;
        self.enabled = runtime.enabled;
        self.wake_word = runtime.wake_word;
        self.press_enter = runtime.press_enter;
        if runtime.silence_ms != self.silence_ms {
            self.silence_ms = runtime.silence_ms;
            self.endpoint.set_silence(runtime.silence_ms);
        }
    }

    fn arm(&mut self) {
        if !self.enabled {
            return;
        }
        self.armed = true;
        self.endpoint.reset();
        self.hud_shown = false;
        hands_free::set_armed(true);
        hands_free::set_visual(Visual::Armed);
    }

    fn disarm(&mut self) {
        self.armed = false;
        self.endpoint.reset();
        self.held = None;
        hands_free::set_armed(false);
        hands_free::set_visual(Visual::Off);
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        hands_free::set_armed(false);
        hands_free::set_visual(Visual::Off);
    }
}

struct HotkeyThread {
    quit: Arc<AtomicBool>,
    thread_id: Arc<AtomicU32>,
    thread: Option<JoinHandle<()>>,
}

impl HotkeyThread {
    fn spawn(commands: Sender<Command>) -> Self {
        let quit = Arc::new(AtomicBool::new(false));
        let thread_id = Arc::new(AtomicU32::new(0));
        let quit_flag = Arc::clone(&quit);
        let id = Arc::clone(&thread_id);
        let thread = thread::Builder::new()
            .name("hex-hands-free".into())
            .spawn(move || hotkey_loop(commands, quit_flag, id))
            .ok();
        Self {
            quit,
            thread_id,
            thread,
        }
    }
}

impl Drop for HotkeyThread {
    fn drop(&mut self) {
        self.quit.store(true, Ordering::Release);
        let id = self.thread_id.load(Ordering::Acquire);
        if id != 0 {
            unsafe {
                PostThreadMessageW(id, WM_QUIT, 0, 0);
            }
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn hotkey_loop(commands: Sender<Command>, quit: Arc<AtomicBool>, thread_id: Arc<AtomicU32>) {
    thread_id.store(
        unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() },
        Ordering::Release,
    );
    unsafe {
        SetTimer(std::ptr::null_mut(), 1, 50, None);
    }
    let mut registered = Registered::default();
    registered.sync();
    let mut message = windows_sys::Win32::UI::WindowsAndMessaging::MSG::default();
    loop {
        if quit.load(Ordering::Acquire) {
            break;
        }
        let status = unsafe { GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) };
        if status == 0 || status == -1 || quit.load(Ordering::Acquire) {
            break;
        }
        match message.message {
            WM_HOTKEY => match message.wParam as i32 {
                ID_TOGGLE => {
                    let _ = commands.send(Command::Toggle);
                    super::wake();
                }
                ID_DISARM => {
                    let _ = commands.send(Command::Disarm);
                    super::wake();
                }
                _ => {}
            },
            WM_TIMER => registered.sync(),
            _ => {}
        }
    }
    registered.clear();
    unsafe {
        KillTimer(std::ptr::null_mut(), 1);
    }
}

#[derive(Default)]
struct Registered {
    toggle: bool,
    escape: bool,
    warned: bool,
}

impl Registered {
    fn sync(&mut self) {
        let want_toggle = hands_free::hotkey_enabled();
        let want_escape = want_toggle && hands_free::hotkey_armed();
        self.set(ID_TOGGLE, HOTKEY_MODS, VK_H, want_toggle, true);
        self.set(ID_DISARM, MOD_NOREPEAT, VK_ESCAPE, want_escape, false);
    }

    fn set(&mut self, id: i32, modifiers: u32, key: u32, want: bool, toggle: bool) {
        let registered = if toggle { self.toggle } else { self.escape };
        if registered == want {
            return;
        }
        if registered {
            unsafe {
                UnregisterHotKey(std::ptr::null_mut(), id);
            }
        }
        let now = if want {
            let ok = unsafe { RegisterHotKey(std::ptr::null_mut(), id, modifiers, key) } != 0;
            if !ok && toggle && !self.warned {
                tracing::warn!("could not register Ctrl+Shift+H for hands-free");
                self.warned = true;
            }
            if ok && toggle {
                self.warned = false;
            }
            ok
        } else {
            false
        };
        if toggle {
            self.toggle = now;
        } else {
            self.escape = now;
        }
    }

    fn clear(&mut self) {
        self.set(ID_TOGGLE, HOTKEY_MODS, VK_H, false, true);
        self.set(ID_DISARM, MOD_NOREPEAT, VK_ESCAPE, false, false);
    }
}
