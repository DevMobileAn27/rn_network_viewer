use eframe::egui::{self, Event, Modifiers};
use rn_network_viewer::{desktop::UiProbe, vintage::bool_dropdown};

struct Harness {
    ctx: egui::Context,
    value: bool,
    enabled: bool,
    probe: UiProbe,
    changed: bool,
}
impl Harness {
    fn frame(&mut self, events: Vec<Event>) -> egui::FullOutput {
        self.probe = UiProbe::default();
        self.ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(300., 200.),
                )),
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    self.changed = ui
                        .add_enabled_ui(self.enabled, |ui| {
                            bool_dropdown(
                                ui,
                                &mut self.probe,
                                "setting",
                                "Capture",
                                &mut self.value,
                                false,
                            )
                        })
                        .inner;
                });
            },
        )
    }
    fn click(&mut self, key: &str) {
        for _ in 0..4 {
            self.frame(vec![]);
        }
        let pos = self.probe.widgets[key].center();
        self.frame(vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            self.frame(vec![Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }]);
        }
    }
}

#[test]
fn boolean_dropdown_explicit_choices_cancel_and_disabled_work_at_both_dpis_and_themes() {
    for dark in [false, true] {
        for dpi in [1., 2.] {
            let ctx = egui::Context::default();
            rn_network_viewer::desktop_support::apply(&ctx, &Default::default());
            ctx.set_visuals(if dark {
                egui::Visuals::dark()
            } else {
                egui::Visuals::light()
            });
            ctx.set_pixels_per_point(dpi);
            let mut h = Harness {
                ctx,
                value: false,
                enabled: true,
                probe: Default::default(),
                changed: false,
            };
            h.frame(vec![]);
            h.frame(vec![]);
            h.click("setting");
            assert!(
                !h.value && !h.changed,
                "Opening must not change the setting"
            );
            assert!(h.probe.widgets.contains_key("setting:on"));
            h.frame(vec![Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }]);
            h.frame(vec![]);
            assert!(!h.value && !h.changed);
            assert!(!h.probe.widgets.contains_key("setting-popup"));
            h.click("setting");
            h.click("setting:on");
            assert!(h.value && h.changed);
            h.frame(vec![]);
            h.click("setting");
            h.click("setting:on");
            assert!(
                h.value && !h.changed,
                "Selecting the current state is a no-op"
            );
            h.frame(vec![]);
            h.click("setting");
            h.click("setting:off");
            assert!(!h.value && h.changed);
            h.enabled = false;
            h.frame(vec![]);
            h.click("setting");
            assert!(!h.value && !h.changed);
            assert!(!h.probe.widgets.contains_key("setting-popup"));
        }
    }
}
