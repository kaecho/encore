use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::model::{self, EvKind, Macro, RecordedEvent};

pub const LOG_CAP: usize = 500;
/// When trimming leading idle time, leave this much lead-in before the first event.
pub const TRIM_LEAD_MS: u64 = 300;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Idle,
    RecordCountdown,
    Recording,
    PlayCountdown,
    Playing,
    Scripting,
}

impl Mode {
    pub fn is_busy(self) -> bool {
        self != Mode::Idle
    }
}

#[derive(Clone, Copy)]
pub struct PlayProgress {
    pub loop_idx: u32,
    pub loops: u32,
    pub ev_idx: usize,
    pub ev_total: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub speed: f32,
    pub loops: u32,
    pub loop_delay_ms: u64,
    pub countdown_secs: u32,
    pub record_moves: bool,
    pub move_min_gap_ms: u64,
    pub trim_leading_idle: bool,
    pub feed_enabled: bool,
    pub feed_path: String,
    pub feed_stop_at_end: bool,
    pub lang_zh: bool,
    pub workdir: String,
    pub last_script_path: String,
    pub theme_dark: bool,
    pub rules: Vec<crate::rules::Rule>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            speed: 1.0,
            loops: 1,
            loop_delay_ms: 500,
            countdown_secs: 3,
            record_moves: true,
            move_min_gap_ms: 15,
            trim_leading_idle: true,
            feed_enabled: false,
            feed_path: String::new(),
            feed_stop_at_end: true,
            lang_zh: false,
            workdir: String::new(),
            last_script_path: String::new(),
            theme_dark: true,
            rules: Vec::new(),
        }
    }
}

/// State shared between the UI thread, the global input listener thread and
/// player/script worker threads.
pub struct Shared {
    pub mode: Mutex<Mode>,
    pub countdown_until: Mutex<Option<Instant>>,
    pub abort: AtomicBool,
    pub buffer: Mutex<Vec<RecordedEvent>>,
    pub record_t0: Mutex<Option<Instant>>,
    last_pending_move: Mutex<Option<RecordedEvent>>,
    last_kept_move_t: Mutex<Option<u64>>,
    pub marker_seq: AtomicU32,
    pub log: Mutex<Vec<String>>,
    pub listener_error: Mutex<Option<String>>,
    pub egui_ctx: Mutex<Option<eframe::egui::Context>>,
    pub macros: Mutex<BTreeMap<String, Macro>>,
    pub settings: Mutex<Settings>,
    pub progress: Mutex<Option<PlayProgress>>,
    /// Last observed pointer position (any mode) — used by the F10 position picker.
    pub last_mouse: Mutex<(f64, f64)>,
}

impl Shared {
    pub fn new(settings: Settings) -> Self {
        Self {
            mode: Mutex::new(Mode::Idle),
            countdown_until: Mutex::new(None),
            abort: AtomicBool::new(false),
            buffer: Mutex::new(Vec::new()),
            record_t0: Mutex::new(None),
            last_pending_move: Mutex::new(None),
            last_kept_move_t: Mutex::new(None),
            marker_seq: AtomicU32::new(1),
            log: Mutex::new(Vec::new()),
            listener_error: Mutex::new(None),
            egui_ctx: Mutex::new(None),
            macros: Mutex::new(BTreeMap::new()),
            settings: Mutex::new(settings),
            progress: Mutex::new(None),
            last_mouse: Mutex::new((0.0, 0.0)),
        }
    }

    pub fn mode(&self) -> Mode {
        *self.mode.lock().unwrap()
    }

    pub fn set_mode(&self, m: Mode) {
        *self.mode.lock().unwrap() = m;
        self.repaint();
    }

    pub fn aborted(&self) -> bool {
        self.abort.load(Ordering::SeqCst)
    }

    pub fn clear_abort(&self) {
        self.abort.store(false, Ordering::SeqCst);
    }

    pub fn request_abort(&self) {
        if !self.abort.swap(true, Ordering::SeqCst) {
            self.log("■ stop requested (F8)");
        }
    }

    pub fn repaint(&self) {
        if let Some(ctx) = self.egui_ctx.lock().unwrap().as_ref() {
            ctx.request_repaint();
        }
    }

    pub fn log(&self, msg: impl Into<String>) {
        let mut log = self.log.lock().unwrap();
        log.push(msg.into());
        let len = log.len();
        if len > LOG_CAP {
            log.drain(0..len - LOG_CAP);
        }
        drop(log);
        self.repaint();
    }

    // ---- recording ----

    pub fn start_recording(&self) {
        self.buffer.lock().unwrap().clear();
        *self.last_pending_move.lock().unwrap() = None;
        *self.last_kept_move_t.lock().unwrap() = None;
        self.marker_seq.store(1, Ordering::SeqCst);
        self.clear_abort();
        *self.record_t0.lock().unwrap() = Some(Instant::now());
        self.set_mode(Mode::Recording);
        self.log("● recording… (F7/F8 stop, F9 insert marker)");
    }

    pub fn stop_recording(&self) {
        self.flush_pending_move();
        *self.record_t0.lock().unwrap() = None;
        let trim = self.settings.lock().unwrap().trim_leading_idle;
        let (n, dur_ms) = {
            let mut buf = self.buffer.lock().unwrap();
            if trim {
                model::trim_leading_idle(&mut buf, TRIM_LEAD_MS);
            }
            (buf.len(), buf.last().map(|e| e.t_ms).unwrap_or(0))
        };
        self.set_mode(Mode::Idle);
        self.log(format!(
            "■ recording stopped: {n} events, {:.1}s",
            dur_ms as f64 / 1000.0
        ));
    }

    /// Append a live event while recording. Mouse moves are thinned on the fly,
    /// but the position right before a click/wheel is always preserved.
    pub fn record_event(&self, kind: EvKind) {
        let Some(t0) = *self.record_t0.lock().unwrap() else {
            return;
        };
        let t_ms = t0.elapsed().as_millis() as u64;
        let ev = RecordedEvent { t_ms, kind };
        match &ev.kind {
            EvKind::MouseMove { .. } => {
                let (record_moves, gap) = {
                    let s = self.settings.lock().unwrap();
                    (s.record_moves, s.move_min_gap_ms)
                };
                let mut kept = self.last_kept_move_t.lock().unwrap();
                if record_moves && kept.is_none_or(|t| t_ms.saturating_sub(t) >= gap) {
                    *kept = Some(t_ms);
                    drop(kept);
                    *self.last_pending_move.lock().unwrap() = None;
                    self.buffer.lock().unwrap().push(ev);
                } else {
                    drop(kept);
                    *self.last_pending_move.lock().unwrap() = Some(ev);
                }
            }
            EvKind::ButtonPress { .. } | EvKind::ButtonRelease { .. } | EvKind::Wheel { .. } => {
                self.flush_pending_move();
                self.buffer.lock().unwrap().push(ev);
            }
            _ => {
                self.buffer.lock().unwrap().push(ev);
            }
        }
    }

    pub fn insert_marker(&self) {
        let n = self.marker_seq.fetch_add(1, Ordering::SeqCst);
        let name = format!("m{n}");
        self.flush_pending_move();
        self.record_event(EvKind::Marker { name: name.clone() });
        self.log(format!("● marker inserted: {name}"));
    }

    fn flush_pending_move(&self) {
        if let Some(p) = self.last_pending_move.lock().unwrap().take() {
            *self.last_kept_move_t.lock().unwrap() = Some(p.t_ms);
            self.buffer.lock().unwrap().push(p);
        }
    }
}

/// True when running under a Wayland session, where OS-level global input
/// capture/injection is not available to regular applications.
pub fn wayland_session() -> bool {
    cfg!(target_os = "linux")
        && std::env::var("WAYLAND_DISPLAY").is_ok()
        && std::env::var("XDG_SESSION_TYPE")
            .map(|s| s != "x11")
            .unwrap_or(true)
}
