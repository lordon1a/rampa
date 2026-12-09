//! MFG Unlocker (github.com/dashdogy/MFG-Unlocker, MIT): DLSS çoklu kare üretimini (3x, 4x) RTX 20/30/40'ta
//! açan topluluk modu. Rampa onu taşımaz: yalnız resmi GitHub sürümünden indirir (GitHub'ın SHA-256 özetiyle),
//! zip'teki tek DLL'i larp'ın bin\mfg klasörüne koyar; larp onu kendi mod yolundan yükler (LARP_MFG_UNLOCKER).
//! Kare üretimi NVIDIA Streamline üstünden çalışır (LARP_FG_BACKEND=streamline, bin\streamline).
//!
//! Rampa'nın koyduğu DLL bin\mfg\rampa.txt izinden tanınır (sürüm + SHA-256). Paketle gelen MFG Unlocker
//! (Gimzzy gibi) kullanılır ama silinmez.

use crate::indir::{self, Surum, Varlik};
use std::fs;
use std::io::Read;
use std::path::Path;

pub const REPO: &str = "dashdogy/MFG-Unlocker";
/// MFG Unlocker Streamline ister; larp'ın Streamline yolu (LARP_FG_BACKEND=streamline) NVIDIA'nın DLL'lerini
/// bin\streamline'da arar. Rampa onları NVIDIA'nın resmi SDK sürümünden alır (larp interposer'ın imzasını da denetler).
pub const SL_REPO: &str = "NVIDIA-RTX/Streamline";
pub const SL_DOSYALAR: [&str; 5] = ["sl.interposer.dll", "sl.common.dll", "sl.dlss_g.dll", "sl.reflex.dll", "sl.pcl.dll"];
pub const SL_IZ: &str = "rampa.txt";

pub fn streamline_var(bin: &Path) -> bool {
    SL_DOSYALAR.iter().all(|d| bin.join("streamline").join(d).is_file())
}

/// SDK sürümündeki x64 zip: "streamline-sdk-v2.14.16.zip" (aarch64 / arm64ec değil).
pub fn sl_varlik(s: &Surum) -> Option<&Varlik> {
    s.assets.iter().find(|v| {
        let n = v.name.to_ascii_lowercase();
        n.starts_with("streamline-sdk-v") && n.ends_with(".zip") && !n.contains("aarch64") && !n.contains("arm64")
    })
}

/// SDK zip'inden yalnız bin/x64/ altındaki beş DLL'i bin\streamline'a çıkarır.
pub fn sl_kur(zip: &Path, bin: &Path, surum: &str) -> Result<(), String> {
    let f = fs::File::open(zip).map_err(|e| t!("Zip açılamadı: {e}", "Could not open the zip: {e}"))?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| t!("Zip bozuk: {e}", "The zip is broken: {e}"))?;
    let gecici = bin.join("streamline.rampa-yeni");
    let _ = fs::remove_dir_all(&gecici);
    fs::create_dir_all(&gecici).map_err(|e| e.to_string())?;
    let mut bulunan = 0;
    for ad in SL_DOSYALAR {
        let mut g = z.by_name(&format!("bin/x64/{ad}")).map_err(|_| t!("Streamline zip'inde {} yok.", "No {} in the Streamline zip.", ad))?;
        let mut b = Vec::new();
        g.read_to_end(&mut b).map_err(|e| t!("Zip okunamadı: {e}", "Could not read the zip: {e}"))?;
        if b.len() < 2 || &b[..2] != b"MZ" {
            return Err(t!("{} bir Windows DLL'i değil.", "{} isn't a Windows DLL.", ad));
        }
        fs::write(gecici.join(ad), b).map_err(|e| e.to_string())?;
        bulunan += 1;
    }
    fs::write(gecici.join(SL_IZ), format!("Rampa koydu: NVIDIA Streamline {surum}\n")).map_err(|e| e.to_string())?;
    let hedef = bin.join("streamline");
    if hedef.exists() {
        if !hedef.join(SL_IZ).exists() {
            let _ = fs::remove_dir_all(&gecici);
            return Err(t!("larp'ın bin\\streamline klasörünü Rampa koymamış; dokunmuyorum.", "Rampa didn't make larp's bin\\streamline folder; leaving it alone."));
        }
        fs::remove_dir_all(&hedef).map_err(|e| t!("Silinemedi (oyun açık olabilir): {e}", "Could not delete (the game may be running): {e}"))?;
    }
    fs::rename(&gecici, &hedef).map_err(|e| e.to_string())?;
    debug_assert_eq!(bulunan, SL_DOSYALAR.len());
    Ok(())
}
/// Rampa'nın kurduğu yer: bin\mfg\MFGUnlocker.dll (Gimzzy paketleriyle aynı). larp onu kendisi yükler:
/// LARP_MFG_UNLOCKER=1 + LARP_MFG_UNLOCKER_DLL=<yol> (larp 1.1.6'dan beri, apps\larp\src\mods.rs).
pub const KLASOR: &str = "mfg";
pub const DLL: &str = "MFGUnlocker.dll";
const IZ: &str = "rampa.txt";
/// İlk denemenin kalıntısı (bin\dxgi.dll vekili): kurarken ve kaldırırken temizlenir.
const ESKI_AD: &str = "dxgi.dll";
const ESKI_IZ: &str = "rampa-mfg.txt";

/// RTX 40/50: larp'ın yerleşik kilit açıcısı (LARP_MFG_UNLOCKER=1) açık mı. İndirme yok, yalnız bu iz.
/// larp bin\mfg'de bir DLL görürse yerleşik yolu bırakıp dış modu yükler (apps\larp\src\mods.rs
/// should_use_builtin_unlocker): o yüzden RTX 40/50'de Rampa DLL koymaz, eskiden koyduğunu kaldırır.
const YERLESIK_IZ: &str = "rampa-mfg-yerlesik.txt";

pub fn yerlesik(bin: &Path) -> bool {
    bin.join(YERLESIK_IZ).is_file()
}

/// Yerleşik kilit açıcıyı açar; Rampa'nın eskiden kurduğu dış DLL'i (larp'ın yerleşik yolunu kapatır) kaldırır.
pub fn yerlesik_ac(bin: &Path) -> Result<(), String> {
    let d = durum(bin);
    if d.kurulu && !d.yabanci {
        kaldir(bin)?;
    }
    fs::write(bin.join(YERLESIK_IZ), "larp LARP_MFG_UNLOCKER=1\r\n").map_err(|e| e.to_string())
}

pub fn yerlesik_kapat(bin: &Path) {
    let _ = fs::remove_file(bin.join(YERLESIK_IZ));
}

pub fn dll_yolu(bin: &Path) -> std::path::PathBuf {
    bin.join(KLASOR).join(DLL)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Durum {
    /// bin\mfg\MFGUnlocker.dll yerinde (Rampa'nın ya da paketin)
    pub kurulu: bool,
    pub surum: String,
    /// Rampa koymadı: paketle geldi (Gimzzy gibi). Rampa kullanır ama silmez.
    pub yabanci: bool,
}

/// larp-dilih'in kendi MFG Unlocker kopyası (bin\mfg\winmm.dll; Rampa'nın MFGUnlocker.dll'i yok)
pub fn dilih_kopyasi(bin: &Path) -> bool {
    !dll_yolu(bin).is_file() && bin.join(KLASOR).join("winmm.dll").is_file()
}

/// MFG Unlocker oyunda gerçekten yüklenecek mi. dilih'in kendi kopyası her dilih paketinde durur ama yalnız
/// dilih başlatıcısında "MFG Unlocker" açıksa (launcher.ini mfg_unlocker=on, varsayılan off) yüklenir.
pub fn etkin(bin: &Path) -> bool {
    durum(bin).kurulu
        && (!dilih_kopyasi(bin) || crate::dilih::baslatici_ayar().get("mfg_unlocker").map(String::as_str) == Some("on"))
}

pub fn durum(bin: &Path) -> Durum {
    let dll = dll_yolu(bin);
    if !dll.is_file() {
        // larp-dilih kendi MFG Unlocker'ını bin\mfg\winmm.dll adıyla getirir (CHANGELOG 1.2.4): paketin,
        // Rampa ikinci kopya kurmaz, silmez
        let winmm = bin.join(KLASOR).join("winmm.dll");
        if winmm.is_file() {
            let surum = fs::read_to_string(bin.join(KLASOR).join("MFGUnlocker-version.txt"))
                .map(|s| s.lines().next().unwrap_or("").trim().to_string())
                .unwrap_or_default();
            return Durum { kurulu: true, surum, yabanci: true };
        }
        return Durum::default();
    }
    match fs::read_to_string(bin.join(KLASOR).join(IZ)) {
        Ok(iz) => {
            let mut s = iz.lines();
            let surum = s.next().unwrap_or("").trim().to_string();
            let ozet = s.next().unwrap_or("").trim().to_string();
            // iz var ama DLL değişmiş: başkası yazmış
            let ayni = indir::sha256_dosya(&dll).map(|h| h.eq_ignore_ascii_case(&ozet)).unwrap_or(false);
            Durum { kurulu: true, surum, yabanci: !ayni }
        }
        Err(_) => Durum { kurulu: true, surum: String::new(), yabanci: true },
    }
}

/// Sürümdeki zip: "MFGUnlocker-v1.7.3.zip".
pub fn varlik(s: &Surum) -> Option<&Varlik> {
    s.assets.iter().find(|v| {
        let n = v.name.to_ascii_lowercase();
        n.starts_with("mfgunlocker") && n.ends_with(".zip")
    })
}

/// İlk sürümün bin\dxgi.dll vekilini (yalnız Rampa'nın izi varsa) siler.
fn eskiyi_temizle(bin: &Path) {
    if bin.join(ESKI_IZ).is_file() {
        let _ = sil(&bin.join(ESKI_AD), false);
        let _ = fs::remove_file(bin.join(ESKI_IZ));
    }
}

/// İndirilmiş (özeti doğrulanmış) zip'ten MFGUnlocker.dll'yi bin\mfg'ye kurar.
pub fn kur(zip: &Path, bin: &Path, surum: &str) -> Result<(), String> {
    let d = durum(bin);
    if crate::helix::durum(bin).kurulu {
        return Err(t!("HelixSR FG kurulu: ikisi aynı anda çalışmaz. Önce HelixSR FG'yi kaldır.",
                      "HelixSR FG is installed: the two don't work together. Remove HelixSR FG first."));
    }
    if d.kurulu && d.yabanci {
        return Err(t!("Bu larp paketi MFG Unlocker'la geliyor; Rampa onu kullanır, yeniden kurmaya gerek yok.",
                      "This larp package comes with MFG Unlocker; Rampa uses it, no need to install again."));
    }
    let f = fs::File::open(zip).map_err(|e| t!("Zip açılamadı: {e}", "Could not open the zip: {e}"))?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| t!("Zip bozuk: {e}", "The zip is broken: {e}"))?;
    let mut veri = None;
    for i in 0..z.len() {
        let mut g = z.by_index(i).map_err(|e| t!("Zip okunamadı: {e}", "Could not read the zip: {e}"))?;
        let ad = g.name().rsplit(['/', '\\']).next().unwrap_or("").to_ascii_lowercase();
        if ad == "mfgunlocker.dll" {
            let mut b = Vec::new();
            g.read_to_end(&mut b).map_err(|e| t!("Zip okunamadı: {e}", "Could not read the zip: {e}"))?;
            veri = Some(b);
            break;
        }
    }
    let veri = veri.ok_or_else(|| t!("Zip'te MFGUnlocker.dll yok.", "No MFGUnlocker.dll in the zip."))?;
    if veri.len() < 2 || &veri[..2] != b"MZ" {
        return Err(t!("MFGUnlocker.dll bir Windows DLL'i değil.", "MFGUnlocker.dll isn't a Windows DLL."));
    }
    let klasor = bin.join(KLASOR);
    fs::create_dir_all(&klasor).map_err(|e| t!("Yazılamadı: {e}", "Could not write: {e}"))?;
    let gecici = klasor.join("MFGUnlocker.dll.rampa-yeni");
    fs::write(&gecici, &veri).map_err(|e| t!("Yazılamadı: {e}", "Could not write: {e}"))?;
    let ozet = indir::sha256_dosya(&gecici).map_err(|e| e.to_string())?;
    let _ = sil(&dll_yolu(bin), false);
    fs::rename(&gecici, dll_yolu(bin)).map_err(|e| {
        let _ = fs::remove_file(&gecici);
        t!("Yazılamadı (oyun açık olabilir): {e}", "Could not write (the game may be running): {e}")
    })?;
    fs::write(klasor.join(IZ), format!("{surum}\n{ozet}\n")).map_err(|e| e.to_string())?;
    eskiyi_temizle(bin);
    Ok(())
}

/// Dosyayı siler; kilitliyse (Rampa'nın sistem kontrolü "larp nv-profile" o an DLL'i yüklemiş olabilir) ~5 sn yeniden dener.
fn sil(yol: &Path, klasor: bool) -> std::io::Result<()> {
    let mut son = Ok(());
    for _ in 0..20 {
        son = if klasor { fs::remove_dir_all(yol) } else { fs::remove_file(yol) };
        match &son {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(250)),
        }
    }
    son
}

/// Rampa'nın kurduğu MFG Unlocker'ı kaldırır; modun kendi dosyaları (RTXMFG-*, RTX40MFG-* günlük ve ayarları) da gider.
pub fn kaldir(bin: &Path) -> Result<(), String> {
    let d = durum(bin);
    if d.kurulu && d.yabanci {
        return Err(t!("Bu MFG Unlocker larp paketinle geldi, Rampa koymadı; silmiyorum.", "This MFG Unlocker came with your larp package, Rampa didn't add it; not deleting it."));
    }
    if d.kurulu {
        sil(&bin.join(KLASOR), true).map_err(|e| t!("Silinemedi (oyun açık olabilir): {e}", "Could not delete (the game may be running): {e}"))?;
    }
    eskiyi_temizle(bin);
    // Streamline'ı yalnız Rampa koyduysa sil
    let sl = bin.join("streamline");
    if sl.join(SL_IZ).is_file() {
        sil(&sl, true).map_err(|e| t!("Silinemedi (oyun açık olabilir): {e}", "Could not delete (the game may be running): {e}"))?;
    }
    // modun kendi günlük, durum ve ayar dosyaları
    if let Ok(r) = fs::read_dir(bin) {
        for e in r.flatten() {
            let ad = e.file_name().to_string_lossy().to_ascii_uppercase();
            if (ad.starts_with("RTXMFG-") || ad.starts_with("RTX40MFG-")) && e.path().is_file() {
                let _ = sil(&e.path(), false);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;
    use std::io::Write;

    fn klasor(ad: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("rampa-mfg-{ad}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn zip_yaz(yol: &Path, ad: &str, veri: &[u8]) {
        let mut z = zip::ZipWriter::new(fs::File::create(yol).unwrap());
        z.start_file(ad, zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(veri).unwrap();
        z.finish().unwrap();
    }

    #[test]
    fn kur_tani_kaldir() {
        let d = klasor("kur");
        let bin = d.join("bin");
        fs::create_dir_all(&bin).unwrap();
        let zip = d.join("m.zip");
        zip_yaz(&zip, "MFGUnlocker.dll", b"MZ sahte dll");
        assert_eq!(durum(&bin), Durum::default());
        // ilk sürümün dxgi.dll vekili kurulumda temizlenir
        fs::write(bin.join(ESKI_AD), b"MZ eski").unwrap();
        fs::write(bin.join(ESKI_IZ), b"v1\nx\n").unwrap();
        kur(&zip, &bin, "v1.7.3").unwrap();
        let s = durum(&bin);
        assert!(s.kurulu && !s.yabanci && s.surum == "v1.7.3");
        assert_eq!(fs::read(dll_yolu(&bin)).unwrap(), b"MZ sahte dll");
        assert!(!bin.join(ESKI_AD).exists() && !bin.join(ESKI_IZ).exists());
        kaldir(&bin).unwrap();
        assert!(!bin.join(KLASOR).exists());
    }

    #[test]
    fn rtx40_yerlesik_eski_dllyi_kaldirir() {
        // RTX 40/50: Rampa'nın eskiden kurduğu DLL larp'ın yerleşik açıcısını kapatıyordu → kaldırılır, iz kalır
        let d = klasor("yerlesik");
        let bin = d.join("bin");
        fs::create_dir_all(&bin).unwrap();
        let zip = d.join("m.zip");
        zip_yaz(&zip, "MFGUnlocker.dll", b"MZ sahte dll");
        kur(&zip, &bin, "v1.7.3").unwrap();
        assert!(!yerlesik(&bin));
        yerlesik_ac(&bin).unwrap();
        assert!(yerlesik(&bin) && !dll_yolu(&bin).exists() && !bin.join(KLASOR).exists());
        yerlesik_kapat(&bin);
        assert!(!yerlesik(&bin));
        // paketle gelen DLL'e dokunulmaz
        fs::create_dir_all(bin.join(KLASOR)).unwrap();
        fs::write(dll_yolu(&bin), b"MZ paketin").unwrap();
        yerlesik_ac(&bin).unwrap();
        assert_eq!(fs::read(dll_yolu(&bin)).unwrap(), b"MZ paketin");
    }

    #[test]
    fn paketle_gelen_kullanilir_silinmez() {
        // Gimzzy gibi: bin\mfg\MFGUnlocker.dll paketle geliyor, Rampa'nın izi yok
        let d = klasor("yabanci");
        let bin = d.join("bin");
        fs::create_dir_all(bin.join(KLASOR)).unwrap();
        fs::write(dll_yolu(&bin), b"MZ paketin").unwrap();
        let zip = d.join("m.zip");
        zip_yaz(&zip, "MFGUnlocker.dll", b"MZ sahte dll");
        let s = durum(&bin);
        assert!(s.kurulu && s.yabanci);
        assert!(kur(&zip, &bin, "v1").is_err());
        assert!(kaldir(&bin).is_err());
        assert_eq!(fs::read(dll_yolu(&bin)).unwrap(), b"MZ paketin");
        // başka bir dxgi.dll'e (ReShade) hiç dokunulmaz
        fs::write(bin.join("dxgi.dll"), b"MZ reshade").unwrap();
        let _ = kaldir(&bin);
        assert!(bin.join("dxgi.dll").exists());
    }

    #[test]
    fn streamline_yalniz_bes_dll_ve_kaldirinca_gider() {
        let d = klasor("sl");
        let bin = d.join("bin");
        fs::create_dir_all(&bin).unwrap();
        let zip = d.join("sl.zip");
        {
            let mut z = zip::ZipWriter::new(fs::File::create(&zip).unwrap());
            for ad in SL_DOSYALAR.iter().chain(["sl.nis.dll", "nvngx_dlss.dll"].iter()) {
                z.start_file(format!("bin/x64/{ad}"), zip::write::SimpleFileOptions::default()).unwrap();
                z.write_all(b"MZ x").unwrap();
            }
            z.start_file("bin/x64/development/sl.interposer.dll", zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(b"MZ dev").unwrap();
            z.finish().unwrap();
        }
        sl_kur(&zip, &bin, "v2.14.16").unwrap();
        assert!(streamline_var(&bin));
        assert!(!bin.join("streamline").join("sl.nis.dll").exists());
        assert_eq!(fs::read(bin.join("streamline").join("sl.interposer.dll")).unwrap(), b"MZ x");
        // MFG + Streamline birlikte kaldırılır
        let mz = d.join("m.zip");
        zip_yaz(&mz, "MFGUnlocker.dll", b"MZ sahte dll");
        kur(&mz, &bin, "v1").unwrap();
        fs::write(bin.join("RTXMFG-larp-1.log"), b"x").unwrap();
        fs::write(bin.join("RTX40MFG-UI.ini"), b"x").unwrap();
        fs::write(bin.join("launch.ps1"), b"x").unwrap();
        kaldir(&bin).unwrap();
        assert!(!bin.join("RTXMFG-larp-1.log").exists() && !bin.join("RTX40MFG-UI.ini").exists());
        assert!(bin.join("launch.ps1").exists(), "larp'ın kendi dosyalarına dokunulmaz");
        assert!(!bin.join("streamline").exists() && !dll_yolu(&bin).exists());
        // Rampa'nın koymadığı streamline klasörüne dokunulmaz
        fs::create_dir_all(bin.join("streamline")).unwrap();
        fs::write(bin.join("streamline").join("sl.interposer.dll"), b"MZ baska").unwrap();
        assert!(sl_kur(&zip, &bin, "v2").is_err());
        kaldir(&bin).unwrap();
        assert!(bin.join("streamline").join("sl.interposer.dll").exists());
    }

    #[test]
    fn dll_olmayan_reddedilir() {
        let d = klasor("bozuk");
        let bin = d.join("bin");
        fs::create_dir_all(&bin).unwrap();
        let zip = d.join("m.zip");
        zip_yaz(&zip, "MFGUnlocker.dll", b"merhaba");
        assert!(kur(&zip, &bin, "v1").is_err());
        assert!(!dll_yolu(&bin).exists());
    }
}
