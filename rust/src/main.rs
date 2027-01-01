#![windows_subsystem = "windows"]

mod bundle;
mod splash;
mod webview;
mod win32;

use std::path::PathBuf;
use std::ptr;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::thread;

use splash::{SplashPalette, SplashRenderer};
use webview::WebViewHost;
use win32::*;

const TIMER_SPLASH: usize = 1;
const MAIN_CLASS: &str = "FischWikiRust_Main";
const SPLASH_CLASS: &str = "FischWikiRust_Splash";
const APP_TITLE: &str = "Fisch Wiki Desktop v1.2.1 Alpha5 (Rust)";

struct AppState {
    main_hwnd: HWND,
    splash_hwnd: HWND,
    splash: SplashRenderer,
    webview: Option<Box<WebViewHost>>,
    profile_dir: String,
    web_dir: String,
    loader_dll: String,
    root_dir: PathBuf,
    theme_file: PathBuf,
    active_tag: Option<String>,
    extracting: bool,
    extract_pct: Arc<AtomicU32>,
    cleanup_started: bool,
    splash_x: i32,
    splash_y: i32,
    start_tick: u64,
    last_tick: u64,
    progress: f32,
    spinner_angle: f32,
    ready: bool,
    ready_tick: u64,
    fading_out: bool,
    fade_start_tick: u64,
    splash_closed: bool,
    main_shown: bool,
    bg_brush: HBRUSH,
    hicon: HICON,
}

static mut G_APP: *mut AppState = ptr::null_mut();

unsafe fn apply_live_palette(app: &mut AppState, pal: SplashPalette) {
    pal.save_to_file(&app.theme_file);
    let scheme_changed = app.splash.palette.is_light != pal.is_light;
    let bg_changed = app.splash.palette.bg != pal.bg;
    app.splash.set_palette(pal);
    if scheme_changed || bg_changed {
        dwm_set_dark_mode(app.main_hwnd, !pal.is_light, pal.bg.colorref(), pal.text.colorref());
    }
    if bg_changed {
        let old = app.bg_brush;
        app.bg_brush = CreateSolidBrush(pal.bg.colorref());
        if !old.is_null() {
            DeleteObject(old);
        }
    }
}

unsafe fn start_webview(app: &mut AppState) {
    let index_url = path_to_file_url(&format!("{}\\index.html", app.web_dir));
    let initial_pal = app.splash.palette;
    let on_theme = Box::new(|pal: SplashPalette| {
        if !G_APP.is_null() {
            apply_live_palette(&mut *G_APP, pal);
        }
    });
    match WebViewHost::init(
        app.main_hwnd,
        &app.loader_dll,
        &app.profile_dir,
        index_url,
        initial_pal,
        on_theme,
    ) {
        Ok(wv) => app.webview = Some(wv),
        Err(err) => {
            if !app.splash_hwnd.is_null() {
                KillTimer(app.splash_hwnd, TIMER_SPLASH);
                DestroyWindow(app.splash_hwnd);
                app.splash_hwnd = ptr::null_mut();
                app.splash_closed = true;
            }
            let msg = to_wide(&err);
            let cap = to_wide("Fisch Wiki (Rust)");
            MessageBoxW(ptr::null_mut(), msg.as_ptr(), cap.as_ptr(), MB_ICONERROR);
            DestroyWindow(app.main_hwnd);
        }
    }
}

unsafe fn start_background_cleanup(app: &mut AppState) {
    if app.cleanup_started {
        return;
    }
    app.cleanup_started = true;
    let root = app.root_dir.clone();
    let tag = app.active_tag.clone();
    thread::spawn(move || {
        bundle::cleanup_old_caches(&root, tag.as_deref());
    });
}

unsafe extern "system" fn main_wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_SIZE => {
            if !G_APP.is_null() {
                if let Some(ref wv) = (*G_APP).webview {
                    wv.resize();
                }
            }
            0
        }
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps = std::mem::zeroed::<PAINTSTRUCT>();
            let hdc = BeginPaint(hwnd, &mut ps);
            if !G_APP.is_null() {
                FillRect(hdc, &ps.rcPaint, (*G_APP).bg_brush);
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_APP_EXTRACT_DONE => {
            if !G_APP.is_null() {
                let app = &mut *G_APP;
                app.extracting = false;
                app.progress = 0.45;
                start_webview(app);
            }
            0
        }
        WM_APP_EXTRACT_FAIL => {
            if !G_APP.is_null() {
                let app = &mut *G_APP;
                app.extracting = false;
                if !app.splash_hwnd.is_null() {
                    KillTimer(app.splash_hwnd, TIMER_SPLASH);
                    DestroyWindow(app.splash_hwnd);
                    app.splash_hwnd = ptr::null_mut();
                    app.splash_closed = true;
                }
                let msg = to_wide("解压离线图鉴失败，请检查磁盘空间和目录权限。");
                let cap = to_wide("Fisch Wiki (Rust)");
                MessageBoxW(ptr::null_mut(), msg.as_ptr(), cap.as_ptr(), MB_ICONERROR);
                DestroyWindow(app.main_hwnd);
            }
            0
        }
        WM_APP_WEBVIEW_READY => {
            if !G_APP.is_null() && !(*G_APP).ready {
                (*G_APP).ready = true;
                (*G_APP).ready_tick = GetTickCount64();
            }
            0
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            if !G_APP.is_null() {
                (*G_APP).webview = None;
            }
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn begin_fade_out(app: &mut AppState) {
    if app.fading_out || app.splash_closed || app.extracting {
        return;
    }
    app.fading_out = true;
    app.fade_start_tick = GetTickCount64();
    app.progress = 1.0;
    if !app.main_shown && !app.main_hwnd.is_null() {
        app.main_shown = true;
        ShowWindow(app.main_hwnd, SW_SHOW);
        SetForegroundWindow(app.main_hwnd);
        // Ensure Win10 DWM titlebar strictly reflects final active scheme after initial show
        dwm_set_dark_mode(
            app.main_hwnd,
            !app.splash.palette.is_light,
            app.splash.palette.bg.colorref(),
            app.splash.palette.text.colorref(),
        );
        if let Some(ref wv) = app.webview {
            wv.resize();
        }
        if !app.splash_hwnd.is_null() {
            SetWindowPos(
                app.splash_hwnd,
                HWND_TOPMOST,
                app.splash_x,
                app.splash_y,
                app.splash.width,
                app.splash.height,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
    }
    // Run automatic old-cache cleanup silently in the background once homepage is visible
    start_background_cleanup(app);
}

unsafe extern "system" fn splash_wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_LBUTTONDOWN | WM_KEYDOWN => {
            if !G_APP.is_null() && !(*G_APP).extracting {
                begin_fade_out(&mut *G_APP);
            }
            0
        }
        WM_TIMER => {
            if wparam == TIMER_SPLASH && !G_APP.is_null() {
                let app = &mut *G_APP;
                let now = GetTickCount64();
                let elapsed = now.saturating_sub(app.start_tick);
                let dt = (now.saturating_sub(app.last_tick) as f32).clamp(1.0, 50.0);
                app.last_tick = now;

                // Frame-rate independent spinner rotation (~310°/s)
                app.spinner_angle = (app.spinner_angle + dt * 0.31) % 360.0;
                let damp_slow = 1.0 - (-0.0042 * dt).exp();
                let damp_med = 1.0 - (-0.015 * dt).exp();
                let damp_fast = 1.0 - (-0.022 * dt).exp();

                let status_text: String;
                let mut exit_progress: f32 = 0.0;
                let alpha = if !app.fading_out {
                    let fin = (elapsed as f32 / 140.0).min(1.0);
                    let eased = 1.0 - (1.0 - fin) * (1.0 - fin) * (1.0 - fin);

                    if app.extracting {
                        let pct = app.extract_pct.load(Ordering::Relaxed);
                        let target = 0.05 + (pct as f32 / 100.0) * 0.40;
                        app.progress += (target - app.progress) * damp_med;
                        status_text = format!("正在准备离线图鉴… {}%", pct);
                    } else {
                        let target = (0.45 + (elapsed as f32 / 2200.0) * 0.44).min(0.89);
                        if !app.ready {
                            app.progress += (target - app.progress) * damp_slow;
                        } else {
                            app.progress += (1.0 - app.progress) * damp_fast;
                        }
                        status_text = "正在加载百科界面…".to_string();
                    }

                    (eased * 255.0).round() as u8
                } else {
                    let t = (now.saturating_sub(app.fade_start_tick) as f32 / 310.0).min(1.0);
                    exit_progress = t;
                    let eased = 1.0 - (1.0 - t) * (1.0 - t) * (1.0 - t);
                    if t >= 1.0 {
                        KillTimer(hwnd, TIMER_SPLASH);
                        winmm_time_period(false);
                        app.splash_closed = true;
                        DestroyWindow(hwnd);
                        app.splash_hwnd = ptr::null_mut();
                        return 0;
                    }
                    status_text = "正在加载百科界面…".to_string();
                    ((1.0 - eased) * 255.0).round() as u8
                };

                if !app.fading_out && !app.extracting && app.ready && now.saturating_sub(app.ready_tick) >= 180 {
                    begin_fade_out(app);
                }

                // Safety fallback (never stuck on splash once extraction has finished)
                if !app.fading_out && !app.extracting && elapsed >= 12000 {
                    begin_fade_out(app);
                }

                app.splash.render_and_present(
                    hwnd,
                    app.splash_x,
                    app.splash_y,
                    elapsed,
                    app.progress,
                    app.spinner_angle,
                    alpha,
                    &status_text,
                    exit_progress,
                );
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn find_fallback_assets_dir(local_app: &str) -> Option<(String, String)> {
    let candidates = [
        format!("{}\\FischWikiDesktop\\bx", local_app),
        format!("{}\\FischWikiDesktop\\bw", local_app),
        format!("{}\\FischWikiDesktop\\bv", local_app),
    ];
    for dir in &candidates {
        let idx = format!("{}\\index.html", dir);
        let dll = format!("{}\\WebView2Loader.dll", dir);
        if path_exists(&idx) && path_exists(&dll) {
            return Some((dir.clone(), dll));
        }
    }
    None
}

fn path_to_file_url(path: &str) -> String {
    let mut url = String::from("file:///");
    for ch in path.chars() {
        match ch {
            '\\' => url.push('/'),
            ' ' => url.push_str("%20"),
            '#' => url.push_str("%23"),
            '%' => url.push_str("%25"),
            c => url.push(c),
        }
    }
    url
}

fn main() {
    unsafe {
        SetProcessDPIAware();
        CoInitializeEx(ptr::null_mut(), COINIT_APARTMENTTHREADED);

        // Single-instance check for Rust window
        let main_cls_w = to_wide(MAIN_CLASS);
        let existing = FindWindowW(main_cls_w.as_ptr(), ptr::null());
        if !existing.is_null() {
            if IsIconic(existing) != 0 {
                ShowWindow(existing, 9); // SW_RESTORE
            }
            SetForegroundWindow(existing);
            CoUninitialize();
            return;
        }

        let local_app = get_env("LOCALAPPDATA").unwrap_or_default();
        let root_dir = PathBuf::from(format!("{}\\FischWikiDesktop", local_app));
        let theme_file = root_dir.join("splash_theme.txt");
        let profile_dir = format!("{}\\FischWikiDesktop\\Profile", local_app);
        let _ = std::fs::create_dir_all(&root_dir);
        let _ = std::fs::create_dir_all(&profile_dir);
        let saved_palette = SplashPalette::load_from_file(&theme_file);

        // Check for embedded single-file offline bundle first!
        let embedded = bundle::detect_embedded_bundle();
        let mut need_extract = false;
        let active_tag: Option<String>;
        let web_dir: String;
        let loader_dll: String;

        if let Some(ref info) = embedded {
            let tag = info.tag();
            let target = root_dir.join(&tag);
            web_dir = target.to_string_lossy().to_string();
            loader_dll = format!("{}\\WebView2Loader.dll", web_dir);
            if !bundle::is_cache_ready(&target, info) {
                need_extract = true;
            }
            active_tag = Some(tag);
        } else {
            match find_fallback_assets_dir(&local_app) {
                Some((wd, dl)) => {
                    web_dir = wd;
                    loader_dll = dl;
                    active_tag = None;
                }
                None => {
                    let msg = to_wide("未找到内嵌离线资源或本地缓存目录（%LOCALAPPDATA%\\FischWikiDesktop\\bx）。");
                    let cap = to_wide("Fisch Wiki (Rust)");
                    MessageBoxW(ptr::null_mut(), msg.as_ptr(), cap.as_ptr(), MB_ICONERROR);
                    CoUninitialize();
                    return;
                }
            }
        }

        let hinst = GetModuleHandleW(ptr::null());
        let cursor = LoadCursorW(ptr::null_mut(), IDC_ARROW);
        let bg_brush = CreateSolidBrush(saved_palette.bg.colorref());

        let dpi = get_dpi_scale();
        let splash = match SplashRenderer::new(dpi, saved_palette) {
            Some(s) => s,
            None => {
                let msg = to_wide("无法初始化 GDI+ 启动界面。");
                let cap = to_wide("Fisch Wiki (Rust)");
                MessageBoxW(ptr::null_mut(), msg.as_ptr(), cap.as_ptr(), MB_ICONERROR);
                DeleteObject(bg_brush);
                CoUninitialize();
                return;
            }
        };
        let hicon = splash.create_hicon();

        let wc_main = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as UINT,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(main_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: hicon,
            hCursor: cursor,
            hbrBackground: bg_brush,
            lpszMenuName: ptr::null(),
            lpszClassName: main_cls_w.as_ptr(),
            hIconSm: hicon,
        };
        RegisterClassExW(&wc_main);

        let splash_cls_w = to_wide(SPLASH_CLASS);
        let wc_splash = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as UINT,
            style: 0,
            lpfnWndProc: Some(splash_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: hicon,
            hCursor: cursor,
            hbrBackground: ptr::null_mut(),
            lpszMenuName: ptr::null(),
            lpszClassName: splash_cls_w.as_ptr(),
            hIconSm: hicon,
        };
        RegisterClassExW(&wc_splash);

        let wa = active_work_area();
        let wa_w = wa.right - wa.left;
        let wa_h = wa.bottom - wa.top;

        // Floating splash card shows immediately, dead center!
        let splash_x = wa.left + (wa_w - splash.width) / 2;
        let splash_y = wa.top + (wa_h - splash.height) / 2;
        let splash_hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            splash_cls_w.as_ptr(),
            ptr::null(),
            WS_POPUP,
            splash_x,
            splash_y,
            splash.width,
            splash.height,
            ptr::null_mut(),
            ptr::null_mut(),
            hinst,
            ptr::null_mut(),
        );
        ShowWindow(splash_hwnd, SW_SHOW);

        // Main window starts HIDDEN (0 ms black flash!)
        let main_w = (1480.0 * dpi).round().min((wa_w - 24) as f32) as i32;
        let main_h = (990.0 * dpi).round().min((wa_h - 24) as f32) as i32;
        let main_x = wa.left + (wa_w - main_w) / 2;
        let main_y = wa.top + (wa_h - main_h) / 2;
        let title_w = to_wide(APP_TITLE);
        let main_hwnd = CreateWindowExW(
            0,
            main_cls_w.as_ptr(),
            title_w.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            main_x,
            main_y,
            main_w,
            main_h,
            ptr::null_mut(),
            ptr::null_mut(),
            hinst,
            ptr::null_mut(),
        );
        dwm_set_dark_mode(
            main_hwnd,
            !saved_palette.is_light,
            saved_palette.bg.colorref(),
            saved_palette.text.colorref(),
        );

        let extract_pct = Arc::new(AtomicU32::new(if need_extract { 0 } else { 100 }));
        let mut app = Box::new(AppState {
            main_hwnd,
            splash_hwnd,
            splash,
            webview: None,
            profile_dir,
            web_dir: web_dir.clone(),
            loader_dll,
            root_dir,
            theme_file,
            active_tag,
            extracting: need_extract,
            extract_pct: extract_pct.clone(),
            cleanup_started: false,
            splash_x,
            splash_y,
            start_tick: GetTickCount64(),
            last_tick: GetTickCount64(),
            progress: if need_extract { 0.04 } else { 0.08 },
            spinner_angle: 0.0,
            ready: false,
            ready_tick: 0,
            fading_out: false,
            fade_start_tick: 0,
            splash_closed: false,
            main_shown: false,
            bg_brush,
            hicon,
        });
        G_APP = app.as_mut() as *mut AppState;

        let init_status = if need_extract {
            "正在准备离线图鉴… 0%"
        } else {
            "正在加载百科界面…"
        };
        app.splash.render_and_present(
            splash_hwnd,
            splash_x,
            splash_y,
            0,
            app.progress,
            0.0,
            255,
            init_status,
            0.0,
        );
        winmm_time_period(true);
        SetTimer(splash_hwnd, TIMER_SPLASH, 10, None);

        if need_extract {
            if let Some(info) = embedded {
                let target_dir = PathBuf::from(&web_dir);
                let pct_bg = extract_pct.clone();
                let hwnd_val = main_hwnd as usize;
                thread::spawn(move || {
                    let hwnd_notify = hwnd_val as HWND;
                    match bundle::extract_bundle(&info, &target_dir, &pct_bg) {
                        Ok(()) => {
                            PostMessageW(hwnd_notify, WM_APP_EXTRACT_DONE, 0, 0);
                        }
                        Err(_) => {
                            PostMessageW(hwnd_notify, WM_APP_EXTRACT_FAIL, 0, 0);
                        }
                    }
                });
            }
        } else {
            start_webview(&mut app);
        }

        let mut msg = std::mem::zeroed::<MSG>();
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        G_APP = ptr::null_mut();
        let icon_to_free = app.hicon;
        let brush_to_free = app.bg_brush;
        let need_end_period = !app.splash_closed;
        drop(app);
        if need_end_period {
            winmm_time_period(false);
        }
        if !icon_to_free.is_null() {
            DestroyIcon(icon_to_free);
        }
        if !brush_to_free.is_null() {
            DeleteObject(brush_to_free);
        }
        CoUninitialize();
    }
}
