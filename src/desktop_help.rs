//! Short setup steps with separate command, link and shortcut views.
use crate::{
    desktop::UiProbe,
    desktop_style::{self, Palette},
    desktop_support::{copy, help, tr},
    rn_server::ServerConfig,
};
use eframe::egui;

const INSTALL: &str = "npm install @quocandev27/rn_network_debugger";
const LIBRARY: &str = "https://www.npmjs.com/package/@quocandev27/rn_network_debugger";

pub(crate) fn show(ui: &mut egui::Ui, config: &ServerConfig, probe: &mut UiProbe) {
    section(ui, "Install", probe);
    command(ui, "install", INSTALL, "help-copy-install", probe);
    link(
        ui,
        "library",
        "@quocandev27/rn_network_debugger",
        LIBRARY,
        probe,
    );

    section(ui, "Init", probe);
    let frame = panel(ui).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label("index.js");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                copy_button(ui, "help-copy-init", &config.setup_code(), probe);
            });
        });
        egui::CollapsingHeader::new(help(ui.ctx(), "helpInitCode"))
            .id_salt("help-init-code")
            .show(ui, |ui| {
                let mut code = config.setup_code();
                if !config.token.is_empty() {
                    code = code.replace(&config.token, "[PAIRING_TOKEN]");
                }
                ui.add(
                    egui::Label::new(egui::RichText::new(code).monospace())
                        .wrap()
                        .selectable(true),
                );
            });
    });
    probe
        .widgets
        .insert("help-init-block".into(), frame.response.rect);

    section(ui, "Android", probe);
    command(
        ui,
        "adb",
        &format!("adb reverse tcp:{0} tcp:{0}", config.port),
        "help-copy-adb",
        probe,
    );

    section(ui, "Rebuild", probe);
    ui.label("Android");
    command(
        ui,
        "run-android",
        "npx react-native run-android",
        "help-copy-run-android",
        probe,
    );
    ui.label("iOS");
    command(
        ui,
        "run-ios",
        "npx pod-install && npx react-native run-ios",
        "help-copy-run-ios",
        probe,
    );

    section(ui, "View", probe);
    highlight(ui, "tabs", "Network  /  Console", probe);

    section(ui, "Json", probe);
    highlight(
        ui,
        "json-shortcut",
        "Json beautify  ·  ⌘ / Ctrl + Enter",
        probe,
    );

    section(ui, "Mcp", probe);
    let path = help(ui.ctx(), "helpMcpPath");
    highlight(ui, "mcp-path", &path, probe);
}

fn section(ui: &mut egui::Ui, key: &str, probe: &mut UiProbe) {
    ui.add_space(12.);
    let title = help(ui.ctx(), &format!("help{key}Title"));
    let body = help(ui.ctx(), &format!("help{key}Body"));
    ui.label(
        egui::RichText::new(&title)
            .font(desktop_style::semibold(desktop_style::font_size(ui.ctx()))),
    );
    if !body.is_empty() {
        ui.add(
            egui::Label::new(egui::RichText::new(&body).color(Palette::of(ui.ctx()).muted)).wrap(),
        );
    }
    probe.support_text.push_str(&title);
    probe.support_text.push_str(&body);
    ui.add_space(4.);
}

fn panel(ui: &egui::Ui) -> egui::Frame {
    let palette = Palette::of(ui.ctx());
    egui::Frame::NONE
        .fill(if ui.visuals().dark_mode {
            crate::app_colors::SETTINGS_GROUP_DARK
        } else {
            crate::app_colors::SETTINGS_GROUP_LIGHT
        })
        .stroke(egui::Stroke::new(1.0_f32, palette.line))
        .corner_radius(4)
        .inner_margin(8)
}

fn copy_width(ui: &egui::Ui) -> f32 {
    let text = ui.painter().layout_no_wrap(
        tr(ui.ctx(), "Copy"),
        desktop_style::medium(desktop_style::font_size(ui.ctx())),
        Palette::of(ui.ctx()).text,
    );
    (text.size().x + 2. * ui.spacing().button_padding.x).max(44.)
}

fn copy_button(ui: &mut egui::Ui, key: &str, text: &str, probe: &mut UiProbe) {
    let response = ui
        .add_sized(
            egui::vec2(copy_width(ui), ui.spacing().interact_size.y.max(24.)),
            egui::Button::new(tr(ui.ctx(), "Copy")).corner_radius(desktop_style::BUTTON_RADIUS),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    if probe.record(key, response).clicked() {
        copy(ui.ctx(), text.to_owned());
    }
}

pub(crate) fn command(
    ui: &mut egui::Ui,
    key: &str,
    text: &str,
    copy_key: &str,
    probe: &mut UiProbe,
) {
    let frame = panel(ui).show(ui, |ui| {
        ui.horizontal_top(|ui| {
            let width =
                (ui.available_width() - copy_width(ui) - ui.spacing().item_spacing.x).max(24.);
            ui.allocate_ui_with_layout(
                egui::vec2(width, 24.),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    egui::ScrollArea::horizontal()
                        .id_salt(("help-command", key))
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            probe.record(
                                format!("help-command:{key}"),
                                ui.add(
                                    egui::Label::new(egui::RichText::new(text).monospace())
                                        .extend()
                                        .selectable(true),
                                ),
                            );
                        });
                },
            );
            copy_button(ui, copy_key, text, probe);
        });
    });
    probe
        .widgets
        .insert(format!("help-command-block:{key}"), frame.response.rect);
    probe.support_text.push_str(text);
}

fn link(ui: &mut egui::Ui, key: &str, label: &str, url: &str, probe: &mut UiProbe) {
    let frame = panel(ui).show(ui, |ui| {
        ui.horizontal_top(|ui| {
            let width =
                (ui.available_width() - copy_width(ui) - ui.spacing().item_spacing.x).max(24.);
            ui.allocate_ui_with_layout(
                egui::vec2(width, 24.),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    probe.record(
                        format!("help-link:{key}"),
                        ui.add(egui::Hyperlink::from_label_and_url(label, url)),
                    );
                },
            );
            copy_button(ui, &format!("help-copy-{key}-link"), url, probe);
        });
    });
    probe
        .widgets
        .insert(format!("help-link-block:{key}"), frame.response.rect);
}

fn highlight(ui: &mut egui::Ui, key: &str, text: &str, probe: &mut UiProbe) {
    let frame = panel(ui).show(ui, |ui| {
        ui.add(egui::Label::new(egui::RichText::new(text).monospace()).wrap());
    });
    probe
        .widgets
        .insert(format!("help-highlight:{key}"), frame.response.rect);
    probe.support_text.push_str(text);
}
