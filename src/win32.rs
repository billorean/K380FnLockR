#![allow(non_camel_case_types, non_snake_case, dead_code, clippy::upper_case_acronyms)]

use std::ffi::c_void;
use std::mem::{size_of, transmute};
use std::ptr;
use std::sync::OnceLock;

pub type HWND = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HMODULE = *mut c_void;
pub type HICON = *mut c_void;
pub type HCURSOR = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HMENU = *mut c_void;
pub type HFONT = *mut c_void;
pub type HDC = *mut c_void;
pub type HBITMAP = *mut c_void;
pub type HGDIOBJ = *mut c_void;
pub type HANDLE = *mut c_void;
pub type HKEY = *mut c_void;
pub type HDEVINFO = *mut c_void;
pub type HDEVNOTIFY = *mut c_void;
pub type HMONITOR = *mut c_void;
pub type HRAWINPUT = *mut c_void;

pub type BOOL = i32;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type ATOM = u16;
pub type COLORREF = u32;
pub type DWORD = u32;
pub type UINT = u32;
pub type WORD = u16;
pub type LONG = i32;

pub const FALSE: BOOL = 0;
pub const TRUE: BOOL = 1;
pub const INVALID_HANDLE_VALUE: HANDLE = (-1isize) as HANDLE;
pub const ERROR_ALREADY_EXISTS: DWORD = 183;
pub const INFINITE: DWORD = 0xFFFF_FFFF;

// Mensajes de ventana
pub const WM_CREATE: UINT = 0x0001;
pub const WM_DESTROY: UINT = 0x0002;
pub const WM_CLOSE: UINT = 0x0010;
pub const WM_SETFONT: UINT = 0x0030;
pub const WM_COMMAND: UINT = 0x0111;
pub const WM_TIMER: UINT = 0x0113;
pub const WM_CTLCOLORSTATIC: UINT = 0x0138;
pub const WM_POWERBROADCAST: UINT = 0x0218;
pub const WM_DEVICECHANGE: UINT = 0x0219;
pub const WM_WTSSESSION_CHANGE: UINT = 0x02B1;
pub const WM_DPICHANGED: UINT = 0x02E0;
pub const WM_LBUTTONDBLCLK: UINT = 0x0203;
pub const WM_RBUTTONUP: UINT = 0x0205;
pub const WM_CONTEXTMENU: UINT = 0x007B;
pub const WM_INPUT: UINT = 0x00FF;
pub const WM_HOTKEY: UINT = 0x0312;
pub const WM_APP: UINT = 0x8000;

// Atajos globales (RegisterHotKey)
pub const MOD_ALT: UINT = 0x0001;
pub const MOD_CONTROL: UINT = 0x0002;
pub const MOD_SHIFT: UINT = 0x0004;
pub const MOD_WIN: UINT = 0x0008;
pub const MOD_NOREPEAT: UINT = 0x4000;
pub const VK_CAPITAL: UINT = 0x14;
pub const VK_ESCAPE: UINT = 0x1B;
pub const VK_F: UINT = 0x46;

// Raw Input (monitor de teclado para Bloq Mayús)
pub const RIM_TYPEKEYBOARD: DWORD = 1;
pub const RID_INPUT: UINT = 0x1000_0003;
pub const RIDEV_REMOVE: DWORD = 0x0000_0001;
pub const RIDEV_INPUTSINK: DWORD = 0x0000_0100;
pub const RI_KEY_BREAK: WORD = 0x0001;
pub const HID_USAGE_PAGE_GENERIC: WORD = 0x01;
pub const HID_USAGE_GENERIC_KEYBOARD: WORD = 0x06;

// Notificaciones de controles
pub const BN_CLICKED: WORD = 0;
pub const CBN_SELCHANGE: WORD = 1;
pub const EN_CHANGE: WORD = 0x0300;
pub const EN_KILLFOCUS: WORD = 0x0200;

// Mensajes de ComboBox
pub const CB_ADDSTRING: UINT = 0x0143;
pub const CB_GETCURSEL: UINT = 0x0147;
pub const CB_RESETCONTENT: UINT = 0x014B;
pub const CB_SETCURSEL: UINT = 0x014E;

// Mensajes de botones y up-down
pub const BM_GETCHECK: UINT = 0x00F0;
pub const BM_SETCHECK: UINT = 0x00F1;
pub const BST_UNCHECKED: WPARAM = 0;
pub const BST_CHECKED: WPARAM = 1;

pub const UDM_SETRANGE32: UINT = 0x0400 + 111;
pub const UDM_SETPOS32: UINT = 0x0400 + 113;
pub const UDM_GETPOS32: UINT = 0x0400 + 114;

// Estilos de ventana
pub const WS_OVERLAPPED: DWORD = 0x0000_0000;
pub const WS_POPUP: DWORD = 0x8000_0000;
pub const WS_CAPTION: DWORD = 0x00C0_0000;
pub const WS_SYSMENU: DWORD = 0x0008_0000;
pub const WS_MINIMIZEBOX: DWORD = 0x0002_0000;
pub const WS_VISIBLE: DWORD = 0x1000_0000;
pub const WS_CHILD: DWORD = 0x4000_0000;
pub const WS_VSCROLL: DWORD = 0x0020_0000;
pub const WS_TABSTOP: DWORD = 0x0001_0000;
pub const WS_GROUP: DWORD = 0x0002_0000;
pub const WS_BORDER: DWORD = 0x0080_0000;
pub const WS_EX_TOPMOST: DWORD = 0x0000_0008;
pub const WS_EX_TRANSPARENT: DWORD = 0x0000_0020;
pub const WS_EX_TOOLWINDOW: DWORD = 0x0000_0080;
pub const WS_EX_CLIENTEDGE: DWORD = 0x0000_0200;
pub const WS_EX_LAYERED: DWORD = 0x0008_0000;
pub const WS_EX_NOACTIVATE: DWORD = 0x0800_0000;

// Estilos de controles
pub const CBS_DROPDOWNLIST: DWORD = 0x0003;
pub const CBS_HASSTRINGS: DWORD = 0x0200;
pub const BS_PUSHBUTTON: DWORD = 0x0000_0000;
pub const BS_DEFPUSHBUTTON: DWORD = 0x0000_0001;
pub const BS_AUTOCHECKBOX: DWORD = 0x0000_0003;
pub const BS_GROUPBOX: DWORD = 0x0000_0007;
pub const BS_AUTORADIOBUTTON: DWORD = 0x0000_0009;

pub const ES_RIGHT: DWORD = 0x0002;
pub const ES_AUTOHSCROLL: DWORD = 0x0080;
pub const ES_NUMBER: DWORD = 0x2000;

pub const SS_LEFT: DWORD = 0x0000_0000;

pub const UDS_SETBUDDYINT: DWORD = 0x0002;
pub const UDS_ALIGNRIGHT: DWORD = 0x0004;
pub const UDS_AUTOBUDDY: DWORD = 0x0010;
pub const UDS_ARROWKEYS: DWORD = 0x0020;
pub const UDS_NOTHOUSANDS: DWORD = 0x0080;

// ShowWindow / SetWindowPos / GetSystemMetrics
pub const HWND_TOPMOST: HWND = (-1isize) as HWND;
pub const HWND_MESSAGE: HWND = (-3isize) as HWND;
pub const SW_HIDE: i32 = 0;
pub const SW_SHOWNORMAL: i32 = 1;
pub const SW_SHOWNOACTIVATE: i32 = 4;
pub const SW_RESTORE: i32 = 9;
pub const SWP_NOSIZE: UINT = 0x0001;
pub const SWP_NOMOVE: UINT = 0x0002;
pub const SWP_NOZORDER: UINT = 0x0004;
pub const SWP_NOACTIVATE: UINT = 0x0010;
pub const SWP_SHOWWINDOW: UINT = 0x0040;
pub const SMTO_ABORTIFHUNG: UINT = 0x0002;
pub const AC_SRC_OVER: u8 = 0x00;
pub const AC_SRC_ALPHA: u8 = 0x01;
pub const ULW_ALPHA: DWORD = 0x0000_0002;
pub const MONITOR_DEFAULTTONEAREST: DWORD = 0x0000_0002;
pub const SM_CXSCREEN: i32 = 0;
pub const SM_CYSCREEN: i32 = 1;
pub const SM_CXICON: i32 = 11;
pub const SM_CYICON: i32 = 12;
pub const SM_CXSMICON: i32 = 49;
pub const SM_CYSMICON: i32 = 50;
pub const IMAGE_ICON: UINT = 1;
pub const LR_DEFAULTCOLOR: UINT = 0x0000_0000;
pub const COLOR_BTNFACE: i32 = 15;
pub const COLOR_GRAYTEXT: i32 = 17;
pub const COLOR_WINDOWTEXT: i32 = 8;
pub const IDC_ARROW: usize = 32512;
pub const GWLP_USERDATA: i32 = -21;

// Menú contextual
pub const MF_STRING: UINT = 0x0000_0000;
pub const MF_SEPARATOR: UINT = 0x0000_0800;
pub const MF_CHECKED: UINT = 0x0000_0008;
pub const MF_UNCHECKED: UINT = 0x0000_0000;
pub const TPM_RIGHTBUTTON: UINT = 0x0002;
pub const TPM_BOTTOMALIGN: UINT = 0x0020;

// NotifyIcon
pub const NIM_ADD: DWORD = 0x0000_0000;
pub const NIM_MODIFY: DWORD = 0x0000_0001;
pub const NIM_DELETE: DWORD = 0x0000_0002;
pub const NIF_MESSAGE: UINT = 0x0000_0001;
pub const NIF_ICON: UINT = 0x0000_0002;
pub const NIF_TIP: UINT = 0x0000_0004;

// Common Controls
pub const ICC_UPDOWN_CLASS: DWORD = 0x0000_0010;
pub const ICC_STANDARD_CLASSES: DWORD = 0x0000_4000;

// GDI / Fuente
pub const LOGPIXELSX: i32 = 88;
pub const LOGPIXELSY: i32 = 90;
pub const FW_NORMAL: i32 = 400;
pub const FW_SEMIBOLD: i32 = 600;
pub const FW_BOLD: i32 = 700;
pub const DEFAULT_CHARSET: DWORD = 1;
pub const OUT_DEFAULT_PRECIS: DWORD = 0;
pub const CLIP_DEFAULT_PRECIS: DWORD = 0;
pub const ANTIALIASED_QUALITY: DWORD = 4;
pub const CLEARTYPE_QUALITY: DWORD = 5;
pub const DEFAULT_PITCH: DWORD = 0;
pub const TRANSPARENT: i32 = 1;
pub const DT_CENTER: UINT = 0x0001;
pub const DT_VCENTER: UINT = 0x0004;
pub const DT_SINGLELINE: UINT = 0x0020;
pub const BI_RGB: DWORD = 0;
pub const DIB_RGB_COLORS: UINT = 0;
pub const PS_SOLID: i32 = 0;

// Power / Device / Session
pub const PBT_APMRESUMESUSPEND: WPARAM = 0x0007;
pub const PBT_APMRESUMEAUTOMATIC: WPARAM = 0x0012;
pub const DBT_DEVNODES_CHANGED: WPARAM = 0x0007;
pub const DBT_DEVICEARRIVAL: WPARAM = 0x8000;
pub const DBT_DEVTYP_DEVICEINTERFACE: DWORD = 0x0000_0005;
pub const DEVICE_NOTIFY_WINDOW_HANDLE: DWORD = 0x0000_0000;
pub const NOTIFY_FOR_THIS_SESSION: DWORD = 0;
pub const WTS_SESSION_UNLOCK: WPARAM = 0x8;

// HID / SetupAPI / CreateFile
pub const DIGCF_PRESENT: DWORD = 0x0000_0002;
pub const DIGCF_DEVICEINTERFACE: DWORD = 0x0000_0010;
pub const GENERIC_READ: DWORD = 0x8000_0000;
pub const GENERIC_WRITE: DWORD = 0x4000_0000;
pub const FILE_SHARE_READ: DWORD = 0x0000_0001;
pub const FILE_SHARE_WRITE: DWORD = 0x0000_0002;
pub const OPEN_EXISTING: DWORD = 3;
pub const FILE_FLAG_OVERLAPPED: DWORD = 0x4000_0000;
pub const ERROR_IO_PENDING: DWORD = 997;
pub const WAIT_OBJECT_0: DWORD = 0;
pub const WAIT_TIMEOUT: DWORD = 258;

// Registro de Windows
pub const HKEY_CURRENT_USER: HKEY = 0x8000_0001usize as HKEY;
pub const KEY_QUERY_VALUE: DWORD = 0x0001;
pub const KEY_SET_VALUE: DWORD = 0x0002;
pub const REG_SZ: DWORD = 1;
pub const ERROR_SUCCESS: LONG = 0;

// Eventos / Sync
pub const EVENT_MODIFY_STATE: DWORD = 0x0002;

pub type WNDPROC = unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct GUID {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct POINT {
    pub x: LONG,
    pub y: LONG,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SIZE {
    pub cx: LONG,
    pub cy: LONG,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RECT {
    pub left: LONG,
    pub top: LONG,
    pub right: LONG,
    pub bottom: LONG,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: DWORD,
    pub pt: POINT,
}

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cbSize: UINT,
    pub style: UINT,
    pub lpfnWndProc: Option<WNDPROC>,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HCURSOR,
    pub hbrBackground: HBRUSH,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
    pub hIconSm: HICON,
}

#[repr(C)]
pub struct CREATESTRUCTW {
    pub lpCreateParams: *mut c_void,
    pub hInstance: HINSTANCE,
    pub hMenu: HMENU,
    pub hwndParent: HWND,
    pub cy: i32,
    pub cx: i32,
    pub y: i32,
    pub x: i32,
    pub style: LONG,
    pub lpszName: *const u16,
    pub lpszClass: *const u16,
    pub dwExStyle: DWORD,
}

#[repr(C)]
pub struct NOTIFYICONDATAW {
    pub cbSize: DWORD,
    pub hWnd: HWND,
    pub uID: UINT,
    pub uFlags: UINT,
    pub uCallbackMessage: UINT,
    pub hIcon: HICON,
    pub szTip: [u16; 128],
    pub dwState: DWORD,
    pub dwStateMask: DWORD,
    pub szInfo: [u16; 256],
    pub uTimeoutOrVersion: UINT,
    pub szInfoTitle: [u16; 64],
    pub dwInfoFlags: DWORD,
    pub guidItem: GUID,
    pub hBalloonIcon: HICON,
}

#[repr(C)]
pub struct INITCOMMONCONTROLSEX {
    pub dwSize: DWORD,
    pub dwICC: DWORD,
}

#[repr(C)]
pub struct DEV_BROADCAST_DEVICEINTERFACE_W {
    pub dbcc_size: DWORD,
    pub dbcc_devicetype: DWORD,
    pub dbcc_reserved: DWORD,
    pub dbcc_classguid: GUID,
    pub dbcc_name: [u16; 1],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SYSTEMTIME {
    pub wYear: WORD,
    pub wMonth: WORD,
    pub wDayOfWeek: WORD,
    pub wDay: WORD,
    pub wHour: WORD,
    pub wMinute: WORD,
    pub wSecond: WORD,
    pub wMilliseconds: WORD,
}

#[repr(C)]
pub struct SP_DEVICE_INTERFACE_DATA {
    pub cbSize: DWORD,
    pub InterfaceClassGuid: GUID,
    pub Flags: DWORD,
    pub Reserved: usize,
}

#[repr(C)]
pub struct HIDD_ATTRIBUTES {
    pub Size: DWORD,
    pub VendorID: WORD,
    pub ProductID: WORD,
    pub VersionNumber: WORD,
}

#[repr(C)]
#[derive(Default)]
pub struct HIDP_CAPS {
    pub Usage: WORD,
    pub UsagePage: WORD,
    pub InputReportByteLength: WORD,
    pub OutputReportByteLength: WORD,
    pub FeatureReportByteLength: WORD,
    pub Reserved: [WORD; 17],
    pub NumberLinkCollectionNodes: WORD,
    pub NumberInputButtonCaps: WORD,
    pub NumberInputValueCaps: WORD,
    pub NumberInputDataIndices: WORD,
    pub NumberOutputButtonCaps: WORD,
    pub NumberOutputValueCaps: WORD,
    pub NumberOutputDataIndices: WORD,
    pub NumberFeatureButtonCaps: WORD,
    pub NumberFeatureValueCaps: WORD,
    pub NumberFeatureDataIndices: WORD,
}

#[repr(C)]
pub struct BITMAPINFOHEADER {
    pub biSize: DWORD,
    pub biWidth: LONG,
    pub biHeight: LONG,
    pub biPlanes: WORD,
    pub biBitCount: WORD,
    pub biCompression: DWORD,
    pub biSizeImage: DWORD,
    pub biXPelsPerMeter: LONG,
    pub biYPelsPerMeter: LONG,
    pub biClrUsed: DWORD,
    pub biClrImportant: DWORD,
}

#[repr(C)]
pub struct BITMAPINFO {
    pub bmiHeader: BITMAPINFOHEADER,
    pub bmiColors: [DWORD; 1],
}

#[repr(C)]
pub struct ICONINFO {
    pub fIcon: BOOL,
    pub xHotspot: DWORD,
    pub yHotspot: DWORD,
    pub hbmMask: HBITMAP,
    pub hbmColor: HBITMAP,
}

#[repr(C)]
pub struct OVERLAPPED {
    pub Internal: usize,
    pub InternalHigh: usize,
    pub Offset: DWORD,
    pub OffsetHigh: DWORD,
    pub hEvent: HANDLE,
}

impl Default for OVERLAPPED {
    fn default() -> Self {
        Self {
            Internal: 0,
            InternalHigh: 0,
            Offset: 0,
            OffsetHigh: 0,
            hEvent: ptr::null_mut(),
        }
    }
}

#[repr(C)]
pub struct BITMAP {
    pub bmType: LONG,
    pub bmWidth: LONG,
    pub bmHeight: LONG,
    pub bmWidthBytes: LONG,
    pub bmPlanes: WORD,
    pub bmBitsPixel: WORD,
    pub bmBits: *mut c_void,
}

impl Default for BITMAP {
    fn default() -> Self {
        Self {
            bmType: 0,
            bmWidth: 0,
            bmHeight: 0,
            bmWidthBytes: 0,
            bmPlanes: 0,
            bmBitsPixel: 0,
            bmBits: ptr::null_mut(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BLENDFUNCTION {
    pub BlendOp: u8,
    pub BlendFlags: u8,
    pub SourceConstantAlpha: u8,
    pub AlphaFormat: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MONITORINFO {
    pub cbSize: DWORD,
    pub rcMonitor: RECT,
    pub rcWork: RECT,
    pub dwFlags: DWORD,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RAWINPUTDEVICE {
    pub usUsagePage: WORD,
    pub usUsage: WORD,
    pub dwFlags: DWORD,
    pub hwndTarget: HWND,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RAWINPUTHEADER {
    pub dwType: DWORD,
    pub dwSize: DWORD,
    pub hDevice: HANDLE,
    pub wParam: WPARAM,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RAWKEYBOARD {
    pub MakeCode: WORD,
    pub Flags: WORD,
    pub Reserved: WORD,
    pub VKey: WORD,
    pub Message: UINT,
    pub ExtraInformation: DWORD,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RAWINPUT_KEYBOARD {
    pub header: RAWINPUTHEADER,
    pub keyboard: RAWKEYBOARD,
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(lpModuleName: *const u16) -> HMODULE;
    pub fn LoadLibraryW(lpLibFileName: *const u16) -> HMODULE;
    pub fn GetProcAddress(hModule: HMODULE, lpProcName: *const u8) -> *const c_void;
    pub fn GetLastError() -> DWORD;
    pub fn GetLocalTime(lpSystemTime: *mut SYSTEMTIME);
    pub fn GetUserDefaultUILanguage() -> WORD;

    pub fn CreateMutexW(lpMutexAttributes: *mut c_void, bInitialOwner: BOOL, lpName: *const u16) -> HANDLE;
    pub fn CreateEventW(
        lpEventAttributes: *mut c_void,
        bManualReset: BOOL,
        bInitialState: BOOL,
        lpName: *const u16,
    ) -> HANDLE;
    pub fn OpenEventW(dwDesiredAccess: DWORD, bInheritHandle: BOOL, lpName: *const u16) -> HANDLE;
    pub fn SetEvent(hEvent: HANDLE) -> BOOL;
    pub fn ResetEvent(hEvent: HANDLE) -> BOOL;
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD;

    pub fn CreateFileW(
        lpFileName: *const u16,
        dwDesiredAccess: DWORD,
        dwShareMode: DWORD,
        lpSecurityAttributes: *mut c_void,
        dwCreationDisposition: DWORD,
        dwFlagsAndAttributes: DWORD,
        hTemplateFile: HANDLE,
    ) -> HANDLE;
    pub fn ReadFile(
        hFile: HANDLE,
        lpBuffer: *mut u8,
        nNumberOfBytesToRead: DWORD,
        lpNumberOfBytesRead: *mut DWORD,
        lpOverlapped: *mut OVERLAPPED,
    ) -> BOOL;
    pub fn WriteFile(
        hFile: HANDLE,
        lpBuffer: *const u8,
        nNumberOfBytesToWrite: DWORD,
        lpNumberOfBytesWritten: *mut DWORD,
        lpOverlapped: *mut c_void,
    ) -> BOOL;
    pub fn CancelIo(hFile: HANDLE) -> BOOL;
    pub fn GetOverlappedResult(
        hFile: HANDLE,
        lpOverlapped: *const OVERLAPPED,
        lpNumberOfBytesTransferred: *mut DWORD,
        bWait: BOOL,
    ) -> BOOL;
    pub fn CloseHandle(hObject: HANDLE) -> BOOL;
}

#[link(name = "user32")]
extern "system" {
    pub fn SetProcessDPIAware() -> BOOL;
    pub fn RegisterClassExW(lpWndClass: *const WNDCLASSEXW) -> ATOM;
    pub fn CreateWindowExW(
        dwExStyle: DWORD,
        lpClassName: *const u16,
        lpWindowName: *const u16,
        dwStyle: DWORD,
        X: i32,
        Y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: HWND,
        hMenu: HMENU,
        hInstance: HINSTANCE,
        lpParam: *mut c_void,
    ) -> HWND;
    pub fn DefWindowProcW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn DestroyWindow(hWnd: HWND) -> BOOL;
    pub fn ShowWindow(hWnd: HWND, nCmdShow: i32) -> BOOL;
    pub fn UpdateWindow(hWnd: HWND) -> BOOL;
    pub fn SetForegroundWindow(hWnd: HWND) -> BOOL;
    pub fn IsIconic(hWnd: HWND) -> BOOL;
    pub fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: UINT, wMsgFilterMax: UINT) -> BOOL;
    pub fn IsDialogMessageW(hDlg: HWND, lpMsg: *const MSG) -> BOOL;
    pub fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    pub fn PostQuitMessage(nExitCode: i32);
    pub fn PostMessageW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> BOOL;
    pub fn SendMessageW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn SendMessageTimeoutW(
        hWnd: HWND,
        Msg: UINT,
        wParam: WPARAM,
        lParam: LPARAM,
        fuFlags: UINT,
        uTimeout: UINT,
        lpdwResult: *mut usize,
    ) -> LRESULT;
    pub fn FindWindowW(lpClassName: *const u16, lpWindowName: *const u16) -> HWND;
    pub fn RegisterHotKey(hWnd: HWND, id: i32, fsModifiers: UINT, vk: UINT) -> BOOL;
    pub fn UnregisterHotKey(hWnd: HWND, id: i32) -> BOOL;
    pub fn GetKeyState(nVirtKey: i32) -> i16;
    pub fn RegisterRawInputDevices(
        pRawInputDevices: *const RAWINPUTDEVICE,
        uiNumDevices: UINT,
        cbSize: UINT,
    ) -> BOOL;
    pub fn GetRawInputData(
        hRawInput: HRAWINPUT,
        uiCommand: UINT,
        pData: *mut c_void,
        pcbSize: *mut UINT,
        cbSizeHeader: UINT,
    ) -> UINT;
    pub fn SetWindowTextW(hWnd: HWND, lpString: *const u16) -> BOOL;
    pub fn GetWindowTextW(hWnd: HWND, lpString: *mut u16, nMaxCount: i32) -> i32;
    pub fn EnableWindow(hWnd: HWND, bEnable: BOOL) -> BOOL;
    pub fn MoveWindow(hWnd: HWND, X: i32, Y: i32, nWidth: i32, nHeight: i32, bRepaint: BOOL) -> BOOL;
    pub fn SetWindowPos(
        hWnd: HWND,
        hWndInsertAfter: HWND,
        X: i32,
        Y: i32,
        cx: i32,
        cy: i32,
        uFlags: UINT,
    ) -> BOOL;
    pub fn AdjustWindowRectEx(lpRect: *mut RECT, dwStyle: DWORD, bMenu: BOOL, dwExStyle: DWORD) -> BOOL;
    pub fn GetWindowRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn GetSystemMetrics(nIndex: i32) -> i32;
    pub fn GetSysColor(nIndex: i32) -> COLORREF;
    pub fn GetSysColorBrush(nIndex: i32) -> HBRUSH;
    pub fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: *const u16) -> HCURSOR;
    pub fn LoadImageW(
        hInst: HINSTANCE,
        name: *const u16,
        image_type: UINT,
        cx: i32,
        cy: i32,
        fuLoad: UINT,
    ) -> HANDLE;
    pub fn CreateIconIndirect(piconinfo: *mut ICONINFO) -> HICON;
    pub fn GetIconInfo(hIcon: HICON, piconinfo: *mut ICONINFO) -> BOOL;
    pub fn DestroyIcon(hIcon: HICON) -> BOOL;
    pub fn MonitorFromPoint(pt: POINT, dwFlags: DWORD) -> HMONITOR;
    pub fn GetMonitorInfoW(hMonitor: HMONITOR, lpmi: *mut MONITORINFO) -> BOOL;
    pub fn UpdateLayeredWindow(
        hWnd: HWND,
        hdcDst: HDC,
        pptDst: *const POINT,
        psize: *const SIZE,
        hdcSrc: HDC,
        pptSrc: *const POINT,
        crKey: COLORREF,
        pblend: *const BLENDFUNCTION,
        dwFlags: DWORD,
    ) -> BOOL;
    pub fn SetTimer(hWnd: HWND, nIDEvent: usize, uElapse: UINT, lpTimerFunc: *const c_void) -> usize;
    pub fn KillTimer(hWnd: HWND, uIDEvent: usize) -> BOOL;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn AppendMenuW(hMenu: HMENU, uFlags: UINT, uIDNewItem: usize, lpNewItem: *const u16) -> BOOL;
    pub fn SetMenuDefaultItem(hMenu: HMENU, uItem: UINT, fByPos: UINT) -> BOOL;
    pub fn TrackPopupMenu(
        hMenu: HMENU,
        uFlags: UINT,
        x: i32,
        y: i32,
        nReserved: i32,
        hWnd: HWND,
        prcRect: *const RECT,
    ) -> BOOL;
    pub fn DestroyMenu(hMenu: HMENU) -> BOOL;
    pub fn GetCursorPos(lpPoint: *mut POINT) -> BOOL;
    pub fn RegisterDeviceNotificationW(
        hRecipient: HANDLE,
        NotificationFilter: *const c_void,
        Flags: DWORD,
    ) -> HDEVNOTIFY;
    pub fn UnregisterDeviceNotification(Handle: HDEVNOTIFY) -> BOOL;
    pub fn GetDC(hWnd: HWND) -> HDC;
    pub fn ReleaseDC(hWnd: HWND, hDC: HDC) -> i32;
    pub fn InvalidateRect(hWnd: HWND, lpRect: *const RECT, bErase: BOOL) -> BOOL;
    pub fn FillRect(hDC: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
    pub fn DrawTextW(hdc: HDC, lpchText: *const u16, cchText: i32, lprc: *mut RECT, format: UINT) -> i32;

    #[cfg(target_pointer_width = "64")]
    pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: i32) -> isize;
    #[cfg(target_pointer_width = "64")]
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: i32, dwNewLong: isize) -> isize;

    #[cfg(target_pointer_width = "32")]
    #[link_name = "GetWindowLongW"]
    pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: i32) -> isize;
    #[cfg(target_pointer_width = "32")]
    #[link_name = "SetWindowLongW"]
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: i32, dwNewLong: isize) -> isize;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateFontW(
        cHeight: i32,
        cWidth: i32,
        cEscapement: i32,
        cOrientation: i32,
        cWeight: i32,
        bItalic: DWORD,
        bUnderline: DWORD,
        bStrikeOut: DWORD,
        iCharSet: DWORD,
        iOutPrecision: DWORD,
        iClipPrecision: DWORD,
        iQuality: DWORD,
        iPitchAndFamily: DWORD,
        pszFaceName: *const u16,
    ) -> HFONT;
    pub fn DeleteObject(ho: HGDIOBJ) -> BOOL;
    pub fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    pub fn GetObjectW(h: HGDIOBJ, c: i32, pv: *mut c_void) -> i32;
    pub fn GetDIBits(
        hdc: HDC,
        hbm: HBITMAP,
        start: UINT,
        cLines: UINT,
        lpvBits: *mut c_void,
        lpbmi: *mut BITMAPINFO,
        usage: UINT,
    ) -> i32;
    pub fn GetTextExtentPoint32W(hdc: HDC, lpString: *const u16, c: i32, psizl: *mut SIZE) -> BOOL;
    pub fn GetDeviceCaps(hdc: HDC, index: i32) -> i32;
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
    pub fn DeleteDC(hdc: HDC) -> BOOL;
    pub fn CreateDIBSection(
        hdc: HDC,
        pbmi: *const BITMAPINFO,
        usage: UINT,
        ppvBits: *mut *mut c_void,
        hSection: HANDLE,
        offset: DWORD,
    ) -> HBITMAP;
    pub fn CreateBitmap(
        nWidth: i32,
        nHeight: i32,
        nPlanes: UINT,
        nBitCount: UINT,
        lpBits: *const c_void,
    ) -> HBITMAP;
    pub fn CreateSolidBrush(color: COLORREF) -> HBRUSH;
    pub fn CreatePen(iStyle: i32, cWidth: i32, color: COLORREF) -> HGDIOBJ;
    pub fn Rectangle(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32) -> BOOL;
    pub fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    pub fn SetTextColor(hdc: HDC, color: COLORREF) -> COLORREF;
}

#[link(name = "shell32")]
extern "system" {
    pub fn Shell_NotifyIconW(dwMessage: DWORD, lpData: *const NOTIFYICONDATAW) -> BOOL;
}

#[link(name = "comctl32")]
extern "system" {
    pub fn InitCommonControlsEx(picce: *const INITCOMMONCONTROLSEX) -> BOOL;
}

#[link(name = "advapi32")]
extern "system" {
    pub fn RegOpenKeyExW(
        hKey: HKEY,
        lpSubKey: *const u16,
        ulOptions: DWORD,
        samDesired: DWORD,
        phkResult: *mut HKEY,
    ) -> LONG;
    pub fn RegQueryValueExW(
        hKey: HKEY,
        lpValueName: *const u16,
        lpReserved: *mut DWORD,
        lpType: *mut DWORD,
        lpData: *mut u8,
        lpcbData: *mut DWORD,
    ) -> LONG;
    pub fn RegSetValueExW(
        hKey: HKEY,
        lpValueName: *const u16,
        Reserved: DWORD,
        dwType: DWORD,
        lpData: *const u8,
        cbData: DWORD,
    ) -> LONG;
    pub fn RegDeleteValueW(hKey: HKEY, lpValueName: *const u16) -> LONG;
    pub fn RegCloseKey(hKey: HKEY) -> LONG;
}

struct WtsApi {
    register: Option<unsafe extern "system" fn(HWND, DWORD) -> BOOL>,
    unregister: Option<unsafe extern "system" fn(HWND) -> BOOL>,
}

fn wts_api() -> &'static WtsApi {
    static API: OnceLock<WtsApi> = OnceLock::new();
    API.get_or_init(|| unsafe {
        let hmod = LoadLibraryW(to_wide("wtsapi32.dll").as_ptr());
        if hmod.is_null() {
            return WtsApi {
                register: None,
                unregister: None,
            };
        }
        let p_reg = GetProcAddress(hmod, b"WTSRegisterSessionNotification\0".as_ptr());
        let p_unreg = GetProcAddress(hmod, b"WTSUnRegisterSessionNotification\0".as_ptr());
        WtsApi {
            register: if p_reg.is_null() { None } else { Some(transmute(p_reg)) },
            unregister: if p_unreg.is_null() { None } else { Some(transmute(p_unreg)) },
        }
    })
}

pub unsafe fn WTSRegisterSessionNotification(hWnd: HWND, dwFlags: DWORD) -> BOOL {
    match wts_api().register {
        Some(f) => f(hWnd, dwFlags),
        None => 0,
    }
}

pub unsafe fn WTSUnRegisterSessionNotification(hWnd: HWND) -> BOOL {
    match wts_api().unregister {
        Some(f) => f(hWnd),
        None => 0,
    }
}

struct HidApi {
    get_hid_guid: Option<unsafe extern "system" fn(*mut GUID)>,
    get_attributes: Option<unsafe extern "system" fn(HANDLE, *mut HIDD_ATTRIBUTES) -> u8>,
    get_preparsed: Option<unsafe extern "system" fn(HANDLE, *mut *mut c_void) -> u8>,
    free_preparsed: Option<unsafe extern "system" fn(*mut c_void) -> u8>,
    get_caps: Option<unsafe extern "system" fn(*mut c_void, *mut HIDP_CAPS) -> LONG>,
    set_output_report: Option<unsafe extern "system" fn(HANDLE, *const u8, DWORD) -> u8>,
}

fn hid_api() -> &'static HidApi {
    static API: OnceLock<HidApi> = OnceLock::new();
    API.get_or_init(|| unsafe {
        let hmod = LoadLibraryW(to_wide("hid.dll").as_ptr());
        if hmod.is_null() {
            return HidApi {
                get_hid_guid: None,
                get_attributes: None,
                get_preparsed: None,
                free_preparsed: None,
                get_caps: None,
                set_output_report: None,
            };
        }
        let p_guid = GetProcAddress(hmod, b"HidD_GetHidGuid\0".as_ptr());
        let p_attr = GetProcAddress(hmod, b"HidD_GetAttributes\0".as_ptr());
        let p_prep = GetProcAddress(hmod, b"HidD_GetPreparsedData\0".as_ptr());
        let p_free = GetProcAddress(hmod, b"HidD_FreePreparsedData\0".as_ptr());
        let p_caps = GetProcAddress(hmod, b"HidP_GetCaps\0".as_ptr());
        let p_set = GetProcAddress(hmod, b"HidD_SetOutputReport\0".as_ptr());
        HidApi {
            get_hid_guid: if p_guid.is_null() { None } else { Some(transmute(p_guid)) },
            get_attributes: if p_attr.is_null() { None } else { Some(transmute(p_attr)) },
            get_preparsed: if p_prep.is_null() { None } else { Some(transmute(p_prep)) },
            free_preparsed: if p_free.is_null() { None } else { Some(transmute(p_free)) },
            get_caps: if p_caps.is_null() { None } else { Some(transmute(p_caps)) },
            set_output_report: if p_set.is_null() { None } else { Some(transmute(p_set)) },
        }
    })
}

pub unsafe fn HidD_GetHidGuid(HidGuid: *mut GUID) {
    if let Some(f) = hid_api().get_hid_guid {
        f(HidGuid);
    }
}

pub unsafe fn HidD_GetAttributes(HidDeviceObject: HANDLE, Attributes: *mut HIDD_ATTRIBUTES) -> u8 {
    match hid_api().get_attributes {
        Some(f) => f(HidDeviceObject, Attributes),
        None => 0,
    }
}

pub unsafe fn HidD_GetPreparsedData(
    HidDeviceObject: HANDLE,
    PreparsedData: *mut *mut c_void,
) -> u8 {
    match hid_api().get_preparsed {
        Some(f) => f(HidDeviceObject, PreparsedData),
        None => 0,
    }
}

pub unsafe fn HidD_FreePreparsedData(PreparsedData: *mut c_void) -> u8 {
    match hid_api().free_preparsed {
        Some(f) => f(PreparsedData),
        None => 0,
    }
}

pub unsafe fn HidP_GetCaps(PreparsedData: *mut c_void, Capabilities: *mut HIDP_CAPS) -> LONG {
    match hid_api().get_caps {
        Some(f) => f(PreparsedData, Capabilities),
        None => -1,
    }
}

pub unsafe fn HidD_SetOutputReport(
    HidDeviceObject: HANDLE,
    ReportBuffer: *const u8,
    ReportBufferLength: DWORD,
) -> u8 {
    match hid_api().set_output_report {
        Some(f) => f(HidDeviceObject, ReportBuffer, ReportBufferLength),
        None => 0,
    }
}

#[link(name = "setupapi")]
extern "system" {
    pub fn SetupDiGetClassDevsW(
        ClassGuid: *const GUID,
        Enumerator: *const u16,
        hwndParent: HWND,
        Flags: DWORD,
    ) -> HDEVINFO;
    pub fn SetupDiEnumDeviceInterfaces(
        DeviceInfoSet: HDEVINFO,
        DeviceInfoData: *mut c_void,
        InterfaceClassGuid: *const GUID,
        MemberIndex: DWORD,
        DeviceInterfaceData: *mut SP_DEVICE_INTERFACE_DATA,
    ) -> BOOL;
    pub fn SetupDiGetDeviceInterfaceDetailW(
        DeviceInfoSet: HDEVINFO,
        DeviceInterfaceData: *mut SP_DEVICE_INTERFACE_DATA,
        DeviceInterfaceDetailData: *mut c_void,
        DeviceInterfaceDetailDataSize: DWORD,
        RequiredSize: *mut DWORD,
        DeviceInfoData: *mut c_void,
    ) -> BOOL;
    pub fn SetupDiDestroyDeviceInfoList(DeviceInfoSet: HDEVINFO) -> BOOL;
}

// Utilidades auxiliares
pub fn to_wide(s: &str) -> Vec<u16> {
    let mut v: Vec<u16> = s.encode_utf16().collect();
    v.push(0);
    v
}

pub const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

pub const fn loword(v: usize) -> WORD {
    (v & 0xFFFF) as WORD
}

pub const fn hiword(v: usize) -> WORD {
    ((v >> 16) & 0xFFFF) as WORD
}

pub fn local_time_hms() -> String {
    let mut st = SYSTEMTIME::default();
    unsafe {
        GetLocalTime(&mut st);
    }
    format!("{:02}:{:02}:{:02}", st.wHour, st.wMinute, st.wSecond)
}

/// Habilita PerMonitorV2 DPI Awareness si está disponible en Windows 10/11,
/// con respaldo a SetProcessDPIAware.
pub fn enable_high_dpi() {
    unsafe {
        let user32_name = to_wide("user32.dll");
        let hmod = GetModuleHandleW(user32_name.as_ptr());
        if !hmod.is_null() {
            let proc = GetProcAddress(hmod, b"SetProcessDpiAwarenessContext\0".as_ptr());
            if !proc.is_null() {
                let func: unsafe extern "system" fn(isize) -> BOOL = std::mem::transmute(proc);
                // DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 == -4
                if func(-4) != 0 {
                    return;
                }
            }
        }
        let _ = SetProcessDPIAware();
    }
}

/// Obtiene el DPI real de la ventana (o del escritorio si la API no existe).
pub fn get_window_dpi(hwnd: HWND) -> u32 {
    unsafe {
        if !hwnd.is_null() {
            let user32_name = to_wide("user32.dll");
            let hmod = GetModuleHandleW(user32_name.as_ptr());
            if !hmod.is_null() {
                let proc = GetProcAddress(hmod, b"GetDpiForWindow\0".as_ptr());
                if !proc.is_null() {
                    let func: unsafe extern "system" fn(HWND) -> UINT = std::mem::transmute(proc);
                    let dpi = func(hwnd);
                    if dpi >= 96 {
                        return dpi;
                    }
                }
            }
        }
        let hdc = GetDC(ptr::null_mut());
        if !hdc.is_null() {
            let dpi = GetDeviceCaps(hdc, LOGPIXELSX);
            ReleaseDC(ptr::null_mut(), hdc);
            if dpi >= 96 {
                return dpi as u32;
            }
        }
        96
    }
}

/// Obtiene el DPI efectivo de un monitor usando shcore.dll si está disponible,
/// con respaldo a `get_window_dpi(null)`.
pub fn get_monitor_dpi(hmon: HMONITOR) -> u32 {
    type GetDpiForMonitorFn = unsafe extern "system" fn(HMONITOR, i32, *mut UINT, *mut UINT) -> LONG;

    fn load_fn() -> Option<GetDpiForMonitorFn> {
        static API: OnceLock<Option<GetDpiForMonitorFn>> = OnceLock::new();
        *API.get_or_init(|| unsafe {
            let hmod = LoadLibraryW(to_wide("shcore.dll").as_ptr());
            if hmod.is_null() {
                return None;
            }
            let proc = GetProcAddress(hmod, b"GetDpiForMonitor\0".as_ptr());
            if proc.is_null() {
                None
            } else {
                Some(transmute(proc))
            }
        })
    }

    if !hmon.is_null() {
        if let Some(func) = load_fn() {
            let mut dpi_x: UINT = 0;
            let mut dpi_y: UINT = 0;
            // MDT_EFFECTIVE_DPI == 0
            if unsafe { func(hmon, 0, &mut dpi_x, &mut dpi_y) } == 0 && dpi_x >= 96 {
                return dpi_x;
            }
        }
    }

    get_window_dpi(ptr::null_mut())
}

pub fn init_common_controls() {
    let icc = INITCOMMONCONTROLSEX {
        dwSize: size_of::<INITCOMMONCONTROLSEX>() as DWORD,
        dwICC: ICC_STANDARD_CLASSES | ICC_UPDOWN_CLASS,
    };
    unsafe {
        let _ = InitCommonControlsEx(&icc);
    }
}

/// Devuelve `true` si Bloq Mayús (`VK_CAPITAL`) está actualmente activado.
pub fn is_caps_lock_on() -> bool {
    unsafe { (GetKeyState(VK_CAPITAL as i32) & 0x0001) != 0 }
}
