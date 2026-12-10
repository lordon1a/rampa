//! Hazır kayıtlar: topluluğun paylaştığı ilerlemiş kayıtlar (hikâye %20…%100, bölüm başları). Liste
//! AmericasLauncher deposunun `saves` klasöründen okunur; her zip larp'ın kendi kayıt düzenini
//! (`saves\<kullanıcı>\<scid>\…`) taşır. İndirilen dosya GitHub'ın verdiği git blob özetiyle (SHA-1)
//! ve boyutla doğrulanır, sonra `kayit::hazirdan_al` ile alınır (mevcut kayıt önce yedeklenir).

use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

pub const DEPO: &str = "isaac-btw/AmericasLauncher";
const LISTE_URL: &str = "https://api.github.com/repos/isaac-btw/AmericasLauncher/contents/saves";
/// Test beslemesi: listeyi bu adresten okur (yerel sahte sunucu, gerçek ağ yok).
const BESLEME_ENV: &str = "RAMPA_HAZIR_BESLEME";
/// Bir kayıt zip'i en çok bu kadar olabilir (bugünkülerin en büyüğü 7 MB).
const EN_BUYUK: u64 = 64 << 20;

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
pub struct HazirKayit {
    pub name: String,
    pub size: u64,
    /// git blob SHA-1 (GitHub içerik API'si verir)
    pub sha: String,
    #[serde(default)]
    pub download_url: Option<String>,
    #[serde(rename = "type", default)]
    pub tur: String,
    /// jsDelivr yedeğinden gelen kayıtta SHA-256 (hex); varsa doğrulama bununla yapılır
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
}

impl HazirKayit {
    /// Görünen ad: "%20 Story" → "Hikâye %20", "Chapter 2 - Missions 1-10" → "2. Bölüm · Görev 1-10".
    pub fn etiket(&self) -> String {
        etiket(&self.name)
    }
}

fn kok_ad(ad: &str) -> &str {
    ad.strip_suffix(".zip").or_else(|| ad.strip_suffix(".ZIP")).unwrap_or(ad).trim()
}

/// Hikâye yüzdesi ("%20 Story" → 20).
fn hikaye_yuzde(kok: &str) -> Option<u32> {
    let (y, kalan) = kok.strip_prefix('%')?.split_once(' ')?;
    kalan.trim().eq_ignore_ascii_case("story").then(|| y.parse().ok())?
}

/// "Chapter 2 - X" → (2, "X").
fn bolum(kok: &str) -> Option<(u32, &str)> {
    let r = kok.strip_prefix("Chapter ")?;
    let (n, x) = r.split_once(" - ")?;
    Some((n.trim().parse().ok()?, x.trim()))
}

fn bolum_aciklama(x: &str) -> String {
    if let Some(g) = x.strip_prefix("Missions ") {
        return t!("Görev {}", "Missions {}", g);
    }
    match x.to_ascii_lowercase().as_str() {
        "start" => t!("Başlangıç", "Start"),
        "jason house" => t!("Jason'ın evi", "Jason's house"),
        "can control both characters" => t!("İki karakter açık", "Both characters playable"),
        _ => x.to_string(),
    }
}

pub fn etiket(ad: &str) -> String {
    let kok = kok_ad(ad);
    if let Some(y) = hikaye_yuzde(kok) {
        return t!("Hikâye %{}", "Story {}%", y);
    }
    if let Some((n, x)) = bolum(kok) {
        return t!("{}. Bölüm · {}", "Chapter {} · {}", n, bolum_aciklama(x));
    }
    if kok.to_ascii_lowercase().starts_with("modded starter") {
        return t!("Modlu başlangıç · her şey açık", "Modded starter · everything maxed");
    }
    kok.to_string()
}

/// Sıra: hikâye yüzdeleri (küçükten büyüğe), sonra bölümler (bölüm, görev sırası), sonra diğerleri.
fn sira_anahtari(ad: &str) -> (u8, u32, u32, String) {
    let kok = kok_ad(ad);
    if let Some(y) = hikaye_yuzde(kok) {
        return (0, y, 0, String::new());
    }
    if let Some((n, x)) = bolum(kok) {
        // "Start"/"Jason House" bölümün başı; "Missions a-b" ondan sonra; diğerleri en sonda
        let alt = if x.eq_ignore_ascii_case("start") || x.eq_ignore_ascii_case("jason house") {
            0
        } else if x.starts_with("Missions") {
            1
        } else {
            2
        };
        return (1, n, alt, x.to_string());
    }
    (2, 0, 0, kok.to_ascii_lowercase())
}

/// API cevabından yalnız indirilebilir zip dosyaları, sıralı.
pub fn suz(mut v: Vec<HazirKayit>) -> Vec<HazirKayit> {
    let besleme = std::env::var_os(BESLEME_ENV).is_some();
    v.retain(|k| {
        k.tur == "file"
            && k.name.to_ascii_lowercase().ends_with(".zip")
            && k.size > 0
            && k.size <= EN_BUYUK
            && k.sha.len() == 40
            && k.download_url.as_deref().is_some_and(|u| u.starts_with("https://") || besleme)
    });
    v.sort_by_key(|k| sira_anahtari(&k.name));
    v
}

/// Hazır kayıt listesi (15 dk önbellekli; ağ yoksa eski önbellek).
pub fn liste() -> Result<Vec<HazirKayit>, String> {
    let ozel = std::env::var(BESLEME_ENV).ok();
    let onbellek = ozel.is_none();
    let url = ozel.unwrap_or_else(|| LISTE_URL.to_string());
    let v: Vec<HazirKayit> = match crate::indir::api_json(&url, DEPO, "saves", onbellek) {
        Ok(v) => v,
        // GitHub API istek sınırı (IP başına saatte 60; Discord 10.12 Creedella "çok istek aldı"): jsDelivr yedeği
        Err(e) if onbellek => jsdelivr_liste().map_err(|_| e)?,
        Err(e) => return Err(e),
    };
    let v = suz(v);
    if v.is_empty() {
        return Err(t!("Hazır kayıt listesi boş geldi.", "The ready-made save list came back empty."));
    }
    Ok(v)
}

/// API'siz liste: jsDelivr'in depo dosya listesi (ad, boyut, SHA-256). Dosyalar da jsDelivr'den iner, liste ile
/// dosya aynı kopyadan gelsin (jsDelivr main dalını gecikmeli önbellekleyebilir).
fn jsdelivr_liste() -> Result<Vec<HazirKayit>, String> {
    #[derive(Deserialize)]
    struct Dosya {
        name: String,
        hash: String,
        size: u64,
    }
    #[derive(Deserialize)]
    struct Paket {
        files: Vec<Dosya>,
    }
    let url = format!("https://data.jsdelivr.com/v1/packages/gh/{DEPO}@main?structure=flat");
    let p: Paket = crate::indir::ajan()
        .get(&url)
        .call()
        .map_err(|e| e.to_string())?
        .into_json()
        .map_err(|e| e.to_string())?;
    Ok(jsdelivr_cevir(p.files.into_iter().map(|d| (d.name, d.hash, d.size)).collect()))
}

fn jsdelivr_cevir(dosyalar: Vec<(String, String, u64)>) -> Vec<HazirKayit> {
    dosyalar
        .into_iter()
        .filter_map(|(ad, hash, size)| {
            let ad = ad.strip_prefix("/saves/")?.to_string();
            if ad.contains('/') {
                return None;
            }
            let hex: String = base64_coz(&hash)?.iter().map(|b| format!("{b:02x}")).collect();
            (hex.len() == 64).then(|| HazirKayit {
                download_url: Some(format!("https://cdn.jsdelivr.net/gh/{DEPO}@main/saves/{ad}")),
                name: ad,
                size,
                sha: hex.clone(),
                tur: "file".into(),
                sha256: Some(hex),
            })
        })
        .collect()
}

fn base64_coz(s: &str) -> Option<Vec<u8>> {
    let deger = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return None,
        } as u32)
    };
    let mut cikti = Vec::new();
    let (mut tampon, mut bit) = (0u32, 0u32);
    for c in s.trim().bytes().filter(|c| *c != b'=') {
        tampon = (tampon << 6) | deger(c)?;
        bit += 6;
        if bit >= 8 {
            bit -= 8;
            cikti.push((tampon >> bit) as u8);
            tampon &= (1 << bit) - 1;
        }
    }
    Some(cikti)
}

/// git'in blob özeti: sha1("blob <boyut>\0" + içerik).
pub fn git_blob_sha1(veri: &[u8]) -> String {
    let mut h = Sha1::new();
    h.update(format!("blob {}\0", veri.len()).as_bytes());
    h.update(veri);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn dogru_mu(yol: &Path, k: &HazirKayit) -> bool {
    match fs::read(yol) {
        Ok(v) => {
            v.len() as u64 == k.size
                && match &k.sha256 {
                    Some(h) => {
                        use sha2::{Digest, Sha256};
                        Sha256::digest(&v).iter().map(|b| format!("{b:02x}")).collect::<String>() == h.to_ascii_lowercase()
                    }
                    None => git_blob_sha1(&v) == k.sha.to_ascii_lowercase(),
                }
        }
        Err(_) => false,
    }
}

/// İndirilenlerin durduğu yer: %LOCALAPPDATA%\Rampa\indirilen\hazir-kayit
pub fn klasor() -> PathBuf {
    crate::indir::indirme_dir().join("hazir-kayit")
}

/// Dosya adı: sha'nın başıyla (aynı adla güncellenen kayıt eskisinin üstüne düşmesin, Windows'a uygun ad).
fn dosya_adi(k: &HazirKayit) -> String {
    let temiz: String = kok_ad(&k.name)
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    format!("{}-{}.zip", temiz.trim_matches('_'), &k.sha[..8])
}

/// İndirme adresi. GitHub `download_url`'yi kodlamadan verir ("…/saves/%20 Story.zip"): "%20" boşluk
/// sanılıp yanlış dosya istenir (404). Klasör kısmı ondan alınır, dosya adı `name`'den baştan kodlanır.
fn adres(k: &HazirKayit) -> Option<String> {
    let url = k.download_url.as_deref()?;
    let (kok, _) = url.rsplit_once('/')?;
    let ad: String = k
        .name
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect();
    Some(format!("{kok}/{ad}"))
}

/// Bu kayıt daha önce inmiş mi (adında özetin başı var; kurulurken yine tam doğrulanır).
pub fn inmis_mi(k: &HazirKayit, dir: &Path) -> bool {
    dir.join(dosya_adi(k)).is_file()
}

/// Kaydı indirir ve doğrular; daha önce inmiş ve özeti tutuyorsa yeniden indirmez.
/// `ilerleme(alinan, toplam)` arada çağrılır.
pub fn indir(k: &HazirKayit, dir: &Path, mut ilerleme: impl FnMut(u64, u64)) -> Result<PathBuf, String> {
    let son = dir.join(dosya_adi(k));
    if dogru_mu(&son, k) {
        ilerleme(k.size, k.size);
        return Ok(son);
    }
    let url = adres(k).ok_or_else(|| t!("Bu kaydın indirme adresi yok.", "This save has no download link."))?;
    fs::create_dir_all(dir).map_err(|e| t!("Klasör açılamadı: {e}", "Could not create the folder: {e}"))?;
    let yanit = crate::indir::baslat(&url)?;
    let mut oku = yanit.into_reader().take(EN_BUYUK + 1);
    let mut veri = Vec::with_capacity(k.size as usize);
    let mut tampon = vec![0u8; 1 << 16];
    loop {
        let n = oku.read(&mut tampon).map_err(|e| t!("Bağlantı koptu: {e}", "Connection dropped: {e}"))?;
        if n == 0 {
            break;
        }
        veri.extend_from_slice(&tampon[..n]);
        ilerleme(veri.len() as u64, k.size);
    }
    if veri.len() as u64 != k.size || git_blob_sha1(&veri) != k.sha.to_ascii_lowercase() {
        return Err(t!("İndirilen kayıt GitHub'daki özetle uyuşmuyor; kullanmadım. Tekrar dene.",
                      "The downloaded save doesn't match GitHub's digest; not using it. Try again."));
    }
    let parca = dir.join(format!("{}.parca", dosya_adi(k)));
    let mut f = fs::File::create(&parca).map_err(|e| t!("Dosya yazılamadı: {e}", "Could not write the file: {e}"))?;
    f.write_all(&veri).map_err(|e| t!("Diske yazılamadı: {e}", "Could not write to disk: {e}"))?;
    drop(f);
    let _ = fs::remove_file(&son);
    fs::rename(&parca, &son).map_err(|e| t!("Dosya taşınamadı: {e}", "Could not move the file: {e}"))?;
    Ok(son)
}

#[cfg(test)]
mod testler {
    use super::*;

    fn k(ad: &str) -> HazirKayit {
        HazirKayit {
            name: ad.into(),
            size: 10,
            sha: "0".repeat(40),
            download_url: Some(format!("https://raw.githubusercontent.com/x/{ad}")),
            sha256: None,
            tur: "file".into(),
        }
    }

    #[test]
    fn jsdelivr_yedegi_cevrilir_ve_dogrulanir() {
        // data.jsdelivr.com'un gerçek biçimi (10.12): ad "/saves/...", hash base64 SHA-256
        let v = jsdelivr_cevir(vec![
            ("/saves/%20 Story.zip".into(), "SRcWfD4VOKYF9RVZe04RH6k0TZDxbUccLr5V5C3kGgo=".into(), 712693),
            ("/README.md".into(), "AAAA".into(), 10),
            ("/saves/alt/x.zip".into(), "SRcWfD4VOKYF9RVZe04RH6k0TZDxbUccLr5V5C3kGgo=".into(), 1),
        ]);
        assert_eq!(v.len(), 1, "yalnız saves/ altındaki dosyalar");
        let k = &v[0];
        assert_eq!(k.sha256.as_deref(), Some("4917167c3e1538a605f515597b4e111fa9344d90f16d471c2ebe55e42de41a0a"));
        assert_eq!(adres(k).unwrap(), "https://cdn.jsdelivr.net/gh/isaac-btw/AmericasLauncher@main/saves/%2520%20Story.zip");
        assert!(!dosya_adi(k).contains(':'));
        // SHA-256 ile doğrulama
        let d = std::env::temp_dir().join(format!("rampa-jsd-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&d);
        let f = d.join("a.zip");
        fs::write(&f, b"merhaba").unwrap();
        let mut h = k.clone();
        h.size = 7;
        h.sha256 = Some("ce36c3ae5e5fe4b22a83e6e1e9b6d1a1b8b6c0e4b7f5d3a3b5c1e0a1b2c3d4e5".into());
        assert!(!dogru_mu(&f, &h));
        use sha2::{Digest, Sha256};
        h.sha256 = Some(Sha256::digest(b"merhaba").iter().map(|b| format!("{b:02x}")).collect());
        assert!(dogru_mu(&f, &h));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn etiketler_ve_sira() {
        let adlar = [
            "%100 Story.zip", "%20 Story.zip", "%50 Story.zip", "%70 Story.zip", "Chapter 1 - Jason House.zip",
            "Chapter 1 - Missions 1-19.zip", "Chapter 2 - Can control both characters.zip", "Chapter 2 - Missions 1-10.zip",
            "Chapter 3 - Missions 1-5.zip", "Chapter 3 - Start.zip", "Modded Starter - Maxed Everything!!!!.zip", "README.md",
        ];
        let v = suz(adlar.iter().map(|a| k(a)).collect());
        let adlar_sirali: Vec<&str> = v.iter().map(|x| x.name.as_str()).collect();
        assert_eq!(adlar_sirali, [
            "%20 Story.zip", "%50 Story.zip", "%70 Story.zip", "%100 Story.zip", "Chapter 1 - Jason House.zip",
            "Chapter 1 - Missions 1-19.zip", "Chapter 2 - Missions 1-10.zip", "Chapter 2 - Can control both characters.zip",
            "Chapter 3 - Start.zip", "Chapter 3 - Missions 1-5.zip", "Modded Starter - Maxed Everything!!!!.zip",
        ]);
        let e: Vec<String> = v.iter().map(|x| x.etiket()).collect();
        // dil testte belirsiz olabilir: iki dilden biri tutmalı
        let tr = ["Hikâye %20", "1. Bölüm · Jason'ın evi", "2. Bölüm · İki karakter açık", "3. Bölüm · Görev 1-5", "Modlu başlangıç · her şey açık"];
        let en = ["Story 20%", "Chapter 1 · Jason's house", "Chapter 2 · Both characters playable", "Chapter 3 · Missions 1-5", "Modded starter · everything maxed"];
        let secilen = [e[0].as_str(), e[4].as_str(), e[7].as_str(), e[9].as_str(), e[10].as_str()];
        assert!(secilen == tr || secilen == en, "{e:?}");
        assert_eq!(etiket("Yeni Kayıt.zip"), "Yeni Kayıt");
    }

    #[test]
    fn adres_dosya_adini_dogru_kodlar() {
        let mut h = k("%20 Story.zip");
        h.download_url = Some("https://raw.githubusercontent.com/isaac-btw/AmericasLauncher/main/saves/%20 Story.zip".into());
        assert_eq!(adres(&h).unwrap(), "https://raw.githubusercontent.com/isaac-btw/AmericasLauncher/main/saves/%2520%20Story.zip");
        h.name = "Modded Starter - Maxed Everything!!!!.zip".into();
        assert!(adres(&h).unwrap().ends_with("/saves/Modded%20Starter%20-%20Maxed%20Everything%21%21%21%21.zip"));
    }

    #[test]
    fn suzgec_guvensiz_ve_buyuk_olani_atar() {
        let mut a = k("a.zip");
        a.download_url = Some("http://kotu/a.zip".into());
        let mut b = k("b.zip");
        b.size = EN_BUYUK + 1;
        let mut c = k("c.zip");
        c.tur = "dir".into();
        let mut d = k("d.zip");
        d.sha = "kisa".into();
        let v = suz(vec![a, b, c, d, k("e.zip")]);
        let adlar: Vec<&str> = v.iter().map(|x| x.name.as_str()).collect();
        assert_eq!(adlar, ["e.zip"]);
    }

    #[test]
    fn git_ozeti_ve_onbellekten_kullanma() {
        // git hash-object ile bilinen değer: "hello\n"
        assert_eq!(git_blob_sha1(b"hello\n"), "ce013625030ba8dba906f756967f9e9ca394464a");
        let dir = std::env::temp_dir().join(format!("rampa-hazir-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let mut h = k("%20 Story.zip");
        h.size = 6;
        h.sha = git_blob_sha1(b"hello\n");
        h.download_url = None; // ağa çıkmaya kalkarsa hata verir
        // doğru dosya zaten varsa indirmeden döner
        fs::write(dir.join(dosya_adi(&h)), b"hello\n").unwrap();
        let mut son = (0, 0);
        assert_eq!(indir(&h, &dir, |a, t| son = (a, t)).unwrap(), dir.join(dosya_adi(&h)));
        assert_eq!(son, (6, 6));
        // bozuksa yeniden indirmeye çalışır (adres yok → hata, bozuk dosya kullanılmaz)
        fs::write(dir.join(dosya_adi(&h)), b"bozuk\n").unwrap();
        assert!(indir(&h, &dir, |_, _| {}).is_err());
        assert!(dosya_adi(&h).starts_with("20_Story-"), "{}", dosya_adi(&h));
        let _ = fs::remove_dir_all(&dir);
    }
}
