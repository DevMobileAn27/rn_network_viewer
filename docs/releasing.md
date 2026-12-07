# Tạo GitHub Release

1. Tăng version trong `Cargo.toml`, build và release notes trong `packaging/release.json`. Cập nhật `native/windows.rc` để version/build khớp. Giữ nguyên app identifier và public key.
2. Chạy `cargo test --locked --no-fail-fast`, `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` và các Python test trong `tools/`.
3. Dùng lại hai secret `MACOS_UPDATE_PRIVATE_KEY` và `WINDOWS_UPDATE_PRIVATE_KEY` đã có. Không tạo khóa mới.
4. Push lên `main`. Workflow **Rust checks, packages and draft release** build macOS ARM64, macOS Intel và Windows x64, tạo installer, ký feed và tạo/cập nhật draft `rust-v<version>`.
5. Kiểm tra draft, test nâng cấp từ app Flutter cũ trên hai hệ điều hành, rồi publish stable/latest để URL appcast cũ nhận phiên bản mới.

Workflow không ghi đè release đã publish. Lần chạy PR không yêu cầu signing secrets và chỉ tạo artifact. Quyền `contents: write` chỉ cấp cho job tạo draft. Chi tiết định danh, khóa và feed tại [app-updates.md](app-updates.md).
