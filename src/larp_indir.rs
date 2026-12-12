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
pub const SAS_REPO: &str = "SASKOMANDO/SAS-CNF-LARP-LAUNCHER";
pub const DILIH_REPO: &str = "RicerBoy/DropItLikeItsHot";
/// Gimzzy'nin resmi deposu (V4.5'ten beri GitHub değil, Gitea): sürümler buradan izlenir. Derleme zip'i sürümün
/// SHA256SUMS.txt'iyle doğrulanabiliyorsa Rampa indirir; değilse (10.12'de v4.5.1'de dosya yoktu) kullanıcı seçer.
pub const GIMZZY_KOK: &str = "https://git.gtahub.st/gimzzy/GimzzyLarp";

/// En yeni, indirilebilir ve özeti doğrulanabilen Gimzzy derleme zip'i: (etiket, dosya). Kaynak kod zip'i alınmaz.
pub fn gimzzy_sec(surumler: &[Surum]) -> Option<(String, Varlik)> {
    surumler.iter().filter(|s| !s.draft).find_map(|s| {
        s.assets
            .iter()
            .find(|v| {
                let n = v.name.to_ascii_lowercase();
                // 4.5.1'den beri SHA256SUMS yok: özetsiz dosya `indir::indir_resmi_gitea` ile boyut denetimli iner
                n.ends_with(".zip") && !n.contains("src") && !n.contains("source") && !n.contains("linux")
            })
            .map(|v| (s.tag_name.clone(), v.clone()))
    })
}

/// Kurulu paket AMD sürümü mü (BUILD.txt: "larp v1.1.6 [Windows NVIDIA / Stable] …").
pub fn amd_mi(paket_dir: &Path) -> Option<bool> {
    let b = fs::read_to_string(paket_dir.join("BUILD.txt")).ok()?;
    let ilk = b.lines().next()?.to_ascii_uppercase();
    Some(ilk.contains("AMD"))
}

/// En yeni sürümdeki uygun dosya. `tur`: "FULL" ya da "UPDATE".
pub fn sec(surumler: &[Surum], amd: bool, tur: &str) -> Option<(String, Varlik)> {
    liste(surumler, amd, tur).into_iter().next().map(|(t, v, _)| (t, v))
}

/// Bu türün (AMD/NVIDIA) Windows paketi olan bütün sürümler, en yeni önce: (etiket, dosya, yayın tarihi).
pub fn liste(surumler: &[Surum], amd: bool, tur: &str) -> Vec<(String, Varlik, String)> {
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
    // Etiket olduğu gibi döner: "-amd" silinirse v1.2.4-amd paketi (BUILD.txt "v1.2.4-amd") kendinden eski
    // görünür ve her açılışta yeniden kurulurdu. Ön-sürüm eki karşılaştırmada zaten kararlıdan küçük sayılır.
    adaylar
        .into_iter()
        .map(|(s, v)| (s.tag_name.clone(), v.clone(), s.published_at.clone().unwrap_or_default()))
        .collect()
}

/// Eski sürüm seçmek için uzun liste (50 sürüm; NVIDIA, AMD ve Linux ayrı sürümler olduğundan 10 yetmez).
pub fn tum_surumler() -> Result<Vec<Surum>, String> {
    let ozel = std::env::var("RAMPA_LARP_BESLEME").ok();
    let onbellek = ozel.is_none();
    let url = ozel.unwrap_or_else(|| format!("https://api.github.com/repos/{REPO}/releases?per_page=50"));
    let v: Vec<Surum> = crate::indir::api_json(&url, REPO, "list50", onbellek)?;
    // GitHub'ın liste API'si boş dönebiliyor (10.12): Atom + SHA256SUMS yedeği
    Ok(if v.is_empty() && onbellek { crate::indir::surumler_yedek(REPO) } else { v })
}

/// Paketin sürümü bu etiketle aynı mı (v1.2.3 ↔ "v1.2.3-amd.2" gibi eklerde sayılar karşılaştırılır).
pub fn ayni_surum(paket_surum: &str, etiket: &str) -> bool {
    let (a, b) = (crate::indir::surum_sayi(paket_surum), crate::indir::surum_sayi(etiket));
    !a.is_empty() && a == b
}

/// Resmi fork kartına tıklanınca indirmeden geçilebilecek paket: aynı tür (AMD/NVIDIA), Gimzzy değil ve sürümü
/// en yeni etiketten (`son`) eski değil. Açılmış klasör zip'e tercih edilir.
pub fn hazir_aday(adaylar: &[crate::bul::Aday], amd: bool, son: &str) -> Option<usize> {
    let tur_amd = |a: &crate::bul::Aday| {
        if a.zip {
            a.yol.file_name().map_or(false, |n| n.to_string_lossy().to_ascii_lowercase().contains("-windows-amd-"))
        } else {
            amd_mi(&a.yol).unwrap_or(false)
        }
    };
    let uygun = |a: &crate::bul::Aday| {
        a.surum.starts_with('v') && tur_amd(a) == amd && !crate::indir::yeni_mi(son, &a.surum)
    };
    adaylar
        .iter()
        .position(|a| !a.zip && uygun(a))
        .or_else(|| adaylar.iter().position(|a| a.zip && uygun(a)))
}

/// SAS-CNF (`SASKOMANDO/SAS-CNF-LARP-LAUNCHER`) en yeni sürüm zip varlığını seçer.
pub fn sas_sec(surumler: &[Surum]) -> Option<(String, Varlik)> {
    let mut adaylar: Vec<(&Surum, &Varlik)> = surumler
        .iter()
        .filter(|s| !s.draft)
        .filter_map(|s| {
            s.assets
                .iter()
                .find(|v| {
                    let n = v.name.to_ascii_lowercase();
                    n.ends_with(".zip") && n.contains("sas-cnf")
                })
                .map(|v| (s, v))
        })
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
    adaylar.into_iter().next().map(|(s, v)| (s.tag_name.clone(), v.clone()))
}

/// Bilgisayarda zaten en yeni (veya daha yeni) SAS-CNF paketi varsa indirmeden ona geç.
pub fn sas_hazir_aday(adaylar: &[crate::bul::Aday], son: &str) -> Option<usize> {
    let uygun = |a: &crate::bul::Aday| {
        a.surum.starts_with("SAS-CNF") && !crate::indir::yeni_mi(son, crate::larp::surum_etiketi(&a.surum))
    };
    adaylar
        .iter()
        .position(|a| !a.zip && uygun(a))
        .or_else(|| adaylar.iter().position(|a| a.zip && uygun(a)))
}

/// SAS-CNF zip'ini `hedef`e açar; tek ortak kök klasör önekini (ör. `SAS-CNF-LARP-LAUNCHER-1.4.2/`) soyar
/// ve `.rampa-sas-surum` etiketini yazar.
pub fn sas_ac(zip_yol: &Path, hedef: &Path, tag: &str) -> Result<usize, String> {
    let f = fs::File::open(zip_yol).map_err(|e| t!("Zip açılamadı: {e}", "Could not open the zip: {e}"))?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| t!("Zip bozuk: {e}", "The zip is broken: {e}"))?;
    // Tüm girdiler aynı tek kök klasör altında mı?
    let mut ortak_kok: Option<String> = None;
    let mut ortak_var = true;
    for i in 0..z.len() {
        let Ok(g) = z.by_index(i) else { continue };
        let Some(yol) = guvenli(&g.name().replace('\\', "/")) else { continue };
        let mut comps = yol.components();
        let Some(ilk) = comps.next().map(|c| c.as_os_str().to_string_lossy().into_owned()) else { continue };
        if comps.next().is_none() && !g.is_dir() {
            ortak_var = false;
            break;
        }
        match &ortak_kok {
            None => ortak_kok = Some(ilk),
            Some(k) if !k.eq_ignore_ascii_case(&ilk) => {
                ortak_var = false;
                break;
            }
            _ => {}
        }
    }
    let soy = if ortak_var { ortak_kok } else { None };
    let mut n = 0;
    for i in 0..z.len() {
        let mut g = z.by_index(i).map_err(|e| t!("Zip okunamadı: {e}", "Could not read the zip: {e}"))?;
        if g.is_dir() {
            continue;
        }
        let Some(yol) = guvenli(&g.name().replace('\\', "/")) else { continue };
        let mut parca: Vec<String> = yol.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
        if let Some(k) = &soy {
            if parca.first().is_some_and(|p| p.eq_ignore_ascii_case(k)) {
                parca.remove(0);
            }
        }
        if parca.is_empty() {
            continue;
        }
        let hedef_dosya: PathBuf = std::iter::once(hedef.to_path_buf()).chain(parca.iter().map(PathBuf::from)).collect();
        if let Some(d) = hedef_dosya.parent() {
            fs::create_dir_all(d).map_err(|e| t!("Klasör açılamadı: {e}", "Could not create the folder: {e}"))?;
        }
        let mut veri = Vec::with_capacity(g.size() as usize);
        g.read_to_end(&mut veri).map_err(|e| t!("Zip okunamadı: {e}", "Could not read the zip: {e}"))?;
        fs::write(&hedef_dosya, veri).map_err(|e| t!("{} yazılamadı: {e}", "Could not write {}: {e}", hedef_dosya.display()))?;
        n += 1;
    }
    if !tag.is_empty() {
        let _ = fs::write(hedef.join(".rampa-sas-surum"), format!("{tag}\r\n"));
    }
    Ok(n)
}

/// larp-dilih (`RicerBoy/DropItLikeItsHot`) en yeni sürüm zip varlığını seçer.
/// larp-dilih (4) ya da VODKA (5) için paketi olan bütün sürümler, en yeni önce: (etiket, dosya, yayın tarihi).
/// Her sürümde dosya, o portun kendi seçicisiyle (`dilih_sec` / `vodka_sec`) seçilir.
pub fn port_surumleri(surumler: &[Surum], port: i32) -> Vec<(String, Varlik, String)> {
    surumler
        .iter()
        .filter(|s| !s.draft)
        .filter_map(|s| {
            let tek = std::slice::from_ref(s);
            let (t, v) = if port == 5 { vodka_sec(tek) } else { dilih_sec(tek) }?;
            Some((t, v, s.published_at.clone().unwrap_or_default()))
        })
        .collect()
}

pub fn dilih_sec(surumler: &[Surum]) -> Option<(String, Varlik)> {
    let mut adaylar: Vec<(&Surum, &Varlik)> = surumler
        .iter()
        .filter(|s| !s.draft)
        .filter_map(|s| {
            s.assets
                .iter()
                .find(|v| {
                    let n = v.name.to_ascii_lowercase();
                    // kaynak kod zip'i atlanır (10.12: v1.2.2'de "Larp-dilih-1.2.2-source.zip" önce geliyordu, 3 MB)
                    n.ends_with(".zip") && (n.contains("dilih") || n.contains("larp")) && !n.contains("source") && !n.contains("src")
                })
                .map(|v| (s, v))
        })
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
    adaylar.into_iter().next().map(|(s, v)| (s.tag_name.clone(), v.clone()))
}

/// VODKA (`skuza-oss/vodka`) en yeni sürümün `vodka-win64.zip` varlığı.
pub fn vodka_sec(surumler: &[Surum]) -> Option<(String, Varlik)> {
    let mut adaylar: Vec<(&Surum, &Varlik)> = surumler
        .iter()
        .filter(|s| !s.draft)
        .filter_map(|s| {
            s.assets
                .iter()
                .find(|v| {
                    let n = v.name.to_ascii_lowercase();
                    n.ends_with(".zip") && n.contains("vodka") && n.contains("win64")
                })
                .map(|v| (s, v))
        })
        .collect();
    adaylar.sort_by(|a, b| {
        let ka = (crate::indir::surum_sayi(&a.0.tag_name), !a.0.prerelease);
        let kb = (crate::indir::surum_sayi(&b.0.tag_name), !b.0.prerelease);
        kb.cmp(&ka)
    });
    adaylar.into_iter().next().map(|(s, v)| (s.tag_name.clone(), v.clone()))
}

/// Bilgisayarda en yeni (ya da daha yeni) VODKA zaten varsa indirmeden ona geçilir.
pub fn vodka_hazir_aday(adaylar: &[crate::bul::Aday], son: &str) -> Option<usize> {
    let uygun = |a: &crate::bul::Aday| a.surum.starts_with("VODKA") && !crate::indir::yeni_mi(son, crate::larp::surum_etiketi(&a.surum));
    adaylar.iter().position(|a| !a.zip && uygun(a)).or_else(|| adaylar.iter().position(|a| a.zip && uygun(a)))
}

/// VODKA zip'ini `hedef`e açar (zip'in kökü klasörün kökü olur; Rampa etiketi yazılmaz, sürüm CHANGELOG.md'den).
pub fn vodka_ac(zip_yol: &Path, hedef: &Path) -> Result<usize, String> {
    let n = sas_ac(zip_yol, hedef, "")?;
    let _ = fs::remove_file(hedef.join(".rampa-sas-surum"));
    if !crate::vodka::klasoru(hedef) {
        return Err(t!("Açılan zip'te vodka.exe ya da shader-replace yok.", "The unpacked zip has no vodka.exe or shader-replace."));
    }
    Ok(n)
}

/// Bilgisayarda zaten en yeni (veya daha yeni) larp-dilih paketi varsa indirmeden ona geç.
pub fn dilih_hazir_aday(adaylar: &[crate::bul::Aday], son: &str) -> Option<usize> {
    let uygun = |a: &crate::bul::Aday| {
        a.surum.starts_with("larp-dilih")
            // "larp-dilih v1.2.4.2": ön ek ayıklanmazsa sürüm 0 okunur ve hiçbir klasör hazır sayılmazdı
            && !crate::indir::yeni_mi(son, crate::larp::surum_etiketi(&a.surum))
            // resmi larp güncellemesi üstüne açılmış klasör "hazır" sayılmaz: yeniden indirilir
            && (a.zip || !crate::larp::Paket::dilih_bozuk_mu(&a.yol))
    };
    adaylar
        .iter()
        .position(|a| !a.zip && uygun(a))
        .or_else(|| adaylar.iter().position(|a| a.zip && uygun(a)))
}

/// larp-dilih zip'ini `hedef`e açar (tek ortak kök klasörü soyar) ve `.rampa-dilih-surum` etiketini yazar.
pub fn dilih_ac(zip_yol: &Path, hedef: &Path, tag: &str) -> Result<usize, String> {
    let n = sas_ac(zip_yol, hedef, "")?;
    let _ = fs::remove_file(hedef.join(".rampa-sas-surum"));
    if !tag.is_empty() {
        let _ = fs::write(hedef.join(".rampa-dilih-surum"), format!("{tag}\r\n"));
    }
    // dilih 1.4: kökte dilih-stable.exe + bin\larp.exe, launch.ps1 yok. Yine de larp.exe gerçek olmalı.
    if !crate::larp::larp_klasoru_mu(hedef) {
        return Err(t!(
            "Açılan zip'te bin\\larp.exe (ya da paket işareti) yok. larp-dilih zip'ini seç.",
            "The unpacked zip has no bin\\larp.exe (or package marker). Pick the larp-dilih zip."
        ));
    }
    Ok(n)
}

/// Tek tık indirmenin yeri: kullanıcının İndirilenler klasörü (larp paketlerini elle de oraya açıyorlar);
/// yoksa %LOCALAPPDATA%\Rampa\paketler.
static SECILEN_UST: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);

/// Ayarlar > İndirme klasörü (rampa.ini `indirme_klasoru`): açılışta ve değişince çağrılır.
pub fn ust_ayarla(p: Option<PathBuf>) {
    if let Ok(mut s) = SECILEN_UST.lock() {
        *s = p;
    }
}

/// Oyuncunun seçtiği indirme klasörü (varsa ve duruyorsa).
pub fn secilen_ust() -> Option<PathBuf> {
    SECILEN_UST.lock().ok().and_then(|s| s.clone()).filter(|p| p.is_dir())
}

/// Yeni port paketlerinin açılacağı üst klasör: oyuncunun seçtiği, yoksa İndirilenler, o da yoksa Rampa'nın klasörü.
pub fn otomatik_ust() -> PathBuf {
    if let Some(p) = secilen_ust() {
        return p;
    }
    std::env::var_os("USERPROFILE")
        .map(|u| PathBuf::from(u).join("Downloads"))
        .filter(|p| p.is_dir())
        .unwrap_or_else(yedek_ust)
}

pub fn yedek_ust() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("Rampa")
        .join("paketler")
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
    let test_var = fs::File::open(zip_yol)
        .ok()
        .and_then(|f| zip::ZipArchive::new(f).ok())
        .map_or(false, |z| z.file_names().any(|n| n.to_ascii_lowercase().ends_with("test-build.txt")));
    let r = ac_ic(zip_yol, hedef, true);
    // test derlemesinden normal sürüme (ya da eskiye) geçişte eski TEST-BUILD.txt sürümü yanlış göstermesin
    if r.is_ok() && !test_var {
        let _ = fs::remove_file(hedef.join("TEST-BUILD.txt"));
    }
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
    fn eski_surum_listesi_turune_gore_ve_sirali() {
        let v = |tag: &str, pre: bool, dosyalar: &[&str]| Surum {
            tag_name: tag.into(),
            published_at: Some("2026-12-07T10:00:00Z".into()),
            prerelease: pre,
            draft: false,
            assets: dosyalar.iter().map(|d| Varlik { name: d.to_string(), size: 1, browser_download_url: String::new(), digest: None }).collect(),
        };
        let s = vec![
            v("v1.1.12", false, &["larp-v1.1.12-windows-nvidia-FULL.zip"]),
            v("v1.2.4", false, &["larp-v1.2.4-windows-FULL.zip"]),
            v("v1.2.4-amd", true, &["larp-v1.2.4-amd-windows-amd-FULL.zip"]),
            v("v1.2.1", false, &["larp-v1.2.1-windows-amd-FULL.zip", "larp-v1.2.1-windows-FULL.zip"]),
            v("v1.2.4-linux", true, &["larp-v1.2.4-linux-FULL.tar.gz"]),
        ];
        let n: Vec<String> = liste(&s, false, "FULL").into_iter().map(|x| x.0).collect();
        assert_eq!(n, ["v1.2.4", "v1.2.1", "v1.1.12"]);
        let a: Vec<(String, String)> = liste(&s, true, "FULL").into_iter().map(|x| (x.0, x.1.name)).collect();
        assert_eq!(a, [("v1.2.4-amd".to_string(), "larp-v1.2.4-amd-windows-amd-FULL.zip".to_string()),
                       ("v1.2.1".to_string(), "larp-v1.2.1-windows-amd-FULL.zip".to_string())]);
        assert!(ayni_surum("v1.2.3", "v1.2.3-amd.2") && ayni_surum("v1.2.4", "v1.2.4") && !ayni_surum("v1.2.3", "v1.2.4") && !ayni_surum("?", "v1.2.4"));
    }

    #[test]
    fn dilih_14_launch_ps1_olmadan_acilir() {
        let d = std::env::temp_dir().join(format!("rampa-dilih14zip-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let zy = d.join("dilih-stable-1.4.zip");
        {
            let mut z = zip::ZipWriter::new(fs::File::create(&zy).unwrap());
            let o: zip::write::SimpleFileOptions = Default::default();
            for (ad, veri) in [
                ("dilih-stable/dilih-stable.exe", &b"MZ_DILIH"[..]),
                ("dilih-stable/CHANGELOG.md", b"# larp-dilih changelog\r\n\r\n## 1.4 (unreleased)\r\n"),
                ("dilih-stable/bin/larp.exe", b"MZ_LARP"),
                ("dilih-stable/bin/BUILD.txt", b"dilih-stable 1.4, package dilih-stable-1.4-203502f7f\r\n"),
            ] {
                z.start_file(ad, o).unwrap();
                z.write_all(veri).unwrap();
            }
            z.finish().unwrap();
        }
        let hedef = d.join("dilih-stable-1.4");
        assert_eq!(dilih_ac(&zy, &hedef, "v1.4").unwrap(), 4);
        let p = crate::larp::Paket::ac(&hedef).unwrap();
        assert!(p.dilih());
        assert_eq!(p.surum(), "larp-dilih v1.4");
        let _ = fs::remove_dir_all(&d);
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
        assert_eq!((t.as_str(), v.name.as_str()), ("v1.1.7-amd", "larp-v1.1.7-windows-amd-FULL.zip"));
        // eski AMD paketi BUILD.txt'te "-amd"siz yazar: aynı sürüm yeni sayılmaz
        assert!(!crate::indir::yeni_mi(&t, "v1.1.7"));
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
    fn hazir_aday_indirmeden_secilir() {
        use crate::bul::Aday;
        let z = std::time::SystemTime::now();
        let aday = |yol: PathBuf, zip: bool, surum: &str| Aday { yol, zip, surum: surum.into(), zaman: z };
        let d = std::env::temp_dir().join(format!("rampa-hazir-{}", std::process::id()));
        let amd_dir = d.join("Larp-AMD");
        fs::create_dir_all(&amd_dir).unwrap();
        fs::write(amd_dir.join("BUILD.txt"), "LarpCity v1.2.4-amd (FULL - Windows AMD (amd))\r\n").unwrap();
        let liste = vec![
            aday(d.join("KeyboardFix"), false, "Gimzzy 3.0.0"),
            aday(d.join("larp-v1.1.10/Larp"), false, "v1.2.3"),
            aday(d.join("larp-v1.2.4-amd-windows-amd-FULL.zip"), true, "v1.2.4-amd"),
        ];
        // NVIDIA: kurulu v1.2.3 eski → indirilir; AMD: zip hazır → zip açılır
        assert_eq!(hazir_aday(&liste, false, "v1.2.4"), None);
        assert_eq!(hazir_aday(&liste, false, "v1.2.3"), Some(1));
        assert_eq!(hazir_aday(&liste, true, "v1.2.4-amd"), Some(2));
        assert_eq!(hazir_aday(&liste, true, "v1.2.5-amd"), None);
        // açılmış AMD klasörü zip'ten önce gelir; NVIDIA kartında AMD paketi seçilmez
        let mut iki = liste.clone();
        iki.push(aday(amd_dir.clone(), false, "v1.2.4-amd"));
        assert_eq!(hazir_aday(&iki, true, "v1.2.4-amd"), Some(3));
        assert_eq!(hazir_aday(&iki, false, "v1.2.4"), None);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn larp_124_amd_guncellenir_ve_dongu_yapmaz() {
        // 07.12 gerçek yayın: v1.2.4 (NVIDIA, kararlı) + v1.2.4-amd ve v1.2.4-linux (ön-sürüm)
        let s = vec![
            Surum { tag_name: "v1.2.4-linux".into(), published_at: None, prerelease: true, draft: false,
                    assets: vec![varlik("larp-v1.2.4-linux-linux-UPDATE.zip")] },
            Surum { tag_name: "v1.2.4-amd".into(), published_at: None, prerelease: true, draft: false,
                    assets: vec![varlik("larp-v1.2.4-amd-windows-amd-FULL.zip"), varlik("larp-v1.2.4-amd-windows-amd-UPDATE.zip")] },
            Surum { tag_name: "v1.2.4".into(), published_at: None, prerelease: false, draft: false,
                    assets: vec![varlik("larp-v1.2.4-windows-FULL.zip"), varlik("larp-v1.2.4-windows-UPDATE.zip")] },
            Surum { tag_name: "v1.2.3-amd.2".into(), published_at: None, prerelease: true, draft: false,
                    assets: vec![varlik("larp-v1.2.3-amd.2-windows-amd-UPDATE.zip")] },
        ];
        let (t, v) = sec(&s, false, "UPDATE").unwrap();
        assert_eq!((t.as_str(), v.name.as_str()), ("v1.2.4", "larp-v1.2.4-windows-UPDATE.zip"));
        assert!(crate::indir::yeni_mi(&t, "v1.2.3"));
        assert!(!crate::indir::yeni_mi(&t, &crate::larp::build_surumu("LarpCity v1.2.4 (UPDATE - Windows NVIDIA (main))").unwrap()));
        let (t, v) = sec(&s, true, "UPDATE").unwrap();
        assert_eq!((t.as_str(), v.name.as_str()), ("v1.2.4-amd", "larp-v1.2.4-amd-windows-amd-UPDATE.zip"));
        assert!(crate::indir::yeni_mi(&t, "v1.2.3-amd.2"));
        // kurulduktan sonra BUILD.txt hangi biçimde yazarsa yazsın tekrar önerilmez
        for ilk in ["LarpCity v1.2.4-amd (UPDATE - Windows AMD (amd))", "LarpCity v1.2.4 (UPDATE - Windows AMD)"] {
            let mevcut = crate::larp::build_surumu(ilk).unwrap();
            assert!(!crate::indir::yeni_mi(&t, &mevcut), "{ilk}");
        }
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

    #[test]
    fn sas_cnf_sec_ve_ac() {
        let s = vec![
            Surum { tag_name: "v1.4.1".into(), published_at: None, prerelease: false, draft: false,
                    assets: vec![varlik("SAS-CNF-LARP-LAUNCHER-1.4.1.zip")] },
            Surum { tag_name: "v1.4.2".into(), published_at: None, prerelease: false, draft: false,
                    assets: vec![varlik("SAS-CNF-LARP-LAUNCHER-1.4.2.zip")] },
        ];
        let (t, v) = sas_sec(&s).unwrap();
        assert_eq!((t.as_str(), v.name.as_str()), ("v1.4.2", "SAS-CNF-LARP-LAUNCHER-1.4.2.zip"));

        let d = std::env::temp_dir().join(format!("rampa-saszip-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let zy = d.join("SAS-CNF-LARP-LAUNCHER-1.4.2.zip");
        {
            let mut z = zip::ZipWriter::new(fs::File::create(&zy).unwrap());
            let o: zip::write::SimpleFileOptions = Default::default();
            for (ad, veri) in [
                ("SAS-CNF-LARP-LAUNCHER-1.4.2/sas-launcher.exe", &b"MZ_SAS"[..]),
                ("SAS-CNF-LARP-LAUNCHER-1.4.2/options.ini", b"phone_apps = on\r\n"),
                ("SAS-CNF-LARP-LAUNCHER-1.4.2/bin/larp.exe", b"MZ_LARP"),
                ("SAS-CNF-LARP-LAUNCHER-1.4.2/bin/launch.ps1", b"#"),
            ] {
                z.start_file(ad, o).unwrap();
                z.write_all(veri).unwrap();
            }
            z.finish().unwrap();
        }
        let hedef = d.join("SAS-CNF-v1.4.2");
        assert_eq!(sas_ac(&zy, &hedef, "v1.4.2").unwrap(), 4);
        let p = crate::larp::Paket::ac(&hedef).unwrap();
        assert!(p.sas_cnf());
        assert_eq!(p.surum(), "SAS-CNF v1.4.2");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn dilih_sec_ve_ac() {
        let s = vec![
            Surum { tag_name: "v1.2.4.1".into(), published_at: None, prerelease: false, draft: false,
                    assets: vec![varlik("Larp-dilih-1.2.4.1.zip")] },
            Surum { tag_name: "v1.2.4.2".into(), published_at: None, prerelease: false, draft: false,
                    assets: vec![varlik("Larp-dilih-1.2.4.2.zip")] },
        ];
        let (t, v) = dilih_sec(&s).unwrap();
        assert_eq!((t.as_str(), v.name.as_str()), ("v1.2.4.2", "Larp-dilih-1.2.4.2.zip"));
        // kaynak kod zip'i önce gelse de asıl paket seçilir; eski sürüm listesi her sürümde aynı seçiciyi kullanır
        let k = vec![Surum { tag_name: "v1.2.2".into(), published_at: Some("2026-12-06T10:00:00Z".into()), prerelease: false, draft: false,
                             assets: vec![varlik("Larp-dilih-1.2.2-source.zip"), varlik("Larp-dilih-1.2.2.zip")] }];
        assert_eq!(dilih_sec(&k).unwrap().1.name, "Larp-dilih-1.2.2.zip");
        let l = port_surumleri(&[s[1].clone(), k[0].clone()], 4);
        assert_eq!(l.iter().map(|x| x.1.name.as_str()).collect::<Vec<_>>(), ["Larp-dilih-1.2.4.2.zip", "Larp-dilih-1.2.2.zip"]);

        let d = std::env::temp_dir().join(format!("rampa-dilihzip-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let zy = d.join("Larp-dilih-1.2.4.2.zip");
        {
            let mut z = zip::ZipWriter::new(fs::File::create(&zy).unwrap());
            let o: zip::write::SimpleFileOptions = Default::default();
            for (ad, veri) in [
                ("Larp-dilih-1.2.4.2/larp-launcher.exe", &b"MZ_DILIH"[..]),
                ("Larp-dilih-1.2.4.2/options.ini", b"frame_rate = 60\r\n"),
                ("Larp-dilih-1.2.4.2/bin/larp.exe", b"MZ_LARP"),
                ("Larp-dilih-1.2.4.2/bin/launch.ps1", b"#"),
            ] {
                z.start_file(ad, o).unwrap();
                z.write_all(veri).unwrap();
            }
            z.finish().unwrap();
        }
        let hedef = d.join("larp-dilih-v1.2.4.2");
        assert_eq!(dilih_ac(&zy, &hedef, "v1.2.4.2").unwrap(), 4);
        let p = crate::larp::Paket::ac(&hedef).unwrap();
        assert!(p.dilih());
        assert_eq!(p.surum(), "larp-dilih v1.2.4.2");
        assert!(!p.dilih_bozuk());
        // dilih'in kendi BUILD.txt'i bozuk sayılmaz
        fs::write(hedef.join("BUILD.txt"), "larp-dilih tester package larp-dilih-5bce028d6\r\n").unwrap();
        assert!(!p.dilih_bozuk());
        let aday = crate::bul::Aday { yol: hedef.clone(), zip: false, surum: p.surum(), zaman: std::time::SystemTime::now() };
        assert_eq!(dilih_hazir_aday(std::slice::from_ref(&aday), "v1.2.4.2"), Some(0));
        // 09.12: resmi larp v1.3.0-rc.1 UPDATE'i dilih klasörüne açılmıştı (Yiğit'in makinesindeki BUILD.txt)
        fs::write(
            hedef.join("BUILD.txt"),
            "LarpCity v1.3.0-rc.1 - Windows NVIDIA (release candidate) (UPDATE)\r\nOfficial LarpCity builds come only from https://github.com/larpcity/larp/releases\r\n",
        )
        .unwrap();
        assert!(p.dilih() && p.dilih_bozuk(), "larp-launcher.exe duruyor, BUILD resmi larp'ın");
        assert_eq!(dilih_hazir_aday(std::slice::from_ref(&aday), "v1.2.4.2"), None, "bozuk klasör hazır sayılmaz");
        fs::write(hedef.join("BUILD.txt"), "larp v1.2.6-rc.1 [Windows NVIDIA / Stable]\r\n").unwrap();
        assert!(p.dilih_bozuk());
        // resmi larp'ın sürümü dilih'inkiyle karşılaştırılırsa "yeni" görünür: bu yüzden dilih yalnız kendi deposuna bakar
        assert!(crate::indir::yeni_mi("v1.3.0-rc.1", "v1.2.4.2"));
        let _ = fs::remove_dir_all(&d);
    }
}
