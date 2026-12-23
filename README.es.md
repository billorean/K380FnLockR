# K380FnLockR

[English](README.md) | **Español** | [Changelog](CHANGELOG.md)

Utilidad nativa y portable en Rust para gestionar el estado Fn Lock en teclados Bluetooth Logitech K380 y K380S en Windows.

## Descripción

Los teclados Logitech K380 (`VID 0x046D`, `PID 0xB342`) y K380S (`PID 0xB376`) restablecen las teclas multimedia al apagarse, suspenderse, reconectarse o cambiar de dispositivo. K380FnLockR envía los comandos HID++ correspondientes para mantener el modo seleccionado (`F1–F12` o teclas multimedia).

## Funciones

- Reaplicación ante reconexión HID, salida de suspensión y desbloqueo de sesión, con temporizador periódico opcional (`5`–`86400` s).
- Lectura asíncrona de confirmación HID++ (`ACK`).
- Atajo global configurable (`Win + Alt + Esc` por defecto) e indicadores en pantalla (OSD) opcionales para cambios manuales de Fn Lock y pulsaciones de Bloq Mayús.
- Bandeja del sistema con ícono según estado (`ON`/`OFF`), instancia única e inicio automático opcional con Windows.
- Interfaz Win32 con soporte HiDPI (`PerMonitorV2`) e idioma Español / Inglés (`Auto`, `ES`, `EN`).
- Control por línea de comandos sincronizado con la instancia activa.

## Requisitos

- **Sistema operativo:** Windows 10 u 11 de 64 bits (`x86_64`).
- **Hardware:** teclado Logitech K380 o K380S conectado por Bluetooth.
- **Ejecución:** ejecutable portable que utiliza únicamente bibliotecas estándar de Windows.

## Uso

1. Descarga `K380FnLockR-v1.2.0-win64-portable.zip` desde **Releases**.
2. Extráelo en una carpeta de usuario con permisos de escritura (por ejemplo, `%LOCALAPPDATA%\Programs\K380FnLockR`).
3. Ejecuta `K380FnLockR.exe` y configura el modo de teclas y las preferencias.
4. Oculta la ventana a la bandeja del sistema (`Esc`, `X` o **Ocultar a bandeja**).

**Desinstalación:** desmarca el inicio automático en la aplicación, ciérrala y elimina la carpeta.

## Línea de comandos y configuración

| Parámetro | Acción |
| :--- | :--- |
| `--minimized`, `-m` | Inicia oculto en la bandeja del sistema. |
| `--apply-once` | Reaplica el estado guardado en `K380FnLockR.ini`. |
| `--toggle` | Alterna Fn Lock, guarda la configuración y aplica el cambio. |
| `--on` | Activa Fn Lock (`F1–F12`), guarda y aplica el cambio. |
| `--off` | Desactiva Fn Lock (multimedia), guarda y aplica el cambio. |

La configuración se almacena junto al ejecutable en `K380FnLockR.ini`:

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

## Compilación

Requiere Rust (edición 2021) con toolchain `x86_64-pc-windows-gnu` o `x86_64-pc-windows-msvc` (sin dependencias externas en `Cargo.toml`):

```powershell
cargo test --offline
cargo build --release --offline
```

El ejecutable se genera en `target\release\K380FnLockR.exe`.

## Licencia

[MIT](LICENSE)
