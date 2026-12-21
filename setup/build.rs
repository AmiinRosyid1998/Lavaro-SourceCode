fn main() {
    println!("cargo:rerun-if-changed=../assets/madify.ico");
    println!("cargo:rerun-if-changed=../dist/Madify.exe");
    let mut res = winresource::WindowsResource::new();
    res.set_icon("../assets/madify.ico");
    res.set("ProductName", "Madify");
    res.set("FileDescription", "Madify Setup");
    // Tanpa manifest ini Windows menebak "setup" butuh hak admin; Madify dipasang per pengguna.
    res.set_manifest(
        r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
<trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges>
<requestedExecutionLevel level="asInvoker" uiAccess="false"/>
</requestedPrivileges></security></trustInfo></assembly>"#,
    );
    res.compile().expect("gagal menanam ikon ke exe");
}
