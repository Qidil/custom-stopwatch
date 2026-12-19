fn main() {
    println!("cargo:rerun-if-changed=resources/app.rc");
    println!("cargo:rerun-if-changed=resources/icon.ico");

    // GPUI sudah meng-embed manifest sendiri lewat `windows-manifest`; di sini
    // hanya ikon, jadi manifest-nya opsional agar tidak terjadi bentrok.
    embed_resource::compile("resources/app.rc", embed_resource::NONE)
        .manifest_optional()
        .expect("resource ikon Windows gagal dikompilasi");
}
