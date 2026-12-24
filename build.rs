fn main() {
    // Cari DLL hanya di System32, bukan di folder exe (misalnya Downloads) yang bisa ditulisi program lain.
    println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
    // Sakelar uji mengalihkan pembaruan dan token ke server lain, jadi tidak boleh ikut ke rilis.
    for name in ["LAVARO_UJI_UPDATE", "LAVARO_UJI_GOOGLE"] {
        println!("cargo:rerun-if-env-changed={name}");
        if std::env::var_os(name).is_some() && std::env::var("PROFILE").as_deref() == Ok("release") {
            panic!("{name} hanya untuk build uji; hapus dulu sebelum membuat rilis");
        }
    }
    // Kunci publik penanda tangan pembaruan (opsional), dibuat dengan sign-update.ps1.
    println!("cargo:rerun-if-changed=assets/update.pub");
    let signer = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("update.pub");
    std::fs::write(signer, std::fs::read("assets/update.pub").unwrap_or_default()).unwrap();
    // Client ID Google (opsional) ditanam bila google.json ada di folder ini.
    println!("cargo:rerun-if-changed=google.json");
    let out = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("google.json");
    std::fs::write(out, std::fs::read("google.json").unwrap_or_default()).unwrap();
    println!("cargo:rerun-if-changed=assets/lavaro.ico");
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/lavaro.ico");
    // Metadata PE lengkap: peramban antivirus lebih jarang salah-tandai berkas yang
    // identitasnya jelas (nama perusahaan, hak cipta, versi) ketimbang berkas kosong.
    res.set("ProductName", "Lavaro");
    res.set("FileDescription", "Lavaro Browser");
    res.set("CompanyName", "Lavaro");
    res.set("LegalCopyright", "Copyright (C) 2026 Madriztra. Lisensi MIT.");
    res.set("OriginalFilename", "Lavaro.exe");
    // Manifest aplikasi: asInvoker (tanpa minta admin) + daftar OS yang didukung.
    // Tidak menyetel dpiAware di sini; DPI tetap diatur lewat kode (main.rs) agar
    // perilaku penskalaan tidak berubah.
    res.set_manifest(MANIFEST);
    res.compile().expect("gagal menanam resource ke exe");
}

const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity type="win32" name="Lavaro.Lavaro" version="1.3.0.0" processorArchitecture="*"/>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges>
    <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
  </requestedPrivileges></security></trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application>
    <supportedOS Id="{35138b9a-5d96-4fbd-8e2d-a2440225f93a}"/>
    <supportedOS Id="{4a2f28e3-53b9-4441-ba9c-d69d4a4a6e38}"/>
    <supportedOS Id="{1f676c76-80e1-4239-95bb-83d0f6d0da78}"/>
    <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
  </application></compatibility>
</assembly>"#;
