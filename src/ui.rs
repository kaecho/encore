use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use eframe::egui::{self, Color32, RichText};

use crate::i18n::{self, Tr};
use crate::library;
use crate::model::{self, EvKind, Macro};
use crate::player::{self, PlayJob};
use crate::rules::{self, Action, Rule, TextOp, Trigger};
use crate::script;
use crate::shared::{self, Mode, Shared};

const EXAMPLES_RAW: [&str; 4] = [
    include_str!("../examples/01_batch_paste.rhai"),
    include_str!("../examples/02_markers.rhai"),
    include_str!("../examples/03_no_recording.rhai"),
    include_str!("../examples/04_csv_form.rhai"),
];

const ACCENT: Color32 = Color32::from_rgb(255, 170, 60);

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Events,
    Automation,
    Script,
    Help,
}

pub struct EncoreApp {
    sh: Arc<Shared>,
    font_ok: bool,
    tab: Tab,
    save_name: String,
    selected_macro: Option<String>,
    script_text: String,
    script_path: String,
    selection: HashSet<usize>,
    rename_target: Option<usize>,
    rename_text: String,
    confirm_clear: bool,
    confirm_delete: Option<String>,
    applied_dark: Option<bool>,
}

impl EncoreApp {
    pub fn new(cc: &eframe::CreationContext<'_>, sh: Arc<Shared>) -> Self {
        let font_ok = install_cjk_fonts(&cc.egui_ctx);
        *sh.egui_ctx.lock().unwrap() = Some(cc.egui_ctx.clone());
        if !font_ok {
            sh.log("no CJK font found on this system — UI falls back to English");
        }
        let (script_path, script_text) = {
            let s = sh.settings.lock().unwrap();
            let path = if s.last_script_path.trim().is_empty() {
                library::scripts_dir()
                    .join("my_script.rhai")
                    .to_string_lossy()
                    .into_owned()
            } else {
                s.last_script_path.clone()
            };
            let text =
                std::fs::read_to_string(&path).unwrap_or_else(|_| EXAMPLES_RAW[0].to_string());
            (path, text)
        };
        sh.log(format!(
            "Encore {} ready — data dir: {}",
            crate::VERSION,
            library::data_dir().display()
        ));
        Self {
            sh,
            font_ok,
            tab: Tab::Events,
            save_name: String::new(),
            selected_macro: None,
            script_text,
            script_path,
            selection: HashSet::new(),
            rename_target: None,
            rename_text: String::new(),
            confirm_clear: false,
            confirm_delete: None,
            applied_dark: None,
        }
    }

    fn tick_countdown(&self) {
        if self.sh.mode() != Mode::RecordCountdown {
            return;
        }
        if self.sh.aborted() {
            self.sh.clear_abort();
            *self.sh.countdown_until.lock().unwrap() = None;
            self.sh.set_mode(Mode::Idle);
            self.sh.log("■ record countdown cancelled");
            return;
        }
        let due = self
            .sh
            .countdown_until
            .lock()
            .unwrap()
            .map(|u| Instant::now() >= u)
            .unwrap_or(true);
        if due {
            *self.sh.countdown_until.lock().unwrap() = None;
            self.sh.start_recording();
        }
    }

    fn start_record_clicked(&self) {
        let cd = self.sh.settings.lock().unwrap().countdown_secs;
        if cd == 0 {
            self.sh.start_recording();
        } else {
            self.sh.clear_abort();
            *self.sh.countdown_until.lock().unwrap() =
                Some(Instant::now() + Duration::from_secs(cd as u64));
            self.sh.set_mode(Mode::RecordCountdown);
        }
    }

    fn snapshot_macros(&self) -> HashMap<String, Vec<model::RecordedEvent>> {
        let mut macros: HashMap<String, Vec<model::RecordedEvent>> = HashMap::new();
        for (name, m) in self.sh.macros.lock().unwrap().iter() {
            macros.insert(name.clone(), m.events.clone());
        }
        macros.insert("@rec".into(), self.sh.buffer.lock().unwrap().clone());
        macros
    }

    fn play_clicked(&self, tr: &Tr) {
        let events = self.sh.buffer.lock().unwrap().clone();
        if events.is_empty() {
            return;
        }
        let s = self.sh.settings.lock().unwrap().clone();
        let rules_active: Vec<Rule> = s.rules.iter().filter(|r| r.enabled).cloned().collect();
        let uses_data = s.feed_enabled || rules_active.iter().any(|r| r.action.needs_data());

        let mut data_lines: Vec<String> = Vec::new();
        if uses_data {
            if s.feed_path.trim().is_empty() {
                self.sh.log(format!("✘ {}", tr.data_needed_err));
                return;
            }
            let path = library::resolve_path(&s.workdir, &s.feed_path);
            match std::fs::read_to_string(&path) {
                Ok(text) => {
                    data_lines = text
                        .lines()
                        .filter(|l| !l.trim().is_empty())
                        .map(|l| l.to_string())
                        .collect();
                    if data_lines.is_empty() {
                        self.sh
                            .log(format!("✘ data file has no lines: {}", path.display()));
                        return;
                    }
                    self.sh.log(format!(
                        "data: {} line(s) from {}",
                        data_lines.len(),
                        path.display()
                    ));
                }
                Err(e) => {
                    self.sh
                        .log(format!("✘ {} ({}): {e}", tr.feed_path_hint, path.display()));
                    return;
                }
            }
        }

        let uses_script = rules_active
            .iter()
            .any(|r| matches!(r.action, Action::ScriptFn { .. }));
        let (script_text, macros) = if uses_script {
            (Some(self.script_text.clone()), self.snapshot_macros())
        } else {
            (None, HashMap::new())
        };

        player::spawn_play(
            self.sh.clone(),
            PlayJob {
                events,
                speed: s.speed,
                loops: s.loops,
                loop_delay_ms: s.loop_delay_ms,
                countdown_secs: s.countdown_secs,
                feed_clipboard: s.feed_enabled,
                cap_loops_to_data: uses_data && s.feed_stop_at_end,
                rules: rules_active,
                data_lines,
                script_text,
                macros,
            },
        );
    }

    fn run_script_clicked(&self) {
        let macros = self.snapshot_macros();
        {
            let mut s = self.sh.settings.lock().unwrap();
            s.last_script_path = self.script_path.clone();
            let _ = library::save_settings(&s);
        }
        script::spawn_script(self.sh.clone(), self.script_text.clone(), macros);
    }

    fn refresh_library(&mut self) {
        *self.sh.macros.lock().unwrap() = library::load_all();
        let names: Vec<String> = self.sh.macros.lock().unwrap().keys().cloned().collect();
        if let Some(sel) = &self.selected_macro {
            if !names.contains(sel) {
                self.selected_macro = None;
            }
        }
    }

    // ---- panels ----

    fn top_panel(&mut self, ctx: &egui::Context, tr: &Tr) {
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.add_space(4.0);

            // Banners for broken environments.
            if let Some(err) = self.sh.listener_error.lock().unwrap().clone() {
                ui.colored_label(Color32::LIGHT_RED, format!("⚠ {}{err}", tr.listener_err));
                ui.colored_label(Color32::LIGHT_RED, tr.listener_hint);
                ui.separator();
            } else if shared::wayland_session() {
                ui.colored_label(Color32::YELLOW, format!("⚠ {}", tr.wayland_warn));
                ui.separator();
            }

            let mode = self.sh.mode();

            // Status line.
            ui.horizontal(|ui| {
                let remaining = self
                    .sh
                    .countdown_until
                    .lock()
                    .unwrap()
                    .map(|u| u.saturating_duration_since(Instant::now()).as_secs_f32());
                let (color, text) = match mode {
                    Mode::Idle => (Color32::GRAY, tr.st_idle.to_string()),
                    Mode::RecordCountdown => (
                        Color32::YELLOW,
                        format!("{} {:.0}s…", tr.st_rec_cd, remaining.unwrap_or(0.0).ceil()),
                    ),
                    Mode::Recording => {
                        let (n, dur) = {
                            let b = self.sh.buffer.lock().unwrap();
                            (b.len(), b.last().map(|e| e.t_ms).unwrap_or(0))
                        };
                        (
                            Color32::LIGHT_RED,
                            format!(
                                "{} — {n} {}, {:.1}s",
                                tr.st_rec,
                                tr.events_suffix,
                                dur as f64 / 1000.0
                            ),
                        )
                    }
                    Mode::PlayCountdown => (
                        Color32::YELLOW,
                        format!("{} {:.0}s…", tr.st_play_cd, remaining.unwrap_or(0.0).ceil()),
                    ),
                    Mode::Playing => {
                        let p = *self.sh.progress.lock().unwrap();
                        match p {
                            Some(p) => (
                                Color32::LIGHT_GREEN,
                                format!(
                                    "{} — loop {}/{} · event {}/{}",
                                    tr.st_play, p.loop_idx, p.loops, p.ev_idx, p.ev_total
                                ),
                            ),
                            None => (Color32::LIGHT_GREEN, tr.st_play.to_string()),
                        }
                    }
                    Mode::Scripting => (Color32::LIGHT_BLUE, tr.st_script.to_string()),
                };
                ui.label(RichText::new("●").color(color).size(16.0));
                ui.label(RichText::new(text).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("Encore {}", crate::VERSION))
                            .weak()
                            .small(),
                    );
                    let mut s = self.sh.settings.lock().unwrap();
                    let label = if s.theme_dark {
                        tr.theme_light
                    } else {
                        tr.theme_dark
                    };
                    if ui.small_button(label).clicked() {
                        s.theme_dark = !s.theme_dark;
                    }
                });
            });

            ui.add_space(2.0);

            // Transport controls.
            ui.horizontal(|ui| {
                match mode {
                    Mode::Recording => {
                        if ui
                            .button(RichText::new(tr.stop_record).color(Color32::LIGHT_RED))
                            .clicked()
                        {
                            self.sh.stop_recording();
                        }
                    }
                    _ => {
                        if ui
                            .add_enabled(
                                mode == Mode::Idle,
                                egui::Button::new(
                                    RichText::new(tr.record).color(Color32::LIGHT_RED),
                                ),
                            )
                            .clicked()
                        {
                            self.start_record_clicked();
                        }
                    }
                }
                let buffer_empty = self.sh.buffer.lock().unwrap().is_empty();
                if ui
                    .add_enabled(
                        mode == Mode::Idle && !buffer_empty,
                        egui::Button::new(tr.play),
                    )
                    .clicked()
                {
                    self.play_clicked(tr);
                }
                if ui
                    .add_enabled(mode.is_busy(), egui::Button::new(tr.stop))
                    .clicked()
                {
                    if self.sh.mode() == Mode::Recording {
                        self.sh.stop_recording();
                    } else {
                        self.sh.request_abort();
                    }
                }

                ui.separator();

                let mut s = self.sh.settings.lock().unwrap();
                ui.label(tr.speed);
                ui.add(
                    egui::Slider::new(&mut s.speed, 0.25..=8.0)
                        .logarithmic(true)
                        .fixed_decimals(2),
                );
                ui.label(tr.loops);
                ui.add(egui::DragValue::new(&mut s.loops).clamp_range(1..=1_000_000));
                ui.label(tr.loop_delay);
                ui.add(egui::DragValue::new(&mut s.loop_delay_ms).clamp_range(0..=600_000));
                ui.label(tr.countdown);
                ui.add(egui::DragValue::new(&mut s.countdown_secs).clamp_range(0..=30));
            });

            // Clipboard feed for zero-code batch jobs.
            ui.horizontal(|ui| {
                let mut s = self.sh.settings.lock().unwrap();
                ui.checkbox(&mut s.feed_enabled, tr.feed);
                let width = (ui.available_width() - 160.0).max(120.0);
                ui.add_enabled(
                    s.feed_enabled,
                    egui::TextEdit::singleline(&mut s.feed_path)
                        .hint_text(tr.feed_path_hint)
                        .desired_width(width),
                );
                ui.add_enabled_ui(s.feed_enabled, |ui| {
                    ui.checkbox(&mut s.feed_stop_at_end, tr.feed_stop);
                });
            });
            ui.add_space(4.0);
        });
    }

    fn library_panel(&mut self, ctx: &egui::Context, tr: &Tr) {
        egui::SidePanel::left("library")
            .resizable(true)
            .default_width(260.0)
            .show(ctx, |ui| {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.heading(tr.library);
                    if ui.small_button(tr.refresh).clicked() {
                        self.refresh_library();
                    }
                    if ui.small_button(tr.install_demos).clicked() {
                        match library::install_demos() {
                            Ok(n) => self.sh.log(format!("installed {n} demo macros")),
                            Err(e) => self.sh.log(format!("✘ demo install: {e}")),
                        }
                        self.refresh_library();
                    }
                });
                ui.separator();

                let items: Vec<(String, usize, u64, String)> = self
                    .sh
                    .macros
                    .lock()
                    .unwrap()
                    .iter()
                    .map(|(n, m)| (n.clone(), m.events.len(), m.duration_ms(), m.notes.clone()))
                    .collect();

                egui::ScrollArea::vertical()
                    .id_source("macro_list")
                    .max_height(ui.available_height() * 0.45)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        for (name, n_ev, dur, notes) in &items {
                            let selected = self.selected_macro.as_deref() == Some(name.as_str());
                            let label = format!(
                                "{name}  ({n_ev} {}, {:.1}s)",
                                tr.events_suffix,
                                *dur as f64 / 1000.0
                            );
                            let mut resp = ui.selectable_label(selected, label);
                            if !notes.trim().is_empty() {
                                resp = resp.on_hover_text(notes);
                            }
                            if resp.clicked() {
                                self.selected_macro = Some(name.clone());
                                self.confirm_delete = None;
                            }
                        }
                    });

                let idle = self.sh.mode() == Mode::Idle;
                ui.horizontal(|ui| {
                    let has_sel = self.selected_macro.is_some();
                    if ui
                        .add_enabled(has_sel && idle, egui::Button::new(tr.load))
                        .clicked()
                    {
                        if let Some(name) = self.selected_macro.clone() {
                            let events = self
                                .sh
                                .macros
                                .lock()
                                .unwrap()
                                .get(&name)
                                .map(|m| m.events.clone());
                            if let Some(events) = events {
                                let n = events.len();
                                *self.sh.buffer.lock().unwrap() = events;
                                self.selection.clear();
                                self.rename_target = None;
                                self.save_name = name.clone();
                                self.sh
                                    .log(format!("loaded '{name}' → buffer ({n} events)"));
                            }
                        }
                    }
                    if ui
                        .add_enabled(has_sel && idle, egui::Button::new(tr.delete))
                        .clicked()
                    {
                        self.confirm_delete = self.selected_macro.clone();
                    }
                });

                if let Some(name) = self.confirm_delete.clone() {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("{} {name}", tr.confirm)).color(ACCENT));
                        if ui.small_button(tr.confirm).clicked() {
                            match library::delete_macro(&name) {
                                Ok(()) => self.sh.log(format!("deleted macro '{name}'")),
                                Err(e) => self.sh.log(format!("✘ delete: {e}")),
                            }
                            self.confirm_delete = None;
                            self.refresh_library();
                        }
                        if ui.small_button(tr.cancel).clicked() {
                            self.confirm_delete = None;
                        }
                    });
                }

                ui.separator();
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.save_name)
                            .hint_text(tr.save_name_hint)
                            .desired_width(150.0),
                    );
                    let buffer_empty = self.sh.buffer.lock().unwrap().is_empty();
                    let can_save = idle && !buffer_empty && !self.save_name.trim().is_empty();
                    if ui
                        .add_enabled(can_save, egui::Button::new(tr.save))
                        .clicked()
                    {
                        let name = library::sanitize_name(&self.save_name);
                        let m = Macro {
                            name: name.clone(),
                            notes: String::new(),
                            created_unix: SystemTime::now()
                                .duration_since(UNIX_EPOCH)
                                .map(|d| d.as_secs())
                                .unwrap_or(0),
                            app_version: crate::VERSION.into(),
                            events: self.sh.buffer.lock().unwrap().clone(),
                        };
                        match library::save_macro(&m) {
                            Ok(path) => {
                                self.sh.log(format!("✔ saved: {}", path.display()));
                                self.selected_macro = Some(name);
                                self.refresh_library();
                            }
                            Err(e) => self.sh.log(format!("✘ save: {e}")),
                        }
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(tr.macros_dir_label).small().weak());
                    ui.label(
                        RichText::new(library::macros_dir().to_string_lossy())
                            .small()
                            .weak(),
                    );
                });

                ui.separator();
                egui::CollapsingHeader::new(tr.settings)
                    .default_open(false)
                    .show(ui, |ui| {
                        let mut s = self.sh.settings.lock().unwrap();
                        ui.checkbox(&mut s.record_moves, tr.record_moves);
                        ui.horizontal(|ui| {
                            ui.label(tr.move_gap);
                            ui.add(
                                egui::DragValue::new(&mut s.move_min_gap_ms).clamp_range(1..=200),
                            );
                        });
                        ui.checkbox(&mut s.trim_leading_idle, tr.trim_lead);
                        ui.horizontal(|ui| {
                            ui.label(tr.language);
                            let lang_label = if s.lang_zh { "中文" } else { "English" };
                            egui::ComboBox::from_id_source("lang")
                                .selected_text(lang_label)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut s.lang_zh, false, "English");
                                    ui.selectable_value(&mut s.lang_zh, true, "中文");
                                });
                        });
                        if s.lang_zh && !self.font_ok {
                            ui.colored_label(Color32::YELLOW, "no CJK font found → English");
                        }
                        ui.label(tr.workdir);
                        ui.add(
                            egui::TextEdit::singleline(&mut s.workdir)
                                .hint_text(tr.workdir_hint)
                                .desired_width(f32::INFINITY),
                        );
                    });

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.add_space(4.0);
                    ui.label(RichText::new(tr.subtitle).italics().weak().small());
                });
            });
    }

    fn log_panel(&mut self, ctx: &egui::Context, tr: &Tr) {
        egui::TopBottomPanel::bottom("log")
            .resizable(true)
            .default_height(150.0)
            .show(ctx, |ui| {
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tr.log_title).strong());
                    if ui.small_button(tr.clear).clicked() {
                        self.sh.log.lock().unwrap().clear();
                    }
                });
                egui::ScrollArea::vertical()
                    .id_source("log_scroll")
                    .stick_to_bottom(true)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for line in self.sh.log.lock().unwrap().iter() {
                            ui.label(RichText::new(line).monospace().size(12.0));
                        }
                    });
            });
    }

    fn events_tab(&mut self, ui: &mut egui::Ui, tr: &Tr) {
        let idle = self.sh.mode() == Mode::Idle;
        let (len, dur) = {
            let b = self.sh.buffer.lock().unwrap();
            (b.len(), b.last().map(|e| e.t_ms).unwrap_or(0))
        };

        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "{}: {len} {}, {:.1}s",
                    tr.buffer_label,
                    tr.events_suffix,
                    dur as f64 / 1000.0
                ))
                .strong(),
            );
            ui.separator();
            ui.add_enabled_ui(idle && len > 0, |ui| {
                if ui.small_button(tr.sel_all).clicked() {
                    self.selection = (0..len).collect();
                }
                if ui.small_button(tr.sel_none).clicked() {
                    self.selection.clear();
                }
                if ui
                    .add_enabled(
                        !self.selection.is_empty(),
                        egui::Button::new(tr.del_sel).small(),
                    )
                    .clicked()
                {
                    let mut idx: Vec<usize> = self.selection.drain().collect();
                    idx.sort_unstable_by(|a, b| b.cmp(a));
                    let mut buf = self.sh.buffer.lock().unwrap();
                    for i in idx {
                        if i < buf.len() {
                            buf.remove(i);
                        }
                    }
                    drop(buf);
                    self.rename_target = None;
                    self.sh.log("selected events deleted");
                }
                if ui.small_button(tr.compress).clicked() {
                    let gap = self.sh.settings.lock().unwrap().move_min_gap_ms.max(10);
                    let mut buf = self.sh.buffer.lock().unwrap();
                    let before = buf.len();
                    *buf = model::compress_moves(&buf, gap);
                    let after = buf.len();
                    drop(buf);
                    self.selection.clear();
                    self.rename_target = None;
                    self.sh.log(format!("compressed: {before} → {after}"));
                }
                if ui.small_button(tr.clear_buf).clicked() {
                    self.confirm_clear = true;
                }
                if self.confirm_clear {
                    ui.label(RichText::new(tr.confirm).color(ACCENT));
                    if ui.small_button(tr.confirm).clicked() {
                        self.sh.buffer.lock().unwrap().clear();
                        self.selection.clear();
                        self.rename_target = None;
                        self.confirm_clear = false;
                        self.sh.log("buffer cleared");
                    }
                    if ui.small_button(tr.cancel).clicked() {
                        self.confirm_clear = false;
                    }
                }
            });
        });

        // Rename a single selected marker so scripts can use meaningful names.
        if idle && self.selection.len() == 1 {
            let i = *self.selection.iter().next().unwrap();
            let current = {
                let buf = self.sh.buffer.lock().unwrap();
                match buf.get(i).map(|e| &e.kind) {
                    Some(EvKind::Marker { name }) => Some(name.clone()),
                    _ => None,
                }
            };
            if let Some(current) = current {
                if self.rename_target != Some(i) {
                    self.rename_target = Some(i);
                    self.rename_text = current;
                }
                ui.horizontal(|ui| {
                    ui.label(tr.rename_marker);
                    ui.add(egui::TextEdit::singleline(&mut self.rename_text).desired_width(140.0));
                    if ui.small_button(tr.apply).clicked() && !self.rename_text.trim().is_empty() {
                        let new = self.rename_text.trim().to_string();
                        if let Some(ev) = self.sh.buffer.lock().unwrap().get_mut(i) {
                            ev.kind = EvKind::Marker { name: new.clone() };
                        }
                        self.sh.log(format!("marker renamed → {new}"));
                    }
                });
            } else {
                self.rename_target = None;
            }
        } else {
            self.rename_target = None;
        }

        ui.separator();

        if len == 0 {
            ui.add_space(40.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(tr.empty_hint).weak().size(15.0));
            });
            return;
        }

        egui::ScrollArea::vertical()
            .id_source("events_scroll")
            .auto_shrink([false, false])
            .show_rows(ui, 20.0, len, |ui, range| {
                let sh = self.sh.clone();
                let buf = sh.buffer.lock().unwrap();
                for i in range {
                    let Some(ev) = buf.get(i) else { break };
                    ui.horizontal(|ui| {
                        let mut sel = self.selection.contains(&i);
                        if ui.checkbox(&mut sel, "").changed() {
                            if sel {
                                self.selection.insert(i);
                            } else {
                                self.selection.remove(&i);
                            }
                        }
                        ui.label(
                            RichText::new(format!("{i:>5}  {:>9.3}s", ev.t_ms as f64 / 1000.0))
                                .monospace()
                                .weak(),
                        );
                        match &ev.kind {
                            EvKind::Marker { name } => {
                                ui.label(
                                    RichText::new(format!("● marker  {name}"))
                                        .monospace()
                                        .color(ACCENT),
                                );
                            }
                            k => {
                                ui.label(RichText::new(k.label()).monospace());
                            }
                        }
                    });
                }
            });
    }

    fn script_tab(&mut self, ui: &mut egui::Ui, tr: &Tr) {
        let mode = self.sh.mode();
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.script_path)
                    .hint_text(tr.script_path_hint)
                    .desired_width(320.0),
            );
            if ui.button(tr.load_file).clicked() {
                let wd = self.sh.settings.lock().unwrap().workdir.clone();
                let path = library::resolve_path(&wd, &self.script_path);
                match std::fs::read_to_string(&path) {
                    Ok(text) => {
                        self.script_text = text;
                        self.sh.log(format!("script loaded: {}", path.display()));
                    }
                    Err(e) => self
                        .sh
                        .log(format!("✘ load script ({}): {e}", path.display())),
                }
            }
            if ui.button(tr.save_file).clicked() {
                let wd = self.sh.settings.lock().unwrap().workdir.clone();
                let path = library::resolve_path(&wd, &self.script_path);
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                match std::fs::write(&path, &self.script_text) {
                    Ok(()) => {
                        let mut s = self.sh.settings.lock().unwrap();
                        s.last_script_path = self.script_path.clone();
                        let _ = library::save_settings(&s);
                        drop(s);
                        self.sh.log(format!("✔ script saved: {}", path.display()));
                    }
                    Err(e) => self
                        .sh
                        .log(format!("✘ save script ({}): {e}", path.display())),
                }
            }
            egui::ComboBox::from_id_source("examples")
                .selected_text(tr.examples)
                .show_ui(ui, |ui| {
                    let names = [tr.ex_batch, tr.ex_markers, tr.ex_pure, tr.ex_csv];
                    for (i, name) in names.iter().enumerate() {
                        if ui.selectable_label(false, *name).clicked() {
                            self.script_text = EXAMPLES_RAW[i].to_string();
                        }
                    }
                });
            ui.separator();
            if ui
                .add_enabled(
                    mode == Mode::Idle && !self.script_text.trim().is_empty(),
                    egui::Button::new(RichText::new(tr.run_script).color(Color32::LIGHT_GREEN)),
                )
                .clicked()
            {
                self.run_script_clicked();
            }
            if ui
                .add_enabled(mode == Mode::Scripting, egui::Button::new(tr.stop))
                .clicked()
            {
                self.sh.request_abort();
            }
        });
        ui.separator();
        egui::ScrollArea::vertical()
            .id_source("script_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut self.script_text)
                        .code_editor()
                        .desired_width(f32::INFINITY)
                        .desired_rows(30),
                );
            });
    }

    fn automation_tab(&mut self, ui: &mut egui::Ui, tr: &Tr) {
        ui.label(RichText::new(tr.rules_hint).weak());
        ui.horizontal(|ui| {
            if ui.button(tr.add_rule).clicked() {
                self.sh.settings.lock().unwrap().rules.push(Rule {
                    enabled: true,
                    trigger: rules::default_trigger(2), // after copy
                    action: rules::default_action(0),   // transform clipboard
                });
            }
            if ui.button(tr.sample_rules).clicked() {
                let mut s = self.sh.settings.lock().unwrap();
                s.rules.push(Rule {
                    enabled: false,
                    trigger: Trigger::AfterCopy,
                    action: Action::TransformClipboard {
                        ops: vec![TextOp::Uppercase],
                    },
                });
                s.rules.push(Rule {
                    enabled: false,
                    trigger: Trigger::Marker { name: "m1".into() },
                    action: Action::TypeDataColumn {
                        sep: ",".into(),
                        index: 0,
                    },
                });
                s.rules.push(Rule {
                    enabled: false,
                    trigger: Trigger::LoopStart,
                    action: Action::SetClipboardLine,
                });
            }
            let markers = model::marker_names(&self.sh.buffer.lock().unwrap());
            if !markers.is_empty() {
                ui.label(
                    RichText::new(format!("{} {}", tr.avail_markers, markers.join(", ")))
                        .weak()
                        .small(),
                );
            }
        });
        ui.separator();

        let trig_labels = |tr: &Tr, i: usize| -> &'static str {
            match i {
                1 => tr.trig_marker,
                2 => tr.trig_after_copy,
                3 => tr.trig_before_paste,
                _ => tr.trig_loop_start,
            }
        };
        let act_labels = |tr: &Tr, i: usize| -> &'static str {
            match i {
                1 => tr.act_clip_line,
                2 => tr.act_clip_text,
                3 => tr.act_type_text,
                4 => tr.act_type_col,
                5 => tr.act_wait,
                6 => tr.act_script_fn,
                _ => tr.act_transform,
            }
        };
        let op_labels = |tr: &Tr, i: usize| -> &'static str {
            match i {
                1 => tr.op_regex,
                2 => tr.op_prefix,
                3 => tr.op_suffix,
                4 => tr.op_trim,
                5 => tr.op_upper,
                6 => tr.op_lower,
                _ => tr.op_replace,
            }
        };

        egui::ScrollArea::vertical()
            .id_source("rules_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let mut s = self.sh.settings.lock().unwrap();
                if s.rules.is_empty() {
                    ui.add_space(30.0);
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new(tr.no_rules_yet).weak());
                    });
                    return;
                }
                let n = s.rules.len();
                let mut to_delete: Option<usize> = None;
                let mut to_swap: Option<(usize, usize)> = None;
                for i in 0..n {
                    ui.push_id(i, |ui| {
                        egui::Frame::group(ui.style()).show(ui, |ui| {
                            let rule = &mut s.rules[i];
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut rule.enabled, "");
                                ui.label(RichText::new(format!("#{}", i + 1)).strong());
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.small_button("✕").clicked() {
                                            to_delete = Some(i);
                                        }
                                        if ui.small_button("⬇").clicked() && i + 1 < n {
                                            to_swap = Some((i, i + 1));
                                        }
                                        if ui.small_button("⬆").clicked() && i > 0 {
                                            to_swap = Some((i - 1, i));
                                        }
                                    },
                                );
                            });
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(tr.rule_when).strong());
                                let mut ti = rules::trigger_index(&rule.trigger);
                                if egui::ComboBox::from_id_source("trig")
                                    .selected_text(trig_labels(tr, ti))
                                    .show_index(ui, &mut ti, 4, |k| trig_labels(tr, k).to_string())
                                    .changed()
                                {
                                    rule.trigger = rules::default_trigger(ti);
                                }
                                if let Trigger::Marker { name } = &mut rule.trigger {
                                    ui.add(
                                        egui::TextEdit::singleline(name)
                                            .hint_text(tr.marker_name_hint)
                                            .desired_width(160.0),
                                    );
                                }
                            });
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(tr.rule_do).strong());
                                let mut ai = rules::action_index(&rule.action);
                                if egui::ComboBox::from_id_source("act")
                                    .selected_text(act_labels(tr, ai))
                                    .show_index(ui, &mut ai, 7, |k| act_labels(tr, k).to_string())
                                    .changed()
                                {
                                    rule.action = rules::default_action(ai);
                                }
                                match &mut rule.action {
                                    Action::SetClipboardLine => {
                                        ui.label(RichText::new(tr.uses_data_note).weak().small());
                                    }
                                    Action::SetClipboardText { text }
                                    | Action::TypeText { text } => {
                                        ui.add(
                                            egui::TextEdit::singleline(text)
                                                .hint_text(tr.text_hint)
                                                .desired_width(260.0),
                                        );
                                    }
                                    Action::TypeDataColumn { sep, index } => {
                                        ui.label(tr.sep_label);
                                        ui.add(egui::TextEdit::singleline(sep).desired_width(36.0));
                                        ui.label(tr.col_label);
                                        ui.add(egui::DragValue::new(index).clamp_range(0..=99));
                                        ui.label(RichText::new(tr.uses_data_note).weak().small());
                                    }
                                    Action::Wait { ms } => {
                                        ui.add(egui::DragValue::new(ms).clamp_range(0..=600_000));
                                        ui.label(tr.ms_label);
                                    }
                                    Action::ScriptFn { name } => {
                                        ui.add(
                                            egui::TextEdit::singleline(name).desired_width(140.0),
                                        );
                                        ui.label(RichText::new(tr.fn_hint).weak().small());
                                    }
                                    Action::TransformClipboard { .. } => {}
                                }
                            });
                            if let Action::TransformClipboard { ops } = &mut rule.action {
                                let mut op_delete: Option<usize> = None;
                                for (j, op) in ops.iter_mut().enumerate() {
                                    ui.push_id(j, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.add_space(24.0);
                                            ui.label(RichText::new(format!("{}.", j + 1)).weak());
                                            let mut oi = rules::op_index(op);
                                            if egui::ComboBox::from_id_source("op")
                                                .selected_text(op_labels(tr, oi))
                                                .show_index(ui, &mut oi, 7, |k| {
                                                    op_labels(tr, k).to_string()
                                                })
                                                .changed()
                                            {
                                                *op = rules::default_op(oi);
                                            }
                                            match op {
                                                TextOp::Replace { from, to } => {
                                                    ui.add(
                                                        egui::TextEdit::singleline(from)
                                                            .hint_text(tr.from_hint)
                                                            .desired_width(140.0),
                                                    );
                                                    ui.label("→");
                                                    ui.add(
                                                        egui::TextEdit::singleline(to)
                                                            .hint_text(tr.to_hint)
                                                            .desired_width(140.0),
                                                    );
                                                }
                                                TextOp::RegexReplace { pattern, to } => {
                                                    ui.add(
                                                        egui::TextEdit::singleline(pattern)
                                                            .hint_text(tr.pattern_hint)
                                                            .desired_width(140.0),
                                                    );
                                                    ui.label("→");
                                                    ui.add(
                                                        egui::TextEdit::singleline(to)
                                                            .hint_text(tr.to_hint)
                                                            .desired_width(140.0),
                                                    );
                                                }
                                                TextOp::Prefix { text }
                                                | TextOp::Suffix { text } => {
                                                    ui.add(
                                                        egui::TextEdit::singleline(text)
                                                            .hint_text(tr.text_hint)
                                                            .desired_width(180.0),
                                                    );
                                                }
                                                TextOp::Trim
                                                | TextOp::Uppercase
                                                | TextOp::Lowercase => {}
                                            }
                                            if ui.small_button("✕").clicked() {
                                                op_delete = Some(j);
                                            }
                                        });
                                    });
                                }
                                if let Some(j) = op_delete {
                                    ops.remove(j);
                                }
                                ui.horizontal(|ui| {
                                    ui.add_space(24.0);
                                    if ui.small_button(tr.add_op).clicked() {
                                        ops.push(rules::default_op(0));
                                    }
                                });
                            }
                        });
                    });
                    ui.add_space(4.0);
                }
                if let Some((a, b)) = to_swap {
                    s.rules.swap(a, b);
                }
                if let Some(i) = to_delete {
                    s.rules.remove(i);
                }
            });
    }
}

impl eframe::App for EncoreApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.tick_countdown();

        let settings_before = self.sh.settings.lock().unwrap().clone();
        let zh = settings_before.lang_zh && self.font_ok;
        let tr = i18n::tr(zh);

        let dark = settings_before.theme_dark;
        if self.applied_dark != Some(dark) {
            ctx.set_visuals(if dark {
                egui::Visuals::dark()
            } else {
                egui::Visuals::light()
            });
            self.applied_dark = Some(dark);
        }

        self.top_panel(ctx, tr);
        self.library_panel(ctx, tr);
        self.log_panel(ctx, tr);
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.tab, Tab::Events, tr.tab_events);
                ui.selectable_value(&mut self.tab, Tab::Automation, tr.tab_automation);
                ui.selectable_value(&mut self.tab, Tab::Script, tr.tab_script);
                ui.selectable_value(&mut self.tab, Tab::Help, tr.tab_help);
            });
            ui.separator();
            match self.tab {
                Tab::Events => self.events_tab(ui, tr),
                Tab::Automation => self.automation_tab(ui, tr),
                Tab::Script => self.script_tab(ui, tr),
                Tab::Help => {
                    egui::ScrollArea::vertical()
                        .id_source("help_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.label(tr.help_text);
                        });
                }
            }
        });

        let settings_after = self.sh.settings.lock().unwrap().clone();
        if settings_after != settings_before {
            let _ = library::save_settings(&settings_after);
        }

        let busy = self.sh.mode().is_busy();
        ctx.request_repaint_after(Duration::from_millis(if busy { 100 } else { 400 }));
    }
}

/// Load a system CJK font (if any) so the Chinese UI and Chinese file names
/// render. Falls back silently to egui's bundled fonts.
fn install_cjk_fonts(ctx: &egui::Context) -> bool {
    const CANDIDATES: &[&str] = &[
        // Linux
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-SC-Regular.otf",
        "/usr/share/fonts/wenquanyi/wqy-microhei/wqy-microhei.ttc",
        "/usr/share/fonts/TTF/wqy-microhei.ttc",
        "/usr/share/fonts/wqy-microhei/wqy-microhei.ttc",
        // Windows
        "C:/Windows/Fonts/msyh.ttc",
        "C:/Windows/Fonts/simhei.ttf",
        "C:/Windows/Fonts/simsun.ttc",
        // macOS
        "/System/Library/Fonts/Hiragino Sans GB.ttc",
        "/System/Library/Fonts/PingFang.ttc",
        "/System/Library/Fonts/STHeiti Light.ttc",
    ];
    for path in CANDIDATES {
        if let Ok(bytes) = std::fs::read(path) {
            let mut fonts = egui::FontDefinitions::default();
            fonts
                .font_data
                .insert("cjk".to_owned(), egui::FontData::from_owned(bytes));
            for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                fonts
                    .families
                    .entry(family)
                    .or_default()
                    .push("cjk".to_owned());
            }
            ctx.set_fonts(fonts);
            return true;
        }
    }
    false
}
