//! Native smoke: production host + actual SDK WebSocket + renderer screenshot.
use eframe::egui::{self, Event};
use rn_network_viewer::{desktop_host::DesktopApp, rn_server::ServerConfig, settings::AppSettings};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
struct Smoke {
    app: DesktopApp,
    output: PathBuf,
    started: Instant,
    frames: usize,
    screenshot: bool,
}
impl eframe::App for Smoke {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.app.update(ctx, frame);
        self.frames += 1;
        assert!(
            self.started.elapsed() < Duration::from_secs(20),
            "native SDK capture timed out"
        );
        if !self.screenshot && self.frames > 12 && self.app.capture.store().network().len() == 3 {
            assert_eq!(self.app.capture.store().logs().len(), 1);
            assert_eq!(self.app.ui.probe.requests.len(), 3);
            self.app.ui.selected_request = Some(("ios-session-1".into(), "fetch-1".into()));
            if self.frames > 20 {
                self.screenshot = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            }
        }
        for event in ctx.input(|i| i.events.clone()) {
            if let Event::Screenshot { image, .. } = event {
                image::save_buffer(
                    self.output.join("network.png"),
                    image.as_raw(),
                    image.width() as u32,
                    image.height() as u32,
                    image::ColorType::Rgba8,
                )
                .unwrap();
                std::fs::write(
                    self.output.join("capture.json"),
                    serde_json::to_vec_pretty(&self.app.capture.store().export()).unwrap(),
                )
                .unwrap();
                println!(
                    "PASS native React Native SDK push → production host → Network inspector: 3 requests, 1 structured console log"
                );
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        ctx.request_repaint_after(Duration::from_millis(20));
    }
}
fn main() -> eframe::Result {
    use tungstenite::{Message, client::IntoClientRequest};
    let output = PathBuf::from(std::env::args().nth(1).expect("output directory"));
    std::fs::create_dir_all(&output).unwrap();
    let mut settings = AppSettings::default();
    settings
        .set_viewer_config(&ServerConfig {
            port: 0,
            ..Default::default()
        })
        .unwrap();
    let app = DesktopApp::with_diagnostics(settings, output.join("diagnostics"));
    let config = app.capture.config().clone();
    let sender = std::thread::spawn(move || {
        let mut request = config.url().into_client_request().unwrap();
        request.headers_mut().insert(
            "authorization",
            format!("Bearer {}", config.token).parse().unwrap(),
        );
        let (mut socket, _) = tungstenite::connect(request).unwrap();
        socket
            .send(Message::Text(
                include_str!("../tests/fixtures/rn_sdk_envelope.json").into(),
            ))
            .unwrap();
        std::thread::sleep(Duration::from_secs(3));
        let _ = socket.close(None);
    });
    let result = eframe::run_native(
        "RN Network Viewer",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([1360., 860.]),
            ..Default::default()
        },
        Box::new(move |_| {
            Ok(Box::new(Smoke {
                app,
                output,
                started: Instant::now(),
                frames: 0,
                screenshot: false,
            }))
        }),
    );
    sender.join().unwrap();
    result
}
