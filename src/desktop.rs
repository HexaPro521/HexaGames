use eframe::egui;
use hexagames::{gpu, motion, rng::Rng, ui::Games};
use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

pub fn main() -> eframe::Result {
    motion::detect();
    let view = egui::ViewportBuilder::default()
        .with_inner_size([960.0, 760.0])
        .with_min_inner_size([360.0, 420.0])
        .with_title("HexaGames")
        .with_app_id("hexagames")
        .with_icon(hexa_ui::window_icon(&hexa_ui::GAMES))
        .with_fullscreen(false);
    let tries = gpu::attempts();
    // Another graphics system is tried only if the window never came up.
    let started = Rc::new(Cell::new(false));
    let mut result = Ok(());
    for (i, backends) in tries.iter().enumerate() {
        #[allow(unused_mut)]
        let mut options = eframe::NativeOptions { viewport: view.clone(), centered: true, wgpu_options: gpu::config(*backends, i + 1 == tries.len()), ..Default::default() };
        #[cfg(target_os = "macos")]
        {
            use winit::platform::macos::EventLoopBuilderExtMacOS;
            options.event_loop_builder = Some(Box::new(|b| {
                b.with_default_menu(false);
            }));
        }
        let up = started.clone();
        result = eframe::run_native(
            "HexaGames",
            options,
            Box::new(move |cc| {
                up.set(true);
                let file = data_dir().map(|d| d.join("games.json"));
                let saved = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok());
                let write = file.map(|f| Box::new(move |t: &str| write(&f, t)) as Box<dyn Fn(&str)>);
                Ok(Box::new(Games::new(&cc.egui_ctx, saved.as_deref(), write, Rng::from_time())))
            }),
        );
        if result.is_ok() || started.get() {
            break;
        }
    }
    if let Err(e) = &result {
        // Release builds have no console, so say it in a window.
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("HexaGames")
            .set_description(format!("HexaGames cannot draw its window. Updating the graphics driver may help.\n\n{e}"))
            .show();
    }
    result
}

/// Writes a new file first, so that a crash in between loses nothing.
fn write(file: &std::path::Path, text: &str) {
    let new = file.with_extension("new");
    let _ = file.parent().map(std::fs::create_dir_all);
    if std::fs::write(&new, text).is_ok() {
        let _ = std::fs::rename(new, file);
    }
}

/// Folder for scores and saved games.
fn data_dir() -> Option<PathBuf> {
    let var = |n| std::env::var_os(n).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = if cfg!(windows) {
        var("APPDATA")
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|h| h.join("Library/Application Support"))
    } else {
        var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|h| h.join(".config")))
    };
    Some(base?.join("HexaGames"))
}
