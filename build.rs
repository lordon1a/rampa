fn main() {
    // Kaynak dil Türkçe; İngilizce dil/en/LC_MESSAGES/rampa.po'dan exe'ye gömülür.
    // Bağlam (msgctxt) yok: aynı metin her bileşende aynı çevrilir.
    let ayar = slint_build::CompilerConfiguration::new()
        .with_bundled_translations("dil")
        .with_default_translation_context(slint_build::DefaultTranslationContext::None);
    slint_build::compile_with_config("ui/app.slint", ayar).expect("slint derlenemedi");
    println!("cargo:rerun-if-changed=dil");
}
