//! GitHub sürümleri: son sürümü sor, dosyayı indir (ilerlemeli), SHA-256'yı GitHub'ın verdiği özetle
//! karşılaştır. Özet uyuşmayan ya da özeti olmayan dosya kullanılmaz, silinir.
//! Rampa hiçbir şeyi kendisi barındırmaz: yalnız projenin kendi resmi sürüm sayfasından indirir.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime};

const UA: &str = concat!("Rampa/", env!("CARGO_PKG_VERSION"));
const API_ONBELLEK_SN: u64 = 900;
static TAZE_ISTEK: AtomicBool = AtomicBool::new(false);

/// Kullanıcı elle yenile düğmesine bastığında 15 dk'lık önbelleği bir kereliğine atlayıp
/// GitHub'dan taze sürüm ister (403/429 olursa yine eski önbelleğe düşer).
pub fn taze_yenile_ac(acik: bool) {
    TAZE_ISTEK.store(acik, Ordering::Relaxed);
}

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct Varlik {
    pub name: String,
    pub size: u64,
    pub browser_download_url: String,
    /// "sha256:..." (GitHub 2025'ten beri her sürüm dosyası için verir)
    #[serde(default)]
    pub digest: Option<String>,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
pub struct Surum {
    pub tag_name: String,
    #[serde(default)]
    pub published_at: Option<String>,
    #[serde(default)]
    pub prerelease: bool,
    #[serde(default)]
    pub draft: bool,
    pub assets: Vec<Varlik>,
}

fn api_onbellek_yolu(repo: &str, tur: &str) -> PathBuf {
    let ad = format!("{}_{}.json", repo.replace(['/', '\\', ':'], "_"), tur);
    indirme_dir().join("api-cache").join(ad)
}

fn api_onbellek_oku<T: serde::de::DeserializeOwned>(yol: &Path, taze_sart: bool) -> Option<T> {
    if taze_sart {
        let m = fs::metadata(yol).ok()?.modified().ok()?;
        let yas = SystemTime::now().duration_since(m).ok()?.as_secs();
        if yas > API_ONBELLEK_SN {
            return None;
        }
    }
    let b = fs::read_to_string(yol).ok()?;
    serde_json::from_str(&b).ok()
}

fn api_onbellek_yaz<T: Serialize>(yol: &Path, deger: &T) {
    if let Some(u) = yol.parent() {
        let _ = fs::create_dir_all(u);
    }
    if let Ok(j) = serde_json::to_string(deger) {
        let _ = fs::write(yol, j);
    }
}

pub(crate) fn ajan() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(30))
        .user_agent(UA)
        .build()
}

/// Dosya indirme isteğini başlatır. GitHub'ın dosya sunucusu bazı ağlarda geç cevap veriyor
/// ("timed out reading response"): 60 sn bekler, olmazsa 2 ve 5 sn arayla iki kez daha dener.
/// 404/403 gibi kesin cevaplarda tekrar denemez.
pub(crate) fn baslat(url: &str) -> Result<ureq::Response, String> {
    let ajan = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(60))
        .user_agent(UA)
        .build();
    let mut son = String::new();
    for bekle in [0u64, 2, 5] {
        if bekle > 0 {
            std::thread::sleep(Duration::from_secs(bekle));
        }
        match ajan.get(url).call() {
            Ok(y) => return Ok(y),
            Err(e @ ureq::Error::Status(..)) => {
                son = e.to_string();
                break;
            }
            Err(e) => son = e.to_string(),
        }
    }
    let e = son;
    Err(t!("İndirme başlamadı: {e}", "Download didn't start: {e}").into())
}

/// GitHub API'sinden JSON okur; `onbellek` açıksa 15 dk önbellek, hata olursa eski önbellek (sürüm
/// listelerindeki gibi). `tur` önbellek dosyasının adında kullanılır.
pub(crate) fn api_json<T: serde::de::DeserializeOwned + Serialize>(url: &str, repo: &str, tur: &str, onbellek: bool) -> Result<T, String> {
    let yol = onbellek.then(|| api_onbellek_yolu(repo, tur));
    if !TAZE_ISTEK.load(Ordering::Relaxed) {
        if let Some(p) = &yol {
            if let Some(v) = api_onbellek_oku::<T>(p, true) {
                return Ok(v);
            }
        }
    }
    match ajan().get(url).set("Accept", "application/vnd.github+json").call() {
        Ok(y) => {
            let v = y.into_json::<T>().map_err(|e| t!("Liste okunamadı: {e}", "Couldn't read the list: {e}"))?;
            if let Some(p) = &yol {
                api_onbellek_yaz(p, &v);
            }
            Ok(v)
        }
        Err(e) => {
            if let Some(p) = &yol {
                if let Some(v) = api_onbellek_oku::<T>(p, false) {
                    return Ok(v);
                }
            }
            Err(match e {
                ureq::Error::Status(403, _) | ureq::Error::Status(429, _) => t!("GitHub şu an çok istek aldı, biraz sonra dene.", "GitHub is getting too many requests right now; try again shortly."),
                ureq::Error::Status(k, _) => t!("GitHub {k} döndü.", "GitHub answered {k}."),
                ureq::Error::Transport(t) => t!("İnternete ulaşılamadı ({}).", "Couldn't reach the internet ({}).", t.kind()),
            })
        }
    }
}

/// `RAMPA_<AD>_BESLEME` ile test beslemesi verilebilir (sahte sunucu, gerçek ağ yok).
/// API'siz son sürüm: github.com/<repo>/releases/latest yönlendirmesinden etiketi okur, dosya adreslerini kurar.
/// API saatlik sınırı (IP başına 60; CGNAT'ta çok kullanıcı aynı IP'yi paylaşır) bu sayfada yok. Boyut ve özet gelmez.
pub fn son_surum_web(repo: &str, dosyalar: &[&str]) -> Result<Surum, String> {
    let a = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(20))
        .user_agent(UA)
        .redirects(0)
        .build();
    let url = format!("https://github.com/{repo}/releases/latest");
    let yer = match a.get(&url).call() {
        Ok(y) => y.header("Location").map(str::to_string),
        Err(ureq::Error::Status(_, y)) => y.header("Location").map(str::to_string),
        Err(e) => return Err(t!("Sürüm sayfası açılamadı: {e}", "Couldn't open the releases page: {e}")),
    };
    let etiket = yer
        .as_deref()
        .and_then(|l| l.split("/releases/tag/").nth(1))
        .map(|t| t.trim_end_matches('/').to_string())
        .filter(|t| !t.is_empty() && !t.contains('/'))
        .ok_or(t!("Son sürüm bulunamadı.", "Couldn't find the latest release."))?;
    Ok(Surum {
        assets: dosyalar
            .iter()
            .map(|d| Varlik {
                name: (*d).to_string(),
                size: 0,
                browser_download_url: format!("https://github.com/{repo}/releases/download/{etiket}/{d}"),
                digest: None,
            })
            .collect(),
        tag_name: etiket,
        published_at: None,
        prerelease: false,
        draft: false,
    })
}

pub fn son_surum(repo: &str, besleme_env: &str) -> Result<Surum, String> {
    let ozel = std::env::var(besleme_env).ok();
    let onbellek = ozel.is_none().then(|| api_onbellek_yolu(repo, "latest"));
    if !TAZE_ISTEK.load(Ordering::Relaxed) {
        if let Some(p) = &onbellek {
            if let Some(s) = api_onbellek_oku::<Surum>(p, true) {
                return Ok(s);
            }
        }
    }
    let url = ozel.unwrap_or_else(|| format!("https://api.github.com/repos/{repo}/releases/latest"));
    let yanit = ajan()
        .get(&url)
        .set("Accept", "application/vnd.github+json")
        .call();
    match yanit {
        Ok(y) => {
            let s = y.into_json::<Surum>().map_err(|e| t!("Sürüm bilgisi okunamadı: {e}", "Couldn't read the release info: {e}"))?;
            if let Some(p) = &onbellek {
                api_onbellek_yaz(p, &s);
            }
            Ok(s)
        }
        Err(e) => {
            if let Some(p) = &onbellek {
                if let Some(s) = api_onbellek_oku::<Surum>(p, false) {
                    return Ok(s);
                }
            }
            Err(match e {
                ureq::Error::Status(403, _) | ureq::Error::Status(429, _) => t!("GitHub şu an çok istek aldı, biraz sonra dene.", "GitHub is getting too many requests right now; try again shortly."),
                ureq::Error::Status(k, _) => t!("GitHub {k} döndü.", "GitHub answered {k}."),
                ureq::Error::Transport(t) => t!("İnternete ulaşılamadı ({}).", "Couldn't reach the internet ({}).", t.kind()),
            })
        }
    }
}

/// Son sürümler (en yeni önce). larp NVIDIA ve AMD paketlerini ayrı sürümlerde yayınlıyor; doğru olanı
/// seçmek için liste gerekir.
pub fn surumler(repo: &str, besleme_env: &str) -> Result<Vec<Surum>, String> {
    let ozel = std::env::var(besleme_env).ok();
    let onbellek = ozel.is_none().then(|| api_onbellek_yolu(repo, "list"));
    if !TAZE_ISTEK.load(Ordering::Relaxed) {
        if let Some(p) = &onbellek {
            if let Some(v) = api_onbellek_oku::<Vec<Surum>>(p, true) {
                return Ok(v);
            }
        }
    }
    let url = ozel.unwrap_or_else(|| format!("https://api.github.com/repos/{repo}/releases?per_page=10"));
    let yanit = ajan()
        .get(&url)
        .set("Accept", "application/vnd.github+json")
        .call();
    match yanit {
        Ok(y) => {
            let v = y.into_json::<Vec<Surum>>().map_err(|e| t!("Sürüm bilgisi okunamadı: {e}", "Couldn't read the release info: {e}"))?;
            if let Some(p) = &onbellek {
                api_onbellek_yaz(p, &v);
            }
            Ok(v)
        }
        Err(e) => {
            if let Some(p) = &onbellek {
                if let Some(v) = api_onbellek_oku::<Vec<Surum>>(p, false) {
                    return Ok(v);
                }
            }
            Err(match e {
                ureq::Error::Status(403, _) | ureq::Error::Status(429, _) => t!("GitHub şu an çok istek aldı, biraz sonra dene.", "GitHub is getting too many requests right now; try again shortly."),
                ureq::Error::Status(k, _) => t!("GitHub {k} döndü.", "GitHub answered {k}."),
                ureq::Error::Transport(t) => t!("İnternete ulaşılamadı ({}).", "Couldn't reach the internet ({}).", t.kind()),
            })
        }
    }
}

/// "v1.1.7" / "v1.1.7-amd" / "v1.2.3-amd.2" → temel sayısal sürüm.
pub fn surum_sayi(etiket: &str) -> Vec<u32> {
    etiket
        .trim_start_matches(['v', 'V'])
        .split(['-', '+', ' '])
        .next()
        .unwrap_or("")
        .split('.')
        .map(|p| p.parse().unwrap_or(0))
        .collect()
}

/// Tam sürüm önceliği: (temel sayı, kararlı mı [1=kararlı, 0=ön-sürüm], ön-sürüm sayıları, test değil mi, test no).
/// Örnek sıra: v1.2.3 > v1.2.3-amd.2 > v1.2.3-amd.1 > v1.2.3-amd > v1.2.2.
/// Test derlemesi kendi sürümünden önce gelir: v1.3.1-rc.3 > v1.3.1-rc.3-test2 > v1.3.1-rc.3-test1 > v1.3.1-rc.2.
pub fn surum_oncelik(etiket: &str) -> (Vec<u32>, u8, Vec<u32>, u8, u32) {
    let temel = surum_sayi(etiket);
    match etiket.trim().split_once('-') {
        None => (temel, 1, Vec::new(), 1, 0),
        Some((_, ek)) => {
            let mut sayilar = Vec::new();
            let mut test = None;
            for p in ek.split(['.', '-', '_', '+']) {
                if let Some(n) = p.to_ascii_lowercase().strip_prefix("test") {
                    test = Some(n.parse::<u32>().unwrap_or(0));
                    break;
                }
                if let Ok(n) = p.parse::<u32>() {
                    sayilar.push(n);
                }
            }
            (temel, 0, sayilar, u8::from(test.is_none()), test.unwrap_or(0))
        }
    }
}

pub fn yeni_mi(aday: &str, mevcut: &str) -> bool {
    surum_oncelik(aday) > surum_oncelik(mevcut)
}

pub fn sha256_dosya(yol: &Path) -> std::io::Result<String> {
    let mut f = File::open(yol)?;
    let mut h = Sha256::new();
    let mut tampon = vec![0u8; 1 << 16];
    loop {
        let n = f.read(&mut tampon)?;
        if n == 0 {
            break;
        }
        h.update(&tampon[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Dosyayı `hedef_dir`'e indirir. `ilerleme(alinan, toplam)` arada çağrılır. `iptal()` true dönerse durur.
/// İndirme `.parca` adıyla yapılır, özet tutunca asıl adına taşınır.
pub fn indir(
    v: &Varlik,
    hedef_dir: &Path,
    ilerleme: impl FnMut(u64, u64),
    iptal: impl Fn() -> bool,
) -> Result<PathBuf, String> {
    let beklenen = v
        .digest
        .as_deref()
        .and_then(|d| d.strip_prefix("sha256:"))
        .map(str::to_ascii_lowercase)
        .ok_or(t!("Bu sürüm dosyasının SHA-256 özeti yok; doğrulanamayan dosyayı indirmiyorum.", "This release file has no SHA-256 digest; not downloading a file that can't be verified."))?;
    indir_ozetle(v, hedef_dir, Some(beklenen), ilerleme, iptal)
}

/// Özeti olmayan dosya: yalnız sonradan Ed25519 imzasıyla doğrulanan Rampa güncellemesi için
/// (API sınıra takılınca sürüm sayfasından okunan sürümde GitHub özeti gelmez).
pub(crate) fn indir_imza_dogrulanacak(v: &Varlik, hedef_dir: &Path, ilerleme: impl FnMut(u64, u64), iptal: impl Fn() -> bool) -> Result<PathBuf, String> {
    let beklenen = v.digest.as_deref().and_then(|d| d.strip_prefix("sha256:")).map(str::to_ascii_lowercase);
    indir_ozetle(v, hedef_dir, beklenen, ilerleme, iptal)
}

fn indir_ozetle(
    v: &Varlik,
    hedef_dir: &Path,
    beklenen: Option<String>,
    mut ilerleme: impl FnMut(u64, u64),
    iptal: impl Fn() -> bool,
) -> Result<PathBuf, String> {
    fs::create_dir_all(hedef_dir).map_err(|e| t!("Klasör açılamadı: {e}", "Could not create the folder: {e}"))?;
    let son = hedef_dir.join(&v.name);
    let parca = hedef_dir.join(format!("{}.parca", v.name));

    let yanit = baslat(&v.browser_download_url)?;
    let toplam = yanit.header("Content-Length").and_then(|s| s.parse().ok()).unwrap_or(v.size);
    let mut oku = yanit.into_reader();
    let mut yaz = File::create(&parca).map_err(|e| t!("Dosya yazılamadı: {e}", "Could not write the file: {e}"))?;
    let mut h = Sha256::new();
    let mut tampon = vec![0u8; 1 << 16];
    let mut alinan = 0u64;
    loop {
        if iptal() {
            drop(yaz);
            let _ = fs::remove_file(&parca);
            return Err(t!("İptal edildi.", "Cancelled.").into());
        }
        let n = oku.read(&mut tampon).map_err(|e| t!("Bağlantı koptu: {e}", "Connection dropped: {e}"))?;
        if n == 0 {
            break;
        }
        yaz.write_all(&tampon[..n]).map_err(|e| t!("Diske yazılamadı: {e}", "Could not write to disk: {e}"))?;
        h.update(&tampon[..n]);
        alinan += n as u64;
        ilerleme(alinan, toplam);
    }
    drop(yaz);
    let ozet: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if beklenen.is_some_and(|b| b != ozet) {
        let _ = fs::remove_file(&parca);
        return Err(t!("İndirilen dosya GitHub'daki özetle uyuşmuyor; silindi. Tekrar dene.", "The download doesn't match GitHub's digest; deleted it. Try again.").into());
    }
    let _ = fs::remove_file(&son);
    fs::rename(&parca, &son).map_err(|e| t!("Dosya taşınamadı: {e}", "Could not move the file: {e}"))?;
    Ok(son)
}

/// Rampa'nın indirme klasörü: %LOCALAPPDATA%\Rampa\indirilen
pub fn indirme_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("Rampa")
        .join("indirilen")
}

#[cfg(test)]
mod test {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::net::TcpListener;

    /// Tek istek cevaplayan yerel sunucu (gerçek ağ yok).
    fn sunucu(govde: Vec<u8>) -> String {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let adres = l.local_addr().unwrap();
        std::thread::spawn(move || {
            if let Ok((mut s, _)) = l.accept() {
                let mut r = BufReader::new(s.try_clone().unwrap());
                let mut satir = String::new();
                while r.read_line(&mut satir).unwrap_or(0) > 2 {
                    satir.clear();
                }
                let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", govde.len());
                let _ = s.write_all(&govde);
            }
        });
        format!("http://{adres}/dosya.zip")
    }

    fn ozet(b: &[u8]) -> String {
        Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
    }

    #[test]
    fn surum_karsilastirma() {
        assert!(yeni_mi("v1.1.7", "v1.1.6"));
        assert!(yeni_mi("v1.10.0", "v1.9.9"));
        assert!(!yeni_mi("v1.1.7-amd", "v1.1.7"));
        assert!(!yeni_mi("v0.1.0", "0.1.0"));
        assert!(yeni_mi("v1.2.3-amd.2", "v1.2.3-amd.1"));
        assert!(yeni_mi("v1.2.3-amd.1", "v1.2.3-amd"));
        assert!(yeni_mi("v1.2.3", "v1.2.3-amd.2"));
        assert!(!yeni_mi("v1.2.3-amd.1", "v1.2.3-amd.2"));
        assert!(yeni_mi("v1.3.1-rc.3-test1", "v1.3.1-rc.2"));
        assert!(yeni_mi("v1.3.1-rc.3", "v1.3.1-rc.3-test1"));
        assert!(yeni_mi("v1.3.1-rc.3-test2", "v1.3.1-rc.3-test1"));
        assert!(!yeni_mi("v1.3.1-rc.3-test1", "v1.3.1-rc.3-test1"));
        assert!(yeni_mi("v1.3.1", "v1.3.1-rc.3-test1"));
    }

    #[test]
    fn dogru_ozet_indirilir_yanlis_silinir() {
        let dir = std::env::temp_dir().join(format!("rampa-indir-{}", std::process::id()));
        let veri: Vec<u8> = (0..300_000u32).map(|i| (i % 251) as u8).collect();

        let v = Varlik { name: "a.zip".into(), size: veri.len() as u64, browser_download_url: sunucu(veri.clone()),
                         digest: Some(format!("sha256:{}", ozet(&veri))) };
        let mut son = (0, 0);
        let yol = indir(&v, &dir, |a, t| son = (a, t), || false).unwrap();
        assert_eq!(fs::read(&yol).unwrap(), veri);
        assert_eq!(son, (veri.len() as u64, veri.len() as u64));

        let v = Varlik { name: "b.zip".into(), size: veri.len() as u64, browser_download_url: sunucu(veri.clone()),
                         digest: Some(format!("sha256:{}", "0".repeat(64))) };
        assert!(indir(&v, &dir, |_, _| {}, || false).is_err());
        assert!(!dir.join("b.zip").exists() && !dir.join("b.zip.parca").exists());

        let v = Varlik { name: "c.zip".into(), size: 1, browser_download_url: "http://127.0.0.1:9/x".into(), digest: None };
        assert!(indir(&v, &dir, |_, _| {}, || false).is_err(), "özetsiz dosya indirilmez");
        let _ = fs::remove_dir_all(&dir);
    }
}
