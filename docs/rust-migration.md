# React Native Viewer → Rust

Migration completed in the existing `rn_network_viewer` repository on 2026-12-07. The Flutter Rust source and the React Native SDK were read without modifying either repository. The source snapshot records hashes from the Flutter Rust working tree, including its existing local edits, in `rust-source-snapshot.json`.

## Implementation

The app now starts from `src/main.rs` with Rust/eframe. Shared Network/Console tables and inspectors, JSON/Tree, search, image/form/color views, cURL, export, themes, VI/EN, preferences, notifications, diagnostics, resource sampling, MCP and updater implementations were copied from Flutter Network Viewer Rust. Twenty-two source modules are identical after branding substitutions; the remaining changes cover capture compatibility, RN connection UI/host, branding/help, preferences and JS console presentation. Legacy Dart VM library modules and their regression tests remain available for reference; production `DesktopApp` uses only the React Native server.

`src/rn_server.rs` replaces VM discovery/polling with an SDK-compatible push listener. Android and iOS use the same schema version 1 envelope. Request IDs are scoped to SDK sessions, completions update pending rows, reconnect preserves data, socket presence is independent of retained history, and malformed/oversized messages cannot reach the store. Socket workers use bounded queues, cancellable shutdown and per-client limits. Accepted sockets explicitly reset nonblocking mode before TLS/WebSocket handshakes; a delayed-handshake regression covers macOS descriptor inheritance.

Connection options provide pairing, private IPv4/CIDR, optional TLS, redaction/capture settings and generated `bootRNNetworkDebugger` setup. TLS is tested with a temporary CA and real trusted WSS handshake. Changing redaction/capture settings requires reloading the SDK's boot configuration. JS console text does not strip literal `flutter:` prefixes.

Old Flutter desktop sources and Flutter workflows were removed. Cargo CI packages three targets, signs feeds using the existing secret names, and prepares a draft. Version 0.2.0/build 9, `RN Network Viewer`, macOS bundle ID, Windows AppId/executable/install directory, original icons, both update public keys and all three original latest-release appcast URLs are retained.

## Verification

- 414 Rust tests passed, 0 failed, 0 ignored, including 14 React Native transport/host tests, input-driven UI tests, MCP/HTTP and inherited shared-tool regressions.
- 38 Python release/signature/integrity/identity tests passed.
- 45 existing React Native SDK JavaScript tests passed; SDK source was unchanged.
- `cargo fmt --check`, `cargo clippy --all-targets --locked --offline -- -D warnings`, and `git diff --check` passed.
- All-target Windows MSVC cross-check passed on macOS. Windows linking/installer execution and native GUI acceptance require a Windows runner.
- A production native macOS host accepted SDK envelopes through actual WebSocket, displayed 3 requests and 1 structured console log, and exported the capture. Screenshot: `screenshots/rust-network.png`. Reproduce with `cargo run --locked --example rn_native_smoke -- /tmp/rnv-smoke`.
- macOS ARM64 and Intel release ZIPs built locally, architecture checks and ad-hoc bundle signature verification passed. Both packages retain the old bundle name, identifier, icons and Sparkle public key. Generated package/checksum files are under `dist/` and are ignored by Git.

Local verification logs are under ignored `docs/artifacts/migration/`. These results prove local transport, rendering, metadata and packaging; they do not prove a full installed-app update. No release was uploaded or published. Publish signed stable/latest artifacts through the existing repository to make old installations discover the Rust version. Real Android/iOS device capture, device-specific LAN trust setup, installed-app replacement on both OSes, notarization and Authenticode remain release acceptance checks.
