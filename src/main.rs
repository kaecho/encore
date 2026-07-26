#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod i18n;
mod keys;
mod library;
mod listener;
mod model;
mod player;
mod rules;
mod script;
mod shared;
mod ui;

use std::sync::Arc;

use eframe::egui;

use crate::shared::Shared;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("encore {VERSION}");
        return Ok(());
    }
    if args.iter().any(|a| a == "--check") {
        print_check();
        return Ok(());
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("Encore {VERSION} — scriptable macro recorder");
        println!("usage: encore [--version | --check | --help]");
        println!("Run without arguments to open the UI.");
        return Ok(());
    }

    let first_run = library::is_first_run();
    let settings = library::load_settings();
    let shared = Arc::new(Shared::new(settings));
    if first_run {
        match library::install_demos() {
            Ok(n) => shared.log(format!("first run: installed {n} demo macros")),
            Err(e) => shared.log(format!("demo install failed: {e}")),
        }
    }
    *shared.macros.lock().unwrap() = library::load_all();
    listener::spawn(shared.clone());

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 720.0])
            .with_min_inner_size([820.0, 540.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Encore",
        native_options,
        Box::new(move |cc| Box::new(ui::EncoreApp::new(cc, shared))),
    )
}

fn print_check() {
    println!("Encore {VERSION} — self check");
    println!("  os            : {}", std::env::consts::OS);
    #[cfg(target_os = "linux")]
    {
        let session = std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unknown".into());
        println!("  session       : {session}");
        if shared::wayland_session() {
            println!("  ⚠ Wayland session: global input capture/replay requires X11/Xorg.");
            println!("    Log out and pick an \"Xorg\" session on the login screen.");
        }
    }
    println!("  data dir      : {}", library::data_dir().display());
    println!("  macros stored : {}", library::load_all().len());
    println!(
        "  clipboard     : {}",
        if player::clipboard_available() {
            "ok"
        } else {
            "UNAVAILABLE"
        }
    );
    #[cfg(target_os = "macos")]
    println!("  note: grant Accessibility permission (System Settings → Privacy & Security).");
}
