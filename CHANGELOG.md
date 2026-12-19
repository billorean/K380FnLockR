# Changelog

All notable changes to this project are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/).

## [1.1.0] - 2026-12-19

### Added
- English and Spanish UI localization (`src/i18n.rs`) with automatic Windows UI language detection (`Auto`) and live language switching without restarting.
- Configurable global keyboard shortcut (`RegisterHotKey` with `MOD_NOREPEAT`): `Disabled`, `Win + Alt + Esc` (default), `Win + Alt + F`, and `Ctrl + Win + Alt + F`.
- Optional on-screen display (`src/osd.rs`) using a layered Win32 window (`FnLock On` / `FnLock Off`), shown only on manual toggles (shortcut, tray menu, or CLI), without taking focus or appearing in `Alt+Tab`.
- State-aware system tray icon (color for `ON`, in-memory grayscale variant for `OFF`) and connection/mode status tooltip.
- CLI flags `--toggle`, `--on`, and `--off`, plus IPC synchronization (`SendMessageTimeoutW`) with the running resident instance for all CLI commands (`--apply-once`, `--toggle`, `--on`, `--off`).
- Asynchronous HID++ acknowledgment (`ACK`) reading via `FILE_FLAG_OVERLAPPED`, supporting short (`0x10`) and 20-byte long (`0x11`) vendor responses and distinguishing confirmed, unconfirmed, and rejected (`0xFF` / `0x8F`) states.
- Unit tests in `src/hid.rs` and `src/settings.rs` covering v1.0.0 `.ini` compatibility, settings persistence, hotkey presets, and HID++ response classification.
- GitHub Actions release workflow (`.github/workflows/release.yml`) to run tests, build the release binary, and publish portable archives with `SHA256SUMS.txt` on `v*` tags.
- Spanish documentation (`README.es.md`).

### Changed
- Added a **Preferences** section to the main window (quick shortcut, language, and OSD toggle) while preserving backward compatibility with `v1.0.0` `K380FnLockR.ini` files.
- Added pending reapply queuing so state changes requested while an HID write is in progress are not dropped.
- Made `#![cfg_attr(not(test), windows_subsystem = "windows")]` conditional in `src/main.rs` so test output is visible under `cargo test`.

## [1.0.0] - 2026-12-14

### Added
- Native Rust utility with zero external dependencies to manage Fn Lock on Logitech K380 (`VID 0x046D`, `PID 0xB342`) and K380S (`PID 0xB376`) keyboards on Windows x64.
- Native Win32 interface with `PerMonitorV2` HiDPI scaling, system tray integration, and single-instance enforcement.
- Event-driven reapplication on HID reconnect, system wake, and session unlock, with automatic retry and an optional periodic timer.
- Optional Windows startup entry (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`), portable `K380FnLockR.ini` configuration, and `--minimized` / `--apply-once` CLI arguments.
- Pure-Rust COFF `.rsrc` resource generation in `build.rs` to embed the multi-resolution icon and application manifest.

[1.1.0]: https://github.com/billorean/K380FnLockR/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/billorean/K380FnLockR/releases/tag/v1.0.0
