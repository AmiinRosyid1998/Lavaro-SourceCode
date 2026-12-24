//! Installer dan uninstaller Lavaro. Satu exe, tampilannya digambar sendiri: satu panel kaca buram di atas lukisan gunung.
//! Lava di latar mengikuti kemajuan: menyala saat memasang, padam saat mencopot.
#![windows_subsystem = "windows"]
#![allow(dead_code)]

#[path = "../../src/gfx.rs"]
mod gfx;
#[path = "../../src/lang.rs"]
mod lang;
#[path = "../../src/scene.rs"]
mod scene;
mod work;

use gfx::*;
use lang::tr;
use std::cell::RefCell;
use std::cmp::Ordering::{Equal, Greater, Less};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};
use std::time::Instant;
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const W: i32 = 820;
const H: i32 = 540;
/// Aksen tema Magma di mode gelap, dan teks pekat di atasnya.
const LAVA: u32 = 0xf7865e;
const INK: u32 = 0x1c0d08;
const WHITE: u32 = 0xf7f6f4;
const SOFT: u32 = 0xe2e0e4;
/// Panel kaca di kiri; gunungnya tetap terlihat di kanan.
const PANEL: (i32, i32, i32, i32) = (28, 28, 440, 484);
const LEVELS: usize = 9;

#[derive(Clone, Copy, PartialEq)]
enum Hit { Close, Lang(usize), Opt(usize), Go, Cancel, Open }

#[derive(Clone, Copy, PartialEq)]
enum Mode { Install, Update, Remove }

#[derive(PartialEq)]
enum Page { Ready, Working, Done, Failed(String) }

enum Note { Step(f32), End(Result<PathBuf, String>), Sky(usize, Vec<u32>) }

struct Setup {
    hwnd: HWND,
    dpi: i32,
    mode: Mode,
    page: Page,
    target: Option<PathBuf>,
    lang: usize,
    opts: [bool; 2],
    born: Instant,
    since: Instant,
    /// Kemajuan nyata, dan nilai yang sedang ditampilkan (mengejar dengan halus).
    goal: f32,
    shown: f32,
    end: Option<Result<PathBuf, String>>,
    exe: Option<PathBuf>,
    /// Versi yang sudah terpasang, dan perbandingannya dengan versi di installer ini.
    old: Option<(String, std::cmp::Ordering)>,
    rx: Receiver<Note>,
    tx: std::sync::mpsc::Sender<Note>,
    sky: Vec<Option<(Surface, Option<Frost>)>>,
    hits: Vec<(RECT, Hit)>,
    hover: Option<Hit>,
    glow: f32,
    mouse: (i32, i32),
    /// Klik terakhir, untuk riaknya.
    ripple: Option<(i32, i32, Instant, Hit)>,
    /// Sakelar dan lempeng bahasa yang sedang bergerak ke tempatnya.
    tog: [f32; 2],
    slab: Option<(f32, f32)>,
    slab_to: (i32, i32),
    calm: bool,
    dirty: bool,
    big: Font,
    head: Font,
    bold: Font,
    ui: Font,
    icon: Font,
}

thread_local!(static S: RefCell<Option<Setup>> = const { RefCell::new(None) });

fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}
/// Lama riak kaca, dalam detik.
const RIPPLE: f32 = 0.45;

/// Animasi dimatikan di pengaturan Windows.
fn calm() -> bool {
    let mut on = windows::core::BOOL(1);
    let r = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut on as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
    r.is_ok() && !on.as_bool()
}
fn mix(a: u32, b: u32, t: f32) -> u32 {
    let f = |s: u32| ((a >> s & 255) as f32 + ((b >> s & 255) as f32 - (a >> s & 255) as f32) * t) as u32;
    f(16) << 16 | f(8) << 8 | f(0)
}
fn grow(r: &RECT, d: i32) -> RECT {
    RECT { left: r.left - d, top: r.top - d, right: r.right + d, bottom: r.bottom + d }
}

impl Setup {
    fn s(&self, v: i32) -> i32 {
        v * self.dpi / 96
    }

    fn start(&mut self) {
        self.page = Page::Working;
        self.since = Instant::now();
        (self.goal, self.shown) = (0.0, 0.0);
        let (tx, mode, o, lang, target) = (self.tx.clone(), self.mode, self.opts, self.lang, self.target.clone());
        std::thread::spawn(move || {
            let step = |v: f32| {
                let _ = tx.send(Note::Step(v));
            };
            let r = match (mode, target) {
                (Mode::Update, Some(exe)) => work::update(&exe, step),
                (Mode::Remove, _) => work::uninstall(o[0], step),
                _ => work::install(o[0], o[1], lang, step),
            };
            let _ = tx.send(Note::End(r));
        });
    }

    fn open_app(&mut self) {
        if let Some(e) = &self.exe {
            let _ = std::process::Command::new(e).spawn();
        }
        self.quit();
    }

    fn quit(&self) {
        let _ = unsafe { PostMessageW(Some(self.hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };
    }

    /// Satu langkah: terima kabar dari pekerja, geser angka yang tampil.
    fn tick(&mut self) {
        while let Ok(n) = self.rx.try_recv() {
            match n {
                Note::Step(v) => self.goal = v,
                Note::End(r) => self.end = Some(r),
                Note::Sky(i, px) => {
                    let dc = unsafe { GetDC(Some(self.hwnd)) };
                    let sf = Surface::from_pixels(dc, &px, self.s(W), self.s(H));
                    let f = Frost::grab(sf.dc, 0, 0, sf.w, sf.h, 6, self.s(4).max(3) as usize, Some(Tune(1.9, 0.42, 6.0)));
                    self.sky[i] = Some((sf, f));
                    self.dirty = true;
                    unsafe { ReleaseDC(Some(self.hwnd), dc) };
                }
            }
        }
        if self.page == Page::Working {
            self.shown = (self.shown + 0.022).min(self.goal);
            let failed = matches!(self.end, Some(Err(_)));
            if failed || self.shown >= 1.0 && self.end.is_some() {
                match self.end.take() {
                    Some(Ok(p)) => {
                        self.exe = Some(p);
                        self.page = Page::Done;
                        if self.mode == Mode::Update {
                            self.open_app();
                        }
                    }
                    Some(Err(e)) => self.page = Page::Failed(e),
                    None => {}
                }
                self.since = Instant::now();
            }
        }
        let glow = if self.hover.is_some() { if self.calm { 1.0 } else { (self.glow + 0.14).min(1.0) } } else { 0.0 };
        self.ripple = self.ripple.filter(|r| r.2.elapsed().as_secs_f32() < RIPPLE);
        let mut moving = glow != self.glow || self.ripple.is_some() || self.page == Page::Working;
        self.glow = glow;
        for i in 0..2 {
            let to = self.opts[i] as u8 as f32;
            if self.tog[i] != to {
                self.tog[i] += (to - self.tog[i]) * 0.24;
                if self.calm || (to - self.tog[i]).abs() < 0.03 {
                    self.tog[i] = to;
                }
                moving = true;
            }
        }
        if let Some((x, w)) = &mut self.slab {
            let to = (self.slab_to.0 as f32, self.slab_to.1 as f32);
            if (*x, *w) != to {
                (*x, *w) = (*x + (to.0 - *x) * 0.26, *w + (to.1 - *w) * 0.26);
                if self.calm || (to.0 - *x).abs() + (to.1 - *w).abs() < 0.8 {
                    (*x, *w) = to;
                }
                moving = true;
            }
        }
        // Yang diam tidak digambar ulang.
        if moving || std::mem::take(&mut self.dirty) || self.born.elapsed().as_secs_f32() < 1.0 || self.since.elapsed().as_secs_f32() < 0.6 {
            let _ = unsafe { InvalidateRect(Some(self.hwnd), None, false) };
        }
    }

    fn click(&mut self, h: Hit) {
        match h {
            Hit::Close | Hit::Cancel if self.page != Page::Working => self.quit(),
            Hit::Open => self.open_app(),
            Hit::Lang(i) => {
                self.lang = i;
                lang::set(i);
            }
            Hit::Opt(i) => self.opts[i] = !self.opts[i],
            Hit::Go => match (&self.page, self.mode) {
                (Page::Ready | Page::Failed(_), _) => self.start(),
                (Page::Done, Mode::Remove) => self.quit(),
                (Page::Done, _) => self.open_app(),
                _ => {}
            },
            _ => {}
        }
    }

    /// Cahaya di dekat kursor dan riak dari tempat yang diklik.
    fn lit(&self, c: &Canvas, r: &RECT, rad: i32, h: Hit) {
        let s = |v: i32| self.s(v);
        if self.hover == Some(h) && self.glow > 0.0 {
            let (x, y) = if self.calm { ((r.left + r.right) / 2, r.top) } else { self.mouse };
            c.spot(r, rad, x, y, s(110), ((self.glow * 60.0) as u32) << 24 | 0xffffff);
            c.rim_spot(r, rad, s(1).max(1), x, y, s(130), ((self.glow * 220.0) as u32) << 24 | 0xffffff);
        }
        if let Some((x, y, at, _)) = self.ripple.filter(|p| p.3 == h) {
            let p = at.elapsed().as_secs_f32() / RIPPLE;
            let d = ((r.right - r.left) as f32 * (0.15 + 0.95 * ease(p))) as i32;
            c.spot(r, rad, x, y, d.max(1), (((1.0 - p).max(0.0) * 90.0) as u32) << 24 | 0xffffff);
        }
    }

    fn pill(&mut self, c: &Canvas, r: RECT, text: &str, hit: Hit, main: bool) {
        let rad = (r.bottom - r.top) / 2;
        let lift = self.s(1);
        c.glass(&r, rad, &if main {
            Glass { top: 0xff00_0000 | mix(LAVA, 0xffffff, 0.16), bottom: 0xff00_0000 | LAVA, rim: 0x90ff_ffff, rim2: 0x18ff_ffff, shade: 0x1200_0000, lift }
        } else {
            Glass { top: 0x30ff_ffff, bottom: 0x18ff_ffff, rim: 0x78ff_ffff, rim2: 0x1cff_ffff, shade: 0x0a00_0000, lift }
        });
        self.lit(c, &r, rad, hit);
        c.text(text, &r, &self.bold, if main { INK } else { WHITE }, CENTER);
        self.hits.push((r, hit));
    }

    /// Satu baris pilihan dengan sakelar kaca di kanannya.
    fn check(&mut self, c: &Canvas, r: RECT, text: &str, i: usize) {
        let s = |v: i32| v * self.dpi / 96;
        self.lit(c, &r, s(14), Hit::Opt(i));
        let v = self.tog[i];
        let b = rect(r.right - s(56), (r.top + r.bottom - s(26)) / 2, s(46), s(26));
        c.round_down(&b, s(13), 0x4c00_0000, 0x2e00_0000);
        c.ring(&b, s(13), 1, 0x30ff_ffff);
        if v > 0.0 {
            c.round(&b, s(13), ((v * 255.0) as u32) << 24 | LAVA);
        }
        let stretch = (s(12) as f32 * 4.0 * v * (1.0 - v)) as i32;
        let x = b.left + s(3) + (s(20) as f32 * v) as i32 - (stretch as f32 * v) as i32;
        c.round(&rect(x, b.top + s(3), s(20) + stretch, s(20)), s(10), 0xffff_ffff);
        c.para(text, &RECT { left: r.left + s(12), top: r.top + (r.bottom - r.top - c.para_height(text, r.right - r.left - s(88), &self.ui)) / 2, right: b.left - s(20), bottom: r.bottom }, &self.ui, WHITE);
        self.hits.push((r, Hit::Opt(i)));
    }

    fn paint(&mut self, dc: HDC) {
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let (w, h) = (s(W), s(H));
        let buf = Surface::frame(dc, w, h);
        let c = Canvas::new(buf.dc);
        let all = rect(0, 0, w, h);
        c.fill(&all, 0x14161b);
        self.hits.clear();
        let t = if self.calm { 9.0 } else { self.born.elapsed().as_secs_f32() };

        // latar: gunung dengan tinggi lava sesuai kemajuan
        let heat = match (self.mode, &self.page) {
            (Mode::Remove, Page::Ready | Page::Failed(_)) => 0.7,
            (Mode::Remove, Page::Working) => 0.7 * (1.0 - self.shown),
            (Mode::Remove, Page::Done) => 0.0,
            (_, Page::Ready | Page::Failed(_)) => 0.15,
            (_, Page::Working) => 0.15 + 0.85 * self.shown,
            (_, Page::Done) => 1.0,
        };
        let want = (heat * (LEVELS - 1) as f32).round() as usize;
        let near = (0..LEVELS).filter(|i| self.sky[*i].is_some()).min_by_key(|i| i.abs_diff(want));
        let sky = near.and_then(|i| self.sky[i].as_ref());
        if let Some((sf, _)) = sky {
            sf.copy_to(buf.dc, 0, 0);
        }
        let dusk = (1.0 - ease(t / 0.7)) * 200.0;
        if dusk > 1.0 {
            c.shade(&all, (dusk as u32) << 24 | 0x14161b);
        }

        // panel kaca, naik sedikit saat jendela dibuka
        let dy = (s(20) as f32 * (1.0 - ease(t / 0.5))) as i32;
        let p = rect(s(PANEL.0), s(PANEL.1) + dy, s(PANEL.2), s(PANEL.3));
        match sky.and_then(|x| x.1.as_ref()) {
            Some(f) => c.frost(&p, s(26), f, 0, 0),
            None => c.round(&p, s(26), 0xc010_1114),
        }
        c.round(&p, s(26), 0x5812_1316);
        c.glass(&p, s(26), &Glass { top: 0x1bff_ffff, bottom: 0x0dff_ffff, rim: 0x4aff_ffff, rim2: 0x12ff_ffff, shade: 0x0900_0000, lift: s(6) });
        let (x, pw) = (p.left + s(32), p.right - p.left - s(64));
        c.logo(x - s(4), p.top + s(28), s(60));
        c.text(env!("CARGO_PKG_VERSION"), &rect(x, p.top + s(28), pw, s(24)), &self.ui, SOFT, RIGHT);

        // tulisan
        let gone = self.mode == Mode::Remove;
        let percent = || format!("{:.0}%", self.shown * 100.0);
        let (title, sub): (&str, String) = match (&self.page, self.mode) {
            (Page::Ready, Mode::Remove) => (tr("Copot Lavaro"), tr("Aplikasi dan pintasannya akan dihapus dari komputer ini").into()),
            (Page::Ready, _) => match &self.old {
                None => (tr("Pasang Lavaro"), tr("Browser ringan yang ditulis dengan Rust").into()),
                Some((v, o)) => {
                    let new = env!("CARGO_PKG_VERSION");
                    let v: &str = if v.is_empty() { "?" } else { v };
                    match o {
                        Less => (tr("Perbarui Lavaro"), lang::trf("Versi {} terpasang, versi {} siap dipasang", &[&v, &new])),
                        Equal => (tr("Lavaro sudah terpasang"), lang::trf("Versi {}, sama dengan installer ini", &[&v])),
                        Greater => (tr("Lavaro sudah terpasang"), lang::trf("Versi {} lebih baru dari installer ini ({})", &[&v, &new])),
                    }
                }
            },
            (Page::Working, Mode::Remove) => (tr("Memadamkan api…"), percent()),
            (Page::Working, Mode::Update) => (tr("Memperbarui Lavaro…"), percent()),
            (Page::Working, _) if self.old.is_some() => (tr("Memperbarui Lavaro…"), percent()),
            (Page::Working, _) => (tr("Menyalakan api…"), percent()),
            (Page::Done, Mode::Remove) => (
                tr("Lavaro sudah dicopot"),
                if self.opts[0] { tr("Terima kasih sudah memakai Lavaro") } else { tr("Data kamu tetap disimpan di komputer ini") }.into(),
            ),
            (Page::Done, _) => (
                tr("Lavaro siap dipakai"),
                if work::has_webview() { tr("Selamat menjelajah") } else { tr("Perlu WebView2 Runtime dari Microsoft untuk membuka situs") }.into(),
            ),
            (Page::Failed(e), _) => (if gone { tr("Pencopotan gagal") } else { tr("Pemasangan gagal") }, tr(e).into()),
        };
        c.text(title, &rect(x, p.top + s(108), pw, s(42)), &self.big, WHITE, LEFT);
        let y = p.top + s(152);
        if self.page == Page::Working {
            // tabung kaca yang terisi lava
            c.text(&sub, &rect(x, y + s(30), pw, s(60)), &self.head, WHITE, LEFT);
            let b = rect(x, y + s(104), pw, s(18));
            c.round_down(&b, s(9), 0x5800_0000, 0x3400_0000);
            c.ring(&b, s(9), 1, 0x38ff_ffff);
            let fill = ((pw - s(6)) as f32 * self.shown) as i32;
            if fill >= s(12) {
                let f = rect(b.left + s(3), b.top + s(3), fill, s(12));
                c.round_down(&f, s(6), 0xff00_0000 | mix(LAVA, 0xffffff, 0.35), 0xff00_0000 | LAVA);
                c.spot(&f, s(6), f.right - s(4), f.top + s(4), s(46), 0xa0ff_ffff);
            }
        } else {
            c.para(&sub, &rect(x, y, pw, s(60)), &self.ui, SOFT);
        }

        // pilihan dan tombol
        let half = (pw - s(12)) / 2;
        let by = p.bottom - s(if self.page == Page::Ready { 132 } else { 78 });
        let (one, a, b) = (rect(x, by, pw, s(46)), rect(x, by, half, s(46)), rect(x + half + s(12), by, half, s(46)));
        let row = |i: i32| rect(x - s(12), y + s(58) + i * s(50), pw + s(24), s(48));
        match (&self.page, self.mode) {
            (Page::Ready, Mode::Remove) => {
                self.check(&c, row(0), tr("Hapus juga bookmark, riwayat, dan pengaturan"), 0);
                self.pill(&c, a, tr("Copot"), Hit::Go, true);
                self.pill(&c, b, tr("Tidak jadi"), Hit::Cancel, false);
            }
            // Sudah terpasang: perbarui bila lebih lama, selain itu cukup dibuka.
            (Page::Ready, _) if self.old.is_some() => match self.old {
                Some((_, Greater)) => self.pill(&c, one, tr("Buka Lavaro"), Hit::Open, true),
                Some((_, Less)) => {
                    self.pill(&c, a, tr("Perbarui"), Hit::Go, true);
                    self.pill(&c, b, tr("Buka Lavaro"), Hit::Open, false);
                }
                _ => {
                    self.pill(&c, a, tr("Buka Lavaro"), Hit::Open, true);
                    self.pill(&c, b, tr("Pasang ulang"), Hit::Go, false);
                }
            },
            (Page::Ready, _) => {
                self.check(&c, row(0), tr("Pintasan di desktop"), 0);
                c.shade(&rect(x, row(1).top - s(1), pw, 1), 0x20ff_ffff);
                self.check(&c, row(1), tr("Pintasan di menu Start"), 1);
                self.pill(&c, one, tr("Pasang sekarang"), Hit::Go, true);
            }
            (Page::Done, Mode::Remove) => self.pill(&c, one, tr("Tutup"), Hit::Go, true),
            (Page::Done, _) => self.pill(&c, one, tr("Buka Lavaro"), Hit::Go, true),
            (Page::Failed(_), _) => self.pill(&c, one, tr("Coba lagi"), Hit::Go, true),
            _ => {}
        }

        // pilihan bahasa: satu jalur kaca dengan lempeng yang meluncur
        if self.page == Page::Ready {
            let r = rect(x, p.bottom - s(62), pw, s(34));
            c.round_down(&r, s(17), 0x4c00_0000, 0x2e00_0000);
            c.ring(&r, s(17), 1, 0x22ff_ffff);
            let widths: Vec<i32> = lang::LANGS.iter().map(|(n, _)| c.text_width(n, &self.ui)).collect();
            let pad = (pw - s(6) - widths.iter().sum::<i32>()) / widths.len() as i32;
            let mut lx = r.left + s(3);
            let spots: Vec<RECT> = widths.iter().map(|lw| {
                let b = rect(lx, r.top + s(3), lw + pad, s(28));
                lx = b.right;
                b
            }).collect();
            let on = &spots[self.lang.min(spots.len() - 1)];
            self.slab_to = (on.left, on.right - on.left);
            let (sx, sw) = *self.slab.get_or_insert((on.left as f32, (on.right - on.left) as f32));
            c.glass(&rect(sx as i32, r.top + s(3), sw as i32, s(28)), s(14), &Glass { top: 0x38ff_ffff, bottom: 0x20ff_ffff, rim: 0x78ff_ffff, rim2: 0x1cff_ffff, shade: 0x0a00_0000, lift: s(1) });
            for (i, b) in spots.into_iter().enumerate() {
                self.lit(&c, &b, s(14), Hit::Lang(i));
                c.text(lang::LANGS[i].0, &b, &self.ui, if self.lang == i { WHITE } else { SOFT }, CENTER);
                self.hits.push((b, Hit::Lang(i)));
            }
        }
        if self.page != Page::Working {
            let r = rect(w - s(50), s(16), s(34), s(34));
            let g = if self.hover == Some(Hit::Close) { self.glow } else { 0.0 };
            c.round(&r, s(17), 0x9012_1316);
            c.round(&r, s(17), ((g * 255.0) as u32) << 24 | 0xd6303c);
            c.ring(&r, s(17), 1, 0x40ff_ffff);
            c.text("\u{E8BB}", &r, &self.icon, WHITE, CENTER);
            self.hits.push((r, Hit::Close));
        }
        drop(c);
        buf.copy_to(dc, 0, 0);
    }

    fn at(&self, x: i32, y: i32) -> Option<Hit> {
        self.hits.iter().rev().find(|(r, _)| hit(r, x, y)).map(|(_, h)| *h)
    }
}

fn with(f: impl FnOnce(&mut Setup)) {
    S.with(|s| {
        if let Ok(mut s) = s.try_borrow_mut() {
            if let Some(s) = s.as_mut() {
                f(s);
            }
        }
    });
}

extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let (x, y) = (lp.0 as i16 as i32, (lp.0 >> 16) as i16 as i32);
    unsafe {
        match msg {
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(hwnd, &mut ps);
                with(|s| s.paint(dc));
                let _ = EndPaint(hwnd, &ps);
            }
            WM_ERASEBKGND => return LRESULT(1),
            WM_TIMER => with(|s| s.tick()),
            WM_MOUSEMOVE => with(|s| {
                let h = s.at(x, y);
                if h != s.hover {
                    (s.hover, s.glow) = (h, 0.0);
                    s.dirty = true;
                }
                s.dirty |= h.is_some();
                s.mouse = (x, y);
                let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 };
                let _ = TrackMouseEvent(&mut t);
            }),
            WM_MOUSELEAVE => with(|s| (s.hover, s.dirty) = (None, true)),
            WM_LBUTTONDOWN => {
                // Area kosong menggeser jendela.
                let mut empty = false;
                with(|s| {
                    let h = s.at(x, y);
                    empty = h.is_none();
                    s.ripple = h.filter(|_| !s.calm).map(|h| (x, y, Instant::now(), h));
                });
                if empty {
                    let _ = ReleaseCapture();
                    SendMessageW(hwnd, WM_NCLBUTTONDOWN, Some(WPARAM(HTCAPTION as usize)), Some(LPARAM(0)));
                }
            }
            WM_LBUTTONUP => with(|s| {
                if let Some(h) = s.at(x, y) {
                    s.click(h);
                }
                s.dirty = true;
            }),
            WM_KEYDOWN => with(|s| match VIRTUAL_KEY(wp.0 as u16) {
                VK_RETURN if s.mode != Mode::Remove || s.page == Page::Done => {
                    let open = s.page == Page::Ready && matches!(s.old, Some((_, Equal | Greater)));
                    s.click(if open { Hit::Open } else { Hit::Go });
                }
                VK_ESCAPE => s.click(Hit::Cancel),
                _ => {}
            }),
            WM_CLOSE => {
                // Pekerjaan yang sedang berjalan tidak dipotong di tengah.
                let mut busy = false;
                with(|s| busy = s.page == Page::Working);
                if !busy {
                    let _ = DestroyWindow(hwnd);
                }
            }
            WM_DESTROY => PostQuitMessage(0),
            _ => return DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
    LRESULT(0)
}

/// Tanpa jendela, untuk WinGet dan skrip. 0 berhasil, 1 gagal, 2 Lavaro sedang terbuka, 3 yang terpasang lebih baru.
fn run_silent(mode: Mode, target: Option<PathBuf>) -> i32 {
    let done = match mode {
        Mode::Remove => work::uninstall(false, |_| ()),
        Mode::Update => work::update(&target.unwrap_or_default(), |_| ()),
        Mode::Install => {
            let old = work::installed();
            if old.as_ref().is_some_and(|(_, v)| work::order(v) > work::order(env!("CARGO_PKG_VERSION"))) {
                return 3;
            }
            // Seperti di jendela: pemasangan ulang tidak membuat pintasan yang mungkin sengaja dihapus.
            work::install(old.is_none(), old.is_none(), 0, |_| ())
        }
    };
    match done {
        Ok(_) => 0,
        Err(e) if e == work::BUSY => 2,
        Err(_) => 1,
    }
}

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let has = |n: &str| args.iter().position(|a| a == n);
    let mode = if has("--uninstall").is_some() { Mode::Remove } else if has("--update").is_some() { Mode::Update } else { Mode::Install };
    let silent = args.iter().any(|a| a.eq_ignore_ascii_case("--silent") || a.eq_ignore_ascii_case("/S"));
    if silent {
        std::process::exit(run_silent(mode, has("--update").and_then(|i| args.get(i + 1)).map(PathBuf::from)));
    }
    if mode == Mode::Remove && work::move_to_temp() {
        return;
    }
    let target = has("--update").and_then(|i| args.get(i + 1)).map(PathBuf::from);
    // Uninstaller dan pembaruan memakai bahasa yang dipilih di Lavaro.
    let lang = [target.as_ref().and_then(|t| Some(t.parent()?.join("data"))), Some(work::data())]
        .into_iter()
        .flatten()
        .find_map(|d| std::fs::read_to_string(d.join("pengaturan.json")).ok())
        .and_then(|t| t.split("\"lang\":").nth(1)?.trim_start().chars().next()?.to_digit(10))
        .unwrap_or(0) as usize;
    lang::set(lang);
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        startup();
        let inst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        let class = w!("LavaroSetup");
        RegisterClassW(&WNDCLASSW {
            hInstance: inst,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hIcon: LoadIconW(Some(inst), PCWSTR(1 as _)).unwrap_or_default(),
            lpszClassName: class,
            lpfnWndProc: Some(proc),
            style: CS_DROPSHADOW,
            ..Default::default()
        });
        let dpi = GetDpiForSystem() as i32;
        let (w, h) = (W * dpi / 96, H * dpi / 96);
        let (sw, sh) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        let title = HSTRING::from(tr(if mode == Mode::Remove { "Copot Lavaro" } else { "Pasang Lavaro" }));
        let Ok(hwnd) = CreateWindowExW(
            WS_EX_APPWINDOW, class, &title, WS_POPUP | WS_MINIMIZEBOX | WS_SYSMENU,
            (sw - w) / 2, (sh - h) / 2, w, h, None, None, Some(inst), None,
        ) else { return };
        let round = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &round as *const _ as *const _, 4);
        let (tx, rx) = channel();
        // Latar dilukis di thread lain, mulai dari yang pertama tampil.
        let sky = tx.clone();
        let first = if mode == Mode::Remove { 6 } else { 1 };
        std::thread::spawn(move || {
            let mut order: Vec<usize> = (0..LEVELS).collect();
            order.sort_by_key(|i| i.abs_diff(first));
            for i in order {
                let px = scene::render(0, i as f32 / (LEVELS - 1) as f32, 3, w as usize, h as usize);
                if sky.send(Note::Sky(i, px)).is_err() {
                    return;
                }
            }
        });
        let found = if mode == Mode::Install { work::installed() } else { None };
        let old = found.as_ref().map(|(_, v)| (v.clone(), work::order(v).cmp(&work::order(env!("CARGO_PKG_VERSION")))));
        let exe = found.map(|f| f.0);
        // Pemasangan ulang tidak membuat pintasan baru yang mungkin sengaja sudah dihapus.
        let shortcuts = mode == Mode::Install && old.is_none();
        let f = |px: i32, weight: i32, icon: bool| Font::new(px * dpi / 96, weight, icon);
        S.set(Some(Setup {
            hwnd, dpi, mode, page: Page::Ready, target, lang,
            opts: [shortcuts; 2],
            born: Instant::now(), since: Instant::now(), goal: 0.0, shown: 0.0, end: None, exe, old, rx, tx,
            sky: (0..LEVELS).map(|_| None).collect(), hits: vec![], hover: None, glow: 0.0,
            mouse: (-999, -999), ripple: None, tog: [shortcuts as u8 as f32; 2], slab: None, slab_to: (0, 0), calm: calm(), dirty: true,
            big: f(29, 600, false), head: f(46, 600, false), bold: f(14, 600, false), ui: f(13, 400, false), icon: f(11, 400, true),
        }));
        if mode == Mode::Update {
            with(|s| s.start());
        }
        SetTimer(Some(hwnd), 1, 16, None);
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        S.set(None);
    }
    if mode == Mode::Remove {
        work::forget_self();
    }
}
