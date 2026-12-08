# RN Network Viewer

Native Rust desktop viewer for [`@quocandev27/rn_network_debugger`](https://github.com/DevMobileAn27/rn_network_debugger). The desktop UI and shared tools come from Flutter Network Viewer's Rust implementation: Network and Console inspectors, JSON/Tree, find, image/form/color previews, cURL, capture export, themes, English/Vietnamese, settings, MCP and native updates.

Download from [GitHub Releases](https://github.com/DevMobileAn27/rn_network_viewer/releases/latest).

## Quick start

1. Install the SDK in your React Native project:

   ```sh
   npm install @quocandev27/rn_network_debugger
   ```

2. Open Viewer → **SDK connection → SDK setup & connection options → Copy SDK setup**. Paste the code into `index.js`, before `AppRegistry.registerComponent`.

3. For an Android emulator or USB device, connect it and run:

   ```sh
   adb reverse tcp:38940 tcp:38940
   ```

4. Rebuild and run your app.

   Android:

   ```sh
   npx react-native run-android
   ```

   iOS:

   ```sh
   npx pod-install && npx react-native run-ios
   ```

5. Use your app. Select requests in **Network** and logs in **Console**.

To use MCP, open **Settings → MCP → Enable MCP**, copy the Codex or Claude setup and add it to your client.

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

The current Rust release is version **0.2.3**, build **12**. Existing app identity and trust anchors are preserved:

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
