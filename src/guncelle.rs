//! Rampa'nın kendi güncellemesi (github.com/lordon1a/rampa-surumler sürümleri).
//!
//! Sürümde iki dosya: `rampa.exe` ve `rampa.exe.sig` (exe'nin ed25519 imzası, 64 bayt). İndirilen exe hem
//! GitHub'ın SHA-256 özetiyle hem de exe'ye gömülü açık anahtarla doğrulanır; GitHub hesabı ele geçse bile
//! imzasız exe kurulmaz. Gizli anahtar yalnız yayın makinesinde (C:\CLLL\.gizli\), depoda değil.
//!
//! Kurulum: çalışan exe "rampa.old.exe" olarak yeniden adlandırılır (Windows çalışan exe'nin adını
//! değiştirmeye izin verir), yeni exe yerine konur, yeni sürüm başlatılır, eskisi kapanır. Bir sonraki
//! açılışta rampa.old.exe silinir. Test için RAMPA_GUNCELLEME_BESLEME sahte sürüm adresi verir.

use crate::indir::{self, Surum};
use ed25519_dalek::{Signature, VerifyingKey};
use std::fs;
use std::path::{Path, PathBuf};

/// Kod lordon1a/rampa'da; sürümler ayrı repoda (imzalı rampa.exe + .sig, bilgi için kaynak zip).
pub const REPO: &str = "lordon1a/rampa-surumler";
pub const EXE: &str = "rampa.exe";
pub const IMZA: &str = "rampa.exe.sig";
pub const SURUM: &str = env!("CARGO_PKG_VERSION");
const ACIK_ANAHTAR: &[u8; 32] = include_bytes!("../imza/rampa_imza.pub");

pub fn imza_dogru(veri: &[u8], imza: &[u8]) -> bool {
    imza_dogru_anahtarla(ACIK_ANAHTAR, veri, imza)
}

pub fn imza_dogru_anahtarla(anahtar: &[u8; 32], veri: &[u8], imza: &[u8]) -> bool {
    let Ok(k) = VerifyingKey::from_bytes(anahtar) else { return false };
    let Ok(b) = <[u8; 64]>::try_from(imza) else { return false };
    k.verify_strict(veri, &Signature::from_bytes(&b)).is_ok()
}

/// Son sürüm daha yeniyse onu döndürür.
pub fn kontrol() -> Result<Option<Surum>, String> {
    let s = indir::son_surum(REPO, "RAMPA_GUNCELLEME_BESLEME")?;
    let tam = s.assets.iter().any(|v| v.name == EXE) && s.assets.iter().any(|v| v.name == IMZA);
    Ok((tam && indir::yeni_mi(&s.tag_name, SURUM)).then_some(s))
}

/// İndirir ve doğrular. Döner: doğrulanmış yeni exe'nin yolu (indirme klasöründe).
pub fn indir_dogrula(s: &Surum, ilerleme: impl FnMut(u64, u64), iptal: impl Fn() -> bool) -> Result<PathBuf, String> {
    let dir = indir::indirme_dir().join("rampa");
    let exe_v = s.assets.iter().find(|v| v.name == EXE).ok_or_else(|| t!("Sürümde rampa.exe yok.", "The release has no rampa.exe."))?;
    let imza_v = s.assets.iter().find(|v| v.name == IMZA).ok_or_else(|| t!("Sürümde imza yok.", "The release has no signature."))?;
    let imza = indir::indir(imza_v, &dir, |_, _| {}, &iptal)?;
    let exe = indir::indir(exe_v, &dir, ilerleme, &iptal)?;
    let veri = fs::read(&exe).map_err(|e| t!("Dosya okunamadı: {e}", "Could not read the file: {e}"))?;
    let imza_b = fs::read(&imza).unwrap_or_default();
    let _ = fs::remove_file(&imza);
    if !imza_dogru(&veri, &imza_b) {
        let _ = fs::remove_file(&exe);
        return Err(t!("Güncellemenin imzası tutmadı; güvenlik için kurulmadı.", "The update's signature didn't match; not installed, for safety."));
    }
    Ok(exe)
}

/// Yeni exe'yi çalışanın yerine koyar. Başarılıysa çağıran yeni sürümü başlatıp kapanmalı.
pub fn yerine_koy(yeni: &Path, mevcut: &Path) -> Result<(), String> {
    let eski = mevcut.with_file_name("rampa.old.exe");
    let _ = fs::remove_file(&eski);
    fs::rename(mevcut, &eski).map_err(|e| {
        t!("Rampa'nın klasörüne yazılamıyor ({e}). Rampa'yı Belgeler ya da Masaüstü gibi bir klasöre taşı.",
           "Can't write to Rampa's folder ({e}). Move Rampa to a folder like Documents or Desktop.")
    })?;
    if let Err(e) = fs::copy(yeni, mevcut) {
        let _ = fs::rename(&eski, mevcut); // geri al
        return Err(t!("Yeni sürüm yazılamadı: {e}", "Could not write the new version: {e}"));
    }
    let _ = fs::remove_file(yeni);
    Ok(())
}

/// Açılışta: önceki güncellemeden kalan eski exe'yi sil.
pub fn eskiyi_temizle() {
    if let Ok(exe) = std::env::current_exe() {
        let eski = exe.with_file_name("rampa.old.exe");
        if eski.exists() && eski != exe {
            // güncellemeden hemen sonra eski süreç birkaç yüz ms daha açık olabilir: biraz bekleyip yeniden dene
            std::thread::spawn(move || {
                for _ in 0..20 {
                    if fs::remove_file(&eski).is_ok() || !eski.exists() {
                        return;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(500));
                }
            });
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    #[test]
    fn imza_dogrulama() {
        let gizli = SigningKey::from_bytes(&[7u8; 32]);
        let acik = gizli.verifying_key().to_bytes();
        let veri = b"MZ yeni rampa";
        let imza = gizli.sign(veri).to_bytes();
        assert!(imza_dogru_anahtarla(&acik, veri, &imza));
        assert!(!imza_dogru_anahtarla(&acik, b"MZ degismis", &imza), "değişen exe reddedilir");
        assert!(!imza_dogru_anahtarla(&acik, veri, &imza[..63]), "kısa imza reddedilir");
        let baska = SigningKey::from_bytes(&[9u8; 32]).verifying_key().to_bytes();
        assert!(!imza_dogru_anahtarla(&baska, veri, &imza), "başka anahtarın imzası reddedilir");
        // gömülü anahtar geçerli bir ed25519 noktası
        assert!(VerifyingKey::from_bytes(ACIK_ANAHTAR).is_ok());
    }

    #[test]
    fn yerine_koyma_ve_geri_alma() {
        let d = std::env::temp_dir().join(format!("rampa-gunc-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let mevcut = d.join("rampa.exe");
        let yeni = d.join("yeni.exe");
        fs::write(&mevcut, b"eski").unwrap();
        fs::write(&yeni, b"yeni").unwrap();
        yerine_koy(&yeni, &mevcut).unwrap();
        assert_eq!(fs::read(&mevcut).unwrap(), b"yeni");
        assert_eq!(fs::read(d.join("rampa.old.exe")).unwrap(), b"eski");
        // yeni dosya yoksa eski geri gelir
        fs::write(&mevcut, b"surum2").unwrap();
        assert!(yerine_koy(&d.join("yok.exe"), &mevcut).is_err());
        assert_eq!(fs::read(&mevcut).unwrap(), b"surum2");
        let _ = fs::remove_dir_all(d);
    }
}
