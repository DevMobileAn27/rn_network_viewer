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

## Bản 0.2.3+12

- Version Cargo: `0.2.3`; build macOS và Windows: `12`; draft tag: `rust-v0.2.3`.
- Metadata và release notes nằm trong `packaging/release.json`; workflow tự lấy version nên không cần sửa tên artifact thủ công.
- Chạy thủ công workflow trên nhánh tính năng để kiểm tra ba nền tảng; nhánh này chỉ tạo artifact. Sau khi merge/push lên `main`, workflow mới ký feed và tạo draft release.
- Kiểm tra trong artifact: dropdown On/Off và Enable/Disable tại MCP, Bảo mật và cấu hình SDK; nhãn Enable MCP cố định; trạng thái lưu đúng sau khi mở lại.
- Kiểm tra hướng dẫn ngắn gọn, các khung lệnh với nút Copy bên phải, lệnh `adb reverse tcp:38940 tcp:38940`, liên kết và phím tắt; kiểm tra màu primary xanh lá ở giao diện sáng/tối.
- Kiểm tra cấu hình Codex/Claude có bearer token; client MCP từ bản Rust cũ cần sao chép lại cấu hình.
- Khi thay đổi cấu hình SDK, bấm **Áp dụng và khởi động lại**, sao chép cấu hình SDK đã áp dụng rồi reload app.

### Kiểm tra cục bộ cho 0.2.3+12

- Preflight metadata/checksum, fmt, Clippy và 428 kiểm thử Rust đạt; các kiểm thử socket được chạy ngoài sandbox để mở cổng localhost.
- Bộ Python đạt 39/41. Hai kiểm thử gọi Sparkle `sign_update --verify` bị macOS kết thúc bằng `SIGKILL`, kể cả ngoài sandbox. Cần xác minh lại hai kiểm thử này trên runner macOS của GitHub Actions trước khi phát hành.
