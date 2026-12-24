//! Semua yang terlihat: toolbar, home page, pengaturan, daftar, menu, dan dialog.
//! Tidak ada widget bawaan Windows di sini kecuali kotak ketik alamat.
use super::glass::*;
use super::*;

/// Penanda `group` pada popup Rename yang berarti "buat profil baru", bukan ganti nama grup.
const PROFILE_NEW: u8 = 255;
pub(super) const FOLDER_NEW: u8 = 254;
const AWAKE_NEW: u8 = 252;
/// Nomor menu akun, supaya klik kedua pada tombolnya menutup menu.
const ACCOUNT_MENU: u8 = 40;
/// Paling banyak situs di daftar yang tidak ditidurkan.
pub(super) const AWAKE_MAX: usize = 100;
pub(super) const FOLDER_NAME: u8 = 253;
/// Isi folder sebanyak ini tampil di menunya; sisanya lewat halaman Bookmark.
const FOLDER_SHOW: usize = 14;

/// Tema: nama, warna aksen (pekat dan muda), dan warna yang mengisi latar di balik kaca.
/// Urutannya tersimpan di pengaturan, jadi jangan diubah.
pub const THEMES: [(&str, u32, u32, u32); 12] = [
    ("Magma", 0xf0603a, 0xffb48a, 0x6b4038),
    ("Ametis", 0x8a63d8, 0xd9c0ff, 0x4c3f6e),
    ("Laguna", 0x178a9c, 0x8fe3dc, 0x1f5a66),
    ("Lumut", 0x4b8b52, 0xb9dea0, 0x38563f),
    ("Ambar", 0xc07d1c, 0xffd58a, 0x69512c),
    ("Kuarsa", 0xc9587c, 0xffc3d3, 0x68424f),
    ("Safir", 0x3b74d6, 0xa9ccff, 0x33496f),
    ("Koral", 0xe0645a, 0xffc0b0, 0x6c4541),
    ("Senja", 0xc2587a, 0xffb9a4, 0x5c4468),
    ("Zaitun", 0x7c8a34, 0xdfe39c, 0x525731),
    ("Tembaga", 0xad6437, 0xf0bd98, 0x5f463a),
    ("Grafit", 0x66717f, 0xcbd3dd, 0x48505b),
];

/// Aksen satu warna: muda di mode gelap, pekat di mode terang.
pub(super) fn accent(theme: usize, dark: bool) -> u32 {
    let t = THEMES[theme.min(THEMES.len() - 1)];
    if dark { lerp(t.1, t.2, 0.45) } else { lerp(t.1, 0x000000, 0.22) }
}

/// Server DNS terenkripsi (DoH): nama, keterangan, alamat. Yang pertama bawaan sistem, terakhir alamat sendiri.
pub const DNS: [(&str, &str, &str); 8] = [
    ("Sistem", "Ikut pengaturan Windows", ""),
    ("Google", "8.8.8.8", "https://dns.google/dns-query"),
    ("Cloudflare", "1.1.1.1", "https://cloudflare-dns.com/dns-query"),
    ("Quad9", "Blokir situs berbahaya", "https://dns.quad9.net/dns-query"),
    ("AdGuard", "Blokir iklan", "https://dns.adguard-dns.com/dns-query"),
    ("OpenDNS", "208.67.222.222", "https://doh.opendns.com/dns-query"),
    ("CleanBrowsing", "Aman untuk keluarga", "https://doh.cleanbrowsing.org/doh/family-filter/"),
    ("Alamat sendiri", "", ""),
];

const SECTIONS: [(&str, &str, &str); 9] = [
    ("Tampilan", "Wallpaper, warna, dan tema", "\u{E790}"),
    ("Khas Lavaro", "Fitur yang lahir di Lavaro", "\u{ECAD}"),
    ("Performa", "Memori dan tab yang tidur", "\u{EC4A}"),
    ("Privasi", "Iklan, pelacak, dan jejak", "\u{EA18}"),
    ("Umum", "Bahasa, pencarian, dan penyimpanan", "\u{E713}"),
    ("Pintasan", "Semua tombol cepat", "\u{E765}"),
    ("Akun", "Profil kamu di Lavaro", "\u{E77B}"),
    ("DNS", "Server alamat yang dipakai Lavaro", "\u{E774}"),
    ("Tentang", "Versi dan mesin", "\u{E946}"),
];

// Kunci pengaturan yang dibawa Hit::Set.
const WALL: u8 = 0;
const ACCENT: u8 = 1;
const MODE: u8 = 2;
const SLEEP: u8 = 3;
const DISCARD: u8 = 4;
pub(super) const ENGINE: u8 = 5;
const TOGGLE: u8 = 6;
const BUTTON: u8 = 7;
/// Tombol toolbar yang bisa disembunyikan: ikon dan nama. Urutannya dipakai di `Settings::tools`, jadi jangan diubah.
pub(super) const TOOLS: [(&str, &str); 10] = [
    ("\u{E72A}", "Maju"), ("\u{E72C}", "Muat ulang"), ("\u{E80F}", "Home page"), ("\u{F2B7}", "Terjemahkan halaman"), ("\u{E734}", "Simpan bookmark"),
    ("\u{ECAD}", "Pemakaian memori"), ("\u{EA86}", "Ekstensi"), ("\u{E81C}", "Riwayat"), ("\u{E8A4}", "Halaman bookmark"), ("\u{E896}", "Unduhan"),
];
/// Bagian halaman awal yang bisa disembunyikan. Urutannya dipakai di `Settings::home`, jadi jangan diubah.
const HOMES: [(&str, &str); 5] = [("\u{E823}", "Jam"), ("\u{E916}", "Format 12 jam"), ("\u{E77B}", "Sapaan dan tanggal"), ("\u{E734}", "Bookmark"), ("\u{E700}", "Tombol di bawah")];
const CLOCK: usize = 0;
const HALF: usize = 1;
const HELLO: usize = 2;
const TILES: usize = 3;
const CHIPS: usize = 4;
const FORWARD: usize = 0;
const RELOAD: usize = 1;
const HOME: usize = 2;
const TRANSLATE: usize = 3;
const STAR: usize = 4;
const METER: usize = 5;
pub(super) const EXTS: usize = 6;
pub(super) const HISTORY: usize = 7;
pub(super) const MARKS: usize = 8;
const LOADS: usize = 9;
/// Nomor khusus untuk mengembalikan pilihan bawaan.
pub(super) const TOOL_RESET: u8 = 99;
const LIMIT: u8 = 8;
const BURN: u8 = 9;
pub(super) const LANG: u8 = 10;
const DNSKEY: u8 = 11;
/// Hapus satu situs dari daftar yang tidak ditidurkan.
const UNWAKE: u8 = 12;

const SLEEPS: [u64; 4] = [15, 30, 60, 300];
const DISCARDS: [u64; 4] = [0, 5, 15, 30];
const LIMITS: [u64; 4] = [0, 500, 800, 1500];
const BURNS: [u64; 4] = [5, 10, 30, 60];

#[derive(Clone, Copy, PartialEq)]
enum Look {
    Row,
    /// Kepala menu: siapa yang memakai Lavaro.
    Banner,
    /// Ubin cepat; yang berurutan berbagi satu baris.
    Tile,
    /// Tombol zoom; yang berurutan berbagi satu baris dan tidak menutup menu.
    Zoom,
}

pub struct Item {
    look: Look,
    glyph: &'static str,
    text: String,
    key: &'static str,
    on: bool,
    ev: Option<Ev>,
}

enum Kind {
    Menu(Vec<Item>),
    /// Teks, label tombol utama, aksi, dan apakah ada tombol Batal.
    Ask(String, &'static str, Option<Ev>, bool),
    /// Dialog tambah bookmark manual, dengan dua kotak isian.
    AddMark { title: HWND, url: HWND },
    /// Dialog ganti nama grup tab, dengan satu kotak isian.
    Rename { edit: HWND, group: u8 },
}

pub struct Pop {
    kind: Kind,
    sel: i32,
    tag: u8,
    w: i32,
    h: i32,
}

pub fn lerp(a: u32, b: u32, t: f32) -> u32 {
    let f = |s: u32| {
        let (x, y) = ((a >> s & 255) as f32, (b >> s & 255) as f32);
        ((x + (y - x) * t.clamp(0.0, 1.0)) as u32) << s
    };
    f(16) | f(8) | f(0)
}

pub(super) const fn op(c: u32) -> u32 {
    0xff00_0000 | c
}

pub(super) fn inset(r: &RECT, d: i32) -> RECT {
    RECT { left: r.left + d, top: r.top + d, right: r.right - d, bottom: r.bottom - d }
}

impl App {
    /// Warna aksen: satu warna per tema, hanya untuk tindakan utama dan keadaan aktif.
    pub(super) fn ac(&self) -> u32 {
        accent(self.set.accent, self.dark)
    }
    pub(super) fn glow(&self, h: Hit) -> f32 {
        self.anim.get(&h).copied().unwrap_or(0.0)
    }

    // ---- animasi ----

    fn toggles(&self) -> [bool; 11] {
        [self.set.adblock, self.set.bookmark_bar, self.set.restore, self.set.live_wall, self.set.updates, self.set.side_tabs, self.set.ram_cache, self.set.drive_sync, self.set.bar_home, self.set.side_slim, self.set.compact]
    }

    pub(super) fn moving(&self) -> bool {
        !self.minimized && (self.easing() || self.tabs.iter().any(|t| t.loading))
    }
    /// Ada tombol atau sakelar yang sedang berubah.
    pub(super) fn easing(&self) -> bool {
        self.intro_moving()
            || self.fx_moving()
            || self.hover.is_some_and(|h| self.glow(h) < 1.0)
            || self.anim.keys().any(|h| Some(*h) != self.hover)
            || self.toggles().iter().zip(self.tog).any(|(t, v)| v != *t as u8 as f32)
    }

    /// Satu langkah animasi. Timer hanya hidup selama ada yang bergerak.
    pub(super) fn step(&mut self) {
        // Lamanya gerak mengikuti jam, bukan jumlah gambar: di komputer yang sibuk tetap selesai tepat waktu.
        let ms = self.fx.last.replace(Instant::now()).map_or(16, |t| t.elapsed().as_millis());
        let n = if ms > 200 { 1 } else { (ms as usize + 8) / 16 };
        (0..n.max(1)).for_each(|_| self.beat());
        self.fx_step();
        self.spin = (self.spin + if self.anim_ms > 20 { 14.0 } else { 7.0 }) % 360.0;
    }
    fn beat(&mut self) {
        if let Some(h) = self.hover {
            self.anim.entry(h).or_insert(0.0);
        }
        let hover = self.hover;
        let calm = self.fx.calm;
        self.anim.retain(|h, v| {
            let to = if Some(*h) == hover { 1.0 } else { 0.0 };
            // Menyala cepat, padam pelan: jejak cahayanya terlihat saat kursor berpindah.
            *v += (to - *v) * if to > *v { 0.30 } else { 0.16 };
            if calm || (to - *v).abs() < 0.03 {
                *v = to;
            }
            *v > 0.0
        });
        let on = self.toggles();
        for (v, t) in self.tog.iter_mut().zip(on) {
            let to = t as u8 as f32;
            *v += (to - *v) * 0.24;
            if calm || (to - *v).abs() < 0.03 {
                *v = to;
            }
        }
        self.fx_glide();
    }

    // ---- komponen ----

    /// Lebar baris teratas: sisanya untuk tombol jendela dan celah untuk menggeser jendela.
    fn top_w(&self, w: i32) -> i32 {
        w - self.s(138 + 26)
    }
    /// Lebar toolbar. Bila tabnya di samping, toolbar berbagi baris dengan tombol jendela.
    fn bar_w(&self, w: i32) -> i32 {
        if self.set.side_tabs { self.top_w(w) } else { w }
    }

    /// Apakah tombol toolbar ini dipilih untuk tampil.
    pub(super) fn tool(&self, i: usize) -> bool {
        self.set.tools & 1 << i != 0
    }
    /// Tombol di kapsul kiri. Jendela yang sangat sempit cukup dengan Kembali dan Muat ulang.
    fn nav_tools(&self, w: i32) -> Vec<usize> {
        [FORWARD, RELOAD, HOME].into_iter().filter(|i| self.tool(*i) && (w >= self.s(480) || *i == RELOAD)).collect()
    }
    /// Meter memori mengalah lebih dulu daripada kotak alamat.
    fn meter_on(&self, w: i32) -> bool {
        self.tool(METER) && w >= self.s(560)
    }

    /// Wadah kaca untuk sekumpulan tombol di toolbar.
    fn capsule(&self, c: &Canvas, r: &RECT) {
        let g = sheet_glass(self.dark, self.s(1));
        c.glass(r, (r.bottom - r.top) / 2, &Glass { shade: 0, ..g });
    }

    /// Lempeng berisi warna aksen, untuk satu tindakan utama di layar.
    fn accent_slab(&self, c: &Canvas, r: &RECT, rad: i32) {
        let ac = self.ac();
        let g = Glass { top: op(lerp(ac, 0xffffff, 0.16)), bottom: op(ac), rim: 0x90ff_ffff, rim2: 0x18ff_ffff, shade: 0x12 << 24 | lerp(ac, 0, 0.6), lift: self.s(1) };
        c.glass(r, rad, &g);
    }

    /// Manik kaca bulat satu warna.
    pub(super) fn bead(&self, c: &Canvas, r: &RECT, a: u32) {
        let rad = (r.right - r.left) / 2;
        c.round_down(r, rad, op(lerp(a, 0xffffff, 0.22)), op(a));
        c.ring(r, rad, 1, 0x50ff_ffff);
    }

    /// Sakelar. `v` = 0 mati, 1 menyala; di tengah jalan bulatannya memanjang seperti tetes air.
    pub(super) fn switch(&self, c: &Canvas, r: RECT, v: f32) {
        let s = |n: i32| self.s(n);
        self.well(c, &r, s(13));
        let ac = self.ac();
        if v > 0.0 {
            c.round(&r, s(13), ((v * 255.0) as u32) << 24 | ac);
            c.ring(&r, s(13), 1, 0x40ff_ffff);
        }
        let stretch = (s(12) as f32 * 4.0 * v * (1.0 - v)) as i32;
        let x = r.left + s(3) + ((s(20) as f32) * v) as i32 - (stretch as f32 * v) as i32;
        let b = rect(x, r.top + s(3), s(20) + stretch, s(20));
        c.glass(&b, s(10), &Glass { top: 0xffff_ffff, bottom: 0xffe9_ebee, rim: 0xffff_ffff, rim2: 0xffff_ffff, shade: 0x0c00_0000, lift: s(1) });
    }

    /// Dasar menu, dialog, dan saran: layar di belakangnya, buram.
    fn pop_base(&self, c: &Canvas, r: &RECT, f: Option<&Frost>) {
        let k = self.col();
        match f {
            Some(f) => {
                c.frost(&inset(r, -1), 0, f, 0, 0);
                c.shade(r, haze(&k, self.dark));
            }
            None => c.fill(r, k.bar),
        }
        c.glass(&inset(r, -1), self.s(8), &Glass { shade: 0, ..sheet_glass(self.dark, 1) });
        c.ring(r, self.s(8), 1, if self.dark { 0x2cff_ffff } else { 0xa0ff_ffff });
    }

    /// Bingkai di sekeliling kotak EDIT dialog yang dimulai di `y`.
    fn edit_frame(&self, c: &Canvas, w: i32, y: i32) {
        let r = rect(self.s(14), y - self.s(7), w - self.s(28), self.s(36));
        c.round(&r, self.s(12), op(self.edit_bg));
        c.ring(&r, self.s(12), 1, if self.dark { 0x38ff_ffff } else { 0x301b_2430 });
    }

    /// Tombol di kaki dialog. Yang sedang dipilih papan ketik diberi garis tepi.
    fn paint_answers(&self, c: &Canvas, p: &Pop, ok: &str, cancel: bool) {
        let b = self.ask_buttons(p);
        for i in 0..2 {
            if i == 0 && !cancel {
                continue;
            }
            let h = Hit::Intro(200 + i as u8); // bukan tombol jendela utama, jadi tidak pernah menyala
            self.paint_pill(c, b[i], "", if i == 1 { ok } else { tr("Batal") }, h, i == 1);
            if p.sel == i as i32 {
                self.shine(c, &b[i], self.s(19), self.fx.pop_mouse.0, self.fx.pop_mouse.1, 1.0);
                c.ring(&inset(&b[i], -self.s(3)), self.s(22), self.s(1).max(1), op(self.col().text));
            }
        }
    }

    /// Bar tab mendatar: satu jalur kaca, dan satu lempeng yang meluncur ke tab aktif.
    fn paint_tabs(&mut self, c: &Canvas, w: i32) {
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let (ty, th) = (self.tabs_y(), self.tab_h());
        let avail = self.top_w(w) - s(10 + 38);
        let pin_w = s(44);
        enum Slot { Head(u8), Tab(usize) }
        let mut slots: Vec<Slot> = Vec::new();
        let (mut headw, mut vis, mut prev) = (0, 0, 0u8);
        for i in 0..self.tabs.len() {
            let g = self.tabs[i].group;
            if g != 0 && g != prev {
                headw += self.head_w(c, g);
                slots.push(Slot::Head(g));
            }
            prev = g;
            if g != 0 && self.groups.get(g as usize - 1).is_some_and(|gr| gr.collapsed) {
                continue;
            }
            if !self.tabs[i].pinned {
                vis += 1;
            }
            slots.push(Slot::Tab(i));
        }
        let pins = slots.iter().filter(|sl| matches!(sl, Slot::Tab(i) if self.tabs[*i].pinned)).count() as i32;
        self.tab_w = ((avail - pins * pin_w - headw) / vis.max(1)).clamp(1, s(232));
        let mut x = s(10);
        let mut at: Vec<(RECT, i32)> = Vec::with_capacity(slots.len());
        for sl in &slots {
            let step = match *sl {
                Slot::Head(g) => self.head_w(c, g),
                Slot::Tab(i) if self.tabs[i].pinned => pin_w,
                Slot::Tab(_) => self.tab_w,
            };
            at.push((rect(x, ty, (step - s(4)).max(1), th), step));
            x += step;
        }
        self.well(c, &rect(s(8), ty - s(2), x + s(30), th + s(4)), th / 2 + s(2));
        if let Some(q) = slots.iter().position(|sl| matches!(sl, Slot::Tab(i) if *i == self.active)) {
            let r = at[q].0;
            let [gx, gw, ..] = self.glide(TAB_SLAB, [r.left, r.right - r.left, 0, 0]);
            self.slab(c, &rect(gx, ty, gw, th), th / 2, 1.0);
        }
        for (sl, (r, step)) in slots.iter().zip(at) {
            match *sl {
                Slot::Head(g) => self.paint_group_head(c, g, r, 0),
                Slot::Tab(i) => self.paint_tab(c, i, r, step, 0),
            }
        }
        self.button(c, rect(x + s(2), ty, th, th), "\u{E710}", Hit::NewTab, true, None);
        // Kursor yang mentok di tepi atas layar tetap mengenai tab.
        self.hits.iter_mut().filter(|(r, _)| r.top == ty).for_each(|(r, _)| r.top = 0);
    }

    /// Apakah bagian halaman awal ini dipilih untuk tampil.
    fn part(&self, i: usize) -> bool {
        self.set.home & 1 << i != 0
    }
    /// Tombol tambahan di kanan. Di jendela sempit alamatnya lebih penting.
    fn extra_tools(&self, w: i32) -> Vec<usize> {
        [HISTORY, MARKS, LOADS].into_iter().filter(|i| w >= self.s(760) && self.tool(*i)).collect()
    }
    /// Lebar tombol menu dan tombol akun. Jendela privat tidak memakai akun.
    fn menu_w(&self) -> i32 {
        self.s(if self.private { 44 } else { 81 })
    }
    /// Lebar tepi kanan toolbar: menu, akun, tombol tambahan, dan meter memori.
    fn tail_w(&self, w: i32) -> i32 {
        self.menu_w() + self.extra_tools(w).len() as i32 * self.s(37) + if self.meter_on(w) { self.s(108) } else { 0 }
    }
    /// Lebar tempat ikon di ujung kanan kotak alamat.
    pub(super) fn omni_icons(&self) -> i32 {
        let web = self.tabs[self.active].page == Page::Web;
        let n = (web && self.tool(TRANSLATE)) as i32 + (web && !self.private && self.tool(STAR)) as i32;
        self.s(8 + 30 * n)
    }

    pub(super) fn omni_rect(&self, w: i32) -> RECT {
        let full = w;
        let w = self.bar_w(w);
        let left = self.s(55 + 8 + 37 * self.nav_tools(w).len() as i32);
        let room = (w - left - self.tail_w(w) - self.s(10) - self.dl_pill_w(w) - self.ext_w()).max(self.s(60));
        // Di tengah jendela selama muat, dan tidak melebar tanpa batas.
        let ow = room.min(self.s(760));
        let x = ((full - ow) / 2).clamp(left, left + room - ow);
        rect(x, self.tool_y(), ow, self.s(34))
    }

    /// Meter Api: lingkarannya mengikuti pemakaian memori.
    fn paint_meter(&mut self, c: &Canvas, m: RECT) {
        let (k, dpi) = (self.col(), self.dpi);
        let s = move |v: i32| v * dpi / 96;
        let g = self.glow(Hit::Meter);
        if g > 0.0 {
            self.slab(c, &m, s(16), g);
        }
        self.lit(c, &m, s(16), Hit::Meter);
        let heat = self.heat();
        let hot = lerp(0x4fc08d, 0xf2a23a, heat * 2.0);
        let hot = if heat > 0.5 { lerp(0xf2a23a, 0xf0443e, heat * 2.0 - 1.0) } else { hot };
        let d = rect(m.left + s(8), m.top + s(7), s(18), s(18));
        c.arc(&d, s(3), if self.dark { 0x30ff_ffff } else { 0x261b_2430 }, 0.0, 360.0);
        c.arc(&d, s(3), op(hot), -90.0, (360.0 * heat).max(10.0));
        let label = match &self.doused {
            Some((_, Some(mb), _)) if *mb > 0 => format!("−{mb} MB"),
            Some((_, Some(_), _)) => tr("Sudah hemat").into(),
            Some(_) => tr("Padam…").into(),
            None => format!("{} MB", self.mem_total()),
        };
        c.text(&label, &rect(m.left + s(33), m.top, s(64), s(32)), &self.fonts.small, k.text, LEFT);
        self.hits.push((m, Hit::Meter));
    }

    pub(super) fn button(&mut self, c: &Canvas, r: RECT, glyph: &str, h: Hit, enabled: bool, color: Option<u32>) {
        let k = self.col();
        if enabled {
            let g = self.glow(h);
            let b = if self.pressed == Some(h) { inset(&r, self.s(2)) } else { r };
            let rad = (b.bottom - b.top) / 2;
            if g > 0.0 {
                self.slab(c, &b, rad, g);
            }
            self.lit(c, &b, rad, h);
            self.hits.push((r, h));
        }
        let fg = if enabled { color.unwrap_or(k.text) } else { lerp(k.bar, k.dim, 0.45) };
        c.text(glyph, &r, &self.fonts.icon, fg, CENTER);
    }

    /// Ikon satu ekstensi tersemat di toolbar: latar saat disorot, lalu ikon aslinya.
    pub(super) fn paint_ext_pin(&mut self, c: &Canvas, r: RECT, i: usize, on: bool) {
        let k = self.col();
        let hit = Hit::Ext(i, super::ext::OPEN);
        self.button(c, r, "", hit, true, None);
        let cy = (r.top + r.bottom) / 2;
        let d = self.s(20);
        let ir = rect(r.left + (r.right - r.left - d) / 2, cy - d / 2, d, d);
        match self.ext_icon(i) {
            Some(m) => c.image_round(m, &ir, self.s(5)),
            None => c.text("\u{EA86}", &r, &self.fonts.icon, if on { k.text } else { k.dim }, CENTER),
        }
        // Ekstensi yang dimatikan tampil redup.
        if !on {
            c.round(&ir, self.s(5), 0x9e << 24 | (k.bar & 0xffffff));
        }
    }

    /// Tombol pil. `main` = tindakan utama, diisi warna aksen.
    pub(super) fn pill(&mut self, c: &Canvas, r: RECT, glyph: &str, text: &str, h: Hit, main: bool) {
        self.paint_pill(c, r, glyph, tr(text), h, main);
        self.hits.push((r, h));
    }

    fn paint_pill(&self, c: &Canvas, r: RECT, glyph: &str, text: &str, h: Hit, main: bool) {
        let k = self.col();
        let r = if self.pressed == Some(h) { inset(&r, self.s(2)) } else { r };
        let rad = (r.bottom - r.top) / 2;
        let g = self.glow(h);
        if main {
            self.accent_slab(c, &r, rad);
        } else {
            self.slab(c, &r, rad, 0.62 + 0.38 * g);
        }
        self.lit(c, &r, rad, h);
        let fg = if main { ink(self.ac()) } else { k.text };
        let tw = c.text_width(text, &self.fonts.semi);
        let gw = if glyph.is_empty() { 0 } else { self.s(24) };
        let x = (r.left + r.right - tw - gw) / 2;
        if gw > 0 {
            c.text(glyph, &rect(x, r.top, self.s(16), r.bottom - r.top), &self.fonts.icon, fg, CENTER);
        }
        c.text(text, &rect(x + gw, r.top, tw + self.s(4), r.bottom - r.top), &self.fonts.semi, fg, LEFT);
    }

    pub(super) fn toggle(&self, c: &Canvas, right: i32, cy: i32, i: usize) {
        self.switch(c, rect(right - self.s(46), cy - self.s(13), self.s(46), self.s(26)), self.tog[i]);
    }

    /// Pilihan bersegmen: satu lempeng kaca meluncur ke pilihan yang diklik. Mengembalikan tepi kirinya.
    pub(super) fn segments(&mut self, c: &Canvas, right: i32, cy: i32, labels: &[&str], sel: usize, key: u8) -> i32 {
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let ws: Vec<i32> = labels.iter().map(|l| c.text_width(tr(l), &self.fonts.semi) + s(26)).collect();
        let total: i32 = ws.iter().sum::<i32>() + s(8);
        let r = rect(right - total, cy - s(18), total, s(36));
        self.well(c, &r, s(18));
        let at: i32 = ws.iter().take(sel).sum();
        let [gx, gw, ..] = self.glide(SEGMENT + key as u32, [at, ws.get(sel).copied().unwrap_or(0), 0, 0]);
        let slab = rect(r.left + s(4) + gx, r.top + s(4), gw, s(28));
        self.slab(c, &slab, s(14), 1.0);
        let mut x = r.left + s(4);
        for (i, l) in labels.iter().enumerate() {
            let h = Hit::Set(key, i as u8);
            let p = rect(x, r.top + s(4), ws[i], s(28));
            self.lit(c, &p, s(14), h);
            c.text(tr(l), &p, &self.fonts.semi, if i == sel { k.text } else { lerp(k.dim, k.text, self.glow(h)) }, CENTER);
            self.hits.push((p, h));
            x += ws[i];
        }
        r.left
    }

    /// Ikon baris, tanpa kotak di belakangnya.
    pub(super) fn chip(&self, c: &Canvas, x: i32, cy: i32, d: i32, glyph: &str) {
        c.text(glyph, &rect(x, cy - d / 2, d, d), &self.fonts.sym, self.col().text, CENTER);
    }

    /// Baris di dalam lembar: garis pemisah, ikon, judul, keterangan. `end` = batas kanan teks.
    pub(super) fn row_card(&self, c: &Canvas, r: RECT, glyph: &str, title: &str, sub: &str, end: i32, g: f32) {
        let k = self.col();
        let s = |v: i32| self.s(v);
        self.hairline(c, r.left + s(64), r.right - s(18), r.top);
        if g > 0.0 {
            self.shine(c, &inset(&r, s(4)), s(16), self.fx.mouse.0 - self.fx.org.get().0, self.fx.mouse.1 - self.fx.org.get().1, g * 0.8);
        }
        let cy = (r.top + r.bottom) / 2;
        self.chip(c, r.left + s(16), cy, s(36), glyph);
        let l = r.left + s(64);
        c.text(tr(title), &RECT { left: l, top: cy - s(21), right: end - s(12), bottom: cy + s(1) }, &self.fonts.bold, k.text, LEFT);
        c.text(tr(sub), &RECT { left: l, top: cy, right: end - s(12), bottom: cy + s(20) }, &self.fonts.small, k.dim, LEFT);
    }

    pub(super) fn badge(&self, c: &Canvas, url: &str, title: &str, x: i32, y: i32, d: i32, icon: Option<&Rc<Image>>) {
        let r = rect(x, y, d, d);
        if let Some(i) = icon {
            if i.is_black() {
                c.round(&inset(&r, -(d / 12).max(1)), d / 4, op(0xf2f2f4));
            }
            c.image(i, &r);
            return;
        }
        let sum: usize = host_of(url).bytes().map(usize::from).sum();
        let bg = lerp(THEMES[sum % THEMES.len()].1, 0x000000, 0.35);
        c.round(&r, d / 3, op(bg));
        let ch: String = title.chars().find(|c| c.is_alphanumeric()).unwrap_or('?').to_uppercase().collect();
        c.text(&ch, &r, if d > self.s(24) { &self.fonts.bold } else { &self.fonts.small }, ink(bg), CENTER);
    }

    /// Lebar satu butir di bar bookmark, termasuk jarak ke butir berikutnya.
    fn mark_w(&self, c: &Canvas, e: &Entry) -> i32 {
        let name = match *e {
            Entry::Folder(i, _) => &self.marks[i].folder,
            Entry::Mark(i) => &self.marks[i].title,
            Entry::Up => return 0,
        };
        (c.text_width(name, &self.fonts.small) + self.s(40)).min(self.s(180)) + self.s(4)
    }

    /// Logo situs, atau lambang folder.
    fn mark_badge(&self, c: &Canvas, e: Entry, x: i32, y: i32, d: i32) {
        match e {
            Entry::Mark(i) => {
                let m = &self.marks[i];
                self.badge(c, &m.url, &m.title, x, y, d, self.icons.get(host_of(&m.url)));
            }
            _ => {
                // Map kaca: lembar belakang berwarna aksen, lembar depan bening. Digambar sendiri supaya tajam di semua ukuran.
                let u = |n: i32| (d * n + 15) / 30;
                let ac = self.ac();
                c.round(&rect(x + u(3), y + u(5), u(12), u(8)), u(3), op(lerp(ac, 0, 0.25)));
                c.round(&rect(x + u(3), y + u(8), u(24), u(16)), u(4), op(lerp(ac, 0, 0.25)));
                c.round_down(&rect(x + u(3), y + u(12), u(24), u(14)), u(4), op(lerp(ac, 0xffffff, 0.35)), op(ac));
                if e == Entry::Up {
                    c.text("\u{E72B}", &rect(x + u(3), y + u(12), u(24), u(14)), &self.fonts.tiny, ink(ac), CENTER);
                }
            }
        }
    }

    // ---- gambar utama ----

    pub fn paint(&mut self, dc: HDC) {
        let mut r = RECT::default();
        let _ = unsafe { GetClientRect(self.hwnd, &mut r) };
        if r.right <= 0 || r.bottom <= 0 {
            return;
        }
        self.fx.org.set((0, 0));
        if self.intro.is_some() {
            let buf = Surface::frame(dc, r.right, r.bottom);
            self.hits.clear();
            self.paint_intro(&buf);
            buf.copy_to(dc, 0, 0);
            self.fx_kick();
            return;
        }
        let web = self.tabs[self.active].shown;
        let top = self.chrome_h();
        let h = if web { top } else { r.bottom };
        if h == 0 {
            return;
        }
        let buf = Surface::frame(dc, r.right, h);
        self.hits.clear();
        let side = self.content.left;
        self.prepare_back(dc, r.right, r.bottom, if web && side == 0 { top } else { r.bottom });
        self.fx_scene();
        if web {
            self.back_to(buf.dc);
        } else {
            self.scroll_max = 0;
            // Halaman selalu digambar mulai dari kiri nol, lalu digeser ke kanan bar tab samping.
            let real = self.content;
            let part = (side > 0).then(|| Surface::frame(dc, real.right - side, h));
            let whole = &buf;
            let buf = part.as_ref().unwrap_or(whole);
            self.content = RECT { left: 0, right: real.right - side, ..real };
            self.fx.org.set((side, 0));
            let page = self.tabs[self.active].page;
            if page != Page::Home {
                self.back_to(buf.dc);
            }
            match page {
                Page::Home => self.paint_home(buf),
                Page::Settings => self.paint_settings(buf),
                Page::Downloads => self.paint_downloads(buf),
                Page::Extensions => self.paint_exts(buf),
                Page::Web if self.tabs[self.active].err.is_some() => {
                    let (t, u) = self.tabs[self.active].err.unwrap_or_default();
                    self.paint_error(&Canvas::new(buf.dc), t, u);
                }
                Page::Web => {
                    let c = Canvas::new(buf.dc);
                    let a = self.content;
                    let (cx, cy, d) = (a.right / 2, (a.top + a.bottom) / 2, self.s(104));
                    let lens = rect(cx - d / 2, cy - d / 2, d, d);
                    c.glass(&lens, d / 2, &sheet_glass(self.dark, self.s(1)));
                    c.logo(cx - self.s(20), cy - self.s(21), self.s(40));
                    c.arc(&lens, self.s(2), op(self.ac()), self.spin, 80.0);
                }
                _ => self.paint_list(buf),
            }
            if page != Page::Home && page != Page::Settings {
                self.page_veil(buf.dc, &RECT { top: 0, ..self.content });
            }
            self.fx.org.set((0, 0));
            self.content = real;
            if let Some(p) = &part {
                self.hits.iter_mut().for_each(|(r, _)| (r.left, r.right) = (r.left + side, r.right + side));
                p.copy_to(whole.dc, side, 0);
            }
        }
        if top > 0 {
            // Bagian halaman yang tergulir ke bawah toolbar tidak boleh menangkap klik.
            self.hits.iter_mut().for_each(|(r, _)| r.top = r.top.max(top));
            self.paint_chrome(&buf, r.right);
        }
        if side > 0 {
            let bar = Surface::frame(dc, side, r.bottom - top);
            self.fx.org.set((0, top));
            self.back_to(bar.dc);
            self.paint_side(&bar, top);
            self.fx.org.set((0, 0));
            bar.copy_to(if web { dc } else { buf.dc }, 0, top);
        }
        buf.copy_to(dc, 0, 0);
        self.fx_kick();
        if self.scroll > self.scroll_max {
            // Isi halaman memendek (baris dihapus, jendela membesar): gambar ulang pada posisi yang sah.
            self.scroll = self.scroll_max;
            post(Ev::Anim);
        }
    }

    fn paint_chrome(&mut self, buf: &Surface, w: i32) {
        let c = Canvas::new(buf.dc);
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let h = self.chrome_h();
        let ac = self.ac();
        // Kaca buram sungguhan: isi halaman yang lewat di belakang bar ikut terlihat samar.
        self.bar_frost(buf, &c, w, h);
        c.shade(&rect(0, 0, w, h), if self.black() { 0xb0 << 24 } else { haze(&k, self.dark) });
        if self.private {
            c.shade(&rect(0, 0, w, h), 0x3a5b_4ab0);
        }
        c.round_down(&rect(0, 0, w, s(26)), 0, if self.dark { 0x10ff_ffff } else { 0x60ff_ffff }, 0x00ff_ffff);
        c.shade(&rect(0, h - 1, w, 1), if self.dark { 0x1cff_ffff } else { 0x1a1b_2430 });

        // kartu pemberitahuan versi baru
        if let Some(v) = self.news.as_ref().map(|n| n.version.clone()) {
            let r = rect(s(10), h - s(NOTICE) + s(4), w - s(20), s(NOTICE - 12));
            self.slab(&c, &r, s(18), 1.0);
            c.logo(r.left + s(16), r.top + s(11), s(32));
            let close = rect(r.right - s(42), r.top + s(11), s(32), s(32));
            self.button(&c, close, "\u{E8BB}", Hit::NoNews, true, Some(k.dim));
            let label = if self.fetching { "Mengunduh…" } else { "Perbarui" };
            let bw = c.text_width(tr(label), &self.fonts.semi) + s(62);
            let b = rect(close.left - s(8) - bw, r.top + s(9), bw, s(36));
            self.pill(&c, b, "\u{E896}", label, Hit::Upgrade, !self.fetching);
            let l = r.left + s(62);
            c.text(&trf("Lavaro {} sudah tersedia", &[&v]), &RECT { left: l, top: r.top + s(8), right: b.left - s(10), bottom: r.top + s(29) }, &self.fonts.bold, k.text, LEFT);
            let sub = tr("Lavaro dibuka ulang setelah diperbarui, tab kamu tetap ada");
            c.text(sub, &RECT { left: l, top: r.top + s(28), right: b.left - s(10), bottom: r.top + s(47) }, &self.fonts.small, k.dim, LEFT);
        }

        // Tombol jendela: bulatan kaca, tetapi daerah kliknya tetap sampai ke pojok layar.
        let zoomed = unsafe { IsZoomed(self.hwnd) }.as_bool();
        let row = if self.set.side_tabs { s(34) } else { self.tab_h() };
        let bh = self.tabs_y() + row;
        for (i, (g, hit)) in [("\u{E8BB}", Hit::Close), (if zoomed || self.full() { "\u{E923}" } else { "\u{E922}" }, Hit::Max), ("\u{E921}", Hit::Min)].into_iter().enumerate() {
            let r = rect(w - s(46) * (i as i32 + 1), 0, s(46), bh);
            let v = self.glow(hit);
            let d = s(30);
            let b = rect((r.left + r.right - d) / 2, self.tabs_y() + (row - d) / 2, d, d);
            if v > 0.0 && hit == Hit::Close {
                c.round(&b, d / 2, ((v * 255.0) as u32) << 24 | 0xd6303c);
            } else if v > 0.0 {
                self.slab(&c, &b, d / 2, v);
            }
            self.lit(&c, &b, d / 2, hit);
            c.text(g, &b, &self.fonts.tiny, if hit == Hit::Close { lerp(k.text, 0xffffff, v) } else { k.text }, CENTER);
            self.hits.push((r, hit));
        }

        let t = &self.tabs[self.active];
        let (page, loading, burn) = (t.page, t.loading, t.burn.is_some());
        let back = page != Page::Home;
        let fwd = if page == Page::Web { t.fwd } else { !t.url.is_empty() };
        let url = t.url.clone();
        let (full_w, w, y) = (w, self.bar_w(w), self.tool_y());

        // kapsul navigasi
        let nav = self.nav_tools(w);
        self.capsule(&c, &rect(s(8), y - s(1), s(38) + s(37) * nav.len() as i32, s(36)));
        self.button(&c, rect(s(10), y + s(1), s(32), s(32)), "\u{E72B}", Hit::Back, back, None);
        let g = if loading && page == Page::Web { "\u{E711}" } else { "\u{E72C}" };
        let mut x = s(47);
        for i in nav {
            let (g, hit, on) = match i {
                FORWARD => ("\u{E72A}", Hit::Forward, fwd),
                RELOAD => (g, Hit::Reload, true),
                _ => ("\u{E80F}", Hit::Home, true),
            };
            self.button(&c, rect(x, y + s(1), s(32), s(32)), g, hit, on, None);
            x += s(37);
        }

        // Kotak alamat. Isinya pekat karena kotak ketik Windows tidak bisa tembus pandang.
        let o = self.omni_rect(full_w);
        // Warnanya diambil dari kaca di belakangnya, lalu digelapkan (atau diterangkan) supaya teks tetap jelas.
        let under = buf.average(&rect(o.left, o.top + s(14), (o.right - o.left).max(1), s(6)));
        let bg = lerp(under, if self.dark { 0x0c0d10 } else { 0xffffff }, if self.dark { 0.38 } else { 0.62 });
        let apart = (0..3).map(|i| (bg >> (i * 8) & 255).abs_diff(self.edit_bg >> (i * 8) & 255)).max().unwrap_or(0);
        if apart > 2 {
            self.edit_tint(bg);
        }
        let focused = unsafe { GetFocus() } == self.edit;
        if focused {
            c.ring(&inset(&o, -s(4)), s(21), s(3), 0x4c << 24 | ac);
            c.ring(&inset(&o, -s(1)), s(18), s(1).max(1), op(ac));
        }
        c.round(&o, s(17), op(self.edit_bg));
        c.ring(&o, s(17), 1, if self.dark { 0x30ff_ffff } else { 0x261b_2430 });
        if !focused {
            let g = self.glow(Hit::Omni);
            if g > 0.0 {
                c.rim_spot(&o, s(17), s(1).max(1), self.fx.mouse.0, self.fx.mouse.1, s(170), ((g * 220.0) as u32) << 24 | if self.dark { 0xffffff } else { ac });
            }
        }
        self.hits.push((o, Hit::Omni));
        let (g, fg) = match page {
            Page::Web if burn => ("\u{ECAD}", 0xf2a23a),
            Page::Web if url.starts_with("https://") => ("\u{E72E}", k.dim),
            Page::Web => ("\u{E7BA}", if self.dark { 0xffb03a } else { 0xa85f00 }),
            _ => ("\u{E721}", k.dim),
        };
        c.text(g, &rect(o.left + s(9), o.top, s(22), s(34)), &self.fonts.icon, fg, CENTER);
        let starred = !self.private && self.tool(STAR);
        if page == Page::Web && self.tool(TRANSLATE) {
            let x = o.right - s(if starred { 64 } else { 34 });
            let on = self.tabs[self.active].translated || self.tabs[self.active].translating;
            self.button(&c, rect(x, o.top + s(3), s(28), s(28)), "\u{F2B7}", Hit::Translate, true, Some(if on { ac } else { k.dim }));
        }
        if page == Page::Web && starred {
            let marked = self.marks.iter().any(|m| m.url == url);
            let (g, col) = if marked { ("\u{E735}", ac) } else { ("\u{E734}", k.dim) };
            self.button(&c, rect(o.right - s(34), o.top + s(3), s(28), s(28)), g, Hit::Star, true, Some(col));
        }

        let offer = std::mem::take(&mut self.offer_w);
        if let Some(label) = self.ext_offer() {
            let bw = c.text_width(tr(label), &self.fonts.semi) + s(28);
            // Di jendela sempit alamatnya lebih penting daripada tombolnya.
            if o.right - o.left > bw + s(170) {
                let r = rect(o.right - self.omni_icons() - bw, o.top + s(4), bw, s(26));
                self.pill(&c, r, "", label, Hit::Ext(0, super::ext::INSTALL), label != "Terpasang");
                self.offer_w = bw + s(8);
            }
        }
        if offer != self.offer_w {
            post(Ev::Anim); // kotak alamat ikut menyesuaikan lebarnya
        }

        // kapsul alat di kanan
        let pw = self.dl_pill_w(w);
        let tail = self.tail_w(w);
        let start = w - tail - pw - self.ext_w();
        self.capsule(&c, &rect(start - s(3), y - s(1), w - start - s(5), s(36)));
        if self.ext_w() > 0 {
            let px = w - tail - pw - s(40);
            let bar = self.ext_bar();
            let n = bar.len() as i32;
            for (idx, (i, on)) in bar.into_iter().enumerate() {
                let bx = px - (n - idx as i32) * s(34);
                self.paint_ext_pin(&c, rect(bx + s(1), y + s(1), s(32), s(32)), i, on);
            }
            self.button(&c, rect(px + s(1), y + s(1), s(32), s(32)), "\u{EA86}", Hit::Ext(0, super::ext::PUZZLE), true, None);
        }
        if pw > 0 {
            self.paint_dl_pill(&c, rect(w - tail - pw, y + s(1), pw - s(8), s(32)));
        }
        if self.meter_on(w) {
            self.paint_meter(&c, rect(w - tail, y + s(1), s(98), s(32)));
        }
        for (n, i) in self.extra_tools(w).into_iter().rev().enumerate() {
            self.button(&c, rect(w - self.menu_w() - s(37) * (n as i32 + 1), y + s(1), s(32), s(32)), TOOLS[i].0, Hit::Tool(i as u8), true, None);
        }
        self.button(&c, rect(w - s(43), y + s(1), s(32), s(32)), "\u{E712}", Hit::Menu, true, None);
        if !self.private {
            let r = rect(w - self.menu_w(), y + s(1), s(32), s(32));
            // Sesudah masuk, fotonya (atau huruf pertama namanya) menutupi ikon.
            self.button(&c, r, if self.account.is_some() { "" } else { "\u{E77B}" }, Hit::Account, true, None);
            if self.account.is_some() {
                self.avatar(&c, &inset(&r, s(4)));
            }
        }

        let w = full_w;
        if !self.set.side_tabs {
            self.paint_tabs(&c, w);
        }

        if self.bar_on() {
            let mut x = s(10);
            let all = entries(&self.marks, "");
            let mut left: i32 = all.iter().map(|e| self.mark_w(&c, e)).sum();
            for (n, e) in all.into_iter().enumerate() {
                let (name, hit) = match e {
                    Entry::Folder(i, _) => (&self.marks[i].folder, Hit::Folder(i)),
                    Entry::Mark(i) => (&self.marks[i].title, Hit::Mark(i)),
                    Entry::Up => continue,
                };
                let bw = self.mark_w(&c, &e) - s(4);
                // Sisakan tempat untuk panah bila sisanya tidak muat.
                if x + bw > w - s(8) || x + left - s(4) > w - s(8) && x + bw > w - s(46) {
                    let r = rect(w - s(40), self.base_h(), s(32), s(27));
                    self.button(&c, r, "\u{E76C}", Hit::MoreMarks(n), true, None);
                    break;
                }
                left -= bw + s(4);
                let r = rect(x, self.base_h(), bw, s(27));
                let g = self.glow(hit);
                if g > 0.0 {
                    self.slab(&c, &r, s(13), g);
                }
                self.lit(&c, &r, s(13), hit);
                self.mark_badge(&c, e, x + s(8), r.top + s(5), s(16));
                c.text(name, &rect(x + s(30), r.top, bw - s(36), s(27)), &self.fonts.small, lerp(k.dim, k.text, 0.5 + g * 0.5), LEFT);
                self.hits.push((r, hit));
                x += bw + s(4);
            }
        }
        if loading && page == Page::Web {
            // Cahaya yang menyusuri tepi bawah kaca selama halaman dimuat.
            let seg = w / 3;
            let x = ((self.spin / 360.0) * (w + seg) as f32) as i32 - seg;
            c.round2(&rect(x, h - s(2), seg, s(2)), 0, ac, op(ac));
        }
    }

    fn group_label(&self, g: u8) -> String {
        match self.groups.get(g as usize - 1) {
            Some(info) if info.collapsed => {
                let n = self.tabs.iter().filter(|t| t.group == g).count();
                format!("{} {}", info.name, n)
            }
            Some(info) => info.name.clone(),
            None => String::new(),
        }
    }

    fn head_w(&self, c: &Canvas, g: u8) -> i32 {
        self.s(34) + c.text_width(&self.group_label(g), &self.fonts.ui)
    }

    /// Kepala grup di bar tab: titik warna + nama, klik untuk lipat/buka.
    fn paint_group_head(&mut self, c: &Canvas, g: u8, r: RECT, dy: i32) {
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let k = self.col();
        let Some(col) = self.groups.get(g as usize - 1).map(|g| Self::GROUP_COLS[(g.color as usize - 1) % 6]) else { return };
        let label = self.group_label(g);
        let h = r.bottom - r.top;
        c.round(&r, h / 2, 0x3300_0000 | (col & 0xff_ffff));
        self.lit(c, &r, h / 2, Hit::Group(g));
        c.round(&rect(r.left + s(10), r.top + (h - s(8)) / 2, s(8), s(8)), s(4), 0xff00_0000 | col);
        c.text(&label, &RECT { left: r.left + s(24), top: r.top, right: r.right - s(6), bottom: r.bottom }, &self.fonts.ui, k.text, LEFT);
        self.hits.push((RECT { top: r.top + dy, bottom: r.bottom + dy, ..r }, Hit::Group(g)));
    }

    /// Warna strip untuk grup tab 1..=6.
    const GROUP_COLS: [u32; 6] = [0x00e0_263c, 0x00ff_8a2a, 0x00f2_c230, 0x003e_c46d, 0x003a_88ff, 0x009b_6bff];

    /// Satu tab di `r`. `tw` = lebar jatahnya; `dy` = jarak kanvas dari atas jendela (nol untuk bar tab atas).
    /// Lempeng tab aktif digambar terpisah, karena ia meluncur dari tab ke tab.
    fn paint_tab(&mut self, c: &Canvas, i: usize, r: RECT, tw: i32, dy: i32) {
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let ac = self.ac();
        let down = |r: RECT| RECT { top: r.top + dy, bottom: r.bottom + dy, ..r };
        let t = &self.tabs[i];
        let (id, on) = (t.id, i == self.active);
        let h = r.bottom - r.top;
        let v = self.glow(Hit::Tab(id)).max(self.glow(Hit::TabClose(id))).max(self.glow(Hit::TabAudio(id)));
        if !on && v > 0.0 {
            self.slab(c, &r, h / 2, v * 0.45);
        }
        self.lit(c, &r, h / 2, Hit::Tab(id));
        if let Some(end) = t.burn {
            // sumbu Tab Bara: memendek sampai tab hangus
            let total = (self.set.burn_min * 60).max(1) as f32;
            let left = (end.saturating_duration_since(Instant::now()).as_secs_f32() / total).clamp(0.0, 1.0);
            let full = r.right - r.left - s(32);
            let len = ((full as f32 * left) as i32).max(s(4));
            c.round(&rect(r.left + s(16), r.bottom - s(4), full, s(2)), s(1), if self.dark { 0x30ff_ffff } else { 0x301b_2430 });
            c.round(&rect(r.left + s(16), r.bottom - s(4), len, s(2)), s(1), 0xfff2_8a3a);
            c.round(&rect(r.left + s(14) + len, r.bottom - s(6), s(6), s(6)), s(3), 0xffff_c860);
        }
        if t.group != 0 {
            if let Some(col) = self.groups.get(t.group as usize - 1).map(|g| g.color) {
                let gc = 0xff00_0000 | Self::GROUP_COLS[(col as usize - 1) % 6];
                c.round(&rect(r.left + s(16), r.top + s(1), (r.right - r.left - s(32)).max(s(4)), s(2)), s(1), gc);
            }
        }
        self.hits.push((down(r), Hit::Tab(id)));
        let mut x = r.left + s(13);
        let mut right = r.right - s(6);
        if tw >= s(40) {
            let iy = r.top + (h - s(16)) / 2;
            let ir = rect(x, iy, s(16), s(16));
            if t.loading {
                c.arc(&ir, s(2), op(ac), self.spin, 260.0);
            } else if t.burn.is_some() && t.page != Page::Web {
                c.text("\u{ECAD}", &ir, &self.fonts.icon, 0xf2a23a, CENTER);
            } else if t.page == Page::Web {
                self.badge(c, &t.url, t.label(), x, iy, s(16), t.icon.as_ref());
            } else {
                let g = match t.page {
                    Page::History => "\u{E81C}",
                    Page::Bookmarks => "\u{E734}",
                    Page::Settings => "\u{E713}",
                    Page::Memory => "\u{E950}",
                    Page::Downloads => "\u{E896}",
                    Page::Extensions => "\u{EA86}",
                    _ => "",
                };
                if g.is_empty() {
                    c.logo(x - s(1), iy - s(1), s(18));
                } else {
                    c.text(g, &ir, &self.fonts.icon, k.text, CENTER);
                }
            }
            x += s(25);
        }
        let close = tw >= s(90) || (on && tw >= s(64));
        let sleeping = t.page == Page::Web && t.view.as_ref().is_none_or(|v| v.suspended) && !t.creating;
        let audio = (t.audio || t.muted).then_some(t.muted);
        if close {
            let cr = rect(right - s(22), r.top + (h - s(21)) / 2, s(21), s(21));
            if on || v > 0.0 {
                let g = self.glow(Hit::TabClose(id));
                if g > 0.0 {
                    c.round(&cr, s(10), ((g * 255.0) as u32) << 24 | 0xd6303c);
                }
                c.text("\u{E8BB}", &cr, &self.fonts.tiny, lerp(k.dim, 0xffffff, g), CENTER);
            }
            self.hits.push((down(cr), Hit::TabClose(id)));
            right -= s(26);
        }
        if let (Some(m), true) = (audio, tw >= s(110)) {
            let ar = rect(right - s(20), r.top + (h - s(21)) / 2, s(20), s(21));
            c.text(if m { "\u{E74F}" } else { "\u{E767}" }, &ar, &self.fonts.icon, ac, CENTER);
            self.hits.push((down(ar), Hit::TabAudio(id)));
            right -= s(24);
        }
        if right > x + s(12) {
            let fg = if on { k.text } else if sleeping { lerp(k.bar, k.dim, 0.7) } else { lerp(k.dim, k.text, v) };
            c.text(self.tabs[i].label(), &RECT { left: x, top: r.top, right, bottom: r.bottom - s(1) }, if on { &self.fonts.semi } else { &self.fonts.ui }, fg, LEFT);
        }
    }

    /// Bar tab samping, digambar di kanvasnya sendiri yang mulai di `dy`.
    fn paint_side(&mut self, buf: &Surface, dy: i32) {
        let c = Canvas::new(buf.dc);
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let all = rect(0, 0, buf.w, buf.h);
        if self.private {
            c.shade(&all, 0x3a5b_4ab0);
        }
        let (w, step, top) = (buf.w - s(16), s(37), s(46));
        self.sheet(&c, &rect(s(4), s(4), buf.w - s(8), buf.h - s(8)));
        enum Slot { Head(u8), Tab(usize) }
        let mut slots: Vec<Slot> = Vec::new();
        let mut prev = 0u8;
        for i in 0..self.tabs.len() {
            let g = self.tabs[i].group;
            if g != 0 && g != prev {
                slots.push(Slot::Head(g));
            }
            prev = g;
            if g != 0 && self.groups.get(g as usize - 1).is_some_and(|gr| gr.collapsed) {
                continue;
            }
            slots.push(Slot::Tab(i));
        }
        let n = slots.len() as i32;
        let act = slots.iter().position(|sl| matches!(sl, Slot::Tab(i) if *i == self.active)).unwrap_or(0) as i32;
        let view = (buf.h - top - s(10)).max(step);
        let id = self.tabs[self.active].id;
        if id != self.side_seen {
            self.side_seen = id;
            let y = act * step;
            self.side_scroll = self.side_scroll.min(y).max(y + step - view);
        }
        self.side_scroll = self.side_scroll.clamp(0, (n * step - view).max(0));
        let [gy, ..] = self.glide(TAB_SLAB, [act * step, 0, 0, 0]);
        let clip = buf.h - s(8);
        let slab = rect(s(8), top + gy - self.side_scroll, w, s(33));
        if slab.top >= top - s(4) && slab.bottom <= clip {
            self.slab(&c, &slab, s(16), 1.0);
        }
        for (si, sl) in slots.iter().enumerate() {
            let y = top + si as i32 * step - self.side_scroll;
            // Yang hanya terlihat sebagian di balik kepala tidak digambar: kepalanya bening.
            if y >= top - s(4) && y + s(33) <= clip {
                match *sl {
                    Slot::Head(g) => self.paint_group_head(&c, g, rect(s(8), y, w, s(33)), dy),
                    Slot::Tab(i) => self.paint_tab(&c, i, rect(s(8), y, w, s(33)), w + s(4), dy),
                }
            }
        }
        let r = rect(s(8), s(8), w, s(33));
        let real = RECT { top: r.top + dy, bottom: r.bottom + dy, ..r };
        self.slab(&c, &r, s(16), self.glow(Hit::NewTab));
        self.lit(&c, &r, s(16), Hit::NewTab);
        let wide = w > s(100);
        c.text("\u{E710}", &rect(r.left + if wide { s(11) } else { (w - s(20)) / 2 }, r.top, s(20), s(33)), &self.fonts.icon, k.text, CENTER);
        if wide {
            c.text(tr("Tab baru"), &RECT { left: r.left + s(38), right: r.right - s(8), ..r }, &self.fonts.semi, k.text, LEFT);
        }
        self.hits.push((real, Hit::NewTab));
    }

    // ---- home ----

    /// Kunci wallpaper; Kawah Hidup ikut berubah bersama memori dan jam.
    fn wall_key(&self) -> String {
        if self.set.wallpaper == "tema:0" && self.set.live_wall {
            let hour = unsafe { GetLocalTime() }.wHour;
            return format!("tema:0|{}|{}", self.lava, scene::phase(hour));
        }
        self.set.wallpaper.clone()
    }

    /// Siapkan bitmap wallpaper. Tema bawaan dilukis di thread lain supaya antarmuka tidak tersendat.
    pub(super) fn prepare_wall(&mut self, dc: HDC, w: i32, h: i32) {
        let key = self.wall_key();
        if self.wall.as_ref().is_some_and(|(k, s)| *k == key && s.w == w && s.h == h) {
            return;
        }
        if let Some(i) = key.strip_prefix("file:").and_then(|n| Image::from_file(&self.dir.join(n))) {
            let sf = Surface::new(dc, w, h);
            let c = Canvas::hq(sf.dc);
            c.cover(&i, w, h);
            drop(c);
            self.wall = Some((key, sf));
        } else if self.painting.is_none() {
            let mut p = key.strip_prefix("tema:").unwrap_or("0").split('|').map(|n| n.parse::<usize>().unwrap_or(0));
            let (n, heat, phase) = (p.next().unwrap_or(0), p.next().unwrap_or(2), p.next().unwrap_or(3));
            if self.wall.is_none() {
                // Versi seperdelapan ukuran, siap dalam sekejap, supaya tidak ada layar kosong.
                let (sw, sh) = ((w / 8).max(1), (h / 8).max(1));
                let px = scene::render(n, heat as f32 / 4.0, phase, sw as usize, sh as usize);
                self.wall = Some(("kecil".into(), Surface::from_pixels(dc, &px, sw, sh)));
            }
            let (tx, rx) = std::sync::mpsc::channel();
            self.painting = Some(rx);
            let hwnd = self.hwnd.0 as isize;
            std::thread::spawn(move || {
                let px = scene::render(n, heat as f32 / 4.0, phase, w as usize, h as usize);
                let _ = tx.send((key, w, h, px));
                let _ = unsafe { PostMessageW(Some(HWND(hwnd as _)), WM_SCENE, WPARAM(0), LPARAM(0)) };
            });
        }
    }

    /// Beranda: satu panel kaca di kiri (jam, pencarian, tombol) dan dok bookmark di bawah.
    fn paint_home(&mut self, buf: &Surface) {
        let (w, top) = (self.content.right.max(1), self.content.top);
        let (full, h) = (self.content.bottom.max(1), (self.content.bottom - top).max(1));
        self.prepare_wall(buf.dc, w, full);
        self.wall_frost(true);
        let c = Canvas::new(buf.dc);
        match &self.wall {
            Some((_, sf)) if sf.w == w && sf.h == full => sf.copy_to(buf.dc, 0, 0),
            Some((_, sf)) => {
                sf.stretch_to(buf.dc, 0, 0, w, full);
                // Pratinjau yang diperbesar terlihat berkotak, jadi diburamkan sampai lukisan aslinya siap.
                if let Some(f) = Frost::grab(buf.dc, 0, 0, w, full, 6, 1, None) {
                    c.frost(&rect(-1, -1, w + 2, full + 2), 0, &f, 0, 0);
                }
            }
            None => self.back_to(buf.dc),
        }
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        // Di atas wallpaper kacanya selalu gelap, juga pada mode terang.
        let k = wall_colors(self.set.accent);
        let ac = accent(self.set.accent, true);
        let rise = self.rise();

        let tiles = entries(&self.marks, "");
        let cell = s(82);
        let fit = ((w - s(56)) / cell).max(0) as usize;
        let n = if self.part(TILES) && h > s(330) { tiles.len().min(12).min(fit) } else { 0 };
        let dock_h = if n > 0 { s(100 + 18) } else { 0 };

        let t = unsafe { GetLocalTime() };
        let burn = self.tabs[self.active].burn;
        let line = match burn {
            Some(end) => {
                let left = end.saturating_duration_since(Instant::now()).as_secs();
                trf("Tab Bara  ·  hangus dalam {} menit  ·  tanpa riwayat", &[&left.div_ceil(60)])
            }
            None => {
                let hello = match t.wHour {
                    4..=10 => tr("Selamat pagi"),
                    11..=14 => tr("Selamat siang"),
                    15..=17 => tr("Selamat sore"),
                    _ => tr("Selamat malam"),
                };
                match self.first_name() {
                    Some(n) => format!("{hello}, {n}  ·  {}", date(&t, false)),
                    None => format!("{hello}  ·  {}", date(&t, false)),
                }
            }
        };
        // Bagian yang tidak muat atau disembunyikan tidak menyisakan lubang di panel.
        let room = h - dock_h - s(24);
        let chips_on = self.part(CHIPS) && room > s(150);
        let clock_on = self.part(CLOCK) && room > s(290);
        let hello_on = (self.part(HELLO) || burn.is_some()) && room > s(190);
        let pad = s(26);
        let mut ph = pad * 2 + s(52);
        ph += if clock_on { s(98) } else { 0 } + if hello_on { s(36) } else { 0 } + if chips_on { s(54) } else { 0 };
        let pw = s(520).min(w - s(32));
        let px = if w < s(860) { (w - pw) / 2 } else { (w / 14).max(s(40)) };
        let py = top + ((h - dock_h - ph) / 2).max(s(10)) + rise;
        let panel = rect(px, py, pw, ph);
        self.frosted_once(buf, &c, 0, &panel, s(30), &k);
        let (l, iw) = (px + pad, pw - pad * 2);
        let mut y = py + pad;
        if clock_on {
            let time = if self.part(HALF) { format!("{}:{:02}", (t.wHour + 11) % 12 + 1, t.wMinute) } else { format!("{:02}:{:02}", t.wHour, t.wMinute) };
            let end = c.glyphs(&time, l - s(12), y - s(28), s(96), 0xffff_ffff, 0xb0ff_ffff);
            if self.part(HALF) {
                c.text(if t.wHour < 12 { "AM" } else { "PM" }, &rect(end + s(12), y + s(44), s(60), s(32)), &self.fonts.title, k.dim, LEFT);
            }
            y += s(98);
        }
        // Sisa waktu Tab Bara selalu terlihat.
        if hello_on {
            c.text(&line, &rect(l, y - s(4), iw, s(26)), &self.fonts.bold, k.text, LEFT);
            y += s(36);
        }

        let b = rect(l, y, iw, s(52));
        let v = self.glow(Hit::Omni);
        c.round_down(&b, s(26), 0x7000_0000, 0x4c00_0000);
        c.ring(&b, s(26), 1, 0x2cff_ffff);
        if v > 0.0 {
            let (mx, my) = (self.fx.mouse.0 - self.fx.org.get().0, self.fx.mouse.1 - self.fx.org.get().1);
            c.spot(&b, s(26), mx, my, s(180), ((v * 34.0) as u32) << 24 | 0xffffff);
            c.rim_spot(&b, s(26), s(1).max(1), mx, my, s(180), ((v * 230.0) as u32) << 24 | 0xffffff);
        }
        c.text("\u{E721}", &rect(b.left + s(18), b.top, s(20), s(52)), &self.fonts.icon, k.text, CENTER);
        c.text(tr("Cari di web atau ketik alamat"), &rect(b.left + s(52), b.top, iw - s(130), s(52)), &self.fonts.bold, lerp(k.dim, 0xffffff, v), LEFT);
        c.text("Ctrl+L", &rect(b.right - s(80), b.top, s(62), s(52)), &self.fonts.small, k.dim, RIGHT);
        self.hits.push((b, Hit::Omni));
        y += s(52 + 16);

        if chips_on {
            let count = engine::BLOCK_COUNT.get();
            let mut chips: Vec<(&str, String, Hit)> = vec![("\u{ECAD}", tr("Tab Bara").into(), Hit::Burn), ("\u{E790}", tr("Wallpaper").into(), Hit::Wall)];
            if count > 0 {
                chips.push(("\u{EA18}", trf("{} iklan dan pelacak diblokir", &[&count]), Hit::Shield));
            }
            let mut x = l;
            for (g, text, hit) in chips {
                let tw = c.text_width(&text, &self.fonts.semi).min(l + iw - x - s(48));
                if tw < s(24) {
                    break;
                }
                let r = rect(x, y, tw + s(48), s(38));
                let r2 = if self.pressed == Some(hit) { inset(&r, s(2)) } else { r };
                let g0 = slab_glass(true, s(1));
                c.glass(&r2, s(19), &Glass { shade: 0, top: 0x20ff_ffff, bottom: 0x10ff_ffff, rim: 0x40ff_ffff, ..g0 });
                self.lit(&c, &r2, s(19), hit);
                c.text(g, &rect(r.left + s(13), r.top, s(20), s(38)), &self.fonts.icon, if hit == Hit::Burn { ac } else { k.text }, CENTER);
                c.text(&text, &rect(r.left + s(38), r.top, tw + s(4), s(38)), &self.fonts.semi, k.text, LEFT);
                self.hits.push((r, hit));
                x += r.right - r.left + s(8);
            }
        }

        if n > 0 {
            let dw = n as i32 * cell + s(20);
            let dock = rect((w - dw) / 2, top + h - s(100 + 14) + rise, dw, s(100));
            self.frosted_once(buf, &c, 1, &dock, s(28), &k);
            let mx = self.fx.mouse.0 - self.fx.org.get().0;
            let near = !self.fx.calm && hit(&rect(dock.left, dock.top - s(20), dw, s(120)), mx, self.fx.mouse.1);
            for (i, e) in tiles.into_iter().take(n).enumerate() {
                let (name, h) = match e {
                    Entry::Folder(i, _) => (&self.marks[i].folder, Hit::Folder(i)),
                    Entry::Mark(i) => (&self.marks[i].title, Hit::Mark(i)),
                    Entry::Up => continue,
                };
                let x = dock.left + s(10) + i as i32 * cell;
                let cx = x + cell / 2;
                // Lensa: ikon membesar makin dekat dengan kursor, tetangganya ikut terangkat sedikit.
                let pull = if near { (1.0 - (mx - cx).abs() as f32 / (cell as f32 * 1.5)).max(0.0) } else { 0.0 };
                let [z, ..] = self.glide(DOCK + i as u32, [(pull * pull * 100.0) as i32, 0, 0, 0]);
                let z = z as f32 / 100.0;
                let d = s(50) + (s(14) as f32 * z) as i32;
                let bottom = dock.top + s(66) - (s(7) as f32 * z) as i32;
                let tile = rect(cx - d / 2, bottom - d, d, d);
                let tile = if self.pressed == Some(h) { inset(&tile, s(2)) } else { tile };
                c.glass(&tile, d * 3 / 10, &Glass { top: 0x36ff_ffff, bottom: 0x18ff_ffff, rim: 0x80ff_ffff, rim2: 0x20ff_ffff, shade: 0x1000_0000, lift: s(1) + (s(1) as f32 * z) as i32 });
                self.lit(&c, &tile, d * 3 / 10, h);
                let q = d * 28 / 50;
                self.mark_badge(&c, e, cx - q / 2, tile.top + (tile.bottom - tile.top - q) / 2, q);
                c.text(name, &rect(x + s(3), dock.top + s(72), cell - s(6), s(20)), &self.fonts.small, k.text, CENTER);
                self.hits.push((rect(x, dock.top + s(6), cell, s(90)), h));
            }
        }
    }

    // ---- pengaturan ----

    fn paint_settings(&mut self, buf: &Surface) {
        let c = Canvas::new(buf.dc);
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let area = self.content;
        let ac = self.ac();

        let wide = area.right >= s(820);
        let nw = if wide { s(212) } else { s(60) };
        let x = s(20) + nw + s(32);
        let w = (area.right - x - s(26)).clamp(s(200), s(860));
        let sec = self.section.min(SECTIONS.len() - 1);
        let (title, sub, _) = SECTIONS[sec];
        let y0 = area.top + s(20) - self.scroll;

        self.hero(&c, rect(x, y0, w, s(104)), tr(title), tr(sub));
        // Semua baris berbagi satu lembar kaca. Tingginya meregang sendiri saat isinya berubah.
        let y1 = y0 + s(104);
        let [sheet_h, ..] = self.glide(SHEET, [self.fx.sheet_h.get(), 0, 0, 0]);
        if sheet_h > 0 {
            self.sheet(&c, &rect(x, y1, w, sheet_h));
        }
        self.fx.first.set(true);
        let mut y = y1 + s(5) + self.rise();
        let rh = s(66);
        let gap = 0;
        let right = x + w - s(18);
        let row = move |y: i32| rect(x, y, w, rh);

        match sec {
            0 => {
                y += self.theme_card(&c, x, y, w) + gap;
                // galeri wallpaper
                let cols = if w >= s(560) { 3 } else { 2 };
                let tw = (w - s(36) - s(8) - (cols - 1) * s(14)) / cols;
                let th = tw * 9 / 16;
                let count = scene::NAMES.len() as i32 + 1;
                let rows = (count + cols - 1) / cols;
                let card = rect(x, y, w, s(60) + rows * (th + s(38)));
                self.hairline(&c, x + s(22), x + w - s(22), y);
                c.text(tr("Wallpaper home page"), &rect(x + s(22), y + s(12), w - s(44), s(34)), &self.fonts.title, k.text, LEFT);
                self.make_thumbs(tw, th);
                let own = self.set.wallpaper.strip_prefix("file:").map(str::to_string);
                if own.is_some() && self.own_thumb.as_ref().is_none_or(|(n, t)| Some(n) != own.as_ref() || t.w != tw) {
                    let sf = Surface::new(buf.dc, tw, th);
                    let name = own.clone().unwrap_or_default();
                    if let Some(i) = Image::from_file(&self.dir.join(&name)) {
                        Canvas::hq(sf.dc).cover(&i, tw, th);
                    }
                    self.own_thumb = Frost::grab(sf.dc, 0, 0, tw, th, 1, 0, None).map(|f| (name, f));
                }
                for i in 0..count {
                    let tx = x + s(22) + (i % cols) * (tw + s(14));
                    let ty = y + s(56) + (i / cols) * (th + s(38));
                    self.wall_tile(&c, rect(tx, ty, tw, th), i as usize);
                }
                y = card.bottom + gap;

                self.mode_row(&c, row(y));
                y += rh + gap;
                self.toggle_row(&c, row(y), "\u{E73F}", "Tampilan ringkas", "Bar tab dan toolbar lebih pendek, halaman lebih luas", 10);
                y += rh + gap;
                self.button_row(&c, row(y), "\u{E90F}", "Tombol toolbar", "Pilih tombol yang tampil, atau klik kanan di toolbar", "Atur", 11, false);
                y += rh + gap;
                self.button_row(&c, row(y), "\u{E80F}", "Halaman awal", "Pilih yang tampil: jam, sapaan, bookmark, dan tombol", "Atur", 12, false);
                y += rh + gap;
                self.toggle_row(&c, row(y), "\u{E734}", "Bar bookmark", "Deretan bookmark di bawah kotak alamat", 1);
                y += rh + gap;
                if self.set.bookmark_bar {
                    self.toggle_row(&c, row(y), "\u{E80F}", "Bar bookmark hanya di tab baru", "Disembunyikan saat membuka situs", 8);
                    y += rh + gap;
                }
                self.toggle_row(&c, row(y), "\u{E8FD}", "Tab vertikal", "Tab berjajar ke bawah di sisi kiri. Ctrl+Shift+,", 5);
                y += rh + gap;
                if self.set.side_tabs {
                    self.toggle_row(&c, row(y), "\u{E89F}", "Tab vertikal ringkas", "Hanya ikon, melebar saat disentuh kursor", 9);
                    y += rh + gap;
                }
            }
            1 => {
                self.toggle_row(&c, row(y), "\u{ECAD}", "Kawah Hidup", "Lava di wallpaper Kawah membesar saat memori naik, langitnya ikut jam", 3);
                y += rh + gap;
                let labels = ["5 menit", "10 menit", "30 menit", "1 jam"];
                let l = self.probe(&c, right, &labels);
                self.row_card(&c, row(y), "\u{E916}", "Tab Bara: waktu hangus", "Tab privat yang menutup dirinya sendiri", l, 0.0);
                let sel = BURNS.iter().position(|v| *v == self.set.burn_min).unwrap_or(1);
                self.segments(&c, right, y + rh / 2, &labels, sel, BURN);
                y += rh + gap;
                self.button_row(&c, row(y), "\u{E710}", "Buka Tab Bara", "Riwayat dan cookie-nya ikut hangus. Ctrl+Shift+E", "Nyalakan", 4, true);
                y += rh + gap;
                self.button_row(&c, row(y), "\u{E708}", "Padamkan", "Tidurkan semua tab lain sekarang, tanpa menutupnya", "Padamkan", 5, true);
                y += rh + gap;
            }
            2 => {
                let total = self.mem_total();
                let card = rect(x, y, w, s(132));
                self.fx.first.set(false);
                let ring = rect(x + s(24), y + s(20), s(92), s(92));
                c.arc(&ring, s(9), if self.dark { 0x24ff_ffff } else { 0x201b_2430 }, 0.0, 360.0);
                c.arc(&ring, s(9), op(ac), -90.0, (360.0 * self.heat()).max(4.0));
                c.text(&format!("{:.0}%", self.heat() * 100.0), &ring, &self.fonts.bold, k.text, CENTER);
                c.text(&format!("{total} MB"), &rect(x + s(140), y + s(24), w - s(320), s(40)), &self.fonts.head, k.text, LEFT);
                let asleep = self.tabs.iter().filter(|t| t.view.as_ref().is_some_and(|v| v.suspended)).count();
                let unloaded = self.tabs.iter().filter(|t| t.page == Page::Web && t.view.is_none()).count();
                let own = self.mem.first().map_or(0.0, |m| m.1 as f64 / 1048576.0);
                c.text(&trf("Aplikasi Lavaro {} MB, sisanya mesin web", &[&format!("{own:.1}")]), &rect(x + s(140), y + s(64), w - s(320), s(22)), &self.fonts.ui, k.dim, LEFT);
                c.text(&trf("{} tab tidur  ·  {} tab belum dimuat", &[&asleep, &unloaded]), &rect(x + s(140), y + s(86), w - s(320), s(22)), &self.fonts.ui, k.dim, LEFT);
                self.pill(&c, rect(right - s(132), y + s(48), s(132), s(38)), "\u{E950}", "Rincian", Hit::Set(BUTTON, 2), false);
                y = card.bottom + gap;
                self.limit_row(&c, row(y));
                y += rh + gap;
                let labels = ["15 dtk", "30 dtk", "1 mnt", "5 mnt"];
                let l = self.probe(&c, right, &labels);
                self.row_card(&c, row(y), "\u{E708}", "Tidurkan tab", "Kecuali yang bersuara atau mengunduh", l, 0.0);
                let sel = SLEEPS.iter().position(|v| *v == self.set.sleep_secs).unwrap_or(1);
                self.segments(&c, right, y + rh / 2, &labels, sel, SLEEP);
                y += rh + gap;
                let labels = ["Tidak", "5 mnt", "15 mnt", "30 mnt"];
                let l = self.probe(&c, right, &labels);
                self.row_card(&c, row(y), "\u{E74D}", "Lepas dari memori", "Paling hemat, tapi isian formulir hilang", l, 0.0);
                let sel = DISCARDS.iter().position(|v| *v == self.set.discard_min).unwrap_or(0);
                self.segments(&c, right, y + rh / 2, &labels, sel, DISCARD);
                y += rh + gap;
                self.button_row(&c, row(y), "\u{E706}", "Situs yang tidak ditidurkan", "Tetap jalan di belakang, misalnya musik atau obrolan", "Tambah", 13, false);
                y += rh + gap;
                for (i, d) in self.set.awake.clone().iter().enumerate() {
                    let r = rect(x + s(24), y, w - s(24), s(44));
                    if r.bottom > area.top && r.top < area.bottom {
                        self.hairline(&c, x + s(64), right, y);
                        c.text(d, &RECT { left: r.left + s(40), right: right - s(44), ..r }, &self.fonts.ui, k.text, LEFT);
                        self.button(&c, rect(right - s(34), y + s(5), s(34), s(34)), "\u{E74D}", Hit::Set(UNWAKE, i as u8), true, Some(k.dim));
                    }
                    y += s(44) + gap;
                }
                self.toggle_row(&c, row(y), "\u{EDA2}", "Kurangi penulisan ke SSD", "Cache web hanya di memori. Halaman yang pernah dibuka bisa dimuat lebih lama", 6);
                y += rh + gap;
            }
            3 => {
                let n = engine::BLOCK_COUNT.get();
                self.toggle_row(&c, row(y), "\u{EA18}", "Blokir iklan dan pelacak", &trf("{} permintaan diblokir sejak Lavaro dibuka", &[&n]), 0);
                y += rh + gap;
                self.button_row(&c, row(y), "\u{E81C}", "Riwayat", &trf("{} halaman tersimpan di komputer ini", &[&self.history.len()]), "Hapus riwayat", 0, false);
                y += rh + gap;
                self.button_row(&c, row(y), "\u{E894}", "Cookie, cache, dan data situs", "Kamu akan keluar dari semua akun di Lavaro", "Hapus data", 1, false);
                y += rh + gap;
            }
            4 => {
                self.pick_row(&c, row(y), "\u{F2B7}", "Bahasa", "Bahasa halaman web ikut berubah setelah Lavaro dibuka ulang", &lang::LANGS.map(|l| l.0), self.set.lang, LANG);
                y += rh + gap;
                self.pick_row(&c, row(y), "\u{E721}", "Mesin pencari", "Dipakai saat ketikan bukan alamat", &ENGINES.map(|e| e.0), self.set.engine, ENGINE);
                y += rh + gap;
                self.toggle_row(&c, row(y), "\u{E81C}", "Pulihkan tab saat Lavaro dibuka", "Halaman baru dimuat ketika tabnya diklik", 2);
                y += rh + gap;
                if crate::store::package().is_none() {
                    if self.is_default {
                        self.row_card(&c, row(y), "\u{E73E}", "Browser default", "Tautan dari aplikasi lain dibuka di Lavaro", right, 0.0);
                    } else {
                        self.button_row(&c, row(y), "\u{E774}", "Browser default", "Buka pengaturan Windows, lalu pilih Lavaro", "Jadikan default", 8, false);
                    }
                    y += rh + gap;
                }
                self.button_row(&c, row(y), "\u{E8B5}", "Impor bookmark dan riwayat", "Dari browser lain di komputer ini, atau dari berkas HTML", "Impor", 9, false);
                y += rh + gap;
                self.button_row(&c, row(y), "\u{EDE1}", "Ekspor bookmark", "Berkas HTML yang bisa dibuka browser lain", "Ekspor", 10, false);
                y += rh + gap;
                let dir = self.dir.display().to_string();
                self.button_row(&c, row(y), "\u{E8B7}", "Folder data", &dir, "Buka folder", 3, false);
                y += rh + gap;
            }
            5 => {
                const KEYS: [(&str, &str); 16] = [
                    ("Tab baru", "Ctrl+T"), ("Tab Bara", "Ctrl+Shift+E"), ("Tutup tab", "Ctrl+W"),
                    ("Buka lagi tab tertutup", "Ctrl+Shift+T"), ("Pindah tab", "Ctrl+Tab"), ("Kotak alamat", "Ctrl+L"),
                    ("Bookmark halaman", "Ctrl+D"), ("Riwayat", "Ctrl+H"), ("Unduhan", "Ctrl+J"), ("Cari di halaman", "Ctrl+F"),
                    ("Jendela privat", "Ctrl+Shift+N"), ("Muat ulang", "F5"), ("Layar penuh", "F11"), ("Home page", "Alt+Home"),
                    ("Video di jendela kecil", "Alt+P"), ("Tab vertikal", "Ctrl+Shift+,"),
                ];
                let cols = if w >= s(620) { 2 } else { 1 };
                let cw = (w - (cols - 1) * gap) / cols;
                for (i, (name, keys)) in KEYS.iter().enumerate() {
                    let r = rect(x + (i as i32 % cols) * (cw + gap), y + (i as i32 / cols) * s(58), cw, s(50));
                    if i as i32 >= cols {
                        c.shade(&rect(r.left + s(18), r.top - s(4), cw - s(36), 1), if self.dark { 0x14ff_ffff } else { 0x141b_2430 });
                    }
                    let mut kx = r.right - s(18);
                    for key in keys.split('+').rev() {
                        let kw = (c.text_width(key, &self.fonts.semi) + s(18)).max(s(30));
                        let kr = rect(kx - kw, r.top + s(11), kw, s(27));
                        self.slab(&c, &kr, s(8), 1.0);
                        c.text(key, &kr, &self.fonts.semi, k.text, CENTER);
                        kx -= kw + s(6);
                    }
                    c.text(tr(name), &RECT { left: r.left + s(18), top: r.top, right: kx, bottom: r.bottom }, &self.fonts.bold, k.text, LEFT);
                }
                y += (KEYS.len() as i32 + cols - 1) / cols * s(58);
            }
            6 => {
                self.account_card(&c, rect(x, y, w, s(104)));
                y += s(104) + gap;
                self.row_card(&c, row(y), "\u{EA18}", "Privasi akun", "Hanya nama, email, dan foto yang disimpan, di komputer ini saja", right, 0.0);
                y += rh + gap;
                self.button_row(&c, row(y), "\u{E8B5}", "Impor dari Chrome atau browser lain", "Bookmark dan riwayat dari profil di komputer ini", "Impor", 9, true);
                y += rh + gap;
                self.toggle_row(&c, row(y), "\u{E753}", "Sinkron antarperangkat (opsional)", "Menyalin bookmark, riwayat, dan pengaturan ke Google Drive milikmu", 7);
                y += rh + gap;
            }
            7 => y = self.paint_dns(&c, x, y, w),
            _ => {
                let card = rect(x, y, w, s(250));
                self.fx.first.set(false);
                let cx = x + w / 2;
                c.logo(cx - s(46), y + s(24), s(92));
                c.text("Lavaro", &rect(x, y + s(126), w, s(40)), &self.fonts.head, k.text, CENTER);
                c.text(&trf("Versi {}", &[&env!("CARGO_PKG_VERSION")]), &rect(x, y + s(166), w, s(24)), &self.fonts.bold, k.text, CENTER);
                let e = trf("Aplikasi ditulis dengan Rust  ·  Mesin web: WebView2 {}", &[&engine::version()]);
                c.text(&e, &rect(x + s(16), y + s(196), w - s(32), s(24)), &self.fonts.ui, k.dim, CENTER);
                y = card.bottom + gap;
                if crate::store::package().is_none() && crate::update::source().is_some() {
                    self.toggle_row(&c, row(y), "\u{E895}", "Beri tahu versi baru", "Lavaro menanyakan rilis terbaru ke GitHub", 4);
                    y += rh + gap;
                }
                self.button_row(&c, row(y), "\u{E8A5}", "Lisensi", "Lisensi Lavaro dan komponen di dalamnya", "Buka", 14, false);
                y += rh + gap;
                self.button_row(&c, row(y), "\u{E768}", "Putar ulang sambutan", "Animasi pembuka dan pilihan awal", "Putar", 6, false);
                y += rh + gap;
            }
        }
        let sheet_h = y - y1 - self.rise() + s(5);
        if self.fx.sheet_h.replace(sheet_h) != sheet_h {
            post(Ev::Anim);
        }
        let max = (y - self.rise() + self.scroll + s(20) - area.bottom).max(0);
        self.scroll_max = max;
        self.page_veil(buf.dc, &RECT { left: x - s(8), top: 0, ..area });

        // Daftar bagian: kapsul kaca di kiri, dengan lempeng yang meluncur ke bagian yang dibuka.
        // Di jendela pendek jaraknya dirapatkan supaya semua menu tetap terlihat.
        let n = SECTIONS.len() as i32;
        let room = area.bottom - area.top - s(40);
        let step = ((room - s(14)) / n).clamp(s(20), s(46));
        let nav = rect(s(20), area.top + s(20), nw, step * n + s(14));
        self.sheet(&c, &nav);
        let ih = step - s(4).min(step / 8);
        let at = |i: i32| nav.top + s(8) + i * step;
        let [gy, ..] = self.glide(NAV_SLAB, [at(sec as i32), 0, 0, 0]);
        let slab = rect(nav.left + s(8), gy, nw - s(16), ih);
        self.slab(&c, &slab, ih.min(s(32)) / 2, 1.0);
        for (i, (name, _, g)) in SECTIONS.iter().enumerate() {
            let hit = Hit::Nav(i);
            let r = rect(nav.left + s(8), at(i as i32), nw - s(16), ih);
            let v = self.glow(hit);
            let on = i == sec;
            self.lit(&c, &r, ih.min(s(32)) / 2, hit);
            let fg = if on { k.text } else { lerp(k.dim, k.text, v) };
            c.text(g, &rect(r.left + s(11), r.top, s(22), ih), &self.fonts.icon, fg, CENTER);
            if wide {
                c.text(tr(name), &rect(r.left + s(44), r.top, nw - s(66), ih), if on { &self.fonts.semi } else { &self.fonts.ui }, fg, LEFT);
            }
            self.hits.push((r, hit));
        }
    }

    /// Kepala halaman: judul besar dan keterangan, tanpa kotak.
    pub(super) fn hero(&self, c: &Canvas, r: RECT, title: &str, sub: &str) {
        let s = |v: i32| self.s(v);
        let k = self.col();
        let w = r.right - r.left - s(200);
        c.text(title, &rect(r.left + s(4), r.top + s(20), w, s(44)), &self.fonts.head, k.text, LEFT);
        c.text(sub, &rect(r.left + s(5), r.top + s(64), w, s(24)), &self.fonts.ui, k.dim, LEFT);
    }

    /// Lembar untuk daftar yang masih kosong.
    pub(super) fn empty(&self, c: &Canvas, r: RECT, glyph: &str, text: &str) {
        let s = |v: i32| self.s(v);
        self.sheet(c, &r);
        c.text(glyph, &rect(r.left, r.top + s(34), r.right - r.left, s(48)), &self.fonts.big, self.col().dim, CENTER);
        c.text(text, &rect(r.left + s(16), r.top + s(94), r.right - r.left - s(32), s(32)), &self.fonts.bold, self.col().text, CENTER);
    }

    /// Gambar kecil semua tema, dibuat ulang bila ukurannya berubah.
    pub(super) fn make_thumbs(&mut self, w: i32, h: i32) {
        if self.thumbs.first().is_none_or(|t| t.w != w || t.h != h) {
            self.thumbs = (0..scene::NAMES.len()).filter_map(|i| Frost::from_pixels(scene::render(i, 0.5, 3, w as usize, h as usize), w, h, 1)).collect();
        }
    }

    /// Satu kotak wallpaper; indeks setelah tema terakhir berarti gambar sendiri.
    pub(super) fn wall_tile(&mut self, c: &Canvas, r: RECT, i: usize) {
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let ac = self.ac();
        let hit = Hit::Set(WALL, i as u8);
        let last = i == scene::NAMES.len();
        let own = self.set.wallpaper.starts_with("file:");
        let on = if last { own } else { self.set.wallpaper == format!("tema:{i}") };
        let g = self.glow(hit);
        let rad = s(14);
        let pic = if last { self.own_thumb.as_ref().filter(|_| own).map(|t| &t.1) } else { self.thumbs.get(i) };
        match pic {
            Some(f) => c.frost(&r, rad, f, r.left, r.top),
            None => {
                self.well(c, &r, rad);
                c.text("\u{E710}", &r, &self.fonts.big, lerp(k.dim, k.text, g), CENTER);
            }
        }
        // Lapisan kaca di atas gambarnya.
        c.round_down(&RECT { bottom: (r.top + r.bottom) / 2, ..r }, rad, 0x24ff_ffff, 0x00ff_ffff);
        c.ring(&r, rad, 1, 0x40ff_ffff);
        self.lit(c, &r, rad, hit);
        if on {
            c.ring(&inset(&r, -s(4)), s(18), s(2), op(ac));
            let b = rect(r.right - s(32), r.top + s(8), s(24), s(24));
            c.round(&b, s(12), op(ac));
            c.text("\u{E73E}", &b, &self.fonts.tiny, ink(ac), CENTER);
        }
        let name = if last { "Gambar sendiri" } else { scene::NAMES[i] };
        c.text(tr(name), &rect(r.left + s(4), r.bottom + s(6), r.right - r.left - s(8), s(24)), &self.fonts.semi, if on { k.text } else { lerp(k.dim, k.text, g) }, LEFT);
        self.hits.push((RECT { bottom: r.bottom + s(28), ..r }, hit));
    }

    pub(super) fn accent_row(&mut self, c: &Canvas, r: RECT) {
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let left = r.right - s(14) - THEMES.len() as i32 * s(37);
        self.row_card(c, r, "\u{E771}", "Tema", THEMES[self.set.accent.min(THEMES.len() - 1)].0, left, 0.0);
        for i in 0..THEMES.len() {
            let hit = Hit::Set(ACCENT, i as u8);
            let d = rect(left + i as i32 * s(37) + s(5), (r.top + r.bottom - s(28)) / 2, s(28), s(28));
            let a = accent(i, self.dark);
            let on = self.set.accent == i;
            if on {
                c.ring(&inset(&d, -s(3)), s(17), s(2), op(a));
            }
            self.bead(c, &inset(&d, s(2) - (self.glow(hit) * s(2) as f32) as i32), a);
            if on {
                c.text("\u{E73E}", &d, &self.fonts.tiny, ink(a), CENTER);
            }
            self.hits.push((d, hit));
        }
    }

    /// Pilihan tema sebagai keping kaca di atas latarnya sendiri. Mengembalikan tinggi bagiannya.
    fn theme_card(&mut self, c: &Canvas, x: i32, y: i32, w: i32) -> i32 {
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let n = THEMES.len() as i32;
        let cols = if w >= s(700) { 6 } else if w >= s(460) { 4 } else { 3 };
        let tw = (w - s(44) - (cols - 1) * s(12)) / cols;
        let th = s(66);
        let h = s(56) + (n + cols - 1) / cols * (th + s(34)) + s(4);
        self.fx.first.set(false);
        c.text(tr("Tema"), &rect(x + s(22), y + s(12), w - s(44), s(34)), &self.fonts.title, k.text, LEFT);
        for (i, t) in THEMES.iter().enumerate() {
            let r = rect(x + s(22) + (i as i32 % cols) * (tw + s(12)), y + s(54) + (i as i32 / cols) * (th + s(34)), tw, th);
            let hit = Hit::Set(ACCENT, i as u8);
            let on = self.set.accent == i;
            let m = colors(i, self.dark, self.black());
            let at = |x: f32, y: f32| {
                let v = wash(&m, i, self.dark, false, x, y);
                op((v[0] as u32) << 16 | (v[1] as u32) << 8 | v[2] as u32)
            };
            let a = accent(i, self.dark);
            let rad = s(16);
            if self.black() {
                c.round(&r, rad, op(0));
            } else {
                c.round2(&r, rad, at(0.1, 0.8), at(0.95, 0.0));
            }
            c.ring(&r, rad, 1, if self.dark { 0x30ff_ffff } else { 0x241b_2430 });
            let bar = rect(r.left + s(12), r.top + s(20), tw - s(24), s(26));
            c.glass(&bar, s(13), &slab_glass(self.dark, s(1)));
            self.bead(c, &rect(bar.left + s(6), bar.top + s(6), s(14), s(14)), a);
            c.round(&rect(bar.left + s(28), bar.top + s(11), (tw - s(70)).max(s(8)), s(4)), s(2), 0x80 << 24 | m.text);
            self.lit(c, &r, rad, hit);
            if on {
                c.ring(&inset(&r, -s(4)), s(20), s(2), op(a));
            }
            c.text(tr(t.0), &rect(r.left, r.bottom + s(6), tw, s(20)), &self.fonts.semi, if on { k.text } else { k.dim }, CENTER);
            self.hits.push((r, hit));
        }
        h
    }

    // ---- DNS ----

    /// Alamat DoH yang dipilih; kosong berarti ikut sistem.
    pub(super) fn dns_url(&self) -> String {
        match self.set.dns {
            0 => String::new(),
            i if i < DNS.len() - 1 => DNS[i].2.into(),
            _ => self.set.dns_own.clone(),
        }
    }

    fn pick_dns(&mut self, i: usize) {
        let own = DNS.len() - 1;
        if i >= own && (self.set.dns_own.is_empty() || self.set.dns == own) {
            // Alamatnya diketik di kotak alamat, satu-satunya kotak ketik di Lavaro.
            self.set_edit("dns:https://");
            self.typed = true;
            unsafe {
                let _ = SetFocus(Some(self.edit));
                SendMessageW(self.edit, 0x00B1, Some(WPARAM(99)), Some(LPARAM(99))); // EM_SETSEL: kursor di ujung
            }
            return;
        }
        self.set.dns = i.min(own);
    }

    /// Tangani ketikan "dns:https://…". Benar bila itu memang perintah DNS.
    pub(super) fn typed_dns(&mut self, t: &str) -> bool {
        let Some(v) = t.trim().strip_prefix("dns:") else { return false };
        match store::doh_url(v) {
            Some(u) => {
                self.set.dns_own = u;
                self.set.dns = DNS.len() - 1;
                self.save_settings();
            }
            None => self.modals.push(Modal::Msg(tr("Alamat DNS harus berupa server DoH, contohnya dns:https://dns.google/dns-query").into())),
        }
        self.typed = false;
        self.shown_url.1 = "\0".into();
        self.section = 7;
        self.open_page(Page::Settings);
        true
    }

    fn paint_dns(&mut self, c: &Canvas, x: i32, mut y: i32, w: i32) -> i32 {
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let ac = self.ac();
        for (i, d) in DNS.iter().enumerate() {
            let r = rect(x, y, w, s(58));
            let hit = Hit::Set(DNSKEY, i as u8);
            let on = self.set.dns == i;
            let g = self.glow(hit);
            let sub = if i + 1 < DNS.len() { tr(d.1) } else if self.set.dns_own.is_empty() { tr("Server DoH pilihanmu") } else { host_of(&self.set.dns_own) };
            let sub = sub.to_string();
            self.hairline(c, x + s(64), r.right - s(18), y);
            if g > 0.0 {
                self.shine(c, &inset(&r, s(4)), s(16), self.fx.mouse.0 - self.fx.org.get().0, self.fx.mouse.1 - self.fx.org.get().1, g * 0.8);
            }
            // Pilihan tunggal: bulatan kaca, terisi aksen bila dipilih.
            let b = rect(x + s(23), y + s(18), s(22), s(22));
            self.well(c, &b, s(11));
            if on {
                self.bead(c, &inset(&b, s(4)), ac);
                c.ring(&b, s(11), s(2), op(ac));
            }
            c.text(tr(d.0), &rect(x + s(64), y + s(8), w - s(90), s(24)), &self.fonts.bold, k.text, LEFT);
            c.text(&sub, &rect(x + s(64), y + s(29), w - s(90), s(20)), &self.fonts.small, k.dim, LEFT);
            self.hits.push((r, hit));
            y += s(58);
        }
        let r = rect(x, y, w, s(66));
        if self.env.is_some() && engine::dns_active() != self.dns_url() {
            self.button_row(c, r, "\u{E72C}", "Terapkan sekarang", "Semua halaman yang terbuka akan dimuat ulang", "Terapkan", 7, true);
        } else {
            let safe = if self.set.dns == 0 { "DNS Windows kamu tidak diubah" } else { "Terenkripsi untuk halaman web. Ikon bookmark dan pembaruan memakai DNS Windows" };
            let t = if self.set.dns == 0 { "DNS bawaan sistem dipakai" } else { "DNS pilihanmu dipakai" };
            self.row_card(c, r, "\u{E72E}", t, safe, r.right - s(18), 0.0);
        }
        y + s(66)
    }

    // ---- halaman galat ----

    fn paint_error(&mut self, c: &Canvas, title: &str, sub: &str) {
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let a = self.content;
        let w = s(560).min(a.right - s(40));
        let x = (a.right - w) / 2;
        let y = ((a.top + a.bottom) / 2 - s(140)).max(a.top + s(16)) + self.rise();
        self.sheet(c, &rect(x, y, w, s(252)));
        let (l, iw) = (x + s(30), w - s(60));
        c.text("\u{E7BA}", &rect(l, y + s(30), s(32), s(32)), &self.fonts.big, self.ac(), LEFT);
        c.text(tr(title), &rect(l, y + s(72), iw, s(40)), &self.fonts.head, k.text, LEFT);
        let host = host_of(&self.tabs[self.active].url).to_string();
        c.text(&host, &rect(l + s(1), y + s(112), iw, s(22)), &self.fonts.semi, k.text, LEFT);
        c.text(tr(sub), &rect(l + s(1), y + s(134), iw, s(22)), &self.fonts.ui, k.dim, LEFT);
        let bw = c.text_width(tr("Coba lagi"), &self.fonts.semi) + s(66);
        let dw = c.text_width(tr("Pilih DNS"), &self.fonts.semi) + s(66);
        self.pill(c, rect(l, y + s(182), bw, s(40)), "\u{E72C}", "Coba lagi", Hit::Reload, true);
        self.pill(c, rect(l + bw + s(10), y + s(182), dw, s(40)), "\u{E774}", "Pilih DNS", Hit::PickDns, false);
    }

    pub(super) fn mode_row(&mut self, c: &Canvas, r: RECT) {
        let sel = self.set.mode.min(3) as usize;
        self.pick_row(c, r, "\u{E706}", "Mode warna", "Otomatis mengikuti Windows. AMOLED memakai hitam pekat", &["Otomatis", "Gelap", "Terang", "AMOLED"], sel, MODE);
    }

    pub(super) fn limit_row(&mut self, c: &Canvas, r: RECT) {
        let sel = LIMITS.iter().position(|v| *v == self.set.mem_limit).unwrap_or(2);
        self.pick_row(c, r, "\u{EC4A}", "Batas memori", "Lewat batas, tab lain langsung ditidurkan", &["Mati", "500 MB", "800 MB", "1.5 GB"], sel, LIMIT);
    }

    /// Baris dengan pilihan bersegmen di kanan.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn pick_row(&mut self, c: &Canvas, r: RECT, glyph: &str, title: &str, sub: &str, labels: &[&str], sel: usize, key: u8) {
        let right = r.right - self.s(18);
        let l = self.probe(c, right, labels);
        self.row_card(c, r, glyph, title, sub, l, 0.0);
        self.segments(c, right, (r.top + r.bottom) / 2, labels, sel, key);
    }

    /// Tepi kiri pilihan bersegmen tanpa menggambarnya.
    pub(super) fn probe(&self, c: &Canvas, right: i32, labels: &[&str]) -> i32 {
        right - self.s(8) - labels.iter().map(|l| c.text_width(tr(l), &self.fonts.semi) + self.s(26)).sum::<i32>()
    }

    pub(super) fn toggle_row(&mut self, c: &Canvas, r: RECT, glyph: &str, title: &str, sub: &str, i: usize) {
        let hit = Hit::Set(TOGGLE, i as u8);
        let right = r.right - self.s(18);
        self.row_card(c, r, glyph, title, sub, right - self.s(50), self.glow(hit));
        self.lit(c, &inset(&r, self.s(4)), self.s(16), hit);
        self.toggle(c, right, (r.top + r.bottom) / 2, i);
        self.hits.push((r, hit));
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn button_row(&mut self, c: &Canvas, r: RECT, glyph: &str, title: &str, sub: &str, label: &str, id: u8, main: bool) {
        let bw = c.text_width(tr(label), &self.fonts.semi) + self.s(40);
        let right = r.right - self.s(18);
        self.row_card(c, r, glyph, title, sub, right - bw, 0.0);
        let cy = (r.top + r.bottom) / 2;
        self.pill(c, rect(right - bw, cy - self.s(18), bw, self.s(36)), "", label, Hit::Set(BUTTON, id), main);
    }

    fn toggle_drive(&mut self) {
        self.set.drive_sync = !self.set.drive_sync;
        if !self.set.drive_sync {
            self.forget_sync(); // izin Drive ikut dihapus dari komputer ini
        } else if self.refresh.is_some() {
            self.start_sync();
        } else {
            let m = if self.account.is_some() { "Keluar dari akun lalu masuk lagi, supaya Google menanyakan izin Drive." } else { "Sinkron mulai setelah kamu masuk dengan Google." };
            self.modals.push(Modal::Msg(tr(m).into()));
        }
    }

    pub(super) fn set_option(&mut self, key: u8, v: u8) {
        let i = v as usize;
        match key {
            WALL if i < scene::NAMES.len() => self.handle(Ev::Wallpaper(format!("tema:{i}"))),
            WALL => self.modals.push(Modal::PickImage),
            ACCENT => {
                self.set.accent = i.min(THEMES.len() - 1);
                self.apply_mode();
            }
            UNWAKE if i < self.set.awake.len() => {
                self.set.awake.remove(i);
            }
            UNWAKE => {}
            DNSKEY => self.pick_dns(i),
            MODE => {
                self.set.mode = v;
                self.apply_mode();
            }
            SLEEP => self.set.sleep_secs = SLEEPS[i.min(3)],
            DISCARD => self.set.discard_min = DISCARDS[i.min(3)],
            LIMIT => self.set.mem_limit = LIMITS[i.min(3)],
            BURN => self.set.burn_min = BURNS[i.min(3)],
            LANG => {
                self.set.lang = i.min(lang::LANGS.len() - 1);
                lang::set(self.set.lang);
            }
            ENGINE => self.set.engine = i.min(ENGINES.len() - 1),
            TOGGLE => match i {
                0 => {
                    self.set.adblock = !self.set.adblock;
                    engine::ADBLOCK.set(self.set.adblock);
                }
                1 => self.set.bookmark_bar = !self.set.bookmark_bar,
                2 => self.set.restore = !self.set.restore,
                3 => self.set.live_wall = !self.set.live_wall,
                5 => self.set.side_tabs = !self.set.side_tabs,
                8 => self.set.bar_home = !self.set.bar_home,
                9 => self.set.side_slim = !self.set.side_slim,
                10 => self.set.compact = !self.set.compact,
                7 => self.toggle_drive(),
                6 => {
                    self.set.ram_cache = !self.set.ram_cache;
                    if self.env.is_some() && self.set.ram_cache != self.lean {
                        self.modals.push(Modal::AskEngineRestart);
                    }
                }
                _ => self.set.updates = !self.set.updates,
            },
            _ => match i {
                0 => self.modals.push(Modal::ConfirmClearHistory),
                1 => self.modals.push(Modal::ConfirmClearData),
                2 => self.open_page(Page::Memory),
                3 => {
                    let _ = std::process::Command::new("explorer.exe").arg(&self.dir).spawn();
                }
                14 => {
                    let file = self.dir.join("LISENSI.txt");
                    let text = concat!(include_str!("../LICENSE"), "\n\n", include_str!("../THIRD-PARTY-NOTICES.txt"));
                    if std::fs::write(&file, text).is_ok() {
                        let _ = std::process::Command::new("explorer.exe").arg(&file).spawn();
                    }
                }
                4 => self.command(Cmd::Burn),
                6 => self.intro_start(),
                7 => self.restart_engine(),
                8 => {
                    if let Err(e) = crate::shell::ask_default() {
                        self.modals.push(Modal::Msg(format!("{}\n\n{e}", tr("Pengaturan Windows tidak bisa dibuka."))));
                    }
                }
                9 => self.modals.push(Modal::ImportMenu),
                11 => self.modals.push(Modal::ToolMenu),
                12 => self.modals.push(Modal::HomeMenu),
                13 => self.open_name(AWAKE_NEW, ""),
                10 => self.modals.push(Modal::ExportMarks),
                _ => self.handle(Ev::Douse),
            },
        }
        if key != BUTTON {
            self.save_settings();
        }
    }

    // ---- riwayat, bookmark, memori ----

    fn paint_list(&mut self, buf: &Surface) {
        let c = Canvas::new(buf.dc);
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let area = self.content;
        let ac = self.ac();
        let page = self.tabs[self.active].page;
        let w = s(860).min(area.right - s(40));
        let x = (area.right - w) / 2;
        let rh = s(64);
        let n = self.row_count();
        self.scroll_max = (s(150) + n as i32 * rh + s(20) - (area.bottom - area.top)).max(0);
        let y0 = area.top + s(20) - self.scroll + self.rise();
        let hero = rect(x, y0, w, s(104));
        let (glyph, sub) = match page {
            Page::History => ("\u{E81C}", trf("{} kunjungan tersimpan di komputer ini", &[&n])),
            Page::Bookmarks if self.open_dir().is_empty() => ("\u{E735}", trf("{} situs tersimpan", &[&self.marks.len()])),
            Page::Bookmarks => ("\u{E8B7}", trf("{} situs tersimpan", &[&(n - 1)])),
            _ => ("\u{E950}", trf("Total {} MB  ·  diperbarui otomatis", &[&self.mem_total()])),
        };
        let head = match page {
            Page::Bookmarks if !self.open_dir().is_empty() => self.open_dir().to_string(),
            _ => tr(page.info().map_or("", |p| p.2)).to_string(),
        };
        self.hero(&c, hero, &head, &sub);
        let marks = if page == Page::Bookmarks { self.mark_rows() } else { Vec::new() };
        if page == Page::History && n > 0 {
            let bw = c.text_width(tr("Hapus semua"), &self.fonts.semi) + s(62);
            self.pill(&c, rect(hero.right - bw, y0 + s(33), bw, s(38)), "\u{E74D}", "Hapus semua", Hit::ClearHistory, false);
        } else if page == Page::Bookmarks {
            let bw = c.text_width(tr("Tambah"), &self.fonts.semi) + s(62);
            self.pill(&c, rect(hero.right - bw, y0 + s(33), bw, s(38)), "\u{E710}", "Tambah", Hit::AddMark, true);
        }
        let y1 = y0 + s(120);
        if n == 0 {
            let m = if page == Page::History { tr("Belum ada riwayat") } else { tr("Belum ada bookmark. Klik bintang di kotak alamat untuk menambah.") };
            self.empty(&c, rect(x, y1, w, s(160)), glyph, m);
        }
        if n > 0 {
            self.sheet(&c, &rect(x, y1, w, n as i32 * rh + s(2)));
        }
        // Dari tepi atas jendela, bukan dari bawah bar: baris yang lewat terlihat samar di balik kacanya.
        let first = (-y1 / rh).max(0) as usize;
        self.fx.first.set(first == 0);
        for i in first..n {
            let y = y1 + i as i32 * rh;
            if y > area.bottom {
                break;
            }
            let (title, sub, right, del) = self.row(i);
            let r = rect(x, y, w, rh);
            let g = self.glow(Hit::Row(i)).max(self.glow(Hit::RowDel(i)));
            self.hairline(&c, x + s(60), r.right - s(18), y);
            if g > 0.0 && page != Page::Memory {
                self.shine(&c, &inset(&r, s(4)), s(16), self.fx.mouse.0 - self.fx.org.get().0, self.fx.mouse.1 - self.fx.org.get().1, g * 0.8);
                self.lit(&c, &inset(&r, s(4)), s(16), Hit::RowDel(i));
            }
            if page != Page::Memory {
                self.hits.push((r, Hit::Row(i)));
            }
            let cy = (r.top + r.bottom) / 2;
            let mut end = r.right - s(16);
            let mut l = x + s(18);
            if page == Page::Memory {
                self.chip(&c, l, cy, s(34), if i == 0 { "\u{ECAD}" } else { "\u{E950}" });
                l += s(48);
                let max = self.mem.iter().map(|m| m.1).max().unwrap_or(1).max(1);
                let full = s(240).min(w / 3);
                let bar = rect(end - s(84) - full, cy - s(4), full, s(8));
                self.well(&c, &bar, s(4));
                let bw = (full as u64 * self.mem[i].1 / max) as i32;
                c.round(&rect(bar.left, bar.top, bw.max(s(8)), s(8)), s(4), op(ac));
                c.text(&right, &rect(end - s(78), r.top, s(78), r.bottom - r.top), &self.fonts.semi, k.text, RIGHT);
                end = bar.left - s(12);
            } else {
                match marks.get(i) {
                    Some(e) => self.mark_badge(&c, *e, l, cy - s(13), s(26)),
                    None => self.badge(&c, &sub, &title, l, cy - s(13), s(26), self.icons.get(host_of(&sub))),
                }
                l += s(42);
                if del {
                    let d = rect(end - s(32), cy - s(16), s(32), s(32));
                    let v = self.glow(Hit::RowDel(i));
                    if v > 0.0 {
                        c.round(&d, s(16), ((v * 255.0) as u32) << 24 | 0xd6303c);
                    }
                    if g > 0.0 {
                        c.text("\u{E74D}", &d, &self.fonts.icon, lerp(k.dim, 0xffffff, v), CENTER);
                    }
                    self.hits.push((d, Hit::RowDel(i)));
                    end -= s(42);
                }
                if !right.is_empty() {
                    let tw = c.text_width(&right, &self.fonts.small) + s(4);
                    c.text(&right, &rect(end - tw, r.top, tw, r.bottom - r.top), &self.fonts.small, k.dim, RIGHT);
                    end -= tw + s(12);
                }
            }
            let title = if title.is_empty() { &sub } else { &title };
            if sub.is_empty() {
                c.text(title, &RECT { left: l, top: r.top, right: end, bottom: r.bottom }, &self.fonts.bold, k.text, LEFT);
            } else {
                c.text(title, &RECT { left: l, top: cy - s(21), right: end, bottom: cy + s(1) }, &self.fonts.bold, k.text, LEFT);
                c.text(&sub, &RECT { left: l, top: cy, right: end, bottom: cy + s(20) }, &self.fonts.small, k.dim, LEFT);
            }
        }
    }

    pub fn paint_suggest(&self, dc: HDC) {
        let mut r = RECT::default();
        let _ = unsafe { GetClientRect(self.popup, &mut r) };
        let buf = Surface::frame(dc, r.right, r.bottom);
        let k = self.col();
        let c = Canvas::new(buf.dc);
        self.pop_base(&c, &r, self.fx.sugg_back.as_ref());
        let h = self.s(40);
        for (i, b) in self.sugg.iter().enumerate() {
            let y = i as i32 * h;
            if i as i32 == self.sugg_sel {
                self.slab(&c, &rect(self.s(4), y + self.s(3), r.right - self.s(8), h - self.s(6)), self.s(12), 1.0);
            }
            self.badge(&c, &b.url, &b.title, self.s(14), y + self.s(12), self.s(16), self.icons.get(host_of(&b.url)));
            let x = self.s(42);
            let w = r.right - x - self.s(12);
            c.text(&b.title, &rect(x, y + self.s(3), w, self.s(18)), &self.fonts.ui, k.text, LEFT);
            c.text(&b.url, &rect(x, y + self.s(20), w, self.s(16)), &self.fonts.small, k.dim, LEFT);
        }
        drop(c);
        buf.copy_to(dc, 0, 0);
    }

    // ---- menu dan dialog ----

    /// Ubah permintaan menu/dialog menjadi jendela buatan sendiri; sisanya dikembalikan ke antrean.
    pub(super) fn flush_modals(&mut self) {
        for m in std::mem::take(&mut self.modals) {
            let item = |glyph, text: &str, key, ev| Item { look: Look::Row, glyph, text: tr(text).into(), key, on: false, ev };
            let cmd = |glyph, text: &str, key, c| Item { look: Look::Row, glyph, text: tr(text).into(), key, on: false, ev: Some(Ev::Cmd(c)) };
            let sep = || Item { look: Look::Row, glyph: "", text: String::new(), key: "", on: false, ev: None };
            match m {
                Modal::MainMenu => {
                    let asleep = self.tabs.iter().filter(|t| t.view.as_ref().is_some_and(|v| v.suspended)).count();
                    let info = trf("{} MB terpakai  ·  {} tab, {} tidur", &[&self.mem_total(), &self.tabs.len(), &asleep]);
                    let t = &self.tabs[self.active];
                    let zoom = t.view.as_ref().filter(|_| t.page == Page::Web).map(|v| v.zoom_now());
                    let tile = |glyph, text: &str, c| Item { look: Look::Tile, ..cmd(glyph, text, "", c) };
                    let step = |glyph, text: &str, c| Item { look: Look::Zoom, ev: zoom.map(|_| Ev::Cmd(c)), ..item(glyph, text, "", None) };
                    let v = vec![
                        Item { look: Look::Banner, ..item("", &info, "", None) },
                        tile("\u{E710}", "Tab baru", Cmd::NewTab),
                        tile("\u{ECAD}", "Tab Bara", Cmd::Burn),
                        tile("\u{E727}", "Privat", Cmd::Private),
                        tile("\u{E740}", "Layar penuh", Cmd::Fullscreen),
                        step("\u{E738}", "", Cmd::ZoomOut),
                        step("", &format!("{:.0}%", zoom.unwrap_or(1.0) * 100.0), Cmd::ZoomReset),
                        step("\u{E710}", "", Cmd::ZoomIn),
                        cmd("\u{E81C}", "Riwayat", "Ctrl+H", Cmd::History),
                        cmd("\u{E734}", "Bookmark", "Ctrl+Shift+O", Cmd::Bookmarks),
                        cmd("\u{E896}", "Unduhan", "Ctrl+J", Cmd::Downloads),
                        cmd("\u{EA86}", "Ekstensi", "", Cmd::Extensions),
                        cmd("\u{E7A7}", "Buka lagi tab tertutup", "Ctrl+Shift+T", Cmd::Reopen),
                        cmd("\u{E8A7}", "Video di jendela kecil", "Alt+P", Cmd::Pip),
                        cmd("\u{E736}", "Mode Baca", "", Cmd::Reader),
                        cmd("\u{F2B7}", if t.translated { "Tampilkan halaman asli" } else { "Terjemahkan halaman" }, "Alt+T", Cmd::Translate),
                        cmd("\u{E749}", "Cetak", "Ctrl+P", Cmd::Print),
                        sep(),
                        cmd("\u{E950}", "Pemakaian memori", "", Cmd::Memory),
                        item("\u{E771}", "Tema", "", Some(Ev::Section(0))),
                        cmd("\u{E713}", "Pengaturan", "", Cmd::Settings),
                        item("\u{E77B}", "Profil", "", Some(Ev::ProfileMenu)),
                        cmd("\u{E7E8}", "Keluar", "", Cmd::Quit),
                    ];
                    self.open_menu(v, 324, 1, Some(Hit::Menu));
                }
                Modal::AccountMenu => {
                    let mail = self.account.as_ref().map_or(tr("Belum masuk").to_string(), |a| a.email.clone());
                    let mut v = vec![Item { look: Look::Banner, ..item("", &mail, "", None) }];
                    if self.account.is_none() {
                        v.push(item("\u{E8FA}", "Masuk dengan Google", "", Some(Ev::SignIn)));
                    }
                    v.push(item("\u{E713}", "Akun", "", Some(Ev::Section(6))));
                    v.push(item("\u{E77B}", "Profil", "", Some(Ev::ProfileMenu)));
                    self.open_menu(v, 290, ACCOUNT_MENU, Some(Hit::Account));
                }
                Modal::ProfileMenu => {
                    let cur = self.current_profile();
                    let row = |name: String, on: bool, ev| Item { look: Look::Row, glyph: "\u{E77B}", text: name, key: "", on, ev: Some(ev) };
                    let mut v = vec![
                        Item { look: Look::Banner, ..item("", "Tiap profil punya bookmark, riwayat, dan akun sendiri", "", None) },
                        row(tr("Utama").to_string(), cur == "default", Ev::SwitchProfile("default".into())),
                    ];
                    for p in crate::store::profiles() {
                        let on = cur == p;
                        v.push(row(p.clone(), on, Ev::SwitchProfile(p)));
                    }
                    v.push(sep());
                    v.push(item("\u{E710}", "Profil baru…", "", Some(Ev::NewProfile)));
                    self.open_menu(v, 260, 9, None);
                }
                Modal::Meter => {
                    let n = self.sleepable();
                    let limit = if self.set.mem_limit == 0 { tr("tanpa batas").to_string() } else { trf("batas {} MB", &[&self.set.mem_limit]) };
                    let v = vec![
                        item("", &trf("{} MB terpakai, {}", &[&self.mem_total(), &limit]), "", None),
                        sep(),
                        item("\u{E708}", &if n > 0 { trf("Padamkan {} tab lain", &[&n]) } else { "Padamkan tab lain".into() }, "", Some(Ev::Douse)),
                        cmd("\u{E950}", "Rincian memori", "", Cmd::Memory),
                        item("\u{E713}", "Atur batas memori", "", Some(Ev::Section(2))),
                    ];
                    self.open_menu(v, 280, 2, Some(Hit::Meter));
                }
                Modal::TabMenu(id, muted) => {
                    let mut v = vec![
                        item("\u{E8C8}", "Duplikat tab", "", Some(Ev::Duplicate(id))),
                        item(if muted { "\u{E767}" } else { "\u{E74F}" }, if muted { "Bunyikan tab" } else { "Bisukan tab" }, "", Some(Ev::Mute(id))),
                    ];
                    if self.index(id).is_some_and(|i| self.tabs[i].burn.is_some()) {
                        v.push(item("\u{ECAD}", "Isi ulang waktu hangus", "", Some(Ev::Refuel(id))));
                    }
                    let side = if self.set.side_tabs { "Tab mendatar" } else { "Tab vertikal" };
                    v.push(cmd("\u{E8FD}", side, "", Cmd::SideTabs));
                    let pinned = self.index(id).is_some_and(|i| self.tabs[i].pinned);
                    v.push(item(if pinned { "\u{E77A}" } else { "\u{E718}" }, if pinned { "Lepas sematan" } else { "Sematkan tab" }, "", Some(Ev::Pin(id))));
                    // Tab Bara dan jendela privat tidak boleh meninggalkan nama situs di pengaturan.
                    let site = self.index(id).map(|i| &self.tabs[i]).filter(|t| t.page == Page::Web && t.burn.is_none() && !self.private);
                    if let Some(u) = site.map(|t| t.url.clone()).filter(|u| store::site_of(u).is_some()) {
                        v.push(Item { on: store::on_site(&self.set.awake, &u), ..item("\u{E706}", "Jangan tidurkan situs ini", "", Some(Ev::Awake(u))) });
                    }
                    v.push(item("\u{E790}", "Grup warna", "", Some(Ev::GroupMenu(id))));
                    v.push(sep());
                    v.push(item("\u{E711}", "Tutup tab", "Ctrl+W", Some(Ev::CloseTab(id))));
                    v.push(item("\u{E8BB}", "Tutup tab lainnya", "", Some(Ev::CloseOthers(id))));
                    self.open_menu(v, 260, 3, None);
                }
                Modal::GroupMenu(id) => {
                    let cur = self.index(id).map_or(0, |i| self.tabs[i].group);
                    let mut v = vec![item("\u{E710}", "Grup baru", "", Some(Ev::NewGroup(id)))];
                    for (gi, grp) in self.groups.iter().enumerate() {
                        let gid = gi as u8 + 1;
                        v.push(Item { look: Look::Row, glyph: "\u{EA3B}", text: grp.name.clone(), key: "", on: cur == gid, ev: Some(Ev::Group(id, gid)) });
                    }
                    if cur != 0 {
                        let collapsed = self.groups.get(cur as usize - 1).is_some_and(|g| g.collapsed);
                        let color = self.groups.get(cur as usize - 1).map_or(0, |g| g.color);
                        v.push(sep());
                        v.push(item("\u{E8AC}", "Ganti nama grup", "", Some(Ev::RenameGroup(cur))));
                        v.push(item(if collapsed { "\u{E710}" } else { "\u{E738}" }, if collapsed { "Buka grup" } else { "Lipat grup" }, "", Some(Ev::Collapse(cur))));
                        for (n, name) in ["Merah", "Oranye", "Kuning", "Hijau", "Biru", "Ungu"].iter().enumerate() {
                            let c = n as u8 + 1;
                            v.push(Item { look: Look::Row, glyph: "\u{EA3B}", text: tr(name).to_string(), key: "", on: color == c, ev: Some(Ev::Recolor(cur, c)) });
                        }
                        v.push(sep());
                        v.push(item("\u{E711}", "Keluarkan dari grup", "", Some(Ev::Group(id, 0))));
                    }
                    self.open_menu(v, 240, 3, None);
                }
                Modal::MarkMenu(i) => {
                    let Some(b) = self.marks.get(i) else { continue };
                    let v = vec![
                        item("\u{E8A7}", "Buka di tab baru", "", Some(Ev::Go(b.url.clone()))),
                        item("\u{E8DE}", "Pindahkan ke folder", "", Some(Ev::MoveMenu(i))),
                        sep(),
                        item("\u{E74D}", "Hapus bookmark", "", Some(Ev::DelBookmark(i))),
                    ];
                    self.open_menu(v, 230, 4, None);
                }
                Modal::MoveMenu(i) => {
                    let Some(here) = self.marks.get(i).map(|m| m.folder.clone()) else { continue };
                    let mut names: Vec<&String> = self.marks.iter().map(|m| &m.folder).filter(|f| !f.is_empty()).collect();
                    names.sort();
                    names.dedup();
                    let row = |glyph, text: String, on, ev| Item { look: Look::Row, glyph, text, key: "", on, ev: Some(ev) };
                    let mut v: Vec<Item> = names.into_iter().take(FOLDER_SHOW).map(|f| row("\u{E8B7}", f.clone(), *f == here, Ev::MoveMark(i, f.clone()))).collect();
                    if !v.is_empty() {
                        v.push(sep());
                    }
                    v.push(item("\u{E8F4}", "Folder baru…", "", Some(Ev::FolderNew(i))));
                    if !here.is_empty() {
                        v.push(item("\u{E711}", "Keluarkan dari folder", "", Some(Ev::MoveMark(i, String::new()))));
                    }
                    self.open_menu(v, 250, 9, None);
                }
                Modal::FolderList(i) => {
                    let Some(f) = self.marks.get(i).map(|m| m.folder.clone()) else { continue };
                    let all: Vec<&Bookmark> = self.marks.iter().filter(|m| m.folder == f).collect();
                    let row = |glyph, text: String, ev| Item { look: Look::Row, glyph, text, key: "", on: false, ev: Some(ev) };
                    let mut v: Vec<Item> = all.iter().take(FOLDER_SHOW).map(|m| row("", m.title.clone(), Ev::OpenMark(m.url.clone()))).collect();
                    v.push(sep());
                    v.push(row("\u{E8B7}", trf("Lihat semua ({})", &[&all.len()]), Ev::MarkDir(f.clone())));
                    self.open_menu(v, 290, 10, Some(Hit::Folder(i)));
                }
                Modal::MoreMarks(n) => {
                    // Sebanyak yang muat di layar; sisanya lewat halaman Bookmark.
                    let room = (unsafe { GetSystemMetrics(SM_CYFULLSCREEN) } / self.s(38) - 4).clamp(5, 30) as usize;
                    let row = |glyph, text: String, ev| Item { look: Look::Row, glyph, text, key: "", on: false, ev: Some(ev) };
                    let mut v: Vec<Item> = entries(&self.marks, "").into_iter().skip(n).take(room).filter_map(|e| match e {
                        Entry::Mark(i) => Some(row("", self.marks[i].title.clone(), Ev::OpenMark(self.marks[i].url.clone()))),
                        Entry::Folder(i, _) => Some(row("\u{E8B7}", self.marks[i].folder.clone(), Ev::MarkDir(self.marks[i].folder.clone()))),
                        Entry::Up => None,
                    }).collect();
                    v.push(sep());
                    v.push(cmd("\u{E734}", "Semua bookmark", "Ctrl+Shift+O", Cmd::Bookmarks));
                    self.open_menu(v, 300, 12, Some(Hit::MoreMarks(n)));
                }
                Modal::FolderMenu(i) => {
                    let Some(f) = self.marks.get(i).map(|m| m.folder.clone()) else { continue };
                    let v = vec![
                        item("\u{E8A7}", "Buka semua di tab baru", "", Some(Ev::FolderOpen(f.clone()))),
                        item("\u{E8AC}", "Ganti nama folder", "", Some(Ev::FolderRename(i))),
                        item("\u{E711}", "Keluarkan semua isinya", "", Some(Ev::FolderFree(f.clone()))),
                        sep(),
                        item("\u{E74D}", "Hapus folder dan isinya", "", Some(Ev::FolderAsk(f))),
                    ];
                    self.open_menu(v, 270, 11, None);
                }
                Modal::AskFolder(f) => {
                    let n = self.marks.iter().filter(|m| m.folder == f).count();
                    self.open_ask(trf("Hapus folder {} beserta {} bookmark di dalamnya? Tindakan ini tidak bisa dibatalkan.", &[&f, &n]), "Hapus", Some(Ev::FolderDel(f)), true)
                }
                Modal::WallMenu => {
                    let cur = self.set.wallpaper.clone();
                    let mut v: Vec<Item> = scene::NAMES
                        .iter()
                        .enumerate()
                        .map(|(i, n)| {
                            let w = format!("tema:{i}");
                            Item { look: Look::Row, glyph: "\u{E91B}", text: tr(n).to_string(), key: "", on: cur == w, ev: Some(Ev::Wallpaper(w)) }
                        })
                        .collect();
                    v.push(sep());
                    v.push(Item { look: Look::Row, glyph: "\u{E8B9}", text: tr("Pilih gambar sendiri").into(), key: "", on: cur.starts_with("file:"), ev: Some(Ev::PickImage) });
                    v.push(item("\u{E713}", "Pengaturan tampilan", "", Some(Ev::Section(0))));
                    self.open_menu(v, 250, 5, Some(Hit::Wall));
                }
                Modal::ImportMenu => {
                    let mut v: Vec<Item> = crate::shell::sources().into_iter().map(|(n, f)| item("\u{E734}", &n, "", Some(Ev::Import(f)))).collect();
                    if !v.is_empty() {
                        v.push(sep());
                    }
                    v.push(item("\u{E8E5}", "Dari berkas HTML…", "", Some(Ev::ImportFile)));
                    self.open_menu(v, 260, 6, Some(Hit::Set(BUTTON, 9)));
                }
                Modal::RowMenu(i) => {
                    let page = self.tabs[self.active].page;
                    let url = match page {
                        Page::Bookmarks => self.marks.get(i).map(|b| b.url.clone()),
                        Page::History => {
                            let n = self.history.len();
                            n.checked_sub(1 + i).and_then(|k| self.history.get(k)).map(|v| v.url.clone())
                        }
                        _ => None,
                    };
                    let Some(url) = url else { continue };
                    let del = if page == Page::Bookmarks { Ev::DelBookmark(i) } else { Ev::DelHistory(i) };
                    let name = if page == Page::Bookmarks { "Hapus bookmark" } else { "Hapus dari riwayat" };
                    let v = vec![
                        item("\u{E8A7}", "Buka di tab baru", "", Some(Ev::Go(url))),
                        sep(),
                        item("\u{E74D}", name, "", Some(del)),
                    ];
                    self.open_menu(v, 240, 8, None);
                }
                Modal::ExtMenu => {
                    let mut v: Vec<Item> = self.ext_items().into_iter().map(|(id, name, on)| Item { look: Look::Row, glyph: "\u{EA86}", text: name, key: if on { "" } else { tr("Nonaktif") }, on: false, ev: Some(Ev::Ext(ExtEv::Open(id))) }).collect();
                    v.push(sep());
                    v.push(item("\u{E8E5}", "Muat dari berkas .crx", "", Some(Ev::LoadCrx)));
                    v.push(item("\u{E8B7}", "Muat dari folder", "", Some(Ev::LoadFolder)));
                    v.push(cmd("\u{E713}", "Kelola ekstensi", "", Cmd::Extensions));
                    self.open_menu(v, 280, 7, Some(Hit::Ext(0, super::ext::PUZZLE)));
                }
                Modal::ToolMenu => {
                    let mut v = vec![item("", "Tombol di toolbar", "", None)];
                    v.extend(TOOLS.iter().enumerate().map(|(i, t)| Item { on: self.tool(i), ..item(t.0, t.1, "", Some(Ev::Tool(i as u8))) }));
                    v.push(sep());
                    v.push(item("\u{E7A7}", "Kembalikan bawaan", "", Some(Ev::Tool(TOOL_RESET))));
                    self.open_menu(v, 280, 14, None);
                }
                Modal::HomeMenu => {
                    let mut v = vec![item("", "Yang tampil di halaman awal", "", None)];
                    v.extend(HOMES.iter().enumerate().map(|(i, t)| Item { on: self.part(i), ..item(t.0, t.1, "", Some(Ev::HomePart(i as u8))) }));
                    v.push(sep());
                    v.push(item("\u{E7A7}", "Kembalikan bawaan", "", Some(Ev::HomePart(TOOL_RESET))));
                    self.open_menu(v, 290, 15, None);
                }
                Modal::LoadMenu => {
                    let v = vec![
                        item("\u{E8E5}", "Muat dari berkas .crx", "", Some(Ev::LoadCrx)),
                        item("\u{E8B7}", "Muat dari folder", "", Some(Ev::LoadFolder)),
                    ];
                    self.open_menu(v, 260, 10, Some(Hit::Ext(0, super::ext::LOAD)));
                }
                Modal::EditMenu => {
                    let (mut a, mut b) = (0u32, 0u32);
                    unsafe { SendMessageW(self.edit, 0x00B0 /* EM_GETSEL */, Some(WPARAM(&mut a as *mut _ as usize)), Some(LPARAM(&mut b as *mut _ as isize))) };
                    let clip = crate::clip_has_text();
                    let act = |glyph, text: &str, key, m: u32, on: bool| item(glyph, text, key, on.then_some(Ev::EditDo(m)));
                    let v = vec![
                        act("\u{E8C6}", "Potong", "Ctrl+X", WM_CUT, a != b),
                        act("\u{E8C8}", "Salin", "Ctrl+C", WM_COPY, a != b),
                        act("\u{E77F}", "Tempel", "Ctrl+V", WM_PASTE, clip),
                        item("\u{E8A7}", "Tempel dan buka", "Ctrl+Shift+V", clip.then_some(Ev::PasteGo)),
                        sep(),
                        act("\u{E8B3}", "Pilih semua", "Ctrl+A", 0x00B1, !self.edit_text().is_empty()),
                    ];
                    self.open_menu(v, 280, 11, None);
                }
                Modal::TranslateMenu => {
                    let t = &self.tabs[self.active];
                    let mut v = vec![if t.translating {
                        item("\u{E711}", "Menerjemahkan… klik untuk batal", "", Some(Ev::TrRestore))
                    } else if t.translated {
                        item("\u{E72C}", "Tampilkan halaman asli", "Alt+T", Some(Ev::TrRestore))
                    } else {
                        item("\u{F2B7}", "Terjemahkan halaman", "Alt+T", Some(Ev::TrPage))
                    }];
                    let row = |glyph, text: &str, on, ev| Item { look: Look::Row, glyph, text: tr(text).into(), key: "", on, ev };
                    v.push(row("\u{E8AC}", "Terjemahan cepat saat memilih teks", self.set.tr_quick, Some(Ev::TrQuick)));
                    v.push(sep());
                    v.push(row("", "Bahasa tujuan", false, None));
                    let now = crate::translate::valid_target(&self.set.tr_lang);
                    for (code, name) in crate::translate::TARGETS {
                        v.push(row("", name, now == code, Some(Ev::TrLang(code.into()))));
                    }
                    self.open_menu(v, 300, 13, Some(Hit::Translate));
                }
                Modal::ExtOne(i) => {
                    if let Some((id, name, on, pinned)) = self.ext_at(i) {
                        let mut v = vec![Item { look: Look::Row, glyph: "\u{EA86}", text: name, key: "", on: false, ev: None }];
                        v.push(sep());
                        if on {
                            v.push(item("\u{E8A7}", "Buka", "", Some(Ev::Ext(ExtEv::Open(id.clone())))));
                        }
                        v.push(item("\u{E7E8}", if on { "Nonaktifkan" } else { "Aktifkan" }, "", Some(Ev::Ext(ExtEv::Switch(id.clone())))));
                        v.push(item("\u{E718}", if pinned { "Lepas dari toolbar" } else { "Sematkan ke toolbar" }, "", Some(Ev::Ext(ExtEv::Pin(id.clone())))));
                        v.push(sep());
                        v.push(item("\u{E74D}", "Hapus", "", Some(Ev::Ext(ExtEv::Confirm(id)))));
                        self.open_menu(v, 240, 8, Some(Hit::Ext(i, super::ext::OPEN)));
                    }
                }
                Modal::AskExt(id, i) => {
                    let mut t = format!("{}\n\n", trf("Pasang {}?", &[&i.name]));
                    if i.access.is_empty() {
                        t.push_str(tr("Ekstensi ini tidak meminta izin khusus."));
                    } else {
                        t.push_str(tr("Ekstensi ini bisa:"));
                        i.access.iter().for_each(|a| t.push_str(&format!("\n·  {a}")));
                    }
                    self.open_ask(t, "Pasang", Some(Ev::Ext(ExtEv::Install(id))), true)
                }
                Modal::AskEngineRestart => self.open_ask(
                    "Setelan ini berlaku setelah mesin web dinyalakan ulang. Semua tab akan dimuat ulang. Lanjutkan sekarang?".into(),
                    "Nyalakan ulang",
                    Some(Ev::Ext(ExtEv::Restart)),
                    true,
                ),
                Modal::AskExtRestart(name) => self.open_ask(
                    trf("{} perlu menyalakan ulang mesin web supaya bisa mengatur suara tab. Semua tab akan dimuat ulang. Lanjutkan sekarang?", &[&name]),
                    "Nyalakan ulang",
                    Some(Ev::Ext(ExtEv::Restart)),
                    true,
                ),
                Modal::AskExtGone(id) => {
                    let name = self.ext_items().into_iter().find(|e| e.0 == id).map(|e| e.1).unwrap_or_default();
                    self.open_ask(trf("Hapus {}? Pengaturan ekstensi ini ikut terhapus.", &[&name]), "Hapus", Some(Ev::Ext(ExtEv::Remove(id))), true)
                }
                Modal::Msg(t) => self.open_ask(t, "Oke", None, false),
                Modal::ConfirmClose(id) => {
                    self.open_ask("Tab ini masih mengunduh berkas. Tutup dan batalkan unduhannya?".into(), "Tutup tab", Some(Ev::ForceClose(id)), true)
                }
                Modal::ConfirmQuit => {
                    self.open_ask("Masih ada unduhan yang berjalan. Keluar dan batalkan unduhannya?".into(), "Keluar", Some(Ev::ForceQuit), true)
                }
                Modal::ConfirmClearHistory => {
                    self.open_ask("Hapus semua riwayat? Tindakan ini tidak bisa dibatalkan.".into(), "Hapus", Some(Ev::ClearHistory), true)
                }
                Modal::ConfirmClearData => self.open_ask(
                    "Hapus semua cookie, cache, data situs, dan password tersimpan? Kamu akan keluar dari semua akun di Lavaro.".into(),
                    "Hapus",
                    Some(Ev::ClearData),
                    true,
                ),
                other => self.modals.push(other),
            }
        }
    }

    fn open_menu(&mut self, v: Vec<Item>, width: i32, tag: u8, anchor: Option<Hit>) {
        // Klik kedua pada tombol yang sama menutup menu, bukan membukanya lagi.
        if self.pop_closed.is_some_and(|(t, at)| t == tag && at.elapsed() < Duration::from_millis(250)) {
            self.pop_closed = None;
            return;
        }
        let w = self.s(width);
        let h = self.menu_rects(&v, w).last().map_or(0, |r| r.bottom) + self.s(6);
        let mut p = POINT::default();
        let a = anchor.and_then(|a| self.hits.iter().rev().find(|x| x.1 == a).map(|x| x.0));
        unsafe {
            match a {
                Some(r) => {
                    p = POINT { x: r.right - w, y: r.bottom + self.s(6) };
                    let _ = ClientToScreen(self.hwnd, &mut p);
                }
                None => {
                    let _ = GetCursorPos(&mut p);
                }
            }
            let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            let _ = GetMonitorInfoW(MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST), &mut mi);
            let m = mi.rcWork;
            if p.y + h > m.bottom {
                p.y = match a {
                    Some(r) => p.y - (r.bottom - r.top) - self.s(12) - h,
                    None => p.y - h,
                };
            }
            p.x = p.x.min(m.right - w).max(m.left);
            p.y = p.y.min(m.bottom - h).max(m.top);
        }
        self.show_pop(Pop { kind: Kind::Menu(v), sel: -1, tag, w, h }, p);
    }

    /// Letak setiap butir menu.
    fn menu_rects(&self, v: &[Item], w: i32) -> Vec<RECT> {
        let s = |n: i32| self.s(n);
        let mut y = s(6);
        let mut out: Vec<RECT> = Vec::with_capacity(v.len());
        for (i, it) in v.iter().enumerate() {
            let same = |j: usize| v[j].look == it.look;
            let first = (0..=i).rev().take_while(|j| same(*j)).last().unwrap_or(i);
            let n = (first..v.len()).take_while(|j| same(*j)).count() as i32;
            let at = (i - first) as i32;
            let (r, h) = match it.look {
                Look::Row if it.text.is_empty() => (rect(s(6), y, w - s(12), s(11)), s(11)),
                Look::Row => (rect(s(6), y, w - s(12), s(38)), s(38)),
                Look::Banner => (rect(s(6), y, w - s(12), s(66)), s(74)),
                Look::Tile => {
                    let cw = (w - s(12) - (n - 1) * s(6)) / n;
                    (rect(s(6) + at * (cw + s(6)), y, cw, s(70)), s(78))
                }
                // tulisan "Zoom" di kiri, tombol-tombol di kanan
                Look::Zoom => (rect(w - s(18) - (n - at) * s(54), y + s(7), s(52), s(30)), s(50)),
            };
            out.push(r);
            if at == n - 1 || it.look == Look::Row {
                y += h;
            }
        }
        out
    }

    /// Dialog tambah bookmark manual: dua kotak EDIT asli di atas jendela menu.
    pub(super) fn open_add_mark(&mut self) {
        let (w, h) = (self.s(430), self.s(252));
        let mut r = RECT::default();
        let _ = unsafe { GetWindowRect(self.hwnd, &mut r) };
        let p = POINT { x: (r.left + r.right - w) / 2, y: (r.top + r.bottom - h) / 2 };
        let inst = HINSTANCE(unsafe { GetWindowLongPtrW(self.menu, GWLP_HINSTANCE) } as *mut _);
        let mk = |y: i32| -> HWND {
            unsafe {
                CreateWindowExW(
                    WINDOW_EX_STYLE(0), w!("EDIT"), None,
                    WS_CHILD | WS_VISIBLE | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
                    self.s(26), y, w - self.s(52), self.s(22),
                    Some(self.menu), None, Some(inst), None,
                ).unwrap_or_default()
            }
        };
        let (title, url) = (mk(self.s(70)), mk(self.s(144)));
        for e in [title, url] {
            unsafe { SendMessageW(e, WM_SETFONT, Some(WPARAM(self.fonts.ui.0 .0 as usize)), Some(LPARAM(1))); }
        }
        self.show_pop(Pop { kind: Kind::AddMark { title, url }, sel: 1, tag: 0, w, h }, p);
        let _ = unsafe { SetFocus(Some(title)) };
    }

    /// Nama profil yang sedang berjalan ("default" = Utama).
    pub(super) fn current_profile(&self) -> String {
        if self.dir.parent().and_then(|p| p.file_name()).and_then(|n| n.to_str()) == Some("profiles") {
            self.dir.file_name().and_then(|n| n.to_str()).unwrap_or("default").to_string()
        } else {
            "default".to_string()
        }
    }

    /// Jalankan Lavaro untuk profil lain (jendela terpisah). Instance baru membuat foldernya sendiri.
    pub(super) fn switch_profile(&self, name: &str) {
        if name == self.current_profile() {
            return;
        }
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::process::Command::new(exe).arg(format!("--profile={name}")).spawn();
        }
    }

    pub(super) fn open_new_profile(&mut self) {
        self.open_name(PROFILE_NEW, "");
    }

    /// Dialog ganti nama grup tab.
    pub(super) fn open_rename(&mut self, group: u8) {
        let Some(name) = self.groups.get(group as usize - 1).map(|g| g.name.clone()) else { return };
        self.open_name(group, &name);
    }

    /// Dialog satu kotak isian: nama grup, profil, atau folder bookmark, sesuai penandanya.
    pub(super) fn open_name(&mut self, group: u8, text: &str) {
        let (w, h) = (self.s(430), self.s(176));
        let mut r = RECT::default();
        let _ = unsafe { GetWindowRect(self.hwnd, &mut r) };
        let p = POINT { x: (r.left + r.right - w) / 2, y: (r.top + r.bottom - h) / 2 };
        let inst = HINSTANCE(unsafe { GetWindowLongPtrW(self.menu, GWLP_HINSTANCE) } as *mut _);
        let edit = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0), w!("EDIT"), None,
                WS_CHILD | WS_VISIBLE | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
                self.s(26), self.s(70), w - self.s(52), self.s(22),
                Some(self.menu), None, Some(inst), None,
            ).unwrap_or_default()
        };
        let hs = HSTRING::from(text);
        unsafe {
            let _ = SendMessageW(edit, WM_SETFONT, Some(WPARAM(self.fonts.ui.0 .0 as usize)), Some(LPARAM(1)));
            let _ = SendMessageW(edit, WM_SETTEXT, None, Some(LPARAM(hs.as_ptr() as isize)));
            let _ = SendMessageW(edit, 0x00B1, Some(WPARAM(0)), Some(LPARAM(-1)));
        }
        self.show_pop(Pop { kind: Kind::Rename { edit, group }, sel: 1, tag: 0, w, h }, p);
        let _ = unsafe { SetFocus(Some(edit)) };
    }

    fn open_ask(&mut self, text: String, ok: &'static str, ev: Option<Ev>, cancel: bool) {
        let text = tr(&text).to_string();
        let w = self.s(430);
        let body = unsafe {
            let dc = GetDC(Some(self.hwnd));
            let h = Canvas::new(dc).para_height(&text, w - self.s(108), &self.fonts.bold);
            ReleaseDC(Some(self.hwnd), dc);
            h
        };
        let h = self.s(112) + body.max(self.s(44));
        let mut r = RECT::default();
        let _ = unsafe { GetWindowRect(self.hwnd, &mut r) };
        let p = POINT { x: (r.left + r.right - w) / 2, y: (r.top + r.bottom - h) / 2 };
        // Tindakan yang menghapus sesuatu: fokus awal ada di Batal.
        let sel = if cancel { 0 } else { 1 };
        self.show_pop(Pop { kind: Kind::Ask(text, ok, ev, cancel), sel, tag: 0, w, h }, p);
    }

    fn show_pop(&mut self, pop: Pop, p: POINT) {
        let (w, h) = (pop.w, pop.h);
        // Dialog dengan kotak EDIT jangan ditangkap tetikusnya, supaya kotaknya bisa diklik.
        let grab = !matches!(pop.kind, Kind::AddMark { .. } | Kind::Rename { .. });
        self.hide_suggest();
        // Difoto sebelum jendelanya tampil; sesudah itu yang terfoto adalah menunya sendiri.
        self.fx.pop_back = self.screen_frost(p.x, p.y, w, h);
        self.pop = Some(pop);
        self.pop_enter(p);
        unsafe {
            let _ = SetWindowPos(self.menu, Some(HWND_TOP), p.x, p.y, w, h, SWP_SHOWWINDOW);
            let _ = SetForegroundWindow(self.menu);
            let _ = SetFocus(Some(self.menu));
            if grab {
                SetCapture(self.menu);
            }
            let _ = InvalidateRect(Some(self.menu), None, false);
        }
    }

    /// Yang terbuka adalah dialog pertanyaan, bukan menu.
    pub(super) fn asking(&self) -> bool {
        matches!(self.pop, Some(Pop { kind: Kind::Ask(..), .. }))
    }

    pub(super) fn close_pop(&mut self) {
        if self.pop.is_some() {
            let _ = unsafe { ReleaseCapture() };
        }
        if let Some(p) = self.pop.take() {
            match &p.kind {
                Kind::AddMark { title, url } => unsafe {
                    let _ = DestroyWindow(*title);
                    let _ = DestroyWindow(*url);
                },
                Kind::Rename { edit, .. } => unsafe {
                    let _ = DestroyWindow(*edit);
                },
                _ => {}
            }
            self.pop_closed = Some((p.tag, Instant::now()));
            self.fx.pop_back = None;
            let _ = unsafe { ShowWindow(self.menu, SW_HIDE) };
        }
    }

    fn ask_buttons(&self, p: &Pop) -> [RECT; 2] {
        let s = |v: i32| self.s(v);
        let y = p.h - s(56);
        [rect(p.w - s(20) - s(120) - s(10) - s(110), y, s(110), s(38)), rect(p.w - s(20) - s(120), y, s(120), s(38))]
    }

    fn pop_at(&self, x: i32, y: i32) -> i32 {
        let Some(p) = &self.pop else { return -1 };
        match &p.kind {
            Kind::Menu(v) => {
                let rs = self.menu_rects(v, p.w);
                (0..v.len()).find(|i| v[*i].ev.is_some() && hit(&rs[*i], x, y)).map_or(-1, |i| i as i32)
            }
            Kind::Ask(.., cancel) => {
                let b = self.ask_buttons(p);
                (0..2).find(|i| (*i == 1 || *cancel) && hit(&b[*i as usize], x, y)).unwrap_or(-1)
            }
            Kind::AddMark { .. } | Kind::Rename { .. } => {
                let b = self.ask_buttons(p);
                (0..2).find(|i| hit(&b[*i as usize], x, y)).unwrap_or(-1)
            }
        }
    }

    pub(super) fn pop_move(&mut self, x: i32, y: i32) {
        let at = self.pop_at(x, y);
        self.fx.pop_mouse = (x, y);
        if let Some(p) = &mut self.pop {
            if p.sel != at && (at >= 0 || matches!(p.kind, Kind::Menu(_))) {
                p.sel = at;
            }
            let _ = unsafe { InvalidateRect(Some(self.menu), None, false) };
        }
    }

    pub(super) fn pop_click(&mut self, x: i32, y: i32) {
        let at = self.pop_at(x, y);
        if at >= 0 {
            self.pop_choose(at);
        }
    }

    fn pop_choose(&mut self, at: i32) {
        // Tombol zoom boleh diklik berkali-kali: menunya tetap terbuka.
        if let Some(Kind::Menu(v)) = self.pop.as_ref().map(|p| &p.kind) {
            if let Some(Item { look: Look::Zoom, ev: Some(Ev::Cmd(c)), .. }) = v.get(at as usize) {
                let c = *c;
                self.command(c);
                let t = &self.tabs[self.active];
                let z = t.view.as_ref().map_or(1.0, |v| v.zoom_now());
                if let Some(Kind::Menu(v)) = self.pop.as_mut().map(|p| &mut p.kind) {
                    if let Some(i) = v.iter_mut().find(|i| i.look == Look::Zoom && !i.text.is_empty()) {
                        i.text = format!("{:.0}%", z * 100.0);
                    }
                }
                let _ = unsafe { InvalidateRect(Some(self.menu), None, false) };
                return;
            }
        }
        // Pilihan tombol toolbar dan halaman awal juga: beberapa bisa diatur sekaligus.
        let tool = match self.pop.as_ref().map(|p| &p.kind) {
            Some(Kind::Menu(v)) => v.get(at as usize).and_then(|i| match i.ev {
                Some(Ev::Tool(t)) => Some(Ev::Tool(t)),
                Some(Ev::HomePart(t)) => Some(Ev::HomePart(t)),
                _ => None,
            }),
            _ => None,
        };
        if let Some(ev) = tool {
            self.handle(ev);
            let (set, home) = (self.set.tools, self.set.home);
            if let Some(Kind::Menu(v)) = self.pop.as_mut().map(|p| &mut p.kind) {
                for i in v {
                    match i.ev {
                        Some(Ev::Tool(t @ 0..TOOL_RESET)) => i.on = set & 1 << t != 0,
                        Some(Ev::HomePart(t @ 0..TOOL_RESET)) => i.on = home & 1 << t != 0,
                        _ => {}
                    }
                }
            }
            let _ = unsafe { InvalidateRect(Some(self.menu), None, false) };
            return;
        }
        if let Some(Kind::AddMark { title, url }) = self.pop.as_ref().map(|p| &p.kind) {
            let (te, ue) = (*title, *url);
            if at == 1 {
                let (name, addr) = (win_text(te), win_text(ue));
                if !addr.trim().is_empty() {
                    let u = store::resolve(addr.trim(), self.set.engine);
                    let title = if name.trim().is_empty() { host_of(&u).to_string() } else { name.trim().to_string() };
                    if !self.marks.iter().any(|m| m.url == u) {
                        if let Some(bytes) = self.fav_bytes.get(host_of(&u)) {
                            let _ = std::fs::write(store::icon_file(&self.dir, host_of(&u)), bytes);
                        }
                        let folder = if self.tabs[self.active].page == Page::Bookmarks { self.open_dir().to_string() } else { String::new() };
                        self.marks.push(Bookmark { url: u, title, folder });
                        self.save_marks();
                        self.load_icons();
                    }
                }
            }
            self.close_pop();
            self.pop_closed = None;
            return;
        }
        if let Some(Kind::Rename { edit, group }) = self.pop.as_ref().map(|p| &p.kind) {
            let (ed, g) = (*edit, *group);
            if at == 1 {
                let name = win_text(ed);
                if g == PROFILE_NEW {
                    let clean = crate::store::clean_profile(&name);
                    if !clean.is_empty() && clean != "default" {
                        self.switch_profile(&clean);
                    }
                } else if g == AWAKE_NEW {
                    if !name.trim().is_empty() && store::site_of(&name).is_none() {
                        self.modals.push(Modal::Msg("Alamat situsnya belum lengkap. Contoh: spotify.com".into()));
                    }
                    self.keep_awake(&name);
                    self.save_settings();
                } else if g == FOLDER_NEW || g == FOLDER_NAME {
                    let name: String = name.trim().chars().take(60).collect();
                    let old = self.marks.get(self.mark_for).map(|m| m.folder.clone());
                    if let (Some(old), false) = (old, name.is_empty()) {
                        if g == FOLDER_NEW {
                            self.marks[self.mark_for].folder = name;
                        } else {
                            self.marks.iter_mut().filter(|m| m.folder == old).for_each(|m| m.folder = name.clone());
                            if self.mark_dir == old {
                                self.mark_dir = name;
                            }
                        }
                        self.save_marks();
                    }
                } else if !name.trim().is_empty() {
                    if let Some(info) = self.groups.get_mut(g as usize - 1) {
                        info.name = name.trim().to_string();
                        self.save_all();
                    }
                }
            }
            self.close_pop();
            self.pop_closed = None;
            return;
        }
        let ev = match self.pop.as_mut().map(|p| &mut p.kind) {
            Some(Kind::Menu(v)) => v.get_mut(at as usize).and_then(|i| i.ev.take()),
            Some(Kind::Ask(_, _, ev, _)) if at == 1 => ev.take(),
            _ => None,
        };
        self.close_pop();
        self.pop_closed = None;
        if let Some(ev) = ev {
            post(ev);
        }
    }

    pub(super) fn pop_key(&mut self, vk: u16) {
        let Some(p) = &mut self.pop else { return };
        match VIRTUAL_KEY(vk) {
            VK_ESCAPE => return self.close_pop(),
            VK_RETURN | VK_SPACE => {
                let sel = p.sel;
                if sel >= 0 {
                    self.pop_choose(sel);
                }
                return;
            }
            VK_DOWN | VK_UP | VK_LEFT | VK_RIGHT | VK_TAB => match &p.kind {
                Kind::Menu(v) => {
                    let n = v.len() as i32;
                    let d = if VIRTUAL_KEY(vk) == VK_UP { -1 } else { 1 };
                    let mut i = if p.sel < 0 && d < 0 { n } else { p.sel };
                    for _ in 0..n {
                        i = (i + d).rem_euclid(n);
                        if v[i as usize].ev.is_some() {
                            break;
                        }
                    }
                    p.sel = i;
                }
                Kind::Ask(.., cancel) => p.sel = if *cancel { 1 - p.sel.clamp(0, 1) } else { 1 },
                Kind::AddMark { .. } | Kind::Rename { .. } => p.sel = 1 - p.sel.clamp(0, 1),
            },
            _ => return,
        }
        let _ = unsafe { InvalidateRect(Some(self.menu), None, false) };
    }

    pub fn paint_pop(&self, dc: HDC) {
        let Some(p) = &self.pop else { return };
        let buf = Surface::frame(dc, p.w, p.h);
        let c = Canvas::new(buf.dc);
        let k = self.col();
        let s = |v: i32| self.s(v);
        let ac = self.ac();
        self.pop_base(&c, &rect(0, 0, p.w, p.h), self.fx.pop_back.as_ref());
        match &p.kind {
            Kind::Menu(v) => {
                let rs = self.menu_rects(v, p.w);
                // Satu lempeng kaca meluncur mengikuti pilihan.
                let live = (p.sel >= 0).then(|| (v[p.sel as usize].look, rs[p.sel as usize]));
                if let Some((Look::Row, r)) = live {
                    let [y, h, ..] = self.glide(POP_SLAB, [r.top, r.bottom - r.top, 0, 0]);
                    let b = rect(r.left, y, r.right - r.left, h);
                    self.slab(&c, &b, s(13), 1.0);
                    self.shine(&c, &b, s(13), self.fx.pop_mouse.0, self.fx.pop_mouse.1, 1.0);
                } else {
                    self.settle(Some(POP_SLAB));
                }
                if let (Some(a), Some(b)) = (v.iter().position(|i| i.look == Look::Tile), v.iter().rposition(|i| i.look == Look::Tile)) {
                    self.well(&c, &RECT { right: rs[b].right, ..rs[a] }, s(18));
                }
                for (i, it) in v.iter().enumerate() {
                    let r = rs[i];
                    let on = p.sel == i as i32;
                    match it.look {
                        Look::Banner => {
                            let a = rect(r.left + s(10), r.top + s(12), s(42), s(42));
                            if self.account.is_some() {
                                self.avatar(&c, &a);
                            } else {
                                c.logo(a.left, a.top, s(42));
                            }
                            let who = self.account.as_ref().map_or("Lavaro", |a| &a.name);
                            c.text(who, &rect(r.left + s(64), r.top + s(11), r.right - r.left - s(72), s(26)), &self.fonts.title, k.text, LEFT);
                            c.text(&it.text, &RECT { left: r.left + s(64), top: r.top + s(36), right: r.right - s(8), bottom: r.top + s(56) }, &self.fonts.small, k.dim, LEFT);
                            continue;
                        }
                        Look::Tile => {
                            let m = (r.left + r.right) / 2;
                            let d = rect(m - s(18), r.top + s(7), s(36), s(36));
                            if on {
                                self.slab(&c, &d, s(18), 1.0);
                                self.shine(&c, &d, s(18), self.fx.pop_mouse.0, self.fx.pop_mouse.1, 1.0);
                            }
                            c.text(it.glyph, &d, &self.fonts.sym, k.text, CENTER);
                            c.text(&it.text, &rect(r.left + s(2), r.top + s(44), r.right - r.left - s(4), s(20)), &self.fonts.small, if on { k.text } else { k.dim }, CENTER);
                            continue;
                        }
                        Look::Zoom => {
                            if !it.text.is_empty() {
                                c.text(tr("Zoom"), &rect(s(18), r.top, s(100), s(30)), &self.fonts.semi, k.text, LEFT);
                            }
                            let live = it.ev.is_some();
                            if on || it.text.is_empty() {
                                self.slab(&c, &r, s(15), if on { 1.0 } else { 0.45 });
                            }
                            let fg = if !live { lerp(k.bar, k.dim, 0.5) } else { k.text };
                            if it.text.is_empty() {
                                c.text(it.glyph, &r, &self.fonts.icon, fg, CENTER);
                            } else {
                                c.text(&it.text, &r, &self.fonts.semi, fg, CENTER);
                            }
                            continue;
                        }
                        Look::Row => {}
                    }
                    if it.text.is_empty() {
                        c.shade(&rect(s(16), r.top + s(5), p.w - s(32), 1), if self.dark { 0x1cff_ffff } else { 0x1c1b_2430 });
                        continue;
                    }
                    if it.ev.is_none() {
                        // Judul bagian; hanya menu Meter Api yang memakai batang memori.
                        if p.tag != 2 {
                            c.text(&it.text, &rect(r.left + s(12), r.top, r.right - s(24), s(38)), &self.fonts.semi, k.dim, LEFT);
                            continue;
                        }
                        c.text(&it.text, &rect(r.left + s(12), r.top, r.right - s(24), s(24)), &self.fonts.semi, k.text, LEFT);
                        let b = rect(r.left + s(12), r.top + s(26), r.right - r.left - s(24), s(6));
                        self.well(&c, &b, s(3));
                        let w = ((b.right - b.left) as f32 * self.heat()) as i32;
                        c.round(&RECT { right: b.left + w.max(s(6)), ..b }, s(3), op(ac));
                        continue;
                    }
                    let g = rect(r.left + s(8), r.top + s(5), s(28), s(28));
                    match &it.ev {
                        Some(Ev::OpenMark(u)) => self.badge(&c, u, &it.text, g.left + s(5), g.top + s(5), s(18), self.icons.get(host_of(u))),
                        _ => c.text(it.glyph, &g, &self.fonts.icon, if on { k.text } else { k.dim }, CENTER),
                    }
                    let kw = if it.key.is_empty() { s(12) } else { c.text_width(it.key, &self.fonts.small) + s(18) };
                    c.text(&it.text, &RECT { left: r.left + s(44), top: r.top, right: r.right - kw, bottom: r.bottom }, &self.fonts.ui, k.text, LEFT);
                    c.text(it.key, &RECT { right: r.right - s(12), ..r }, &self.fonts.small, k.dim, RIGHT);
                    if it.on {
                        c.text("\u{E73E}", &rect(r.right - s(34), r.top, s(22), s(38)), &self.fonts.icon, ac, CENTER);
                    }
                }
            }
            Kind::Rename { group, .. } => {
                let (head, label, ok) = match *group {
                    PROFILE_NEW => (tr("Profil baru"), tr("Nama profil"), tr("Buat")),
                    AWAKE_NEW => (tr("Situs yang tidak ditidurkan"), tr("Alamat situs, misalnya spotify.com"), tr("Tambah")),
                    FOLDER_NEW => (tr("Folder baru"), tr("Nama folder"), tr("Buat")),
                    FOLDER_NAME => (tr("Ganti nama folder"), tr("Nama folder"), tr("Simpan")),
                    _ => (tr("Ganti nama grup"), tr("Nama grup"), tr("Simpan")),
                };
                c.text(head, &rect(s(20), s(12), p.w - s(40), s(26)), &self.fonts.title, k.text, LEFT);
                c.text(label, &rect(s(21), s(43), p.w - s(40), s(17)), &self.fonts.small, k.dim, LEFT);
                self.edit_frame(&c, p.w, s(70));
                self.paint_answers(&c, p, ok, true);
            }
            Kind::AddMark { .. } => {
                c.text(tr("Tambah bookmark"), &rect(s(20), s(12), p.w - s(40), s(26)), &self.fonts.title, k.text, LEFT);
                c.text(tr("Nama"), &rect(s(21), s(43), p.w - s(40), s(17)), &self.fonts.small, k.dim, LEFT);
                c.text(tr("Alamat"), &rect(s(21), s(117), p.w - s(40), s(17)), &self.fonts.small, k.dim, LEFT);
                self.edit_frame(&c, p.w, s(70));
                self.edit_frame(&c, p.w, s(144));
                self.paint_answers(&c, p, tr("Simpan"), true);
            }
            Kind::Ask(text, ok, ev, cancel) => {
                c.text(if ev.is_some() { "\u{E7BA}" } else { "\u{E946}" }, &rect(s(24), s(24), s(44), s(44)), &self.fonts.big, ac, CENTER);
                c.para(text, &RECT { left: s(84), top: s(30), right: p.w - s(24), bottom: p.h - s(66) }, &self.fonts.bold, k.text);
                self.paint_answers(&c, p, tr(ok), *cancel);
            }
        }
        drop(c);
        buf.copy_to(dc, 0, 0);
    }
}
