use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use rdev::{simulate, Button, EventType, Key};

use crate::model::{EvKind, RecordedEvent};
use crate::shared::{Mode, PlayProgress, Shared};

#[derive(Debug)]
pub enum PlayErr {
    Aborted,
    Fail(String),
}

pub type PResult = Result<(), PlayErr>;

// ---- clipboard ----
//
// One long-lived clipboard handle: on X11 the clipboard contents live with the
// providing app, so dropping the handle would clear what we just set.
static CLIPBOARD: OnceLock<Mutex<Option<arboard::Clipboard>>> = OnceLock::new();

fn clip() -> &'static Mutex<Option<arboard::Clipboard>> {
    CLIPBOARD.get_or_init(|| Mutex::new(arboard::Clipboard::new().ok()))
}

pub fn clip_set(text: &str) -> Result<(), String> {
    match clip().lock().unwrap().as_mut() {
        Some(c) => c.set_text(text.to_string()).map_err(|e| e.to_string()),
        None => Err("clipboard unavailable".into()),
    }
}

pub fn clip_get() -> Result<String, String> {
    match clip().lock().unwrap().as_mut() {
        Some(c) => c.get_text().map_err(|e| e.to_string()),
        None => Err("clipboard unavailable".into()),
    }
}

pub fn clipboard_available() -> bool {
    clip().lock().unwrap().is_some()
}

// ---- primitives ----

pub fn abortable_sleep(sh: &Shared, ms: u64) -> PResult {
    let end = Instant::now() + Duration::from_millis(ms);
    loop {
        if sh.aborted() {
            return Err(PlayErr::Aborted);
        }
        let now = Instant::now();
        if now >= end {
            return Ok(());
        }
        std::thread::sleep((end - now).min(Duration::from_millis(25)));
    }
}

fn sim(et: &EventType) -> bool {
    let ok = simulate(et).is_ok();
    // Small pause so the OS delivers events in order.
    std::thread::sleep(Duration::from_millis(1));
    ok
}

pub fn press_combo(sh: &Shared, keys: &[Key]) -> PResult {
    for k in keys {
        if sh.aborted() {
            return Err(PlayErr::Aborted);
        }
        sim(&EventType::KeyPress(*k));
        std::thread::sleep(Duration::from_millis(8));
    }
    for k in keys.iter().rev() {
        sim(&EventType::KeyRelease(*k));
        std::thread::sleep(Duration::from_millis(8));
    }
    Ok(())
}

pub fn paste_keys() -> Vec<Key> {
    if cfg!(target_os = "macos") {
        vec![Key::MetaLeft, Key::KeyV]
    } else {
        vec![Key::ControlLeft, Key::KeyV]
    }
}

/// Type arbitrary text (incl. CJK) by placing it in the clipboard and pasting.
/// Robust across layouts and IMEs; note that it overwrites the clipboard.
pub fn type_text(sh: &Shared, text: &str) -> PResult {
    clip_set(text).map_err(PlayErr::Fail)?;
    abortable_sleep(sh, 60)?;
    press_combo(sh, &paste_keys())?;
    abortable_sleep(sh, 60)?;
    Ok(())
}

pub fn mouse_move(x: f64, y: f64) {
    sim(&EventType::MouseMove { x, y });
}

pub fn key_event(key: Key, down: bool) {
    sim(&if down {
        EventType::KeyPress(key)
    } else {
        EventType::KeyRelease(key)
    });
}

pub fn button_event(btn: Button, down: bool) {
    sim(&if down {
        EventType::ButtonPress(btn)
    } else {
        EventType::ButtonRelease(btn)
    });
}

pub fn wheel(dx: i64, dy: i64) {
    sim(&EventType::Wheel {
        delta_x: dx,
        delta_y: dy,
    });
}

pub fn click_at(sh: &Shared, x: f64, y: f64, btn: Button, double: bool) -> PResult {
    mouse_move(x, y);
    abortable_sleep(sh, 30)?;
    button_event(btn, true);
    std::thread::sleep(Duration::from_millis(15));
    button_event(btn, false);
    if double {
        abortable_sleep(sh, 60)?;
        button_event(btn, true);
        std::thread::sleep(Duration::from_millis(15));
        button_event(btn, false);
    }
    Ok(())
}

// ---- event stream playback ----

/// Replay a slice of events, preserving relative timing scaled by `speed`.
/// Used both by direct playback and by scripts (`play` / `play_to`).
pub fn run_events(
    sh: &Shared,
    events: &[RecordedEvent],
    speed: f32,
    progress: Option<(u32, u32)>,
) -> PResult {
    if events.is_empty() {
        return Ok(());
    }
    let speed = speed.clamp(0.05, 20.0) as f64;
    let base_t = events[0].t_ms;
    let start = Instant::now();
    let mut sim_errors = 0usize;
    for (i, ev) in events.iter().enumerate() {
        let rel = ev.t_ms.saturating_sub(base_t);
        let target = start + Duration::from_secs_f64(rel as f64 / 1000.0 / speed);
        loop {
            if sh.aborted() {
                return Err(PlayErr::Aborted);
            }
            let now = Instant::now();
            if now >= target {
                break;
            }
            std::thread::sleep((target - now).min(Duration::from_millis(25)));
        }
        if let Some((li, lt)) = progress {
            *sh.progress.lock().unwrap() = Some(PlayProgress {
                loop_idx: li,
                loops: lt,
                ev_idx: i + 1,
                ev_total: events.len(),
            });
        }
        match &ev.kind {
            EvKind::Marker { .. } => {}
            k => {
                if let Some(et) = k.to_simulatable() {
                    if !sim(&et) {
                        sim_errors += 1;
                    }
                }
            }
        }
    }
    if sim_errors > 0 {
        sh.log(format!("⚠ {sim_errors} event(s) failed to inject"));
    }
    Ok(())
}

// ---- direct playback job (the Play button) ----

pub struct Feed {
    pub lines: Vec<String>,
    pub stop_at_end: bool,
}

pub struct PlayJob {
    pub events: Vec<RecordedEvent>,
    pub speed: f32,
    pub loops: u32,
    pub loop_delay_ms: u64,
    pub countdown_secs: u32,
    pub feed: Option<Feed>,
}

pub fn spawn_play(sh: Arc<Shared>, job: PlayJob) {
    std::thread::Builder::new()
        .name("encore-player".into())
        .spawn(move || {
            sh.clear_abort();
            *sh.countdown_until.lock().unwrap() =
                Some(Instant::now() + Duration::from_secs(job.countdown_secs as u64));
            sh.set_mode(Mode::PlayCountdown);
            let res = play_job(&sh, &job);
            *sh.progress.lock().unwrap() = None;
            sh.clear_abort();
            sh.set_mode(Mode::Idle);
            match res {
                Ok(n) => sh.log(format!("✔ playback finished ({n} loop(s))")),
                Err(PlayErr::Aborted) => sh.log("■ playback aborted"),
                Err(PlayErr::Fail(e)) => sh.log(format!("✘ playback error: {e}")),
            }
            sh.repaint();
        })
        .expect("failed to spawn player thread");
}

fn play_job(sh: &Shared, job: &PlayJob) -> Result<u32, PlayErr> {
    abortable_sleep(sh, job.countdown_secs as u64 * 1000)?;
    *sh.countdown_until.lock().unwrap() = None;
    sh.set_mode(Mode::Playing);

    let mut loops_total = job.loops.max(1);
    if let Some(feed) = &job.feed {
        if feed.stop_at_end {
            loops_total = loops_total.min(feed.lines.len() as u32);
        }
    }
    let mut done = 0;
    for li in 0..loops_total {
        if let Some(feed) = &job.feed {
            let line = &feed.lines[(li as usize) % feed.lines.len().max(1)];
            match clip_set(line) {
                Ok(()) => sh.log(format!(
                    "↻ loop {}/{loops_total}: clipboard ← {}",
                    li + 1,
                    ellipsis(line, 48)
                )),
                Err(e) => sh.log(format!("⚠ clipboard: {e}")),
            }
        }
        run_events(sh, &job.events, job.speed, Some((li + 1, loops_total)))?;
        done += 1;
        if li + 1 < loops_total && job.loop_delay_ms > 0 {
            abortable_sleep(sh, job.loop_delay_ms)?;
        }
    }
    Ok(done)
}

pub fn ellipsis(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let cut: String = s.chars().take(max_chars).collect();
        format!("{cut}…")
    }
}
