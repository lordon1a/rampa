//! HelixSR FG (deneysel): HelixSR'ın OptiScaler çatalı (HelixSR Scaler) larp'ın bin\ klasörüne dxgi.dll olarak girer,
//! larp'ın DLSS kare üretimi isteğini HelixSR-FG'ye verir (RTX 20/30'da da 2x-6x). Kaynak: HelixSR'ın resmi GitHub
//! sürümündeki zip (lonewolf0622/HelixSR); özet GitHub'ın verdiği SHA-256 ile doğrulanır (indir::indir).
//! Kurulan her dosya bin\rampa-helixsr.txt'ye yazılır; kaldırınca yalnız onlar silinir.

use crate::indir::{Surum, Varlik};
use std::fs;
use std::io::Read;
use std::path::Path;

pub const REPO: &str = "lonewolf0622/HelixSR";
/// Rampa'nın izi: 1. satır sürüm, sonra kurulan dosyalar (bin'e göre)
pub const IZ: &str = "rampa-helixsr.txt";
/// zip içindeki kaynak klasör (kökten sonra)
const KAYNAK: &str = "helixsr-scaler/";

/// Discord'da 3070 Ti'de denenmiş ayarlar (larp'ın DLSS-G isteği → HelixSR-FG; larp'ın D3D12Core'una dokunmaz).
const INI_AYAR: &[(&str, &str, &str)] = &[
    ("FrameGen", "Enabled", "true"),
    ("FrameGen", "FGInput", "nvngxfg"),
    ("FrameGen", "FGOutput", "auto"),
    ("FrameGen", "FGNvngxReplacement", "HelixSR-FG"),
    ("DLSSG", "InterpolationCount", "2"),
    ("DLSSG", "UseGamesReflexMarkers", "false"),
    ("Inputs", "EnableFfxInputs", "true"),
    ("Inputs", "UseFfxInputs", "false"),
    ("Inputs", "EnableHotSwapping", "true"),
    ("FSR", "FsrAgilitySDKUpgrade", "false"),
    ("Spoofing", "Dxgi", "false"),
    ("fakenvapi", "UseFakenvapi", "false"),
    ("fakenvapi", "ForceReflex", "1"),
];

/// AMD / Intel / GTX (NVIDIA RTX dışı) için ek OptiScaler ayarları: DXGI NVIDIA spoofing ve fakenvapi.
const INI_AYAR_AMD: &[(&str, &str, &str)] = &[
    ("Spoofing", "Dxgi", "true"),
    ("fakenvapi", "UseFakenvapi", "true"),
];

pub struct Durum {
    pub kurulu: bool,
    pub surum: String,
    /// bin\dxgi.dll var ama Rampa koymamış (başka bir mod)
    pub yabanci_dxgi: bool,
}

pub fn durum(bin: &Path) -> Durum {
    match fs::read_to_string(bin.join(IZ)) {
        Ok(m) => Durum { kurulu: true, surum: m.lines().next().unwrap_or("").trim().to_string(), yabanci_dxgi: false },
        Err(_) => Durum { kurulu: false, surum: String::new(), yabanci_dxgi: bin.join("dxgi.dll").exists() },
    }
}

/// Sürümdeki zip: "HelixSR-3.4.1.zip" (Desktop kurulumları değil).
pub fn varlik(s: &Surum) -> Option<&Varlik> {
    s.assets.iter().find(|v| {
        let n = v.name.to_ascii_lowercase();
        n.starts_with("helixsr-") && n.ends_with(".zip") && !n.contains("desktop")
    })
}

/// zip içi yol → bin'e göre hedef (None: alınmaz). OptiScaler.dll dxgi.dll olur.
fn hedef(ad: &str) -> Option<String> {
    let ad = ad.replace('\\', "/");
    let i = ad.find(KAYNAK)?;
    let r = &ad[i + KAYNAK.len()..];
    if r.is_empty() || r.ends_with('/') || r.contains("..") || r.starts_with('/') {
        return None;
    }
    match r {
        "OptiScaler.dll" => Some("dxgi.dll".into()),
        "OptiScaler.ini" => Some("OptiScaler.ini".into()),
        _ if r.starts_with("OptiScaler/") => Some(r.to_string()),
        _ => None,
    }
}

/// OptiScaler.ini'de [bölüm] anahtar = değer (yoksa bölümün sonuna eklenir).
fn ini_ayarla(metin: &str, ayar: &[(&str, &str, &str)]) -> String {
    let nl = if metin.contains("\r\n") { "\r\n" } else { "\n" };
    let mut satir: Vec<String> = metin.lines().map(str::to_string).collect();
    for (bolum, k, v) in ayar {
        let bas = satir.iter().position(|s| s.trim().eq_ignore_ascii_case(&format!("[{bolum}]")));
        let Some(bas) = bas else {
            satir.push(format!("[{bolum}]"));
            satir.push(format!("{k}={v}"));
            continue;
        };
        let son = satir.iter().enumerate().skip(bas + 1).find(|(_, s)| s.trim_start().starts_with('[')).map_or(satir.len(), |(i, _)| i);
        let var = (bas + 1..son).find(|&i| {
            let t = satir[i].trim();
            !t.starts_with(';') && t.split_once('=').map_or(false, |(a, _)| a.trim().eq_ignore_ascii_case(k))
        });
        match var {
            Some(i) => satir[i] = format!("{k}={v}"),
            None => satir.insert(son, format!("{k}={v}")),
        }
    }
    let mut out = satir.join(nl);
    out.push_str(nl);
    out
}

/// İndirilmiş (özeti doğrulanmış) zip'ten HelixSR Scaler'ı bin'e kurar.
/// `nvidia_rtx == false` (AMD / Intel / GTX) iken OptiScaler.ini'de DXGI spoofing ve fakenvapi açılır.
pub fn kur(zip: &Path, bin: &Path, surum: &str, nvidia_rtx: bool) -> Result<(), String> {
    let d = durum(bin);
    if d.yabanci_dxgi {
        return Err(t!("larp'ın bin klasöründe başka bir dxgi.dll var (başka bir mod). Önce onu kaldır.",
                      "There's another dxgi.dll in larp's bin folder (another mod). Remove it first."));
    }
    // dilih'in kendi kopyası sayılmaz: HelixSR kuruluyken Rampa dilih'i LARP_MFG_UNLOCKER=0 ile açar
    if crate::mfg::durum(bin).kurulu && !crate::mfg::dilih_kopyasi(bin) {
        return Err(t!("MFG Unlocker kurulu: ikisi aynı anda çalışmaz. Önce MFG Unlocker'ı kaldır.",
                      "MFG Unlocker is installed: the two don't work together. Remove MFG Unlocker first."));
    }
    let f = fs::File::open(zip).map_err(|e| t!("Zip açılamadı: {e}", "Could not open the zip: {e}"))?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| t!("Zip bozuk: {e}", "The zip is broken: {e}"))?;
    // önce hepsini geçici klasöre: yarım kurulum bırakmamak için
    let gecici = bin.join("helixsr.rampa-yeni");
    let _ = fs::remove_dir_all(&gecici);
    let mut dosyalar: Vec<String> = Vec::new();
    for i in 0..z.len() {
        let mut g = z.by_index(i).map_err(|e| t!("Zip okunamadı: {e}", "Could not read the zip: {e}"))?;
        let Some(h) = hedef(g.name()) else { continue };
        let yol = gecici.join(&h);
        if let Some(u) = yol.parent() {
            fs::create_dir_all(u).map_err(|e| t!("Yazılamadı: {e}", "Could not write: {e}"))?;
        }
        let mut b = Vec::new();
        g.read_to_end(&mut b).map_err(|e| t!("Zip okunamadı: {e}", "Could not read the zip: {e}"))?;
        if h == "OptiScaler.ini" {
            let mut metin = ini_ayarla(&String::from_utf8_lossy(&b), INI_AYAR);
            if !nvidia_rtx {
                metin = ini_ayarla(&metin, INI_AYAR_AMD);
            }
            b = metin.into_bytes();
        }
        fs::write(&yol, &b).map_err(|e| t!("Yazılamadı: {e}", "Could not write: {e}"))?;
        dosyalar.push(h);
    }
    let gerekli = ["dxgi.dll", "OptiScaler.ini", "OptiScaler/custom/HelixSR-FG/dlssg/nvngx_dlssg.dll"];
    if let Some(eksik) = gerekli.iter().find(|g| !dosyalar.iter().any(|d| d == *g)) {
        let _ = fs::remove_dir_all(&gecici);
        return Err(t!("HelixSR zip'inde {} yok; bu sürüm Rampa'nın beklediği gibi değil.", "{} is missing from the HelixSR zip; this release isn't what Rampa expects.", eksik));
    }
    let dll = fs::read(gecici.join("dxgi.dll")).unwrap_or_default();
    if dll.len() < 2 || &dll[..2] != b"MZ" {
        let _ = fs::remove_dir_all(&gecici);
        return Err(t!("OptiScaler.dll bir Windows DLL'i değil.", "OptiScaler.dll isn't a Windows DLL."));
    }
    // eskisini (güncelleme) kaldırıp yerine taşı
    if d.kurulu {
        kaldir(bin)?;
    }
    if bin.join("OptiScaler").exists() {
        let _ = fs::remove_dir_all(&gecici);
        return Err(t!("bin'de Rampa'nın koymadığı bir OptiScaler klasörü var; dokunmuyorum.", "There's an OptiScaler folder in bin Rampa didn't add; leaving it alone."));
    }
    for ust in ["dxgi.dll", "OptiScaler.ini", "OptiScaler"] {
        fs::rename(gecici.join(ust), bin.join(ust)).map_err(|e| {
            t!("Yazılamadı (oyun açık olabilir): {e}", "Could not write (the game may be running): {e}")
        })?;
    }
    let _ = fs::remove_dir_all(&gecici);
    let mut iz = format!("{surum}\n");
    iz.push_str("dxgi.dll\nOptiScaler.ini\nOptiScaler/\n");
    fs::write(bin.join(IZ), iz).map_err(|e| e.to_string())?;
    Ok(())
}

/// Rampa'nın kurduğu HelixSR Scaler'ı kaldırır (izdeki dosyalar + OptiScaler'ın kendi günlüğü).
pub fn kaldir(bin: &Path) -> Result<(), String> {
    let Ok(m) = fs::read_to_string(bin.join(IZ)) else { return Ok(()) };
    for s in m.lines().skip(1).map(str::trim).filter(|s| !s.is_empty() && !s.contains("..")) {
        let yol = bin.join(s.trim_end_matches('/'));
        let r = if s.ends_with('/') { fs::remove_dir_all(&yol) } else { fs::remove_file(&yol) };
        if let Err(e) = r {
            if e.kind() != std::io::ErrorKind::NotFound {
                return Err(t!("Silinemedi (oyun açık olabilir): {e}", "Could not delete (the game may be running): {e}"));
            }
        }
    }
    for g in ["OptiScaler.log", "OptiScaler.ini.bak"] {
        let _ = fs::remove_file(bin.join(g));
    }
    fs::remove_file(bin.join(IZ)).map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;
    use std::io::Write;

    fn zip_yap(yol: &Path) {
        let f = fs::File::create(yol).unwrap();
        let mut z = zip::ZipWriter::new(f);
        let o = zip::write::SimpleFileOptions::default();
        for (ad, veri) in [
            ("HelixSR-9.9.9/helixsr-scaler/OptiScaler.dll", &b"MZ opti"[..]),
            ("HelixSR-9.9.9/helixsr-scaler/OptiScaler.ini", &b"[FrameGen]\r\n; x\r\nEnabled=auto\r\nFGInput=auto\r\n[DLSSG]\r\nInterpolationCount=auto\r\n[Spoofing]\r\nDxgi=auto\r\n"[..]),
            ("HelixSR-9.9.9/helixsr-scaler/OptiScaler/custom/HelixSR-FG/dlssg/nvngx_dlssg.dll", &b"MZ fg"[..]),
            ("HelixSR-9.9.9/helixsr-scaler/OptiScaler/D3D12_OptiScaler/D3D12Core.dll", &b"MZ d3d"[..]),
            ("HelixSR-9.9.9/helixsr-scaler/setup_linux.sh", &b"x"[..]),
            ("HelixSR-9.9.9/HelixSR/helixsr.dll", &b"MZ h"[..]),
            ("HelixSR-9.9.9/helixsr-scaler/../../kotu.dll", &b"MZ"[..]),
        ] {
            z.start_file(ad, o).unwrap();
            z.write_all(veri).unwrap();
        }
        z.finish().unwrap();
    }

    #[test]
    fn kurulur_ayarlanir_kaldirilir() {
        let kok = std::env::temp_dir().join(format!("rampa-helix-{}", std::process::id()));
        let _ = fs::remove_dir_all(&kok);
        let bin = kok.join("bin");
        fs::create_dir_all(bin.join("D3D12")).unwrap();
        fs::write(bin.join("D3D12").join("D3D12Core.dll"), b"larp").unwrap();
        let zip = kok.join("h.zip");
        zip_yap(&zip);
        kur(&zip, &bin, "v9.9.9", true).unwrap();
        assert!(durum(&bin).kurulu);
        assert_eq!(durum(&bin).surum, "v9.9.9");
        assert_eq!(fs::read(bin.join("dxgi.dll")).unwrap(), b"MZ opti");
        assert!(bin.join("OptiScaler/custom/HelixSR-FG/dlssg/nvngx_dlssg.dll").is_file());
        assert!(!bin.join("setup_linux.sh").exists() && !bin.join("HelixSR").exists());
        assert!(!kok.join("kotu.dll").exists(), "zip dışına yazmaz");
        assert_eq!(fs::read(bin.join("D3D12").join("D3D12Core.dll")).unwrap(), b"larp", "larp'ın D3D12Core'una dokunmaz");
        let ini = fs::read_to_string(bin.join("OptiScaler.ini")).unwrap();
        for s in ["FGInput=nvngxfg", "FGNvngxReplacement=HelixSR-FG", "InterpolationCount=2", "Dxgi=false", "UseFakenvapi=false", "FsrAgilitySDKUpgrade=false", "ForceReflex=1"] {
            assert!(ini.contains(s), "{s} yok:\n{ini}");
        }
        assert!(!ini.contains("FGInput=auto"));
        // AMD / RTX dışı kurulum: DXGI spoofing ve fakenvapi açılır
        kur(&zip, &bin, "v9.9.10", false).unwrap();
        assert_eq!(durum(&bin).surum, "v9.9.10");
        let ini_amd = fs::read_to_string(bin.join("OptiScaler.ini")).unwrap();
        for s in ["FGInput=nvngxfg", "FGNvngxReplacement=HelixSR-FG", "Dxgi=true", "UseFakenvapi=true", "ForceReflex=1"] {
            assert!(ini_amd.contains(s), "AMD {s} yok:\n{ini_amd}");
        }
        fs::write(bin.join("OptiScaler.log"), "x").unwrap();
        kaldir(&bin).unwrap();
        assert!(!durum(&bin).kurulu);
        for g in ["dxgi.dll", "OptiScaler.ini", "OptiScaler", "OptiScaler.log"] {
            assert!(!bin.join(g).exists(), "{g} kaldı");
        }
        assert!(bin.join("D3D12").join("D3D12Core.dll").is_file());
        // başka bir modun dxgi.dll'i varsa kurmaz
        fs::write(bin.join("dxgi.dll"), b"MZ baska").unwrap();
        assert!(kur(&zip, &bin, "v1", true).is_err());
        assert_eq!(fs::read(bin.join("dxgi.dll")).unwrap(), b"MZ baska");
        let _ = fs::remove_dir_all(&kok);
    }

    /// Gerçek sürüm zip'iyle: RAMPA_HELIX_ZIP=<HelixSR-x.zip> cargo test -- --ignored gercek_zip
    #[test]
    #[ignore]
    fn gercek_zip() {
        let zip = std::path::PathBuf::from(std::env::var("RAMPA_HELIX_ZIP").unwrap());
        let kok = std::env::temp_dir().join(format!("rampa-helix-gercek-{}", std::process::id()));
        let _ = fs::remove_dir_all(&kok);
        let bin = kok.join("bin");
        fs::create_dir_all(&bin).unwrap();
        kur(&zip, &bin, "gercek", true).unwrap();
        let ini = fs::read_to_string(bin.join("OptiScaler.ini")).unwrap();
        for s in ["FGInput=nvngxfg", "FGNvngxReplacement=HelixSR-FG", "FGOutput=auto", "UseGamesReflexMarkers=false", "EnableFfxInputs=true", "UseFfxInputs=false", "EnableHotSwapping=true", "FsrAgilitySDKUpgrade=false", "Dxgi=false", "UseFakenvapi=false", "ForceReflex=1"] {
            assert_eq!(ini.lines().filter(|l| l.trim() == s).count(), 1, "{s}");
        }
        assert!(bin.join("OptiScaler/custom/HelixSR-FG/dlssg/nvngx_dlssg.dll").is_file());
        println!("dxgi {} bayt", fs::metadata(bin.join("dxgi.dll")).unwrap().len());
        kaldir(&bin).unwrap();
        assert_eq!(fs::read_dir(&bin).unwrap().count(), 0, "bin boş kalmalı");
        let _ = fs::remove_dir_all(&kok);
    }
}
