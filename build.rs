fn main() {
    // Kaynak dil Türkçe; İngilizce dil/en/LC_MESSAGES/rampa.po'dan exe'ye gömülür.
    // Bağlam (msgctxt) yok: aynı metin her bileşende aynı çevrilir.
    let ayar = slint_build::CompilerConfiguration::new()
        .with_bundled_translations("dil")
        .with_default_translation_context(slint_build::DefaultTranslationContext::None);
    slint_build::compile_with_config("ui/app.slint", ayar).expect("slint derlenemedi");
    println!("cargo:rerun-if-changed=dil");
    // exe simgesi (Gezgin, görev çubuğu, masaüstü kısayolu): ui/img/simge.ico, araclar/simge.py üretir
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("ui/img/simge.ico");
        r.set("FileDescription", "Rampa");
        r.set("ProductName", "Rampa");
        r.compile().expect("simge gömülemedi");
        println!("cargo:rerun-if-changed=ui/img/simge.ico");
    }
}
