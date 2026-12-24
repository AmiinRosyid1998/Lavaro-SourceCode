//! Pembaruan: baca rilis terbaru di GitHub, unduh installernya, dan cocokkan sidik SHA-256.
//! Bila assets/update.pub ada saat build, rilis juga wajib ditandatangani dengan kunci privatnya (lihat sign-update.ps1).
//! Alamat repo diambil dari `repository` di Cargo.toml. Selama baris itu tidak ada, pembaruan mati.
use crate::google::{http, sha256};
use crate::sign::{verify, Kind};
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct News {
    pub version: String,
    url: String,
    sha: String,
}

pub enum Msg {
    News(News),
    Ready(News, PathBuf),
    Failed(String),
}

const SETUP: &str = "Lavaro-Setup.exe";
const SIGN: &str = "Lavaro-Setup.exe.sig";

/// Kunci publik penanda tangan rilis (PEM), kosong bila belum dibuat.
static SIGNER: &str = include_str!(concat!(env!("OUT_DIR"), "/update.pub"));

/// Benar bila tanda tangannya cocok untuk versi dan sidik ini. Versinya ikut ditandatangani,
/// supaya installer lama yang sah tidak bisa ditawarkan sebagai versi baru.
fn signed(pem: &str, version: &str, sha: &str, sig: &str) -> bool {
    let key: String = pem.lines().filter(|l| !l.starts_with("-----")).collect();
    let msg = format!("Lavaro update\n{version}\n{sha}\n");
    let (Some(key), Some(sig)) = (crate::crx::unb64(&key), crate::crx::unb64(sig)) else { return false };
    verify(Kind::Ecdsa, &key, &[msg.as_bytes()], &sig)
}

/// (alamat API rilis, awalan alamat unduhan yang dipercaya)
pub fn source() -> Option<(String, String)> {
    if let Some(t) = option_env!("LAVARO_UJI_UPDATE") {
        return Some((format!("{t}latest"), t.into())); // hanya untuk build uji
    }
    releases(env!("CARGO_PKG_REPOSITORY"))
}

fn releases(repo: &str) -> Option<(String, String)> {
    let repo = repo.trim_end_matches('/');
    let path = repo.strip_prefix("https://github.com/")?;
    Some((format!("https://api.github.com/repos/{path}/releases/latest"), format!("{repo}/releases/download/")))
}

fn numbers(v: &str) -> Option<[u32; 3]> {
    let v = v.trim().trim_start_matches(['v', 'V']);
    let mut n = [0; 3];
    for (i, p) in v.split('.').enumerate() {
        *n.get_mut(i)? = p.parse().ok()?;
    }
    Some(n)
}

/// Benar bila `new` lebih baru dari `now`. Versi yang tidak terbaca dianggap tidak baru.
fn newer(new: &str, now: &str) -> bool {
    matches!((numbers(new), numbers(now)), (Some(a), Some(b)) if a > b)
}

/// Rilis terbaru, bila lebih baru dari versi ini dan installernya punya sidik.
pub fn check(api: &str, trusted: &str) -> Option<News> {
    check_with(SIGNER, api, trusted)
}

fn check_with(signer: &str, api: &str, trusted: &str) -> Option<News> {
    let raw = http("GET", api, "Accept: application/vnd.github+json", &[]).ok()?;
    let v: serde_json::Value = serde_json::from_slice(&raw).ok()?;
    let tag = v.get("tag_name")?.as_str()?;
    if !newer(tag, env!("CARGO_PKG_VERSION")) {
        return None;
    }
    let asset = |name: &str| v.get("assets")?.as_array()?.iter().find(|a| a.get("name").and_then(|n| n.as_str()) == Some(name));
    let link = |a: &serde_json::Value| {
        let url = a.get("browser_download_url")?.as_str()?;
        url.to_ascii_lowercase().starts_with(&trusted.to_ascii_lowercase()).then(|| url.to_string())
    };
    let a = asset(SETUP)?;
    let url = link(a)?;
    let sha = a.get("digest")?.as_str()?.strip_prefix("sha256:")?.to_ascii_lowercase();
    let version = tag.trim().trim_start_matches(['v', 'V']);
    if !signer.trim().is_empty() {
        let sig = http("GET", &link(asset(SIGN)?)?, "", &[]).ok()?;
        if !signed(signer, version, &sha, &String::from_utf8_lossy(&sig)) {
            return None;
        }
    }
    Some(News { version: version.into(), url, sha })
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect()
}

/// Unduh installer ke folder baru bernama acak di dalam `dir`, supaya tidak ada DLL titipan di sebelahnya.
/// Berkas yang sidiknya tidak cocok tidak pernah ditulis.
pub fn fetch(n: &News, dir: &Path) -> Result<PathBuf, String> {
    let raw = http("GET", &n.url, "", &[])?;
    if hex(&sha256(&raw)) != n.sha {
        return Err("SHA-256".into());
    }
    let _ = std::fs::remove_dir_all(dir); // sisa pembaruan sebelumnya
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let dir = dir.join(crate::google::random()?);
    std::fs::create_dir(&dir).map_err(|e| e.to_string())?;
    let file = dir.join(SETUP);
    std::fs::write(&file, raw).map_err(|e| e.to_string())?;
    Ok(file)
}

/// Buka installer dengan menolak penulis lain, lalu cocokkan lagi sidiknya.
/// Selama berkas yang dikembalikan masih terbuka, isinya tidak bisa ditukar.
fn hold(n: &News, setup: &Path) -> std::io::Result<std::fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    let mut f = std::fs::OpenOptions::new().read(true).share_mode(1).open(setup)?; // FILE_SHARE_READ
    let mut raw = Vec::new();
    std::io::Read::read_to_end(&mut f, &mut raw)?;
    if hex(&sha256(&raw)) != n.sha {
        return Err(std::io::Error::other("SHA-256"));
    }
    Ok(f)
}

/// Jalankan installer untuk mengganti `exe`.
pub fn launch(n: &News, setup: &Path, exe: &Path) -> std::io::Result<()> {
    let _held = hold(n, setup)?;
    std::process::Command::new(setup).arg("--update").arg(exe).spawn().map(|_| ())
}

#[cfg(test)]
#[path = "update_test.rs"]
mod tests;
