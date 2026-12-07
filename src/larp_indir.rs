//! larp'ı resmi GitHub sürümünden kurar ya da günceller (github.com/larpcity/larp, GPL-3.0).
//! Rampa larp dosyası barındırmaz; kullanıcı isteyince projenin kendi sürüm dosyasını indirir ve GitHub'ın
//! verdiği SHA-256 özetiyle doğrular.
//!
//! İlk kurulum: `larp-<sürüm>-windows-<nvidia|amd>-FULL.zip` (tam Larp klasörü, ~130 MB).
//! Güncelleme: `…-UPDATE.zip` (~16 MB) mevcut Larp klasörünün üstüne açılır; larp'ın kendi notuna göre
//! options.ini, controls.ini, cache\, data\ ve game-dir.txt bu zipte yoktur, olduğu gibi kalır.
//! Zip'teki .bat dosyaları (ör. Defender istisnası) ve INSTALL-UPDATE.txt açılmaz.

use crate::indir::{Surum, Varlik};
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

pub const REPO: &str = "larpcity/larp";

/// Kurulu paket AMD sürümü mü (BUILD.txt: "larp v1.1.6 [Windows NVIDIA / Stable] …").
pub fn amd_mi(paket_dir: &Path) -> Option<bool> {
    let b = fs::read_to_string(paket_dir.join("BUILD.txt")).ok()?;
    let ilk = b.lines().next()?.to_ascii_uppercase();
    Some(ilk.contains("AMD"))
}

/// En yeni sürümdeki uygun dosya. `tur`: "FULL" ya da "UPDATE".
pub fn sec(surumler: &[Surum], amd: bool, tur: &str) -> Option<(String, Varlik)> {
    // v1.2.0'dan beri NVIDIA paketi "-windows-FULL.zip" (adında "nvidia" yok); eski ad da kabul edilir.
    let tur = tur.to_ascii_lowercase();
    let ekler: Vec<String> = if amd {
        vec![format!("-windows-amd-{tur}.zip")]
    } else {
        vec![format!("-windows-nvidia-{tur}.zip"), format!("-windows-{tur}.zip")]
    };
    let uyar = |ad: &str| {
        let ad = ad.to_ascii_lowercase();
        ekler.iter().any(|e| ad.ends_with(e.as_str()))
    };
    let mut adaylar: Vec<(&Surum, &Varlik)> = surumler
        .iter()
        .filter(|s| !s.draft)
        .filter_map(|s| s.assets.iter().find(|v| uyar(&v.name)).map(|v| (s, v)))
        .collect();
    adaylar.sort_by(|a, b| {
        let ka = (
            crate::indir::surum_sayi(&a.0.tag_name),
            !a.0.prerelease,
            crate::indir::surum_oncelik(&a.0.tag_name),
        );
        let kb = (
            crate::indir::surum_sayi(&b.0.tag_name),
            !b.0.prerelease,
            crate::indir::surum_oncelik(&b.0.tag_name),
        );
        kb.cmp(&ka)
    });
    adaylar.first().map(|(s, v)| (s.tag_name.trim_end_matches("-amd").to_string(), (*v).clone()))
}

fn guvenli(ad: &str) -> Option<PathBuf> {
    let p = Path::new(ad);
    p.components().all(|c| matches!(c, Component::Normal(_))).then(|| p.to_path_buf())
}

/// Zip'i `hedef`e açar; baştaki "Larp/" klasörü atlanır. Döner: açılan dosya sayısı.
pub fn ac(zip_yol: &Path, hedef: &Path) -> Result<usize, String> {
    ac_ic(zip_yol, hedef, false)
}

fn ac_ic(zip_yol: &Path, hedef: &Path, koru_kullanici: bool) -> Result<usize, String> {
    let f = fs::File::open(zip_yol).map_err(|e| t!("Zip açılamadı: {e}", "Could not open the zip: {e}"))?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| t!("Zip bozuk: {e}", "The zip is broken: {e}"))?;
    let mut n = 0;
    for i in 0..z.len() {
        let mut g = z.by_index(i).map_err(|e| t!("Zip okunamadı: {e}", "Could not read the zip: {e}"))?;
        if g.is_dir() {
            continue;
        }
        let Some(yol) = guvenli(g.name()) else { continue };
        let mut parca: Vec<String> = yol.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
        if parca.len() > 1 && parca[0].eq_ignore_ascii_case("larp") {
            parca.remove(0);
        } else if parca.len() == 1 {
            continue; // INSTALL-UPDATE.txt gibi kök notlar
        }
        let ad = parca.last().map(|s| s.to_ascii_lowercase()).unwrap_or_default();
        if ad.ends_with(".bat") {
            continue;
        }
        let hedef_dosya: PathBuf = std::iter::once(hedef.to_path_buf()).chain(parca.iter().map(PathBuf::from)).collect();
        if koru_kullanici
            && parca.len() == 1
            && matches!(ad.as_str(), "options.ini" | "controls.ini" | "game-dir.txt")
            && hedef_dosya.exists()
        {
            continue;
        }
        if let Some(d) = hedef_dosya.parent() {
            fs::create_dir_all(d).map_err(|e| t!("Klasör açılamadı: {e}", "Could not create the folder: {e}"))?;
        }
        let mut veri = Vec::with_capacity(g.size() as usize);
        g.read_to_end(&mut veri).map_err(|e| t!("Zip okunamadı: {e}", "Could not read the zip: {e}"))?;
        fs::write(&hedef_dosya, veri).map_err(|e| t!("{} yazılamadı: {e}", "Could not write {}: {e}", hedef_dosya.display()))?;
        n += 1;
    }
    Ok(n)
}

/// BUILD.txt'teki "Shader Cache Impact/Compatibility vs …: FULL|PARTIAL|NONE" satırına göre
/// bu sürüm shader önbelleğini yeniden derletir mi.
pub fn yeniden_derler(paket_dir: &Path) -> bool {
    let Ok(b) = fs::read_to_string(paket_dir.join("BUILD.txt")) else { return false };
    b.lines()
        .find(|l| l.trim_start().to_ascii_lowercase().starts_with("shader cache"))
        .and_then(|l| l.split_once(':'))
        .map_or(false, |(_, d)| !d.trim_start().to_ascii_uppercase().starts_with("NONE"))
}

/// Güncelleme zip'ini mevcut paketin üstüne açar. Zip bin\shader-replace'in tamamını taşıdığı için
/// eski sürümden kalan shader yamaları önce kenara alınır (tam kurulumla aynı klasör çıkar);
/// açma başarısız olursa eski klasör geri konur.
pub fn guncelle_ac(zip_yol: &Path, hedef: &Path) -> Result<usize, String> {
    let shader_var = fs::File::open(zip_yol)
        .ok()
        .and_then(|f| zip::ZipArchive::new(f).ok())
        .map_or(false, |z| z.file_names().any(|n| n.replace('\\', "/").to_ascii_lowercase().contains("bin/shader-replace/")));
    let sr = hedef.join("bin").join("shader-replace");
    let eski = hedef.join("bin").join("shader-replace.rampa-eski");
    let kenara = shader_var && sr.is_dir() && {
        let _ = fs::remove_dir_all(&eski);
        fs::rename(&sr, &eski).is_ok()
    };
    let r = ac_ic(zip_yol, hedef, true);
    if kenara {
        if r.is_ok() && sr.is_dir() {
            let _ = fs::remove_dir_all(&eski);
        } else {
            let _ = fs::remove_dir_all(&sr);
            let _ = fs::rename(&eski, &sr);
        }
    }
    r
}

/// İlk kurulum klasörü: seçilen klasörün içinde `kok` (doluysa `<kok>-2`, `<kok>-3`…).
pub fn yeni_klasor_ad(ust: &Path, kok: &str) -> PathBuf {
    let bos = |p: &Path| !p.exists() || fs::read_dir(p).map_or(false, |mut r| r.next().is_none());
    let ilk = ust.join(kok);
    if bos(&ilk) {
        return ilk;
    }
    (2..100).map(|i| ust.join(format!("{kok}-{i}"))).find(|p| bos(p)).unwrap_or(ilk)
}

/// İlk kurulum klasörü: seçilen klasörün içinde "Larp" (doluysa "Larp-2", "Larp-3"…).
#[cfg(test)]
pub fn yeni_klasor(ust: &Path) -> PathBuf {
    yeni_klasor_ad(ust, "Larp")
}

#[cfg(test)]
mod test {
    use super::*;
    use std::io::Write;

    fn varlik(ad: &str) -> Varlik {
        Varlik { name: ad.into(), size: 1, browser_download_url: String::new(), digest: Some("sha256:00".into()) }
    }

    #[test]
    fn dogru_paket_secilir() {
        let s = vec![
            Surum { tag_name: "v1.1.7".into(), published_at: None, prerelease: false, draft: false,
                    assets: vec![varlik("larp-v1.1.7-linux-proton-FULL.zip"), varlik("larp-v1.1.7-windows-nvidia-FULL.zip"),
                                 varlik("larp-v1.1.7-windows-nvidia-UPDATE.zip")] },
            Surum { tag_name: "v1.1.7-amd".into(), published_at: None, prerelease: false, draft: false,
                    assets: vec![varlik("larp-v1.1.7-windows-amd-FULL.zip"), varlik("larp-v1.1.7-windows-amd-UPDATE.zip")] },
            Surum { tag_name: "v1.1.6".into(), published_at: None, prerelease: false, draft: false, assets: vec![varlik("larp-v1.1.6-windows-nvidia-UPDATE.zip")] },
        ];
        let (t, v) = sec(&s, false, "UPDATE").unwrap();
        assert_eq!((t.as_str(), v.name.as_str()), ("v1.1.7", "larp-v1.1.7-windows-nvidia-UPDATE.zip"));
        let (t, v) = sec(&s, true, "FULL").unwrap();
        assert_eq!((t.as_str(), v.name.as_str()), ("v1.1.7", "larp-v1.1.7-windows-amd-FULL.zip"));
        assert!(sec(&s[2..], true, "FULL").is_none());
        // v1.2.x adları: NVIDIA "-windows-*.zip", AMD aynı sürümde; Linux seçilmez.
        let mut y = vec![Surum { tag_name: "v1.2.1".into(), published_at: None, prerelease: false, draft: false,
            assets: vec![varlik("larp-v1.2.1-linux-UPDATE.zip"), varlik("larp-v1.2.1-windows-amd-UPDATE.zip"),
                         varlik("larp-v1.2.1-windows-FULL.zip"), varlik("larp-v1.2.1-windows-UPDATE.zip"),
                         varlik("larp-v1.2.1-windows-amd-FULL.zip")] }];
        y.extend(s.clone());
        let (t, v) = sec(&y, false, "UPDATE").unwrap();
        assert_eq!((t.as_str(), v.name.as_str()), ("v1.2.1", "larp-v1.2.1-windows-UPDATE.zip"));
        let (t, v) = sec(&y, false, "FULL").unwrap();
        assert_eq!((t.as_str(), v.name.as_str()), ("v1.2.1", "larp-v1.2.1-windows-FULL.zip"));
        let (t, v) = sec(&y, true, "UPDATE").unwrap();
        assert_eq!((t.as_str(), v.name.as_str()), ("v1.2.1", "larp-v1.2.1-windows-amd-UPDATE.zip"));
    }

    #[test]
    fn amd_on_surum_siralamasi_ve_taslak_atlama() {
        let s = vec![
            Surum { tag_name: "v1.2.4".into(), published_at: None, prerelease: false, draft: true,
                    assets: vec![varlik("larp-v1.2.4-windows-UPDATE.zip")] },
            Surum { tag_name: "v1.2.3-amd.1".into(), published_at: None, prerelease: true, draft: false,
                    assets: vec![varlik("larp-v1.2.3-amd.1-windows-amd-UPDATE.zip")] },
            Surum { tag_name: "v1.2.3-amd.2".into(), published_at: None, prerelease: true, draft: false,
                    assets: vec![varlik("larp-v1.2.3-amd.2-windows-amd-UPDATE.zip"), varlik("larp-v1.2.3-amd.2-windows-amd-FULL.zip")] },
            Surum { tag_name: "v1.2.3-linux.1".into(), published_at: None, prerelease: true, draft: false,
                    assets: vec![varlik("larp-v1.2.3-linux.1-linux-UPDATE.zip")] },
            Surum { tag_name: "v1.2.3".into(), published_at: None, prerelease: false, draft: false,
                    assets: vec![varlik("larp-v1.2.3-windows-UPDATE.zip"), varlik("larp-v1.2.3-windows-FULL.zip")] },
        ];
        // Taslak atlanır; NVIDIA kararlı v1.2.3 alır
        let (t, v) = sec(&s, false, "UPDATE").unwrap();
        assert_eq!((t.as_str(), v.name.as_str()), ("v1.2.3", "larp-v1.2.3-windows-UPDATE.zip"));
        // AMD v1.2.3-amd.2 > v1.2.3-amd.1 seçer
        let (t, v) = sec(&s, true, "UPDATE").unwrap();
        assert_eq!((t.as_str(), v.name.as_str()), ("v1.2.3-amd.2", "larp-v1.2.3-amd.2-windows-amd-UPDATE.zip"));
    }

    #[test]
    fn guncelleme_eski_shader_yamalarini_temizler() {
        let d = std::env::temp_dir().join(format!("rampa-larpsr-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let sr = d.join("bin").join("shader-replace");
        fs::create_dir_all(sr.join("nvidia-od")).unwrap();
        fs::write(sr.join("eski.compute.dxil"), b"x").unwrap();
        fs::write(sr.join("ortak.compute.dxil"), b"eski").unwrap();
        fs::write(d.join("options.ini"), b"frame_rate = 60").unwrap();
        let zy = d.join("u.zip");
        {
            let mut z = zip::ZipWriter::new(fs::File::create(&zy).unwrap());
            let o: zip::write::SimpleFileOptions = Default::default();
            for (ad, veri) in [("Larp/bin/larp.exe", "yeni"), ("Larp/bin/shader-replace/ortak.compute.dxil", "yeni"),
                               ("Larp/bin/shader-replace/nvidia-od/a.dxil", "a")] {
                z.start_file(ad, o).unwrap();
                z.write_all(veri.as_bytes()).unwrap();
            }
            z.finish().unwrap();
        }
        assert_eq!(guncelle_ac(&zy, &d).unwrap(), 3);
        assert!(!sr.join("eski.compute.dxil").exists());
        assert_eq!(fs::read(sr.join("ortak.compute.dxil")).unwrap(), b"yeni");
        assert!(sr.join("nvidia-od").join("a.dxil").is_file());
        assert!(!d.join("bin").join("shader-replace.rampa-eski").exists());
        assert_eq!(fs::read(d.join("options.ini")).unwrap(), b"frame_rate = 60");
        fs::write(d.join("BUILD.txt"), "LARP v1.2.1 (UPDATE)\r\nShader Cache Impact vs v1.2.0: PARTIAL/FULL (x)\r\n").unwrap();
        assert!(yeniden_derler(&d));
        fs::write(d.join("BUILD.txt"), "Larp v1.1.12\nShader Cache Compatibility vs v1.1.7-v1.1.11: NONE (no recompile needed)\n").unwrap();
        assert!(!yeniden_derler(&d));
        // Bozuk zip: eski shader klasörü yerinde kalır.
        fs::write(&zy, b"bozuk").unwrap();
        assert!(guncelle_ac(&zy, &d).is_err());
        assert_eq!(fs::read(sr.join("ortak.compute.dxil")).unwrap(), b"yeni");
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn guncelleme_zipi_ustune_acilir_kullanici_dosyalari_kalir() {
        let d = std::env::temp_dir().join(format!("rampa-larpzip-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let paket = d.join("Larp");
        fs::create_dir_all(paket.join("bin")).unwrap();
        fs::write(paket.join("bin").join("larp.exe"), b"eski").unwrap();
        fs::write(paket.join("controls.ini"), b"sensitivity = 3.00").unwrap();
        fs::write(paket.join("game-dir.txt"), b"C:\\Oyun").unwrap();
        let zy = d.join("u.zip");
        {
            let mut z = zip::ZipWriter::new(fs::File::create(&zy).unwrap());
            let o: zip::write::SimpleFileOptions = Default::default();
            for (ad, veri) in [("INSTALL-UPDATE.txt", "not"), ("Larp/bin/larp.exe", "yeni"), ("Larp/BUILD.txt", "larp v1.1.7 [Windows NVIDIA / Stable]"),
                               ("Larp/2b-Optional-Defender-Exclusion-RunAsAdmin.bat", "x"), ("Larp/../kacak.txt", "x")] {
                z.start_file(ad, o).unwrap();
                z.write_all(veri.as_bytes()).unwrap();
            }
            z.finish().unwrap();
        }
        assert_eq!(ac(&zy, &paket).unwrap(), 2);
        assert_eq!(fs::read(paket.join("bin").join("larp.exe")).unwrap(), b"yeni");
        assert_eq!(fs::read(paket.join("controls.ini")).unwrap(), b"sensitivity = 3.00");
        assert!(!paket.join("2b-Optional-Defender-Exclusion-RunAsAdmin.bat").exists());
        assert!(!paket.join("INSTALL-UPDATE.txt").exists() && !d.join("kacak.txt").exists());
        assert_eq!(amd_mi(&paket), Some(false));
        assert_eq!(yeni_klasor(&d), d.join("Larp-2"));
        let _ = fs::remove_dir_all(d);
    }
}
