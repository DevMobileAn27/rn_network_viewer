use rn_network_viewer::{
    capture::CaptureStore,
    rn_server::{DEFAULT_TOKEN, ServerConfig, ViewerServer},
};
use serde_json::{Value, json};
use std::{
    net::TcpStream,
    thread,
    time::{Duration, Instant},
};
use tungstenite::{Message, WebSocket, client::IntoClientRequest};
fn server() -> ViewerServer {
    let mut server = ViewerServer::new();
    server
        .start(ServerConfig {
            port: 0,
            ..Default::default()
        })
        .unwrap();
    server
}
fn connect(server: &ViewerServer) -> WebSocket<tungstenite::stream::MaybeTlsStream<TcpStream>> {
    let mut request = server.endpoint().unwrap().into_client_request().unwrap();
    request.headers_mut().insert(
        "authorization",
        format!("Bearer {}", server.config().token).parse().unwrap(),
    );
    let (socket, response) = tungstenite::connect(request).unwrap();
    assert!(!response.headers().contains_key("sec-websocket-extensions"));
    socket
}
fn wait(server: &mut ViewerServer, done: impl Fn(&ViewerServer) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        server.tick(0);
        if done(server) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "server did not reach expected state"
        );
        thread::sleep(Duration::from_millis(10));
    }
}
fn fixture() -> Value {
    serde_json::from_str(include_str!("fixtures/rn_sdk_envelope.json")).unwrap()
}
fn push(socket: &mut WebSocket<tungstenite::stream::MaybeTlsStream<TcpStream>>, value: Value) {
    socket
        .send(Message::Text(value.to_string().into()))
        .unwrap();
}
#[test]
fn sdk_fixture_push_preserves_request_phases_structured_console_and_export() {
    let mut server = server();
    let mut socket = connect(&server);
    push(&mut socket, fixture());
    wait(&mut server, |s| s.store().network().len() == 3);
    let store = server.store();
    assert_eq!(store.logs().len(), 1);
    let request = &store.network()[&("ios-session-1".into(), "fetch-1".into())];
    assert_eq!(request.status(), Some(201));
    assert!(request.curl().contains("POST"));
    assert_eq!(
        store.logs()[0].event["args"][1]["value"]["customer"]["name"],
        "An"
    );
    assert!(server.is_online("ios-session-1"));
    assert_eq!(store.export()["format"], "rn_network_viewer");
    socket.close(None).unwrap();
    drop(socket);
    wait(&mut server, |s| !s.is_online("ios-session-1"));
    assert_eq!(server.store().network().len(), 3);
}
#[test]
fn android_ios_and_reconnect_keep_session_scoped_ids() {
    let mut server = server();
    let mut ios = connect(&server);
    let mut android = connect(&server);
    push(&mut ios, fixture());
    let mut value = fixture();
    value["session"]["id"] = json!("android-session");
    value["session"]["platform"] = json!("android");
    push(&mut android, value);
    wait(&mut server, |s| s.store().network().len() == 6);
    drop(ios);
    wait(&mut server, |s| !s.is_online("ios-session-1"));
    let mut ios = connect(&server);
    push(&mut ios, fixture());
    wait(&mut server, |s| s.is_online("ios-session-1"));
    assert_eq!(server.store().network().len(), 6);
}
#[test]
fn missing_wrong_auth_browser_origin_host_and_path_are_rejected() {
    let server = server();
    for case in 0..5 {
        let mut request = server.endpoint().unwrap().into_client_request().unwrap();
        if case != 0 {
            request.headers_mut().insert(
                "authorization",
                format!("Bearer {}", if case == 1 { "wrong" } else { DEFAULT_TOKEN })
                    .parse()
                    .unwrap(),
            );
        }
        if case == 2 {
            request
                .headers_mut()
                .insert("origin", "http://localhost".parse().unwrap());
        }
        if case == 3 {
            request
                .headers_mut()
                .insert("host", "attacker.invalid".parse().unwrap());
        }
        if case == 4 {
            *request.uri_mut() = server
                .endpoint()
                .unwrap()
                .replace("/rnv/network", "/wrong")
                .parse()
                .unwrap();
        }
        assert!(tungstenite::connect(request).is_err(), "case {case}");
    }
}
#[test]
fn socket_cannot_change_session_and_invalid_payloads_close_after_three() {
    let mut server = server();
    let mut socket = connect(&server);
    push(&mut socket, fixture());
    wait(&mut server, |s| s.is_online("ios-session-1"));
    let mut other = fixture();
    other["session"]["id"] = json!("hijacked");
    push(&mut socket, other);
    wait(&mut server, |s| s.connections() == 0);
    assert!(!server.store().sessions().contains_key("hijacked"));
    let mut socket = connect(&server);
    for _ in 0..3 {
        push(&mut socket, json!({"sdk":{"schemaVersion":2}}));
    }
    wait(&mut server, |s| {
        s.invalid_messages == 3 && s.connections() == 0
    });
}
#[test]
fn clear_pause_and_resume_apply_to_live_push() {
    let mut server = server();
    let mut socket = connect(&server);
    server.set_paused(true);
    push(&mut socket, fixture());
    wait(&mut server, |s| {
        s.store().statistics.ignored_while_paused == 6
    });
    assert!(server.store().network().is_empty());
    server.set_paused(false);
    push(&mut socket, fixture());
    wait(&mut server, |s| s.store().network().len() == 3);
    server.clear(0);
    assert!(server.store().network().is_empty());
    assert!(server.is_online("ios-session-1"));
    push(&mut socket, fixture());
    wait(&mut server, |s| s.store().network().len() == 3);
}
#[test]
fn limits_reject_large_batches_but_unlimited_retains_more_than_budget() {
    let mut server = server();
    let mut socket = connect(&server);
    let mut value = fixture();
    value["events"] = Value::Array(vec![value["events"][2].clone(); 101]);
    push(&mut socket, value.clone());
    wait(&mut server, |s| s.invalid_messages == 1);
    assert!(server.store().logs().is_empty());
    drop(socket);
    let mut config = server.config().clone();
    config.limit_capture = false;
    server.start(config).unwrap();
    let mut socket = connect(&server);
    push(&mut socket, value);
    wait(&mut server, |s| s.store().logs().len() == 101);
    let mut store = CaptureStore::new(1, 64);
    store.set_limit_capture(false);
    store.ingest(&fixture()).unwrap();
    assert_eq!(store.network().len(), 3);
    store.set_limit_capture(true);
    assert!(store.retained_bytes() <= 64);
}
#[test]
fn connection_limit_and_stop_release_socket_workers_and_port() {
    let mut server = server();
    let address = format!("127.0.0.1:{}", server.config().port);
    let sockets = (0..8).map(|_| connect(&server)).collect::<Vec<_>>();
    wait(&mut server, |s| s.connections() == 8);
    let mut request = server.endpoint().unwrap().into_client_request().unwrap();
    request.headers_mut().insert(
        "authorization",
        format!("Bearer {DEFAULT_TOKEN}").parse().unwrap(),
    );
    assert!(tungstenite::connect(request).is_err());
    let start = Instant::now();
    server.stop();
    assert!(start.elapsed() < Duration::from_secs(2));
    assert_eq!(server.connections(), 0);
    let listener = std::net::TcpListener::bind(address).unwrap();
    drop(listener);
    drop(sockets);
}
#[test]
fn private_lan_tls_and_setup_configuration_match_sdk() {
    let config = ServerConfig::default();
    assert_eq!(config.port, 38940);
    assert_eq!(config.token, DEFAULT_TOKEN);
    assert!(config.setup_code().contains("bootRNNetworkDebugger"));
    assert!(config.setup_code().contains("VIEWER_TOKEN"));
    for (address, cidr, valid) in [
        ("0.0.0.0", "192.168.1.0/24", false),
        ("8.8.8.8", "8.0.0.0/8", false),
        ("192.168.1.5", "", false),
        ("192.168.1.5", "192.168.1.0/24", true),
        ("192.168.1.5", "192.168.2.0/24", false),
        ("172.16.0.2", "172.0.0.0/8", false),
    ] {
        assert_eq!(
            ServerConfig {
                bind_address: address.into(),
                lan_cidr: cidr.into(),
                ..config.clone()
            }
            .validate()
            .is_ok(),
            valid
        );
    }
    assert!(
        ServerConfig {
            tls_certificate: "cert.pem".into(),
            ..config
        }
        .validate()
        .is_err()
    );
}
#[test]
fn listener_conflict_is_visible_and_retry_succeeds() {
    let blocker = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = blocker.local_addr().unwrap().port();
    let mut server = ViewerServer::new();
    let config = ServerConfig {
        port,
        ..Default::default()
    };
    assert!(server.start(config.clone()).is_err());
    assert!(server.last_error().is_some());
    drop(blocker);
    server.start(config).unwrap();
    assert!(server.last_error().is_none());
}
#[test]
fn connection_settings_persist_without_changing_app_preferences() {
    use rn_network_viewer::settings::AppSettings;
    let mut settings =
        AppSettings::from_preferences(json!({"languageCode":"vi","themeMode":"dark"}));
    let config = ServerConfig {
        port: 39876,
        limit_capture: false,
        ..Default::default()
    };
    settings.set_viewer_config(&config).unwrap();
    assert_eq!(settings.viewer_config(), config);
    assert_eq!(settings.values().language_code, "vi");
}

#[test]
fn production_host_feeds_the_renderer_and_mcp_from_sdk_push() {
    use rn_network_viewer::{
        desktop::{Action, ShellStatus},
        desktop_host::DesktopApp,
        settings::AppSettings,
    };
    let dir = std::env::temp_dir().join(format!("rnv-sdk-host-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.json");
    let mut settings = AppSettings::load(&path).unwrap();
    settings
        .set_viewer_config(&ServerConfig {
            port: 0,
            ..Default::default()
        })
        .unwrap();
    let mut app = DesktopApp::with_diagnostics(settings, dir.join("diagnostics"));
    let mut socket = connect(&app.capture);
    push(&mut socket, fixture());
    wait(&mut app.capture, |s| s.store().network().len() == 3);
    let online = std::collections::HashSet::from(["ios-session-1".to_string()]);
    let summary = rn_network_viewer::mcp::query(
        app.capture.store(),
        &online,
        "get_capture_summary",
        &json!({}),
    )
    .unwrap();
    assert!(summary.to_string().contains("3"));
    let ctx = eframe::egui::Context::default();
    for _ in 0..3 {
        let _ = ctx.run(
            eframe::egui::RawInput {
                screen_rect: Some(eframe::egui::Rect::from_min_size(
                    eframe::egui::Pos2::ZERO,
                    eframe::egui::vec2(1360., 860.),
                )),
                ..Default::default()
            },
            |ctx| {
                app.ui.show(
                    ctx,
                    app.capture.store(),
                    &ShellStatus {
                        online: online.clone(),
                        ..Default::default()
                    },
                );
            },
        );
    }
    assert_eq!(app.ui.probe.requests.len(), 3);
    app.ui.server_config = app.capture.config().clone();
    app.dispatch(Action::Connect(app.capture.config().url()), 0);
    let restored = AppSettings::load(path).unwrap();
    assert_eq!(restored.viewer_config(), *app.capture.config());
    app.dispatch(Action::StopScan, 0);
    assert!(!app.capture.running());
    app.dispatch(Action::StartScan, 0);
    assert!(app.capture.running());
    drop(socket);
    drop(app);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn javascript_console_preserves_literal_flutter_prefixes() {
    let mut value = fixture();
    value["events"] =
        json!([{"source":"js.console","message":"flutter: user text\n\u{1b}[31mred\u{1b}[0m"}]);
    let mut store = CaptureStore::default();
    store.ingest(&value).unwrap();
    assert_eq!(store.logs()[0].display_message(), "flutter: user text\nred");
}

#[cfg(target_os = "macos")]
#[test]
fn wss_accepts_sdk_push_with_a_trusted_local_certificate() {
    use std::process::Command;
    let dir = std::env::temp_dir().join(format!("rnv-wss-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let config = dir.join("openssl.cnf");
    let cert = dir.join("cert.pem");
    let key = dir.join("key.pem");
    let pkcs8 = dir.join("pkcs8.pem");
    std::fs::write(&config,"[req]\nprompt=no\ndistinguished_name=dn\nx509_extensions=ext\n[dn]\nCN=localhost\n[ext]\nsubjectAltName=IP:127.0.0.1\nbasicConstraints=critical,CA:TRUE\nkeyUsage=digitalSignature,keyEncipherment,keyCertSign\nextendedKeyUsage=serverAuth\n").unwrap();
    let generated = Command::new("openssl")
        .args([
            "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "1", "-config",
        ])
        .arg(&config)
        .arg("-keyout")
        .arg(&key)
        .arg("-out")
        .arg(&cert)
        .output()
        .unwrap();
    assert!(generated.status.success(), "certificate generation failed");
    assert!(
        Command::new("openssl")
            .args(["pkcs8", "-topk8", "-nocrypt", "-in"])
            .arg(&key)
            .arg("-out")
            .arg(&pkcs8)
            .output()
            .unwrap()
            .status
            .success()
    );
    let mut server = ViewerServer::new();
    server
        .start(ServerConfig {
            port: 0,
            tls_certificate: cert.to_string_lossy().into(),
            tls_private_key: pkcs8.to_string_lossy().into(),
            ..Default::default()
        })
        .unwrap();
    let root = native_tls::Certificate::from_pem(&std::fs::read(&cert).unwrap()).unwrap();
    let connector = native_tls::TlsConnector::builder()
        .add_root_certificate(root)
        .build()
        .unwrap();
    let stream = TcpStream::connect(("127.0.0.1", server.config().port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let mut request = server.endpoint().unwrap().into_client_request().unwrap();
    request.headers_mut().insert(
        "authorization",
        format!("Bearer {DEFAULT_TOKEN}").parse().unwrap(),
    );
    let (mut socket, _) = tungstenite::client_tls_with_config(
        request,
        stream,
        None,
        Some(tungstenite::Connector::NativeTls(connector)),
    )
    .unwrap();
    push(&mut socket, fixture());
    wait(&mut server, |s| s.store().network().len() == 3);
    assert!(server.config().setup_code().contains("wss://"));
    server.stop();
    drop(socket);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn delayed_handshake_is_not_dropped_by_nonblocking_listener_inheritance() {
    let mut server = server();
    let stream = TcpStream::connect(("127.0.0.1", server.config().port)).unwrap();
    thread::sleep(Duration::from_millis(80));
    let mut request = server.endpoint().unwrap().into_client_request().unwrap();
    request.headers_mut().insert(
        "authorization",
        format!("Bearer {DEFAULT_TOKEN}").parse().unwrap(),
    );
    let (mut socket, _) = tungstenite::client(request, stream).unwrap();
    socket
        .send(Message::Text(fixture().to_string().into()))
        .unwrap();
    wait(&mut server, |s| s.store().network().len() == 3);
}

#[test]
fn applying_security_restarts_capture_preserves_history_and_rejects_old_token() {
    use rn_network_viewer::{desktop::Action, desktop_host::DesktopApp, settings::AppSettings};
    let dir = std::env::temp_dir().join(format!("rnv-security-host-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.json");
    let mut settings = AppSettings::load(&path).unwrap();
    settings
        .set_viewer_config(&ServerConfig {
            port: 0,
            ..Default::default()
        })
        .unwrap();
    let mut app = DesktopApp::with_diagnostics(settings, dir.join("diagnostics"));
    let old_token = app.capture.config().token.clone();
    let mut socket = connect(&app.capture);
    push(&mut socket, fixture());
    wait(&mut app.capture, |server| {
        server.store().network().len() == 3
    });
    let config = ServerConfig {
        token: rn_network_viewer::security::create_token().unwrap(),
        limit_capture: false,
        redact_sensitive_data: false,
        ..app.capture.config().clone()
    };
    app.ui.settings.set_viewer_config(&config).unwrap();
    app.dispatch(Action::ApplySecurity, 0);
    assert!(app.capture.running());
    assert_eq!(*app.capture.config(), config);
    assert_eq!(app.capture.store().network().len(), 3);
    assert_eq!(AppSettings::load(&path).unwrap().viewer_config(), config);
    let mut request = app
        .capture
        .endpoint()
        .unwrap()
        .into_client_request()
        .unwrap();
    request.headers_mut().insert(
        "authorization",
        format!("Bearer {old_token}").parse().unwrap(),
    );
    assert!(
        matches!(tungstenite::connect(request),Err(tungstenite::Error::Http(response)) if response.status().as_u16()==401)
    );
    drop(connect(&app.capture));
    assert!(
        app.ui
            .server_config
            .setup_code()
            .contains("LIMIT_CAPTURE: false")
    );
    let occupied = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let invalid_restart = ServerConfig {
        port: occupied.local_addr().unwrap().port(),
        ..config.clone()
    };
    app.ui.set_server_config(invalid_restart.clone());
    app.ui.settings.set_viewer_config(&invalid_restart).unwrap();
    app.dispatch(Action::ApplySecurity, 0);
    assert!(app.capture.running());
    assert_eq!(*app.capture.config(), config);
    assert_eq!(AppSettings::load(&path).unwrap().viewer_config(), config);
    assert_eq!(app.ui.server_config, invalid_restart); // Keep the failed draft for correction.

    drop(socket);
    drop(app);
    std::fs::remove_dir_all(dir).unwrap();
}
