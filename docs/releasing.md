# Tạo GitHub Release

1. Tăng version trong `Cargo.toml`, build và release notes trong `packaging/release.json`. Cập nhật `native/windows.rc` để version/build khớp. Giữ nguyên app identifier và public key.
2. Chạy `cargo test --locked --no-fail-fast`, `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` và các Python test trong `tools/`.
3. Dùng lại hai secret `MACOS_UPDATE_PRIVATE_KEY` và `WINDOWS_UPDATE_PRIVATE_KEY` đã có. Không tạo khóa mới.
4. Push lên `main`. Workflow **Rust checks, packages and draft release** build macOS ARM64, macOS Intel và Windows x64, tạo installer, ký feed và tạo/cập nhật draft `rust-v<version>`.
5. Kiểm tra draft, test nâng cấp từ app Flutter cũ trên hai hệ điều hành, rồi publish stable/latest để URL appcast cũ nhận phiên bản mới.

Workflow không ghi đè release đã publish. Lần chạy PR không yêu cầu signing secrets và chỉ tạo artifact. Quyền `contents: write` chỉ cấp cho job tạo draft. Chi tiết định danh, khóa và feed tại [app-updates.md](app-updates.md).

## CI build matrix

| Artifact | Runner | Rust target |
| --- | --- | --- |
| macOS Apple Silicon ZIP | `macos-15` | `aarch64-apple-darwin` |
| macOS Intel ZIP | `macos-15-intel` | `x86_64-apple-darwin` |
| Windows x64 ZIP + installer | `windows-latest` | `x86_64-pc-windows-msvc` |

Preflight validates Cargo version, Windows resource/build, app identity and vendored checksums before any platform builds. Main-branch release runs also require the existing signing secrets before starting the matrix. PR/other-branch manual runs test and package without signing or creating a release. Run **Actions → Rust checks, packages and draft release → Run workflow** to build all three targets.

Each platform runs fmt, clippy, Rust tests and release/identity tests, then stages its own package and checksum manifest. macOS additionally exercises Sparkle signature verification. Windows uses the native PowerShell/MSVC environment, validates Inno Setup 6, and resolves OpenSSL by absolute path without prepending Git's tools to the linker PATH. The draft job starts only after all three platforms succeed and verifies their packages, appcasts and checksums before creating/updating a draft. Nothing is published automatically.

## Bản 0.2.2+11

- Version Cargo: `0.2.2`; build macOS và Windows: `11`; draft tag: `rust-v0.2.2`.
- Metadata và release notes nằm trong `packaging/release.json`; workflow tự lấy version nên không cần sửa tên artifact thủ công.
- Chạy thủ công workflow trên nhánh tính năng để kiểm tra ba nền tảng; nhánh này chỉ tạo artifact. Sau khi merge/push lên `main`, workflow mới ký feed và tạo draft release.
- Kiểm tra trong artifact: trang Bảo mật, LAN/IP/subnet, bật/tắt capture, tạo lại token, và cấu hình Codex/Claude có bearer token. Client MCP từ bản Rust cũ cần sao chép lại cấu hình.
- Khi thay đổi cấu hình SDK, bấm **Áp dụng và khởi động lại**, sao chép cấu hình SDK đã áp dụng rồi reload app.
