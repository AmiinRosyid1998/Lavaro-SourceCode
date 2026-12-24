//! Pembungkus tipis GDI/GDI+ untuk menggambar antarmuka tanpa HTML.
use crate::lang::rtl;
use std::ptr::null_mut;
use windows::core::{w, HSTRING};
use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::GdiPlus::*;
use windows::Win32::System::Com::IStream;
use windows::Win32::UI::Shell::SHCreateMemStream;

pub fn rect(x: i32, y: i32, w: i32, h: i32) -> RECT {
    RECT { left: x, top: y, right: x + w, bottom: y + h }
}

pub fn hit(r: &RECT, x: i32, y: i32) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

/// 0xRRGGBB menjadi COLORREF (0xBBGGRR).
pub fn cr(rgb: u32) -> COLORREF {
    COLORREF((rgb & 0xff) << 16 | rgb & 0xff00 | rgb >> 16 & 0xff)
}

pub fn startup() {
    let mut token = 0usize;
    let input = GdiplusStartupInput { GdiplusVersion: 1, ..Default::default() };
    unsafe { GdiplusStartup(&mut token, &input, null_mut()) };
}

/// `1`: gambarnya nyaris hitam, jadi hilang di latar gelap.
pub struct Image(*mut GpBitmap, bool);

impl Image {
    pub fn from_stream(s: &IStream) -> Option<Self> {
        let mut b = null_mut();
        unsafe { GdipCreateBitmapFromStream(s, &mut b) };
        (!b.is_null()).then(|| Self(b, black(b)))
    }
    /// Tidak seperti `from_file`, berkas asalnya tidak terkunci selama gambarnya dipakai.
    pub fn from_bytes(raw: &[u8]) -> Option<Self> {
        Self::from_stream(&unsafe { SHCreateMemStream(Some(raw)) }?)
    }
    pub fn is_black(&self) -> bool {
        self.1
    }
    pub fn from_file(path: &std::path::Path) -> Option<Self> {
        let mut b = null_mut();
        unsafe { GdipCreateBitmapFromFile(&HSTRING::from(path), &mut b) };
        (!b.is_null()).then_some(Self(b, false))
    }
    pub fn size(&self) -> (i32, i32) {
        let (mut w, mut h) = (0, 0);
        unsafe {
            GdipGetImageWidth(self.0 as _, &mut w);
            GdipGetImageHeight(self.0 as _, &mut h);
        }
        (w.max(1) as i32, h.max(1) as i32)
    }
}

/// Hanya untuk ikon kecil: bagian yang terlihat hampir seluruhnya gelap.
fn black(b: *mut GpBitmap) -> bool {
    let (mut w, mut h) = (0, 0);
    unsafe {
        GdipGetImageWidth(b as _, &mut w);
        GdipGetImageHeight(b as _, &mut h);
    }
    if w == 0 || h == 0 || w > 256 || h > 256 {
        return false;
    }
    let (mut seen, mut dark) = (0, 0);
    for i in 0..400u32 {
        let mut c = 0u32;
        unsafe { GdipBitmapGetPixel(b, ((i % 20 * 2 + 1) * w / 40) as i32, ((i / 20 * 2 + 1) * h / 40) as i32, &mut c) };
        if c >> 24 > 128 {
            seen += 1;
            dark += ((c >> 16 & 255).max(c >> 8 & 255).max(c & 255) < 72) as i32;
        }
    }
    seen > 0 && dark * 10 > seen * 9
}

impl Drop for Image {
    fn drop(&mut self) {
        unsafe { GdipDisposeImage(self.0 as _) };
    }
}

/// Bitmap layar di memori, dipakai untuk double-buffer dan cache wallpaper.
pub struct Surface {
    pub dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    pub w: i32,
    pub h: i32,
}

impl Surface {
    pub fn new(reference: HDC, w: i32, h: i32) -> Self {
        unsafe {
            let dc = CreateCompatibleDC(Some(reference));
            let bmp = CreateCompatibleBitmap(reference, w.max(1), h.max(1));
            let old = SelectObject(dc, bmp.into());
            Self { dc, bmp, old, w, h }
        }
    }
    /// Kanvas satu bingkai di memori biasa. GDI+ menulis langsung ke pikselnya, jadi lapisan
    /// tembus pandang jauh lebih murah daripada di bitmap milik layar.
    pub fn frame(reference: HDC, w: i32, h: i32) -> Self {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w.max(1), biHeight: -h.max(1), biPlanes: 1, biBitCount: 32, ..Default::default() },
            ..Default::default()
        };
        unsafe {
            let dc = CreateCompatibleDC(Some(reference));
            let mut bits = null_mut();
            match CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0) {
                std::result::Result::Ok(bmp) => {
                    let old = SelectObject(dc, bmp.into());
                    Self { dc, bmp, old, w, h }
                }
                Err(_) => {
                    let _ = DeleteDC(dc);
                    Self::new(reference, w, h)
                }
            }
        }
    }
    pub fn from_pixels(reference: HDC, px: &[u32], w: i32, h: i32) -> Self {
        let s = Self::new(reference, w, h);
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        if px.len() == (w * h) as usize {
            unsafe {
                SetDIBitsToDevice(s.dc, 0, 0, w as u32, h as u32, 0, 0, 0, h as u32, px.as_ptr() as *const _, &info, DIB_RGB_COLORS);
            }
        }
        s
    }
    /// Warna rata-rata satu area, dari beberapa titik contoh.
    pub fn average(&self, r: &RECT) -> u32 {
        let mut sum = [0u32; 3];
        for i in 0..24 {
            let (x, y) = (r.left + (r.right - r.left) * (i % 8 * 2 + 1) / 16, r.top + (r.bottom - r.top) * (i / 8 * 2 + 1) / 6);
            let c = unsafe { GetPixel(self.dc, x.clamp(0, self.w - 1), y.clamp(0, self.h - 1)) }.0;
            (0..3).for_each(|q| sum[q] += c >> (q * 8) & 255);
        }
        sum[0] / 24 << 16 | sum[1] / 24 << 8 | sum[2] / 24
    }
    /// Tampilkan memenuhi ukuran lain (dipakai sebentar saat jendela diubah ukurannya).
    pub fn stretch_to(&self, dc: HDC, x: i32, y: i32, w: i32, h: i32) {
        unsafe {
            SetStretchBltMode(dc, HALFTONE);
            let _ = StretchBlt(dc, x, y, w, h, Some(self.dc), 0, 0, self.w, self.h, SRCCOPY);
        }
    }
    /// Timpakan ke `dc` dengan tembus pandang `alpha`, dimulai dari (sx, sy) di gambar ini.
    pub fn veil(&self, dc: HDC, r: &RECT, sx: i32, sy: i32, alpha: u8) {
        let f = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: alpha, AlphaFormat: 0 };
        let (w, h) = ((r.right - r.left).min(self.w - sx), (r.bottom - r.top).min(self.h - sy));
        if w > 0 && h > 0 {
            let _ = unsafe { AlphaBlend(dc, r.left, r.top, w, h, self.dc, sx, sy, w, h, f) };
        }
    }
    /// Salin sebagian: mulai dari (sx, sy) di gambar ini ke pojok kiri atas `dc`.
    pub fn part_to(&self, dc: HDC, sx: i32, sy: i32) {
        unsafe {
            let _ = BitBlt(dc, 0, 0, self.w - sx, self.h - sy, Some(self.dc), sx, sy, SRCCOPY);
        }
    }
    pub fn copy_to(&self, dc: HDC, x: i32, y: i32) {
        unsafe {
            let _ = BitBlt(dc, x, y, self.w, self.h, Some(self.dc), 0, 0, SRCCOPY);
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bmp.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

pub struct Font(pub HFONT);

impl Font {
    pub fn new(px: i32, weight: i32, icon: bool) -> Self {
        // Ikon Windows 11 bila ada; di Windows 10 pakai pendahulunya.
        let has = |f: &str| {
            let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
            std::path::Path::new(&root).join("Fonts").join(f).exists()
        };
        let face = match icon {
            true if has("SegoeIcons.ttf") => w!("Segoe Fluent Icons"),
            true => w!("Segoe MDL2 Assets"),
            // Judul memakai huruf Windows 11 bila ada. Teks kecil tetap Segoe UI: di ukuran itu bentuknya lebih rapi.
            _ if px >= 24 && has("SegUIVar.ttf") => w!("Segoe UI Variable Display"),
            _ if weight == 600 => w!("Segoe UI Semibold"),
            _ => w!("Segoe UI"),
        };
        Self(unsafe {
            CreateFontW(
                -px, 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, 0, face,
            )
        })
    }
}

impl Drop for Font {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteObject(self.0.into());
        }
    }
}

fn add_round(path: *mut GpPath, r: &RECT, radius: i32) {
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    if w <= 0 || h <= 0 {
        return;
    }
    let d = (radius * 2).min(w).min(h);
    unsafe {
        if d <= 0 {
            GdipAddPathRectangleI(path, r.left, r.top, w, h);
            return;
        }
        GdipStartPathFigure(path);
        GdipAddPathArcI(path, r.left, r.top, d, d, 180.0, 90.0);
        GdipAddPathArcI(path, r.right - d, r.top, d, d, 270.0, 90.0);
        GdipAddPathArcI(path, r.right - d, r.bottom - d, d, d, 0.0, 90.0);
        GdipAddPathArcI(path, r.left, r.bottom - d, d, d, 90.0, 90.0);
        GdipClosePathFigure(path);
    }
}

pub const LEFT: DRAW_TEXT_FORMAT = DT_LEFT;
pub const CENTER: DRAW_TEXT_FORMAT = DT_CENTER;
pub const RIGHT: DRAW_TEXT_FORMAT = DT_RIGHT;

/// Urutan baca teks: huruf Arab dan Ibrani disusun dari kanan ke kiri, termasuk angka dan tanda bacanya.
fn reading(s: &str) -> DRAW_TEXT_FORMAT {
    let arabic = |c| matches!(c, '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{fefc}');
    if rtl() && s.chars().any(arabic) { DT_RTLREADING } else { DT_LEFT }
}

/// Isian satu bentuk.
enum Ink<'a> {
    Flat(u32),
    Across(u32, u32),
    Down(u32, u32),
    /// x, y, jari-jari, warna di tengah; memudar sampai bening di tepinya.
    Spot(i32, i32, i32, u32),
    Frost(&'a Frost, i32, i32),
}

impl Ink<'_> {
    unsafe fn brush(&self, r: &RECT) -> *mut GpBrush {
        let line = |a: u32, b: u32, mode| {
            let gr = Rect { X: r.left - 1, Y: r.top - 1, Width: r.right - r.left + 2, Height: r.bottom - r.top + 2 };
            let mut g = null_mut();
            GdipCreateLineBrushFromRectI(&gr, a, b, mode, WrapModeTileFlipXY, &mut g);
            g as *mut GpBrush
        };
        match *self {
            Ink::Across(a, b) if a != b => line(a, b, LinearGradientModeHorizontal),
            Ink::Down(a, b) if a != b => line(a, b, LinearGradientModeVertical),
            Ink::Flat(a) | Ink::Across(a, _) | Ink::Down(a, _) => {
                let mut b = null_mut();
                GdipCreateSolidFill(a, &mut b);
                b as _
            }
            Ink::Spot(x, y, d, argb) => {
                let (mut path, mut g) = (null_mut(), null_mut());
                GdipCreatePath(FillModeAlternate, &mut path);
                GdipAddPathEllipseI(path, x - d, y - d, d * 2, d * 2);
                GdipCreatePathGradientFromPath(path, &mut g);
                GdipSetPathGradientCenterColor(g, argb);
                let (edge, mut n) = (argb & 0xff_ffff, 1);
                GdipSetPathGradientSurroundColorsWithCount(g, &edge, &mut n);
                GdipDeletePath(path);
                g as _
            }
            Ink::Frost(f, x, y) => {
                let mut b = null_mut();
                GdipCreateTexture(f.bmp as _, WrapModeTileFlipXY, &mut b);
                GdipTranslateTextureTransform(b, x as f32, y as f32, MatrixOrderPrepend);
                GdipScaleTextureTransform(b, f.k as f32, f.k as f32, MatrixOrderPrepend);
                b as _
            }
        }
    }
}

/// Bahan satu lembar kaca; semua warna 0xAARRGGBB.
#[derive(Clone, Copy)]
pub struct Glass {
    pub top: u32,
    pub bottom: u32,
    pub rim: u32,
    pub rim2: u32,
    /// Bayangan per lapis (delapan lapis), dan jarak antara tiap dua lapis.
    pub shade: u32,
    pub lift: i32,
}

/// Penyetelan warna di balik kaca: kejenuhan, penguatan, dan warna dasar.
/// Rentang terangnya jadi terbatas, supaya teks di atasnya selalu terbaca apa pun latarnya.
#[derive(Clone, Copy)]
pub struct Tune(pub f32, pub f32, pub f32);

/// Potongan gambar yang diperkecil lalu diburamkan. Saat dipakai, diperbesar lagi `k` kali.
pub struct Frost {
    bmp: *mut GpBitmap,
    /// Bitmap GDI+ membaca langsung dari sini, jadi harus tetap hidup bersamanya.
    #[allow(dead_code)]
    px: Vec<u32>,
    k: i32,
    pub w: i32,
    pub h: i32,
}

impl Frost {
    /// Ambil w x h piksel dari `src` mulai (x, y), perkecil `k` kali, lalu buramkan sejauh `blur` piksel kecil.
    pub fn grab(src: HDC, x: i32, y: i32, w: i32, h: i32, k: i32, blur: usize, tune: Option<Tune>) -> Option<Self> {
        let (sw, sh) = (((w + k - 1) / k).max(1), ((h + k - 1) / k).max(1));
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: sw, biHeight: -sh, biPlanes: 1, biBitCount: 32, ..Default::default() },
            ..Default::default()
        };
        let mut px = unsafe {
            let dc = CreateCompatibleDC(Some(src));
            let mut bits = null_mut();
            let std::result::Result::Ok(bmp) = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0) else {
                let _ = DeleteDC(dc);
                return None;
            };
            let old = SelectObject(dc, bmp.into());
            SetStretchBltMode(dc, HALFTONE);
            let _ = StretchBlt(dc, 0, 0, sw, sh, Some(src), x, y, sw * k, sh * k, SRCCOPY);
            let _ = GdiFlush();
            let px = std::slice::from_raw_parts(bits as *const u32, (sw * sh) as usize).to_vec();
            SelectObject(dc, old);
            let _ = DeleteObject(bmp.into());
            let _ = DeleteDC(dc);
            px
        };
        if blur > 0 {
            soften(&mut px, sw as usize, sh as usize, blur);
        }
        if let Some(t) = tune {
            px.iter_mut().for_each(|c| *c = tuned(*c, t));
        }
        Self::from_pixels(px, sw, sh, k)
    }

    pub fn from_pixels(px: Vec<u32>, w: i32, h: i32, k: i32) -> Option<Self> {
        if w <= 0 || h <= 0 || px.len() != (w * h) as usize {
            return None;
        }
        let mut bmp = null_mut();
        // GDI+ membaca langsung dari `px`, jadi keduanya disimpan bersama.
        unsafe { GdipCreateBitmapFromScan0(w, h, w * 4, 139_273, Some(px.as_ptr() as *const _), &mut bmp) };
        (!bmp.is_null()).then_some(Self { bmp, px, k, w, h })
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.px.len()
    }
}

impl Drop for Frost {
    fn drop(&mut self) {
        unsafe { GdipDisposeImage(self.bmp as _) };
    }
}

pub fn tuned(c: u32, Tune(sat, gain, base): Tune) -> u32 {
    let f = |s: u32| (c >> s & 255) as f32;
    let l = f(16) * 0.3 + f(8) * 0.59 + f(0) * 0.11;
    let g = |s: u32| (((l + (f(s) - l) * sat).clamp(0.0, 255.0) * gain + base).clamp(0.0, 255.0) as u32) << s;
    g(16) | g(8) | g(0)
}

/// Tiga kali rata-rata kotak di kedua arah, hasilnya mendekati buram Gauss.
fn soften(px: &mut [u32], w: usize, h: usize, d: usize) {
    let mut line: Vec<u32> = Vec::new();
    let mut run = |px: &mut [u32], start: usize, step: usize, n: usize| {
        for _ in 0..3 {
            line.clear();
            line.extend((0..n).map(|i| px[start + i * step]));
            let at = |i: isize| line[i.clamp(0, n as isize - 1) as usize];
            let (d, m) = (d as isize, (d * 2 + 1) as u32);
            let mut sum = [0u32; 3];
            for i in -d..=d {
                let c = at(i);
                (0..3).for_each(|q| sum[q] += c >> (q * 8) & 255);
            }
            for i in 0..n {
                px[start + i * step] = sum[0] / m | (sum[1] / m) << 8 | (sum[2] / m) << 16;
                let (a, b) = (at(i as isize - d), at(i as isize + d + 1));
                (0..3).for_each(|q| sum[q] = sum[q] + (b >> (q * 8) & 255) - (a >> (q * 8) & 255));
            }
        }
    };
    (0..h).for_each(|y| run(px, y * w, 1, w));
    (0..w).for_each(|x| run(px, x, w, h));
}

pub struct Canvas {
    pub dc: HDC,
    g: *mut GpGraphics,
}

impl Canvas {
    fn with_mode(dc: HDC, mode: InterpolationMode) -> Self {
        let mut g = null_mut();
        unsafe {
            GdipCreateFromHDC(dc, &mut g);
            GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
            GdipSetInterpolationMode(g, mode);
            GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
        }
        Self { dc, g }
    }

    /// Kanvas untuk bingkai langsung: interpolasi bilinear yang ringan.
    /// Dipakai tiap frame, jadi dipilih yang murah; untuk ikon kecil dan foto
    /// mungil bedanya tak terlihat.
    pub fn new(dc: HDC) -> Self {
        Self::with_mode(dc, InterpolationModeBilinear)
    }

    /// Kanvas mutu tinggi untuk gambar yang di-cache sekali (wallpaper, thumbnail).
    pub fn hq(dc: HDC) -> Self {
        Self::with_mode(dc, InterpolationModeHighQualityBicubic)
    }

    pub fn fill(&self, r: &RECT, rgb: u32) {
        unsafe {
            let b = CreateSolidBrush(cr(rgb));
            FillRect(self.dc, r, b);
            let _ = DeleteObject(b.into());
        }
    }

    /// Lapisan warna tembus pandang di atas satu area.
    pub fn shade(&self, r: &RECT, argb: u32) {
        unsafe {
            let mut b = null_mut();
            GdipCreateSolidFill(argb, &mut b);
            GdipFillRectangleI(self.g, b as _, r.left, r.top, r.right - r.left, r.bottom - r.top);
            GdipDeleteBrush(b as _);
        }
    }

    /// Kotak bersudut bulat; warna 0xAARRGGBB.
    pub fn round(&self, r: &RECT, radius: i32, argb: u32) {
        self.shape(r, Ink::Flat(argb), |p| add_round(p, r, radius));
    }

    /// Kotak bersudut bulat dengan gradasi warna dari kiri ke kanan.
    pub fn round2(&self, r: &RECT, radius: i32, argb: u32, argb2: u32) {
        self.shape(r, Ink::Across(argb, argb2), |p| add_round(p, r, radius));
    }

    /// Kotak bersudut bulat dengan gradasi dari atas ke bawah.
    pub fn round_down(&self, r: &RECT, radius: i32, argb: u32, argb2: u32) {
        self.shape(r, Ink::Down(argb, argb2), |p| add_round(p, r, radius));
    }

    /// Bingkai bersudut bulat setebal `t`, digambar di dalam `r`.
    pub fn ring(&self, r: &RECT, radius: i32, t: i32, argb: u32) {
        self.ring_ink(r, radius, t, Ink::Flat(argb));
    }

    fn ring_ink(&self, r: &RECT, radius: i32, t: i32, ink: Ink) {
        let inner = RECT { left: r.left + t, top: r.top + t, right: r.right - t, bottom: r.bottom - t };
        self.shape(r, ink, |p| {
            add_round(p, r, radius);
            add_round(p, &inner, radius - t);
        });
    }

    /// Lembar kaca: bayangan di luar tepinya, isi tembus pandang, lalu garis cahaya yang memudar ke bawah.
    pub fn glass(&self, r: &RECT, radius: i32, g: &Glass) {
        if g.shade >> 24 > 0 {
            // Hanya di luar `r`, supaya bayangan tidak menggelapkan kaca yang tembus pandang.
            // Rapat di dekat tepi dan merenggang ke luar, jadi memudar tanpa undakan.
            let (reach, n) = (g.lift.max(1) as f32 * 4.5, if g.lift > 3 { 16 } else { 6 });
            let shade = if n > 8 { (g.shade >> 25) << 24 | g.shade & 0xff_ffff } else { g.shade };
            for i in 1..=n {
                let d = (reach * (i as f32 / n as f32).powf(1.7)).round().max(1.0) as i32;
                let o = RECT { left: r.left - d, top: r.top - d / 3, right: r.right + d, bottom: r.bottom + d + d / 3 };
                self.shape(&o, Ink::Flat(shade), |p| {
                    add_round(p, &o, radius + d);
                    add_round(p, r, radius);
                });
            }
        }
        self.round_down(r, radius, g.top, g.bottom);
        self.ring_ink(r, radius, 1, Ink::Down(g.rim, g.rim2));
    }

    /// Cahaya bulat di (x, y) yang hanya terlihat di dalam kotak bersudut bulat.
    pub fn spot(&self, r: &RECT, radius: i32, x: i32, y: i32, reach: i32, argb: u32) {
        self.shape(r, Ink::Spot(x, y, reach, argb), |p| add_round(p, r, radius));
    }

    /// Cahaya yang sama, tetapi hanya di garis tepinya: kaca berkilau di dekat kursor.
    pub fn rim_spot(&self, r: &RECT, radius: i32, t: i32, x: i32, y: i32, reach: i32, argb: u32) {
        self.ring_ink(r, radius, t, Ink::Spot(x, y, reach, argb));
    }

    /// Isi kotak bersudut bulat dengan gambar yang sudah diburamkan. (x, y) = letak pojok gambar itu di kanvas.
    pub fn frost(&self, r: &RECT, radius: i32, f: &Frost, x: i32, y: i32) {
        self.shape(r, Ink::Frost(f, x, y), |p| add_round(p, r, radius));
    }

    fn shape(&self, r: &RECT, ink: Ink, build: impl FnOnce(*mut GpPath)) {
        if r.right <= r.left || r.bottom <= r.top {
            return;
        }
        unsafe {
            let brush = ink.brush(r);
            let mut path = null_mut();
            GdipCreatePath(FillModeAlternate, &mut path);
            build(path);
            GdipFillPath(self.g, brush, path);
            GdipDeletePath(path);
            GdipDeleteBrush(brush);
        }
    }

    /// Angka besar sebagai bentuk, supaya bisa diberi gradasi dan garis cahaya. Mengembalikan tepi kanannya.
    pub fn glyphs(&self, s: &str, x: i32, y: i32, px: i32, top: u32, bottom: u32) -> i32 {
        let t: Vec<u16> = s.encode_utf16().collect();
        unsafe {
            let mut fam: *mut GpFontFamily = null_mut();
            for name in [w!("Segoe UI Semibold"), w!("Segoe UI")] {
                if fam.is_null() {
                    GdipCreateFontFamilyFromName(name, null_mut(), &mut fam);
                }
            }
            if fam.is_null() {
                return x;
            }
            let mut path = null_mut();
            GdipCreatePath(FillModeWinding, &mut path);
            let at = RectF { X: x as f32, Y: y as f32, Width: 0.0, Height: 0.0 };
            GdipAddPathString(path, windows::core::PCWSTR(t.as_ptr()), t.len() as i32, fam, 0, px as f32, &at, null_mut());
            let mut b = RectF::default();
            GdipGetPathWorldBounds(path, &mut b, null_mut(), null_mut());
            let r = rect(b.X as i32, b.Y as i32, b.Width as i32 + 1, b.Height as i32 + 1);
            let brush = Ink::Down(top, bottom).brush(&r);
            GdipFillPath(self.g, brush, path);
            GdipDeleteBrush(brush);
            GdipDeletePath(path);
            GdipDeleteFontFamily(fam);
            r.right
        }
    }

    /// Busur setebal `t` di dalam `r`; sudut dalam derajat, 0 = kanan.
    pub fn arc(&self, r: &RECT, t: i32, argb: u32, start: f32, sweep: f32) {
        let i = t / 2;
        unsafe {
            let mut pen = null_mut();
            GdipCreatePen1(argb, t.max(1) as f32, UnitPixel, &mut pen);
            if sweep < 360.0 {
                GdipSetPenStartCap(pen, LineCapRound);
                GdipSetPenEndCap(pen, LineCapRound);
            }
            GdipDrawArcI(self.g, pen, r.left + i, r.top + i, r.right - r.left - t, r.bottom - r.top - t, start, sweep);
            GdipDeletePen(pen);
        }
    }

    /// Logo Lavaro: gunung api yang lavanya membelok seperti huruf L, digambar sebagai vektor.
    /// Bentuknya sama dengan `assets/make-icon.ps1`.
    pub fn logo(&self, x: i32, y: i32, size: i32) {
        const GUNUNG: [f32; 38] = [
            4., 92., 17., 84., 24., 68., 30., 51., 40., 57., 60., 57., 70., 51., 76., 68., 83., 84.,
            96., 92., 98., 94., 96., 96., 93., 96., 65., 96., 35., 96., 7., 96., 4., 96., 2., 94.,
            4., 92.,
        ];
        const LAVA: [f32; 74] = [
            35., 54., 27., 44., 27., 33., 35., 21., 37., 29., 40., 33., 44., 34., 43., 22., 47., 11.,
            58., 3., 56., 14., 60., 20., 63., 27., 65., 31., 65., 34., 64., 37., 68., 35., 70., 31.,
            70., 26., 76., 37., 74., 47., 65., 54., 59., 59., 57., 62., 58., 68., 59., 76., 69., 79.,
            82., 83., 90., 86., 88., 91., 80., 91., 60., 92., 44., 90., 42., 75., 41., 66., 42., 60.,
            35., 54.,
        ];
        let k = size as f32 / 100.0;
        let parts: [(&[f32], f32, f32, u32, u32); 2] =
            [(&GUNUNG, 50.0, 97.0, 0xfff0_384f, 0xff8e_1463), (&LAVA, 2.0, 92.0, 0xffff_e05a, 0xffff_5a2b)];
        for (pts, top, bottom, a, b) in parts {
            let p: Vec<PointF> = pts.chunks(2).map(|c| PointF { X: x as f32 + c[0] * k, Y: y as f32 + c[1] * k }).collect();
            let (p1, p2) = (PointF { X: 0.0, Y: y as f32 + top * k - 1.0 }, PointF { X: 0.0, Y: y as f32 + bottom * k + 1.0 });
            unsafe {
                let (mut path, mut brush) = (null_mut(), null_mut());
                GdipCreatePath(FillModeAlternate, &mut path);
                GdipAddPathBeziers(path, p.as_ptr(), p.len() as i32);
                GdipClosePathFigure(path);
                GdipCreateLineBrush(&p1, &p2, a, b, WrapModeTileFlipXY, &mut brush);
                GdipFillPath(self.g, brush as _, path);
                GdipDeleteBrush(brush as _);
                GdipDeletePath(path);
            }
        }
    }

    pub fn image(&self, img: &Image, r: &RECT) {
        unsafe {
            GdipDrawImageRectI(self.g, img.0 as _, r.left, r.top, r.right - r.left, r.bottom - r.top);
        }
    }

    /// Gambar yang dipotong menjadi bersudut bulat.
    pub fn image_round(&self, img: &Image, r: &RECT, radius: i32) {
        unsafe {
            let mut p = null_mut();
            GdipCreatePath(FillModeAlternate, &mut p);
            add_round(p, r, radius);
            GdipSetClipPath(self.g, p, CombineModeReplace);
            self.image(img, r);
            GdipResetClip(self.g);
            GdipDeletePath(p);
        }
    }

    /// Gambar memenuhi area tanpa mengubah rasio (seperti "cover").
    pub fn cover(&self, img: &Image, w: i32, h: i32) {
        let (iw, ih) = img.size();
        let k = (w as f64 / iw as f64).max(h as f64 / ih as f64);
        let (dw, dh) = ((iw as f64 * k).ceil() as i32, (ih as f64 * k).ceil() as i32);
        self.image(img, &rect((w - dw) / 2, (h - dh) / 2, dw, dh));
    }

    pub fn text(&self, s: &str, r: &RECT, font: &Font, rgb: u32, align: DRAW_TEXT_FORMAT) {
        let mut buf: Vec<u16> = s.encode_utf16().take(400).collect();
        if buf.is_empty() {
            return;
        }
        let mut r = *r;
        unsafe {
            SelectObject(self.dc, font.0.into());
            SetBkMode(self.dc, TRANSPARENT);
            SetTextColor(self.dc, cr(rgb));
            DrawTextW(self.dc, &mut buf, &mut r, align | reading(s) | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS);
        }
    }

    /// Teks beberapa baris.
    pub fn para(&self, s: &str, r: &RECT, font: &Font, rgb: u32) {
        let mut buf: Vec<u16> = s.encode_utf16().take(1000).collect();
        let mut r = *r;
        unsafe {
            SelectObject(self.dc, font.0.into());
            SetBkMode(self.dc, TRANSPARENT);
            SetTextColor(self.dc, cr(rgb));
            // Paragraf Arab rata kanan, karena barisnya dimulai dari sana.
            let side = if reading(s) == DT_LEFT { DT_LEFT } else { DT_RIGHT | DT_RTLREADING };
            DrawTextW(self.dc, &mut buf, &mut r, side | DT_WORDBREAK | DT_NOPREFIX);
        }
    }

    pub fn para_height(&self, s: &str, w: i32, font: &Font) -> i32 {
        let mut buf: Vec<u16> = s.encode_utf16().take(1000).collect();
        let mut r = rect(0, 0, w, 0);
        unsafe {
            SelectObject(self.dc, font.0.into());
            DrawTextW(self.dc, &mut buf, &mut r, DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX);
        }
        r.bottom
    }

    pub fn text_width(&self, s: &str, font: &Font) -> i32 {
        let mut buf: Vec<u16> = s.encode_utf16().take(200).collect();
        if buf.is_empty() {
            return 0;
        }
        let mut r = RECT::default();
        unsafe {
            SelectObject(self.dc, font.0.into());
            DrawTextW(self.dc, &mut buf, &mut r, DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX);
        }
        r.right
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe { GdipDeleteGraphics(self.g) };
    }
}
