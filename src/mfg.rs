//! MFG Unlocker (github.com/dashdogy/MFG-Unlocker, MIT): DLSS çoklu kare üretimini (3x, 4x) RTX 20/30/40'ta
//! açan topluluk modu. Rampa onu taşımaz: yalnız resmi GitHub sürümünden indirir (GitHub'ın SHA-256 özetiyle),
//! zip'teki tek DLL'i larp'ın bin klasörüne `dxgi.dll` adıyla koyar. Ad seçimi: larp dxgi.dll'yi doğrudan
//! içe aktarır (erken yüklenir); winmm.dll Türkçe yamanın, version.dll'yi larp hiç yüklemez.
//!
//! Rampa'nın koyduğu DLL `rampa-mfg.txt` izinden tanınır (sürüm + SHA-256). Başka bir dxgi.dll (ReShade gibi)
//! varsa üstüne yazılmaz; kaldırırken yalnız Rampa'nınki silinir.

use crate::indir::{self, Surum, Varlik};
use std::fs;
use std::io::Read;
use std::path::Path;

pub const REPO: &str = "dashdogy/MFG-Unlocker";
pub const AD: &str = "dxgi.dll";
const IZ: &str = "rampa-mfg.txt";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Durum {
    /// Rampa'nın kurduğu MFG Unlocker yerinde
    pub kurulu: bool,
    pub surum: String,
    /// bin'de Rampa'nın koymadığı bir dxgi.dll var (başka mod)
    pub yabanci: bool,
}

pub fn durum(bin: &Path) -> Durum {
    let dll = bin.join(AD);
    let iz = fs::read_to_string(bin.join(IZ)).ok();
    match (dll.is_file(), iz) {
        (true, Some(iz)) => {
            let mut s = iz.lines();
            let surum = s.next().unwrap_or("").trim().to_string();
            let ozet = s.next().unwrap_or("").trim().to_string();
            // iz var ama DLL değişmiş: başkası yazmış
            let ayni = indir::sha256_dosya(&dll).map(|h| h.eq_ignore_ascii_case(&ozet)).unwrap_or(false);
            Durum { kurulu: ayni, surum, yabanci: !ayni }
        }
        (true, None) => Durum { kurulu: false, surum: String::new(), yabanci: true },
        _ => Durum::default(),
    }
}

/// Sürümdeki zip: "MFGUnlocker-v1.7.3.zip".
pub fn varlik(s: &Surum) -> Option<&Varlik> {
    s.assets.iter().find(|v| {
        let n = v.name.to_ascii_lowercase();
        n.starts_with("mfgunlocker") && n.ends_with(".zip")
    })
}

/// İndirilmiş (özeti doğrulanmış) zip'ten MFGUnlocker.dll'yi bin\dxgi.dll olarak kurar.
pub fn kur(zip: &Path, bin: &Path, surum: &str) -> Result<(), String> {
    let d = durum(bin);
    if d.yabanci {
        return Err(t!("larp'ın klasöründe başka bir dxgi.dll var (ReShade gibi bir mod). Üstüne yazmıyorum; önce onu kaldır.",
                      "There's another dxgi.dll in larp's folder (a mod like ReShade). Not overwriting it; remove that one first."));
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
    let gecici = bin.join("dxgi.dll.rampa-yeni");
    fs::write(&gecici, &veri).map_err(|e| t!("Yazılamadı: {e}", "Could not write: {e}"))?;
    let ozet = indir::sha256_dosya(&gecici).map_err(|e| e.to_string())?;
    fs::rename(&gecici, bin.join(AD)).map_err(|e| {
        let _ = fs::remove_file(&gecici);
        t!("Yazılamadı (oyun açık olabilir): {e}", "Could not write (the game may be running): {e}")
    })?;
    fs::write(bin.join(IZ), format!("{surum}\n{ozet}\n")).map_err(|e| e.to_string())?;
    Ok(())
}

/// Rampa'nın kurduğu MFG Unlocker'ı kaldırır. Modun kendi ayar dosyası (RTXMFG-*.json) kalır.
pub fn kaldir(bin: &Path) -> Result<(), String> {
    let d = durum(bin);
    if d.yabanci {
        return Err(t!("Buradaki dxgi.dll'yi Rampa kurmamış; silmiyorum.", "Rampa didn't install this dxgi.dll; not deleting it."));
    }
    if d.kurulu {
        fs::remove_file(bin.join(AD)).map_err(|e| t!("Silinemedi (oyun açık olabilir): {e}", "Could not delete (the game may be running): {e}"))?;
    }
    let _ = fs::remove_file(bin.join(IZ));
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
        kur(&zip, &bin, "v1.7.3").unwrap();
        let s = durum(&bin);
        assert!(s.kurulu && !s.yabanci && s.surum == "v1.7.3");
        assert_eq!(fs::read(bin.join(AD)).unwrap(), b"MZ sahte dll");
        kaldir(&bin).unwrap();
        assert!(!bin.join(AD).exists() && !bin.join(IZ).exists());
    }

    #[test]
    fn baska_dxgi_ezilmez_silinmez() {
        let d = klasor("yabanci");
        let bin = d.join("bin");
        fs::create_dir_all(&bin).unwrap();
        fs::write(bin.join(AD), b"MZ reshade").unwrap();
        let zip = d.join("m.zip");
        zip_yaz(&zip, "MFGUnlocker.dll", b"MZ sahte dll");
        assert!(durum(&bin).yabanci);
        assert!(kur(&zip, &bin, "v1").is_err());
        assert!(kaldir(&bin).is_err());
        assert_eq!(fs::read(bin.join(AD)).unwrap(), b"MZ reshade");
    }

    #[test]
    fn dll_olmayan_reddedilir() {
        let d = klasor("bozuk");
        let bin = d.join("bin");
        fs::create_dir_all(&bin).unwrap();
        let zip = d.join("m.zip");
        zip_yaz(&zip, "MFGUnlocker.dll", b"merhaba");
        assert!(kur(&zip, &bin, "v1").is_err());
        assert!(!bin.join(AD).exists());
    }
}
