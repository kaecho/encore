use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::model::Macro;
use crate::shared::Settings;

pub fn data_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("encore")
}

pub fn macros_dir() -> PathBuf {
    data_dir().join("macros")
}

pub fn scripts_dir() -> PathBuf {
    data_dir().join("scripts")
}

fn settings_path() -> PathBuf {
    data_dir().join("settings.json")
}

pub fn load_settings() -> Settings {
    match std::fs::read_to_string(settings_path()) {
        Ok(s) => serde_json::from_str(&s).unwrap_or_default(),
        Err(_) => {
            // First run: default the UI language from the environment locale.
            let lang = std::env::var("LC_ALL")
                .or_else(|_| std::env::var("LANG"))
                .unwrap_or_default();
            Settings {
                lang_zh: lang.to_ascii_lowercase().starts_with("zh"),
                ..Default::default()
            }
        }
    }
}

pub fn save_settings(s: &Settings) -> Result<(), String> {
    let dir = data_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(s).map_err(|e| e.to_string())?;
    std::fs::write(settings_path(), json).map_err(|e| e.to_string())
}

/// Resolve a possibly-relative path against the configured working dir.
pub fn resolve_path(workdir: &str, p: &str) -> PathBuf {
    let pb = PathBuf::from(p);
    if pb.is_absolute() || workdir.trim().is_empty() {
        pb
    } else {
        PathBuf::from(workdir).join(pb)
    }
}

/// Make a macro name safe to use as a file stem (keeps unicode letters).
pub fn sanitize_name(name: &str) -> String {
    let cleaned: String = name
        .trim()
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                '_'
            } else {
                c
            }
        })
        .collect();
    if cleaned.is_empty() {
        "macro".into()
    } else {
        cleaned
    }
}

pub fn save_macro(m: &Macro) -> Result<PathBuf, String> {
    save_macro_in(&macros_dir(), m)
}

pub fn load_all() -> BTreeMap<String, Macro> {
    load_all_in(&macros_dir())
}

pub fn delete_macro(name: &str) -> Result<(), String> {
    let path = macros_dir().join(format!("{}.json", sanitize_name(name)));
    std::fs::remove_file(path).map_err(|e| e.to_string())
}

fn save_macro_in(dir: &Path, m: &Macro) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("{}.json", sanitize_name(&m.name)));
    let json = serde_json::to_string_pretty(m).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| e.to_string())?;
    Ok(path)
}

fn load_all_in(dir: &Path) -> BTreeMap<String, Macro> {
    let mut out = BTreeMap::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Ok(mut m) = serde_json::from_str::<Macro>(&text) {
                // The file stem is authoritative so renames on disk just work.
                m.name = stem.to_string();
                out.insert(m.name.clone(), m);
            }
        }
    }
    out
}

// ---- built-in demos ----
//
// Keyboard-only recordings generated in code, so they replay correctly on any
// machine (no screen coordinates) and use the platform's copy/paste modifier.

fn demo_mod_key() -> rdev::Key {
    if cfg!(target_os = "macos") {
        rdev::Key::MetaLeft
    } else {
        rdev::Key::ControlLeft
    }
}

struct DemoBuilder {
    events: Vec<crate::model::RecordedEvent>,
    t: u64,
}

impl DemoBuilder {
    fn new() -> Self {
        Self {
            events: Vec::new(),
            t: 300,
        }
    }
    fn push(&mut self, kind: crate::model::EvKind, advance: u64) {
        self.events
            .push(crate::model::RecordedEvent { t_ms: self.t, kind });
        self.t += advance;
    }
    fn down(&mut self, key: rdev::Key) {
        self.push(crate::model::EvKind::KeyPress { key }, 45);
    }
    fn up(&mut self, key: rdev::Key) {
        self.push(crate::model::EvKind::KeyRelease { key }, 75);
    }
    fn tap(&mut self, key: rdev::Key) {
        self.down(key);
        self.up(key);
    }
    fn marker(&mut self, name: &str) {
        self.push(
            crate::model::EvKind::Marker {
                name: name.to_string(),
            },
            300,
        );
    }
    fn build(self, name: &str, notes: &str) -> Macro {
        Macro {
            name: name.into(),
            notes: notes.into(),
            created_unix: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
            app_version: crate::VERSION.into(),
            events: self.events,
        }
    }
}

fn demo_macros() -> Vec<Macro> {
    use rdev::Key;
    let m = demo_mod_key();

    let mut typing = DemoBuilder::new();
    for k in [
        Key::KeyE,
        Key::KeyN,
        Key::KeyC,
        Key::KeyO,
        Key::KeyR,
        Key::KeyE,
    ] {
        typing.tap(k);
    }
    typing.tap(Key::Return);

    let mut copy_paste = DemoBuilder::new();
    copy_paste.down(m);
    copy_paste.tap(Key::KeyC);
    copy_paste.up(m);
    copy_paste.marker("m1");
    copy_paste.down(m);
    copy_paste.tap(Key::KeyV);
    copy_paste.up(m);

    let mut dup_line = DemoBuilder::new();
    dup_line.tap(Key::Home);
    dup_line.down(Key::ShiftLeft);
    dup_line.tap(Key::End);
    dup_line.up(Key::ShiftLeft);
    dup_line.down(m);
    dup_line.tap(Key::KeyC);
    dup_line.up(m);
    dup_line.marker("m1");
    dup_line.tap(Key::End);
    dup_line.tap(Key::Return);
    dup_line.down(m);
    dup_line.tap(Key::KeyV);
    dup_line.up(m);

    vec![
        typing.build(
            "demo-typing",
            "Types 'encore' and presses Enter. Keyboard-only, replays on any machine. \
             输入 encore 并回车；纯键盘演示，任何机器都能直接回放。",
        ),
        copy_paste.build(
            "demo-copy-paste",
            "Select some text first, then play: copies it (marker m1), pastes it back. \
             Add an 'After copy -> Transform clipboard' rule to see live rewriting. \
             先选中一段文本再回放：复制→(m1)→粘贴回去；配合『复制之后→变换剪贴板』规则可看到文本被改写。",
        ),
        dup_line.build(
            "demo-duplicate-line",
            "Duplicates the current line below the cursor (select-line, copy, marker m1, paste). \
             With a transform rule the duplicate comes out rewritten. \
             把光标所在行复制到下一行；配合变换规则，复制出来的行是改写过的。",
        ),
    ]
}

/// Write the built-in demo macros into the library. Returns how many were written.
pub fn install_demos() -> Result<usize, String> {
    let demos = demo_macros();
    for m in &demos {
        save_macro(m)?;
    }
    Ok(demos.len())
}

/// True on the very first launch (no data dir yet) — used to auto-install demos.
pub fn is_first_run() -> bool {
    !data_dir().exists()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{EvKind, RecordedEvent};

    #[test]
    fn sanitize() {
        assert_eq!(sanitize_name("  填表/测试* "), "填表_测试_");
        assert_eq!(sanitize_name(""), "macro");
        assert_eq!(sanitize_name("a:b"), "a_b");
    }

    #[test]
    fn save_load_roundtrip() {
        let dir = std::env::temp_dir().join(format!("encore-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let m = Macro {
            name: "测试宏".into(),
            notes: String::new(),
            created_unix: 1,
            app_version: "0.1.0".into(),
            events: vec![RecordedEvent {
                t_ms: 5,
                kind: EvKind::Marker { name: "m1".into() },
            }],
        };
        let path = save_macro_in(&dir, &m).unwrap();
        assert!(path.exists());
        let all = load_all_in(&dir);
        assert_eq!(all.len(), 1);
        assert_eq!(all["测试宏"].events, m.events);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
