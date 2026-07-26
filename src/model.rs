use serde::{Deserialize, Serialize};

/// A single recorded input event. `t_ms` is milliseconds since recording start.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RecordedEvent {
    pub t_ms: u64,
    #[serde(flatten)]
    pub kind: EvKind,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EvKind {
    KeyPress {
        key: rdev::Key,
    },
    KeyRelease {
        key: rdev::Key,
    },
    ButtonPress {
        button: rdev::Button,
    },
    ButtonRelease {
        button: rdev::Button,
    },
    MouseMove {
        x: f64,
        y: f64,
    },
    Wheel {
        dx: i64,
        dy: i64,
    },
    /// A named position in the recording; scripts can play up to a marker
    /// (`play_to`) and take over in between. Inserted with F9 while recording.
    Marker {
        name: String,
    },
}

impl EvKind {
    pub fn is_move(&self) -> bool {
        matches!(self, EvKind::MouseMove { .. })
    }

    /// Marker events are control-flow only and have no OS-level counterpart.
    pub fn to_simulatable(&self) -> Option<rdev::EventType> {
        Some(match self {
            EvKind::KeyPress { key } => rdev::EventType::KeyPress(*key),
            EvKind::KeyRelease { key } => rdev::EventType::KeyRelease(*key),
            EvKind::ButtonPress { button } => rdev::EventType::ButtonPress(*button),
            EvKind::ButtonRelease { button } => rdev::EventType::ButtonRelease(*button),
            EvKind::MouseMove { x, y } => rdev::EventType::MouseMove { x: *x, y: *y },
            EvKind::Wheel { dx, dy } => rdev::EventType::Wheel {
                delta_x: *dx,
                delta_y: *dy,
            },
            EvKind::Marker { .. } => return None,
        })
    }

    pub fn label(&self) -> String {
        match self {
            EvKind::KeyPress { key } => format!("key↓  {key:?}"),
            EvKind::KeyRelease { key } => format!("key↑  {key:?}"),
            EvKind::ButtonPress { button } => format!("mouse↓  {button:?}"),
            EvKind::ButtonRelease { button } => format!("mouse↑  {button:?}"),
            EvKind::MouseMove { x, y } => format!("move  ({x:.0}, {y:.0})"),
            EvKind::Wheel { dx, dy } => format!("wheel  ({dx}, {dy})"),
            EvKind::Marker { name } => format!("● marker  {name}"),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Macro {
    pub name: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub created_unix: u64,
    #[serde(default)]
    pub app_version: String,
    pub events: Vec<RecordedEvent>,
}

impl Macro {
    pub fn duration_ms(&self) -> u64 {
        self.events.last().map(|e| e.t_ms).unwrap_or(0)
    }
}

pub fn marker_names(events: &[RecordedEvent]) -> Vec<String> {
    events
        .iter()
        .filter_map(|e| match &e.kind {
            EvKind::Marker { name } => Some(name.clone()),
            _ => None,
        })
        .collect()
}

/// Thin out mouse-move floods: keep at most one move per `min_gap_ms`, but
/// always keep the latest pending move right before a non-move event (so
/// clicks land on the exact recorded position) and the final move of the
/// stream.
pub fn compress_moves(events: &[RecordedEvent], min_gap_ms: u64) -> Vec<RecordedEvent> {
    let mut out: Vec<RecordedEvent> = Vec::with_capacity(events.len());
    let mut pending: Option<RecordedEvent> = None;
    let mut last_kept_move_t: Option<u64> = None;
    for ev in events {
        if ev.kind.is_move() {
            match last_kept_move_t {
                Some(t) if ev.t_ms.saturating_sub(t) < min_gap_ms => pending = Some(ev.clone()),
                _ => {
                    last_kept_move_t = Some(ev.t_ms);
                    pending = None;
                    out.push(ev.clone());
                }
            }
        } else {
            if let Some(p) = pending.take() {
                last_kept_move_t = Some(p.t_ms);
                out.push(p);
            }
            out.push(ev.clone());
        }
    }
    if let Some(p) = pending {
        out.push(p);
    }
    out
}

/// Shift timestamps so the first event happens `lead_ms` after playback start.
pub fn trim_leading_idle(events: &mut [RecordedEvent], lead_ms: u64) {
    if let Some(first) = events.first().map(|e| e.t_ms) {
        let shift = first.saturating_sub(lead_ms);
        for e in events.iter_mut() {
            e.t_ms = e.t_ms.saturating_sub(shift);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mv(t: u64, x: f64) -> RecordedEvent {
        RecordedEvent {
            t_ms: t,
            kind: EvKind::MouseMove { x, y: 0.0 },
        }
    }

    #[test]
    fn serde_roundtrip() {
        let evs = vec![
            RecordedEvent {
                t_ms: 0,
                kind: EvKind::KeyPress {
                    key: rdev::Key::KeyA,
                },
            },
            RecordedEvent {
                t_ms: 10,
                kind: EvKind::ButtonPress {
                    button: rdev::Button::Left,
                },
            },
            mv(20, 5.0),
            RecordedEvent {
                t_ms: 30,
                kind: EvKind::Wheel { dx: 0, dy: -1 },
            },
            RecordedEvent {
                t_ms: 40,
                kind: EvKind::Marker { name: "m1".into() },
            },
        ];
        let m = Macro {
            name: "t".into(),
            notes: String::new(),
            created_unix: 0,
            app_version: "0".into(),
            events: evs.clone(),
        };
        let json = serde_json::to_string_pretty(&m).unwrap();
        let back: Macro = serde_json::from_str(&json).unwrap();
        assert_eq!(back.events, evs);
        assert_eq!(marker_names(&back.events), vec!["m1".to_string()]);
    }

    #[test]
    fn compress_keeps_pre_click_position() {
        let click = RecordedEvent {
            t_ms: 110,
            kind: EvKind::ButtonPress {
                button: rdev::Button::Left,
            },
        };
        let evs = vec![
            mv(0, 0.0),
            mv(5, 1.0),
            mv(10, 2.0),
            mv(100, 3.0),
            click.clone(),
        ];
        let out = compress_moves(&evs, 50);
        // move@0 kept, moves@5/10 thinned, move@100 kept (gap ok), click kept
        assert_eq!(out.len(), 3);
        assert_eq!(out[0], mv(0, 0.0));
        assert_eq!(out[1], mv(100, 3.0));
        assert_eq!(out[2], click);
    }

    #[test]
    fn compress_flushes_pending_before_event_and_at_end() {
        let key = RecordedEvent {
            t_ms: 12,
            kind: EvKind::KeyPress {
                key: rdev::Key::KeyB,
            },
        };
        let evs = vec![mv(0, 0.0), mv(5, 1.0), key.clone(), mv(6, 2.0), mv(8, 3.0)];
        let out = compress_moves(&evs, 50);
        // pending move@5 flushed before the key event; trailing pending kept
        assert_eq!(out, vec![mv(0, 0.0), mv(5, 1.0), key, mv(8, 3.0)]);
    }

    #[test]
    fn trim_leading() {
        let mut evs = vec![mv(500, 0.0), mv(700, 1.0)];
        trim_leading_idle(&mut evs, 200);
        assert_eq!(evs[0].t_ms, 200);
        assert_eq!(evs[1].t_ms, 400);

        let mut short = vec![mv(50, 0.0)];
        trim_leading_idle(&mut short, 200);
        assert_eq!(short[0].t_ms, 50);
    }
}
