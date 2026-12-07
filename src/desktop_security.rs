//! Security settings share the capture connection draft with SDK setup.
use crate::{
    desktop::{Action, UiProbe},
    desktop_support::{NoticeKind, Notifications, copy, tr},
    rn_server::ServerConfig,
    settings::AppSettings,
};
use eframe::egui;

#[derive(Default)]
pub struct SecurityUi {
    pub addresses: Vec<String>,
    loaded: bool,
    last_lan_address: String,
    show_pairing_token: bool,
    show_mcp_token: bool,
}
impl SecurityUi {
    pub fn hide_tokens(&mut self) {
        self.show_pairing_token = false;
        self.show_mcp_token = false;
    }
    fn refresh(&mut self, ui: &egui::Ui, notices: &mut Notifications) {
        self.loaded = true;
        match crate::security::private_ipv4_addresses() {
            Ok(addresses) => {
                self.addresses = addresses.into_iter().map(|ip| ip.to_string()).collect()
            }
            Err(_) => {
                self.addresses.clear();
                notices.show(
                    NoticeKind::Error,
                    tr(
                        ui.ctx(),
                        "Could not list LAN addresses. Refresh and try again.",
                    ),
                    false,
                );
            }
        }
    }
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        settings: &mut AppSettings,
        config: &mut ServerConfig,
        notices: &mut Notifications,
        probe: &mut UiProbe,
        actions: &mut Vec<Action>,
    ) {
        let ctx = ui.ctx().clone();
        if !self.loaded {
            self.last_lan_address = settings.preferred_lan_address().to_owned();
            self.refresh(ui, notices);
        }
        let mut lan = config.bind_address != "127.0.0.1";
        if probe
            .record(
                "security-lan",
                super::desktop_support::settings_switch(
                    ui,
                    &mut lan,
                    Some(&tr(&ctx, "Allow LAN connections")),
                ),
            )
            .changed()
        {
            if lan {
                config.bind_address = if self.addresses.contains(&self.last_lan_address) {
                    self.last_lan_address.clone()
                } else {
                    self.addresses.first().cloned().unwrap_or_default()
                };
            } else {
                self.last_lan_address = config.bind_address.clone();
                config.bind_address = "127.0.0.1".into();
            }
        }
        if lan {
            ui.add_space(8.);
            if self.addresses.is_empty() {
                ui.label(tr(
                    &ctx,
                    "No private IPv4 address is available. Connect to a LAN and refresh.",
                ));
            } else {
                let mut labels: Vec<_> = self
                    .addresses
                    .iter()
                    .enumerate()
                    .map(|(i, ip)| (format!("security-address:{i}"), ip.clone()))
                    .collect();
                if !self.addresses.contains(&config.bind_address) {
                    labels.insert(
                        0,
                        (
                            "security-address:unavailable".into(),
                            config.bind_address.clone(),
                        ),
                    );
                }
                let options: Vec<_> = labels
                    .iter()
                    .map(|(key, ip)| (key.as_str(), ip.as_str()))
                    .collect();
                let selected = labels
                    .iter()
                    .position(|(_, ip)| ip == &config.bind_address)
                    .unwrap_or(0);
                let title = tr(&ctx, "LAN address");
                let narrow = ui.available_width() < 500.;
                if narrow {
                    ui.label(&title);
                }
                if let Some(index) = crate::vintage::dropdown_row(
                    ui,
                    probe,
                    "security-address",
                    if narrow { "" } else { &title },
                    &options,
                    selected,
                ) {
                    config.bind_address = labels[index].1.clone();
                }
                if !self.addresses.contains(&config.bind_address) {
                    ui.label(tr(
                        &ctx,
                        "The selected LAN address is no longer assigned to this computer.",
                    ));
                }
            }
            if probe
                .record(
                    "security-refresh",
                    security_button(ui, tr(&ctx, "Refresh LAN addresses")),
                )
                .clicked()
            {
                self.refresh(ui, notices);
            }
            ui.add_space(8.);
            ui.label(tr(&ctx, "LAN subnet (required for LAN)"));
            probe.record(
                "security-subnet",
                ui.add(
                    egui::TextEdit::singleline(&mut config.lan_cidr)
                        .hint_text("192.168.1.0/24")
                        .desired_width(f32::INFINITY),
                ),
            );
        }
        ui.add_space(12.);
        probe.record(
            "security-redact",
            super::desktop_support::settings_switch(
                ui,
                &mut config.redact_sensitive_data,
                Some(&tr(&ctx, "Hide sensitive data")),
            ),
        );
        probe.record(
            "security-limit",
            super::desktop_support::settings_switch(
                ui,
                &mut config.limit_capture,
                Some(&tr(&ctx, "Limit capture")),
            ),
        );
        ui.add_space(8.);
        ui.label(tr(&ctx,"Redaction hides sensitive values in the SDK. Capture limits bound payload size, event rate and retained history."));
        ui.add_space(16.);
        ui.separator();
        ui.add_space(12.);
        ui.label(tr(&ctx, "Pairing token"));
        probe.record(
            "security-token",
            ui.add(
                egui::TextEdit::singleline(&mut config.token)
                    .password(!self.show_pairing_token)
                    .desired_width(f32::INFINITY),
            ),
        );
        if probe
            .record(
                "security-show-token",
                ui.checkbox(&mut self.show_pairing_token, tr(&ctx, "Show pairing token")),
            )
            .changed()
        {
            ctx.request_repaint();
        }
        ui.horizontal_wrapped(|ui| {
            if probe
                .record(
                    "security-default-token",
                    security_button(ui, tr(&ctx, "Use default token")),
                )
                .clicked()
            {
                config.token = crate::rn_server::DEFAULT_TOKEN.into();
            }
            if probe
                .record(
                    "security-rotate-token",
                    security_button(ui, tr(&ctx, "Create new pairing token")),
                )
                .clicked()
            {
                match crate::security::create_token() {
                    Ok(token) => {
                        config.token = token;
                        self.show_pairing_token = false;
                    }
                    Err(_) => {
                        notices.show(
                            NoticeKind::Error,
                            tr(&ctx, "Could not generate a secure token."),
                            false,
                        );
                    }
                }
            }
        });
        ui.add_space(12.);
        ui.label(tr(&ctx, "MCP token"));
        let mut mcp_token = settings.mcp_token().to_owned();
        probe.record(
            "security-mcp-token",
            ui.add(
                egui::TextEdit::singleline(&mut mcp_token)
                    .password(!self.show_mcp_token)
                    .interactive(false)
                    .desired_width(f32::INFINITY),
            ),
        );
        probe.record(
            "security-show-mcp-token",
            ui.checkbox(&mut self.show_mcp_token, tr(&ctx, "Show MCP token")),
        );
        if probe
            .record(
                "security-rotate-mcp-token",
                security_button(ui, tr(&ctx, "Reset MCP token")),
            )
            .clicked()
        {
            match crate::security::create_token()
                .map_err(crate::settings::SettingsError::from)
                .and_then(|token| settings.set_mcp_token(&token))
            {
                Ok(()) => {
                    self.show_mcp_token = false;
                    actions.push(Action::RetryMcp);
                    notices.show(NoticeKind::Success,tr(&ctx,"MCP token reset. Copy MCP setup again; old credentials no longer work."),false);
                }
                Err(_) => {
                    notices.show(
                        NoticeKind::Error,
                        tr(&ctx, "Could not save MCP token."),
                        false,
                    );
                }
            }
        }
        ui.add_space(8.);
        ui.label(tr(&ctx,"MCP uses a separate bearer token. Resetting it restarts MCP and invalidates existing client credentials."));
        ui.add_space(16.);
        let pending = config != &settings.viewer_config();
        if pending {
            ui.label(tr(
                &ctx,
                "Changes are pending. Apply and restart before copying SDK setup.",
            ));
        }
        ui.horizontal_wrapped(|ui| {
            if probe
                .record(
                    "security-apply",
                    security_button(ui, tr(&ctx, "Apply & restart")),
                )
                .clicked()
            {
                let validation = config.validate().and_then(|_| {
                    if lan {
                        let assigned = crate::security::private_ipv4_addresses().map_err(|_| {
                            "Could not list LAN addresses. Refresh and try again.".to_owned()
                        })?;
                        if !assigned
                            .iter()
                            .any(|ip| ip.to_string() == config.bind_address)
                        {
                            return Err(
                                "The selected LAN address is no longer assigned to this computer."
                                    .into(),
                            );
                        }
                    }
                    Ok(())
                });
                match validation {
                    Ok(()) => match settings.set_viewer_config(config) {
                        Ok(()) => actions.push(Action::ApplySecurity),
                        Err(_) => {
                            notices.show(
                                NoticeKind::Error,
                                tr(&ctx, "Settings save failed"),
                                false,
                            );
                        }
                    },
                    Err(error) => {
                        notices.show(NoticeKind::Error, tr(&ctx, &error), false);
                    }
                }
            }
            if probe
                .record(
                    "security-copy-sdk-setup",
                    security_button(ui, tr(&ctx, "Copy SDK setup")),
                )
                .clicked()
            {
                if pending {
                    ctx.copy_text(settings.viewer_config().setup_code());
                    notices.show(
                        NoticeKind::Warning,
                        tr(
                            &ctx,
                            "Copied the applied SDK setup. Apply pending changes and copy again.",
                        ),
                        false,
                    );
                } else {
                    copy(&ctx, settings.viewer_config().setup_code());
                }
            }
        });
        ui.add_space(8.);
        ui.label(tr(&ctx,"After applying changes, copy SDK setup into your app and reload it. Previously redacted data cannot be restored."));
    }
}

fn security_button(ui: &mut egui::Ui, label: String) -> egui::Response {
    crate::vintage::hover_action(ui, |ui, _| {
        ui.add(
            egui::Button::new(label)
                .wrap()
                .corner_radius(crate::desktop_style::BUTTON_RADIUS),
        )
    })
}
