//! Rampa yayın imzası. Yalnız yayın makinesinde çalışır.
//!   rampa-imza anahtar           gizli anahtar yoksa üretir (C:\CLLL\.gizli\rampa_imza.key), açığını imza\rampa_imza.pub'a yazar
//!   rampa-imza imzala <exe>      <exe>.sig yazar (64 bayt ed25519)
//! Gizli anahtar hiçbir zaman ekrana yazılmaz.

use ed25519_dalek::{Signer, SigningKey};
use std::path::PathBuf;

fn gizli_yol() -> PathBuf {
    std::env::var_os("RAMPA_IMZA_ANAHTAR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\CLLL\.gizli\rampa_imza.key"))
}

fn anahtar_oku() -> SigningKey {
    let b = std::fs::read(gizli_yol()).expect("gizli anahtar okunamadı (önce: rampa-imza anahtar)");
    let b: [u8; 32] = b.as_slice().try_into().expect("gizli anahtar 32 bayt olmalı");
    SigningKey::from_bytes(&b)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(String::as_str) {
        Some("anahtar") => {
            let yol = gizli_yol();
            if !yol.exists() {
                let mut b = [0u8; 32];
                getrandom::getrandom(&mut b).expect("rastgele sayı alınamadı");
                if let Some(d) = yol.parent() {
                    std::fs::create_dir_all(d).unwrap();
                }
                std::fs::write(&yol, b).unwrap();
                println!("yeni gizli anahtar yazıldı: {}", yol.display());
            }
            let acik = anahtar_oku().verifying_key().to_bytes();
            let pub_yol = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("imza").join("rampa_imza.pub");
            std::fs::write(&pub_yol, acik).unwrap();
            println!("açık anahtar: {}", pub_yol.display());
        }
        Some("imzala") => {
            let exe = PathBuf::from(a.get(2).expect("exe yolu"));
            let veri = std::fs::read(&exe).expect("exe okunamadı");
            let imza = anahtar_oku().sign(&veri).to_bytes();
            let sig = PathBuf::from(format!("{}.sig", exe.display()));
            std::fs::write(&sig, imza).unwrap();
            println!("imza: {}", sig.display());
        }
        _ => eprintln!("kullanım: rampa-imza anahtar | imzala <exe>"),
    }
}
