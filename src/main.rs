use eframe::egui;
use rn_network_viewer::{desktop_host::DesktopApp, settings::AppSettings};
use std::path::PathBuf;

fn settings_path() -> Option<PathBuf> {
    let base = if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|v| PathBuf::from(v).join("Library/Application Support"))
    } else if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|v| PathBuf::from(v).join(".config")))
    }?;
    let directory = base.join("rn-network-viewer");
    if let Err(e) = std::fs::create_dir_all(&directory) {
        eprintln!("Settings directory: {e}");
        return None;
    }
    Some(directory.join("settings.json"))
}
fn native_options() -> eframe::NativeOptions {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icons/AppIcon.png"))
        .expect("bundled AppIcon.png must be a valid PNG");
    eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1360., 860.])
            .with_min_inner_size([480., 360.])
            .with_icon(icon),
        ..Default::default()
    }
}

fn main() -> eframe::Result {
    eframe::run_native(
        "RN Network Viewer",
        native_options(),
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::light());
            let settings = settings_path()
                .and_then(|p| AppSettings::load(p).map_err(|e| eprintln!("{e}")).ok())
                .unwrap_or_default();
            Ok(Box::new(DesktopApp::new(settings)))
        }),
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn startup_uses_the_packaged_app_logo() {
        let options = super::native_options();
        let icon = options
            .viewport
            .icon
            .expect("startup must provide the app logo");
        let logo = image::load_from_memory(include_bytes!("../assets/icons/AppIcon.png"))
            .unwrap()
            .into_rgba8();
        assert_eq!((icon.width, icon.height), logo.dimensions());
        assert_eq!(icon.rgba.as_slice(), logo.as_raw().as_slice());
    }
}
