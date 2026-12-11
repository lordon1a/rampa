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
    let api = indir::son_surum(REPO, "RAMPA_GUNCELLEME_BESLEME");
    let tam = |s: &Surum| s.assets.iter().any(|v| v.name == EXE) && s.assets.iter().any(|v| v.name == IMZA);
    if let Ok(s) = &api {
        if tam(s) && indir::yeni_mi(&s.tag_name, SURUM) {
            return Ok(api.ok());
        }
    }
    // API sınıra takılınca son_surum sessizce eski önbelleği döndürür (09.12: v0.6.43 yayınlandı, Yiğit'in IP'si sınırda,
    // önbellekteki v0.6.42 yüzünden güncelleme hiç görünmedi). Sürüm sayfası sınırsız: oradan bir daha bak.
    if std::env::var_os("RAMPA_GUNCELLEME_BESLEME").is_none() {
        if let Ok(w) = indir::son_surum_web(REPO, &[EXE, IMZA]) {
            if indir::yeni_mi(&w.tag_name, SURUM) {
                return Ok(Some(w));
            }
            return Ok(None);
        }
    }
    api.map(|_| None)
}

/// İndirir ve doğrular. Döner: doğrulanmış yeni exe'nin yolu (indirme klasöründe).
pub fn indir_dogrula(s: &Surum, ilerleme: impl FnMut(u64, u64), iptal: impl Fn() -> bool) -> Result<PathBuf, String> {
    let dir = indirme_klasoru();
    let exe_v = s.assets.iter().find(|v| v.name == EXE).ok_or_else(|| t!("Sürümde rampa.exe yok.", "The release has no rampa.exe."))?;
    let imza_v = s.assets.iter().find(|v| v.name == IMZA).ok_or_else(|| t!("Sürümde imza yok.", "The release has no signature."))?;
    // imza her durumda aşağıda Ed25519 ile doğrulanır; özeti olmayan (sürüm sayfasından okunan) sürüm de bu yüzden güvenli
    let imza = indir::indir_imza_dogrulanacak(imza_v, &dir, |_, _| {}, &iptal)?;
    let exe = indir::indir_imza_dogrulanacak(exe_v, &dir, ilerleme, &iptal)?;
    let veri = fs::read(&exe).map_err(|e| t!("Dosya okunamadı: {e}", "Could not read the file: {e}"))?;
    let imza_b = fs::read(&imza).unwrap_or_default();
    let _ = fs::remove_file(&imza);
    if !imza_dogru(&veri, &imza_b) {
        let _ = fs::remove_file(&exe);
        return Err(t!("Güncellemenin imzası tutmadı; güvenlik için kurulmadı.", "The update's signature didn't match; not installed, for safety."));
    }
    Ok(exe)
}

/// Güncellemenin indiği klasör, her Rampa sürecine ayrı (11.12 Yiğit: "Yeni sürüm yazılamadı ... os error 2"). Ortak
/// klasörde açık iki Rampa aynı `rampa.exe`'yi indiriyordu: biri kendini güncelleyip dosyayı silince, "yeniden başlat"a
/// basılmasını bekleyen öteki dosyayı bulamıyordu (ikinci süreç sürüm sonrası güncelleme testiydi).
fn indirme_klasoru() -> PathBuf {
    indir::indirme_dir().join("rampa").join(std::process::id().to_string())
}

/// Yeni exe'yi çalışanın yerine koyar. Başarılıysa çağıran yeni sürümü başlatıp kapanmalı.
pub fn yerine_koy(yeni: &Path, mevcut: &Path) -> Result<(), String> {
    if !yeni.is_file() {
        return Err(t!(
            "İndirilen güncelleme kayboldu (antivirüs ya da temizlik silmiş olabilir). Rampa'yı kapatıp aç, yeniden iner.",
            "The downloaded update is gone (an antivirus or cleanup may have removed it). Close and reopen Rampa to download it again."
        ));
    }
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
    if let Some(u) = yeni.parent() {
        let _ = fs::remove_dir(u);
    }
    Ok(())
}

/// Açılışta: önceki güncellemeden kalan eski exe'yi sil.
pub fn eskiyi_temizle() {
    indirme_artiklarini_sil(&indir::indirme_dir().join("rampa"), std::time::Duration::from_secs(6 * 3600));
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

/// Yarım kalmış güncellemelerin indirme artıkları: eski düzende ortak `rampa.exe`, yenide süreç klasörleri. Yalnız
/// `yas`'tan eskiler silinir; o an açık başka bir Rampa'nın yeni indirdiği dosyaya dokunulmaz.
fn indirme_artiklarini_sil(kok: &Path, yas: std::time::Duration) {
    let Ok(rd) = fs::read_dir(kok) else { return };
    for e in rd.flatten() {
        let p = e.path();
        let eski = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|g| g > yas);
        if !eski {
            continue;
        }
        if p.is_dir() {
            let _ = fs::remove_dir_all(&p);
        } else {
            let _ = fs::remove_file(&p);
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn her_surec_kendi_klasorune_indirir_kayip_dosya_acik_mesaj() {
        let k = indirme_klasoru();
        assert!(k.ends_with(std::process::id().to_string()));
        let d = std::env::temp_dir().join(format!("rampa-gunc-yer-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("indir")).unwrap();
        let mevcut = d.join("Rampa.exe");
        fs::write(&mevcut, b"eski").unwrap();
        // başka bir süreç dosyayı silmiş: mevcut exe'ye dokunulmaz, açık mesaj
        let e = yerine_koy(&d.join("indir").join("rampa.exe"), &mevcut).unwrap_err();
        assert!(e.contains("kayboldu") || e.contains("gone"), "{e}");
        assert_eq!(fs::read(&mevcut).unwrap(), b"eski");
        assert!(!d.join("rampa.old.exe").exists());
        // normal yol: yerine konur, indirme klasörü boşalıp silinir
        fs::write(d.join("indir").join("rampa.exe"), b"yeni").unwrap();
        yerine_koy(&d.join("indir").join("rampa.exe"), &mevcut).unwrap();
        assert_eq!(fs::read(&mevcut).unwrap(), b"yeni");
        assert!(!d.join("indir").exists());
        // artık temizliği: yeni dosyaya dokunmaz, yaşlıyı siler
        let kok = d.join("artik");
        fs::create_dir_all(kok.join("1234")).unwrap();
        fs::write(kok.join("rampa.exe"), b"x").unwrap();
        indirme_artiklarini_sil(&kok, std::time::Duration::from_secs(3600));
        assert!(kok.join("1234").exists() && kok.join("rampa.exe").exists());
        indirme_artiklarini_sil(&kok, std::time::Duration::ZERO);
        assert!(!kok.join("1234").exists() && !kok.join("rampa.exe").exists());
        let _ = fs::remove_dir_all(&d);
    }

    /// Gerçek ağ: API'siz yol son sürümü bulur, imzalı exe gerçekten indirilir ve imzası tutar.
    #[test]
    #[ignore]
    fn surum_sayfasindan_bulunur_indirilir_imza_tutar() {
        let w = crate::indir::son_surum_web(REPO, &[EXE, IMZA]).unwrap();
        assert!(w.tag_name.starts_with('v'), "{}", w.tag_name);
        let dir = std::env::temp_dir().join("rampa-web-test");
        let imza = crate::indir::indir_imza_dogrulanacak(&w.assets[1], &dir, |_, _| {}, || false).unwrap();
        let exe = crate::indir::indir_imza_dogrulanacak(&w.assets[0], &dir, |_, _| {}, || false).unwrap();
        let veri = std::fs::read(&exe).unwrap();
        assert!(veri.len() > 1_000_000);
        assert!(imza_dogru(&veri, &std::fs::read(&imza).unwrap()), "imza tutmadı");
        let _ = std::fs::remove_dir_all(&dir);
    }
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
