//! Logo situs untuk bookmark yang belum pernah dibuka di Lavaro.
//! Diambil langsung dari situsnya sendiri, tanpa layanan perantara yang bisa melihat isi bookmark.

use crate::engine::stream_bytes;
use crate::google::request;
use crate::store::{host_of, icon_file};
use std::net::{IpAddr, Ipv4Addr, ToSocketAddrs};
use std::path::Path;
use std::time::Duration;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::StructuredStorage::CreateStreamOnHGlobal;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED};
use windows::Win32::UI::Shell::SHCreateMemStream;

const SIDE: u32 = 64;
const DAY: u64 = 24 * 3600;

/// Belum ada, atau sudah cukup lama untuk dicek lagi. Berkas kosong menandai situs yang tidak memberi logo.
pub fn stale(dir: &Path, host: &str) -> bool {
    let Ok(m) = std::fs::metadata(icon_file(dir, host)) else { return true };
    let days = if m.len() == 0 { 3 } else { 30 };
    m.modified().ok().and_then(|t| t.elapsed().ok()).is_some_and(|t| t > Duration::from_secs(days * DAY))
}

/// Ambil logo situs `url` dan simpan. `true` bila ada logo baru.
pub fn fetch(dir: &Path, url: &str) -> bool {
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let file = icon_file(dir, host_of(url));
    match find(url) {
        Some(png) => {
            let tmp = file.with_extension("baru");
            std::fs::write(&tmp, png).is_ok() && std::fs::rename(&tmp, &file).is_ok()
        }
        None => {
            // Logo lama lebih baik daripada tidak ada; yang belum punya ditandai supaya tidak ditanya terus.
            if std::fs::metadata(&file).map_or(true, |m| m.len() == 0) {
                let _ = std::fs::write(&file, []);
            }
            false
        }
    }
}

/// Alamat di internet, bukan komputer ini atau jaringan lokal.
fn public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => {
            let [a, b, ..] = v.octets();
            !(v.is_private() || v.is_loopback() || v.is_link_local() || v.is_multicast() || a == 0 || a >= 240 || a == 100 && (64..128).contains(&b) || a == 198 && (18..20).contains(&b))
        }
        IpAddr::V6(v) => {
            let s = v.segments();
            // Alamat IPv4 yang dibungkus IPv6 (mapped dan NAT64) dinilai dari IPv4-nya.
            let inner = || IpAddr::V4(Ipv4Addr::new((s[6] >> 8) as u8, s[6] as u8, (s[7] >> 8) as u8, s[7] as u8));
            match s {
                [0, 0, 0, 0, 0, 0xffff, ..] | [0x64, 0xff9b, 0, 0, 0, 0, ..] => public(inner()),
                _ => s[0] & 0xe000 == 0x2000, // hanya global unicast
            }
        }
    }
}

/// Boleh diminta? Halaman web tidak boleh mengarahkan Lavaro ke jaringan lokal atau turun ke HTTP.
/// Host bookmark-nya sendiri boleh lokal bila memang berupa alamat lokal yang ditulis pengguna.
fn allowed(url: &str, own: &str, secure: bool) -> bool {
    let Some((scheme, rest)) = url.split_once("://") else { return false };
    if scheme != "https" && (scheme != "http" || secure) {
        return false;
    }
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    if host.is_empty() || host.contains(['@', '\\']) {
        return false;
    }
    let (name, port) = host.split_once(':').unwrap_or((host, if scheme == "https" { "443" } else { "80" }));
    let typed = !name.contains('.') || name.ends_with(".local") || name.parse::<Ipv4Addr>().is_ok();
    if host.eq_ignore_ascii_case(own) && typed {
        return true;
    }
    let Ok(port) = port.parse::<u16>() else { return false };
    (name, port).to_socket_addrs().is_ok_and(|all| {
        let all: Vec<_> = all.collect();
        !all.is_empty() && all.iter().all(|a| public(a.ip()))
    })
}

/// Unduh satu alamat, dengan memeriksa setiap pengalihan.
fn get(url: &str, own: &str, max: usize) -> Option<Vec<u8>> {
    let mut url = url.to_string();
    let secure = url.starts_with("https://");
    for _ in 0..6 {
        if !allowed(&url, own, secure) {
            return None;
        }
        let (code, to, body) = request("GET", &url, "", &[], max, false).ok()?;
        match code {
            200 => return Some(body),
            301 | 302 | 303 | 307 | 308 => url = join(&url, &to)?,
            _ => return None,
        }
    }
    None
}

/// Alamat tujuan pengalihan, yang boleh relatif.
fn join(from: &str, to: &str) -> Option<String> {
    let to = to.split('#').next().filter(|t| !t.is_empty())?;
    let (scheme, rest) = from.split_once("://")?;
    let end = rest.find(['/', '?']).unwrap_or(rest.len());
    let (host, path) = (&rest[..end], rest[end..].split('?').next()?);
    let low = to.to_ascii_lowercase();
    Some(match to {
        _ if low.starts_with("https://") || low.starts_with("http://") => format!("{}{}", &low[..low.find("//")? + 2], &to[low.find("//")? + 2..]),
        _ if to.starts_with("//") => format!("{scheme}:{to}"),
        _ if to.starts_with('/') => format!("{scheme}://{host}{to}"),
        _ if to.split(['/', '?']).next()?.contains(':') => return None,
        _ => format!("{scheme}://{host}{}/{to}", path.rsplit_once('/').map_or("", |(d, _)| d)),
    })
}

fn find(url: &str) -> Option<Vec<u8>> {
    let (scheme, rest) = url.split_once("://")?;
    if scheme != "https" && scheme != "http" {
        return None;
    }
    let host = rest.split(['/', '?', '#']).next().filter(|h| !h.is_empty() && !h.contains('@'))?;
    let root = format!("{scheme}://{host}");
    let get = |u: &str, max| get(u, host, max);
    let quick = get(&format!("{root}/favicon.ico"), 1_000_000).and_then(|b| png(&b));
    if quick.as_ref().is_some_and(|(w, _)| *w >= 32) {
        return quick.map(|(_, p)| p);
    }
    let page = get(&format!("{root}/"), 4_000_000).unwrap_or_default();
    let more = links(&String::from_utf8_lossy(&page), &root).into_iter().take(3).find_map(|u| png(&get(&u, 1_000_000)?));
    match (quick, more) {
        (Some(q), Some(m)) => Some(if m.0 > q.0 { m.1 } else { q.1 }),
        (q, m) => q.or(m).map(|(_, p)| p),
    }
}

/// Alamat logo yang disebut halaman, yang paling pas ukurannya di depan.
fn links(html: &str, root: &str) -> Vec<String> {
    let mut out: Vec<(u32, String)> = Vec::new();
    for tag in html.split('<').filter(|t| t.get(..5).is_some_and(|n| n.eq_ignore_ascii_case("link ") || n.eq_ignore_ascii_case("link\n"))) {
        let tag = tag.split('>').next().unwrap_or("");
        let (rel, href) = (attr(tag, "rel").to_ascii_lowercase(), attr(tag, "href").replace("&amp;", "&"));
        let touch = rel.starts_with("apple-touch-icon");
        let path = href.split(['?', '#']).next().unwrap_or("");
        if !(touch || rel.split_whitespace().any(|r| r == "icon")) || href.is_empty() || path.ends_with(".svg") || attr(tag, "type").contains("svg") {
            continue;
        }
        let full = match href.as_str() {
            h if h.starts_with("https://") || h.starts_with("http://") => href,
            h if h.starts_with("//") => format!("{}:{h}", root.split(':').next().unwrap_or("https")),
            h if h.starts_with('/') => format!("{root}{h}"),
            h if h.contains(':') => continue, // data: dan sejenisnya
            h => format!("{root}/{h}"),
        };
        let size = attr(tag, "sizes").split(['x', 'X']).next().and_then(|n| n.trim().parse().ok()).unwrap_or(if touch { 180 } else { 16 });
        // Ikon biasa didahulukan: ikon sentuh sering berlatar penuh.
        let rank = if size >= 32 { size + if touch { 10_000 } else { 0 } } else { 20_000 - size.min(31) };
        out.push((rank, full));
    }
    out.sort_by_key(|(r, _)| *r);
    out.into_iter().map(|(_, u)| u).collect()
}

fn attr(tag: &str, name: &str) -> String {
    let low = tag.to_ascii_lowercase();
    for (i, _) in low.match_indices(name) {
        let word = low[..i].ends_with(|c: char| c.is_whitespace() || c == '"' || c == '\'');
        let Some(v) = tag[i + name.len()..].trim_start().strip_prefix('=').filter(|_| word) else { continue };
        let v = v.trim_start();
        return match v.chars().next() {
            Some(q @ ('"' | '\'')) => v[1..].split(q).next().unwrap_or("").trim().into(),
            _ => v.split_whitespace().next().unwrap_or("").into(),
        };
    }
    String::new()
}

/// Baca gambar format apa pun yang dikenal Windows, pilih ukuran terbaik, lalu jadikan PNG kecil.
fn png(raw: &[u8]) -> Option<(u32, Vec<u8>)> {
    if raw.len() < 16 {
        return None;
    }
    unsafe {
        let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let from = SHCreateMemStream(Some(raw))?;
        let dec = wic.CreateDecoderFromStream(&from, std::ptr::null(), WICDecodeMetadataCacheOnDemand).ok()?;
        let mut best: Option<(u32, u32, IWICBitmapFrameDecode)> = None;
        for i in 0..dec.GetFrameCount().ok()?.min(24) {
            let Ok(f) = dec.GetFrame(i) else { continue };
            let (mut w, mut h) = (0, 0);
            if f.GetSize(&mut w, &mut h).is_err() || w == 0 || h == 0 || w.max(h) > 4096 {
                continue;
            }
            let good = |w: u32| if w >= SIDE { (1, u32::MAX - w) } else { (0, w) };
            if best.as_ref().is_none_or(|(b, ..)| good(w) > good(*b)) {
                best = Some((w, h, f));
            }
        }
        let (w, h, frame) = best?;
        let mut src: IWICBitmapSource = WICConvertBitmapSource(&GUID_WICPixelFormat32bppBGRA, &frame).ok()?;
        let big = w.max(h);
        let (mut nw, mut nh) = (w, h);
        if big > SIDE {
            (nw, nh) = ((w * SIDE / big).max(1), (h * SIDE / big).max(1));
            let s = wic.CreateBitmapScaler().ok()?;
            s.Initialize(&src, nw, nh, WICBitmapInterpolationModeFant).ok()?;
            src = s.into();
        }
        let to = CreateStreamOnHGlobal(Default::default(), true).ok()?;
        let enc = wic.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null()).ok()?;
        enc.Initialize(&to, WICBitmapEncoderNoCache).ok()?;
        let mut out = None;
        enc.CreateNewFrame(&mut out, std::ptr::null_mut()).ok()?;
        let out = out?;
        out.Initialize(None).ok()?;
        out.SetSize(nw, nh).ok()?;
        out.SetPixelFormat(&mut { GUID_WICPixelFormat32bppBGRA }).ok()?;
        out.WriteSource(&src, std::ptr::null()).ok()?;
        out.Commit().ok()?;
        enc.Commit().ok()?;
        Some((nw.max(nh), stream_bytes(&to)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tautan_logo() {
        let html = r#"<head><LINK rel="shortcut icon" href="/a.ico"><link rel="icon" type="image/svg+xml" href="/b.svg">
            <link href='//cdn.x/c.png?a=1&amp;b=2' sizes="96x96" rel='icon'><link rel="icon" sizes="32x32" href=d.png>
            <link rel="apple-touch-icon" href="https://x.y/t.png"><link rel="stylesheet" href="/icon.css"><link rel="icon" href="data:image/png,1">"#;
        assert_eq!(links(html, "https://x.y"), ["https://x.y/d.png", "https://cdn.x/c.png?a=1&b=2", "https://x.y/t.png", "https://x.y/a.ico"]);
        assert!(links("<link", "https://x.y").is_empty() && links("<línk é", "https://x.y").is_empty());
    }

    #[test]
    fn alamat_lokal_ditolak() {
        for ip in ["127.0.0.1", "10.1.2.3", "172.16.0.1", "192.168.1.1", "169.254.169.254", "100.64.0.1", "0.0.0.0", "255.255.255.255", "::1", "::", "fe80::1", "fd00::1", "::ffff:127.0.0.1", "64:ff9b::c0a8:101"] {
            assert!(!public(ip.parse().unwrap()), "{ip}");
        }
        for ip in ["1.1.1.1", "8.8.8.8", "172.32.0.1", "2606:4700:4700::1111", "::ffff:8.8.8.8"] {
            assert!(public(ip.parse().unwrap()), "{ip}");
        }
        for u in ["http://127.0.0.1/a", "http://localhost:8080/", "https://192.168.1.1/", "file:///c:/a", "http://a@1.1.1.1/", "http://[::1]/", "http://2130706433/", "http://0x7f.1/"] {
            assert!(!allowed(u, "situs.test", false), "{u}");
        }
        assert!(allowed("https://1.1.1.1/a", "situs.test", true) && !allowed("http://1.1.1.1/a", "situs.test", true));
        // Router yang di-bookmark sendiri tetap boleh, tetapi tidak port atau alamat lokal lain.
        assert!(allowed("http://192.168.1.1/x.ico", "192.168.1.1", false));
        assert!(!allowed("http://192.168.1.1:81/", "192.168.1.1", false) && !allowed("http://192.168.1.2/", "192.168.1.1", false));
    }

    #[test]
    fn pengalihan() {
        let j = |to| join("https://a.b/x/y?q=/1", to);
        assert_eq!(j("HTTPS://C.d/e#f").as_deref(), Some("https://C.d/e"));
        assert_eq!(j("//c.d/e").as_deref(), Some("https://c.d/e"));
        assert_eq!(j("/e").as_deref(), Some("https://a.b/e"));
        assert_eq!(j("e?z=1:2").as_deref(), Some("https://a.b/x/e?z=1:2"));
        assert_eq!((j("file:///c:/"), j("")), (None, None));
        assert_eq!(join("https://a.b", "e").as_deref(), Some("https://a.b/e"));
        // Situs publik yang mengalihkan ke komputer ini: server lokalnya tidak boleh dihubungi.
        use std::io::{Read, Write};
        let (site, inner) = (std::net::TcpListener::bind("127.0.0.1:0").unwrap(), std::net::TcpListener::bind("127.0.0.1:0").unwrap());
        inner.set_nonblocking(true).unwrap();
        let (own, to) = (site.local_addr().unwrap().to_string(), inner.local_addr().unwrap());
        std::thread::spawn(move || {
            for (i, c) in site.incoming().enumerate() {
                let mut c = c.unwrap();
                let _ = c.read(&mut [0u8; 2048]);
                let go = if i == 0 { "/lagi".to_string() } else { format!("http://{to}/rahasia") };
                write!(c, "HTTP/1.1 302 Found\r\nLocation: {go}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
            }
        });
        assert_eq!(get(&format!("http://{own}/"), &own, 1000), None);
        assert!(inner.accept().is_err());
    }

    #[test]
    fn jadi_png() {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let (w, p) = png(include_bytes!("../assets/lavaro.ico")).unwrap();
        assert!(w == 64 && p.starts_with(b"\x89PNG"));
        assert!(png(b"<!doctype html><title>404</title>").is_none());
    }
}
