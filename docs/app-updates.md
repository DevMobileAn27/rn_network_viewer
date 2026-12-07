# Desktop updates after the Rust migration

The desktop app is built with Cargo. Version lives in `Cargo.toml`; the monotonic macOS build number, original bundle identifier, release notes and original Sparkle public key live in `packaging/release.json`. Windows file version in `native/windows.rc` must match both values. Initial Rust version is 0.2.0, build 9, upgrading from Flutter 0.1.7+8.

Retain the existing GitHub secrets `MACOS_UPDATE_PRIVATE_KEY` and `WINDOWS_UPDATE_PRIVATE_KEY`. Do not regenerate keys: already installed clients trust the old public keys in `updates/`. The Rust packaging and signing helpers validate those same keys. Private keys are never checked in.

The workflow `.github/workflows/checks.yml` tests and packages macOS ARM64, macOS Intel and Windows x64. Main-branch runs sign the ZIPs/Windows installer and upload `appcast-macos-arm64.xml`, `appcast-macos-x86_64.xml`, `appcast-windows-x64.xml`, packages and checksums to a draft `rust-v<version>` release. PR runs build unsigned packages without requiring signing secrets. Release signing fails when keys are missing or do not match.

Review the draft and publish it as a stable latest release when ready. Old clients request `https://github.com/DevMobileAn27/rn_network_viewer/releases/latest/download/appcast-<platform>.xml`; the release tag and archive filenames do not need to match old versions because the signed appcast contains their exact download URLs.

macOS bundle name `RN Network Viewer.app` and identifier `dev.quocan.rnNetworkViewer` are unchanged. Sparkle replaces the existing bundle. The Windows installer retains AppId `{41411C45-9022-4189-B2D5-4D4484C32376}`, `%LOCALAPPDATA%\Programs\RN Network Viewer`, shortcut name and `rn_network_viewer.exe`. WinSparkle uses the original DSA key and `/SILENT /NORESTART /SP-` installer arguments.

Native update dialogs own user confirmation, download and installation. The Rust controller starts background checks and displays a manual check in Settings. Tests exercise signatures and package identity using inert fixtures; they never install an update.

A signed production update from an installed Flutter version still needs acceptance on macOS and Windows after CI produces the three signed packages. Local tests and metadata checks cannot prove a full installed-app replacement. No release has been published by this migration task.
