//! Spotify Radio (github.com/alexguale0508/LARP-SpotifyRadio, GPL-3.0): Spotify masaüstü sesini oyunun araç
//! radyosunda WKTT istasyonuna bağlar. Rampa yalnız aracıdır: sürüm zip'ini (GitHub SHA-256) indirir, Rampa'nın
//! veri klasörüne açar ve modun kendi grafik kurucusunu (SpotifyRadioSetup-experimental.exe) LARP kökünde açar.
//! Kurucu ViceHook'u ve iki oyun kaynağını (data.rpf, ttdb_ui.ttpf) özetle doğrular, aslını yedekler, ses
//! yönlendirmesini kullanıcıyla kurar; kaldırırken aslını geri koyar. Rampa bu dosyalara kendisi dokunmaz: dosyaları
//! silmek oyun kaynaklarını yamalı bırakırdı.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

pub const ID: &str = "spotify_radio";
/// ViceHook'tan sonra yüklensin diye "z" önekli (1.1.1'den beri); eski ad da tanınır.
pub const DLL: &str = "zSpotifyRadioTrial.dll";
const ESKI_DLL: &str = "SpotifyRadioTrial.dll";
/// Kurucunun `mods` klasörüne koyduğu dosyalar (Install.mjs `files`).
pub const DOSYALAR: [&str; 4] = [DLL, "SpotifySpatialAudio.exe", "SpotifyRadioMetadata.exe", "SpotifyRadio.ini"];
/// Kurulum günlüğü: LARP kökünde (Install.mjs `installationLayout`), oyun kaynaklarının özetleri ve oyun yolu.
pub const GUNLUK: &str = "SpotifyRadio-install.json";
const KURUCU: &str = "SpotifyRadioSetup-experimental.exe";

/// LARP kökü: `bin\larp.exe`'nin üstü (mod yalnız larp.exe'li paketlerde çalışır: larp, larp-dilih, SAS-CNF, Gimzzy).
pub fn larp_koku(bin_dir: &Path) -> Option<PathBuf> {
    bin_dir.join("larp.exe").is_file().then(|| bin_dir.parent().map(Path::to_path_buf)).flatten()
}

/// Modun `mods` klasörü: kurucu ViceHook.dll'in olduğu yeri seçer (kök\mods, yoksa bin\mods).
pub fn mods_dir(kok: &Path) -> PathBuf {
    let aday = [kok.join("mods"), kok.join("bin").join("mods")];
    aday.iter()
        .find(|m| m.join(DLL).is_file() || m.join(format!("{DLL}.kapali")).is_file() || m.join(ESKI_DLL).is_file())
        .or_else(|| aday.iter().find(|m| m.join("ViceHook.dll").is_file()))
        .cloned()
        .unwrap_or_else(|| aday[0].clone())
}

pub fn vicehook_var(kok: &Path) -> bool {
    [kok.join("mods"), kok.join("bin").join("mods")].iter().any(|m| m.join("ViceHook.dll").is_file())
}

/// Kurulu eklenti DLL'i (açık, `.kapali` ya da eski adlı). Yoksa mod kurulu değil.
pub fn kurulu_dll(mods: &Path) -> Option<PathBuf> {
    [mods.join(DLL), mods.join(format!("{DLL}.kapali")), mods.join(ESKI_DLL)].into_iter().find(|p| p.is_file())
}

/// Kapatılmış DLL'i geri açar: kurucu güncelleme ve kaldırmada DLL'in özetini doğrular, `.kapali` görmezse
/// eski dosyayı tanımaz.
pub fn dll_ac(mods: &Path) -> Result<(), String> {
    let (dll, kapali) = (mods.join(DLL), mods.join(format!("{DLL}.kapali")));
    if kapali.is_file() && !dll.exists() {
        fs::rename(&kapali, &dll).map_err(|e| t!("Spotify Radio açılamadı: {e}", "Could not turn Spotify Radio back on: {e}"))?;
    }
    Ok(())
}

fn kurucu_ust() -> Option<PathBuf> {
    crate::ayar::veri_dir().map(|d| d.join("araclar").join("spotify-radio"))
}

/// Sürüm zip'ini `%APPDATA%\Rampa\araclar\spotify-radio\<etiket>\` içine açar. Döner: kurucu exe'si ve paketteki
/// eklenti DLL'inin SHA-256'sı (kurucu kapanınca kurulumun gerçekten yapıldığını bununla anlarız).
pub fn hazirla(zip_yol: &Path, etiket: &str) -> Result<(PathBuf, String), String> {
    let ust = kurucu_ust().ok_or_else(|| t!("Rampa'nın veri klasörü bulunamadı.", "Rampa's data folder was not found."))?;
    let ad: String = etiket.chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' }).collect();
    let hedef = ust.join(if ad.is_empty() { "surum".into() } else { ad });
    let _ = fs::remove_dir_all(&hedef);
    fs::create_dir_all(&hedef).map_err(|e| t!("Klasör açılamadı: {e}", "Could not create the folder: {e}"))?;
    let f = fs::File::open(zip_yol).map_err(|e| t!("Zip açılamadı: {e}", "Could not open the zip: {e}"))?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| t!("Zip bozuk: {e}", "The zip is broken: {e}"))?;
    let mut kurucu = None;
    let mut ic_zip: Option<Vec<u8>> = None;
    for i in 0..z.len() {
        let mut g = z.by_index(i).map_err(|e| t!("Zip okunamadı: {e}", "Could not read the zip: {e}"))?;
        if g.is_dir() {
            continue;
        }
        let Some(rel) = g.enclosed_name() else { continue };
        let ad = rel.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
        let lc = ad.to_ascii_lowercase();
        // yalnız kurucu ve içindeki mod paketi gerekir; kaynak kod, belgeler açılmaz
        if lc == KURUCU.to_ascii_lowercase() {
            let yol = hedef.join(&ad);
            let mut o = fs::File::create(&yol).map_err(|e| t!("Dosya yazılamadı: {e}", "Could not write the file: {e}"))?;
            std::io::copy(&mut g, &mut o).map_err(|e| t!("Dosya yazılamadı: {e}", "Could not write the file: {e}"))?;
            kurucu = Some(yol);
        } else if lc.starts_with("spotifyradio-") && lc.ends_with(".zip") && rel.parent().is_some_and(|p| p.ends_with("vendor")) {
            let mut v = Vec::new();
            g.read_to_end(&mut v).map_err(|e| t!("Zip okunamadı: {e}", "Could not read the zip: {e}"))?;
            ic_zip = Some(v);
        }
    }
    let kurucu = kurucu.ok_or_else(|| t!("Sürümde {} bulunamadı.", "No {} in the release.", KURUCU))?;
    let ic = ic_zip.ok_or_else(|| t!("Sürümde mod paketi (vendor) bulunamadı.", "No mod package (vendor) in the release."))?;
    let mut iz = zip::ZipArchive::new(std::io::Cursor::new(ic)).map_err(|e| t!("Mod paketi bozuk: {e}", "The mod package is broken: {e}"))?;
    let mut dll = iz
        .by_name(&format!("mods/{DLL}"))
        .map_err(|_| t!("Mod paketinde {} yok.", "No {} in the mod package.", DLL))?;
    let mut veri = Vec::new();
    dll.read_to_end(&mut veri).map_err(|e| t!("Mod paketi okunamadı: {e}", "Could not read the mod package: {e}"))?;
    use sha2::Digest;
    let ozet = sha2::Sha256::digest(&veri).iter().map(|b| format!("{b:02x}")).collect();
    Ok((kurucu, ozet))
}

/// En son hazırlanan kurucu (kaldırmak için). Kurulum Rampa'dan yapılmadıysa yok.
pub fn son_kurucu() -> Option<PathBuf> {
    let ust = kurucu_ust()?;
    let mut v: Vec<(std::time::SystemTime, PathBuf)> = fs::read_dir(&ust)
        .ok()?
        .flatten()
        .map(|e| e.path().join(KURUCU))
        .filter(|p| p.is_file())
        .map(|p| (fs::metadata(&p).and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH), p))
        .collect();
    v.sort();
    v.pop().map(|(_, p)| p)
}

/// Kurucuyu LARP kökünde açar ve kapanmasını bekler (kurucu LARP'ı çalışma klasöründen başlayıp yukarı arayarak
/// bulur; ses kurulumu kullanıcıyla yapılır, pencere görünür kalır).
pub fn kurucuyu_ac(kurucu: &Path, kok: &Path) -> Result<(), String> {
    std::process::Command::new(kurucu)
        .current_dir(kok)
        .status()
        .map(|_| ())
        .map_err(|e| t!("Spotify Radio kurucusu açılamadı: {e}", "Could not open the Spotify Radio setup: {e}"))
}

/// Kurucu larp köküne ve oyun klasörüne (data.rpf.spotify-radio-stage) yazar. Windows engelliyorsa kurucu yarıda
/// "EPERM: operation not permitted" verir (10.12 Discord: oyun Masaüstü'ndeydi; Denetimli klasör erişimi ya da
/// klasör izni). Kurucuyu açmadan önce denenir, neden ve çözüm oyuncunun dilinde söylenir.
pub fn yazilabilir(dir: &Path) -> Result<(), String> {
    let deneme = dir.join(".rampa-yazma-denemesi");
    let sonuc = fs::OpenOptions::new().write(true).create(true).truncate(true).open(&deneme).map(|_| ());
    let _ = fs::remove_file(&deneme);
    sonuc.map_err(|e| {
        if e.kind() == std::io::ErrorKind::PermissionDenied {
            engel_mesaji(dir)
        } else {
            t!("Klasöre yazılamadı ({}): {e}", "Could not write to the folder ({}): {e}", dir.display())
        }
    })
}

/// Windows'un klasöre yazmayı engellemesinin açıklaması (Rampa'nın denemesi ya da kurucunun EPERM'i).
pub fn engel_mesaji(dir: &Path) -> String {
    t!(
        "Windows bu klasöre yazmayı engelliyor: {}. Masaüstü, Belgeler ya da OneDrive içindeyse sebep Denetimli klasör erişimi: oyunu ve larp'ı C:\\Games gibi bir yere taşı ya da Windows Güvenliği > Fidye yazılımı koruması'ndan Rampa'ya ve SpotifyRadioSetup'a izin ver.",
        "Windows is blocking writes to this folder: {}. If it is inside Desktop, Documents or OneDrive, Controlled folder access is the cause: move the game and larp somewhere like C:\\Games, or allow Rampa and SpotifyRadioSetup under Windows Security > Ransomware protection.",
        dir.display()
    )
}

/// Kurulu DLL paketteki DLL mi (kurucu kapandıktan sonra).
pub fn kurulum_tamam(mods: &Path, beklenen: &str) -> bool {
    crate::indir::sha256_dosya(&mods.join(DLL)).is_ok_and(|s| s == beklenen)
}

#[cfg(test)]
mod test {
    use super::*;

    fn gecici(ad: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rampa-spotify-{ad}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    /// Gerçek sürüm zip'iyle: RAMPA_TEST_SPOTIFY_ZIP=<zip> cargo test spotify_gercek_zip -- --ignored
    #[test]
    #[ignore]
    fn spotify_gercek_zip() {
        let zip = PathBuf::from(std::env::var("RAMPA_TEST_SPOTIFY_ZIP").unwrap());
        let (kurucu, ozet) = hazirla(&zip, "v-test").unwrap();
        assert!(kurucu.is_file() && fs::metadata(&kurucu).unwrap().len() > 1_000_000);
        assert_eq!(ozet.len(), 64);
        eprintln!("kurucu {} dll {ozet}", kurucu.display());
        let _ = fs::remove_dir_all(kurucu.parent().unwrap());
    }

    #[test]
    fn mods_klasoru_vicehook_ve_kurulu_dll_ile_bulunur() {
        let k = gecici("mods");
        fs::create_dir_all(k.join("bin").join("mods")).unwrap();
        fs::write(k.join("bin").join("larp.exe"), b"MZ").unwrap();
        assert_eq!(larp_koku(&k.join("bin")).as_deref(), Some(k.as_path()));
        assert!(!vicehook_var(&k));
        // ViceHook bin\mods'ta (Gimzzy düzeni) → orası
        fs::write(k.join("bin").join("mods").join("ViceHook.dll"), b"MZ").unwrap();
        assert!(vicehook_var(&k));
        assert_eq!(mods_dir(&k), k.join("bin").join("mods"));
        assert!(kurulu_dll(&mods_dir(&k)).is_none());
        // kapatılmış DLL de kurulu sayılır ve geri açılır
        fs::write(k.join("bin").join("mods").join(format!("{DLL}.kapali")), b"MZ").unwrap();
        assert!(kurulu_dll(&mods_dir(&k)).is_some());
        dll_ac(&mods_dir(&k)).unwrap();
        assert!(k.join("bin").join("mods").join(DLL).is_file());
        // larp.exe yoksa (VODKA) LARP kökü yok
        assert!(larp_koku(&k).is_none());
        let _ = fs::remove_dir_all(&k);
    }
}
