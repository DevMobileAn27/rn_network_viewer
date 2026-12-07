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

Use the setup copied from your running Viewer: `VIEWER_TOKEN` must match its **Pairing token**. The token above is the default; if you change it, choose **Save & listen**, copy fresh setup and reload the React Native app.

### Choose the device connection

| Device | SDK `VIEWER_URL` | Setup |
| --- | --- | --- |
| iOS Simulator on the same Mac | `ws://127.0.0.1:38940/rnv/network` | Keep the default Viewer listener. |
| Android Emulator, direct connection | `ws://10.0.2.2:38940/rnv/network` | Change only the SDK URL host to `10.0.2.2`; keep the Viewer listener at `127.0.0.1`. No `adb reverse` is needed. |
| Android Emulator or Android device over USB, using ADB | `ws://127.0.0.1:38940/rnv/network` | Run the port forwarding command below before starting or reloading the app. |
| Physical device over Wi-Fi | `ws://<computer-private-ip>:38940/rnv/network` | Set the Viewer URL to the computer's assigned private IPv4 address and configure its actual LAN CIDR (for example `192.168.1.0/24`). Choose **Save & listen**, then copy fresh SDK setup. |

For the ADB connection, run:

```sh
adb reverse tcp:38940 tcp:38940
```

This forwards port `38940` on Android to the Viewer on your computer. Without it, `127.0.0.1` in the Android app points to Android itself. Run the command again after restarting the emulator/device or reconnecting if the mapping is lost. Check the mapping with `adb reverse --list`. If multiple devices are connected, use `adb devices` to find the serial and run `adb -s <serial> reverse tcp:38940 tcp:38940`. If you changed the Viewer port, replace both `38940` values and update the SDK URL.

The SDK also supports resolving the host from Metro when an explicit `VIEWER_URL` is omitted.

### If no app or logs appear

1. Ensure the Viewer listener is running (the toolbar shows **Stop listener**).
2. Check the SDK URL against the device connection table. For Android using `127.0.0.1`, verify the ADB reverse mapping exists.
3. Copy SDK setup from the running Viewer and reload the app. A mismatched pairing token causes `401 Unauthorized`.
4. Run a development build: the boot code above is guarded by `__DEV__`. Rebuild the native app after installing the SDK so its native module is included.
5. Trigger a network request or console log. The app session appears after the Viewer receives SDK events.

The Viewer accepts SDK schema version 1 envelopes from Android and iOS. It merges request/response/error/abort by session and request ID and preserves structured console arguments. Reconnecting the same SDK session updates existing requests. Restarting the SDK creates a separate app session. No Dart VM or Metro debugging connection is needed.

**Stop listener** closes SDK connections while retaining capture history. **Pause** discards incoming events; **Clear** resets capture data. Capture limits match the previous Viewer (8 connections, 1 MiB/frame, 100 events/batch, 30 messages/s, 4 MiB/s, 5,000 retained records / 64 MiB). Turning off **Limit capture** removes payload/rate/retention budgets; authentication and connection limits remain.

### Security settings

Open **Settings → Security** (**Cài đặt → Bảo mật**) to configure:

- **Allow LAN connections**, the assigned private IPv4 address and its explicit subnet/CIDR. Refresh the address list after changing networks. Turn LAN off to return to localhost.
- **Hide sensitive data** and **Limit capture**, both on by default.
- **Pairing token**: edit it, show/hide it, restore the public default or generate a new random token.
- **MCP token**: show/hide it or reset it independently of the SDK pairing token.

Click **Apply & restart** to validate and save the capture connection draft, then restart the listener. Existing SDK connections disconnect when connection credentials change; captured history is retained. **Copy SDK setup** copies the applied settings and warns when changes are still pending. Paste the updated boot configuration into your app and reload it. `REDACT_SENSITIVE_DATA` and `LIMIT_CAPTURE` follow the applied settings. Previously redacted values cannot be recovered.

Resetting the **MCP token** takes effect immediately, restarts MCP if enabled and invalidates old client credentials and sessions. Copy fresh Codex/Claude setup from the MCP settings page and update your client. MCP now requires its own bearer token; clients configured for the earlier Rust release without authentication must copy setup again. A missing MCP token is generated using OS randomness and saved before MCP starts. Tokens are stored in local preferences; SDK and MCP setup copied to the clipboard contain their respective tokens.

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
