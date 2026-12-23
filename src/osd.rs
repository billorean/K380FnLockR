use std::ffi::c_void;
use std::mem::size_of;
use std::ptr;

use crate::win32::{
    get_monitor_dpi, rgb, to_wide, CreateCompatibleDC, CreateDIBSection, CreateFontW,
    CreateWindowExW, DefWindowProcW, DeleteDC, DeleteObject, DestroyWindow, DrawTextW, GetCursorPos,
    GetDC, GetMonitorInfoW, GetTextExtentPoint32W, GetWindowLongPtrW, KillTimer, MonitorFromPoint,
    RegisterClassExW, ReleaseDC, SelectObject, SetBkMode, SetTextColor, SetTimer,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, UpdateLayeredWindow, AC_SRC_ALPHA, AC_SRC_OVER,
    ANTIALIASED_QUALITY, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, CLIP_DEFAULT_PRECIS,
    DEFAULT_CHARSET, DEFAULT_PITCH, DIB_RGB_COLORS, DT_CENTER, DT_SINGLELINE, DT_VCENTER, DWORD,
    FW_SEMIBOLD, GWLP_USERDATA, HINSTANCE, HWND, HWND_TOPMOST, LPARAM, LRESULT, MONITORINFO,
    MONITOR_DEFAULTTONEAREST, OUT_DEFAULT_PRECIS, POINT, RECT, SIZE, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SWP_SHOWWINDOW, SW_HIDE, SW_SHOWNOACTIVATE, TRANSPARENT, UINT, ULW_ALPHA,
    WM_DESTROY, WM_TIMER, WNDCLASSEXW, WPARAM, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

const OSD_CLASS_NAME: &str = "K380FnLockR_Osd";
const TIMER_OSD_HOLD: usize = 1;
const TIMER_OSD_FADE: usize = 2;

const HOLD_MS: UINT = 1050;
const FADE_TICK_MS: UINT = 20;
const MAX_ALPHA: u8 = 232;
const FADE_STEP: u8 = 20;

const OSD_SCALE: f32 = 1.5;
const BASE_MIN_WIDTH: f32 = 152.0 * OSD_SCALE; // 228.0 px a 96 DPI
const BASE_HEIGHT: f32 = 42.0 * OSD_SCALE; // 63.0 px a 96 DPI
const BASE_RADIUS: f32 = 12.0 * OSD_SCALE; // 18.0 px a 96 DPI
const BASE_DOT_CX: f32 = 22.0 * OSD_SCALE; // 33.0 px a 96 DPI
const BASE_DOT_R: f32 = 4.5 * OSD_SCALE; // 6.75 px a 96 DPI
const BASE_TEXT_LEFT: f32 = 34.0 * OSD_SCALE; // 51.0 px a 96 DPI
const BASE_TEXT_RIGHT_PAD: f32 = 14.0 * OSD_SCALE; // 21.0 px a 96 DPI
const BASE_TEXT_SIDE_BREATHING: f32 = 28.0; // margen interno combinado para centrar etiquetas largas
const BASE_FONT_PT: f32 = 10.5 * OSD_SCALE; // 15.75 pt

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct OsdMetrics {
    pub w: i32,
    pub h: i32,
    pub radius: f32,
    pub dot_cx: f32,
    pub dot_r: f32,
    pub border_px: f32,
    pub text_left: i32,
    pub text_right: i32,
    pub font_height: i32,
}

pub(crate) fn compute_font_height(dpi: u32) -> i32 {
    -((BASE_FONT_PT * (dpi as f32) / 72.0).round() as i32)
}

pub(crate) fn compute_osd_metrics(dpi: u32, measured_text_w: i32) -> OsdMetrics {
    let factor = (dpi as f32) / 96.0;
    let scale = |px: f32| -> i32 { (px * factor).round() as i32 };

    let min_w = scale(BASE_MIN_WIDTH);
    let h = scale(BASE_HEIGHT);
    let text_left = scale(BASE_TEXT_LEFT);
    let right_pad = scale(BASE_TEXT_RIGHT_PAD);
    let needed_w =
        text_left + measured_text_w.max(0) + scale(BASE_TEXT_SIDE_BREATHING) + right_pad;
    let w = needed_w.max(min_w);

    OsdMetrics {
        w,
        h,
        radius: BASE_RADIUS * factor,
        dot_cx: BASE_DOT_CX * factor,
        dot_r: BASE_DOT_R * factor,
        border_px: (1.5 * factor).max(1.35),
        text_left,
        text_right: w - right_pad,
        font_height: compute_font_height(dpi),
    }
}

struct OsdState {
    alpha: u8,
    fading: bool,
    visible: bool,
}

pub struct OsdWindow {
    hwnd: HWND,
}

impl OsdWindow {
    pub fn new(hinstance: HINSTANCE) -> Self {
        let class_name = to_wide(OSD_CLASS_NAME);
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as UINT,
            style: 0,
            lpfnWndProc: Some(osd_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: ptr::null_mut(),
            hCursor: ptr::null_mut(),
            hbrBackground: ptr::null_mut(),
            lpszMenuName: ptr::null(),
            lpszClassName: class_name.as_ptr(),
            hIconSm: ptr::null_mut(),
        };

        let hwnd = unsafe {
            RegisterClassExW(&wc);
            CreateWindowExW(
                WS_EX_TOPMOST
                    | WS_EX_TOOLWINDOW
                    | WS_EX_NOACTIVATE
                    | WS_EX_LAYERED
                    | WS_EX_TRANSPARENT,
                class_name.as_ptr(),
                to_wide("").as_ptr(),
                WS_POPUP,
                0,
                0,
                1,
                1,
                ptr::null_mut(),
                ptr::null_mut(),
                hinstance,
                ptr::null_mut(),
            )
        };

        if !hwnd.is_null() {
            let state = Box::new(OsdState {
                alpha: MAX_ALPHA,
                fading: false,
                visible: false,
            });
            unsafe {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);
            }
        }

        Self { hwnd }
    }

    pub fn show(&mut self, label: &str, enabled: bool) {
        if self.hwnd.is_null() {
            return;
        }

        unsafe {
            let mut cursor = POINT::default();
            let _ = GetCursorPos(&mut cursor);
            let hmon = MonitorFromPoint(cursor, MONITOR_DEFAULTTONEAREST);

            let mut mi = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as DWORD,
                rcMonitor: RECT::default(),
                rcWork: RECT::default(),
                dwFlags: 0,
            };
            if GetMonitorInfoW(hmon, &mut mi) == 0 {
                return;
            }

            let dpi = get_monitor_dpi(hmon);
            let scale = |px: f32| -> i32 { (px * (dpi as f32) / 96.0).round() as i32 };

            let screen_dc = GetDC(ptr::null_mut());
            if screen_dc.is_null() {
                return;
            }

            let main_dc = CreateCompatibleDC(screen_dc);
            let scratch_dc = CreateCompatibleDC(screen_dc);

            let font_h = compute_font_height(dpi);
            let font = CreateFontW(
                font_h,
                0,
                0,
                0,
                FW_SEMIBOLD,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                ANTIALIASED_QUALITY,
                DEFAULT_PITCH,
                to_wide("Segoe UI").as_ptr(),
            );

            let label_w: Vec<u16> = label.encode_utf16().collect();
            let mut measured_text_w = 0;
            if !scratch_dc.is_null() {
                let old_font = if !font.is_null() {
                    SelectObject(scratch_dc, font)
                } else {
                    ptr::null_mut()
                };
                let mut text_sz = SIZE::default();
                if GetTextExtentPoint32W(
                    scratch_dc,
                    label_w.as_ptr(),
                    label_w.len() as i32,
                    &mut text_sz,
                ) != 0
                {
                    measured_text_w = text_sz.cx;
                }
                if !font.is_null() {
                    SelectObject(scratch_dc, old_font);
                }
            }

            let metrics = compute_osd_metrics(dpi, measured_text_w);
            let w = metrics.w;
            let h = metrics.h;
            let radius = metrics.radius;

            let work_w = mi.rcWork.right - mi.rcWork.left;
            let work_h = mi.rcWork.bottom - mi.rcWork.top;
            let margin_bottom = ((work_h as f32) * 0.10).round() as i32;
            let offset_y = margin_bottom.max(scale(48.0));

            let dst_x = mi.rcWork.left + (work_w - w) / 2;
            let dst_y = mi.rcWork.bottom - h - offset_y;

            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as DWORD,
                    biWidth: w,
                    biHeight: -h, // top-down
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB,
                    biSizeImage: (w * h * 4) as DWORD,
                    biXPelsPerMeter: 0,
                    biYPelsPerMeter: 0,
                    biClrUsed: 0,
                    biClrImportant: 0,
                },
                bmiColors: [0],
            };

            let mut main_bits: *mut c_void = ptr::null_mut();
            let main_bmp =
                CreateDIBSection(screen_dc, &bmi, DIB_RGB_COLORS, &mut main_bits, ptr::null_mut(), 0);
            let mut scratch_bits: *mut c_void = ptr::null_mut();
            let scratch_bmp = CreateDIBSection(
                screen_dc,
                &bmi,
                DIB_RGB_COLORS,
                &mut scratch_bits,
                ptr::null_mut(),
                0,
            );

            if !main_dc.is_null()
                && !scratch_dc.is_null()
                && !main_bmp.is_null()
                && !scratch_bmp.is_null()
                && !main_bits.is_null()
                && !scratch_bits.is_null()
            {
                let old_main = SelectObject(main_dc, main_bmp);
                let old_scratch = SelectObject(scratch_dc, scratch_bmp);

                let main_px = std::slice::from_raw_parts_mut(main_bits as *mut u8, (w * h * 4) as usize);
                let scratch_px =
                    std::slice::from_raw_parts_mut(scratch_bits as *mut u8, (w * h * 4) as usize);
                scratch_px.fill(0);

                // 1. Fondo pill oscuro redondeado (#181818) + borde sutil (#3F3F3F) + punto de estado
                let half_w = (w as f32) * 0.5;
                let half_h = (h as f32) * 0.5;
                let dot_cx = metrics.dot_cx;
                let dot_cy = half_h;
                let dot_r = metrics.dot_r;
                let border_px = metrics.border_px;
                let (dot_r_col, dot_g_col, dot_b_col) = if enabled {
                    (45.0_f32, 140.0_f32, 255.0_f32) // #2D8CFF (ON)
                } else {
                    (140.0_f32, 140.0_f32, 140.0_f32) // #8C8C8C (OFF)
                };

                for y in 0..h {
                    let py = (y as f32) + 0.5;
                    for x in 0..w {
                        let px = (x as f32) + 0.5;
                        let d = rounded_rect_sdf(px - half_w, py - half_h, half_w - 0.5, half_h - 0.5, radius);
                        let cov = (0.5 - d).clamp(0.0, 1.0);
                        let idx = ((y * w + x) * 4) as usize;

                        if cov <= 0.0 {
                            main_px[idx] = 0;
                            main_px[idx + 1] = 0;
                            main_px[idx + 2] = 0;
                            main_px[idx + 3] = 0;
                            continue;
                        }

                        // Borde sutil escalado por DPI
                        let border_cov = if d > -border_px {
                            (d + border_px).clamp(0.0, 1.0)
                        } else {
                            0.0
                        };

                        let mut r_col = 24.0 * (1.0 - border_cov) + 63.0 * border_cov;
                        let mut g_col = 24.0 * (1.0 - border_cov) + 63.0 * border_cov;
                        let mut b_col = 24.0 * (1.0 - border_cov) + 63.0 * border_cov;

                        // Punto indicador circular con antialiasing
                        let dx = px - dot_cx;
                        let dy = py - dot_cy;
                        let dist_dot = (dx * dx + dy * dy).sqrt();
                        let dot_cov = (dot_r + 0.5 - dist_dot).clamp(0.0, 1.0);
                        if dot_cov > 0.0 {
                            r_col = r_col * (1.0 - dot_cov) + dot_r_col * dot_cov;
                            g_col = g_col * (1.0 - dot_cov) + dot_g_col * dot_cov;
                            b_col = b_col * (1.0 - dot_cov) + dot_b_col * dot_cov;
                        }

                        let a = (cov * 255.0).round().clamp(0.0, 255.0);
                        let af = a / 255.0;
                        main_px[idx] = (b_col * af).round().clamp(0.0, 255.0) as u8;
                        main_px[idx + 1] = (g_col * af).round().clamp(0.0, 255.0) as u8;
                        main_px[idx + 2] = (r_col * af).round().clamp(0.0, 255.0) as u8;
                        main_px[idx + 3] = a as u8;
                    }
                }

                // 2. Renderizar texto blanco en DIB auxiliar con ANTIALIASED_QUALITY
                let old_font = if !font.is_null() {
                    SelectObject(scratch_dc, font)
                } else {
                    ptr::null_mut()
                };

                SetBkMode(scratch_dc, TRANSPARENT);
                SetTextColor(scratch_dc, rgb(255, 255, 255));
                let mut rc = RECT {
                    left: metrics.text_left,
                    top: 0,
                    right: metrics.text_right,
                    bottom: h,
                };
                DrawTextW(
                    scratch_dc,
                    label_w.as_ptr(),
                    label_w.len() as i32,
                    &mut rc,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                );

                if !font.is_null() {
                    SelectObject(scratch_dc, old_font);
                }

                // 3. Componer texto #F5F5F5 preservando el canal alfa del pill
                for i in (0..main_px.len()).step_by(4) {
                    let t = scratch_px[i]
                        .max(scratch_px[i + 1])
                        .max(scratch_px[i + 2]);
                    if t > 0 && main_px[i + 3] > 0 {
                        let tf = (t as f32) / 255.0;
                        let dst_a = (main_px[i + 3] as f32) / 255.0;
                        let txt = 245.0 * dst_a;
                        main_px[i] = ((main_px[i] as f32) * (1.0 - tf) + txt * tf)
                            .round()
                            .clamp(0.0, 255.0) as u8;
                        main_px[i + 1] = ((main_px[i + 1] as f32) * (1.0 - tf) + txt * tf)
                            .round()
                            .clamp(0.0, 255.0) as u8;
                        main_px[i + 2] = ((main_px[i + 2] as f32) * (1.0 - tf) + txt * tf)
                            .round()
                            .clamp(0.0, 255.0) as u8;
                    }
                }

                // 4. Presentar con UpdateLayeredWindow y reiniciar timers
                let pt_dst = POINT { x: dst_x, y: dst_y };
                let pt_src = POINT { x: 0, y: 0 };
                let sz = SIZE { cx: w, cy: h };
                let blend = BLENDFUNCTION {
                    BlendOp: AC_SRC_OVER,
                    BlendFlags: 0,
                    SourceConstantAlpha: MAX_ALPHA,
                    AlphaFormat: AC_SRC_ALPHA,
                };
                let _ = UpdateLayeredWindow(
                    self.hwnd,
                    screen_dc,
                    &pt_dst,
                    &sz,
                    main_dc,
                    &pt_src,
                    0,
                    &blend,
                    ULW_ALPHA,
                );

                SelectObject(scratch_dc, old_scratch);
                SelectObject(main_dc, old_main);
            }

            if !font.is_null() {
                DeleteObject(font);
            }
            if !scratch_bmp.is_null() {
                DeleteObject(scratch_bmp);
            }
            if !main_bmp.is_null() {
                DeleteObject(main_bmp);
            }
            if !scratch_dc.is_null() {
                DeleteDC(scratch_dc);
            }
            if !main_dc.is_null() {
                DeleteDC(main_dc);
            }
            ReleaseDC(ptr::null_mut(), screen_dc);

            let state_ptr = GetWindowLongPtrW(self.hwnd, GWLP_USERDATA) as *mut OsdState;
            let was_visible = if !state_ptr.is_null() {
                let prev = (*state_ptr).visible;
                (*state_ptr).alpha = MAX_ALPHA;
                (*state_ptr).fading = false;
                (*state_ptr).visible = true;
                prev
            } else {
                false
            };

            if !was_visible {
                ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            }
            SetWindowPos(
                self.hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );

            KillTimer(self.hwnd, TIMER_OSD_FADE);
            KillTimer(self.hwnd, TIMER_OSD_HOLD);
            SetTimer(self.hwnd, TIMER_OSD_HOLD, HOLD_MS, ptr::null());
        }
    }

    pub fn destroy(&mut self) {
        if !self.hwnd.is_null() {
            unsafe {
                KillTimer(self.hwnd, TIMER_OSD_HOLD);
                KillTimer(self.hwnd, TIMER_OSD_FADE);
                DestroyWindow(self.hwnd);
            }
            self.hwnd = ptr::null_mut();
        }
    }
}

fn rounded_rect_sdf(px: f32, py: f32, half_w: f32, half_h: f32, radius: f32) -> f32 {
    let qx = px.abs() - (half_w - radius);
    let qy = py.abs() - (half_h - radius);
    let ox = qx.max(0.0);
    let oy = qy.max(0.0);
    let outside = (ox * ox + oy * oy).sqrt();
    let inside = qx.max(qy).min(0.0);
    outside + inside - radius
}

unsafe extern "system" fn osd_wnd_proc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut OsdState;

    match msg {
        WM_TIMER => {
            if !state_ptr.is_null() {
                let state = &mut *state_ptr;
                if wparam == TIMER_OSD_HOLD {
                    KillTimer(hwnd, TIMER_OSD_HOLD);
                    state.fading = true;
                    SetTimer(hwnd, TIMER_OSD_FADE, FADE_TICK_MS, ptr::null());
                } else if wparam == TIMER_OSD_FADE && state.fading {
                    if state.alpha <= FADE_STEP {
                        state.alpha = 0;
                        state.fading = false;
                        state.visible = false;
                        KillTimer(hwnd, TIMER_OSD_FADE);
                        ShowWindow(hwnd, SW_HIDE);
                    } else {
                        state.alpha -= FADE_STEP;
                        let blend = BLENDFUNCTION {
                            BlendOp: AC_SRC_OVER,
                            BlendFlags: 0,
                            SourceConstantAlpha: state.alpha,
                            AlphaFormat: AC_SRC_ALPHA,
                        };
                        let _ = UpdateLayeredWindow(
                            hwnd,
                            ptr::null_mut(),
                            ptr::null(),
                            ptr::null(),
                            ptr::null_mut(),
                            ptr::null(),
                            0,
                            &blend,
                            ULW_ALPHA,
                        );
                    }
                }
            }
            return 0;
        }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_OSD_HOLD);
            KillTimer(hwnd, TIMER_OSD_FADE);
            if !state_ptr.is_null() {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                drop(Box::from_raw(state_ptr));
            }
            return 0;
        }
        _ => {}
    }

    DefWindowProcW(hwnd, msg, wparam, lparam)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metrics_scale_150_percent_at_96_and_144_dpi() {
        let m96 = compute_osd_metrics(96, 110);
        assert_eq!(m96.w, 228);
        assert_eq!(m96.h, 63);
        assert_eq!(m96.text_left, 51);
        assert_eq!(m96.text_right, 228 - 21);
        assert!((m96.radius - 18.0).abs() < 0.01);
        assert!((m96.dot_r - 6.75).abs() < 0.01);
        assert_eq!(m96.font_height, -21);

        let m144 = compute_osd_metrics(144, 165);
        assert_eq!(m144.w, 342);
        assert_eq!(m144.h, 95);
        assert!((m144.radius - 27.0).abs() < 0.01);
        assert!((m144.border_px - 2.25).abs() < 0.01);
    }

    #[test]
    fn metrics_expand_width_for_long_labels_without_clipping() {
        let long_text_w = 180;
        let m = compute_osd_metrics(96, long_text_w);
        assert!(m.w > 228);
        assert!(m.text_right - m.text_left >= long_text_w + 28);
    }
}
