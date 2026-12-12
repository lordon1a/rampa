fn main() {
    // Kaynak dil Türkçe; İngilizce dil/en/LC_MESSAGES/rampa.po'dan exe'ye gömülür.
    // Bağlam (msgctxt) yok: aynı metin her bileşende aynı çevrilir.
    let ayar = slint_build::CompilerConfiguration::new()
        .with_bundled_translations("dil")
        .with_default_translation_context(slint_build::DefaultTranslationContext::None);
    slint_build::compile_with_config("ui/app.slint", ayar).expect("slint derlenemedi");
    println!("cargo:rerun-if-changed=dil");
    println!("cargo::rustc-check-cfg=cfg(rampa_tuslar)");
    nabiz_gom();
    // exe simgesi (Gezgin, görev çubuğu, masaüstü kısayolu): ui/img/simge.ico, araclar/simge.py üretir
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("ui/img/simge.ico");
        r.set("FileDescription", "Rampa");
        r.set("ProductName", "Rampa");
        r.set("CompanyName", "Rampa");
        r.set("LegalCopyright", "Copyright (C) 2026 Rampa");
        r.set("OriginalFilename", "rampa.exe");
        r.compile().expect("simge gömülemedi");
        println!("cargo:rerun-if-changed=ui/img/simge.ico");
        tuslar_dll_hazirla();
    }
}

fn tuslar_dll_hazirla() {
    use std::path::PathBuf;
    use std::process::Command;

    let kok = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let tuslar = kok.join("tuslar");
    let hedef_dir = tuslar.join("target");
    let dll = hedef_dir.join("release").join("rampa_tuslar.dll");

    // .cargo/config.toml (gömülü C çalışma kütüphanesi) değişirse DLL de yeniden derlenir
    println!("cargo:rerun-if-changed={}", kok.join(".cargo").join("config.toml").display());
    for iz in ["Cargo.toml", "build.rs", "xinput1_4.def", "src"] {
        println!("cargo:rerun-if-changed={}", tuslar.join(iz).display());
    }

    // tuslar, larp-core/larp-formats'ı repo dışındaki ../larp-src'den alır. GitHub zip'inde yok:
    // o zaman (hazır DLL de yoksa) Rampa tuş simgesi/mod yükleyici DLL'i olmadan derlenir.
    let larp_src = kok.join("..").join("larp-src").join("crates").join("larp-core").join("Cargo.toml");
    println!("cargo:rerun-if-changed={}", larp_src.display());
    if !larp_src.is_file() {
        if dll.is_file() {
            println!("cargo:warning=larp-src bulunamadı; hazır rampa_tuslar.dll kullanılıyor: {}", dll.display());
            println!("cargo:rustc-cfg=rampa_tuslar");
            println!("cargo:rustc-env=RAMPA_TUSLAR_DLL={}", dll.display());
        } else {
            println!(
                "cargo:warning=larp-src bulunamadı ({}); Rampa klavye tuş simgesi ve mod yükleyici DLL'i (xinput1_4) olmadan derleniyor",
                larp_src.display()
            );
        }
        return;
    }

    let dll_zamani = dll.metadata().and_then(|m| m.modified()).ok();
    let mut guncel = dll_zamani.is_some();
    if let Some(t_dll) = dll_zamani {
        let mut kontrol = vec![
            tuslar.join("Cargo.toml"),
            tuslar.join("build.rs"),
            tuslar.join("xinput1_4.def"),
            kok.join(".cargo").join("config.toml"),
        ];
        if let Ok(rd) = std::fs::read_dir(tuslar.join("src")) {
            for e in rd.flatten() {
                kontrol.push(e.path());
            }
        }
        for p in kontrol {
            if let Ok(t) = p.metadata().and_then(|m| m.modified()) {
                if t > t_dll {
                    guncel = false;
                    break;
                }
            }
        }
    }

    if !guncel {
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let durum = Command::new(cargo)
            .args([
                "build",
                "--release",
                "--manifest-path",
                &tuslar.join("Cargo.toml").display().to_string(),
                "--target-dir",
                &hedef_dir.display().to_string(),
            ])
            .env_remove("CARGO_TARGET_DIR")
            .status()
            .expect("rampa-tuslar derleme başlatılamadı");
        assert!(durum.success(), "rampa-tuslar derlenemedi");
    }
    assert!(dll.is_file(), "rampa_tuslar.dll bulunamadı: {}", dll.display());
    println!("cargo:rustc-cfg=rampa_tuslar");
    println!("cargo:rustc-env=RAMPA_TUSLAR_DLL={}", dll.display());
}

/// Canlı sayaç (src/nabiz.rs): `.nabiz` dosyası (git'e girmez) `url=...` ve `anahtar=...` satırları. Yoksa sayaç kapalı.
fn nabiz_gom() {
    let yol = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".nabiz");
    println!("cargo:rerun-if-changed={}", yol.display());
    let Ok(m) = std::fs::read_to_string(&yol) else { return };
    for l in m.lines() {
        match l.trim().split_once('=') {
            Some(("url", v)) => println!("cargo:rustc-env=RAMPA_NABIZ_URL={}", v.trim()),
            Some(("anahtar", v)) => println!("cargo:rustc-env=RAMPA_NABIZ_ANAHTAR={}", v.trim()),
            _ => {}
        }
    }
}
