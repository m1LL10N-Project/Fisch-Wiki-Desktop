#![allow(non_snake_case, non_camel_case_types, dead_code, clippy::upper_case_acronyms)]

use std::ffi::c_void;

pub type HWND = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HMODULE = *mut c_void;
pub type HDC = *mut c_void;
pub type HBITMAP = *mut c_void;
pub type HGDIOBJ = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HICON = *mut c_void;
pub type HCURSOR = *mut c_void;
pub type HMONITOR = *mut c_void;
pub type HRGN = *mut c_void;
pub type BOOL = i32;
pub type HRESULT = i32;
pub type UINT = u32;
pub type DWORD = u32;
pub type WORD = u16;
pub type BYTE = u8;
pub type ATOM = u16;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type PCWSTR = *const u16;
pub type PWSTR = *mut u16;

pub type WNDPROC = Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>;
pub type TIMERPROC = Option<unsafe extern "system" fn(HWND, UINT, usize, DWORD)>;

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SIZE {
    pub cx: i32,
    pub cy: i32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MONITORINFO {
    pub cbSize: DWORD,
    pub rcMonitor: RECT,
    pub rcWork: RECT,
    pub dwFlags: DWORD,
}

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cbSize: UINT,
    pub style: UINT,
    pub lpfnWndProc: WNDPROC,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HCURSOR,
    pub hbrBackground: HBRUSH,
    pub lpszMenuName: PCWSTR,
    pub lpszClassName: PCWSTR,
    pub hIconSm: HICON,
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
pub struct BLENDFUNCTION {
    pub BlendOp: BYTE,
    pub BlendFlags: BYTE,
    pub SourceConstantAlpha: BYTE,
    pub AlphaFormat: BYTE,
}

#[repr(C)]
pub struct BITMAPINFOHEADER {
    pub biSize: DWORD,
    pub biWidth: i32,
    pub biHeight: i32,
    pub biPlanes: WORD,
    pub biBitCount: WORD,
    pub biCompression: DWORD,
    pub biSizeImage: DWORD,
    pub biXPelsPerMeter: i32,
    pub biYPelsPerMeter: i32,
    pub biClrUsed: DWORD,
    pub biClrImportant: DWORD,
}

#[repr(C)]
pub struct BITMAPINFO {
    pub bmiHeader: BITMAPINFOHEADER,
    pub bmiColors: [u32; 1],
}

#[repr(C)]
#[derive(Copy, Clone, PartialEq, Eq)]
pub struct GUID {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

#[repr(C)]
pub struct GdiplusStartupInput {
    pub GdiplusVersion: u32,
    pub DebugEventCallback: *mut c_void,
    pub SuppressBackgroundThread: BOOL,
    pub SuppressExternalCodecs: BOOL,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct GpPointF {
    pub x: f32,
    pub y: f32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct GpRectF {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[repr(C)]
pub struct PAINTSTRUCT {
    pub hdc: HDC,
    pub fErase: BOOL,
    pub rcPaint: RECT,
    pub fRestore: BOOL,
    pub fIncUpdate: BOOL,
    pub rgbReserved: [u8; 32],
}

// Constants
pub const WS_OVERLAPPEDWINDOW: DWORD = 0x00CF_0000;
pub const WS_POPUP: DWORD = 0x8000_0000;
pub const WS_CLIPCHILDREN: DWORD = 0x0200_0000;
pub const WS_EX_LAYERED: DWORD = 0x0008_0000;
pub const WS_EX_TOPMOST: DWORD = 0x0000_0008;
pub const WS_EX_TOOLWINDOW: DWORD = 0x0000_0080;

pub const CS_HREDRAW: UINT = 0x0002;
pub const CS_VREDRAW: UINT = 0x0001;

pub const WM_DESTROY: UINT = 0x0002;
pub const WM_SIZE: UINT = 0x0005;
pub const WM_PAINT: UINT = 0x000F;
pub const WM_CLOSE: UINT = 0x0010;
pub const WM_ERASEBKGND: UINT = 0x0014;
pub const WM_NCACTIVATE: UINT = 0x0086;
pub const WM_KEYDOWN: UINT = 0x0100;
pub const WM_TIMER: UINT = 0x0113;
pub const WM_LBUTTONDOWN: UINT = 0x0201;
pub const WM_APP: UINT = 0x8000;
pub const WM_APP_WEBVIEW_READY: UINT = WM_APP + 1;
pub const WM_APP_EXTRACT_DONE: UINT = WM_APP + 2;
pub const WM_APP_EXTRACT_FAIL: UINT = WM_APP + 3;

pub const SW_HIDE: i32 = 0;
pub const SW_SHOWNORMAL: i32 = 1;
pub const SW_SHOW: i32 = 5;

pub const HWND_TOPMOST: HWND = (-1isize) as HWND;
pub const HWND_TOP: HWND = std::ptr::null_mut();
pub const SWP_NOMOVE: UINT = 0x0002;
pub const SWP_NOSIZE: UINT = 0x0001;
pub const SWP_NOZORDER: UINT = 0x0004;
pub const SWP_NOACTIVATE: UINT = 0x0010;
pub const SWP_SHOWWINDOW: UINT = 0x0040;
pub const SWP_FRAMECHANGED: UINT = 0x0020;

pub const RDW_INVALIDATE: UINT = 0x0001;
pub const RDW_FRAME: UINT = 0x0400;
pub const RDW_UPDATENOW: UINT = 0x0100;

pub const ULW_ALPHA: DWORD = 0x0000_0002;
pub const AC_SRC_OVER: BYTE = 0;
pub const AC_SRC_ALPHA: BYTE = 1;
pub const BI_RGB: DWORD = 0;
pub const DIB_RGB_COLORS: UINT = 0;

pub const MONITOR_DEFAULTTONEAREST: DWORD = 2;
pub const IDC_ARROW: PCWSTR = 32512 as PCWSTR;
pub const MB_ICONERROR: UINT = 0x10;
pub const DWMWA_USE_IMMERSIVE_DARK_MODE: i32 = 20;
pub const COINIT_APARTMENTTHREADED: DWORD = 0x2;

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(lpModuleName: PCWSTR) -> HMODULE;
    pub fn LoadLibraryW(lpLibFileName: PCWSTR) -> HMODULE;
    pub fn GetProcAddress(hModule: HMODULE, lpProcName: *const u8) -> *mut c_void;
    pub fn GetEnvironmentVariableW(lpName: PCWSTR, lpBuffer: PWSTR, nSize: DWORD) -> DWORD;
    pub fn GetFileAttributesW(lpFileName: PCWSTR) -> DWORD;
    pub fn CreateDirectoryW(lpPathName: PCWSTR, lpSecurityAttributes: *mut c_void) -> BOOL;
    pub fn GetModuleFileNameW(hModule: HMODULE, lpFilename: PWSTR, nSize: DWORD) -> DWORD;
    pub fn GetTickCount64() -> u64;
}

#[link(name = "user32")]
extern "system" {
    pub fn SetProcessDPIAware() -> BOOL;
    pub fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> ATOM;
    pub fn CreateWindowExW(
        dwExStyle: DWORD,
        lpClassName: PCWSTR,
        lpWindowName: PCWSTR,
        dwStyle: DWORD,
        x: i32,
        y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: HWND,
        hMenu: *mut c_void,
        hInstance: HINSTANCE,
        lpParam: *mut c_void,
    ) -> HWND;
    pub fn DefWindowProcW(hWnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn DestroyWindow(hWnd: HWND) -> BOOL;
    pub fn ShowWindow(hWnd: HWND, nCmdShow: i32) -> BOOL;
    pub fn UpdateWindow(hWnd: HWND) -> BOOL;
    pub fn SetForegroundWindow(hWnd: HWND) -> BOOL;
    pub fn SetWindowPos(
        hWnd: HWND,
        hWndInsertAfter: HWND,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        uFlags: UINT,
    ) -> BOOL;
    pub fn GetClientRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn GetCursorPos(lpPoint: *mut POINT) -> BOOL;
    pub fn MonitorFromPoint(pt: POINT, dwFlags: DWORD) -> HMONITOR;
    pub fn GetMonitorInfoW(hMonitor: HMONITOR, lpmi: *mut MONITORINFO) -> BOOL;
    pub fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: PCWSTR) -> HCURSOR;
    pub fn SetTimer(hWnd: HWND, nIDEvent: usize, uElapse: UINT, lpTimerFunc: TIMERPROC) -> usize;
    pub fn KillTimer(hWnd: HWND, uIDEvent: usize) -> BOOL;
    pub fn PostMessageW(hWnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> BOOL;
    pub fn PostQuitMessage(nExitCode: i32);
    pub fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: UINT, wMsgFilterMax: UINT) -> BOOL;
    pub fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    pub fn GetDC(hWnd: HWND) -> HDC;
    pub fn ReleaseDC(hWnd: HWND, hDC: HDC) -> i32;
    pub fn BeginPaint(hWnd: HWND, lpPaint: *mut PAINTSTRUCT) -> HDC;
    pub fn EndPaint(hWnd: HWND, lpPaint: *const PAINTSTRUCT) -> BOOL;
    pub fn FillRect(hDC: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
    pub fn UpdateLayeredWindow(
        hWnd: HWND,
        hdcDst: HDC,
        pptDst: *const POINT,
        psize: *const SIZE,
        hdcSrc: HDC,
        pptSrc: *const POINT,
        crKey: DWORD,
        pblend: *const BLENDFUNCTION,
        dwFlags: DWORD,
    ) -> BOOL;
    pub fn MessageBoxW(hWnd: HWND, lpText: PCWSTR, lpCaption: PCWSTR, uType: UINT) -> i32;
    pub fn FindWindowW(lpClassName: PCWSTR, lpWindowName: PCWSTR) -> HWND;
    pub fn IsIconic(hWnd: HWND) -> BOOL;
    pub fn DestroyIcon(hIcon: HICON) -> BOOL;
    pub fn RedrawWindow(hWnd: HWND, lprcUpdate: *const RECT, hrgnUpdate: HRGN, flags: UINT) -> BOOL;
    pub fn IsWindowVisible(hWnd: HWND) -> BOOL;
    pub fn GetForegroundWindow() -> HWND;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
    pub fn DeleteDC(hdc: HDC) -> BOOL;
    pub fn CreateDIBSection(
        hdc: HDC,
        pbmi: *const BITMAPINFO,
        usage: UINT,
        ppvBits: *mut *mut c_void,
        hSection: *mut c_void,
        offset: DWORD,
    ) -> HBITMAP;
    pub fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    pub fn DeleteObject(ho: HGDIOBJ) -> BOOL;
    pub fn CreateSolidBrush(color: DWORD) -> HBRUSH;
    pub fn GetDeviceCaps(hdc: HDC, index: i32) -> i32;
}

#[link(name = "ole32")]
extern "system" {
    pub fn CoInitializeEx(pvReserved: *mut c_void, dwCoInit: DWORD) -> HRESULT;
    pub fn CoUninitialize();
    pub fn CoTaskMemFree(pv: *mut c_void);
}

#[link(name = "shell32")]
extern "system" {
    pub fn ShellExecuteW(
        hwnd: HWND,
        lpOperation: PCWSTR,
        lpFile: PCWSTR,
        lpParameters: PCWSTR,
        lpDirectory: PCWSTR,
        nShowCmd: i32,
    ) -> HINSTANCE;
}

// dwmapi / shlwapi / gdiplus are loaded dynamically via LoadLibraryW + GetProcAddress
// so zero extra import libraries are required with self-contained rust-mingw.
pub struct DynGdiPlus {
    pub gdiplus_startup: unsafe extern "system" fn(*mut usize, *const GdiplusStartupInput, *mut c_void) -> i32,
    pub gdiplus_shutdown: unsafe extern "system" fn(usize),
    pub create_from_hdc: unsafe extern "system" fn(HDC, *mut *mut c_void) -> i32,
    pub delete_graphics: unsafe extern "system" fn(*mut c_void) -> i32,
    pub set_smoothing_mode: unsafe extern "system" fn(*mut c_void, i32) -> i32,
    pub set_interpolation_mode: unsafe extern "system" fn(*mut c_void, i32) -> i32,
    pub set_pixel_offset_mode: unsafe extern "system" fn(*mut c_void, i32) -> i32,
    pub set_text_rendering_hint: unsafe extern "system" fn(*mut c_void, i32) -> i32,
    pub graphics_clear: unsafe extern "system" fn(*mut c_void, u32) -> i32,
    pub save_graphics: unsafe extern "system" fn(*mut c_void, *mut u32) -> i32,
    pub restore_graphics: unsafe extern "system" fn(*mut c_void, u32) -> i32,
    pub set_clip_path: unsafe extern "system" fn(*mut c_void, *mut c_void, i32) -> i32,

    pub create_path: unsafe extern "system" fn(i32, *mut *mut c_void) -> i32,
    pub delete_path: unsafe extern "system" fn(*mut c_void) -> i32,
    pub add_path_arc: unsafe extern "system" fn(*mut c_void, f32, f32, f32, f32, f32, f32) -> i32,
    pub add_path_ellipse: unsafe extern "system" fn(*mut c_void, f32, f32, f32, f32) -> i32,
    pub add_path_polygon: unsafe extern "system" fn(*mut c_void, *const GpPointF, i32) -> i32,
    pub close_path_figure: unsafe extern "system" fn(*mut c_void) -> i32,

    pub create_solid_fill: unsafe extern "system" fn(u32, *mut *mut c_void) -> i32,
    pub create_line_brush: unsafe extern "system" fn(*const GpRectF, u32, u32, f32, BOOL, i32, *mut *mut c_void) -> i32,
    pub set_line_preset_blend: unsafe extern "system" fn(*mut c_void, *const u32, *const f32, i32) -> i32,
    pub create_path_grad: unsafe extern "system" fn(*const c_void, *mut *mut c_void) -> i32,
    pub set_path_grad_center: unsafe extern "system" fn(*mut c_void, u32) -> i32,
    pub set_path_grad_surround: unsafe extern "system" fn(*mut c_void, *const u32, *mut i32) -> i32,
    pub delete_brush: unsafe extern "system" fn(*mut c_void) -> i32,

    pub create_pen1: unsafe extern "system" fn(u32, f32, i32, *mut *mut c_void) -> i32,
    pub create_pen2: unsafe extern "system" fn(*mut c_void, f32, i32, *mut *mut c_void) -> i32,
    pub set_pen_start_cap: unsafe extern "system" fn(*mut c_void, i32) -> i32,
    pub set_pen_end_cap: unsafe extern "system" fn(*mut c_void, i32) -> i32,
    pub delete_pen: unsafe extern "system" fn(*mut c_void) -> i32,

    pub fill_path: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) -> i32,
    pub draw_path: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) -> i32,
    pub fill_ellipse: unsafe extern "system" fn(*mut c_void, *mut c_void, f32, f32, f32, f32) -> i32,
    pub draw_ellipse: unsafe extern "system" fn(*mut c_void, *mut c_void, f32, f32, f32, f32) -> i32,
    pub draw_arc: unsafe extern "system" fn(*mut c_void, *mut c_void, f32, f32, f32, f32, f32, f32) -> i32,
    pub fill_rect: unsafe extern "system" fn(*mut c_void, *mut c_void, f32, f32, f32, f32) -> i32,

    pub create_bitmap_from_stream: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32,
    pub create_hicon_from_bitmap: unsafe extern "system" fn(*mut c_void, *mut HICON) -> i32,
    pub dispose_image: unsafe extern "system" fn(*mut c_void) -> i32,
    pub draw_image_rect: unsafe extern "system" fn(*mut c_void, *mut c_void, f32, f32, f32, f32) -> i32,

    pub create_font_family: unsafe extern "system" fn(PCWSTR, *mut c_void, *mut *mut c_void) -> i32,
    pub delete_font_family: unsafe extern "system" fn(*mut c_void) -> i32,
    pub create_font: unsafe extern "system" fn(*const c_void, f32, i32, i32, *mut *mut c_void) -> i32,
    pub delete_font: unsafe extern "system" fn(*mut c_void) -> i32,
    pub create_string_format: unsafe extern "system" fn(i32, u16, *mut *mut c_void) -> i32,
    pub delete_string_format: unsafe extern "system" fn(*mut c_void) -> i32,
    pub set_str_align: unsafe extern "system" fn(*mut c_void, i32) -> i32,
    pub set_str_line_align: unsafe extern "system" fn(*mut c_void, i32) -> i32,
    pub measure_string: unsafe extern "system" fn(*mut c_void, PCWSTR, i32, *const c_void, *const GpRectF, *const c_void, *mut GpRectF, *mut i32, *mut i32) -> i32,
    pub draw_string: unsafe extern "system" fn(*mut c_void, PCWSTR, i32, *const c_void, *const GpRectF, *const c_void, *const c_void) -> i32,

    pub sh_create_mem_stream: unsafe extern "system" fn(*const u8, UINT) -> *mut c_void,
}

impl DynGdiPlus {
    pub unsafe fn load() -> Option<Self> {
        let gp = LoadLibraryW(to_wide("gdiplus.dll").as_ptr());
        let sh = LoadLibraryW(to_wide("shlwapi.dll").as_ptr());
        if gp.is_null() || sh.is_null() {
            return None;
        }
        macro_rules! sym {
            ($m:expr, $name:literal) => {
                std::mem::transmute(GetProcAddress($m, concat!($name, "\0").as_ptr()))
            };
        }
        Some(Self {
            gdiplus_startup: sym!(gp, "GdiplusStartup"),
            gdiplus_shutdown: sym!(gp, "GdiplusShutdown"),
            create_from_hdc: sym!(gp, "GdipCreateFromHDC"),
            delete_graphics: sym!(gp, "GdipDeleteGraphics"),
            set_smoothing_mode: sym!(gp, "GdipSetSmoothingMode"),
            set_interpolation_mode: sym!(gp, "GdipSetInterpolationMode"),
            set_pixel_offset_mode: sym!(gp, "GdipSetPixelOffsetMode"),
            set_text_rendering_hint: sym!(gp, "GdipSetTextRenderingHint"),
            graphics_clear: sym!(gp, "GdipGraphicsClear"),
            save_graphics: sym!(gp, "GdipSaveGraphics"),
            restore_graphics: sym!(gp, "GdipRestoreGraphics"),
            set_clip_path: sym!(gp, "GdipSetClipPath"),

            create_path: sym!(gp, "GdipCreatePath"),
            delete_path: sym!(gp, "GdipDeletePath"),
            add_path_arc: sym!(gp, "GdipAddPathArc"),
            add_path_ellipse: sym!(gp, "GdipAddPathEllipse"),
            add_path_polygon: sym!(gp, "GdipAddPathPolygon"),
            close_path_figure: sym!(gp, "GdipClosePathFigure"),

            create_solid_fill: sym!(gp, "GdipCreateSolidFill"),
            create_line_brush: sym!(gp, "GdipCreateLineBrushFromRectWithAngle"),
            set_line_preset_blend: sym!(gp, "GdipSetLinePresetBlend"),
            create_path_grad: sym!(gp, "GdipCreatePathGradientFromPath"),
            set_path_grad_center: sym!(gp, "GdipSetPathGradientCenterColor"),
            set_path_grad_surround: sym!(gp, "GdipSetPathGradientSurroundColorsWithCount"),
            delete_brush: sym!(gp, "GdipDeleteBrush"),

            create_pen1: sym!(gp, "GdipCreatePen1"),
            create_pen2: sym!(gp, "GdipCreatePen2"),
            set_pen_start_cap: sym!(gp, "GdipSetPenStartCap"),
            set_pen_end_cap: sym!(gp, "GdipSetPenEndCap"),
            delete_pen: sym!(gp, "GdipDeletePen"),

            fill_path: sym!(gp, "GdipFillPath"),
            draw_path: sym!(gp, "GdipDrawPath"),
            fill_ellipse: sym!(gp, "GdipFillEllipse"),
            draw_ellipse: sym!(gp, "GdipDrawEllipse"),
            draw_arc: sym!(gp, "GdipDrawArc"),
            fill_rect: sym!(gp, "GdipFillRectangle"),

            create_bitmap_from_stream: sym!(gp, "GdipCreateBitmapFromStream"),
            create_hicon_from_bitmap: sym!(gp, "GdipCreateHICONFromBitmap"),
            dispose_image: sym!(gp, "GdipDisposeImage"),
            draw_image_rect: sym!(gp, "GdipDrawImageRect"),

            create_font_family: sym!(gp, "GdipCreateFontFamilyFromName"),
            delete_font_family: sym!(gp, "GdipDeleteFontFamily"),
            create_font: sym!(gp, "GdipCreateFont"),
            delete_font: sym!(gp, "GdipDeleteFont"),
            create_string_format: sym!(gp, "GdipCreateStringFormat"),
            delete_string_format: sym!(gp, "GdipDeleteStringFormat"),
            set_str_align: sym!(gp, "GdipSetStringFormatAlign"),
            set_str_line_align: sym!(gp, "GdipSetStringFormatLineAlign"),
            measure_string: sym!(gp, "GdipMeasureString"),
            draw_string: sym!(gp, "GdipDrawString"),

            sh_create_mem_stream: sym!(sh, "SHCreateMemStream"),
        })
    }
}

pub unsafe fn winmm_time_period(enable: bool) {
    let m = LoadLibraryW(to_wide("winmm.dll").as_ptr());
    if m.is_null() {
        return;
    }
    let name = if enable { b"timeBeginPeriod\0".as_ptr() } else { b"timeEndPeriod\0".as_ptr() };
    let p = GetProcAddress(m, name);
    if !p.is_null() {
        let f: unsafe extern "system" fn(UINT) -> UINT = std::mem::transmute(p);
        let _ = f(1);
    }
}

pub unsafe fn dwm_set_dark_mode(hwnd: HWND, dark: bool, caption_rgb: DWORD, text_rgb: DWORD) {
    let m = LoadLibraryW(to_wide("dwmapi.dll").as_ptr());
    if !m.is_null() {
        let p = GetProcAddress(m, b"DwmSetWindowAttribute\0".as_ptr());
        if !p.is_null() {
            let f: unsafe extern "system" fn(HWND, i32, *const c_void, DWORD) -> HRESULT = std::mem::transmute(p);
            let val: i32 = if dark { 1 } else { 0 };
            // Set both Win10 2004+/Win11 (20) and older Win10 1809/1909 (19)
            let _ = f(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &val as *const i32 as *const _, 4);
            let _ = f(hwnd, 19, &val as *const i32 as *const _, 4);
            // On Win11+, also tint caption bar & text to match active theme (silently ignored on Win10)
            let _ = f(hwnd, 35, &caption_rgb as *const DWORD as *const _, 4);
            let _ = f(hwnd, 36, &text_rgb as *const DWORD as *const _, 4);
        }
    }
    // Windows 10 22H2 (build 19045) does NOT repaint the titlebar after changing DWMWA_USE_IMMERSIVE_DARK_MODE
    // until non-client activation state toggles & frame recalculates!
    if IsWindowVisible(hwnd) != 0 {
        let is_fg = GetForegroundWindow() == hwnd;
        // NOTE: lParam MUST be 0 (NOT -1, which tells DefWindowProcW NOT to repaint the titlebar!)
        DefWindowProcW(hwnd, WM_NCACTIVATE, if is_fg { 0 } else { 1 }, 0);
        DefWindowProcW(hwnd, WM_NCACTIVATE, if is_fg { 1 } else { 0 }, 0);
        SetWindowPos(
            hwnd,
            std::ptr::null_mut(),
            0, 0, 0, 0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
        RedrawWindow(hwnd, std::ptr::null(), std::ptr::null_mut(), RDW_FRAME | RDW_INVALIDATE | RDW_UPDATENOW);
    }
}

pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn from_wide_ptr(p: *const u16) -> String {
    if p.is_null() {
        return String::new();
    }
    unsafe {
        let mut len = 0usize;
        while *p.add(len) != 0 {
            len += 1;
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(p, len))
    }
}

pub fn get_env(name: &str) -> Option<String> {
    let wn = to_wide(name);
    let mut buf = vec![0u16; 1024];
    let n = unsafe { GetEnvironmentVariableW(wn.as_ptr(), buf.as_mut_ptr(), buf.len() as DWORD) };
    if n == 0 || (n as usize) >= buf.len() {
        None
    } else {
        Some(String::from_utf16_lossy(&buf[..n as usize]))
    }
}

pub fn path_exists(p: &str) -> bool {
    let wp = to_wide(p);
    unsafe { GetFileAttributesW(wp.as_ptr()) != u32::MAX }
}

pub fn get_dpi_scale() -> f32 {
    unsafe {
        let hdc = GetDC(std::ptr::null_mut());
        if hdc.is_null() {
            return 1.0;
        }
        let dpi = GetDeviceCaps(hdc, 88); // LOGPIXELSX
        ReleaseDC(std::ptr::null_mut(), hdc);
        (dpi as f32 / 96.0).max(1.0)
    }
}

pub fn active_work_area() -> RECT {
    unsafe {
        let mut pt = POINT::default();
        GetCursorPos(&mut pt);
        let hmon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as DWORD,
            rcMonitor: RECT::default(),
            rcWork: RECT::default(),
            dwFlags: 0,
        };
        if GetMonitorInfoW(hmon, &mut mi) != 0 {
            mi.rcWork
        } else {
            RECT { left: 0, top: 0, right: 1920, bottom: 1040 }
        }
    }
}

pub const fn argb(a: u8, r: u8, g: u8, b: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

pub fn com_release(ptr: *mut c_void) {
    if !ptr.is_null() {
        unsafe {
            let vtbl = *(ptr as *mut *mut *const c_void);
            let release: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(*vtbl.add(2));
            release(ptr);
        }
    }
}
