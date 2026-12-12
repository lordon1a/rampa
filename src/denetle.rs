//! `rampa.exe --denetle <rapor.json>`: desteklenen her portun ve her mod kartının kaynağını sınar (10.12 Yiğit:
//! "her port güncellemesinde seninle uğraşmak istemiyorum"). Rampa port/mod güncellemelerini zaten kendisi kurar;
//! elle düzeltme gereken, kaynak beklenmedik değiştiğinde olur: dosya adı değişti (seçici eşleşmez), depo taşındı,
//! liste boş döndü, SHA-256 özeti yok, paket düzeni değişti (bin\launch.ps1 kalktı). Bunları bulur, rapora yazar;
//! çıkış kodu 0 = sorun yok, 1 = düzeltilecek sorun var. Token harcamaz; zamanlanmış görev (araclar\izci.ps1)
//! sorun görünce Discord'a yazar ve düzeltme oturumunu başlatır.
//!
//! Port sürümü önceki denetimden beri değiştiyse küçük paketi indirip içini de sınar (Rampa'nın paketi tanıması
//! ve başlatması için gereken dosyalar). Önceki sürümler rapor klasöründeki `denetim-durum.json`'da tutulur.

use crate::indir::{self, Surum, Varlik};
use crate::{larp_indir, mfg, modlar, vodka};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Serialize, Debug, Clone)]
pub struct Satir {
    /// "port" | "mod" | "arac"
    pub tur: &'static str,
    pub ad: String,
    pub kaynak: String,
    pub son_surum: String,
    pub dosya: String,
    /// "tamam" | "bilgi" (izlenir, düzeltme gerekmez) | "sorun"
    pub durum: &'static str,
    pub not: String,
}

#[derive(Serialize)]
struct Rapor {
    zaman: i64,
    rampa: &'static str,
    sorun_sayisi: usize,
    satirlar: Vec<Satir>,
}

#[derive(Serialize, Deserialize, Default)]
struct Durum {
    /// kaynak → son denetlenen etiket (paket içi bir kez sınansın)
    #[serde(default)]
    goruldu: BTreeMap<String, String>,
}

fn satir(tur: &'static str, ad: &str, kaynak: &str) -> Satir {
    Satir { tur, ad: ad.into(), kaynak: kaynak.into(), son_surum: String::new(), dosya: String::new(), durum: "tamam", not: String::new() }
}

fn sorun(mut s: Satir, not: impl Into<String>) -> Satir {
    let not = not.into();
    // istek sınırı ve ağ kopukluğu düzeltilecek bir şey değil: düzeltme oturumu boşuna açılmasın
    s.durum = if gecici_mi(&not) { "bilgi" } else { "sorun" };
    s.not = if s.durum == "bilgi" { format!("geçici: {not}") } else { not };
    s
}

fn gecici_mi(not: &str) -> bool {
    let n = not.to_lowercase();
    ["çok istek", "too many requests", "internete ulaşılamadı", "couldn't reach the internet", "github 5", "answered 5",
     "döndü.", "timed out", "zaman aşımı", "connection"]
        .iter()
        .any(|k| n.contains(k))
        && !n.contains("404")
}

/// Seçilen dosya indirilebilir mi: özeti olmalı (Rampa özetsiz dosya indirmez).
fn dosya_sina(mut s: Satir, tag: &str, v: Option<&Varlik>, secici: &str) -> Satir {
    s.son_surum = tag.into();
    match v {
        None => sorun(s, format!("son sürümde Rampa'nın seçicisine ({secici}) uyan dosya yok: dosya adı değişmiş olabilir")),
        Some(v) if v.digest.is_none() => {
            s.dosya = v.name.clone();
            sorun(s, "dosyanın SHA-256 özeti yok: Rampa indirmez (SHA256SUMS.txt eklenmeli ya da GitHub özeti)")
        }
        Some(v) => {
            s.dosya = v.name.clone();
            s
        }
    }
}

/// Zip'in dosya adları (ters bölü düzeltilmiş, küçük harf).
fn zip_adlari(zip: &Path) -> Result<Vec<String>, String> {
    let f = fs::File::open(zip).map_err(|e| e.to_string())?;
    let z = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
    Ok(z.file_names().map(|n| n.replace('\\', "/").to_ascii_lowercase()).collect())
}

/// Port paketinin içi: Rampa'nın tanıması ve başlatması için gerekenler. Döner: eksikler.
fn paket_eksikleri(adlar: &[String], tur: &str) -> Vec<&'static str> {
    let var = |son: &str| {
        let son = son.to_ascii_lowercase();
        adlar.iter().any(|n| {
            let n = n.to_ascii_lowercase();
            n == son || n.ends_with(&format!("/{son}"))
        })
    };
    let mut eksik = Vec::new();
    match tur {
        "vodka" => {
            if !var(vodka::EXE) {
                eksik.push("vodka.exe");
            }
        }
        "update" => {
            if !var("bin/larp.exe") {
                eksik.push("bin/larp.exe");
            }
        }
        _ => {
            if !var("bin/larp.exe") {
                eksik.push("bin/larp.exe");
            }
            // 1.2.6-rc / dilih 1.4 launch.ps1 göndermiyor; Paket::ac bin\BUILD.txt ile de tanır.
            if !var("bin/launch.ps1") && !var("bin/BUILD.txt") {
                eksik.push("bin/launch.ps1 (ya da bin/BUILD.txt)");
            }
        }
    }
    eksik
}

/// Yeni port sürümünün paketini indirip içini sınar (yalnız etiket değiştiyse).
fn paket_sina(mut s: Satir, v: &Varlik, tur: &str, gecici: &Path) -> Satir {
    // GitHub dosyalarında özet zorunlu; özetsiz yalnız Gimzzy'nin kendi Gitea deposundan (boyut denetimli)
    let zip = match indir::indir_resmi_gitea(v, crate::larp_indir::GIMZZY_KOK, gecici, |_, _| {}, || false) {
        Ok(z) => z,
        Err(e) => return sorun(s, format!("yeni paket indirilemedi: {e}")),
    };
    let r = zip_adlari(&zip);
    let _ = fs::remove_file(&zip);
    match r {
        Err(e) => sorun(s, format!("paket zip olarak açılmadı: {e}")),
        Ok(adlar) => {
            let eksik = paket_eksikleri(&adlar, tur);
            if eksik.is_empty() {
                s.not = "yeni paket indirildi, içi beklenen düzende".into();
                s
            } else {
                sorun(s, format!("yeni paketin düzeni değişmiş, eksik: {} (Rampa tanıyamaz/başlatamaz)", eksik.join(", ")))
            }
        }
    }
}

fn liste(repo: &str, env: &str) -> Result<Vec<Surum>, String> {
    let v = indir::surumler(repo, env)?;
    if v.is_empty() {
        return Err("sürüm listesi boş (GitHub API ve yedekler)".into());
    }
    Ok(v)
}

pub fn calistir(rapor: &Path) -> i32 {
    indir::taze_yenile_ac(true);
    let klasor = rapor.parent().map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from("."));
    let durum_yolu = klasor.join("denetim-durum.json");
    let mut durum: Durum = fs::read_to_string(&durum_yolu).ok().and_then(|m| serde_json::from_str(&m).ok()).unwrap_or_default();
    let gecici = std::env::temp_dir().join(format!("rampa-denetim-{}", std::process::id()));
    let _ = fs::create_dir_all(&gecici);
    let mut sat: Vec<Satir> = Vec::new();

    // ---- portlar
    // yeni etiketse paketi indirip içine bak; (satır, dosya, paket türü, durum anahtarı)
    let mut yeni_mi = |anahtar: &str, tag: &str| -> bool {
        let eski = durum.goruldu.get(anahtar).cloned();
        durum.goruldu.insert(anahtar.into(), tag.into());
        eski.as_deref() != Some(tag)
    };
    match liste(larp_indir::REPO, "RAMPA_LARP_BESLEME") {
        Err(e) => sat.push(sorun(satir("port", "larp", larp_indir::REPO), e)),
        Ok(v) => {
            for (ad, amd, tur) in [("larp NVIDIA", false, "UPDATE"), ("larp NVIDIA", false, "FULL"), ("larp-amd", true, "UPDATE"), ("larp-amd", true, "FULL")] {
                let secim = larp_indir::sec(&v, amd, tur);
                let tag = secim.as_ref().map(|(t, _)| t.clone()).unwrap_or_default();
                let mut s = dosya_sina(satir("port", &format!("{ad} {tur}"), larp_indir::REPO), &tag, secim.as_ref().map(|(_, v)| v), &format!("-windows-{}{tur}.zip", if amd { "amd-" } else { "" }));
                if s.durum == "tamam" && tur == "UPDATE" && yeni_mi(&format!("{ad} {tur}"), &tag) {
                    if let Some((_, va)) = &secim {
                        s = paket_sina(s, va, "update", &gecici);
                    }
                }
                sat.push(s);
            }
        }
    }
    type Secici = fn(&[Surum]) -> Option<(String, Varlik)>;
    let github_portlar: [(&str, &str, &str, Secici, &str, &str); 3] = [
        ("larp-dilih", larp_indir::DILIH_REPO, "RAMPA_DILIH_BESLEME", larp_indir::dilih_sec, "dilih/larp *.zip", "tam"),
        ("SAS-CNF", larp_indir::SAS_REPO, "RAMPA_SAS_BESLEME", larp_indir::sas_sec, "sas-cnf *.zip", "tam"),
        ("VODKA", vodka::REPO, "RAMPA_VODKA_BESLEME", larp_indir::vodka_sec, "vodka-win64*.zip", "vodka"),
    ];
    for (ad, repo, env, sec, secici, tur) in github_portlar {
        match liste(repo, env) {
            Err(e) => sat.push(sorun(satir("port", ad, repo), e)),
            Ok(v) => {
                let secim = sec(&v);
                let tag = secim.as_ref().map(|(t, _)| t.clone()).unwrap_or_default();
                let mut s = dosya_sina(satir("port", ad, repo), &tag, secim.as_ref().map(|(_, v)| v), secici);
                if s.durum == "tamam" && yeni_mi(ad, &tag) {
                    if let Some((_, va)) = &secim {
                        s = paket_sina(s, va, tur, &gecici);
                    }
                }
                sat.push(s);
            }
        }
    }
    // Gimzzy (Gitea): derlemesi henüz yüklenmemiş sürüm "bilgi"; dosya var ama seçilemiyorsa sorun
    match indir::gitea_surumler(larp_indir::GIMZZY_KOK, "gimzzy-list") {
        Err(e) => sat.push(sorun(satir("port", "Gimzzy", larp_indir::GIMZZY_KOK), e)),
        Ok(v) => {
            let mut s = satir("port", "Gimzzy", larp_indir::GIMZZY_KOK);
            let son = v.iter().find(|x| !x.draft);
            s.son_surum = son.map(|x| x.tag_name.clone()).unwrap_or_default();
            match (son, larp_indir::gimzzy_sec(&v)) {
                (None, _) => s = sorun(s, "Gitea'da sürüm yok"),
                (Some(x), Some((t, va))) if t == x.tag_name => {
                    s.dosya = va.name.clone();
                    if yeni_mi("Gimzzy", &t) {
                        s = paket_sina(s, &va, "tam", &gecici);
                    }
                }
                (Some(x), _) if x.assets.is_empty() => {
                    s.durum = "bilgi";
                    s.not = "son sürümün hazır derlemesi henüz yüklenmemiş (yalnız kaynak kod); yüklenince Rampa indirir".into();
                }
                (Some(x), _) => {
                    let adlar: Vec<&str> = x.assets.iter().map(|a| a.name.as_str()).collect();
                    s = sorun(s, format!("son sürümde dosya var ama indirilebilir/doğrulanabilir zip seçilemedi: {} (SHA256SUMS.txt yok ya da ad farklı)", adlar.join(", ")));
                }
            }
            sat.push(s);
        }
    }

    // ---- mod kartları
    for t in modlar::KATALOG {
        let mut s = satir("mod", t.ad, t.repo);
        match indir::son_surum(t.repo, t.besleme_env) {
            Err(e) => s = sorun(s, format!("son sürüm alınamadı: {e}")),
            Ok(su) => s = dosya_sina(s, &su.tag_name, modlar::varlik(t, &su), "modlar::varlik"),
        }
        sat.push(s);
    }
    // ---- kartların yanında indirilenler
    for (ad, repo, env, sec) in [
        ("Intel XeSS (MFG kartı)", modlar::XESS_REPO, modlar::XESS_BESLEME_ENV, modlar::xess_varlik as fn(&Surum) -> Option<&Varlik>),
        ("MFG Unlocker (Sistem)", mfg::REPO, "RAMPA_MFG_BESLEME", mfg::varlik),
        ("Streamline", mfg::SL_REPO, "RAMPA_SL_BESLEME", mfg::sl_varlik),
        ("HelixSR (Sistem)", crate::helix::REPO, "RAMPA_HELIX_BESLEME", crate::helix::varlik),
    ] {
        let mut s = satir("arac", ad, repo);
        match indir::son_surum(repo, env) {
            Err(e) => s = sorun(s, format!("son sürüm alınamadı: {e}")),
            Ok(su) => s = dosya_sina(s, &su.tag_name, sec(&su), "seçici"),
        }
        sat.push(s);
    }
    {
        let mut s = satir("arac", "Türkçe Yama", crate::yama::REPO);
        match indir::son_surum(crate::yama::REPO, "RAMPA_YAMA_BESLEME") {
            Err(e) => s = sorun(s, format!("son sürüm alınamadı: {e}")),
            Ok(su) => {
                let v = su.assets.iter().find(|v| v.name == crate::yama::VARLIK);
                s = dosya_sina(s, &su.tag_name, v, crate::yama::VARLIK);
            }
        }
        sat.push(s);
    }

    let _ = fs::remove_dir_all(&gecici);
    indir::taze_yenile_ac(false);
    let sorun_sayisi = sat.iter().filter(|s| s.durum == "sorun").count();
    let r = Rapor { zaman: crate::haber::simdi(), rampa: env!("CARGO_PKG_VERSION"), sorun_sayisi, satirlar: sat };
    let _ = fs::create_dir_all(&klasor);
    let _ = fs::write(rapor, serde_json::to_string_pretty(&r).unwrap_or_default());
    let _ = fs::write(&durum_yolu, serde_json::to_string_pretty(&durum).unwrap_or_default());
    i32::from(sorun_sayisi > 0)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn paket_duzeni_eksikleri() {
        let ad = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(paket_eksikleri(&ad(&["larp/bin/larp.exe", "larp/bin/launch.ps1"]), "tam").is_empty());
        assert!(paket_eksikleri(&ad(&["larp/bin/larp.exe", "larp/bin/BUILD.txt"]), "tam").is_empty());
        assert_eq!(
            paket_eksikleri(&ad(&["gimzzylarpv4/bin/larp.exe", "gimzzylarpv4/play.cmd"]), "tam"),
            vec!["bin/launch.ps1 (ya da bin/BUILD.txt)"]
        );
        assert!(paket_eksikleri(&ad(&["larp/bin/larp.exe"]), "update").is_empty());
        assert_eq!(paket_eksikleri(&ad(&["vodka/readme.txt"]), "vodka"), vec!["vodka.exe"]);
    }

    #[test]
    fn gecici_hatalar_sorun_sayilmaz() {
        let s = sorun(satir("mod", "x", "a/b"), "son sürüm alınamadı: GitHub şu an çok istek aldı, biraz sonra dene.");
        assert_eq!(s.durum, "bilgi");
        let s = sorun(satir("mod", "x", "a/b"), "son sürümde Rampa'nın seçicisine (z) uyan dosya yok");
        assert_eq!(s.durum, "sorun");
        assert_eq!(sorun(satir("mod", "x", "a/b"), "son sürüm alınamadı: GitHub 404 döndü.").durum, "sorun");
    }

    /// Canlı: cargo test denetim_canli -- --ignored --nocapture
    #[test]
    #[ignore]
    fn denetim_canli() {
        let d = std::env::temp_dir().join("rampa-denetim-test");
        let k = calistir(&d.join("rapor.json"));
        eprintln!("{}", fs::read_to_string(d.join("rapor.json")).unwrap());
        eprintln!("çıkış {k}");
    }
}
