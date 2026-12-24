//! Sambutan pertama kali (animasi, tampilan, preferensi, akun) dan kartu akun Google.
use super::ui::*;
use super::glass::{ink, wall_colors};
use super::*;
use crate::google::{self, Account};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::Arc;

pub struct Intro {
    step: u8,
    since: Instant,
}

type LoginResult = Result<(Account, Vec<u8>, String), String>;
pub struct Login {
    rx: Receiver<LoginResult>,
    stop: Arc<AtomicBool>,
}

impl Drop for Login {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// Melewati sasaran sedikit lalu kembali, untuk kemunculan logo.
fn bounce(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.7 * t * t * t + 1.7 * t * t
}

impl App {
    // ---- akun ----

    pub(super) fn load_account(&mut self) {
        if !self.private {
            self.account = load(&self.dir, "akun.json");
            self.load_photo();
        }
    }

    fn load_photo(&mut self) {
        self.photo = self.account.as_ref().and_then(|_| Image::from_file(&self.dir.join("akun-foto"))).map(Rc::new);
    }

    pub(super) fn first_name(&self) -> Option<&str> {
        self.account.as_ref().and_then(|a| a.name.split_whitespace().next())
    }

    pub(super) fn login(&mut self) {
        let Some(cfg) = google::config(&self.dir) else {
            self.modals.push(Modal::Msg(
                tr("Login Google butuh berkas google.json dari Google Cloud di samping Lavaro.exe. Langkahnya ada di README.md.").into(),
            ));
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        self.login = Some(Login { rx, stop: stop.clone() });
        let (hwnd, drive) = (self.hwnd.0 as isize, self.set.drive_sync);
        std::thread::spawn(move || {
            let r = google::login(&cfg, &stop, drive, |url| unsafe {
                windows::Win32::UI::Shell::ShellExecuteW(None, w!("open"), &HSTRING::from(url), None, None, SW_SHOWNORMAL);
            });
            let _ = tx.send(r);
            let _ = unsafe { PostMessageW(Some(HWND(hwnd as _)), WM_LOGIN, WPARAM(0), LPARAM(0)) };
        });
    }

    pub(super) fn login_done(&mut self) {
        let Some(r) = self.login.as_ref().and_then(|l| l.rx.try_recv().ok()) else { return };
        self.login = None;
        match r {
            Ok((a, photo, refresh)) => {
                self.photo = None; // GDI+ mengunci berkas lama selama gambarnya dipakai
                let file = self.dir.join("akun-foto");
                let _ = if photo.is_empty() { std::fs::remove_file(&file) } else { std::fs::write(&file, photo) };
                Self::store(&self.dir, &mut self.save_warned, &mut self.modals, "akun.json", &a);
                self.account = Some(a);
                self.load_photo();
                if self.set.drive_sync {
                    self.save_refresh(&refresh);
                    self.start_sync();
                }
            }
            Err(e) => self.modals.push(Modal::Msg(format!("{}\n\n{e}", tr("Login gagal. Coba lagi.")))),
        }
    }

    pub(super) fn logout(&mut self) {
        self.account = None;
        self.photo = None;
        for f in ["akun.json", "akun-foto"] {
            let _ = std::fs::remove_file(self.dir.join(f));
        }
        self.forget_sync();
    }

    pub(super) fn avatar(&self, c: &Canvas, r: &RECT) {
        let half = (r.right - r.left) / 2;
        let ac = self.ac();
        self.bead(c, r, ac);
        match (&self.photo, self.first_name().and_then(|n| n.chars().next())) {
            (Some(p), _) => c.image_round(p, &inset(r, self.s(1)), half - self.s(1)),
            (None, Some(ch)) => c.text(&ch.to_uppercase().collect::<String>(), r, if half > self.s(16) { &self.fonts.title } else { &self.fonts.semi }, ink(ac), CENTER),
            _ => c.text("\u{E77B}", r, &self.fonts.sym, ink(ac), CENTER),
        }
    }

    /// Kartu akun, dipakai di pengaturan dan di sambutan. Tingginya 104.
    pub(super) fn account_card(&mut self, c: &Canvas, r: RECT) {
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        self.fx.first.set(false);
        self.avatar(c, &rect(r.left + s(20), r.top + s(20), s(64), s(64)));
        let (title, sub, label, hit, main) = match (&self.account, &self.login) {
            (Some(a), _) => {
                let status = match self.sync_state {
                    1 => tr("menyinkronkan…"),
                    3 => tr("sinkron tertunda"),
                    _ if self.refresh.is_some() => tr("tersinkron lewat Drive"),
                    _ => "",
                };
                let sub = if status.is_empty() { a.email.clone() } else { format!("{} · {}", a.email, status) };
                (a.name.clone(), sub, "Keluar dari akun", Hit::Logout, false)
            }
            (None, Some(_)) => (
                tr("Menunggu di browser…").to_string(), tr("Selesaikan login di browser yang baru terbuka").to_string(), "Batal", Hit::Logout, false,
            ),
            _ => {
                let ready = google::config(&self.dir).is_some();
                let sub = if ready { tr("Nama dan foto profilmu tampil di Lavaro") } else { tr("Login Google belum aktif: berkas google.json belum ada") };
                (tr("Belum masuk").to_string(), sub.to_string(), "Masuk dengan Google", Hit::Login, ready)
            }
        };
        let bw = c.text_width(tr(label), &self.fonts.semi) + s(40);
        let b = rect(r.right - s(20) - bw, r.top + s(33), bw, s(38));
        let l = r.left + s(102);
        c.text(&title, &RECT { left: l, top: r.top + s(28), right: b.left - s(12), bottom: r.top + s(54) }, &self.fonts.title, k.text, LEFT);
        c.text(&sub, &RECT { left: l, top: r.top + s(54), right: b.left - s(12), bottom: r.top + s(76) }, &self.fonts.small, k.dim, LEFT);
        self.pill(c, b, "", label, hit, main);
    }

    // ---- sambutan ----

    pub(super) fn intro_start(&mut self) {
        self.intro = Some(Intro { step: 0, since: Instant::now() });
        self.scroll = 0;
        let _ = unsafe { SetFocus(Some(self.hwnd)) };
    }

    /// Benar selama ada yang bergerak cepat; percikan bara di layar pertama cukup 30 gambar per detik.
    pub(super) fn intro_moving(&self) -> bool {
        self.intro.as_ref().is_some_and(|i| i.since.elapsed() < Duration::from_millis(if i.step == 0 { 2600 } else { 500 }))
    }

    /// 0 = lanjut, 1 = kembali, 2 = lewati semua.
    pub(super) fn intro_go(&mut self, how: u8) {
        let Some(i) = &mut self.intro else { return };
        match (how, i.step) {
            (0, 0..=2) => i.step += 1,
            (1, 1..) => i.step -= 1,
            _ => {
                self.intro = None;
                self.set.welcomed = true;
                self.save_settings();
                self.focus_content();
                return;
            }
        }
        i.since = Instant::now();
    }

    pub(super) fn paint_intro(&mut self, buf: &Surface) {
        let Some(i) = &self.intro else { return };
        let (step, t) = (i.step, if self.fx.calm { 9.0 } else { i.since.elapsed().as_secs_f32() });
        let (w, h) = (buf.w, buf.h);
        self.prepare_wall(buf.dc, w, h);
        self.wall_frost(self.dark || step == 0);
        let c = Canvas::new(buf.dc);
        let all = rect(0, 0, w, h);
        c.fill(&all, 0x101114);
        if let Some((_, sf)) = &self.wall {
            if sf.w == w && sf.h == h { sf.copy_to(buf.dc, 0, 0) } else { sf.stretch_to(buf.dc, 0, 0, w, h) }
        }
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        if step == 0 {
            c.shade(&all, ((200.0 * (1.0 - ease(t / 1.2))) as u32) << 24 | 0x08080a);
            self.paint_hello(&c, w, h, t);
        } else {
            self.paint_choices(&c, buf, w, h, step, ease(t / 0.45));
            // langkah yang sedang dibuka
            for n in 0..3 {
                let on = n + 1 == step as i32;
                let dw = if on { s(26) } else { s(8) };
                let x = w / 2 - s(31) + n * s(18) + if n + 1 > step as i32 { s(18) } else { 0 };
                c.round(&rect(x, h - s(30), dw, s(8)), s(4), if on { 0xffff_ffff } else { 0x66ff_ffff });
            }
        }
        // tombol jendela tetap ada
        for (n, (g, hit)) in [("\u{E8BB}", Hit::Close), ("\u{E922}", Hit::Max), ("\u{E921}", Hit::Min)].into_iter().enumerate() {
            let r = rect(w - s(46) * (n as i32 + 1), 0, s(46), s(40));
            let v = self.glow(hit);
            let b = rect(r.left + s(8), s(6), s(30), s(30));
            c.round(&b, s(15), 0x6000_0000);
            if v > 0.0 {
                c.round(&b, s(15), ((v * 200.0) as u32) << 24 | if hit == Hit::Close { 0xd6303c } else { 0x6a6c74 });
            }
            c.text(g, &b, &self.fonts.tiny, 0xffffff, CENTER);
            self.hits.push((r, hit));
        }
    }

    /// Sambutan: satu lembar kaca mengembang dari tengah, lalu isinya muncul berurutan.
    fn paint_hello(&mut self, c: &Canvas, w: i32, h: i32, t: f32) {
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let k = wall_colors(self.set.accent);
        let grow = ease((t - 0.1) / 0.7);
        if grow <= 0.0 {
            return;
        }
        let (cx, cy) = (w / 2, h / 2);
        let (pw, ph) = (s(560).min(w - s(24)), s(430).min(h - s(60)));
        let (gw, gh) = ((pw as f32 * (0.72 + 0.28 * grow)) as i32, (ph as f32 * (0.72 + 0.28 * grow)) as i32);
        let panel = rect(cx - gw / 2, cy - gh / 2, gw, gh);
        self.frosted(c, &panel, s(36), 0, true, &k);
        // Kilau melintas sekali di tepi atas kaca.
        let p = (t - 0.5) / 0.9;
        if p > 0.0 && p < 1.0 {
            let x = panel.left + (gw as f32 * p) as i32;
            c.rim_spot(&panel, s(36), s(2), x, panel.top, s(200), (((1.0 - (p * 2.0 - 1.0).abs()) * 255.0) as u32) << 24 | 0xffffff);
        }
        let top = cy - ph / 2;
        let d = (s(96) as f32 * bounce((t - 0.3) / 0.6)).max(0.0) as i32;
        if t > 0.3 {
            c.logo(cx - d / 2, top + s(80) - d / 2, d);
        }
        let under = lerp(k.page, 0x808080, 0.12);
        let line = |text: &str, at: f32, y: i32, height: i32, f: &Font, col: u32| {
            let p = ease((t - at) / 0.5);
            if p > 0.0 {
                let y = y + (s(18) as f32 * (1.0 - p)) as i32;
                c.text(text, &rect(cx - pw / 2 + s(12), y, pw - s(24), height), f, lerp(under, col, p), CENTER);
            }
        };
        line(tr("Selamat datang di Lavaro"), 0.6, top + s(138), s(50), &self.fonts.hello, k.text);
        line(tr("Ringan, hangat, dan sepenuhnya milikmu"), 0.75, top + s(188), s(28), &self.fonts.bold, k.dim);
        let p = ease((t - 0.95) / 0.5);
        if p > 0.0 {
            // Komponennya mengikuti mode; panel ini selalu gelap.
            let was = std::mem::replace(&mut self.dark, true);
            let y = top + s(240) + (s(24) as f32 * (1.0 - p)) as i32;
            // bahasa dipilih paling awal
            let n = crate::lang::LANGS.map(|l| l.0);
            let half = (n.iter().map(|l| c.text_width(l, &self.fonts.semi) + s(26)).sum::<i32>() + s(8)) / 2;
            self.segments(c, cx + half, y + s(18), &n, self.set.lang, LANG);
            self.pill(c, rect(cx - s(90), y + s(62), s(180), s(46)), "", "Mulai", Hit::Intro(0), true);
            let r = rect(cx - s(60), y + s(118), s(120), s(30));
            c.text(tr("Lewati"), &r, &self.fonts.ui, lerp(k.dim, k.text, self.glow(Hit::Intro(2))), CENTER);
            self.hits.push((r, Hit::Intro(2)));
            self.dark = was;
        }
    }

    fn paint_choices(&mut self, c: &Canvas, buf: &Surface, w: i32, h: i32, step: u8, e: f32) {
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let cw = s(760).min(w - s(24));
        let ch = s(if step == 3 { 330 } else { 548 }).min(h - s(84));
        let x = (w - cw) / 2 + (s(70) as f32 * (1.0 - e)) as i32;
        let y = ((h - ch) / 2 - s(8)).max(s(38));
        let card = rect(x, y, cw, ch);
        let dark = self.dark;
        self.frosted(c, &card, s(30), 0, dark, &k);
        self.fx.first.set(true);
        let (title, sub) = match step {
            1 => (tr("Pilih suasanamu"), tr("Wallpaper di belakang langsung ikut berubah")),
            2 => (tr("Atur sesukamu"), tr("Semua ini bisa diubah lagi di Pengaturan")),
            _ => (tr("Siapa yang memakai Lavaro?"), tr("Masuk kalau mau disapa dengan namamu. Boleh dilewati.")),
        };
        c.logo(x + s(24), y + s(22), s(42));
        c.text(title, &rect(x + s(80), y + s(16), cw - s(100), s(34)), &self.fonts.head, k.text, LEFT);
        c.text(sub, &rect(x + s(80), y + s(50), cw - s(100), s(22)), &self.fonts.ui, k.dim, LEFT);
        let (l, iw) = (x + s(20), cw - s(40));
        let mut yy = y + s(88);
        let rh = s(70);
        let right = l + iw - s(18);
        match step {
            1 => {
                let tw = (iw - s(24)) / 3;
                let th = (tw * 9 / 16).min((ch - s(88 + 78 * 2 + 62 + 52)) / 2).max(s(20));
                let _ = buf;
                self.make_thumbs(tw, th);
                for i in 0..scene::NAMES.len() as i32 {
                    let r = rect(l + (i % 3) * (tw + s(12)), yy + (i / 3) * (th + s(26)), tw, th);
                    self.wall_tile(c, r, i as usize);
                }
                yy += 2 * (th + s(26)) + s(4);
                self.accent_row(c, rect(l, yy, iw, rh));
                yy += rh;
                self.mode_row(c, rect(l, yy, iw, rh));
            }
            2 => {
                let names: Vec<&str> = ENGINES.iter().map(|e| e.0).collect();
                self.pick_row(c, rect(l, yy, iw, rh), "\u{E721}", "Mesin pencari", "Dipakai saat ketikan bukan alamat", &names, self.set.engine, ENGINE);
                yy += rh;
                self.limit_row(c, rect(l, yy, iw, rh));
                for (g, t, u, i) in [
                    ("\u{EA18}", "Blokir iklan dan pelacak", "Iklan, pelacak, dan jejak", 0),
                    ("\u{E81C}", "Pulihkan tab saat Lavaro dibuka", "Halaman baru dimuat ketika tabnya diklik", 2),
                    ("\u{E734}", "Bar bookmark", "Deretan bookmark di bawah kotak alamat", 1),
                ] {
                    yy += rh;
                    self.toggle_row(c, rect(l, yy, iw, rh), g, t, tr(u), i);
                }
            }
            _ => {
                self.account_card(c, rect(l, yy, iw, s(104)));
                yy += s(116);
                c.text(tr("Hanya nama, email, dan foto yang disimpan, di komputer ini saja"), &rect(l, yy, iw, s(24)), &self.fonts.small, k.dim, CENTER);
            }
        }
        let _ = right;
        let by = card.bottom - s(56);
        self.pill(c, rect(l, by, s(120), s(40)), "", "Kembali", Hit::Intro(1), false);
        let label = if step == 3 { "Mulai jelajah" } else { "Lanjutkan" };
        let bw = (c.text_width(tr(label), &self.fonts.semi) + s(48)).max(s(140));
        self.pill(c, rect(l + iw - bw, by, bw, s(40)), "", label, Hit::Intro(0), true);
    }
}
