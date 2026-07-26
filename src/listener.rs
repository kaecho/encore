use std::sync::Arc;

use rdev::{Event, EventType, Key};

use crate::model::EvKind;
use crate::shared::{Mode, Shared};

pub const HK_RECORD: Key = Key::F7;
pub const HK_STOP: Key = Key::F8;
pub const HK_MARKER: Key = Key::F9;
pub const HK_PICK: Key = Key::F10;

/// Start the single global input listener. It routes hotkeys in every mode and
/// appends events to the buffer while recording. The listener runs for the
/// whole app lifetime; on failure (e.g. missing macOS accessibility
/// permission, Wayland) the error is surfaced in the UI.
pub fn spawn(shared: Arc<Shared>) {
    std::thread::Builder::new()
        .name("encore-listener".into())
        .spawn(move || {
            let cb = shared.clone();
            if let Err(e) = rdev::listen(move |ev| on_event(&cb, ev)) {
                *shared.listener_error.lock().unwrap() = Some(format!("{e:?}"));
                shared.log("✘ global input listener failed to start — see banner");
                shared.repaint();
            }
        })
        .expect("failed to spawn listener thread");
}

fn on_event(sh: &Shared, ev: Event) {
    // Track the pointer in every mode for the F10 position picker.
    if let EventType::MouseMove { x, y } = ev.event_type {
        *sh.last_mouse.lock().unwrap() = (x, y);
    }
    // Hotkeys are handled everywhere and never recorded.
    match ev.event_type {
        EventType::KeyPress(k) if k == HK_RECORD => {
            match sh.mode() {
                Mode::Idle => sh.start_recording(),
                Mode::Recording => sh.stop_recording(),
                _ => {}
            }
            return;
        }
        EventType::KeyPress(k) if k == HK_STOP => {
            match sh.mode() {
                Mode::Recording => sh.stop_recording(),
                Mode::Playing | Mode::Scripting | Mode::PlayCountdown | Mode::RecordCountdown => {
                    sh.request_abort()
                }
                Mode::Idle => {}
            }
            return;
        }
        EventType::KeyPress(k) if k == HK_MARKER => {
            if sh.mode() == Mode::Recording {
                sh.insert_marker();
            }
            return;
        }
        // F10 while idle: capture the pointer position for scripts/rules.
        EventType::KeyPress(k) if k == HK_PICK && sh.mode() == Mode::Idle => {
            let (x, y) = *sh.last_mouse.lock().unwrap();
            let coords = format!("{}, {}", x.round() as i64, y.round() as i64);
            match crate::player::clip_set(&coords) {
                Ok(()) => sh.log(format!("position picked: ({coords}) -> clipboard")),
                Err(e) => sh.log(format!("position picked: ({coords}) (clipboard: {e})")),
            }
            return;
        }
        EventType::KeyRelease(k) if k == HK_RECORD || k == HK_STOP || k == HK_MARKER => return,
        _ => {}
    }

    if sh.mode() == Mode::Recording {
        let kind = match ev.event_type {
            EventType::KeyPress(key) => EvKind::KeyPress { key },
            EventType::KeyRelease(key) => EvKind::KeyRelease { key },
            EventType::ButtonPress(button) => EvKind::ButtonPress { button },
            EventType::ButtonRelease(button) => EvKind::ButtonRelease { button },
            EventType::MouseMove { x, y } => EvKind::MouseMove { x, y },
            EventType::Wheel { delta_x, delta_y } => EvKind::Wheel {
                dx: delta_x,
                dy: delta_y,
            },
        };
        sh.record_event(kind);
    }
}
