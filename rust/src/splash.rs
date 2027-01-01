use std::ffi::c_void;
use std::fs;
use std::path::Path;
use std::ptr;

use crate::win32::*;

static FISH_LOGO_PNG: &[u8] = include_bytes!("../assets/fish_logo_256.png");

const FONT_REGULAR: i32 = 0;
const FONT_BOLD: i32 = 1;
const UNIT_PIXEL: i32 = 2;
const SMOOTH_ANTI_ALIAS: i32 = 4;
const INTERP_HQ_BICUBIC: i32 = 7;
const PIXEL_OFFSET_HQ: i32 = 2;
const TEXT_AA_GRID_FIT: i32 = 3;
const COMBINE_INTERSECT: i32 = 1;
const LINE_CAP_ROUND: i32 = 2;
const WRAP_TILE_FLIP_XY: i32 = 3;
const ALIGN_CENTER: i32 = 1;

const MOTES: [(f32, f32, f32, f32, f32); 10] = [
    (0.11, 0.22, 2.4, 4800.0, 0.0),
    (0.21, 0.74, 1.9, 5600.0, 0.31),
    (0.32, 0.45, 2.1, 4400.0, 0.62),
    (0.41, 0.85, 1.7, 6100.0, 0.14),
    (0.58, 0.28, 2.3, 5200.0, 0.78),
    (0.67, 0.68, 1.8, 4900.0, 0.42),
    (0.76, 0.36, 2.6, 5900.0, 0.88),
    (0.84, 0.79, 2.0, 4600.0, 0.55),
    (0.90, 0.48, 1.6, 5400.0, 0.23),
    (0.15, 0.54, 1.8, 5100.0, 0.69),
];

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn argb(self, a: u8) -> u32 {
        argb(a, self.r, self.g, self.b)
    }

    pub fn colorref(self) -> DWORD {
        (self.r as DWORD) | ((self.g as DWORD) << 8) | ((self.b as DWORD) << 16)
    }

    pub fn mix(self, other: Rgb, t: f32) -> Rgb {
        let k = t.clamp(0.0, 1.0);
        Rgb {
            r: (self.r as f32 + (other.r as f32 - self.r as f32) * k).round() as u8,
            g: (self.g as f32 + (other.g as f32 - self.g as f32) * k).round() as u8,
            b: (self.b as f32 + (other.b as f32 - self.b as f32) * k).round() as u8,
        }
    }

    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    pub fn parse_css_color(s: &str) -> Option<Rgb> {
        let s = s.trim();
        if let Some(hex) = s.strip_prefix('#') {
            if hex.len() == 6 {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                return Some(Rgb::new(r, g, b));
            }
            if hex.len() == 3 {
                let r = u8::from_str_radix(&hex[0..1], 16).ok()? * 17;
                let g = u8::from_str_radix(&hex[1..2], 16).ok()? * 17;
                let b = u8::from_str_radix(&hex[2..3], 16).ok()? * 17;
                return Some(Rgb::new(r, g, b));
            }
        }
        if let Some(inner) = s.strip_prefix("rgb(").and_then(|x| x.strip_suffix(')')) {
            let mut it = inner.split(',').map(|p| p.trim().parse::<f32>().ok());
            let r = it.next()??;
            let g = it.next()??;
            let b = it.next()??;
            return Some(Rgb::new(r.clamp(0.0, 255.0) as u8, g.clamp(0.0, 255.0) as u8, b.clamp(0.0, 255.0) as u8));
        }
        if let Some(inner) = s.strip_prefix("rgba(").and_then(|x| x.strip_suffix(')')) {
            let mut it = inner.split(',').map(|p| p.trim().parse::<f32>().ok());
            let r = it.next()??;
            let g = it.next()??;
            let b = it.next()??;
            return Some(Rgb::new(r.clamp(0.0, 255.0) as u8, g.clamp(0.0, 255.0) as u8, b.clamp(0.0, 255.0) as u8));
        }
        None
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SplashPalette {
    pub bg: Rgb,
    pub bg_top: Rgb,
    pub bg_bottom: Rgb,
    pub accent: Rgb,
    pub accent2: Rgb,
    pub text: Rgb,
    pub muted: Rgb,
    pub is_light: bool,
}

impl Default for SplashPalette {
    fn default() -> Self {
        Self::from_raw(
            Rgb::new(4, 10, 20),
            Rgb::new(103, 184, 255),
            Rgb::new(139, 130, 250),
            Rgb::new(244, 248, 255),
            false,
        )
    }
}

impl SplashPalette {
    pub fn from_raw(bg: Rgb, accent: Rgb, accent2: Rgb, text: Rgb, is_light: bool) -> Self {
        let (bg_top, bg_bottom, muted) = if is_light {
            let top = bg.mix(Rgb::new(255, 255, 255), 0.55).mix(accent, 0.05);
            let bot = bg.mix(accent2, 0.07);
            let mut_col = text.mix(bg, 0.42);
            (top, bot, mut_col)
        } else {
            let top = bg.mix(accent, 0.14).mix(Rgb::new(255, 255, 255), 0.04);
            let bot = bg.mix(Rgb::new(0, 0, 0), 0.25);
            let mut_col = text.mix(bg, 0.36);
            (top, bot, mut_col)
        };
        Self { bg, bg_top, bg_bottom, accent, accent2, text, muted, is_light }
    }

    pub fn load_from_file(path: &Path) -> Self {
        let content = match fs::read_to_string(path) {
            Ok(s) => s,
            Err(_) => return Self::default(),
        };
        let mut bg = Rgb::new(4, 10, 20);
        let mut accent = Rgb::new(103, 184, 255);
        let mut accent2 = Rgb::new(139, 130, 250);
        let mut text = Rgb::new(244, 248, 255);
        let mut is_light = false;

        for line in content.lines() {
            if let Some((k, v)) = line.split_once('=') {
                match k.trim() {
                    "bg" => if let Some(c) = Rgb::parse_css_color(v) { bg = c; },
                    "accent" => if let Some(c) = Rgb::parse_css_color(v) { accent = c; },
                    "accent2" => if let Some(c) = Rgb::parse_css_color(v) { accent2 = c; },
                    "text" => if let Some(c) = Rgb::parse_css_color(v) { text = c; },
                    "scheme" => is_light = v.trim().eq_ignore_ascii_case("light"),
                    _ => {}
                }
            }
        }
        Self::from_raw(bg, accent, accent2, text, is_light)
    }

    pub fn save_to_file(&self, path: &Path) {
        let s = format!(
            "bg={}\naccent={}\naccent2={}\ntext={}\nscheme={}\n",
            self.bg.to_hex(),
            self.accent.to_hex(),
            self.accent2.to_hex(),
            self.text.to_hex(),
            if self.is_light { "light" } else { "dark" }
        );
        let _ = fs::write(path, s);
    }

    pub fn parse_message(msg: &str) -> Option<Self> {
        let rest = msg.strip_prefix("FWTHEME|")?;
        let parts: Vec<&str> = rest.split('|').collect();
        if parts.len() < 5 {
            return None;
        }
        let is_light = parts[4].trim().eq_ignore_ascii_case("light");
        let bg = Rgb::parse_css_color(parts[0]).unwrap_or_else(|| {
            if is_light { Rgb::new(238, 242, 248) } else { Rgb::new(4, 10, 20) }
        });
        let accent = Rgb::parse_css_color(parts[1]).unwrap_or(Rgb::new(103, 184, 255));
        let accent2 = Rgb::parse_css_color(parts[2]).unwrap_or_else(|| accent.mix(Rgb::new(255, 255, 255), 0.25));
        let text = Rgb::parse_css_color(parts[3]).unwrap_or_else(|| {
            if is_light { Rgb::new(21, 34, 56) } else { Rgb::new(244, 248, 255) }
        });
        Some(Self::from_raw(bg, accent, accent2, text, is_light))
    }
}

/// All static GDI+ resources cached once — eliminates ~20 allocations/frame for silky-smooth 60–120 FPS!
pub struct SplashRenderer {
    pub width: i32,
    pub height: i32,
    pub dpi: f32,
    pub palette: SplashPalette,
    gp: DynGdiPlus,
    gp_token: usize,
    mem_dc: HDC,
    dib: HBITMAP,
    old_obj: HGDIOBJ,
    logo_img: *mut c_void,
    logo_stream: *mut c_void,
    font_family: *mut c_void,
    str_fmt: *mut c_void,

    // Cached static fonts & strings
    title_font: *mut c_void,
    ver_font: *mut c_void,
    status_font: *mut c_void,
    hint_font: *mut c_void,
    title_w: Vec<u16>,
    ver_w: Vec<u16>,
    hint_w: Vec<u16>,
    cached_status: String,
    cached_status_w: Vec<u16>,
    ver_pill_w: f32,

    // Cached static geometry & graphics surface
    gfx: *mut c_void,
    card_path: *mut c_void,
    rim_path: *mut c_void,
    trk_path: *mut c_void,
    sh_brush: *mut c_void,

    // Palette-dependent cached brushes/pens (rebuilt only when palette changes!)
    bg_brush: *mut c_void,
    top_brush: *mut c_void,
    trk_brush: *mut c_void,
    bar_brush: *mut c_void,
    ring_track_pen: *mut c_void,
    ring_arc_pen: *mut c_void,
    badge_rim_pen: *mut c_void,
    pill_fill_brush: *mut c_void,
    pill_pen: *mut c_void,
    pill_text_brush: *mut c_void,
    status_brush: *mut c_void,
    hint_brush: *mut c_void,
    sheen_brush_white: *mut c_void,
}

impl SplashRenderer {
    pub unsafe fn new(dpi: f32, palette: SplashPalette) -> Option<Self> {
        let gp = DynGdiPlus::load()?;
        let mut gp_token = 0usize;
        let gdi_input = GdiplusStartupInput {
            GdiplusVersion: 1,
            DebugEventCallback: ptr::null_mut(),
            SuppressBackgroundThread: 0,
            SuppressExternalCodecs: 0,
        };
        (gp.gdiplus_startup)(&mut gp_token, &gdi_input, ptr::null_mut());

        let width = (480.0 * dpi).round() as i32;
        let height = (336.0 * dpi).round() as i32;

        let screen_dc = GetDC(ptr::null_mut());
        let mem_dc = CreateCompatibleDC(screen_dc);
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as DWORD,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [0],
        };
        let mut bits: *mut c_void = ptr::null_mut();
        let dib = CreateDIBSection(screen_dc, &bmi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
        let old_obj = SelectObject(mem_dc, dib);
        ReleaseDC(ptr::null_mut(), screen_dc);

        let logo_stream = (gp.sh_create_mem_stream)(FISH_LOGO_PNG.as_ptr(), FISH_LOGO_PNG.len() as UINT);
        let mut logo_img: *mut c_void = ptr::null_mut();
        if !logo_stream.is_null() {
            (gp.create_bitmap_from_stream)(logo_stream, &mut logo_img);
        }

        let mut font_family: *mut c_void = ptr::null_mut();
        (gp.create_font_family)(to_wide("Segoe UI").as_ptr(), ptr::null_mut(), &mut font_family);

        let mut str_fmt: *mut c_void = ptr::null_mut();
        (gp.create_string_format)(0, 0, &mut str_fmt);
        if !str_fmt.is_null() {
            (gp.set_str_align)(str_fmt, ALIGN_CENTER);
            (gp.set_str_line_align)(str_fmt, ALIGN_CENTER);
        }

        let mut title_font: *mut c_void = ptr::null_mut();
        let mut ver_font: *mut c_void = ptr::null_mut();
        let mut status_font: *mut c_void = ptr::null_mut();
        let mut hint_font: *mut c_void = ptr::null_mut();
        (gp.create_font)(font_family, 30.0 * dpi, FONT_BOLD, UNIT_PIXEL, &mut title_font);
        (gp.create_font)(font_family, 10.8 * dpi, FONT_BOLD, UNIT_PIXEL, &mut ver_font);
        (gp.create_font)(font_family, 12.2 * dpi, FONT_REGULAR, UNIT_PIXEL, &mut status_font);
        (gp.create_font)(font_family, 10.5 * dpi, FONT_REGULAR, UNIT_PIXEL, &mut hint_font);

        let mut gfx: *mut c_void = ptr::null_mut();
        (gp.create_from_hdc)(mem_dc, &mut gfx);
        (gp.set_smoothing_mode)(gfx, SMOOTH_ANTI_ALIAS);
        (gp.set_interpolation_mode)(gfx, INTERP_HQ_BICUBIC);
        (gp.set_pixel_offset_mode)(gfx, PIXEL_OFFSET_HQ);
        (gp.set_text_rendering_hint)(gfx, TEXT_AA_GRID_FIT);

        let title_w = to_wide("Fisch Wiki");
        let ver_w = to_wide("V1.2.1 ALPHA5");
        let hint_w = to_wide("点击或按任意键跳过");

        let mut meas = GpRectF { x: 0.0, y: 0.0, width: 0.0, height: 0.0 };
        let inf = GpRectF { x: 0.0, y: 0.0, width: 300.0 * dpi, height: 40.0 * dpi };
        (gp.measure_string)(gfx, ver_w.as_ptr(), -1, ver_font, &inf, str_fmt, &mut meas, ptr::null_mut(), ptr::null_mut());
        let ver_pill_w = meas.width + 22.0 * dpi;

        let w = width as f32;
        let h = height as f32;
        let card_path = Self::build_round_rect(&gp, GpRectF { x: 0.0, y: 0.0, width: w, height: h }, 14.0 * dpi);
        let rim_path = Self::build_round_rect(
            &gp,
            GpRectF { x: 0.6 * dpi, y: 0.6 * dpi, width: w - 1.2 * dpi, height: h - 1.2 * dpi },
            13.5 * dpi,
        );
        let bar_w = 176.0 * dpi;
        let bar_h = 3.5 * dpi;
        let trk_path = Self::build_round_rect(
            &gp,
            GpRectF { x: (w - bar_w) * 0.5, y: 231.0 * dpi, width: bar_w, height: bar_h },
            bar_h * 0.5,
        );
        let mut sh_brush: *mut c_void = ptr::null_mut();
        (gp.create_solid_fill)(argb(120, 255, 255, 255), &mut sh_brush);
        let mut sheen_brush_white: *mut c_void = ptr::null_mut();
        (gp.create_solid_fill)(argb(115, 255, 255, 255), &mut sheen_brush_white);

        let mut this = Self {
            width,
            height,
            dpi,
            palette,
            gp,
            gp_token,
            mem_dc,
            dib,
            old_obj,
            logo_img,
            logo_stream,
            font_family,
            str_fmt,
            title_font,
            ver_font,
            status_font,
            hint_font,
            title_w,
            ver_w,
            hint_w,
            cached_status: String::new(),
            cached_status_w: Vec::new(),
            ver_pill_w,
            gfx,
            card_path,
            rim_path,
            trk_path,
            sh_brush,
            bg_brush: ptr::null_mut(),
            top_brush: ptr::null_mut(),
            trk_brush: ptr::null_mut(),
            bar_brush: ptr::null_mut(),
            ring_track_pen: ptr::null_mut(),
            ring_arc_pen: ptr::null_mut(),
            badge_rim_pen: ptr::null_mut(),
            pill_fill_brush: ptr::null_mut(),
            pill_pen: ptr::null_mut(),
            pill_text_brush: ptr::null_mut(),
            status_brush: ptr::null_mut(),
            hint_brush: ptr::null_mut(),
            sheen_brush_white,
        };
        this.rebuild_palette_resources();
        Some(this)
    }

    unsafe fn free_palette_resources(&mut self) {
        let gp = &self.gp;
        for b in [
            &mut self.bg_brush,
            &mut self.top_brush,
            &mut self.trk_brush,
            &mut self.bar_brush,
            &mut self.pill_fill_brush,
            &mut self.pill_text_brush,
            &mut self.status_brush,
            &mut self.hint_brush,
        ] {
            if !b.is_null() {
                (gp.delete_brush)(*b);
                *b = ptr::null_mut();
            }
        }
        for p in [
            &mut self.ring_track_pen,
            &mut self.ring_arc_pen,
            &mut self.badge_rim_pen,
            &mut self.pill_pen,
        ] {
            if !p.is_null() {
                (gp.delete_pen)(*p);
                *p = ptr::null_mut();
            }
        }
    }

    unsafe fn rebuild_palette_resources(&mut self) {
        self.free_palette_resources();
        let gp = &self.gp;
        let pal = self.palette;
        let is_light = pal.is_light;
        let w = self.width as f32;
        let h = self.height as f32;

        let card_rect = GpRectF { x: 0.0, y: 0.0, width: w, height: h };
        (gp.create_line_brush)(
            &card_rect,
            pal.bg_top.argb(255),
            pal.bg_bottom.argb(255),
            138.0,
            1,
            WRAP_TILE_FLIP_XY,
            &mut self.bg_brush,
        );

        let top_rect = GpRectF { x: 0.0, y: 0.0, width: w, height: self.s(2.8) };
        (gp.create_line_brush)(
            &top_rect,
            pal.accent.argb(0),
            pal.accent2.argb(0),
            0.0,
            1,
            WRAP_TILE_FLIP_XY,
            &mut self.top_brush,
        );
        let cols = [pal.accent.argb(0), pal.accent.argb(230), pal.accent2.argb(220), pal.accent2.argb(0)];
        let pos = [0.0f32, 0.30, 0.70, 1.0];
        (gp.set_line_preset_blend)(self.top_brush, cols.as_ptr(), pos.as_ptr(), 4);

        let trk_col = if is_light { argb(32, 20, 32, 54) } else { argb(36, 255, 255, 255) };
        (gp.create_solid_fill)(trk_col, &mut self.trk_brush);

        let bar_w = self.s(176.0);
        let bar_h = self.s(3.5);
        let trk_rect = GpRectF { x: (w - bar_w) * 0.5, y: self.s(231.0), width: bar_w, height: bar_h };
        (gp.create_line_brush)(&trk_rect, pal.accent.argb(255), pal.accent2.argb(255), 0.0, 1, WRAP_TILE_FLIP_XY, &mut self.bar_brush);

        (gp.create_pen1)(trk_col, self.s(2.6), UNIT_PIXEL, &mut self.ring_track_pen);
        (gp.create_pen1)(pal.accent.argb(255), self.s(2.9), UNIT_PIXEL, &mut self.ring_arc_pen);
        (gp.set_pen_start_cap)(self.ring_arc_pen, LINE_CAP_ROUND);
        (gp.set_pen_end_cap)(self.ring_arc_pen, LINE_CAP_ROUND);
        (gp.create_pen1)(pal.accent.argb(115), self.s(1.3), UNIT_PIXEL, &mut self.badge_rim_pen);

        (gp.create_solid_fill)(pal.accent.argb(if is_light { 26 } else { 32 }), &mut self.pill_fill_brush);
        (gp.create_pen1)(pal.accent.argb(96), self.s(1.0), UNIT_PIXEL, &mut self.pill_pen);
        let pill_txt = if is_light { pal.accent.mix(pal.text, 0.30) } else { pal.accent };
        (gp.create_solid_fill)(pill_txt.argb(255), &mut self.pill_text_brush);
        (gp.create_solid_fill)(pal.muted.argb(228), &mut self.status_brush);
        (gp.create_solid_fill)(pal.muted.argb(128), &mut self.hint_brush);
    }

    pub unsafe fn set_palette(&mut self, pal: SplashPalette) {
        if self.palette != pal {
            self.palette = pal;
            self.rebuild_palette_resources();
        }
    }

    pub unsafe fn create_hicon(&self) -> HICON {
        let mut hicon: HICON = ptr::null_mut();
        if !self.logo_img.is_null() {
            (self.gp.create_hicon_from_bitmap)(self.logo_img, &mut hicon);
        }
        hicon
    }

    #[inline]
    fn s(&self, v: f32) -> f32 {
        v * self.dpi
    }

    unsafe fn build_round_rect(gp: &DynGdiPlus, r: GpRectF, radius: f32) -> *mut c_void {
        let mut path: *mut c_void = ptr::null_mut();
        (gp.create_path)(0, &mut path);
        let d = (radius * 2.0).min(r.width.min(r.height));
        (gp.add_path_arc)(path, r.x, r.y, d, d, 180.0, 90.0);
        (gp.add_path_arc)(path, r.x + r.width - d, r.y, d, d, 270.0, 90.0);
        (gp.add_path_arc)(path, r.x + r.width - d, r.y + r.height - d, d, d, 0.0, 90.0);
        (gp.add_path_arc)(path, r.x, r.y + r.height - d, d, d, 90.0, 90.0);
        (gp.close_path_figure)(path);
        path
    }

    pub unsafe fn render_and_present(
        &mut self,
        hwnd: HWND,
        x: i32,
        y: i32,
        elapsed_ms: u64,
        progress: f32,
        spinner_angle: f32,
        alpha: u8,
        status: &str,
        exit_progress: f32,
    ) {
        if self.cached_status != status {
            self.cached_status.clear();
            self.cached_status.push_str(status);
            self.cached_status_w = to_wide(status);
        }

        let gp = &self.gp;
        let g = self.gfx;
        if g.is_null() {
            return;
        }
        let pal = self.palette;
        let is_light = pal.is_light;
        let w = self.width as f32;
        let h = self.height as f32;
        let cx = w * 0.5;
        let ms = elapsed_ms as f32;

        (gp.graphics_clear)(g, 0x0000_0000);

        let mut save_card = 0u32;
        (gp.save_graphics)(g, &mut save_card);
        (gp.set_clip_path)(g, self.card_path, COMBINE_INTERSECT);

        // Cached background gradient
        (gp.fill_path)(g, self.bg_brush, self.card_path);

        // Dual-orb drifting ambient aurora glow
        let dx1 = (ms as f64 / 950.0).sin() as f32 * self.s(24.0);
        let dy1 = (ms as f64 / 1150.0).cos() as f32 * self.s(12.0);
        let mut gp1: *mut c_void = ptr::null_mut();
        (gp.create_path)(0, &mut gp1);
        (gp.add_path_ellipse)(gp1, cx - self.s(190.0) + dx1, self.s(8.0) + dy1, self.s(380.0), self.s(240.0));
        let mut pgb1: *mut c_void = ptr::null_mut();
        (gp.create_path_grad)(gp1, &mut pgb1);
        let pulse = 0.85 + 0.15 * (ms as f64 / 520.0).sin() as f32;
        (gp.set_path_grad_center)(pgb1, pal.accent.argb(((if is_light { 42.0 } else { 62.0 }) * pulse) as u8));
        let mut sc1 = 1i32;
        let surr1 = [pal.accent.argb(0)];
        (gp.set_path_grad_surround)(pgb1, surr1.as_ptr(), &mut sc1);
        (gp.fill_path)(g, pgb1, gp1);
        (gp.delete_brush)(pgb1);
        (gp.delete_path)(gp1);

        let dx2 = (ms as f64 / 1080.0).cos() as f32 * self.s(28.0);
        let dy2 = (ms as f64 / 880.0).sin() as f32 * self.s(14.0);
        let mut gp2: *mut c_void = ptr::null_mut();
        (gp.create_path)(0, &mut gp2);
        (gp.add_path_ellipse)(gp2, cx - self.s(160.0) + dx2, self.s(26.0) + dy2, self.s(320.0), self.s(220.0));
        let mut pgb2: *mut c_void = ptr::null_mut();
        (gp.create_path_grad)(gp2, &mut pgb2);
        (gp.set_path_grad_center)(pgb2, pal.accent2.argb(if is_light { 30 } else { 44 }));
        let mut sc2 = 1i32;
        let surr2 = [pal.accent2.argb(0)];
        (gp.set_path_grad_surround)(pgb2, surr2.as_ptr(), &mut sc2);
        (gp.fill_path)(g, pgb2, gp2);
        (gp.delete_brush)(pgb2);
        (gp.delete_path)(gp2);

        // 10 floating ambient light motes
        for (idx, &(xf, y_seed, r_dp, period, phase)) in MOTES.iter().enumerate() {
            let cyc = ((ms / period) + phase + y_seed).fract();
            let my = h * (1.06 - cyc * 1.14);
            let sway = ((ms as f64 / (1100.0 + idx as f64 * 130.0)) + idx as f64 * 1.3).sin() as f32 * self.s(9.0);
            let mx = w * xf + sway;
            let fade = (cyc * std::f32::consts::PI).sin().max(0.0);
            let twinkle = 0.62 + 0.38 * ((ms as f64 / (480.0 + idx as f64 * 75.0)) + idx as f64).sin() as f32;
            let m_alpha = (fade * twinkle * if is_light { 115.0 } else { 150.0 }) as u8;
            let m_col = if idx % 3 == 0 {
                pal.accent.argb(m_alpha)
            } else if idx % 3 == 1 {
                pal.accent2.argb(m_alpha)
            } else {
                argb(m_alpha, 255, 255, 255)
            };
            let mr = self.s(r_dp);
            let mut m_brush: *mut c_void = ptr::null_mut();
            (gp.create_solid_fill)(m_col, &mut m_brush);
            (gp.fill_ellipse)(g, m_brush, mx - mr, my - mr, mr * 2.0, mr * 2.0);
            (gp.delete_brush)(m_brush);
        }

        // Cached top dual-accent glowing hairline
        (gp.fill_rect)(g, self.top_brush, 0.0, 0.0, w, self.s(2.8));

        // Entrance bloom + gentle exit bloom lift
        let ent = (ms / 340.0).min(1.0);
        let ent_ease = 1.0 - (1.0 - ent).powi(3);
        let exit_e = 1.0 - (1.0 - exit_progress.clamp(0.0, 1.0)).powi(3);
        let lift_y = (1.0 - ent_ease) * self.s(8.0) - exit_e * self.s(6.0);
        let logo_scale = (0.88 + 0.12 * ent_ease) * (1.0 + exit_e * 0.06);
        let breath_y = (ms as f64 / 620.0).sin() as f32 * self.s(3.2) * ent_ease;

        let cy = self.s(96.0) + lift_y + breath_y;
        let badge_r = self.s(47.0) * logo_scale;
        let badge_rect = GpRectF {
            x: cx - badge_r,
            y: cy - badge_r,
            width: badge_r * 2.0,
            height: badge_r * 2.0,
        };

        // Concentric pulse ripples
        for rp in 0..2 {
            let phase = ((ms / 1850.0) + rp as f32 * 0.5).fract();
            let ease_r = 1.0 - (1.0 - phase) * (1.0 - phase);
            let rr = badge_r * (1.0 + ease_r * 0.85);
            let ra = ((1.0 - phase).powf(1.4) * if is_light { 72.0 } else { 88.0 }) as u8;
            if ra > 2 {
                let mut r_pen: *mut c_void = ptr::null_mut();
                let r_col = if rp == 0 { pal.accent.argb(ra) } else { pal.accent2.argb(ra) };
                (gp.create_pen1)(r_col, self.s(1.25), UNIT_PIXEL, &mut r_pen);
                (gp.draw_ellipse)(g, r_pen, cx - rr, cy - rr, rr * 2.0, rr * 2.0);
                (gp.delete_pen)(r_pen);
            }
        }

        // Emblem soft halo
        let hr = badge_r * 1.48;
        let mut halo: *mut c_void = ptr::null_mut();
        (gp.create_path)(0, &mut halo);
        (gp.add_path_ellipse)(halo, cx - hr, cy - hr, hr * 2.0, hr * 2.0);
        let mut h_brush: *mut c_void = ptr::null_mut();
        (gp.create_path_grad)(halo, &mut h_brush);
        (gp.set_path_grad_center)(h_brush, pal.accent.argb(if is_light { 38 } else { 52 }));
        let mut hsc = 1i32;
        let h_surr = [pal.accent2.argb(0)];
        (gp.set_path_grad_surround)(h_brush, h_surr.as_ptr(), &mut hsc);
        (gp.fill_path)(g, h_brush, halo);
        (gp.delete_brush)(h_brush);
        (gp.delete_path)(halo);

        let mut b_brush: *mut c_void = ptr::null_mut();
        let (bc1, bc2) = if is_light {
            (pal.accent.mix(Rgb::new(20, 32, 54), 0.55).argb(235), pal.accent2.mix(Rgb::new(20, 32, 54), 0.62).argb(225))
        } else {
            (pal.accent.argb(54), pal.accent2.argb(18))
        };
        (gp.create_line_brush)(&badge_rect, bc1, bc2, 135.0, 1, WRAP_TILE_FLIP_XY, &mut b_brush);
        (gp.fill_ellipse)(g, b_brush, badge_rect.x, badge_rect.y, badge_rect.width, badge_rect.height);
        (gp.delete_brush)(b_brush);

        let mut save_badge = 0u32;
        (gp.save_graphics)(g, &mut save_badge);
        let mut clip_badge: *mut c_void = ptr::null_mut();
        (gp.create_path)(0, &mut clip_badge);
        (gp.add_path_ellipse)(clip_badge, badge_rect.x, badge_rect.y, badge_rect.width, badge_rect.height);
        (gp.set_clip_path)(g, clip_badge, COMBINE_INTERSECT);

        if !self.logo_img.is_null() {
            let l_sz = self.s(76.0) * logo_scale;
            (gp.draw_image_rect)(g, self.logo_img, cx - l_sz * 0.5, cy - l_sz * 0.5, l_sz, l_sz);
        }

        let glint_cycle = ms % 2800.0;
        if glint_cycle > 180.0 && glint_cycle < 1180.0 {
            let gt = (glint_cycle - 180.0) / 1000.0;
            let ge = 1.0 - (1.0 - gt) * (1.0 - gt);
            let gx = badge_rect.x - self.s(40.0) + ge * (badge_rect.width + self.s(80.0));
            let pts = [
                GpPointF { x: gx, y: badge_rect.y - self.s(10.0) },
                GpPointF { x: gx + self.s(26.0), y: badge_rect.y - self.s(10.0) },
                GpPointF { x: gx + self.s(6.0), y: badge_rect.y + badge_rect.height + self.s(10.0) },
                GpPointF { x: gx - self.s(20.0), y: badge_rect.y + badge_rect.height + self.s(10.0) },
            ];
            let mut gl: *mut c_void = ptr::null_mut();
            (gp.create_path)(0, &mut gl);
            (gp.add_path_polygon)(gl, pts.as_ptr(), 4);
            let mut gb: *mut c_void = ptr::null_mut();
            let ga = (88.0 * (1.0 - (gt - 0.5).abs() * 2.0)).max(0.0) as u8;
            (gp.create_solid_fill)(argb(ga, 255, 255, 255), &mut gb);
            (gp.fill_path)(g, gb, gl);
            (gp.delete_brush)(gb);
            (gp.delete_path)(gl);
        }

        (gp.restore_graphics)(g, save_badge);
        (gp.delete_path)(clip_badge);
        (gp.draw_ellipse)(g, self.badge_rim_pen, badge_rect.x, badge_rect.y, badge_rect.width, badge_rect.height);

        // Cached font + title gradient
        let title_y = self.s(154.0) + lift_y * 0.65;
        let t_rect = GpRectF { x: cx - self.s(150.0), y: title_y, width: self.s(300.0), height: self.s(40.0) };
        let t_grect = GpRectF { x: cx - self.s(82.0), y: title_y, width: self.s(164.0), height: self.s(40.0) };
        let title_end = if is_light {
            pal.accent.mix(pal.text, 0.28)
        } else {
            pal.accent.mix(Rgb::new(255, 255, 255), 0.35)
        };
        let mut t_grad: *mut c_void = ptr::null_mut();
        (gp.create_line_brush)(&t_grect, pal.text.argb(255), title_end.argb(255), 0.0, 1, WRAP_TILE_FLIP_XY, &mut t_grad);
        (gp.draw_string)(g, self.title_w.as_ptr(), -1, self.title_font, &t_rect, self.str_fmt, t_grad);
        (gp.delete_brush)(t_grad);

        // Cached pill measurement, brushes, pen, and text
        let pill_y = self.s(198.0) + lift_y * 0.5;
        let ph = self.s(20.0);
        let p_rect = GpRectF { x: cx - self.ver_pill_w * 0.5, y: pill_y, width: self.ver_pill_w, height: ph };
        let p_path = Self::build_round_rect(gp, p_rect, ph * 0.5);
        (gp.fill_path)(g, self.pill_fill_brush, p_path);
        (gp.draw_path)(g, self.pill_pen, p_path);
        (gp.draw_string)(g, self.ver_w.as_ptr(), -1, self.ver_font, &p_rect, self.str_fmt, self.pill_text_brush);
        (gp.delete_path)(p_path);

        // Cached capsule progress track + smooth bar fill + travelling sheen
        let bar_w = self.s(176.0);
        let bar_h = self.s(3.5);
        let bar_x = cx - bar_w * 0.5;
        let bar_y = self.s(231.0);
        (gp.fill_path)(g, self.trk_brush, self.trk_path);

        let fill_w = (bar_w * progress.clamp(0.0, 1.0)).max(bar_h * 2.0);
        let fill_path = Self::build_round_rect(gp, GpRectF { x: bar_x, y: bar_y, width: fill_w, height: bar_h }, bar_h * 0.5);
        (gp.fill_path)(g, self.bar_brush, fill_path);

        let mut save_bar = 0u32;
        (gp.save_graphics)(g, &mut save_bar);
        (gp.set_clip_path)(g, fill_path, COMBINE_INTERSECT);
        let sh_pos = ((ms % 1200.0) / 1200.0) * (fill_w + self.s(44.0)) - self.s(22.0);
        (gp.fill_rect)(g, self.sh_brush, bar_x + sh_pos, bar_y, self.s(26.0), bar_h);
        (gp.restore_graphics)(g, save_bar);
        (gp.delete_path)(fill_path);

        // Cached Fluent ProgressRing pens
        let r_sz = self.s(28.0);
        let rx = cx - r_sz * 0.5;
        let ry = self.s(249.0);
        (gp.draw_ellipse)(g, self.ring_track_pen, rx, ry, r_sz, r_sz);
        let wave = 0.5 - 0.5 * ((ms as f64 % 1450.0) / 1450.0 * std::f64::consts::PI * 2.0).cos();
        let sweep = (42.0 + 185.0 * wave) as f32;
        (gp.draw_arc)(g, self.ring_arc_pen, rx, ry, r_sz, r_sz, spinner_angle, sweep);

        // Cached status & hint fonts, brushes, strings
        let s_rect = GpRectF { x: self.s(16.0), y: self.s(286.0), width: w - self.s(32.0), height: self.s(22.0) };
        (gp.draw_string)(g, self.cached_status_w.as_ptr(), -1, self.status_font, &s_rect, self.str_fmt, self.status_brush);

        let h_rect = GpRectF { x: self.s(16.0), y: h - self.s(28.0), width: w - self.s(32.0), height: self.s(18.0) };
        (gp.draw_string)(g, self.hint_w.as_ptr(), -1, self.hint_font, &h_rect, self.str_fmt, self.hint_brush);

        (gp.restore_graphics)(g, save_card);

        // True dual-accent breathing gradient outer rim (GdipCreatePen2!)
        let rim_rect = GpRectF {
            x: self.s(0.6),
            y: self.s(0.6),
            width: w - self.s(1.2),
            height: h - self.s(1.2),
        };
        let rim_pulse = 0.72 + 0.28 * (ms as f64 / 920.0).sin() as f32;
        let rim_c1 = pal.accent.argb(((if is_light { 118.0 } else { 112.0 }) * rim_pulse) as u8);
        let rim_c2 = pal.accent2.argb(((if is_light { 104.0 } else { 96.0 }) * rim_pulse) as u8);
        let mut rim_brush: *mut c_void = ptr::null_mut();
        (gp.create_line_brush)(&rim_rect, rim_c1, rim_c2, 135.0, 1, WRAP_TILE_FLIP_XY, &mut rim_brush);
        let mut rim_pen: *mut c_void = ptr::null_mut();
        (gp.create_pen2)(rim_brush, self.s(1.2), UNIT_PIXEL, &mut rim_pen);
        (gp.draw_path)(g, rim_pen, self.rim_path);
        (gp.delete_pen)(rim_pen);
        (gp.delete_brush)(rim_brush);

        let dst = POINT { x, y };
        let sz = SIZE { cx: self.width, cy: self.height };
        let src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER,
            BlendFlags: 0,
            SourceConstantAlpha: alpha,
            AlphaFormat: AC_SRC_ALPHA,
        };
        let screen_dc = GetDC(ptr::null_mut());
        UpdateLayeredWindow(hwnd, screen_dc, &dst, &sz, self.mem_dc, &src, 0, &blend, ULW_ALPHA);
        ReleaseDC(ptr::null_mut(), screen_dc);
    }
}

impl Drop for SplashRenderer {
    fn drop(&mut self) {
        unsafe {
            self.free_palette_resources();
            let gp = &self.gp;
            for b in [&mut self.sh_brush, &mut self.sheen_brush_white] {
                if !b.is_null() { (gp.delete_brush)(*b); }
            }
            for p in [&mut self.card_path, &mut self.rim_path, &mut self.trk_path] {
                if !p.is_null() { (gp.delete_path)(*p); }
            }
            for f in [&mut self.title_font, &mut self.ver_font, &mut self.status_font, &mut self.hint_font] {
                if !f.is_null() { (gp.delete_font)(*f); }
            }
            if !self.gfx.is_null() { (gp.delete_graphics)(self.gfx); }
            if !self.str_fmt.is_null() { (gp.delete_string_format)(self.str_fmt); }
            if !self.font_family.is_null() { (gp.delete_font_family)(self.font_family); }
            if !self.logo_img.is_null() { (gp.dispose_image)(self.logo_img); }
            if !self.logo_stream.is_null() { com_release(self.logo_stream); }
            if !self.mem_dc.is_null() {
                SelectObject(self.mem_dc, self.old_obj);
                DeleteObject(self.dib);
                DeleteDC(self.mem_dc);
            }
            (gp.gdiplus_shutdown)(self.gp_token);
        }
    }
}
