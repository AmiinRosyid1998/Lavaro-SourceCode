use super::*;
use std::io::{Read, Write};

#[test]
fn banding_versi() {
    assert!(newer("v1.0.1", "1.0.0") && newer("1.10", "1.9.9") && newer("2", "1.99.99"));
    assert!(!newer("1.0.0", "1.0.0") && !newer("0.9", "1.0.0") && !newer("beta", "1.0.0") && !newer("1.0.0.1", "1.0.0"));
}

#[test]
fn sumber_rilis() {
    assert!(releases("").is_none());
    let (api, trusted) = releases("https://github.com/contoh/Lavaro/").unwrap();
    assert_eq!(api, "https://api.github.com/repos/contoh/Lavaro/releases/latest");
    assert_eq!(trusted, "https://github.com/contoh/Lavaro/releases/download/");
}

/// Server tiruan menggantikan GitHub: sidik cocok diterima, sidik salah dan alamat asing ditolak.
#[test]
fn unduh_dan_cocokkan_sidik() {
    let srv = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}/", srv.local_addr().unwrap());
    let good: String = sha256(b"ISI INSTALLER").iter().map(|b| format!("{b:02X}")).collect();
    let json = |sha: &str, host: &str| {
        format!(r#"{{"tag_name":"v9.1.0","assets":[{{"name":"Lavaro-Setup.exe","browser_download_url":"{host}setup","digest":"sha256:{sha}"}}]}}"#)
    };
    let with = |sha: &str, version: &str| {
        let sig = format!(r#"{{"name":"Lavaro-Setup.exe.sig","browser_download_url":"{base}sig"}},"#);
        json(sha, &base).replace("v9.1.0", version).replace(r#""assets":["#, &format!(r#""assets":[{sig}"#))
    };
    let pages = [
        json(&good, &base),
        json(&"0".repeat(64), &base),
        json(&good, "http://lain.test/"),
        with(&good, "v9.1.0"),
        with(&good, "v9.2.0"),
        with(&"0".repeat(64), "v9.1.0"),
    ];
    std::thread::spawn(move || {
        for c in srv.incoming() {
            let mut c = c.unwrap();
            let mut b = [0u8; 2048];
            let n = c.read(&mut b).unwrap();
            let req = String::from_utf8_lossy(&b[..n]).into_owned();
            let body = match req.split(' ').nth(1).unwrap() {
                "/setup" => "ISI INSTALLER",
                "/sig" => crate::sign::tests::UPDATE,
                p => &pages[p[1..].parse::<usize>().unwrap()],
            };
            write!(c, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
        }
    });
    let dir = std::env::temp_dir().join(format!("lavaro-uji-update-{}", std::process::id()));
    let n = check_with("", &format!("{base}0"), &base).unwrap();
    assert_eq!(n.version, "9.1.0");
    let f = fetch(&n, &dir).unwrap();
    assert_eq!(std::fs::read(&f).unwrap(), b"ISI INSTALLER");
    // Installer yang ditukar sesudah diunduh tidak dijalankan, dan selama ditahan tidak bisa ditukar.
    let held = hold(&n, &f).unwrap();
    assert!(std::fs::write(&f, b"PALSU").is_err());
    drop(held);
    std::fs::write(&f, b"PALSU").unwrap();
    assert!(hold(&n, &f).is_err());
    std::fs::remove_file(&f).unwrap();
    assert!(fetch(&check_with("", &format!("{base}1"), &base).unwrap(), &dir).is_err());
    assert!(!f.exists());
    assert!(check_with("", &format!("{base}2"), &base).is_none());
    // Dengan kunci penanda tangan: hanya rilis yang ditandatangani yang ditawarkan.
    use crate::sign::tests::EC;
    assert_eq!(check_with(EC, &format!("{base}3"), &base).unwrap().version, "9.1.0");
    assert!(check_with(EC, &format!("{base}0"), &base).is_none()); // tanpa tanda tangan
    assert!(check_with(EC, &format!("{base}4"), &base).is_none()); // tanda tangan untuk versi lain
    assert!(check_with(EC, &format!("{base}5"), &base).is_none()); // sidiknya diganti
    assert!(check_with("rusak", &format!("{base}3"), &base).is_none());
    std::fs::remove_dir_all(&dir).unwrap();
}
