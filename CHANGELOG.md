# Changelog

## 0.2.2+11 — 2026-12-07

- Restore the Security settings page with LAN enablement, assigned IP selection, subnet validation, redaction and capture limits.
- Add masked pairing/MCP token controls, default pairing token restoration and OS-generated random tokens.
- Require a separate MCP bearer token and invalidate old credentials/sessions on rotation. Existing Rust MCP clients must copy fresh setup from Settings.
- Persist validated capture settings before restart; keep history and restore prior settings when the listener cannot restart.
- Document Android emulator/USB port forwarding and token pairing in README and in-app help; copy applied SDK setup and warn about pending changes.
- Prepare macOS Apple Silicon, macOS Intel and Windows x64 artifacts for GitHub Actions using version 0.2.2 and build 11.

## Previous changes

- Share the SDK's public default pairing token on fresh installations; preserve existing saved tokens.
- Allow editing or restoring the pairing token from Settings, with validation and Apply & restart.
- Keep MCP authentication on its separate random token.

## 0.1.5 — 2026-10-19

- Check for updates at startup and from Settings, with native confirmation, download and installation on macOS and Windows.
- Sign update archives and generate separate GitHub Release feeds for Apple Silicon, Intel and Windows x64.
- Add a Windows installer alongside portable ZIP downloads.
- Require increasing build numbers and configured update signing secrets before release builds.
- Show the installed app version and author in App updates.
- Use dark gray Settings descriptions and green, red or yellow feedback for action results.

## 0.1.4 — 2026-10-19

- Document how to open trusted macOS downloads when blocked, including the app-specific quarantine command.
- Update release metadata and download names for 0.1.4.

## 0.1.3 — 2026-10-16

- Fix lipo argument order in macOS architecture verification before release packaging.
- Update release metadata and download names for 0.1.3.

## 0.1.2 — 2026-10-16

- Create a draft GitHub Release when the app version increases on main, using the tag, title and description in github_release_info.md.
- Build and attach separate macOS Apple Silicon, macOS Intel and Windows x64 ZIPs with SHA256 checksums.
- Separate pull request checks from release builds, and retain workflow artifacts for 7 days.
- Validate release metadata and reject tags pointing to a different commit.

## 0.1.1 — 2026-10-16

- Add success, error, warning and informational popups for Settings actions in English and Vietnamese.
- Add JSON search, image body previews and persisted inspector tabs and panel sizes.
- Improve request inspection, desktop controls and architecture-specific macOS builds.

- Add independent, persisted switches for sensitive-data redaction and capture limits; include SDK options in copied setup.

- Default capture binding is localhost. LAN is opt-in with an assigned private IPv4 address and explicit source subnet.
- Require SDK pairing token; separate MCP token, rotation controls and authenticated setup snippets. MCP remains off by default and localhost-only.
- Add optional WSS using operator-provided PEM certificates; bound capture connections, rates and payload structure.
- Add security documentation, socket/TLS tests, dependency-update configuration and release download checksums.

Upgrade the React Native SDK at the same time and copy fresh setup from Settings → Security. Existing SDKs without token support cannot connect. Existing screenshots predate the new Security panel.

## 0.2.0+9 — Rust migration

- Replaced the Flutter desktop runtime with the Rust/egui UI and shared tools from Flutter Network Viewer.
- Added a React Native SDK WebSocket listener for Android/iOS network and console envelopes, pairing, LAN/TLS, retention limits and session presence.
- Preserved RN Network Viewer naming, macOS bundle ID, Windows installer ID/executable/install path, original appcast URLs and both update public keys.
- Replaced Flutter release workflows with Rust checks, native packaging and signed draft releases.

## 0.2.1+10

- Prepare the Rust desktop release for macOS Apple Silicon, macOS Intel and Windows x64.
- Retain the existing app identity, signing trust anchors and update feeds.
