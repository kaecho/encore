use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use rhai::{Array, Dynamic, Engine, EvalAltResult};

use crate::keys;
use crate::model::{self, RecordedEvent};
use crate::player::{self, PlayErr};
use crate::shared::{Mode, Shared};

type SResult<T> = Result<T, Box<EvalAltResult>>;

fn rerr<T>(msg: impl Into<String>) -> SResult<T> {
    Err(msg.into().into())
}

fn map_play<T>(r: Result<T, PlayErr>) -> SResult<T> {
    r.map_err(|e| match e {
        PlayErr::Aborted => "aborted by user (F8)".into(),
        PlayErr::Fail(s) => s.into(),
    })
}

fn resolve_path(sh: &Shared, p: &str) -> PathBuf {
    let wd = sh.settings.lock().unwrap().workdir.clone();
    crate::library::resolve_path(&wd, p)
}

/// Build a scripting engine wired to the input/clipboard/macro machinery.
/// `macros` is a snapshot of the library; the live recording buffer is
/// available under the name "@rec".
pub fn build_engine(sh: Arc<Shared>, macros: HashMap<String, Vec<RecordedEvent>>) -> Engine {
    let macros = Rc::new(macros);
    let positions: Rc<RefCell<HashMap<String, usize>>> = Rc::new(RefCell::new(HashMap::new()));
    let mut engine = Engine::new();

    // Abort long-running scripts (infinite loops included) via F8.
    {
        let sh = sh.clone();
        engine.on_progress(move |_| {
            if sh.aborted() {
                Some(Dynamic::UNIT)
            } else {
                None
            }
        });
    }
    {
        let sh = sh.clone();
        engine.on_print(move |s| sh.log(format!("» {s}")));
    }
    {
        let sh = sh.clone();
        engine.on_debug(move |s, _src, pos| sh.log(format!("» [debug {pos}] {s}")));
    }

    // ---- logging / timing ----
    {
        let sh = sh.clone();
        engine.register_fn("log", move |v: Dynamic| sh.log(format!("» {v}")));
    }
    {
        let sh = sh.clone();
        engine.register_fn("sleep", move |ms: i64| -> SResult<()> {
            map_play(player::abortable_sleep(&sh, ms.max(0) as u64))
        });
    }

    // ---- clipboard ----
    engine.register_fn("set_clipboard", |text: &str| -> SResult<()> {
        player::clip_set(text).map_err(|e| e.into())
    });
    engine.register_fn("get_clipboard", || -> SResult<String> {
        player::clip_get().map_err(|e| e.into())
    });
    {
        let sh = sh.clone();
        engine.register_fn("paste", move || -> SResult<()> {
            map_play(player::press_combo(&sh, &player::paste_keys()))
        });
    }
    {
        let sh = sh.clone();
        engine.register_fn("type_text", move |text: &str| -> SResult<()> {
            map_play(player::type_text(&sh, text))
        });
    }

    // ---- keyboard ----
    {
        let sh = sh.clone();
        engine.register_fn("press", move |combo: &str| -> SResult<()> {
            let ks = keys::parse_combo(combo).map_err(Box::<EvalAltResult>::from)?;
            map_play(player::press_combo(&sh, &ks))
        });
    }
    engine.register_fn("key_down", |name: &str| -> SResult<()> {
        match keys::key_from_name(name) {
            Some(k) => {
                player::key_event(k, true);
                Ok(())
            }
            None => rerr(format!("unknown key {name:?}")),
        }
    });
    engine.register_fn("key_up", |name: &str| -> SResult<()> {
        match keys::key_from_name(name) {
            Some(k) => {
                player::key_event(k, false);
                Ok(())
            }
            None => rerr(format!("unknown key {name:?}")),
        }
    });

    // ---- mouse ----
    engine.register_fn("move_mouse", |x: i64, y: i64| {
        player::mouse_move(x as f64, y as f64);
    });
    {
        let sh = sh.clone();
        engine.register_fn("click", move |x: i64, y: i64| -> SResult<()> {
            map_play(player::click_at(
                &sh,
                x as f64,
                y as f64,
                rdev::Button::Left,
                false,
            ))
        });
    }
    {
        let sh = sh.clone();
        engine.register_fn("click", move |x: i64, y: i64, btn: &str| -> SResult<()> {
            let b = keys::button_from_name(btn)
                .ok_or_else(|| Box::<EvalAltResult>::from(format!("unknown button {btn:?}")))?;
            map_play(player::click_at(&sh, x as f64, y as f64, b, false))
        });
    }
    {
        let sh = sh.clone();
        engine.register_fn("double_click", move |x: i64, y: i64| -> SResult<()> {
            map_play(player::click_at(
                &sh,
                x as f64,
                y as f64,
                rdev::Button::Left,
                true,
            ))
        });
    }
    engine.register_fn("mouse_down", |btn: &str| -> SResult<()> {
        match keys::button_from_name(btn) {
            Some(b) => {
                player::button_event(b, true);
                Ok(())
            }
            None => rerr(format!("unknown button {btn:?}")),
        }
    });
    engine.register_fn("mouse_up", |btn: &str| -> SResult<()> {
        match keys::button_from_name(btn) {
            Some(b) => {
                player::button_event(b, false);
                Ok(())
            }
            None => rerr(format!("unknown button {btn:?}")),
        }
    });
    engine.register_fn("wheel", |dy: i64| player::wheel(0, dy));
    engine.register_fn("wheel", |dx: i64, dy: i64| player::wheel(dx, dy));

    // ---- macro playback ----
    let get_macro = {
        let macros = macros.clone();
        move |name: &str| -> SResult<Vec<RecordedEvent>> {
            macros.get(name).cloned().ok_or_else(|| {
                let known: Vec<&String> = macros.keys().collect();
                format!("unknown macro {name:?} (known: {known:?})").into()
            })
        }
    };
    {
        let sh = sh.clone();
        let get_macro = get_macro.clone();
        engine.register_fn("play", move |name: &str| -> SResult<()> {
            let evs = get_macro(name)?;
            let speed = sh.settings.lock().unwrap().speed;
            map_play(player::run_events(&sh, &evs, speed, None, None))
        });
    }
    {
        let positions = positions.clone();
        engine.register_fn("rewind", move |name: &str| {
            positions.borrow_mut().insert(name.to_string(), 0);
        });
    }
    {
        let sh = sh.clone();
        let get_macro = get_macro.clone();
        let positions = positions.clone();
        engine.register_fn("play_to", move |name: &str, marker: &str| -> SResult<()> {
            let evs = get_macro(name)?;
            let start = *positions.borrow().get(name).unwrap_or(&0);
            if start >= evs.len() {
                return rerr(format!(
                    "macro {name:?} is at its end; call rewind(\"{name}\") first"
                ));
            }
            let end = if marker == "end" {
                evs.len()
            } else {
                match evs[start..].iter().position(
                    |e| matches!(&e.kind, model::EvKind::Marker { name: m } if m == marker),
                ) {
                    Some(off) => start + off + 1, // include the marker itself
                    None => {
                        return rerr(format!(
                            "marker {marker:?} not found after position {start} in macro {name:?}"
                        ))
                    }
                }
            };
            positions.borrow_mut().insert(name.to_string(), end);
            let speed = sh.settings.lock().unwrap().speed;
            map_play(player::run_events(&sh, &evs[start..end], speed, None, None))
        });
    }
    {
        let macros = macros.clone();
        engine.register_fn("macros", move || -> Array {
            let mut names: Vec<&String> = macros.keys().collect();
            names.sort();
            names.iter().map(|n| Dynamic::from(n.to_string())).collect()
        });
    }
    {
        let get_macro = get_macro.clone();
        engine.register_fn("markers", move |name: &str| -> SResult<Array> {
            let evs = get_macro(name)?;
            Ok(model::marker_names(&evs)
                .into_iter()
                .map(Dynamic::from)
                .collect())
        });
    }
    {
        let sh = sh.clone();
        engine.register_fn("set_speed", move |speed: f64| {
            sh.settings.lock().unwrap().speed = (speed as f32).clamp(0.05, 20.0);
        });
    }

    // ---- text helpers ----
    engine.register_fn(
        "regex_replace",
        |text: &str, pattern: &str, rep: &str| -> SResult<String> {
            let re = regex::Regex::new(pattern).map_err(|e| {
                Box::<EvalAltResult>::from(format!("invalid regex {pattern:?}: {e}"))
            })?;
            Ok(re.replace_all(text, rep).into_owned())
        },
    );

    // ---- files & external commands ----
    {
        let sh = sh.clone();
        engine.register_fn("read_lines", move |path: &str| -> SResult<Array> {
            let p = resolve_path(&sh, path);
            match std::fs::read_to_string(&p) {
                Ok(text) => Ok(text
                    .lines()
                    .filter(|l| !l.trim().is_empty())
                    .map(|l| Dynamic::from(l.to_string()))
                    .collect()),
                Err(e) => rerr(format!("read_lines({}): {e}", p.display())),
            }
        });
    }
    {
        let sh = sh.clone();
        engine.register_fn("read_file", move |path: &str| -> SResult<String> {
            let p = resolve_path(&sh, path);
            std::fs::read_to_string(&p)
                .map_err(|e| format!("read_file({}): {e}", p.display()).into())
        });
    }
    {
        let sh = sh.clone();
        engine.register_fn(
            "write_file",
            move |path: &str, content: &str| -> SResult<()> {
                let p = resolve_path(&sh, path);
                if let Some(parent) = p.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                std::fs::write(&p, content)
                    .map_err(|e| format!("write_file({}): {e}", p.display()).into())
            },
        );
    }
    {
        let sh = sh.clone();
        engine.register_fn("run_cmd", move |cmd: &str| -> SResult<String> {
            let output = shell_command(cmd)
                .output()
                .map_err(|e| Box::<EvalAltResult>::from(format!("run_cmd: {e}")))?;
            let stdout = String::from_utf8_lossy(&output.stdout).to_string();
            let stderr = String::from_utf8_lossy(&output.stderr);
            if !stderr.trim().is_empty() {
                sh.log(format!("» run_cmd stderr: {}", stderr.trim()));
            }
            if output.status.success() {
                Ok(stdout)
            } else {
                rerr(format!(
                    "run_cmd exited with {}: {}",
                    output.status,
                    stderr.trim()
                ))
            }
        });
    }

    engine
}

#[cfg(target_os = "windows")]
fn shell_command(cmd: &str) -> std::process::Command {
    let mut c = std::process::Command::new("cmd");
    c.args(["/C", cmd]);
    c
}

#[cfg(not(target_os = "windows"))]
fn shell_command(cmd: &str) -> std::process::Command {
    let mut c = std::process::Command::new("sh");
    c.args(["-c", cmd]);
    c
}

pub fn spawn_script(sh: Arc<Shared>, code: String, macros: HashMap<String, Vec<RecordedEvent>>) {
    std::thread::Builder::new()
        .name("encore-script".into())
        .spawn(move || {
            sh.clear_abort();
            sh.set_mode(Mode::Scripting);
            sh.log("▶ script started (F8 to stop)");
            let engine = build_engine(sh.clone(), macros);
            let res = engine.run(&code);
            let was_aborted = sh.aborted();
            sh.clear_abort();
            *sh.progress.lock().unwrap() = None;
            sh.set_mode(Mode::Idle);
            match res {
                Ok(()) => sh.log("✔ script finished"),
                Err(_) if was_aborted => sh.log("■ script aborted"),
                Err(e) => sh.log(format!("✘ script error: {e}")),
            }
            sh.repaint();
        })
        .expect("failed to spawn script thread");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::EvKind;
    use crate::shared::Settings;

    fn test_engine(macros: HashMap<String, Vec<RecordedEvent>>) -> (Engine, Arc<Shared>) {
        let sh = Arc::new(Shared::new(Settings::default()));
        (build_engine(sh.clone(), macros), sh)
    }

    #[test]
    fn engine_evaluates() {
        let (engine, _sh) = test_engine(HashMap::new());
        let v: i64 = engine.eval("40 + 2").unwrap();
        assert_eq!(v, 42);
    }

    #[test]
    fn unknown_macro_errors() {
        let (engine, _sh) = test_engine(HashMap::new());
        let err = engine.run(r#"play("nope")"#).unwrap_err();
        assert!(err.to_string().contains("unknown macro"));
    }

    #[test]
    fn markers_and_macros_listing() {
        let mut macros = HashMap::new();
        macros.insert(
            "job".to_string(),
            vec![
                RecordedEvent {
                    t_ms: 0,
                    kind: EvKind::Marker { name: "m1".into() },
                },
                RecordedEvent {
                    t_ms: 5,
                    kind: EvKind::Marker { name: "m2".into() },
                },
            ],
        );
        let (engine, _sh) = test_engine(macros);
        let names: Array = engine.eval(r#"markers("job")"#).unwrap();
        let names: Vec<String> = names.into_iter().map(|d| d.to_string()).collect();
        assert_eq!(names, vec!["m1", "m2"]);
        let ms: Array = engine.eval("macros()").unwrap();
        assert_eq!(ms.len(), 1);
    }

    #[test]
    fn play_to_marker_only_runs_markers_headlessly() {
        // Marker-only macros exercise the cursor logic without injecting input.
        let mut macros = HashMap::new();
        macros.insert(
            "seg".to_string(),
            vec![
                RecordedEvent {
                    t_ms: 0,
                    kind: EvKind::Marker { name: "m1".into() },
                },
                RecordedEvent {
                    t_ms: 1,
                    kind: EvKind::Marker { name: "m2".into() },
                },
            ],
        );
        let (engine, _sh) = test_engine(macros);
        engine
            .run(r#"play_to("seg", "m1"); play_to("seg", "end"); rewind("seg"); play_to("seg", "m2");"#)
            .unwrap();
        let err = engine
            .run(r#"rewind("seg"); play_to("seg", "m1"); play_to("seg", "m1");"#)
            .unwrap_err();
        assert!(err.to_string().contains("not found"));
    }

    #[test]
    fn read_lines_skips_blanks() {
        let dir = std::env::temp_dir().join(format!("encore-script-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let file = dir.join("lines.txt");
        std::fs::write(&file, "a\n\n b \n").unwrap();
        let (engine, _sh) = test_engine(HashMap::new());
        let code = format!("read_lines({:?})", file.to_string_lossy());
        let arr: Array = engine.eval(&code).unwrap();
        assert_eq!(arr.len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
