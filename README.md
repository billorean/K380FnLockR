# K380FnLockR

**English** | [Español](README.es.md) | [Changelog](CHANGELOG.md)

Native, portable Rust utility to manage the Fn Lock state on Logitech K380 and K380S Bluetooth keyboards on Windows.

## Overview

Logitech K380 (`VID 0x046D`, `PID 0xB342`) and K380S (`PID 0xB376`) keyboards reset to media keys after power-off, sleep, reconnection, or host switching. K380FnLockR sends the corresponding HID++ commands to maintain the selected key mode (`F1–F12` or media keys).

## Features

- Event-driven reapplication on HID reconnect, system wake, and session unlock, with an optional periodic timer (`5`–`86400` s).
- Asynchronous HID++ response (`ACK`) verification.
- Configurable global shortcut (`Win + Alt + Esc` by default) and optional on-screen indicators (OSD) for manual Fn Lock changes and Caps Lock toggles.
- System tray icon reflecting the current state (`ON`/`OFF`), single-instance handling, and optional Windows startup.
- Native Win32 UI with HiDPI support (`PerMonitorV2`) and English / Spanish interface (`Auto`, `EN`, `ES`).
- Command-line controls synchronized with the running instance.

## Requirements

- **OS:** 64-bit (`x86_64`) Windows 10 or Windows 11.
- **Hardware:** Logitech K380 or K380S keyboard connected over Bluetooth.
- **Runtime:** standalone executable using standard Windows system libraries only.

## Usage

1. Download `K380FnLockR-v1.2.0-win64-portable.zip` from **Releases**.
2. Extract it to a user-writable directory (for example, `%LOCALAPPDATA%\Programs\K380FnLockR`).
3. Run `K380FnLockR.exe` and configure the key mode and preferences.
4. Hide the window to the system tray (`Esc`, `X`, or **Hide to tray**).

**Uninstall:** disable Windows startup in the app, exit, and delete the folder.

## CLI & Configuration

| Flag | Action |
| :--- | :--- |
| `--minimized`, `-m` | Start hidden in the system tray. |
| `--apply-once` | Reapply the state stored in `K380FnLockR.ini`. |
| `--toggle` | Toggle Fn Lock, save settings, and apply. |
| `--on` | Enable Fn Lock (`F1–F12`), save settings, and apply. |
| `--off` | Disable Fn Lock (media keys), save settings, and apply. |

Settings are stored alongside the executable in `K380FnLockR.ini`:

```ini
FnLockEnabled=true
PeriodicEnabled=false
IntervalSeconds=300
ReapplyOnResumeAndReconnect=true
Language=auto
HotkeyPreset=win_alt_esc
ShowOsd=true
ShowCapsLockOsd=true
```

## Building

Requires Rust (2021 edition) with the `x86_64-pc-windows-gnu` or `x86_64-pc-windows-msvc` toolchain (no external crates in `Cargo.toml`):

```powershell
cargo test --offline
cargo build --release --offline
```

The compiled executable is placed at `target\release\K380FnLockR.exe`.

## License

[MIT](LICENSE)
