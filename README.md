# RN Network Viewer

Native Rust desktop viewer for [`@quocandev27/rn_network_debugger`](https://github.com/DevMobileAn27/rn_network_debugger). The desktop UI and shared tools come from Flutter Network Viewer's Rust implementation: Network and Console inspectors, JSON/Tree, find, image/form/color previews, cURL, capture export, themes, English/Vietnamese, settings, MCP and native updates.

Download from [GitHub Releases](https://github.com/DevMobileAn27/rn_network_viewer/releases/latest).

## Connect a React Native app

1. Install the SDK with `npm install @quocandev27/rn_network_debugger`, then rebuild the native app (run `pod install` for iOS).
2. Open RN Network Viewer. The SDK listener starts at `ws://127.0.0.1:38940/rnv/network`.
3. Open **SDK connection → SDK setup & connection options → Copy SDK setup**. Paste the generated development-only boot code into your app entry point:

```js
if (__DEV__) {
  const {bootRNNetworkDebugger} = require('@quocandev27/rn_network_debugger');
  bootRNNetworkDebugger({
    VIEWER_URL: 'ws://127.0.0.1:38940/rnv/network',
    VIEWER_TOKEN: 'rnv_default_pairing_token_for_local_dev_001',
    REDACT_SENSITIVE_DATA: true,
    LIMIT_CAPTURE: true,
  });
}
```

For the Android emulator, use `10.0.2.2` in the SDK URL. For a physical device, enter the computer's assigned private IPv4 address in the Viewer URL and configure its actual LAN CIDR (for example `192.168.1.0/24`) in connection options. Save & listen, then copy the setup code again. The SDK also supports resolving the host from Metro when an explicit `VIEWER_URL` is omitted.

The Viewer accepts SDK schema version 1 envelopes from Android and iOS. It merges request/response/error/abort by session and request ID and preserves structured console arguments. Reconnecting the same SDK session updates existing requests. Restarting the SDK creates a separate app session. No Dart VM or Metro debugging connection is needed.

**Stop listener** closes SDK connections while retaining capture history. **Pause** discards incoming events; **Clear** resets capture data. Capture limits match the previous Viewer (8 connections, 1 MiB/frame, 100 events/batch, 30 messages/s, 4 MiB/s, 5,000 retained records / 64 MiB). Turning off **Limit capture** removes payload/rate/retention budgets; authentication and connection limits remain. Redaction is performed by the SDK; restart its boot configuration after changing redaction or capture options.

For `wss`, supply a PEM certificate chain and matching unencrypted PKCS#8 private key in the TLS section, and change the listener URL to `wss`. The device must trust the certificate.

## Build and test

Requires Rust stable with edition 2024 support and Python 3.11+. macOS additionally uses Xcode command-line tools; Windows packaging uses MSVC, Windows SDK and Inno Setup 6.

```sh
cargo run --locked
cargo test --locked --no-fail-fast
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
python3 -B -m unittest discover -s tools -p 'test_*.py'
```

Generate a macOS Apple Silicon package with `python3 -B tools/release.py package macos-arm64`. Other targets are `macos-x86_64` and `windows-x64`. On Windows, run the installer script in `packaging/windows.iss` after staging the Windows package.

MCP is opt-in in Settings. It exposes the same five read-only capture tools as the Flutter Rust viewer, using a loopback-only HTTP endpoint. Use Settings to copy your client configuration.

## Updating existing installations

The current Rust release is version **0.2.1**, build **10**. Existing app identity and trust anchors are preserved:

| Item | Retained value |
| --- | --- |
| App name and macOS bundle | `RN Network Viewer.app` |
| macOS bundle ID | `dev.quocan.rnNetworkViewer` |
| Windows installer ID | `{41411C45-9022-4189-B2D5-4D4484C32376}` |
| Windows executable | `rn_network_viewer.exe` |
| Windows install directory | `%LOCALAPPDATA%\Programs\RN Network Viewer` |
| Feed URL | `https://github.com/DevMobileAn27/rn_network_viewer/releases/latest/download/appcast-<platform>.xml` |
| Signing keys | Existing macOS Ed25519 and Windows DSA public keys |

CI builds all three supported platforms and creates a **draft** release. It signs appcasts using the existing `MACOS_UPDATE_PRIVATE_KEY` and `WINDOWS_UPDATE_PRIVATE_KEY` secrets. Once a signed stable release is published, older Flutter installations can discover it through their existing appcast URLs. See [release notes](docs/app-updates.md) and [migration verification](docs/rust-migration.md).

GPL-3.0-only. See [LICENSE](LICENSE) and [third-party notices](packaging/THIRD_PARTY_NOTICES.md).
