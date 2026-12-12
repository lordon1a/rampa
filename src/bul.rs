//! İlk açılışta kendiliğinden kurulum: larp klasörünü, indirilmiş ama açılmamış larp zip'ini (resmi larp,
//! Gimzzy-Larp…) ve oyunu kullanıcı hiçbir şey seçmeden bulur. Yalnız okur; zip'i, yanına kendi adıyla
//! bir klasöre açar (Windows'un "Tümünü ayıkla"sı gibi).

use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

/// Kullanıcının dosya bıraktığı yerler.
fn kullanici_klasorleri() -> Vec<PathBuf> {
    let Some(ev) = std::env::var_os("USERPROFILE").map(PathBuf::from) else { return vec![] };
    let mut v: Vec<PathBuf> = ["Downloads", "Desktop", "Documents", "OneDrive\\Desktop", "OneDrive\\Masaüstü",
                               "OneDrive\\Documents", "OneDrive\\Belgeler", "Games"]
        .iter()
        .map(|a| ev.join(a))
        .collect();
    // VODKA-Setup.exe (0.6.0+) %LOCALAPPDATA%\VODKA'ya kurar; portatif olmayan kurulum da bulunsun
    if let Some(la) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        for p in [la.join("VODKA"), la.join("Programs").join("VODKA")] {
            if !v.contains(&p) {
                v.push(p);
            }
        }
    }
    v.retain(|p| p.is_dir());
    // Ayarlar'da seçilen indirme klasörü de taranır (oraya inen portlar kendiliğinden bulunsun)
    if let Some(s) = crate::larp_indir::secilen_ust() {
        if !v.contains(&s) {
            v.insert(0, s);
        }
    }
    v
}

/// Sabit disklerin kökleri (C:\, D:\ …).
fn diskler() -> Vec<PathBuf> {
    (b'C'..=b'Z').map(|c| PathBuf::from(format!("{}:\\", c as char))).filter(|p| p.is_dir()).collect()
}

fn larp_zamani(d: &Path) -> std::time::SystemTime {
    let exe = crate::larp::Paket::ac(d).map_or_else(|| d.join("bin").join("larp.exe"), |p| p.larp_exe());
    fs::metadata(exe).and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH)
}

/// Bilgisayardaki larp paketleri; en yeni larp.exe'li olan.
pub fn larp_bul() -> Option<PathBuf> {
    let mut bulunan: Vec<PathBuf> = Vec::new();
    for k in kullanici_klasorleri() {
        bulunan.extend(crate::larp::ara_sinirli(&k, 3, 6000, |d| crate::larp::Paket::ac(d).is_some()));
    }
    for k in diskler() {
        bulunan.extend(crate::larp::ara_sinirli(&k, 2, 4000, |d| crate::larp::Paket::ac(d).is_some()));
    }
    bulunan.into_iter().max_by_key(|d| larp_zamani(d))
}

/// Zip'in içinde larp paketi var mı (en çok iki klasör derinde bin/larp.exe + bin/launch.ps1).
pub fn larp_zip_mi(zip: &Path) -> bool {
    let Ok(f) = fs::File::open(zip) else { return false };
    let Ok(z) = zip::ZipArchive::new(f) else { return false };
    let adlar: Vec<String> = z.file_names().map(|n| n.replace('\\', "/").to_ascii_lowercase()).collect();
    // VODKA: kökte (ya da tek klasör içinde) vodka.exe + shader-replace\
    let vodka = adlar.iter().any(|n| {
        n.ends_with("vodka.exe") && n.matches('/').count() <= 1
            && adlar.iter().any(|m| m.starts_with(&format!("{}shader-replace/", &n[..n.len() - "vodka.exe".len()])))
    });
    vodka || adlar.iter().any(|n| {
        if !n.ends_with("bin/larp.exe") || n.matches('/').count() > 3 {
            return false;
        }
        let bin = &n[..n.len() - "larp.exe".len()]; // ".../bin/"
        let kok = &bin[..bin.len() - "bin/".len()]; // ".../"
        adlar.contains(&format!("{bin}launch.ps1"))
            // 1.2.6-rc / dilih 1.4: launch.ps1 yok, paket işareti bin\BUILD.txt ya da shader-replace
            || adlar.contains(&format!("{bin}BUILD.txt"))
            || adlar.iter().any(|m| m.starts_with(&format!("{bin}shader-replace/")))
            || adlar.contains(&format!("{kok}BUILD.txt"))
            || adlar.contains(&format!("{kok}configure.cmd"))
            || adlar.contains(&format!("{kok}configure.ps1"))
            || adlar.contains(&format!("{kok}options.ini"))
            || adlar.contains(&format!("{kok}dilih-stable.exe"))
            || adlar.contains(&format!("{kok}larp-launcher.exe"))
    })
}

/// İndirilenler ve Masaüstündeki larp zip'leri; en yenisi.
pub fn zip_bul() -> Option<PathBuf> {
    let mut v: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
    for k in kullanici_klasorleri() {
        for e in fs::read_dir(&k).into_iter().flatten().flatten() {
            let p = e.path();
            let zip = p.extension().map_or(false, |x| x.eq_ignore_ascii_case("zip"));
            // larp paketleri 50-400 MB; çok büyük zip'leri (oyunun kendisi gibi) açıp bakmaya değmez
            let boy = e.metadata().map(|m| m.len()).unwrap_or(0);
            if zip && boy < 2 << 30 && larp_zip_mi(&p) {
                v.push((e.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH), p));
            }
        }
    }
    v.into_iter().max_by_key(|x| x.0).map(|x| x.1)
}

/// Zip'i yanına, kendi adında bir klasöre açar (doluysa "-2", "-3"…). Döner: içindeki larp paketi.
pub fn zip_ac(zip: &Path) -> Result<PathBuf, String> {
    let ust = zip.parent().ok_or_else(|| t!("Zip'in klasörü yok.", "The zip has no folder."))?;
    let ad = zip.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "larp".into());
    let bos = |p: &Path| !p.exists() || fs::read_dir(p).map_or(false, |mut r| r.next().is_none());
    let hedef = std::iter::once(ust.join(&ad))
        .chain((2..100).map(|i| ust.join(format!("{ad}-{i}"))))
        .find(|p| bos(p))
        .ok_or_else(|| t!("Zip'i açacak boş klasör yok.", "No empty folder to unpack into."))?;
    let f = fs::File::open(zip).map_err(|e| t!("Zip açılamadı: {e}", "Could not open the zip: {e}"))?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| t!("Zip bozuk: {e}", "The zip is broken: {e}"))?;
    for i in 0..z.len() {
        let mut g = z.by_index(i).map_err(|e| t!("Zip okunamadı: {e}", "Could not read the zip: {e}"))?;
        let ad = g.name().replace('\\', "/");
        let yol = Path::new(&ad);
        // zip-slip: yalnız düz alt yollar
        if !yol.components().all(|c| matches!(c, Component::Normal(_))) {
            continue;
        }
        let h = hedef.join(yol);
        if g.is_dir() {
            fs::create_dir_all(&h).map_err(|e| e.to_string())?;
            continue;
        }
        if let Some(d) = h.parent() {
            fs::create_dir_all(d).map_err(|e| t!("Klasör açılamadı: {e}", "Could not create the folder: {e}"))?;
        }
        let mut veri = Vec::with_capacity(g.size() as usize);
        g.read_to_end(&mut veri).map_err(|e| t!("Zip okunamadı: {e}", "Could not read the zip: {e}"))?;
        fs::write(&h, veri).map_err(|e| t!("{} yazılamadı: {e}", "Could not write {}: {e}", h.display()))?;
    }
    crate::larp::larp_ara(&hedef).ok_or_else(|| t!("Açılan zip'te larp yok.", "No larp in the unpacked zip."))
}

/// Seçilebilecek bir larp: açılmış paket ya da henüz açılmamış zip.
#[derive(Clone, Debug)]
pub struct Aday {
    pub yol: PathBuf,
    pub zip: bool,
    /// "v1.1.6", "Gimzzy 2.0.0", bilinmiyorsa "?"
    pub surum: String,
    pub zaman: std::time::SystemTime,
}

/// Zip'in içindeki paketin sürümü (açmadan): BUILD.txt ya da Gimzzy'nin CHANGES.txt'i.
fn zip_surumu(zip: &Path) -> String {
    let oku = || -> Option<String> {
        let mut z = zip::ZipArchive::new(fs::File::open(zip).ok()?).ok()?;
        let adlar: Vec<String> = z.file_names().map(str::to_string).collect();
        let ilk_satir = |z: &mut zip::ZipArchive<fs::File>, son: &str| -> Option<String> {
            let ad = adlar.iter().filter(|n| n.replace('\\', "/").to_ascii_lowercase().ends_with(son) && n.matches('/').count() <= 1)
                .min_by_key(|n| n.len())?;
            let mut m = String::new();
            z.by_name(ad).ok()?.take(4096).read_to_string(&mut m).ok()?;
            m.lines().next().map(str::to_string)
        };
        if let Some(l) = ilk_satir(&mut z, "copyright-gimzzy.txt").and_then(|_| ilk_satir(&mut z, "changes.txt")) {
            let i = l.find("larp ")? + 5;
            return l[i..].split_whitespace().next().map(|v| format!("Gimzzy {v}"));
        }
        if adlar.iter().any(|n| n.replace('\\', "/").to_ascii_lowercase().ends_with("vodka.exe")) {
            let ad = adlar.iter().find(|n| n.replace('\\', "/").to_ascii_lowercase().ends_with("changelog.md") && n.matches(['/', '\\']).count() <= 1)?.clone();
            let mut m = String::new();
            z.by_name(&ad).ok()?.take(8192).read_to_string(&mut m).ok()?;
            return Some(match crate::vodka::changelog_surum(&m) {
                Some(v) => format!("VODKA {v}"),
                None => "VODKA".into(),
            });
        }
        if adlar.iter().any(|n| n.replace('\\', "/").to_ascii_lowercase().ends_with("sas-launcher.exe")) {
            let ad = zip.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            return Some(match crate::larp::sas_ad_surum(ad) {
                Some(v) => format!("SAS-CNF {v}"),
                None => "SAS-CNF".into(),
            });
        }
        if adlar.iter().any(|n| {
            let n = n.replace('\\', "/").to_ascii_lowercase();
            n.ends_with("larp-launcher.exe") || n.ends_with("dilih-stable.exe")
        }) {
            let ad = zip.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            return Some(match crate::larp::sas_ad_surum(ad) {
                Some(v) => format!("larp-dilih {v}"),
                None => "larp-dilih".into(),
            });
        }
        crate::larp::build_surumu(&ilk_satir(&mut z, "build.txt")?)
    };
    oku().unwrap_or_else(|| "?".into())
}

/// Bilgisayardaki bütün larp'lar: açılmış paketler (yenisi önce), sonra İndirilenler/Masaüstündeki zip'ler.
/// Rampa'nın zaten açtığı zip (yanında aynı adlı klasörde paket var) tekrar listelenmez.
pub fn adaylar() -> Vec<Aday> {
    let paket_mi = |d: &Path| crate::larp::Paket::ac(d).is_some();
    let mut paketler: Vec<PathBuf> = Vec::new();
    for k in kullanici_klasorleri() {
        paketler.extend(crate::larp::ara_hepsi(&k, 3, 6000, paket_mi));
    }
    for k in diskler() {
        for p in crate::larp::ara_hepsi(&k, 2, 4000, paket_mi) {
            if !paketler.contains(&p) {
                paketler.push(p);
            }
        }
    }
    let mut v: Vec<Aday> = paketler
        .into_iter()
        .filter_map(|d| {
            let p = crate::larp::Paket::ac(&d)?;
            Some(Aday { surum: p.surum(), zaman: larp_zamani(&d), yol: d, zip: false })
        })
        .collect();
    v.sort_by(|a, b| b.zaman.cmp(&a.zaman));
    let mut zipler: Vec<Aday> = Vec::new();
    for k in kullanici_klasorleri() {
        for e in fs::read_dir(&k).into_iter().flatten().flatten() {
            let p = e.path();
            let boy = e.metadata().map(|m| m.len()).unwrap_or(0);
            if !p.extension().map_or(false, |x| x.eq_ignore_ascii_case("zip")) || boy >= 2 << 30 || !larp_zip_mi(&p) {
                continue;
            }
            let acilmis = p.file_stem().map(|s| k.join(s)).filter(|d| v.iter().any(|a| a.yol.starts_with(d)));
            if acilmis.is_some() {
                continue;
            }
            zipler.push(Aday { surum: zip_surumu(&p), zaman: e.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH), yol: p, zip: true });
        }
    }
    zipler.sort_by(|a, b| b.zaman.cmp(&a.zaman));
    v.extend(zipler);
    v
}

/// Oyun klasörü (game_scarlett_master.exe): önce kullanıcı klasörleri, sonra diskler.
pub fn oyun_bul() -> Option<PathBuf> {
    let oyun = crate::larp::oyun_klasoru_mu;
    for k in kullanici_klasorleri() {
        if let Some(d) = crate::larp::ara_sinirli(&k, 4, 8000, oyun) {
            return Some(d);
        }
    }
    for k in diskler() {
        if let Some(d) = crate::larp::ara_sinirli(&k, 5, 30000, oyun) {
            return Some(d);
        }
    }
    None
}

#[cfg(test)]
mod test {
    use super::*;
    use std::io::Write;

    #[test]
    fn gimzzy_gibi_zip_bulunur_ve_acilir() {
        let d = std::env::temp_dir().join(format!("rampa-bul-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let zip_yol = d.join("Gimzzy-Larp_3.zip");
        {
            let mut z = zip::ZipWriter::new(fs::File::create(&zip_yol).unwrap());
            let o = zip::write::SimpleFileOptions::default();
            for (ad, veri) in [("Gimzzy-Larp1/bin/larp.exe", &b"MZ.."[..]), ("Gimzzy-Larp1/bin/launch.ps1", b"#"),
                               ("Gimzzy-Larp1/COPYRIGHT-GIMZZY.txt", b"x"), ("../kacak.txt", b"x")] {
                z.start_file(ad, o).unwrap();
                z.write_all(veri).unwrap();
            }
            z.finish().unwrap();
        }
        assert!(larp_zip_mi(&zip_yol));
        let p = zip_ac(&zip_yol).unwrap();
        assert_eq!(p, d.join("Gimzzy-Larp_3").join("Gimzzy-Larp1"));
        assert!(crate::larp::Paket::ac(&p).unwrap().gimzzy());
        assert!(!d.join("kacak.txt").exists(), "zip-slip reddedilir");
        // ikinci açış yeni klasöre
        assert_eq!(zip_ac(&zip_yol).unwrap(), d.join("Gimzzy-Larp_3-2").join("Gimzzy-Larp1"));
        // larp olmayan zip
        let baska = d.join("baska.zip");
        {
            let mut z = zip::ZipWriter::new(fs::File::create(&baska).unwrap());
            z.start_file("bin/larp.exe", zip::write::SimpleFileOptions::default()).unwrap();
            z.finish().unwrap();
        }
        assert!(!larp_zip_mi(&baska), "launch.ps1 yoksa larp değil");
        // dilih 1.4: launch.ps1 yok, bin\BUILD.txt var
        let dilih = d.join("dilih-stable-1.4.zip");
        {
            let mut z = zip::ZipWriter::new(fs::File::create(&dilih).unwrap());
            let o = zip::write::SimpleFileOptions::default();
            for (ad, veri) in [
                ("dilih-stable/dilih-stable.exe", &b"MZ"[..]),
                ("dilih-stable/bin/larp.exe", b"MZ.."),
                ("dilih-stable/bin/BUILD.txt", b"dilih-stable 1.4\r\n"),
            ] {
                z.start_file(ad, o).unwrap();
                z.write_all(veri).unwrap();
            }
            z.finish().unwrap();
        }
        assert!(larp_zip_mi(&dilih), "dilih 1.4 zip'i taninmali");
        assert_eq!(zip_surumu(&dilih), "larp-dilih v1.4");
        let _ = fs::remove_dir_all(d);
    }
}

