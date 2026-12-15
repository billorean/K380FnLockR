# K380FnLockR

**Utilidad nativa, portable y ultraligera escrita en Rust puro para controlar el modo Fn Lock en teclados Bluetooth Logitech K380 y K380S en Windows.**

> Alternativa minimalista a Logi Options+: sin servicios residentes pesados, sin telemetría, sin dependencias externas y con ~2.8 MB de memoria privada.

---

## ¿Qué problema resuelve?

Los teclados **Logitech K380 / K380S** no guardan el estado de **Fn Lock** en su memoria interna: cada vez que el teclado se apaga, entra en suspensión, se reconecta por Bluetooth o cambias de dispositivo con *Easy-Switch*, vuelve por defecto a las teclas multimedia en lugar de `F1–F12`.

**K380FnLockR** mantiene el modo que elijas (`F1–F12` directos o teclas multimedia) de forma silenciosa, sin hacer sondeos constantes cada minuto a menos que tú los actives.

---

## Características principales

- **100% Rust puro y código nativo:** compilado a código máquina Win32 directo (`x86_64`), sin Garbage Collector, sin .NET, sin Electron ni WebView2.
- **Cero dependencias externas:** `[dependencies]` vacío en `Cargo.toml`. Usa únicamente `std` y llamadas FFI directas a DLLs nativas de Windows.
- **Un único ejecutable portable (~328 KB):** el ícono multi-resolución (`16×16`, `32×32`, `48×48`, `256×256`) y el manifiesto de Windows (Common Controls v6 + HiDPI) van embebidos en el propio `K380FnLockR.exe`.
- **Consumo mínimo de recursos:** ~2.8 MB de memoria privada en reposo y 0% de CPU en espera.
- **Sin sondeo innecesario (event-driven):**
  - El temporizador periódico viene **desactivado por defecto** (`0` envíos periódicos).
  - Escucha eventos nativos de Windows: reconexión de dispositivos HID (`RegisterDeviceNotificationW` + `WM_DEVICECHANGE`), salida de suspensión (`WM_POWERBROADCAST`) y desbloqueo de sesión (`WTSRegisterSessionNotification`).
  - Incluye 1 reintento automático tras 3.5 s si el enlace Bluetooth aún está levantándose.
  - Si lo deseas, puedes activar un temporizador periódico configurable entre `5` y `86400` segundos.
- **Interfaz Win32 nativa con HiDPI real:** soporte `PerMonitorV2` y `WM_DPICHANGED`, midiendo cada cadena con `GetTextExtentPoint32W` para evitar recortes o solapamientos a 125%, 150% o 200% de escala.
- **Envío HID asíncrono:** la comunicación con el teclado corre en un hilo separado para no bloquear nunca la ventana.
- **Instancia única y bandeja del sistema:** si vuelves a abrir `K380FnLockR.exe` mientras corre en segundo plano, trae al frente la ventana existente. Soporta atajos de diálogo (`Tab`, `Enter` para aplicar y `Esc` para ocultar a la bandeja).

---

## Sistemas operativos y hardware soportados

- **Sistemas operativos:** Windows 10 y Windows 11 de **64 bits (`x86_64`)** (compatible también con Windows 8/8.1 x64).
- **Teclados soportados (Bluetooth HID++):**
  - **Logitech K380** (`VID 0x046D`, `PID 0xB342`)
  - **Logitech K380S / Pebble Keys 2 K380s** (`VID 0x046D`, `PID 0xB376`)

---

## Requisitos

### Para ejecutar (`K380FnLockR.exe`)
- **Ninguna dependencia adicional:** solo utiliza DLLs incluidas de fábrica en Windows (`KERNEL32`, `USER32`, `GDI32`, `SHELL32`, `COMCTL32`, `ADVAPI32`, `SETUPAPI`, `msvcrt`, `ntdll`, más `hid.dll` y `wtsapi32.dll` cargadas dinámicamente).
- **NO requiere:** Rust, .NET Framework, .NET Runtime, Visual C++ Redistributable (`VCRUNTIME140.dll`), DLLs de MinGW ni permisos de administrador.

### Solo para compilar desde el código fuente
- **Lenguaje / edición:** Rust (`edition = "2021"`, probado con `rustc 1.100.1`).
- **Toolchain:** `x86_64-pc-windows-gnu` *(opción más ligera, no requiere Visual Studio Build Tools)* o `x86_64-pc-windows-msvc`.
- **Conexión a internet:** no requerida (0 crates de `crates.io`; compila 100% offline).

---

## Instrucciones de uso (versión portable)

1. Descarga `K380FnLockR-v1.0.0-win64-portable.zip` desde la sección **Releases** (o compílalo tú mismo).
2. Descomprímelo en una **carpeta de usuario con permisos de escritura**, por ejemplo:
   - `C:\Users\<TuUsuario>\AppData\Local\Programs\K380FnLockR\`
   - *(No lo coloques dentro de `C:\Program Files`, porque Windows restringe la escritura de `K380FnLockR.ini` sin permisos de administrador.)*
3. Ejecuta `K380FnLockR.exe`.
4. Configura tus preferencias en la ventana:
   - Elige **Fn Lock activado (F1 - F12 directos)** o **Fn Lock desactivado (teclas multimedia)**.
   - Deja marcada **Reaplicar al reconectar Bluetooth, desbloquear o despertar** (recomendado) y opcionalmente configura un intervalo periódico.
   - Marca **Iniciar automáticamente con Windows (en segundo plano)** si deseas que arranque minimizado al encender el PC.
5. Pulsa **Ocultar a bandeja** (o `Esc` / `X`). Para volver a abrirlo, haz doble clic en el ícono azul **`Fn`** junto al reloj.

> **Acceso desde la búsqueda de Windows, PowerToys Run o Flow Launcher:**  
> Si quieres lanzarlo desde el buscador, crea un acceso directo de `K380FnLockR.exe` en `%APPDATA%\Microsoft\Windows\Start Menu\Programs\`.

> **Aviso de Windows SmartScreen:**  
> Al ser software libre distribuido sin certificado comercial de firma de código, Windows puede mostrar *"Windows protegió su PC"* la primera vez. Puedes verificar la integridad del binario con `SHA256SUMS.txt` o compilarlo directamente desde el código fuente.

### Desinstalación limpia
1. Abre `K380FnLockR`, desmarca **Iniciar automáticamente con Windows** y pulsa **Salir**.
2. Borra la carpeta donde colocaste `K380FnLockR.exe` y `K380FnLockR.ini`. No deja rastros en el sistema.

---

## Parámetros de línea de comandos y configuración

| Parámetro | Comportamiento |
| :--- | :--- |
| `--minimized` o `-m` | Inicia oculto directamente en la bandeja del sistema (usado por el inicio automático). |
| `--apply-once` | Aplica el modo guardado en `K380FnLockR.ini` sin abrir ventana y devuelve código de salida `0` (éxito) o `1` (error). |

Los ajustes se guardan junto al ejecutable en `K380FnLockR.ini`:

```ini
FnLockEnabled=true
PeriodicEnabled=false
IntervalSeconds=300
ReapplyOnResumeAndReconnect=true
```

---

## Compilación desde el código fuente

```powershell
git clone https://github.com/<tu-usuario>/K380FnLockR.git
cd K380FnLockR
cargo build --release
```

El binario autocontenido final (con ícono y manifiesto ya embebidos por `build.rs`) se genera en:

```text
target\release\K380FnLockR.exe
```

---

## Cómo funciona internamente

1. **Detección HID:** enumera interfaces HID presentes con `SetupDiGetClassDevsW` y filtra `VID 0x046D` + `PID 0xB342` / `0xB376` (`HidD_GetAttributes`).
2. **Protocolo Logitech HID++:** localiza la colección definida por el proveedor (`UsagePage >= 0xFF00`) priorizando `OutputReportByteLength == 7` y envía mediante `WriteFile` (con respaldo `HidD_SetOutputReport`):
   - **Fn Lock activado (F1–F12):** `10 FF 0B 1E 00 00 00`
   - **Fn Lock desactivado (multimedia):** `10 FF 0B 1E 01 00 00`
3. **Recursos PE embebidos sin herramientas externas:** `build.rs` construye un archivo objeto COFF (`.rsrc`) en Rust puro con `assets/icon.ico` y `app.manifest`, permitiendo compilar con el `rust-mingw` mínimo sin instalar `windres.exe` ni `rc.exe`.

---

## Estructura del proyecto

```text
K380FnLockR/
├── Cargo.toml        # Configuración del paquete y perfil release (opt-level="z", LTO, strip)
├── Cargo.lock        # Lockfile de compilación reproducible
├── build.rs          # Generador COFF (.rsrc) puro en Rust para ícono y manifiesto
├── app.manifest      # Manifiesto Win32 (Common Controls v6 + PerMonitorV2 DPI Awareness)
├── assets/
│   └── icon.ico      # Ícono multi-resolución (16, 32, 48, 256 px)
├── src/
│   ├── main.rs       # Punto de entrada Win32, argumentos CLI e instancia única
│   ├── win32.rs      # Bindings FFI directos a Win32 y carga dinámica de hid.dll / wtsapi32.dll
│   ├── hid.rs        # Comunicación HID++ con K380/K380S y manejo RAII de handles
│   ├── settings.rs   # Lectura/escritura de K380FnLockR.ini e inicio en HKCU\...\Run
│   └── ui.rs         # Interfaz Win32 nativa, layout HiDPI dinámico, bandeja y eventos
├── LICENSE           # Licencia MIT
└── README.md         # Documentación
```

---

## Licencia

Distribuido bajo licencia [MIT](LICENSE).
