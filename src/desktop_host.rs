//! Native host: nonblocking discovery tick and renderer action dispatch.
use crate::diagnostics::{Diagnostics, Event};
use crate::resources::{ResourceUsage, sample_process_memory};
use crate::{
    desktop::{Action, DesktopUi, ShellStatus},
    settings::AppSettings,
};
use eframe::egui;
use std::time::{Duration, Instant};
pub struct DesktopApp {
    pub ui: DesktopUi,
    pub capture: crate::rn_server::ViewerServer,
    pub mcp: crate::mcp::McpServer,
    pub diagnostics: Diagnostics,
    pub updater: crate::updater::Updater<crate::updater::NativeBackend>,
    pub resources: ResourceUsage<fn() -> std::io::Result<u64>>,
    last_state: Option<(usize, bool, bool, bool)>,
    started: Instant,
    updates_started: bool,
}
impl DesktopApp {
    pub fn new(settings: AppSettings) -> Self {
        Self::with_diagnostics(settings, Diagnostics::desktop_directory())
    }
    pub fn with_diagnostics(mut settings: AppSettings, directory: std::path::PathBuf) -> Self {
        let mut diagnostics = Diagnostics::new(directory, crate::diagnostics::FILE_BYTES);
        diagnostics.record(Event::AppStarted, 0);
        let credential_error = settings.ensure_mcp_token().err();
        let mut capture = crate::rn_server::ViewerServer::new();
        let _ = capture.start(settings.viewer_config());
        let mut resources =
            ResourceUsage::new(sample_process_memory as fn() -> std::io::Result<u64>);
        resources.tick(0);
        let mut ui = DesktopUi::new(settings);
        if credential_error.is_some() {
            ui.notifications.show(
                crate::desktop_support::NoticeKind::Error,
                crate::desktop_support::tr_language(
                    &ui.settings.values().language_code,
                    "Could not prepare MCP credentials. Reset the MCP token in Security settings.",
                ),
                false,
            );
        }
        Self {
            updater: crate::updater::Updater::desktop(),
            diagnostics,
            resources,
            last_state: None,
            ui,
            capture,
            mcp: Default::default(),
            started: Instant::now(),
            updates_started: false,
        }
    }
    pub fn tick(&mut self, now: u64) {
        self.updater.tick(now);
        self.ui.support.updates = self.updater.view();
        self.capture.tick(now);
        self.resources.tick(now);
        self.ui.memory_bytes = self.resources.memory_bytes();
        let state = (
            self.capture
                .store()
                .sessions()
                .keys()
                .filter(|id| self.capture.is_online(id))
                .count(),
            self.capture.busy(),
            self.capture.searching(),
            self.capture.last_error().is_some(),
        );
        if self.last_state != Some(state) {
            self.diagnostics.record(
                Event::ConnectionState {
                    online: state.0,
                    busy: state.1,
                    searching: state.2,
                    failed: state.3,
                },
                now,
            );
            self.last_state = Some(state);
        }
        self.diagnostics.poll(now);
    }
    pub fn dispatch(&mut self, action: Action, now: u64) {
        let event = match &action {
            Action::StartScan => Some(Event::CaptureStarted { automatic: false }),
            Action::StopScan => Some(Event::DiscoveryStopped),
            Action::Connect(_) | Action::SelectTarget(_) => Some(Event::ConnectionAttempt),
            Action::SetPaused(paused) => Some(Event::PauseChanged { paused: *paused }),
            Action::Clear => Some(Event::CaptureCleared),
            Action::RetryMcp | Action::CheckUpdates => None,
            Action::ApplySecurity => Some(Event::ConnectionAttempt),
        };
        if let Some(event) = event {
            self.diagnostics.record(event, now);
        }
        match action {
            Action::CheckUpdates => self.updater.check(false, now),
            Action::RetryMcp => self.mcp.configure(
                self.ui.settings.values().mcp_enabled && self.ui.settings.mcp_token_ready(),
                self.ui.settings.values().mcp_port as u16,
                self.ui.settings.mcp_token(),
                true,
            ),
            Action::ApplySecurity => {
                let previous = self.capture.config().clone();
                let config = self.ui.settings.viewer_config();
                match self.capture.start(config) {
                    Ok(()) => {
                        self.ui.set_server_config(self.capture.config().clone());
                        let message = crate::desktop_support::tr_language(
                            &self.ui.settings.values().language_code,
                            "Security settings applied. Copy SDK setup and reload your app.",
                        );
                        self.ui.notifications.show(
                            crate::desktop_support::NoticeKind::Success,
                            message,
                            false,
                        );
                    }
                    Err(error) => {
                        let restored = self.ui.settings.set_viewer_config(&previous).is_ok();
                        if !self.capture.running() {
                            let _ = self.capture.start(previous);
                        }
                        self.ui.notifications.show(
                            crate::desktop_support::NoticeKind::Error,
                            if restored {
                                error
                            } else {
                                format!("{error}. Could not restore the previous saved settings.")
                            },
                            false,
                        );
                    }
                }
            }
            Action::StartScan => {
                let _ = self.capture.start(self.ui.server_config.clone());
            }
            Action::StopScan => self.capture.stop(),
            Action::SelectTarget(_) => {}
            Action::Connect(uri) => {
                let result = self
                    .ui
                    .server_config
                    .with_url(&uri)
                    .and_then(|config| self.capture.start(config));
                if let Err(error) = result {
                    self.ui.notifications.show(
                        crate::desktop_support::NoticeKind::Error,
                        error,
                        false,
                    );
                    self.diagnostics.record(Event::ConnectionFailed, now);
                } else {
                    let config = self.capture.config().clone();
                    self.ui.set_server_config(config.clone());
                    if let Err(e) = self.ui.settings.set_viewer_config(&config) {
                        eprintln!("{e}");
                    }
                }
            }
            Action::SetPaused(paused) => self.capture.set_paused(paused),
            Action::Clear => self.capture.clear(now),
        }
    }
}
impl Drop for DesktopApp {
    fn drop(&mut self) {
        self.resources.stop();
        self.diagnostics.record(
            Event::AppStopped,
            self.started.elapsed().as_millis().min(u64::MAX as u128) as u64,
        );
        self.diagnostics.shutdown();
    }
}
impl eframe::App for DesktopApp {
    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        visuals.panel_fill.to_normalized_gamma_f32()
    }
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let now = self.started.elapsed().as_millis().min(u64::MAX as u128) as u64;
        if !self.updates_started {
            self.updates_started = true;
            self.updater.check(true, now);
        }
        self.tick(now);
        if cfg!(windows) && self.updater.status == crate::updater::Status::Installing {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        let status = ShellStatus {
            searching: self.capture.searching(),
            busy: self.capture.busy(),
            targets: vec![],
            online: self
                .capture
                .store()
                .sessions()
                .keys()
                .filter(|id| self.capture.is_online(id))
                .cloned()
                .collect(),
            error: self.capture.last_error().map(ToString::to_string),
        };
        self.mcp.configure(
            self.ui.settings.values().mcp_enabled && self.ui.settings.mcp_token_ready(),
            self.ui.settings.values().mcp_port as u16,
            self.ui.settings.mcp_token(),
            false,
        );
        self.mcp.poll(self.capture.store(), &status.online);
        self.ui.support.mcp_status = self.mcp.status();
        for action in self.ui.show(ctx, self.capture.store(), &status) {
            self.dispatch(action, now);
        }
        ctx.request_repaint_after(Duration::from_millis(50));
    }
}
