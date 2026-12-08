use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, Rect};
use rn_network_viewer::{
    capture::CaptureStore,
    desktop::{DesktopUi, ShellStatus},
    desktop_support::{DISCUSSION_URL, NoticeKind},
};
struct Harness {
    ctx: egui::Context,
    ui: DesktopUi,
    store: CaptureStore,
    status: ShellStatus,
    time: f64,
    size: egui::Vec2,
    actions: Vec<rn_network_viewer::desktop::Action>,
}
impl Harness {
    fn new() -> Self {
        let mut h = Self {
            ctx: Default::default(),
            ui: Default::default(),
            store: Default::default(),
            status: Default::default(),
            time: 0.,
            size: egui::vec2(1200., 800.),
            actions: vec![],
        };
        h.frame(vec![]);
        h.frame(vec![]);
        h
    }
    fn frame(&mut self, events: Vec<Event>) -> egui::FullOutput {
        self.ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
                time: Some(self.time),
                events,
                ..Default::default()
            },
            |ctx| {
                self.actions
                    .extend(self.ui.show(ctx, &self.store, &self.status));
            },
        )
    }
    fn select_bool(&mut self, key: &str, value: bool) {
        self.click(key);
        self.click(&format!("{key}:{}", if value { "on" } else { "off" }));
    }
    fn click(&mut self, key: &str) -> egui::FullOutput {
        if self.ui.support.settings_open && !key.starts_with("settings-menu:") {
            let page = if key.starts_with("mcp-") || key == "settings-mcp" {
                Some("mcp")
            } else if key == "check-app-updates" || key == "settings-updates" {
                Some("about")
            } else if key.starts_with("security-") {
                Some("security")
            } else if key == "theme" || key == "language" || key == "font-size" {
                Some("interface")
            } else {
                None
            };
            if let Some(page) = page
                && !self.ui.probe.widgets.contains_key(key)
            {
                self.click(&format!("settings-menu:{page}"));
            }
        }

        for _ in 0..4 {
            self.frame(vec![]);
        }
        if key.starts_with("font-size:") {
            for _ in 0..20 {
                let pane = self.ui.probe.widgets["font-size-popup"];
                let target = self.ui.probe.widgets[key];
                if pane.shrink(7.).contains_rect(target) {
                    break;
                }
                self.frame(vec![
                    Event::PointerMoved(pane.center()),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: egui::vec2(
                            0.,
                            (pane.center().y - target.center().y).clamp(-350., 350.),
                        ),
                        modifiers: Modifiers::NONE,
                    },
                ]);
                for _ in 0..8 {
                    self.time += 0.03;
                    self.frame(vec![]);
                }
            }
        }
        if (self.ui.support.settings_open
            && (["mcp-port", "language", "theme", "auto-detect"].contains(&key)
                || (key.starts_with("security-") && !key.contains(':'))))
            || (self.ui.probe.widgets.contains_key("sdk-setup-scroll")
                && [
                    "copy-sdk-setup",
                    "copy-adb-reverse",
                    "sdk-redact",
                    "server-token",
                ]
                .contains(&key))
        {
            for _ in 0..12 {
                let pane = self.ui.probe.widgets[if self.ui.support.settings_open {
                    "settings-scroll"
                } else {
                    "sdk-setup-scroll"
                }];
                let target = self.ui.probe.widgets[key];
                if pane.contains_rect(target) {
                    break;
                }
                self.frame(vec![
                    Event::PointerMoved(pane.center()),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: egui::vec2(
                            0.,
                            (pane.center().y - target.center().y).clamp(-350., 350.),
                        ),
                        modifiers: Modifiers::NONE,
                    },
                ]);
                for _ in 0..6 {
                    self.time += 0.02;
                    self.frame(vec![]);
                }
            }
        }
        if self.ui.support.help_open
            && (key.starts_with("help-copy-") || key.starts_with("help-link:"))
        {
            for _ in 0..20 {
                let pane = self.ui.probe.widgets["help-scroll"];
                let target = self.ui.probe.widgets[key];
                if pane.contains_rect(target) {
                    break;
                }
                self.frame(vec![
                    Event::PointerMoved(pane.center()),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: egui::vec2(
                            0.,
                            (pane.center().y - target.center().y).clamp(-350., 350.),
                        ),
                        modifiers: Modifiers::NONE,
                    },
                ]);
                for _ in 0..8 {
                    self.time += 0.03;
                    self.frame(vec![]);
                }
            }
        }
        let pos = self
            .ui
            .probe
            .widgets
            .get(key)
            .unwrap_or_else(|| panic!("missing {key}: {:?}", self.ui.probe.widgets.keys()))
            .center();
        self.frame(vec![Event::PointerMoved(pos)]);
        self.frame(vec![Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }]);
        let o = self.frame(vec![Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }]);
        self.frame(vec![]);
        o
    }
}
#[test]
fn help_keeps_discussion_link_without_copy_action() {
    let mut h = Harness::new();
    h.click("help");
    assert!(h.ui.probe.widgets.contains_key("help-scroll"));
    assert!(!h.ui.probe.widgets.contains_key("vm-uri"));
    let o = h.click("discussion");
    assert!(
        o.platform_output
            .commands
            .iter()
            .any(|c| matches!(c,egui::OutputCommand::OpenUrl(u) if u.url==DISCUSSION_URL))
    );
    assert!(!h.ui.probe.widgets.contains_key("discussion-copy"));
    assert!(
        !o.platform_output
            .commands
            .iter()
            .any(|command| matches!(command, egui::OutputCommand::CopyText(_)))
    );
    h.click("help-close");
    assert!(!h.ui.support.help_open, "help did not close");
    assert!(!h.ui.probe.widgets.contains_key("vm-uri"));
}
#[test]
fn settings_dropdown_inputs_theme_locale_and_discovery() {
    let mut h = Harness::new();
    assert!(!h.ctx.style().visuals.dark_mode);
    h.click("settings");
    h.click("language");
    h.click("language:vi");
    assert_eq!(h.ui.settings.values().language_code, "vi");
    h.click("theme");
    h.click("theme:dark");
    h.frame(vec![]);
    assert!(h.ctx.style().visuals.dark_mode);
    assert!(h.ui.probe.support_text.contains("Cài đặt"));
    assert!(!h.ui.probe.widgets.contains_key("auto-detect"));
    assert!(!h.ui.settings.values().auto_detect_vm_service);
    h.click("theme");
    h.click("theme:light");
    h.click("language");
    h.click("language:en");
    h.frame(vec![]);
    assert!(!h.ctx.style().visuals.dark_mode);
    assert!(h.ui.probe.support_text.contains("Setting"));
}
#[test]
fn toast_variants_position_rows_and_exact_mounted_deadlines() {
    let mut h = Harness::new();
    for kind in [
        NoticeKind::Info,
        NoticeKind::Success,
        NoticeKind::Warning,
        NoticeKind::Error,
    ] {
        let r = h.ui.notifications.show(kind, "details".into(), false);
        h.frame(vec![]);
        h.frame(vec![]);
        let expected_color = match kind {
            NoticeKind::Info => rn_network_viewer::app_colors::NOTICE_LIGHT[0],
            NoticeKind::Success => rn_network_viewer::app_colors::NOTICE_LIGHT[1],
            NoticeKind::Warning => rn_network_viewer::app_colors::NOTICE_LIGHT[2],
            NoticeKind::Error => rn_network_viewer::app_colors::NOTICE_LIGHT[3],
        };
        assert_eq!(h.ui.probe.notification_color, expected_color);
        let p = &h.ui.probe.widgets;
        let rect = p["notification"];
        assert!((rect.left() - 20.).abs() < 1.);
        assert!(
            (rect.bottom() - 780.).abs() < 1.,
            "notice rect {rect:?} at {:?}",
            kind
        );
        assert!(p["notification-title"].top() < p["notification-description"].top());
        assert!(p["notification-description"].top() < p["notification-confirm"].top());
        h.time += 2.999;
        h.frame(vec![]);
        assert_eq!(r.result(), None);
        h.time += 0.001;
        h.frame(vec![]);
        if matches!(kind, NoticeKind::Info | NoticeKind::Success) {
            assert_eq!(r.result(), Some(false));
        } else {
            assert_eq!(r.result(), None);
            h.click("notification-confirm");
            assert_eq!(r.result(), Some(true));
        }
    }
}
#[test]
fn confirmation_replace_and_dispose_cancel_pending_deadlines() {
    let mut h = Harness::new();
    let old =
        h.ui.notifications
            .show(NoticeKind::Info, "old".into(), false);
    h.frame(vec![]);
    h.time = 2.;
    let r =
        h.ui.notifications
            .show(NoticeKind::Success, "confirm".into(), true);
    assert_eq!(old.result(), Some(false));
    h.frame(vec![]);
    h.time = 10.;
    h.frame(vec![]);
    assert_eq!(r.result(), None);
    h.click("notification-cancel");
    assert_eq!(r.result(), Some(false));
    let r =
        h.ui.notifications
            .show(NoticeKind::Info, "dispose".into(), false);
    h.frame(vec![]);
    drop(h);
    assert_eq!(r.result(), Some(false));
}
#[test]
fn narrow_support_dialogs_and_toast_scroll_with_both_locales_themes() {
    for lang in ["vi", "en"] {
        for dark in [false, true] {
            let mut h = Harness::new();
            h.ui.settings.set_language(lang).unwrap();
            h.ui.settings
                .set_theme_mode(if dark {
                    rn_network_viewer::settings::ThemeMode::Dark
                } else {
                    rn_network_viewer::settings::ThemeMode::Light
                })
                .unwrap();
            h.click("help");
            h.size = egui::vec2(360., 300.);
            h.frame(vec![]);
            h.frame(vec![]);
            let r = h.ui.probe.widgets["help-scroll"];
            assert!(r.width() <= 340.);
            assert!(r.height() < 260.);
            let before = h.ui.probe.support_scroll;
            h.frame(vec![
                Event::PointerMoved(r.center()),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0., -500.),
                    modifiers: Modifiers::NONE,
                },
            ]);
            for _ in 0..10 {
                h.time += 0.02;
                h.frame(vec![]);
            }
            assert!(h.ui.probe.support_scroll > before);
            h.click("help-close");
            let receipt =
                h.ui.notifications
                    .show(NoticeKind::Warning, "long description ".repeat(200), true);
            h.frame(vec![]);
            h.frame(vec![]);
            assert!(h.ui.probe.widgets["notification"].width() <= 320.);
            assert_eq!(receipt.result(), None);
        }
    }
}
#[test]
fn custom_delay_disable_zero_negative_and_nonmodal_interaction() {
    let mut h = Harness::new();
    assert!(
        h.ui.notifications
            .show_with_options(NoticeKind::Info, "invalid".into(), true, Some(true), -1)
            .is_err()
    );
    let r =
        h.ui.notifications
            .show_with_options(NoticeKind::Info, "immediate".into(), false, Some(true), 0)
            .unwrap();
    h.frame(vec![]);
    assert_eq!(r.result(), Some(false));
    let r =
        h.ui.notifications
            .show_with_options(NoticeKind::Success, "manual".into(), false, Some(false), 1)
            .unwrap();
    h.frame(vec![]);
    h.time = 10.;
    h.frame(vec![]);
    assert_eq!(r.result(), None);
    h.click("settings");
    assert!(h.ui.probe.widgets.contains_key("language"));
    h.click("settings-close");
    h.click("notification-confirm");
    assert_eq!(r.result(), Some(true));
    let r =
        h.ui.notifications
            .show_with_options(
                NoticeKind::Warning,
                "timed confirmation".into(),
                true,
                Some(true),
                1500,
            )
            .unwrap();
    h.time = 100.;
    h.frame(vec![]);
    h.time = 101.499;
    h.frame(vec![]);
    assert_eq!(r.result(), None);
    h.time = 101.5;
    h.frame(vec![]);
    assert_eq!(r.result(), Some(false));
}
#[test]
fn ui_settings_persist_reload_preserving_layout_and_manual_validation() {
    use rn_network_viewer::settings::AppSettings;
    let path = std::env::temp_dir().join(format!("f17-settings-{}.json", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let mut settings = AppSettings::load(&path).unwrap();
    settings.set_request_detail_tab(4).unwrap();
    settings.set_inspector_width(432., false).unwrap();
    let mut h = Harness::new();
    h.ui = DesktopUi::new(settings);
    h.frame(vec![]);
    h.frame(vec![]);
    h.click("settings");
    h.click("language");
    h.click("language:vi");
    h.click("theme");
    h.click("theme:dark");
    assert!(!h.ui.probe.widgets.contains_key("auto-detect"));
    let settings = AppSettings::load(&path).unwrap();
    assert_eq!(settings.values().language_code, "vi");
    assert_eq!(settings.values().request_detail_tab, 4);
    assert_eq!(settings.values().network_inspector_width, Some(432.));
    assert!(!settings.values().auto_detect_vm_service);
    h.ui = DesktopUi::new(settings);
    h.frame(vec![]);
    assert!(h.ctx.style().visuals.dark_mode);
    h.click("manual-url");
    h.click("vm-uri");
    h.frame(vec![Event::Key {
        key: egui::Key::A,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    }]);
    h.frame(vec![Event::Text("not a URL".into())]);
    h.click("connect-submit");
    assert_eq!(h.ui.settings.values().vm_service_uri, "");
    assert!(h.ui.probe.widgets.contains_key("notification"));
    std::fs::remove_file(path).unwrap();
}
#[test]
fn localized_body_notices_update_without_redecode_or_payload_translation() {
    use rn_network_viewer::desktop_body::BodyViewer;
    use serde_json::json;
    let ctx = egui::Context::default();
    let mut settings = rn_network_viewer::settings::AppSettings::default();
    let mut body = BodyViewer::default();
    let mut probe = rn_network_viewer::desktop::UiProbe::default();
    for (rev, data, en, vi) in [
        (
            1,
            json!({"bodyOmitted":"profile-size-limit","bodyCaptureLimit":1024}),
            "capture limit",
            "giới hạn",
        ),
        (
            2,
            json!({"bodyOmitted":"read-failed"}),
            "read failed",
            "Không thể đọc",
        ),
        (
            3,
            json!({"headers":{"content-type":"image/png"},"body":"!!!","bodyEncoding":"base64"}),
            "Image unavailable",
            "Không thể xem ảnh",
        ),
    ] {
        assert!(body.load(&data, rev));
        for lang in ["en", "vi"] {
            settings.set_language(lang).unwrap();
            let _ = ctx.run(Default::default(), |ctx| {
                rn_network_viewer::desktop_support::apply(ctx, &settings);
                egui::CentralPanel::default().show(ctx, |ui| {
                    assert!(body.show(ui, &mut probe, "corrupt"));
                });
            });
            assert!(
                probe
                    .body_preview
                    .contains(if lang == "en" { en } else { vi }),
                "rev={rev} lang={lang} actual={}",
                probe.body_preview
            );
            assert!(!body.load(&data, rev));
        }
    }
}
#[test]
fn vietnamese_ui_glyphs_exist_in_both_font_families() {
    let mut h = Harness::new();
    h.ui.settings.set_language("vi").unwrap();
    h.frame(vec![]);
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        assert!(h.ctx.fonts_mut(|f| f.has_glyphs(
            &egui::FontId::new(14., family),
            "Cài đặt Ngôn ngữ Kết nối Hướng dẫn sử dụng ăâđêôơư Ắấậặằẵẳ ếềễểệ ốồỗổộ ớờỡởợ ứừữửự"
        )));
    }
}

#[test]
fn manual_connection_dispatches_normalized_uri_without_settings_section() {
    let mut h = Harness::new();
    h.click("settings");
    assert!(!h.ui.probe.widgets.contains_key("auto-detect"));
    assert!(
        !h.actions
            .contains(&rn_network_viewer::desktop::Action::StartScan)
    );
    h.click("settings-close");
    h.click("manual-url");
    h.click("vm-uri");
    h.frame(vec![Event::Key {
        key: egui::Key::A,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    }]);
    h.frame(vec![Event::Text("ws://127.0.0.1:8181/rnv/network".into())]);
    h.click("connect-submit");
    assert!(
        h.actions
            .contains(&rn_network_viewer::desktop::Action::Connect(
                "ws://127.0.0.1:8181/rnv/network".into()
            ))
    );
    // DesktopHost persists the normalized URI after successful connection.
    assert_eq!(h.ui.settings.values().vm_service_uri, "");
    assert!(!h.ui.settings.values().auto_detect_vm_service);
}
#[test]
fn dropdown_escape_and_outside_restore_closed_geometry_without_change() {
    let mut h = Harness::new();
    h.click("settings");
    let closed = h.ui.probe.widgets["language"];
    h.click("language");
    assert!(h.ui.probe.widgets.contains_key("language:vi"));
    h.frame(vec![Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]);
    h.frame(vec![]);
    assert!(!h.ui.probe.widgets.contains_key("language:vi"));
    assert!(h.ui.probe.widgets.contains_key("theme"));
    assert_eq!(h.ui.settings.values().language_code, "en");
    assert_eq!(h.ui.probe.widgets["language"], closed);
}

#[test]
fn language_switch_keeps_capture_filters_and_connection_draft_during_scan_updates() {
    let mut h = Harness::new();
    h.store
        .ingest(&serde_json::from_str(include_str!("fixtures/sdk_envelope.json")).unwrap())
        .unwrap();
    h.frame(vec![]);
    h.click("method");
    h.click("method:POST");
    assert_eq!(h.ui.probe.requests.len(), 1);
    h.click("settings");
    h.click("language");
    h.click("language:vi");
    h.click("settings-close");
    h.click("manual-url");
    h.click("vm-uri");
    h.frame(vec![Event::Key {
        key: egui::Key::A,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    }]);
    h.frame(vec![Event::Text("ws://127.0.0.1:8181/rnv/network".into())]);
    h.status.searching = true;
    h.frame(vec![]);
    h.click("connect-submit");
    assert!(
        h.actions
            .contains(&rn_network_viewer::desktop::Action::Connect(
                "ws://127.0.0.1:8181/rnv/network".into()
            ))
    );
    assert_eq!(h.ui.probe.requests.len(), 1);
    assert_eq!(h.store.network().len(), 3);
}
#[test]
fn settings_header_stays_fixed_while_narrow_content_scrolls() {
    let mut h = Harness::new();
    h.click("settings");
    h.click("settings-menu:mcp");
    h.size = egui::vec2(360., 300.);
    for _ in 0..6 {
        h.frame(vec![]);
    }
    let before = h.ui.probe.widgets["settings-close"];
    let rect = h.ui.probe.widgets["settings-scroll"];
    assert!((rect.width() - (360. - h.ui.probe.widgets["settings-sidebar"].width())).abs() < 1.);
    let back = h.ui.probe.widgets["settings-close"];
    assert!((back.top() - 8.).abs() < 1.);
    assert!((rect.top() - back.bottom() - 8.).abs() < 1.);
    assert!((rect.height() - (300. - rect.top())).abs() < 1.);
    h.frame(vec![
        Event::PointerMoved(rect.right_center() - egui::vec2(5., 0.)),
        Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0., -2000.),
            modifiers: Modifiers::NONE,
        },
    ]);
    for _ in 0..20 {
        h.time += 0.02;
        h.frame(vec![]);
    }
    assert!(h.ui.probe.support_scroll > 0.);
    assert_eq!(h.ui.probe.widgets["settings-close"], before);
    h.click("settings-close");
    assert!(!h.ui.probe.widgets.contains_key("settings-scroll"));
}
#[test]
fn settings_write_failure_keeps_committed_value_and_shows_error() {
    let mut h = Harness::new();
    let missing = std::env::temp_dir()
        .join(format!("f17-missing-{}", std::process::id()))
        .join("settings.json");
    assert!(!missing.parent().unwrap().exists());
    h.ui = DesktopUi::new(rn_network_viewer::settings::AppSettings::load(missing).unwrap());
    h.frame(vec![]);
    h.click("settings");
    h.click("theme");
    h.click("theme:dark");
    assert_eq!(
        h.ui.settings.values().theme_mode,
        rn_network_viewer::settings::ThemeMode::Light
    );
    assert!(!h.ctx.style().visuals.dark_mode);
    assert_eq!(h.ui.probe.notification_title, "Error");
}
#[test]
fn large_json_draft_exposes_visible_input_hit_target_after_scroll() {
    let mut h = Harness::new();
    h.click("JSON");
    h.click("json-input");
    h.frame(vec![Event::Text("{\"x\":\"long value\"}\n".repeat(1500))]);
    for _ in 0..6 {
        h.frame(vec![]);
    }
    let rect = h.ui.probe.widgets["json-input"];
    assert!(
        Rect::from_min_size(Pos2::ZERO, h.size).contains_rect(rect),
        "input hit target must be clipped to visible surface: {rect:?}"
    );
    h.click("json-input");
    h.frame(vec![
        Event::Key {
            key: egui::Key::A,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers {
                ctrl: true,
                command: true,
                mac_cmd: true,
                ..Modifiers::NONE
            },
        },
        Event::Text("null".into()),
    ]);
    h.click("json-format");
    assert_eq!(h.ui.probe.json.text, "null");
}

#[test]
fn bundled_geist_and_cascadia_faces_keep_vietnamese_and_settings_field_styling() {
    let mut h = Harness::new();
    for name in ["Geist", "Cascadia Mono", "Cascadia Mono Italic"] {
        assert!(
            h.ctx.fonts_mut(|fonts| fonts.has_glyphs(
                &egui::FontId::new(13., egui::FontFamily::Name(name.into())),
                "Tiếng Việt Đường dẫn ứng dụng"
            )),
            "{name}"
        );
    }
    h.click("settings");
    let out = h.frame(vec![]);
    let english = out
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text() == "English" => Some(t),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        english.galley.job.sections[0].format.font_id,
        egui::FontId::new(14., egui::FontFamily::Name("Geist".into()))
    );
    h.click("settings-menu:mcp");
    let uri = h.ui.probe.widgets["mcp-port"];
    assert!(
        uri.height() >= 40.,
        "text field needs the Flutter 12px vertical padding"
    );
}

#[test]
fn settings_is_a_full_page_with_compact_section_order_and_back_navigation() {
    let mut h = Harness::new();
    h.size = egui::vec2(1360., 900.);
    h.frame(vec![]);
    h.click("settings");
    assert!(
        !h.ui.probe.widgets.contains_key("settings"),
        "main shell must leave the Settings route"
    );
    let appearance = h.ui.probe.widgets["settings-appearance"];
    assert!((appearance.left() - 358.).abs() < 1., "{appearance:?}");
    assert!((appearance.width() - 994.).abs() < 1., "{appearance:?}");
    assert!(
        (appearance.top() - h.ui.probe.widgets["settings-scroll"].top() - 8.).abs() < 1.,
        "{appearance:?}"
    );
    assert!(h.ui.probe.widgets["theme"].top() < h.ui.probe.widgets["language"].top());
    h.click("settings-menu:mcp");
    let mcp = h.ui.probe.widgets["settings-mcp"];
    assert!(mcp.contains_rect(h.ui.probe.widgets["mcp-enabled"]));
    assert!(h.ui.probe.widgets["mcp-enabled"].top() < h.ui.probe.widgets["mcp-port"].top());
    assert!(h.ui.probe.widgets["mcp-endpoint"].left() > h.ui.probe.widgets["mcp-port"].right());
    h.click("settings-close");
    assert!(!h.ui.support.settings_open);
    assert!(h.ui.probe.widgets.contains_key("settings"));
    h.size = egui::vec2(700., 800.);
    h.frame(vec![]);
    h.click("settings");
    h.click("settings-menu:interface");
    assert!((h.ui.probe.widgets["settings-appearance"].left() - 358.).abs() < 1.);
    h.frame(vec![Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]);
    assert!(!h.ui.support.settings_open);
}

#[test]
fn settings_compact_header_balances_text_back_and_removes_connection() {
    for (width, size, lang, back, title) in [
        (1360., 14., "en", "Back", "Setting"),
        (360., 14., "vi", "Quay lại", "Cài đặt"),
        (700., 24., "vi", "Quay lại", "Cài đặt"),
    ] {
        let mut h = Harness::new();
        h.size = egui::vec2(width, 900.);
        h.ui.settings.set_language(lang).unwrap();
        h.ui.settings.set_font_size(size).unwrap();
        h.click("settings");
        h.frame(vec![Event::PointerMoved(egui::pos2(width - 2., 880.))]);
        h.frame(vec![]);
        let output = h.frame(vec![]);
        for key in ["settings-connection", "settings-uri", "settings-connect"] {
            assert!(!h.ui.probe.widgets.contains_key(key), "removed {key}");
        }
        let button = h.ui.probe.widgets["settings-close"];
        let spacer = h.ui.probe.widgets["settings-header-spacer"];
        assert!((button.left() - 8.).abs() < 1.);
        assert!((button.top() - 8.).abs() < 1.);
        let header_bottom = h.ui.probe.widgets["settings-scroll"].top();
        assert!((header_bottom - button.bottom() - 8.).abs() < 1.);
        assert!((spacer.width() - button.width()).abs() < 0.5);
        for (label, center) in [
            (back, button.center()),
            (title, egui::pos2(width / 2., button.center().y)),
        ] {
            let text = output
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.text() == label => Some(t),
                    _ => None,
                })
                .expect(label);
            assert!(
                (text.pos + text.galley.size() / 2. - center).length() < 1.,
                "{label}: text={:?} expected={center:?} button={button:?} spacer={spacer:?}",
                text.pos + text.galley.size() / 2.
            );
        }
        for (key, page) in [
            ("settings-appearance", "interface"),
            ("settings-mcp", "mcp"),
            ("settings-updates", "about"),
        ] {
            h.click(&format!("settings-menu:{page}"));
            let rect = h.ui.probe.widgets[key];
            assert!(
                (rect.left() - h.ui.probe.widgets["settings-sidebar"].right() - 8.).abs() < 1.,
                "{rect:?}"
            );
            assert!((rect.right() - (width - 8.)).abs() < 1., "{rect:?}");
        }
        h.click("settings-close");
        assert!(!h.ui.support.settings_open);
    }
}

#[test]
fn settings_icons_labels_fields_and_actions_follow_requested_layout() {
    let mut h = Harness::new();
    h.size = egui::vec2(1440., 2000.);
    h.click("settings");
    h.frame(vec![]);
    for (key, glyph) in [
        ("settings-appearance", '\u{e683}'),
        ("settings-mcp", '\u{f0616}'),
        ("settings-updates", '\u{e637}'),
    ] {
        h.click(if key == "settings-appearance" {
            "settings-menu:interface"
        } else if key == "settings-mcp" {
            "settings-menu:mcp"
        } else {
            "settings-menu:about"
        });
        let out = h.frame(vec![]);
        let page = if key == "settings-appearance" {
            "interface"
        } else if key == "settings-mcp" {
            "mcp"
        } else {
            "about"
        };
        let card = h.ui.probe.widgets[&format!("settings-menu:{page}-tile")];
        assert!(out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t)
            if card.contains(t.pos) && t.galley.text() == glyph.to_string()
                && t.galley.job.sections[0].format.font_id.family == egui::FontFamily::Name("MaterialIcons".into()))), "wrong {key} icon");
    }
    assert!(!h.ui.probe.widgets.contains_key("auto-detect"));
    h.click("settings-menu:mcp");
    let out = h.frame(vec![]);
    for (label, key) in [("MCP port", "mcp-port"), ("MCP endpoint", "mcp-endpoint")] {
        let input = h.ui.probe.widgets[key];
        let pos = out
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == label => Some(t.pos),
                _ => None,
            })
            .unwrap();
        assert!(pos.y + 12. < input.top(), "{label} must be above its field");
        assert!(
            (pos.x - input.left()).abs() <= 12.,
            "{label} must align with field"
        );
    }
    for (button, section) in [
        ("mcp-copy-codex", "settings-mcp"),
        ("check-app-updates", "settings-updates"),
    ] {
        h.click(if section == "settings-mcp" {
            "settings-menu:mcp"
        } else {
            "settings-menu:about"
        });
        assert!(
            (h.ui.probe.widgets[section].right() - 8. - h.ui.probe.widgets[button].right()).abs()
                < 2.,
            "{button} must align right"
        );
    }
}

#[test]
fn mcp_endpoint_and_port_text_are_centered_vertically() {
    let mut h = Harness::new();
    h.size = egui::vec2(1440., 2000.);
    h.click("settings");
    h.click("settings-menu:mcp");
    let out = h.frame(vec![]);
    for (key, value) in [
        ("mcp-port", "38943"),
        ("mcp-endpoint", "http://127.0.0.1:38943/mcp"),
    ] {
        let rect = h.ui.probe.widgets[key];
        let center = out
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == value => {
                    Some(t.pos.y + t.galley.size().y / 2.)
                }
                _ => None,
            })
            .unwrap();
        assert!(
            (center - rect.center().y).abs() < 1.,
            "{key} is not centered"
        );
    }
}

#[test]
fn settings_text_fields_have_gray_idle_and_blue_focus_borders() {
    for dark in [false, true] {
        let mut h = Harness::new();
        h.ui.settings
            .set_theme_mode(if dark {
                rn_network_viewer::settings::ThemeMode::Dark
            } else {
                rn_network_viewer::settings::ThemeMode::Light
            })
            .unwrap();
        h.click("settings");
        h.click("settings-mcp");
        let p = rn_network_viewer::desktop_style::Palette::new(dark);
        let check = |h: &mut Harness, key, color| {
            let out = h.frame(vec![]);
            let rect = h.ui.probe.widgets[key];
            assert!(
                out.shapes
                    .iter()
                    .any(|s| matches!(&s.shape, egui::Shape::Rect(r)
                if r.rect == rect && s.clip_rect.contains_rect(rect)
                    && r.stroke.color == color && r.stroke.width >= 1.)),
                "missing {key} border at {rect:?}"
            );
        };
        check(&mut h, "mcp-port", p.line);
        check(&mut h, "mcp-endpoint", p.line);
        h.click("mcp-port");
        h.frame(vec![Event::Text("4".into())]);
        check(&mut h, "mcp-port", p.accent);
        h.click("mcp-endpoint");
        check(&mut h, "mcp-port", p.line);
        check(&mut h, "mcp-endpoint", p.accent);
    }
}

#[test]
fn help_guide_has_compact_header_padding_and_current_connection_steps() {
    for (width, height, lang) in [(1200., 800., "en"), (480., 420., "vi")] {
        let mut h = Harness::new();
        h.size = egui::vec2(width, height);
        h.ui.settings.set_language(lang).unwrap();
        h.click("help");
        // Let the modal size animation settle for the longer connection guide.
        for _ in 0..16 {
            h.frame(vec![]);
        }
        let bounds = h.ui.probe.widgets["help-modal"];
        let title = h.ui.probe.widgets["help-title"];
        let dismiss = h.ui.probe.widgets["help-dismiss"];
        let close = h.ui.probe.widgets["help-close"];
        let viewport = Rect::from_min_size(Pos2::ZERO, h.size);
        assert!(viewport.contains_rect(bounds));
        assert!(title.left() >= bounds.left() + 15.);
        assert!(dismiss.right() <= bounds.right() - 15.);
        assert!(dismiss.center().x > title.center().x);
        assert!(close.right() <= bounds.right() - 15.);
        assert!(close.center().x > bounds.center().x);
        assert!(
            h.ui.probe
                .support_text
                .contains("npm install @quocandev27/rn_network_debugger")
        );
        assert!(
            h.ui.probe
                .support_text
                .contains("adb reverse tcp:38940 tcp:38940")
        );
        assert!(h.ui.probe.support_text.contains(if lang == "vi" {
            "Bật MCP"
        } else {
            "Enable MCP"
        }));
        assert!(!h.ui.probe.support_text.contains("IPv4"));
        assert!(!h.ui.probe.support_text.contains("subnet"));
        assert!(!h.ui.probe.support_text.contains("Settings → Connection"));
        assert!(!h.ui.probe.support_text.contains("Find apps discovers"));
        h.click("help-dismiss");
        assert!(!h.ui.support.help_open);
    }
}

#[test]
fn settings_back_hover_grows_in_place_without_resizing_header() {
    for (width, size, lang) in [(1360., 14., "en"), (360., 14., "vi"), (700., 24., "vi")] {
        let mut h = Harness::new();
        h.size = egui::vec2(width, 900.);
        h.ui.settings.set_font_size(size).unwrap();
        h.ui.settings.set_language(lang).unwrap();
        h.click("settings");
        h.frame(vec![Event::PointerMoved(egui::pos2(width - 2., 880.))]);
        for _ in 0..4 {
            h.frame(vec![]);
        }
        let back = h.ui.probe.widgets["settings-close"];
        let keys = [
            "settings-scroll",
            "settings-title",
            "settings-header-spacer",
            "settings-appearance",
            "settings-sidebar",
            "settings-content",
        ];
        let before: Vec<_> = keys.iter().map(|k| h.ui.probe.widgets[*k]).collect();
        for hovered in [true, false, true, false] {
            for _ in 0..6 {
                let out = h.frame(vec![Event::PointerMoved(if hovered {
                    back.center()
                } else {
                    egui::pos2(width - 2., 880.)
                })]);
                for (key, expected) in keys.iter().zip(&before) {
                    let actual = h.ui.probe.widgets[*key];
                    assert!(
                        (actual.min - expected.min).length() < 0.5
                            && (actual.max - expected.max).length() < 0.5,
                        "{key}: {actual:?} vs {expected:?}"
                    );
                }
                if hovered {
                    assert_eq!(
                        out.platform_output.cursor_icon,
                        egui::CursorIcon::PointingHand
                    );
                }
            }
            let current = h.ui.probe.widgets["settings-close"];
            let factor = 1.;
            assert!((current.width() / back.width() - factor).abs() < 0.02);
            assert!(
                (current.height() - back.height() * factor).abs() <= 1.,
                "current={current:?} back={back:?} factor={factor}"
            );
            assert!((current.center() - back.center()).length() < 1.);
        }
        h.click("settings-close");
        assert!(!h.ui.support.settings_open);
    }
}

#[test]
fn settings_dropdown_rows_align_and_font_options_persist() {
    use rn_network_viewer::settings::AppSettings;
    let path = std::env::temp_dir().join(format!("fnv-font-dropdown-{}.json", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let mut h = Harness::new();
    h.size = egui::vec2(1200., 1800.);
    h.ui = DesktopUi::new(AppSettings::load(&path).unwrap());
    h.click("settings");
    assert_eq!(h.ui.settings.values().font_size, 14.);
    for key in ["theme", "language", "font-size"] {
        let row = h.ui.probe.widgets[&format!("{key}-row")];
        let title = h.ui.probe.widgets[&format!("{key}-title")];
        let value = h.ui.probe.widgets[&format!("{key}-value")];
        let arrows = h.ui.probe.widgets[&format!("{key}-arrows")];
        assert!(title.left() == row.left() && value.left() > title.right());
        assert!((arrows.left() - value.right() - 8.).abs() < 0.1);
        let button = h.ui.probe.widgets[key];
        let out = h.frame(vec![Event::PointerMoved(button.center())]);
        assert_eq!(
            out.platform_output.cursor_icon,
            egui::CursorIcon::PointingHand
        );
        assert_eq!(button, h.ui.probe.widgets[key]);
        assert!(out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.rect == button && r.fill != egui::Color32::TRANSPARENT)));
        assert!(!out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.rect == row && r.fill != egui::Color32::TRANSPARENT)));
    }
    h.click("font-size");
    for size in 10..=22 {
        assert!(
            h.ui.probe
                .widgets
                .contains_key(&format!("font-size:{size}"))
        );
    }
    assert!(!h.ui.probe.widgets.contains_key("font-size:23"));
    h.click("font-size:22");
    assert_eq!(h.ui.settings.values().font_size, 22.);
    assert_eq!(AppSettings::load(&path).unwrap().values().font_size, 22.);
    h.ui.notifications.dismiss(false);
    h.click("font-size");
    h.click("font-size:10");
    assert_eq!(h.ui.settings.values().font_size, 10.);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn dropdown_hover_has_visible_contrast_in_both_themes() {
    use rn_network_viewer::{app_colors, settings::ThemeMode};
    for dark in [false, true] {
        let mut h = Harness::new();
        h.size = egui::vec2(1200., 1800.);
        h.ui.settings
            .set_theme_mode(if dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            })
            .unwrap();
        h.click("settings");
        for key in ["theme", "language", "font-size"] {
            h.frame(vec![Event::PointerMoved(Pos2::ZERO)]);
            let button = h.ui.probe.widgets[key];
            let row = h.ui.probe.widgets[&format!("{key}-row")];
            let out = h.frame(vec![Event::PointerMoved(button.center())]);
            let fill = out
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Rect(r) if r.rect == button => Some(r.fill),
                    _ => None,
                })
                .expect("hover background");
            let surface = if dark {
                app_colors::DARK.surface
            } else {
                app_colors::LIGHT.surface
            };
            if dark {
                assert!(
                    fill.r() >= surface.r() + 24,
                    "dark hover must be visibly lighter: {fill:?}"
                );
            } else {
                assert!(
                    u16::from(fill.r()) + 24 <= u16::from(surface.r()),
                    "light hover must be visibly darker: {fill:?}"
                );
            }
            assert_eq!(
                fill,
                if dark {
                    app_colors::rgb(0x454545)
                } else {
                    app_colors::rgb(0xE7E7E7)
                }
            );
            assert_eq!(fill.a(), 255);
            assert_eq!(button, h.ui.probe.widgets[key]);
            assert_eq!(
                out.platform_output.cursor_icon,
                egui::CursorIcon::PointingHand
            );
            let out = h.frame(vec![Event::PointerMoved(row.left_center())]);
            assert!(
                !out.shapes
                    .iter()
                    .any(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.rect == button)),
                "title hover must not highlight the dropdown"
            );
        }
    }
}

#[test]
fn settings_sidebar_selects_one_section_and_keeps_full_height() {
    let mut h = Harness::new();
    h.size = egui::vec2(1200., 800.);
    h.click("settings");
    let sidebar = h.ui.probe.widgets["settings-sidebar"];
    let content = h.ui.probe.widgets["settings-content"];
    assert_eq!(sidebar.width(), 350.);
    assert_eq!(sidebar.top(), content.top());
    assert_eq!(sidebar.bottom(), 800.);
    assert_eq!(content.left(), sidebar.right());
    assert_eq!(content.right(), 1200.);
    let section = h.ui.probe.widgets["settings-appearance"];
    assert!((section.left() - content.left() - 8.).abs() < 0.1);
    assert!((section.right() - content.right() + 8.).abs() < 0.1);
    assert!(!h.ui.probe.widgets.contains_key("mcp-enabled"));
    h.click("settings-menu:mcp");
    assert!(h.ui.probe.widgets.contains_key("mcp-enabled"));
    assert!(!h.ui.probe.widgets.contains_key("theme"));
    h.click("settings-menu:about");
    let out = h.frame(vec![]);
    assert!(h.ui.probe.widgets.contains_key("check-app-updates"));
    assert!(!h.ui.probe.widgets.contains_key("mcp-enabled"));
    assert!(
        out.shapes
            .iter()
            .any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == "About us"))
    );
    assert!(out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.rect == content && r.fill == egui::Color32::WHITE)));
    h.click("settings-menu:interface");
    assert!(h.ui.probe.widgets.contains_key("theme"));
    assert_eq!(h.ui.probe.widgets["settings-sidebar"], sidebar);
}

#[test]
fn macos_dropdown_popup_aligns_selected_row_and_has_checkmark_and_insets() {
    use rn_network_viewer::settings::ThemeMode;
    for dark in [false, true] {
        for size in [10., 14., 22.] {
            let mut h = Harness::new();
            h.size = egui::vec2(1200., 800.);
            h.ui.settings.set_font_size(size).unwrap();
            h.ui.settings
                .set_theme_mode(if dark {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                })
                .unwrap();
            h.click("settings");
            let value = h.ui.probe.widgets["font-size-value"];
            h.click("font-size");
            h.time += 0.5;
            h.frame(vec![]);
            let out = h.frame(vec![]);
            let popup = h.ui.probe.widgets["font-size-popup"];
            let selected = h.ui.probe.widgets[&format!("font-size:{size:.0}")];
            assert!(
                (selected.center().y - value.center().y).abs() < 1.,
                "selected={selected:?} value={value:?}"
            );
            assert!(
                (popup.right() - value.right() - 20.).abs() < 1.,
                "popup={popup:?} value={value:?}"
            );
            assert!(popup.contains_rect(selected));
            assert!(selected.left() - popup.left() >= 5.);
            let check = h.ui.probe.widgets["font-size-check"];
            assert!(selected.contains_rect(check));
            assert!(out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Path(p) if p.stroke.width > 0. && p.points.len() == 3 && p.points.iter().all(|point| check.contains(*point)))));
            assert!(out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.rect == selected && r.corner_radius.nw >= 4 && r.fill == if dark { rn_network_viewer::app_colors::DARK.accent } else { rn_network_viewer::app_colors::LIGHT.accent })));
            assert!(popup.top() >= 0. && popup.bottom() <= 800.);
            h.frame(vec![Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }]);
            h.frame(vec![]);
            assert!(!h.ui.probe.widgets.contains_key("font-size-popup"));
        }
    }
}

#[test]
fn settings_cards_have_no_titles_and_sidebar_uses_distinct_icon_tiles() {
    let mut h = Harness::new();
    h.size = egui::vec2(1200., 900.);
    h.click("settings");
    let mut fills = Vec::new();
    let mut inks = Vec::new();
    for (page, section, title) in [
        ("interface", "settings-appearance", "Interface"),
        ("mcp", "settings-mcp", "MCP"),
        ("about", "settings-updates", "About us"),
    ] {
        h.click(&format!("settings-menu:{page}"));
        let out = h.frame(vec![]);
        let card = h.ui.probe.widgets[section];
        assert!(!out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t) if card.contains(t.pos) && t.galley.text() == title)));
        assert!(out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.rect == card && r.fill == egui::Color32::from_rgb(248,248,248))));
        let tile = h.ui.probe.widgets[&format!("settings-menu:{page}-tile")];
        let icon = h.ui.probe.widgets[&format!("settings-menu:{page}-icon")];
        assert_eq!(tile.width(), tile.height());
        assert!((icon.width() / tile.width() - 0.8).abs() < 0.001);
        assert_eq!(icon.center(), tile.center());
        let fill = out
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Rect(r)
                    if r.rect == tile && r.corner_radius == egui::CornerRadius::same(4) =>
                {
                    Some(r.fill)
                }
                _ => None,
            })
            .expect("rounded icon tile");
        let ink = out
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t)
                    if tile.contains(t.pos + t.galley.mesh_bounds.center().to_vec2()) =>
                {
                    Some(t.galley.job.sections[0].format.color)
                }
                _ => None,
            })
            .expect("centered icon");
        assert!(!fills.contains(&fill) && !inks.contains(&ink));
        fills.push(fill);
        inks.push(ink);
    }
}

#[test]
fn settings_rounded_groups_about_row_and_contextual_buttons() {
    for dark in [false, true] {
        let mut h = Harness::new();
        h.size = egui::vec2(1360., 900.);
        h.ui.support.updates.supported = true;
        h.ui.settings.set_language("vi").unwrap();
        h.ui.settings
            .set_theme_mode(if dark {
                rn_network_viewer::settings::ThemeMode::Dark
            } else {
                rn_network_viewer::settings::ThemeMode::Light
            })
            .unwrap();
        h.click("settings");
        h.click("settings-menu:about");
        h.frame(vec![Event::PointerMoved(Pos2::ZERO)]);
        let out = h.frame(vec![]);
        let version = h.ui.probe.widgets["about-version"];
        let action = h.ui.probe.widgets["check-app-updates"];
        assert!((version.center().y - action.center().y).abs() < 1.);
        assert!(version.right() < action.left());
        assert!(h.ui.probe.support_text.contains(&format!(
            "Phiên bản hiện tại {} - Tác giả Nguyễn Quốc An",
            env!("CARGO_PKG_VERSION")
        )));
        let group = h.ui.probe.widgets["settings-updates"];
        assert!(out.shapes.iter().any(|s| matches!(&s.shape,egui::Shape::Rect(r) if r.rect==group && r.corner_radius==egui::CornerRadius::same(4))));
        let fill = |key: &str| {
            let rect = h.ui.probe.widgets[key];
            out.shapes
                .iter()
                .rev()
                .find_map(|s| match &s.shape {
                    egui::Shape::Rect(r) if r.rect == rect => Some(r.fill),
                    _ => None,
                })
                .unwrap()
        };
        let white_button = fill("settings-close");
        let gray_button = fill("check-app-updates");
        assert_ne!(white_button, gray_button);
        if dark {
            assert!(
                gray_button.r() > white_button.r(),
                "back={white_button:?} group={gray_button:?}"
            );
        } else {
            assert!(gray_button.r() < white_button.r() && white_button.r() < 255);
        }
    }
}

#[test]
fn settings_text_icon_text_and_icon_buttons_share_four_point_corners() {
    let mut h = Harness::new();
    h.size = egui::vec2(1200., 900.);
    h.click("settings");
    h.click("settings-menu:mcp");
    for key in ["settings-close", "mcp-copy-codex", "mcp-endpoint-copy"] {
        let rect = h.ui.probe.widgets[key];
        for pos in [Pos2::ZERO, rect.center()] {
            h.frame(vec![Event::PointerMoved(pos)]);
            let out = h.frame(vec![]);
            let shapes: Vec<_> = out
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    egui::Shape::Rect(r) if r.rect == rect => Some(r),
                    _ => None,
                })
                .collect();
            assert!(!shapes.is_empty());
            for shape in shapes {
                assert_eq!(shape.corner_radius, egui::CornerRadius::same(4), "{key}");
            }
        }
    }
}

#[test]
fn dropdown_options_have_four_point_gaps_and_neutral_hover() {
    use rn_network_viewer::{app_colors, settings::ThemeMode};
    for dark in [false, true] {
        for size in [10., 14., 22.] {
            for menu in ["theme", "language", "font-size"] {
                let mut h = Harness::new();
                h.size = egui::vec2(1200., 900.);
                h.ui.settings.set_font_size(size).unwrap();
                h.ui.settings
                    .set_theme_mode(if dark {
                        ThemeMode::Dark
                    } else {
                        ThemeMode::Light
                    })
                    .unwrap();
                h.click("settings");
                h.click(menu);
                h.time += 0.5;
                h.frame(vec![]);
                let (selected_key, other_key) = match menu {
                    "theme" if dark => ("theme:dark".to_owned(), "theme:light".to_owned()),
                    "theme" => ("theme:light".to_owned(), "theme:dark".to_owned()),
                    "language" => ("language:en".to_owned(), "language:vi".to_owned()),
                    _ => (
                        format!("font-size:{size:.0}"),
                        format!(
                            "font-size:{}",
                            if size == 22. { 21 } else { size as u32 + 1 }
                        ),
                    ),
                };
                let selected = h.ui.probe.widgets[&selected_key];
                let other = h.ui.probe.widgets[&other_key];
                let gap = if other.top() >= selected.top() {
                    other.top() - selected.bottom()
                } else {
                    selected.top() - other.bottom()
                };
                assert!((gap - 4.).abs() < 0.01, "{menu} gap: {gap}");
                h.frame(vec![Event::PointerMoved(other.center())]);
                let out = h.frame(vec![]);
                let palette = if dark {
                    app_colors::DARK
                } else {
                    app_colors::LIGHT
                };
                let hover = if dark {
                    app_colors::DROPDOWN_HOVER_DARK
                } else {
                    app_colors::DROPDOWN_HOVER_LIGHT
                };
                assert!(out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.rect == other && r.fill == hover)), "{menu}: missing neutral hover");
                assert!(out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.rect == selected && r.fill == palette.accent)), "{menu}: selected lost accent");
                assert!(!out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.rect == other && r.fill == palette.accent)));
                h.click(&other_key);
                match menu {
                    "theme" => assert_ne!(
                        h.ui.settings.values().theme_mode,
                        if dark {
                            ThemeMode::Dark
                        } else {
                            ThemeMode::Light
                        }
                    ),
                    "language" => assert_eq!(h.ui.settings.values().language_code, "vi"),
                    _ => assert_eq!(
                        h.ui.settings.values().font_size,
                        if size == 22. { 21. } else { size + 1. }
                    ),
                }
            }
        }
    }
}

#[test]
fn settings_navigation_and_connection_popups_have_four_point_corners() {
    fn rounded(out: &egui::FullOutput, rect: Rect, key: &str) {
        assert!(out.shapes.iter().any(|s| matches!(&s.shape,
            egui::Shape::Rect(r) if r.rect == rect && r.corner_radius == egui::CornerRadius::same(4)
        )), "{key}: missing 4pt corners");
    }
    for dark in [false, true] {
        let mut h = Harness::new();
        h.ui.settings
            .set_theme_mode(if dark {
                rn_network_viewer::settings::ThemeMode::Dark
            } else {
                rn_network_viewer::settings::ThemeMode::Light
            })
            .unwrap();
        h.click("settings");
        let selected = h.ui.probe.widgets["settings-menu:interface"];
        let hover = h.ui.probe.widgets["settings-menu:mcp"];
        h.frame(vec![Event::PointerMoved(hover.center())]);
        let out = h.frame(vec![]);
        rounded(&out, selected, "selected menu");
        rounded(&out, hover, "hover menu");
        h.ui.notifications
            .show(NoticeKind::Error, "Test error".into(), false);
        h.frame(vec![]);
        let out = h.frame(vec![]);
        rounded(&out, h.ui.probe.widgets["notification"], "notification");

        let mut h = Harness::new();
        h.ui.settings
            .set_theme_mode(if dark {
                rn_network_viewer::settings::ThemeMode::Dark
            } else {
                rn_network_viewer::settings::ThemeMode::Light
            })
            .unwrap();
        h.click("manual-url");
        let out = h.frame(vec![]);
        let popup = h.ui.probe.widgets["manual-url-frame"];
        rounded(&out, popup, "manual popup");
        rounded(&out, h.ui.probe.widgets["vm-uri"], "URL input");
        for text in ["Manual URL", "URL"] {
            assert!(
                !out.shapes.iter().any(|s| matches!(&s.shape,
                    egui::Shape::Text(t) if popup.contains(t.pos) && t.galley.text() == text
                )),
                "removed title {text}"
            );
        }
        assert!(h.ui.probe.widgets.contains_key("manual-close"));
        assert!(h.ui.probe.widgets.contains_key("connect-submit"));
    }
}

#[test]
fn sdk_options_copy_native_boot_configuration_and_return_to_listener() {
    let mut h = Harness::new();
    h.click("manual-url");
    h.click("sdk-options");
    for _ in 0..16 {
        h.frame(vec![]);
    }
    assert!(h.ui.probe.widgets.contains_key("sdk-setup-frame"));
    let output = h.click("copy-sdk-setup");
    let copied = output
        .platform_output
        .commands
        .iter()
        .find_map(|command| match command {
            egui::OutputCommand::CopyText(text) => Some(text.as_str()),
            _ => None,
        })
        .unwrap();
    assert!(copied.contains("@quocandev27/rn_network_debugger"));
    assert!(copied.contains("VIEWER_URL: \"ws://127.0.0.1:38940/rnv/network\""));
    assert!(copied.contains(rn_network_viewer::rn_server::DEFAULT_TOKEN));
    assert!(copied.contains("REDACT_SENSITIVE_DATA: true"));
    let output = h.click("copy-adb-reverse");
    assert!(
        output
            .platform_output
            .commands
            .iter()
            .any(|command| matches!(
                command,
                egui::OutputCommand::CopyText(text) if text == "adb reverse tcp:38940 tcp:38940"
            ))
    );
    h.click("sdk-options-done");
    for _ in 0..8 {
        h.frame(vec![]);
    }
    assert!(h.ui.probe.widgets.contains_key("vm-uri"));
    h.click("connect-submit");
    assert!(
        h.actions
            .contains(&rn_network_viewer::desktop::Action::Connect(
                "ws://127.0.0.1:38940/rnv/network".into()
            ))
    );
}

#[test]
fn security_redaction_persists_and_sdk_setup_follows_both_controls() {
    use rn_network_viewer::settings::AppSettings;
    let dir = std::env::temp_dir().join(format!("rnv-security-ui-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.json");
    let mut h = Harness::new();
    h.ui = DesktopUi::new(AppSettings::load(&path).unwrap());
    h.ui.settings.set_language("vi").unwrap();
    h.click("settings");
    h.click("settings-menu:security");
    let output = h.frame(vec![]);
    assert!(output.shapes.iter().any(|s| matches!(&s.shape,
        egui::Shape::Text(t) if t.galley.text() == "Bảo mật"
    )));
    assert!(h.ui.server_config.redact_sensitive_data);
    assert!(!h.ui.probe.widgets.contains_key("mcp-enabled"));
    h.select_bool("security-redact", false);
    h.click("security-apply");
    assert!(!h.ui.server_config.redact_sensitive_data);
    assert!(
        !AppSettings::load(&path)
            .unwrap()
            .viewer_config()
            .redact_sensitive_data
    );
    let output = h.click("security-copy-sdk-setup");
    assert!(
        output
            .platform_output
            .commands
            .iter()
            .any(|command| matches!(
                command,
                egui::OutputCommand::CopyText(text) if text.contains("REDACT_SENSITIVE_DATA: false")
            ))
    );
    h.click("settings-close");
    h.click("manual-url");
    h.click("sdk-options");
    h.select_bool("sdk-redact", true);
    h.click("sdk-options-done");
    h.click("manual-close");
    h.click("settings");
    h.click("settings-menu:security");
    h.click("security-apply");
    h.click("settings-close");
    h.click("manual-url");
    h.click("sdk-options");
    assert!(h.ui.server_config.redact_sensitive_data);
    assert!(
        AppSettings::load(&path)
            .unwrap()
            .viewer_config()
            .redact_sensitive_data
    );
    let output = h.click("copy-sdk-setup");
    assert!(
        output
            .platform_output
            .commands
            .iter()
            .any(|command| matches!(
                command,
                egui::OutputCommand::CopyText(text) if text.contains("REDACT_SENSITIVE_DATA: true")
            ))
    );
    h.click("sdk-options-done");
    h.click("manual-close");
    h.click("settings");
    h.click("settings-menu:security");
    h.select_bool("security-redact", false);
    h.click("security-apply");
    h.ui = DesktopUi::new(AppSettings::load(&path).unwrap());
    assert!(!h.ui.server_config.redact_sensitive_data);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn security_controls_apply_drafts_rotate_tokens_and_mask_them_on_reopen() {
    use rn_network_viewer::{desktop::Action, rn_server::DEFAULT_TOKEN, security::valid_token};
    let mut h = Harness::new();
    h.click("settings");
    h.click("settings-menu:security");
    for key in [
        "security-lan",
        "security-redact",
        "security-limit",
        "security-token",
        "security-rotate-token",
        "security-default-token",
        "security-rotate-mcp-token",
        "security-apply",
    ] {
        assert!(h.ui.probe.widgets.contains_key(key), "missing {key}");
    }
    h.select_bool("security-limit", false);
    h.click("security-rotate-token");
    let token = h.ui.server_config.token.clone();
    assert!(valid_token(&token));
    assert_ne!(token, DEFAULT_TOKEN);
    assert_eq!(h.ui.settings.viewer_config().token, DEFAULT_TOKEN);
    let copied = h.click("security-copy-sdk-setup");
    assert!(copied.platform_output.commands.iter().any(|c| matches!(c,egui::OutputCommand::CopyText(text) if text.contains(DEFAULT_TOKEN) && !text.contains(&token))));
    h.ui.notifications.dismiss(false);
    h.click("security-apply");
    assert!(h.actions.contains(&Action::ApplySecurity));
    assert_eq!(h.ui.settings.viewer_config().token, token);
    assert!(!h.ui.settings.viewer_config().limit_capture);
    h.click("security-token");
    let masked = h.frame(vec![]);
    assert!(
        !masked
            .shapes
            .iter()
            .any(|s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.text().contains(&token)))
    );
    h.select_bool("security-show-token", true);
    let visible = h.frame(vec![]);
    assert!(
        visible
            .shapes
            .iter()
            .any(|s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.text().contains(&token)))
    );
    h.click("settings-close");
    h.click("settings");
    h.click("settings-menu:security");
    h.click("security-token");
    let masked = h.frame(vec![]);
    assert!(
        !masked
            .shapes
            .iter()
            .any(|s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.text().contains(&token)))
    );
    let previous_mcp = h.ui.settings.mcp_token().to_owned();
    h.actions.clear();
    h.click("security-rotate-mcp-token");
    assert_ne!(h.ui.settings.mcp_token(), previous_mcp);
    assert!(valid_token(h.ui.settings.mcp_token()));
    assert!(h.actions.contains(&Action::RetryMcp));
    assert_eq!(h.ui.server_config.token, token);
    h.ui.notifications.dismiss(false);
    h.click("security-default-token");
    h.click("security-apply");
    assert_eq!(h.ui.settings.viewer_config().token, DEFAULT_TOKEN);
}

#[test]
fn security_invalid_token_or_failed_save_does_not_apply_or_restart() {
    use rn_network_viewer::settings::AppSettings;
    let mut h = Harness::new();
    h.click("settings");
    h.click("settings-menu:security");
    h.ui.server_config.token = "invalid".into();
    h.click("security-apply");
    assert!(h.actions.is_empty());
    assert_eq!(
        h.ui.settings.viewer_config().token,
        rn_network_viewer::rn_server::DEFAULT_TOKEN
    );
    h.ui.notifications.dismiss(false);
    let missing = std::env::temp_dir()
        .join(format!("rnv-security-missing-{}", std::process::id()))
        .join("settings.json");
    h.ui = DesktopUi::new(AppSettings::load(missing).unwrap());
    h.click("settings");
    h.click("settings-menu:security");
    h.select_bool("security-limit", false);
    h.click("security-apply");
    assert!(h.actions.is_empty());
    assert!(h.ui.settings.viewer_config().limit_capture);
}

#[test]
fn security_lan_switch_subnet_and_ip_selection_follow_assigned_interfaces() {
    let mut h = Harness::new();
    h.click("settings");
    h.click("settings-menu:security");
    h.select_bool("security-lan", true);
    assert_ne!(h.ui.server_config.bind_address, "127.0.0.1");
    assert!(h.ui.probe.widgets.contains_key("security-subnet"));
    let addresses = h.ui.support.security.addresses.clone();
    if let Some(first) = addresses.first() {
        assert_eq!(&h.ui.server_config.bind_address, first);
        h.ui.server_config.lan_cidr = format!("{first}/32");
        h.click("security-apply");
        assert_eq!(&h.ui.settings.viewer_config().bind_address, first);
        if addresses.len() > 1 {
            h.click("security-address");
            h.click("security-address:1");
            assert_eq!(h.ui.server_config.bind_address, addresses[1]);
        }
    } else {
        h.click("security-apply");
        assert!(h.actions.is_empty());
    }
    h.ui.notifications.dismiss(false);
    h.select_bool("security-lan", false);
    h.click("security-apply");
    assert_eq!(h.ui.settings.viewer_config().bind_address, "127.0.0.1");
}

#[test]
fn sdk_copy_keeps_applied_credentials_while_a_security_draft_is_pending() {
    let mut h = Harness::new();
    h.click("manual-url");
    h.click("sdk-options");
    let draft_token = rn_network_viewer::security::create_token().unwrap();
    h.ui.server_config.token = draft_token.clone();
    let output = h.click("copy-sdk-setup");
    assert!(output.platform_output.commands.iter().any(|c| matches!(c,egui::OutputCommand::CopyText(text) if text.contains(rn_network_viewer::rn_server::DEFAULT_TOKEN) && !text.contains(&draft_token))));
    assert_eq!(h.ui.probe.notification_title, "Warning");
}

#[test]
fn security_controls_stay_within_narrow_content_in_both_locales_and_themes() {
    for (lang, dark) in [("en", false), ("vi", true)] {
        let mut h = Harness::new();
        h.size = egui::vec2(480., 600.);
        h.ui.settings.set_language(lang).unwrap();
        h.ui.settings.set_font_size(24.).unwrap();
        h.ui.settings
            .set_theme_mode(if dark {
                rn_network_viewer::settings::ThemeMode::Dark
            } else {
                rn_network_viewer::settings::ThemeMode::Light
            })
            .unwrap();
        h.click("settings");
        h.click("settings-menu:security");
        h.ui.support.security.addresses = vec!["192.168.100.200".into()];
        h.select_bool("security-lan", true);
        for _ in 0..16 {
            h.frame(vec![]);
        }
        for key in [
            "security-lan",
            "security-redact",
            "security-limit",
            "security-show-token",
            "security-show-mcp-token",
        ] {
            let row = h.ui.probe.widgets[&format!("{key}-row")];
            let title = h.ui.probe.widgets[&format!("{key}-title")];
            let value = h.ui.probe.widgets[&format!("{key}-value")];
            assert!(row.contains_rect(title), "{key} title overflows its row");
            assert!(
                title.right() + 8. <= value.left(),
                "{key} title overlaps its value"
            );
        }
        let content = h.ui.probe.widgets["settings-content"];
        for key in [
            "security-address",
            "security-subnet",
            "security-token",
            "security-default-token",
            "security-rotate-token",
            "security-rotate-mcp-token",
            "security-apply",
            "security-copy-sdk-setup",
        ] {
            let rect = h.ui.probe.widgets[key];
            assert!(
                rect.left() >= content.left() && rect.right() <= content.right() + 1.,
                "{key}: {rect:?} outside {content:?}"
            );
        }
    }
}

#[test]
fn quick_start_commands_copy_exact_text_and_use_separate_views() {
    for (lang, dark, width) in [("en", false, 1200.), ("vi", true, 480.)] {
        let mut h = Harness::new();
        h.size = egui::vec2(width, 700.);
        h.ui.settings.set_language(lang).unwrap();
        h.ui.settings
            .set_theme_mode(if dark {
                rn_network_viewer::settings::ThemeMode::Dark
            } else {
                rn_network_viewer::settings::ThemeMode::Light
            })
            .unwrap();
        let mut config = h.ui.settings.viewer_config();
        config.port = 39876;
        config.redact_sensitive_data = false;
        h.ui.settings.set_viewer_config(&config).unwrap();
        h.click("help");
        for _ in 0..20 {
            h.frame(vec![]);
        }
        for (key, text) in [
            ("install", "npm install @quocandev27/rn_network_debugger"),
            ("adb", "adb reverse tcp:39876 tcp:39876"),
            ("run-android", "npx react-native run-android"),
            ("run-ios", "npx pod-install && npx react-native run-ios"),
        ] {
            let output = h.click(&format!("help-copy-{key}"));
            assert!(
                output
                    .platform_output
                    .commands
                    .iter()
                    .any(|c| matches!(c,egui::OutputCommand::CopyText(value) if value==text))
            );
            let block = h.ui.probe.widgets[&format!("help-command-block:{key}")];
            let button = h.ui.probe.widgets[&format!("help-copy-{key}")];
            assert!(block.contains_rect(button));
            assert!((block.right() - button.right() - 8.).abs() < 2.);
            assert!(block.right() <= width);
            h.ui.notifications.dismiss(false);
        }
        let output = h.click("help-copy-init");
        assert!(output.platform_output.commands.iter().any(
            |c| matches!(c,egui::OutputCommand::CopyText(value) if value==&config.setup_code())
        ));
        h.ui.notifications.dismiss(false);
        let output = h.click("help-copy-library-link");
        assert!(output.platform_output.commands.iter().any(|c| matches!(c,egui::OutputCommand::CopyText(value) if value=="https://www.npmjs.com/package/@quocandev27/rn_network_debugger")));
        assert!(
            h.ui.probe
                .widgets
                .contains_key("help-highlight:json-shortcut")
        );
        assert!(h.ui.probe.widgets.contains_key("help-link-block:library"));
        assert!(!h.ui.probe.support_text.contains("IPv4"));
    }
}
