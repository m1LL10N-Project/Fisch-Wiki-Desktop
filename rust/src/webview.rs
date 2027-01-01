use std::ffi::c_void;
use std::ptr;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::splash::SplashPalette;
use crate::win32::*;

// WebView2 COM GUIDs (exact matches verified against WebView2.h & FischWiki-Core.exe)
const IID_IUNKNOWN: GUID = GUID {
    data1: 0x0000_0000, data2: 0x0000, data3: 0x0000,
    data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};
const IID_ENV_COMPLETED: GUID = GUID {
    data1: 0x4e8a_3389, data2: 0xc9d8, data3: 0x4bd2,
    data4: [0xb6, 0xb5, 0x12, 0x4f, 0xee, 0x6c, 0xc1, 0x4d],
};
const IID_CTRL_COMPLETED: GUID = GUID {
    data1: 0x6c48_19f3, data2: 0xc9b7, data3: 0x4260,
    data4: [0x81, 0x27, 0xc9, 0xf5, 0xbd, 0xe7, 0xf6, 0x8c],
};
const IID_NEW_WINDOW_HANDLER: GUID = GUID {
    data1: 0xd4c1_85fe, data2: 0xc81c, data3: 0x4989,
    data4: [0x97, 0xaf, 0x2d, 0x3f, 0xa7, 0xab, 0x56, 0x51],
};
const IID_NAV_COMPLETED_HANDLER: GUID = GUID {
    data1: 0xd33a_35bf, data2: 0x1c49, data3: 0x4f98,
    data4: [0x93, 0xab, 0x00, 0x6e, 0x05, 0x33, 0xfe, 0x1c],
};
const IID_WEB_MESSAGE_RECEIVED_HANDLER: GUID = GUID {
    data1: 0x5721_3f19, data2: 0x00e6, data3: 0x49fa,
    data4: [0x8e, 0x07, 0x89, 0x8e, 0xa0, 0x1e, 0xcb, 0xd2],
};
const IID_CONTROLLER2: GUID = GUID {
    data1: 0xc979_903e, data2: 0xd4ca, data3: 0x4228,
    data4: [0x92, 0xeb, 0x47, 0xee, 0x3f, 0xa9, 0x6e, 0xab],
};

// Injected into every page load so native Rust splash + titlebar always sync with active theme & dark/light mode!
const THEME_SYNC_JS: &str = r#"(function(){
  var last='',observed=false;
  function send(){
    try{
      var r=document.documentElement;
      if(!r||!window.chrome||!window.chrome.webview)return;
      var cs=getComputedStyle(r);
      var bg=(cs.getPropertyValue('--fw-sp-bg')||'').trim()||cs.backgroundColor||'#040a14';
      var acc=(cs.getPropertyValue('--fw-sp-acc')||cs.getPropertyValue('--fw-accent')||'').trim()||'#67b8ff';
      var acc2=(cs.getPropertyValue('--fw-sp-acc2')||cs.getPropertyValue('--fw-accent2')||'').trim()||acc;
      var txt=(cs.getPropertyValue('--fw-sp-text')||cs.getPropertyValue('--fw-text')||'').trim()||'#f4f8ff';
      var sc=(r.getAttribute('data-scheme')==='light')?'light':'dark';
      var msg='FWTHEME|'+bg+'|'+acc+'|'+acc2+'|'+txt+'|'+sc;
      if(msg!==last){last=msg;window.chrome.webview.postMessage(msg);}
    }catch(e){}
  }
  var t=0;
  function sched(){clearTimeout(t);t=setTimeout(send,16);}
  function attach(){
    var r=document.documentElement;
    if(!r){setTimeout(attach,20);return;}
    if(!observed){
      observed=true;
      try{
        new MutationObserver(sched).observe(r,{attributes:true,attributeFilter:['style','data-theme','data-scheme','data-fw-themed']});
      }catch(e){}
    }
    send();
  }
  document.addEventListener('DOMContentLoaded',function(){attach();setTimeout(send,180);setTimeout(send,600);},{once:true});
  window.addEventListener('load',function(){attach();},{once:true});
  document.addEventListener('click',function(){setTimeout(send,40);setTimeout(send,180);},true);
  attach();
})();"#;

#[repr(C)]
struct HandlerVtbl {
    query_interface: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    invoke: unsafe extern "system" fn(*mut c_void, isize, *mut c_void) -> HRESULT,
}

#[repr(C)]
struct ComHandler {
    vtbl: *const HandlerVtbl,
    refs: AtomicU32,
    iid: GUID,
    callback: Box<dyn Fn(isize, *mut c_void) -> HRESULT>,
}

unsafe extern "system" fn handler_qi(this: *mut c_void, riid: *const GUID, ppv: *mut *mut c_void) -> HRESULT {
    let h = &*(this as *mut ComHandler);
    if riid.is_null() || ppv.is_null() {
        return -2147024809; // E_INVALIDARG
    }
    let id = *riid;
    if id == IID_IUNKNOWN || id == h.iid {
        *ppv = this;
        handler_add_ref(this);
        0 // S_OK
    } else {
        *ppv = ptr::null_mut();
        -2147467262 // E_NOINTERFACE
    }
}

unsafe extern "system" fn handler_add_ref(this: *mut c_void) -> u32 {
    let h = &*(this as *mut ComHandler);
    h.refs.fetch_add(1, Ordering::Relaxed) + 1
}

unsafe extern "system" fn handler_release(this: *mut c_void) -> u32 {
    let h = &*(this as *mut ComHandler);
    let prev = h.refs.fetch_sub(1, Ordering::Release);
    if prev == 1 {
        std::sync::atomic::fence(Ordering::Acquire);
        drop(Box::from_raw(this as *mut ComHandler));
    }
    prev - 1
}

unsafe extern "system" fn handler_invoke(this: *mut c_void, arg1: isize, arg2: *mut c_void) -> HRESULT {
    let h = &*(this as *mut ComHandler);
    (h.callback)(arg1, arg2)
}

static HANDLER_VTBL: HandlerVtbl = HandlerVtbl {
    query_interface: handler_qi,
    add_ref: handler_add_ref,
    release: handler_release,
    invoke: handler_invoke,
};

fn make_handler<F>(iid: GUID, f: F) -> *mut c_void
where
    F: Fn(isize, *mut c_void) -> HRESULT + 'static,
{
    let b = Box::new(ComHandler {
        vtbl: &HANDLER_VTBL,
        refs: AtomicU32::new(1),
        iid,
        callback: Box::new(f),
    });
    Box::into_raw(b) as *mut c_void
}

unsafe fn vtbl_fn<T: Copy>(obj: *mut c_void, idx: usize) -> T {
    let vtbl = *(obj as *mut *mut *const c_void);
    let p = *vtbl.add(idx);
    std::mem::transmute_copy(&p)
}

#[repr(C)]
#[derive(Copy, Clone)]
struct CoreWebView2Color {
    a: u8,
    r: u8,
    g: u8,
    b: u8,
}

type CreateEnvFn = unsafe extern "system" fn(
    browser_exe_folder: PCWSTR,
    user_data_folder: PCWSTR,
    options: *mut c_void,
    handler: *mut c_void,
) -> HRESULT;

pub struct WebViewHost {
    _loader_mod: HMODULE,
    controller: *mut c_void,
    webview: *mut c_void,
    hwnd: HWND,
}

// Stored globally for single main window (UI thread only)
static mut G_HOST: *mut WebViewHost = ptr::null_mut();

impl WebViewHost {
    pub unsafe fn init(
        hwnd: HWND,
        loader_dll_path: &str,
        profile_dir: &str,
        start_url: String,
        initial_palette: SplashPalette,
        on_theme: Box<dyn Fn(SplashPalette) + 'static>,
    ) -> Result<Box<Self>, String> {
        let w_dll = to_wide(loader_dll_path);
        let loader_mod = LoadLibraryW(w_dll.as_ptr());
        if loader_mod.is_null() {
            return Err(format!("无法加载 WebView2Loader.dll:\n{}", loader_dll_path));
        }
        let proc_ptr = GetProcAddress(loader_mod, b"CreateCoreWebView2EnvironmentWithOptions\0".as_ptr());
        if proc_ptr.is_null() {
            return Err("WebView2Loader.dll 中未找到 CreateCoreWebView2EnvironmentWithOptions".to_string());
        }
        let create_env: CreateEnvFn = std::mem::transmute(proc_ptr);

        let host = Box::new(Self {
            _loader_mod: loader_mod,
            controller: ptr::null_mut(),
            webview: ptr::null_mut(),
            hwnd,
        });
        G_HOST = Box::as_ref(&host) as *const Self as *mut Self;

        let w_profile = to_wide(profile_dir);
        let on_theme_rc = std::rc::Rc::new(on_theme);
        let env_handler = make_handler(IID_ENV_COMPLETED, move |hr, env_ptr| {
            if (hr as HRESULT) < 0 || env_ptr.is_null() {
                PostMessageW(hwnd, WM_APP_WEBVIEW_READY, 0, 0);
                return 0;
            }
            let url_inner = start_url.clone();
            let on_theme_inner = on_theme_rc.clone();
            let ctrl_handler = make_handler(IID_CTRL_COMPLETED, move |hr2, ctrl_ptr| {
                if (hr2 as HRESULT) < 0 || ctrl_ptr.is_null() {
                    PostMessageW(hwnd, WM_APP_WEBVIEW_READY, 0, 0);
                    return 0;
                }
                // Retain controller
                let add_ref: unsafe extern "system" fn(*mut c_void) -> u32 = vtbl_fn(ctrl_ptr, 1);
                add_ref(ctrl_ptr);
                (*G_HOST).controller = ctrl_ptr;

                // Match WebView2 initial background to active theme palette (zero flash!)
                let qi: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT =
                    vtbl_fn(ctrl_ptr, 0);
                let mut ctrl2: *mut c_void = ptr::null_mut();
                if qi(ctrl_ptr, &IID_CONTROLLER2, &mut ctrl2) == 0 && !ctrl2.is_null() {
                    let put_bg: unsafe extern "system" fn(*mut c_void, CoreWebView2Color) -> HRESULT =
                        vtbl_fn(ctrl2, 27);
                    put_bg(
                        ctrl2,
                        CoreWebView2Color {
                            a: 255,
                            r: initial_palette.bg.r,
                            g: initial_palette.bg.g,
                            b: initial_palette.bg.b,
                        },
                    );
                    com_release(ctrl2);
                }

                // Match client rect & make WebView2 visible inside hidden parent HWND
                let mut rc = RECT::default();
                GetClientRect(hwnd, &mut rc);
                let put_bounds: unsafe extern "system" fn(*mut c_void, RECT) -> HRESULT = vtbl_fn(ctrl_ptr, 6);
                put_bounds(ctrl_ptr, rc);
                let put_vis: unsafe extern "system" fn(*mut c_void, BOOL) -> HRESULT = vtbl_fn(ctrl_ptr, 4);
                put_vis(ctrl_ptr, 1);

                // Grab ICoreWebView2
                let get_wv: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT =
                    vtbl_fn(ctrl_ptr, 25);
                let mut wv: *mut c_void = ptr::null_mut();
                if get_wv(ctrl_ptr, &mut wv) == 0 && !wv.is_null() {
                    (*G_HOST).webview = wv;

                    // Open external https:// / http:// popups in the default browser
                    let nw_handler = make_handler(IID_NEW_WINDOW_HANDLER, move |_sender, args| {
                        if !args.is_null() {
                            let get_uri: unsafe extern "system" fn(*mut c_void, *mut *mut u16) -> HRESULT =
                                vtbl_fn(args, 3);
                            let mut uri_ptr: *mut u16 = ptr::null_mut();
                            if get_uri(args, &mut uri_ptr) == 0 && !uri_ptr.is_null() {
                                let url = from_wide_ptr(uri_ptr);
                                CoTaskMemFree(uri_ptr as *mut c_void);
                                if url.starts_with("http://") || url.starts_with("https://") {
                                    let put_handled: unsafe extern "system" fn(*mut c_void, BOOL) -> HRESULT =
                                        vtbl_fn(args, 6);
                                    put_handled(args, 1);
                                    let op = to_wide("open");
                                    let wu = to_wide(&url);
                                    ShellExecuteW(ptr::null_mut(), op.as_ptr(), wu.as_ptr(), ptr::null(), ptr::null(), SW_SHOWNORMAL);
                                }
                            }
                        }
                        0
                    });
                    let add_nw: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut i64) -> HRESULT =
                        vtbl_fn(wv, 44);
                    let mut nw_tok = 0i64;
                    add_nw(wv, nw_handler, &mut nw_tok);
                    com_release(nw_handler);

                    // Listen for live theme / dark-light mode sync messages from injected JS
                    let theme_cb = on_theme_inner.clone();
                    let wm_handler = make_handler(IID_WEB_MESSAGE_RECEIVED_HANDLER, move |_sender, args| {
                        if !args.is_null() {
                            let try_str: unsafe extern "system" fn(*mut c_void, *mut *mut u16) -> HRESULT =
                                vtbl_fn(args, 5);
                            let mut msg_ptr: *mut u16 = ptr::null_mut();
                            if try_str(args, &mut msg_ptr) == 0 && !msg_ptr.is_null() {
                                let msg = from_wide_ptr(msg_ptr);
                                CoTaskMemFree(msg_ptr as *mut c_void);
                                if let Some(pal) = SplashPalette::parse_message(&msg) {
                                    theme_cb(pal);
                                }
                            }
                        }
                        0
                    });
                    let add_wm: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut i64) -> HRESULT =
                        vtbl_fn(wv, 34);
                    let mut wm_tok = 0i64;
                    add_wm(wv, wm_handler, &mut wm_tok);
                    com_release(wm_handler);

                    // Inject theme sync observer on every document created
                    let w_js = to_wide(THEME_SYNC_JS);
                    let add_script: unsafe extern "system" fn(*mut c_void, PCWSTR, *mut c_void) -> HRESULT =
                        vtbl_fn(wv, 27);
                    let _ = add_script(wv, w_js.as_ptr(), ptr::null_mut());

                    // Notify UI thread when the homepage actually finishes loading!
                    let nav_handler = make_handler(IID_NAV_COMPLETED_HANDLER, move |_sender, _args| {
                        PostMessageW(hwnd, WM_APP_WEBVIEW_READY, 1, 0);
                        0
                    });
                    let add_nav: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut i64) -> HRESULT =
                        vtbl_fn(wv, 15);
                    let mut nav_tok = 0i64;
                    add_nav(wv, nav_handler, &mut nav_tok);
                    com_release(nav_handler);

                    // Navigate to local offline Fisch Wiki index.html
                    let w_url = to_wide(&url_inner);
                    let navigate: unsafe extern "system" fn(*mut c_void, PCWSTR) -> HRESULT = vtbl_fn(wv, 5);
                    navigate(wv, w_url.as_ptr());
                } else {
                    PostMessageW(hwnd, WM_APP_WEBVIEW_READY, 0, 0);
                }
                0
            });

            let create_ctrl: unsafe extern "system" fn(*mut c_void, HWND, *mut c_void) -> HRESULT =
                vtbl_fn(env_ptr, 3);
            let _ = create_ctrl(env_ptr, hwnd, ctrl_handler);
            com_release(ctrl_handler);
            0
        });

        let hr = create_env(ptr::null(), w_profile.as_ptr(), ptr::null_mut(), env_handler);
        com_release(env_handler);
        if hr < 0 {
            return Err(format!("CreateCoreWebView2EnvironmentWithOptions 失败: 0x{:08x}\n请确保已安装 Microsoft Edge WebView2 运行时。", hr as u32));
        }

        Ok(host)
    }

    pub unsafe fn resize(&self) {
        if !self.controller.is_null() {
            let mut rc = RECT::default();
            GetClientRect(self.hwnd, &mut rc);
            let put_bounds: unsafe extern "system" fn(*mut c_void, RECT) -> HRESULT =
                vtbl_fn(self.controller, 6);
            put_bounds(self.controller, rc);
        }
    }
}

impl Drop for WebViewHost {
    fn drop(&mut self) {
        unsafe {
            if !self.controller.is_null() {
                let close: unsafe extern "system" fn(*mut c_void) -> HRESULT = vtbl_fn(self.controller, 24);
                close(self.controller);
                com_release(self.controller);
                self.controller = ptr::null_mut();
            }
            if !self.webview.is_null() {
                com_release(self.webview);
                self.webview = ptr::null_mut();
            }
            if G_HOST == self as *mut Self {
                G_HOST = ptr::null_mut();
            }
        }
    }
}
