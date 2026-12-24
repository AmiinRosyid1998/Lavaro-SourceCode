//! Bahan kaca Lavaro: latar yang diburamkan, cahaya yang mengikuti kursor, dan gerak pegas.
//! Aturannya: tidak ada gerak tanpa sebab dari pengguna, dan semuanya diam bila Windows meminta animasi dikurangi.
use super::ui::*;
use super::*;

/// Kunci benda yang meluncur dari satu tempat ke tempat lain.
pub(super) const TAB_SLAB: u32 = 1;
pub(super) const NAV_SLAB: u32 = 2;
pub(super) const POP_SLAB: u32 = 3;
pub(super) const SHEET: u32 = 4;
pub(super) const SEGMENT: u32 = 100;
pub(super) const DOCK: u32 = 1000;

const RIPPLE: f32 = 0.45;
const ENTER: f32 = 0.24;
const POP_IN: f32 = 0.14;

#[derive(Clone, Copy)]
struct Glide {
    to: [f32; 4],
    at: [f32; 4],
    v: [f32; 4],
}

type BackKey = (usize, bool, bool, bool, i32, i32, i32);

pub struct Fx {
    /// Letak kursor di jendela utama, dan pergeseran kanvas yang sedang digambar.
    pub(super) mouse: (i32, i32),
    pub(super) org: Cell<(i32, i32)>,
    pub(super) pop_mouse: (i32, i32),
    ripple: Option<(i32, i32, Instant, Hit)>,
    glide: RefCell<HashMap<u32, Glide>>,
    /// Ada benda yang baru diberi tujuan baru saat menggambar: timernya harus dinyalakan.
    kick: Cell<bool>,
    back: Option<(BackKey, Surface)>,
    wall: Option<(String, bool, i32, i32, Frost)>,
    pub(super) pop_back: Option<Frost>,
    pop_since: Option<(Instant, POINT)>,
    pub(super) sugg_back: Option<Frost>,
    scene: (u64, String, usize),
    /// Panel beranda (0) dan doknya (1), sudah jadi berikut bayangannya.
    still: [Option<((String, RECT, usize, i32, i32), Surface)>; 2],
    bar: Option<((String, bool, i32, i32, i32), Surface)>,
    pub(super) last: Option<Instant>,
    since: Option<Instant>,
    /// Baris berikutnya adalah yang pertama di lembarnya, jadi tanpa garis pemisah.
    pub(super) first: Cell<bool>,
    /// Pengguna meminta Windows mengurangi animasi.
    pub(super) calm: bool,
    /// Tinggi lembar pengaturan pada gambar terakhir.
    pub(super) sheet_h: Cell<i32>,
}

/// Windows: Pengaturan > Aksesibilitas > Efek visual > Efek animasi.
fn calm() -> bool {
    let mut on = windows::core::BOOL(1);
    let r = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut on as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
    r.is_ok() && !on.as_bool()
}

impl Default for Fx {
    fn default() -> Self {
        Self {
            mouse: (-999, -999),
            org: Cell::new((0, 0)),
            pop_mouse: (-999, -999),
            ripple: None,
            glide: Default::default(),
            kick: Cell::new(false),
            back: None,
            wall: None,
            pop_back: None,
            pop_since: None,
            sugg_back: None,
            scene: (0, String::new(), 99),
            still: [None, None],
            bar: None,
            last: None,
            since: None,
            first: Cell::new(true),
            calm: calm(),
            sheet_h: Cell::new(0),
        }
    }
}

fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// Hitam atau putih, mana yang lebih terbaca di atas `c`.
pub(super) fn ink(c: u32) -> u32 {
    if contrast(0xffffff, c) >= contrast(0x14110f, c) { 0xffffff } else { 0x14110f }
}

pub(super) fn contrast(a: u32, b: u32) -> f32 {
    let l = |c: u32| {
        let f = |s: u32| {
            let v = (c >> s & 255) as f32 / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * f(16) + 0.7152 * f(8) + 0.0722 * f(0)
    };
    let (x, y) = (l(a), l(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// Lembar besar: panel, kartu, dan lembar pengaturan.
pub(super) fn sheet_glass(dark: bool, unit: i32) -> Glass {
    if dark {
        Glass { top: 0x1bff_ffff, bottom: 0x0dff_ffff, rim: 0x4aff_ffff, rim2: 0x12ff_ffff, shade: 0x0900_0000, lift: unit * 3 }
    } else {
        Glass { top: 0xa6ff_ffff, bottom: 0x78ff_ffff, rim: 0xf2ff_ffff, rim2: 0x7aff_ffff, shade: 0x0428_3240, lift: unit * 3 }
    }
}

/// Lempeng yang terangkat: tombol, pilihan yang sedang aktif, tab aktif.
pub(super) fn slab_glass(dark: bool, unit: i32) -> Glass {
    if dark {
        Glass { top: 0x30ff_ffff, bottom: 0x18ff_ffff, rim: 0x78ff_ffff, rim2: 0x1cff_ffff, shade: 0x0a00_0000, lift: unit }
    } else {
        Glass { top: 0xe0ff_ffff, bottom: 0xb4ff_ffff, rim: 0xffff_ffff, rim2: 0xa0ff_ffff, shade: 0x0628_3240, lift: unit }
    }
}

/// Batas terang isi di balik kaca buram, supaya halaman web seputih apa pun tidak menelan teks.
pub(super) fn tune(dark: bool) -> Tune {
    if dark { Tune(1.6, 0.35, 8.0) } else { Tune(1.4, 0.38, 154.0) }
}

/// Kaca di atas wallpaper lebih bening daripada menu, supaya warna di baliknya hidup.
pub(super) fn wall_tune(dark: bool) -> Tune {
    if dark { Tune(1.9, 0.42, 6.0) } else { tune(false) }
}
fn wall_haze(k: &Colors, dark: bool) -> u32 {
    if dark { 0x58 << 24 | k.page } else { haze(k, false) }
}
/// Warna untuk beranda: selalu gelap, dengan teks redup yang lebih terang karena kacanya lebih bening.
pub(super) fn wall_colors(theme: usize) -> Colors {
    Colors { dim: 0xe4e3e6, ..colors(theme, true, false) }
}

/// Lapisan di atas kaca buram.
pub(super) fn haze(k: &Colors, dark: bool) -> u32 {
    (if dark { 0x8c } else { 0x90 }) << 24 | if dark { k.page } else { k.field }
}

fn fade(argb: u32, f: f32) -> u32 {
    (((argb >> 24) as f32 * f.clamp(0.0, 1.0)) as u32) << 24 | argb & 0xff_ffff
}

/// Warna latar di titik (x, y), keduanya 0..1. Satu keluarga warna per tema, bukan pelangi.
pub(super) fn wash(k: &Colors, theme: usize, dark: bool, private: bool, x: f32, y: f32) -> [f32; 3] {
    let t = THEMES[theme.min(THEMES.len() - 1)];
    let (near, deep) = if private { (0x4b3f86, 0x2c2752) } else { (t.3, lerp(t.3, t.1, 0.25)) };
    let blob = |cx: f32, cy: f32, rx: f32, ry: f32| {
        let d = ((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2);
        (1.0 - d).max(0.0).powi(2)
    };
    let (p, q, z) = (blob(0.92, -0.05, 0.85, 0.75), blob(0.05, 0.85, 0.70, 0.80), blob(0.55, 0.45, 0.50, 0.45));
    let mix = |base: [f32; 3], c: u32, a: f32| {
        let f = |s: u32| (c >> s & 255) as f32;
        [base[0] + (f(16) - base[0]) * a, base[1] + (f(8) - base[1]) * a, base[2] + (f(0) - base[2]) * a]
    };
    let base = [(k.page >> 16 & 255) as f32, (k.page >> 8 & 255) as f32, (k.page & 255) as f32];
    if dark {
        mix(mix(mix(base, near, p * 0.52), deep, q * 0.36), near, z * 0.12)
    } else {
        let (n, d) = (lerp(if private { near } else { t.2 }, 0xffffff, if private { 0.62 } else { 0.35 }), lerp(deep, 0xffffff, 0.62));
        mix(mix(mix(base, n, p * 0.50), d, q * 0.42), 0xffffff, z * 0.45)
    }
}

impl App {
    // ---- latar ----

    /// Siapkan latar seukuran jendela. Untuk halaman web cukup setinggi bar atasnya.
    pub(super) fn prepare_back(&mut self, dc: HDC, w: i32, h: i32, rows: i32) {
        let key = (self.set.accent, self.dark, self.black(), self.private, w, h, rows);
        if self.fx.back.as_ref().is_some_and(|b| b.0 == key) {
            return;
        }
        let k = self.col();
        let (theme, dark, private) = (self.set.accent, self.dark, self.private);
        let black = self.black();
        // Dihitung di kisi kasar lalu dihaluskan; sedikit acak di angka terakhir mencegah garis-garis warna.
        const G: i32 = 16;
        let (gw, gh) = ((w / G + 2) as usize, (rows / G + 2) as usize);
        let grid: Vec<[f32; 3]> = (0..gw * gh)
            .map(|i| {
                if black && !private {
                    return [0.0; 3];
                }
                wash(&k, theme, dark, private, ((i % gw) as i32 * G) as f32 / w as f32, ((i / gw) as i32 * G) as f32 / h as f32)
            })
            .collect();
        let mut px = Vec::with_capacity((w * rows) as usize);
        let mut seed = 0x9e37_79b9u32;
        for y in 0..rows {
            let (gy, fy) = ((y / G) as usize, (y % G) as f32 / G as f32);
            for x in 0..w {
                let (gx, fx) = ((x / G) as usize, (x % G) as f32 / G as f32);
                let (a, b, c, d) = (&grid[gy * gw + gx], &grid[gy * gw + gx + 1], &grid[(gy + 1) * gw + gx], &grid[(gy + 1) * gw + gx + 1]);
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                let n = (seed & 255) as f32 / 256.0;
                let v = |q: usize| {
                    let (t, u) = (a[q] + (b[q] - a[q]) * fx, c[q] + (d[q] - c[q]) * fx);
                    (t + (u - t) * fy + n).min(255.0) as u32
                };
                px.push(if black && !private { 0 } else { v(0) << 16 | v(1) << 8 | v(2) });
            }
        }
        self.fx.back = Some((key, Surface::from_pixels(dc, &px, w, rows)));
    }

    /// Latar untuk kanvas halaman yang sedang digambar.
    pub(super) fn back_to(&self, dc: HDC) {
        if let Some((_, b)) = &self.fx.back {
            let (x, y) = self.fx.org.get();
            b.part_to(dc, x, y);
        }
    }

    /// Wallpaper versi buram, dibuat sekali per wallpaper dan ukuran.
    pub(super) fn wall_frost(&mut self, dark: bool) {
        let Some((key, sf)) = &self.wall else { return };
        if self.fx.wall.as_ref().is_some_and(|f| f.0 == *key && f.1 == dark && f.2 == sf.w && f.3 == sf.h) {
            return;
        }
        let small = key == "kecil"; // pratinjau sementara, sudah seperdelapan
        let (k, blur) = if small { (1, 2) } else { (6, self.s(5).max(3) as usize) };
        let f = Frost::grab(sf.dc, 0, 0, sf.w, sf.h, k, blur, Some(wall_tune(dark)));
        self.fx.wall = f.map(|f| (key.clone(), dark, sf.w, sf.h, f));
    }

    /// Lembar kaca buram di atas wallpaper. Wallpaper dimulai dari (0, `top`).
    pub(super) fn frosted(&self, c: &Canvas, r: &RECT, radius: i32, top: i32, dark: bool, k: &Colors) {
        match &self.fx.wall {
            Some((name, _, _, _, f)) if name != "kecil" => c.frost(r, radius, f, 0, top),
            _ => c.round(r, radius, if dark { 0xc010_1114 } else { 0xe0f0_f2f5 }),
        }
        c.round(r, radius, wall_haze(k, dark));
        c.glass(r, radius, &sheet_glass(dark, self.s(2)));
    }

    /// Seperti `frosted`, tetapi hasilnya disimpan: panel yang diam cukup disalin di gambar berikutnya.
    pub(super) fn frosted_once(&mut self, buf: &Surface, c: &Canvas, slot: usize, r: &RECT, radius: i32, k: &Colors) {
        // Selama ukuran jendela berubah, wallpapernya masih versi yang ditarik: jangan disimpan.
        let fits = self.wall.as_ref().is_some_and(|(n, sf)| n != "kecil" && sf.w == self.content.right && sf.h == self.content.bottom);
        let Some(name) = self.fx.wall.as_ref().map(|w| w.0.clone()).filter(|_| fits && self.rise() == 0) else {
            return self.frosted(c, r, radius, 0, true, k);
        };
        let key = (name, *r, self.set.accent, buf.w, buf.h);
        let m = self.s(34);
        let (x, y) = (r.left - m, r.top - m);
        match &self.fx.still[slot] {
            Some((old, sf)) if *old == key => sf.copy_to(buf.dc, x, y),
            _ => {
                self.frosted(c, r, radius, 0, true, k);
                let sf = Surface::new(buf.dc, r.right - r.left + m * 2, r.bottom - r.top + m * 2);
                buf.part_to(sf.dc, x, y);
                self.fx.still[slot] = Some((key, sf));
            }
        }
    }

    /// Isi halaman di balik bar atas, diburamkan. Hanya dihitung ulang bila yang di baliknya berubah.
    pub(super) fn bar_frost(&mut self, buf: &Surface, c: &Canvas, w: i32, h: i32) {
        let t = &self.tabs[self.active];
        let home = !t.shown && t.page == Page::Home;
        // Tanpa gulungan, yang ada di balik bar hanya latar atau wallpaper, jadi hasilnya bisa dipakai lagi.
        let name = if home {
            let real = self.content.right - self.content.left;
            self.wall.as_ref().filter(|x| x.0 != "kecil" && x.1.w == real && x.1.h == self.content.bottom).map(|x| x.0.clone())
        } else {
            self.fx.back.as_ref().filter(|_| t.shown || self.scroll == 0).map(|b| format!("{:?}", b.0))
        };
        let still = name.map(|n| (n, self.dark, w, h, self.content.left));
        if let (Some(key), Some((old, sf))) = (&still, &self.fx.bar) {
            if key == old {
                return sf.copy_to(buf.dc, 0, 0);
            }
        }
        if let Some(f) = Frost::grab(buf.dc, 0, 0, w, h, 6, self.s(3).max(2) as usize, Some(tune(self.dark))) {
            c.frost(&rect(-1, -1, w + 2, h + 2), 0, &f, 0, 0);
        }
        self.fx.bar = still.map(|key| {
            let sf = Surface::new(buf.dc, w, h);
            buf.part_to(sf.dc, 0, 0);
            (key, sf)
        });
    }

    // ---- lembar dan lempeng ----

    pub(super) fn sheet(&self, c: &Canvas, r: &RECT) {
        let limit = self.content.bottom + self.s(60);
        // Lembar yang sangat panjang dipotong di luar layar, supaya gradasinya tetap terasa.
        let r = RECT { bottom: r.bottom.min(limit.max(r.top + 1)), top: r.top.max(-self.s(60)), ..*r };
        c.glass(&r, self.s(22), &sheet_glass(self.dark, self.s(1)));
        self.fx.first.set(true);
    }

    pub(super) fn slab(&self, c: &Canvas, r: &RECT, radius: i32, f: f32) {
        let g = slab_glass(self.dark, self.s(1));
        c.glass(r, radius, &Glass { top: fade(g.top, f), bottom: fade(g.bottom, f), rim: fade(g.rim, f), rim2: fade(g.rim2, f), shade: fade(g.shade, f), lift: g.lift });
    }

    /// Lekukan: wadah pilihan bersegmen dan kotak isian.
    pub(super) fn well(&self, c: &Canvas, r: &RECT, radius: i32) {
        let (a, b, rim) = if self.dark { (0x4c00_0000, 0x2e00_0000, 0x22ff_ffff) } else { (0x1c1b_2430, 0x101b_2430, 0xb0ff_ffff) };
        c.round_down(r, radius, a, b);
        c.ring(r, radius, 1, rim);
    }

    /// Garis pemisah antarbaris di satu lembar; baris pertama tidak memakainya.
    pub(super) fn hairline(&self, c: &Canvas, l: i32, r: i32, y: i32) {
        if !self.fx.first.replace(false) {
            c.shade(&rect(l, y, r - l, 1), if self.dark { 0x16ff_ffff } else { 0x161b_2430 });
        }
    }

    /// Cahaya kaca: titik terang dan tepi berkilau di dekat kursor, lalu riak dari tempat yang diklik.
    pub(super) fn lit(&self, c: &Canvas, r: &RECT, radius: i32, h: Hit) {
        let ((mx, my), (ox, oy)) = (self.fx.mouse, self.fx.org.get());
        let g = self.glow(h);
        if g > 0.0 {
            let (x, y) = if self.hover == Some(h) && !self.fx.calm { (mx - ox, my - oy) } else { ((r.left + r.right) / 2, r.top) };
            self.shine(c, r, radius, x, y, g);
        }
        if let Some((x, y, at, _)) = self.fx.ripple.filter(|p| p.3 == h) {
            let p = at.elapsed().as_secs_f32() / RIPPLE;
            if p < 1.0 {
                let wide = (r.right - r.left).min(self.s(420)) + self.s(30);
                let d = (wide as f32 * (0.15 + 0.95 * ease(p))) as i32;
                let a = ((1.0 - p) * if self.dark { 70.0 } else { 46.0 }) as u32;
                c.spot(r, radius, x - ox, y - oy, d, a << 24 | self.ac());
                c.rim_spot(r, radius, self.s(1).max(1), x - ox, y - oy, d, a << 25 | if self.dark { 0xffffff } else { self.ac() });
            }
        }
    }

    pub(super) fn shine(&self, c: &Canvas, r: &RECT, radius: i32, x: i32, y: i32, g: f32) {
        let reach = ((r.bottom - r.top) * 2).clamp(self.s(48), self.s(190));
        let (body, rim) = if self.dark { (38.0, 190.0) } else { (150.0, 120.0) };
        c.spot(r, radius, x, y, reach, ((g * body) as u32) << 24 | 0xffffff);
        c.rim_spot(r, radius, self.s(1).max(1), x, y, reach, ((g * rim) as u32) << 24 | if self.dark { 0xffffff } else { self.ac() });
    }

    // ---- gerak ----

    /// Tempat benda `key` saat ini, dalam perjalanannya menuju `to`.
    pub(super) fn glide(&self, key: u32, to: [i32; 4]) -> [i32; 4] {
        let to = to.map(|v| v as f32);
        let mut all = self.fx.glide.borrow_mut();
        let g = all.entry(key).or_insert(Glide { to, at: to, v: [0.0; 4] });
        if self.fx.calm {
            *g = Glide { to, at: to, v: [0.0; 4] };
        } else if g.to != to {
            g.to = to;
            self.fx.kick.set(true);
        }
        g.at.map(|v| v.round() as i32)
    }

    /// Lupakan tempat terakhirnya: pemakaian berikutnya langsung di tujuan, tanpa meluncur.
    pub(super) fn settle(&self, key: Option<u32>) {
        let mut all = self.fx.glide.borrow_mut();
        match key {
            Some(k) => drop(all.remove(&k)),
            None => all.clear(),
        }
    }

    pub(super) fn ripple_at(&mut self, x: i32, y: i32, h: Option<Hit>) {
        self.fx.ripple = h.filter(|_| !self.fx.calm).map(|h| (x, y, Instant::now(), h));
    }

    pub(super) fn fx_moving(&self) -> bool {
        self.fx.since.is_some()
            || self.fx.pop_since.is_some()
            || self.fx.ripple.is_some()
            || self.fx.glide.borrow().values().any(|g| g.at != g.to)
    }

    pub(super) fn fx_step(&mut self) {
        let done = |t: Instant, s: f32| t.elapsed().as_secs_f32() >= s;
        self.fx.since = self.fx.since.filter(|t| !done(*t, ENTER));
        self.fx.ripple = self.fx.ripple.filter(|r| !done(r.2, RIPPLE));
        if self.pop.is_some() {
            self.pop_rise();
            let _ = unsafe { InvalidateRect(Some(self.menu), None, false) };
        } else {
            self.fx.pop_since = None;
        }
    }

    pub(super) fn fx_glide(&mut self) {
        for g in self.fx.glide.borrow_mut().values_mut() {
            for i in 0..4 {
                g.v[i] = g.v[i] * 0.55 + (g.to[i] - g.at[i]) * 0.14;
                g.at[i] += g.v[i];
            }
            if (0..4).all(|i| (g.to[i] - g.at[i]).abs() < 0.6 && g.v[i].abs() < 0.6) {
                (g.at, g.v) = (g.to, [0.0; 4]);
            }
        }
    }

    /// Nyalakan timer bila saat menggambar ada yang mendapat tujuan baru.
    pub(super) fn fx_kick(&self) {
        if self.fx.kick.replace(false) {
            post(Ev::Anim);
        }
    }

    /// Catat halaman yang sedang tampil; bila berganti, isinya masuk dengan halus.
    pub(super) fn fx_scene(&mut self) {
        let t = &self.tabs[self.active];
        let now = (t.id, format!("{:?}{}", t.page.info().map(|p| p.2), self.open_dir()), self.section);
        if now != self.fx.scene {
            self.fx.scene = now;
            if !self.fx.calm {
                self.fx.since = Some(Instant::now());
                self.fx.kick.set(true);
            }
        }
    }

    /// 1 bila isi halaman sudah di tempatnya.
    pub(super) fn entered(&self) -> f32 {
        self.fx.since.map_or(1.0, |t| ease(t.elapsed().as_secs_f32() / ENTER))
    }
    /// Jarak yang belum ditempuh isi halaman saat masuk.
    pub(super) fn rise(&self) -> i32 {
        (self.s(18) as f32 * (1.0 - self.entered())) as i32
    }
    /// Selubung latar yang menipis selama halaman masuk.
    pub(super) fn page_veil(&self, dc: HDC, r: &RECT) {
        let t = self.entered();
        if let (Some((_, b)), true) = (&self.fx.back, t < 1.0) {
            let (x, y) = self.fx.org.get();
            b.veil(dc, r, x + r.left, y + r.top, ((1.0 - t) * 255.0) as u8);
        }
    }

    // ---- menu dan dialog ----

    /// Ambil layar di balik jendela kecil sebelum jendelanya tampil, lalu buramkan. Hanya di memori, dibuang saat ditutup.
    pub(super) fn screen_frost(&self, x: i32, y: i32, w: i32, h: i32) -> Option<Frost> {
        unsafe {
            let dc = GetDC(None);
            let f = Frost::grab(dc, x, y, w, h, 6, self.s(4).max(3) as usize, Some(tune(self.dark)));
            ReleaseDC(None, dc);
            f
        }
    }

    pub(super) fn pop_enter(&mut self, p: POINT) {
        self.fx.pop_mouse = (-999, -999);
        self.settle(Some(POP_SLAB));
        self.fx.pop_since = (!self.fx.calm && !self.minimized).then(|| (Instant::now(), p));
        self.pop_rise();
        post(Ev::Anim);
    }

    /// Menu muncul sambil naik sedikit dan menjadi pekat.
    fn pop_rise(&mut self) {
        let (t, at) = match self.fx.pop_since {
            Some((s, p)) => (ease(s.elapsed().as_secs_f32() / POP_IN), Some(p)),
            None => (1.0, None),
        };
        unsafe {
            let _ = SetLayeredWindowAttributes(self.menu, COLORREF(0), (70.0 + 185.0 * t) as u8, LWA_ALPHA);
            if let Some(p) = at {
                let _ = SetWindowPos(self.menu, None, p.x, p.y + (self.s(10) as f32 * (1.0 - t)) as i32, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
            }
        }
        if t >= 1.0 {
            self.fx.pop_since = None;
        }
    }

    pub(super) fn refresh_calm(&mut self) {
        self.fx.calm = calm();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn over(top: u32, below: [f32; 3]) -> [f32; 3] {
        let a = (top >> 24) as f32 / 255.0;
        let f = |i: usize| below[i] + ((top >> (16 - i * 8) & 255) as f32 - below[i]) * a;
        [f(0), f(1), f(2)]
    }
    fn hex(c: [f32; 3]) -> u32 {
        (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32
    }
    fn rgb(c: u32) -> [f32; 3] {
        [(c >> 16 & 255) as f32, (c >> 8 & 255) as f32, (c & 255) as f32]
    }

    /// Semua tema dan mode: teks utama dan teks redup harus terbaca di atas kaca, di titik latar mana pun.
    #[test]
    fn teks_di_atas_kaca_terbaca() {
        for theme in 0..THEMES.len() {
            for (dark, black) in [(true, false), (true, true), (false, false)] {
                let k = colors(theme, dark, black);
                let (sheet, slab) = (sheet_glass(dark, 1), slab_glass(dark, 1));
                let mut under: Vec<[f32; 3]> = Vec::new();
                for i in 0..121 {
                    for private in [false, true] {
                        under.push(wash(&k, theme, dark, private, (i % 11) as f32 / 10.0, (i / 11) as f32 / 10.0));
                    }
                }
                // di balik menu dan bar bisa ada halaman web berwarna apa saja
                for c in [0, 0xffffff, 0xff0000, 0x00ff00, 0x0000ff, 0xffff00, 0x00ffff, 0xff00ff, 0x808080] {
                    under.push(over(haze(&k, dark), rgb(tuned(c, tune(dark)))));
                }
                for u in under {
                    for g in [None, Some(sheet.top), Some(sheet.bottom)] {
                        let bg = g.map_or(u, |g| over(g, u));
                        for (name, fg, want, bg) in [("teks", k.text, 7.0, bg), ("redup", k.dim, 4.5, bg), ("lempeng", k.text, 4.5, over(slab.top, bg))] {
                            let r = contrast(fg, hex(bg));
                            assert!(r >= want, "tema {theme} gelap {dark} hitam {black}: {name} {r:.2} di atas {:06x}", hex(bg));
                        }
                    }
                }
                let w = wall_colors(theme);
                for c in [0xffffff, 0xffff00, 0x00ffff, 0xff00ff, 0x808080] {
                    let bg = hex(over(sheet.top, over(wall_haze(&w, true), rgb(tuned(c, wall_tune(true))))));
                    assert!(!dark || contrast(w.dim, bg) >= 4.5, "tema {theme}: beranda {:.2} di atas {bg:06x}", contrast(w.dim, bg));
                }
                let ac = accent(theme, dark);
                assert!(contrast(ink(ac), ac) >= 4.5, "tema {theme} gelap {dark}: tombol utama");
                assert!(contrast(ac, k.field) >= 3.0, "tema {theme} gelap {dark}: ikon aksen {:.2}", contrast(ac, k.field));
            }
        }
    }

    #[test]
    fn buram_menjaga_ukuran_dan_warna_rata() {
        let f = Frost::from_pixels(vec![0x336699; 12], 4, 3, 2);
        assert!(f.is_none_or(|f| f.len() == 12));
        assert!(Frost::from_pixels(vec![0; 5], 4, 3, 2).is_none());
        assert_eq!(tuned(0x808080, Tune(1.6, 1.0, 0.0)), 0x808080);
    }
}
