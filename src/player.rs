use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use rdev::{simulate, Button, EventType, Key};
use rhai::{Engine, Scope, AST};

use crate::model::{EvKind, RecordedEvent};
use crate::rules::{self, Action, Rule, Trigger};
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

// ---- rule runtime (direct playback only) ----

/// Everything a firing rule may need. Scripts (`play()` from the Script tab)
/// run without a rule runtime.
pub struct RuleRt<'a> {
    pub rules: &'a [Rule],
    pub data_lines: &'a [String],
    pub loop_idx: usize,
    pub script: Option<(&'a Engine, &'a AST)>,
}

pub enum FireKind<'a> {
    LoopStart,
    Marker(&'a str),
    AfterCopy,
    BeforePaste,
}

fn fire_label(k: &FireKind) -> &'static str {
    match k {
        FireKind::LoopStart => "loop start",
        FireKind::Marker(_) => "marker",
        FireKind::AfterCopy => "after copy",
        FireKind::BeforePaste => "before paste",
    }
}

fn action_label(a: &Action) -> &'static str {
    match a {
        Action::SetClipboardLine => "clipboard = data line",
        Action::SetClipboardText { .. } => "clipboard = text",
        Action::TransformClipboard { .. } => "transform clipboard",
        Action::TypeText { .. } => "type text",
        Action::TypeDataColumn { .. } => "type data column",
        Action::Wait { .. } => "wait",
        Action::ScriptFn { .. } => "script function",
    }
}

fn trigger_matches(t: &Trigger, k: &FireKind) -> bool {
    match (t, k) {
        (Trigger::LoopStart, FireKind::LoopStart) => true,
        (Trigger::Marker { name }, FireKind::Marker(m)) => name.is_empty() || name == m,
        (Trigger::AfterCopy, FireKind::AfterCopy) => true,
        (Trigger::BeforePaste, FireKind::BeforePaste) => true,
        _ => false,
    }
}

fn any_match(rules: &[Rule], k: &FireKind) -> bool {
    rules
        .iter()
        .any(|r| r.enabled && trigger_matches(&r.trigger, k))
}

fn current_line<'a>(rt: &'a RuleRt) -> Result<&'a str, PlayErr> {
    if rt.data_lines.is_empty() {
        return Err(PlayErr::Fail(
            "rule needs a data file — set the data file path first".into(),
        ));
    }
    Ok(&rt.data_lines[rt.loop_idx % rt.data_lines.len()])
}

fn run_action(sh: &Shared, action: &Action, rt: &RuleRt) -> PResult {
    match action {
        Action::SetClipboardLine => {
            let line = current_line(rt)?.to_string();
            clip_set(&line).map_err(PlayErr::Fail)?;
            sh.log(format!("  clipboard <- {}", ellipsis(&line, 48)));
        }
        Action::SetClipboardText { text } => {
            clip_set(text).map_err(PlayErr::Fail)?;
        }
        Action::TransformClipboard { ops } => {
            let before = clip_get().map_err(PlayErr::Fail)?;
            let after = rules::apply_ops(&before, ops).map_err(PlayErr::Fail)?;
            clip_set(&after).map_err(PlayErr::Fail)?;
            sh.log(format!(
                "  clipboard: {} -> {}",
                ellipsis(&before, 28),
                ellipsis(&after, 28)
            ));
        }
        Action::TypeText { text } => type_text(sh, text)?,
        Action::TypeDataColumn { sep, index } => {
            let line = current_line(rt)?.to_string();
            let sep = if sep.is_empty() { "," } else { sep.as_str() };
            let col = line.split(sep).nth(*index).map(str::trim).ok_or_else(|| {
                PlayErr::Fail(format!(
                    "data line has no column {index} (sep {sep:?}): {line:?}"
                ))
            })?;
            type_text(sh, col)?;
        }
        Action::Wait { ms } => abortable_sleep(sh, *ms)?,
        Action::ScriptFn { name } => {
            let (engine, ast) = rt
                .script
                .ok_or_else(|| PlayErr::Fail("internal: script runtime missing for rule".into()))?;
            let _: rhai::Dynamic =
                engine
                    .call_fn(&mut Scope::new(), ast, name, ())
                    .map_err(|e| {
                        if sh.aborted() {
                            PlayErr::Aborted
                        } else {
                            PlayErr::Fail(format!("script fn {name:?}: {e}"))
                        }
                    })?;
        }
    }
    Ok(())
}

fn fire_rules(sh: &Shared, rt: &RuleRt, kind: FireKind) -> PResult {
    for rule in rt.rules {
        if rule.enabled && trigger_matches(&rule.trigger, &kind) {
            sh.log(format!(
                "rule: {} -> {}",
                fire_label(&kind),
                action_label(&rule.action)
            ));
            run_action(sh, &rule.action, rt)?;
        }
    }
    Ok(())
}

// ---- event stream playback ----

fn is_ctrl(k: &Key) -> bool {
    matches!(k, Key::ControlLeft | Key::ControlRight)
}

fn is_meta(k: &Key) -> bool {
    matches!(k, Key::MetaLeft | Key::MetaRight)
}

/// Replay a slice of events, preserving relative timing scaled by `speed`.
/// With a rule runtime attached (direct playback), copy/paste chords and
/// markers fire automation rules; the time rules spend is added as `debt`
/// so subsequent events keep their recorded pacing instead of rushing.
pub fn run_events(
    sh: &Shared,
    events: &[RecordedEvent],
    speed: f32,
    progress: Option<(u32, u32)>,
    rt: Option<&RuleRt>,
) -> PResult {
    if events.is_empty() {
        return Ok(());
    }
    let speed = speed.clamp(0.05, 20.0) as f64;
    let base_t = events[0].t_ms;
    let start = Instant::now();
    let mut debt = Duration::ZERO;
    let mut ctrl = false;
    let mut meta = false;
    let mut sim_errors = 0usize;
    for (i, ev) in events.iter().enumerate() {
        let rel = ev.t_ms.saturating_sub(base_t);
        let target = start + debt + Duration::from_secs_f64(rel as f64 / 1000.0 / speed);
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

        // Before-paste rules run before the V of a paste chord is injected.
        if let Some(rt) = rt {
            if let EvKind::KeyPress { key: Key::KeyV } = &ev.kind {
                if (ctrl || meta) && any_match(rt.rules, &FireKind::BeforePaste) {
                    let t0 = Instant::now();
                    fire_rules(sh, rt, FireKind::BeforePaste)?;
                    debt += t0.elapsed();
                }
            }
        }

        match &ev.kind {
            EvKind::Marker { name } => {
                if let Some(rt) = rt {
                    if any_match(rt.rules, &FireKind::Marker(name)) {
                        let t0 = Instant::now();
                        fire_rules(sh, rt, FireKind::Marker(name))?;
                        debt += t0.elapsed();
                    }
                }
            }
            k => {
                if let Some(et) = k.to_simulatable() {
                    if !sim(&et) {
                        sim_errors += 1;
                    }
                }
            }
        }

        // Track modifier state and detect completed copy/cut chords.
        match &ev.kind {
            EvKind::KeyPress { key } => {
                if is_ctrl(key) {
                    ctrl = true;
                } else if is_meta(key) {
                    meta = true;
                }
            }
            EvKind::KeyRelease { key } => {
                if is_ctrl(key) {
                    ctrl = false;
                } else if is_meta(key) {
                    meta = false;
                } else if matches!(key, Key::KeyC | Key::KeyX) && (ctrl || meta) {
                    if let Some(rt) = rt {
                        if any_match(rt.rules, &FireKind::AfterCopy) {
                            let t0 = Instant::now();
                            // Give the target app a moment to publish the clipboard.
                            abortable_sleep(sh, 150)?;
                            fire_rules(sh, rt, FireKind::AfterCopy)?;
                            debt += t0.elapsed();
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if sim_errors > 0 {
        sh.log(format!("warning: {sim_errors} event(s) failed to inject"));
    }
    Ok(())
}

// ---- direct playback job (the Play button) ----

pub struct PlayJob {
    pub events: Vec<RecordedEvent>,
    pub speed: f32,
    pub loops: u32,
    pub loop_delay_ms: u64,
    pub countdown_secs: u32,
    /// Legacy zero-code feed: set the clipboard to the loop's data line.
    pub feed_clipboard: bool,
    pub cap_loops_to_data: bool,
    pub rules: Vec<Rule>,
    pub data_lines: Vec<String>,
    /// Present only when an enabled rule calls a script function.
    pub script_text: Option<String>,
    pub macros: HashMap<String, Vec<RecordedEvent>>,
}

pub fn spawn_play(sh: Arc<Shared>, job: PlayJob) {
    std::thread::Builder::new()
        .name("encore-player".into())
        .spawn(move || {
            sh.clear_abort();
            // Compile the rule script before the countdown so errors surface
            // immediately instead of mid-run.
            let script_rt: Option<(Engine, AST)> = match &job.script_text {
                Some(code) => {
                    let engine = crate::script::build_engine(sh.clone(), job.macros.clone());
                    match engine.compile(code) {
                        Ok(ast) => Some((engine, ast)),
                        Err(e) => {
                            sh.log(format!("script compile error: {e}"));
                            sh.set_mode(Mode::Idle);
                            return;
                        }
                    }
                }
                None => None,
            };
            *sh.countdown_until.lock().unwrap() =
                Some(Instant::now() + Duration::from_secs(job.countdown_secs as u64));
            sh.set_mode(Mode::PlayCountdown);
            let res = play_job(&sh, &job, script_rt.as_ref().map(|(e, a)| (e, a)));
            *sh.progress.lock().unwrap() = None;
            sh.clear_abort();
            sh.set_mode(Mode::Idle);
            match res {
                Ok(n) => sh.log(format!("playback finished ({n} loop(s))")),
                Err(PlayErr::Aborted) => sh.log("playback aborted"),
                Err(PlayErr::Fail(e)) => sh.log(format!("playback error: {e}")),
            }
            sh.repaint();
        })
        .expect("failed to spawn player thread");
}

fn play_job(sh: &Shared, job: &PlayJob, script: Option<(&Engine, &AST)>) -> Result<u32, PlayErr> {
    abortable_sleep(sh, job.countdown_secs as u64 * 1000)?;
    *sh.countdown_until.lock().unwrap() = None;
    sh.set_mode(Mode::Playing);

    let mut loops_total = job.loops.max(1);
    if job.cap_loops_to_data && !job.data_lines.is_empty() {
        loops_total = loops_total.min(job.data_lines.len() as u32);
    }
    let mut done = 0;
    for li in 0..loops_total {
        let rt = RuleRt {
            rules: &job.rules,
            data_lines: &job.data_lines,
            loop_idx: li as usize,
            script,
        };
        if job.feed_clipboard && !job.data_lines.is_empty() {
            let line = &job.data_lines[(li as usize) % job.data_lines.len()];
            match clip_set(line) {
                Ok(()) => sh.log(format!(
                    "loop {}/{loops_total}: clipboard <- {}",
                    li + 1,
                    ellipsis(line, 48)
                )),
                Err(e) => sh.log(format!("warning: clipboard: {e}")),
            }
        }
        fire_rules(sh, &rt, FireKind::LoopStart)?;
        run_events(
            sh,
            &job.events,
            job.speed,
            Some((li + 1, loops_total)),
            Some(&rt),
        )?;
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
