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

static DEPO_YOK: std::sync::Mutex<std::collections::BTreeSet<String>> = std::sync::Mutex::new(std::collections::BTreeSet::new());

/// Bu oturumda GitHub'ın 404 verdiği (kaldırılmış) depo mu.
pub fn depo_yok(repo: &str) -> bool {
    DEPO_YOK.lock().is_ok_and(|y| y.contains(&repo.to_ascii_lowercase()))
}

/// API sınırı yokken bile çalışan denetim: depo sayfası (github.com/<repo>) 404 veriyor mu. API 403 verirken
/// silinmiş depo eski önbellekten "var" görünür; indirme 404 alınca buna bakılır.
pub fn depo_web_yok(repo: &str) -> bool {
    let yok = matches!(ajan().get(&format!("https://github.com/{repo}")).call(), Err(ureq::Error::Status(404, _)));
    if yok {
        let _ = fs::remove_file(api_onbellek_yolu(repo, "latest"));
        if let Ok(mut y) = DEPO_YOK.lock() {
            y.insert(repo.to_ascii_lowercase());
        }
    }
    yok
}

/// Sürüm önbelleğini siler (indirilecek dosya artık yoksa liste baştan alınsın).
pub fn surum_onbellek_sil(repo: &str) {
    let _ = fs::remove_file(api_onbellek_yolu(repo, "latest"));
}

pub fn depo_yok_mesaji() -> String {
    t!(
        "Bu modun GitHub deposu ya da sürümü kaldırılmış (yazarı silmiş ya da taşımış olabilir). Şu an indirilemez; yeniden yayınlanınca Rampa kendiliğinden görür (GitHub 404).",
        "This mod's GitHub repository or release has been removed (the author may have deleted or moved it). It can't be downloaded now; Rampa will see it again once it is republished (GitHub 404)."
    )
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
        // 404: depo ya da sürümü kaldırılmış (10.12 Discord: World Smith'in yazarı hesabını sildi, kart eski önbellekten
        // "Son sürüm v2026.12.09" gösterip olmayan zip'i indirmeye çalışıyordu). Eski önbellek kullanılmaz, silinir.
        Err(ureq::Error::Status(404, _)) => {
            // /releases/latest yalnız ön sürümü olan depoda da 404 verir (10.12 VI-Stance: hepsi "-alpha"): listeden
            // taslak olmayan en yenisi alınır; depo gerçekten yoksa liste de 404 döner
            if onbellek.is_some() {
                let liste = ajan()
                    .get(&format!("https://api.github.com/repos/{repo}/releases?per_page=5"))
                    .set("Accept", "application/vnd.github+json")
                    .call()
                    .ok()
                    .and_then(|y| y.into_json::<Vec<Surum>>().ok())
                    .and_then(|v| v.into_iter().find(|s| !s.draft && !s.assets.is_empty()));
                if let Some(s) = liste {
                    if let Some(p) = &onbellek {
                        api_onbellek_yaz(p, &s);
                    }
                    return Ok(s);
                }
            }
            if let Some(p) = &onbellek {
                let _ = fs::remove_file(p);
            }
            if let Ok(mut y) = DEPO_YOK.lock() {
                y.insert(repo.to_ascii_lowercase());
            }
            Err(depo_yok_mesaji())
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
/// GitHub'ın sürüm listesi API'si bazen boş dönüyor (10.12: larpcity/larp için girişli de girişsiz de `[]`; tek tek
/// sürümler, `releases/latest` ve Atom akışı yerinde). O zaman liste API'siz kurulur: Atom akışındaki son etiketler
/// + her etiketin SHA256SUMS.txt'i (indirme adresi, API saat sınırına girmez) + `releases/latest` (tek API çağrısı,
/// GitHub özetleriyle). SHA256SUMS'u olmayan etiket alınmaz: özetsiz dosya indirilmez.
pub fn surumler_yedek(repo: &str) -> Vec<Surum> {
    let mut v: Vec<Surum> = Vec::new();
    if let Ok(s) = son_surum(repo, "RAMPA_YEDEK_YOK") {
        v.push(s);
    }
    let atom = ajan()
        .get(&format!("https://github.com/{repo}/releases.atom"))
        .call()
        .ok()
        .and_then(|y| y.into_string().ok())
        .unwrap_or_default();
    // Atom yalnız son 10 sürüm (larp'ta NVIDIA/AMD/Linux/Arc ayrı sürüm: AMD rc.3 dışarıda kalıyordu). Aynada
    // daha çok etiket görünür; adlar oradan da alınır, özetler yine GitHub'ın SHA256SUMS'undan.
    let mut etiketler = atom_etiketler(&atom, repo);
    if let Some(a) = ayna(repo) {
        for (e, z) in gitea_etiketler(a) {
            if !etiketler.iter().any(|(x, _)| *x == e) {
                etiketler.push((e, z));
            }
        }
    }
    for (etiket, zaman) in etiketler.into_iter().take(24) {
        if v.iter().any(|s| s.tag_name == etiket) {
            continue;
        }
        let url = format!("https://github.com/{repo}/releases/download/{etiket}/SHA256SUMS.txt");
        let Some(metin) = ajan().get(&url).call().ok().and_then(|y| y.into_string().ok()) else { continue };
        let assets = sums_varliklar(&metin, &format!("https://github.com/{repo}/releases/download/{etiket}/"));
        if assets.is_empty() {
            continue;
        }
        v.push(Surum { prerelease: etiket.contains('-'), tag_name: etiket, published_at: zaman, draft: false, assets });
    }
    // GitHub'dan hiçbir şey gelmediyse (depo kapandı, ağ engeli): aynanın kendi SHA256SUMS'larıyla
    if v.is_empty() {
        if let Some(a) = ayna(repo) {
            v = gitea_surumler(a, "ayna-list").unwrap_or_default();
        }
    }
    v
}

/// GitHub deposunun Gitea'daki birebir kopyası (09.12'de üç sürümün SHA256SUMS'u GitHub'dakiyle aynıydı). Yalnız
/// indirme adresi yedeği ve son çare liste olarak: özet önce GitHub'dan alınır.
pub const AYNALAR: &[(&str, &str)] = &[("larpcity/larp", "https://git.gtahub.st/gamingwithhomie69/larpcity")];

fn ayna(repo: &str) -> Option<&'static str> {
    AYNALAR.iter().find(|(r, _)| r.eq_ignore_ascii_case(repo)).map(|(_, a)| *a)
}

/// GitHub indirme adresinin aynadaki karşılığı (aynı etiket, aynı dosya adı).
fn ayna_adresi(url: &str) -> Option<String> {
    let geri = url.strip_prefix("https://github.com/")?;
    let (sahip, kalan) = geri.split_once('/')?;
    let (depo, yol) = kalan.split_once('/')?;
    let a = ayna(&format!("{sahip}/{depo}"))?;
    yol.starts_with("releases/download/").then(|| format!("{a}/{yol}"))
}

/// Gitea (Forgejo) deposunun sürümleri: alan adları GitHub'ınkiyle aynı, yalnız dosya özeti yok. Sürümde
/// SHA256SUMS.txt varsa özetler ondan doldurulur; yoksa dosyalar özetsiz kalır ve `indir` onları indirmez.
/// `kok`: "https://git.gtahub.st/<sahip>/<depo>".
pub fn gitea_surumler(kok: &str, onbellek_ad: &str) -> Result<Vec<Surum>, String> {
    let (sunucu, yol) = kok.split_once("://").and_then(|(s, k)| k.split_once('/').map(|(h, y)| (format!("{s}://{h}"), y.to_string())))
        .ok_or_else(|| t!("Geçersiz depo adresi.", "Invalid repository address."))?;
    let yol_c = api_onbellek_yolu(&yol, onbellek_ad);
    if !TAZE_ISTEK.load(Ordering::Relaxed) {
        if let Some(v) = api_onbellek_oku::<Vec<Surum>>(&yol_c, true).filter(|v| !v.is_empty()) {
            return Ok(v);
        }
    }
    let url = format!("{sunucu}/api/v1/repos/{yol}/releases?limit=20");
    let mut v: Vec<Surum> = match ajan().get(&url).call() {
        Ok(y) => y.into_json().map_err(|e| t!("Sürüm bilgisi okunamadı: {e}", "Couldn't read the release info: {e}"))?,
        Err(e) => {
            return api_onbellek_oku::<Vec<Surum>>(&yol_c, false)
                .ok_or_else(|| t!("Sürüm sayfası açılamadı: {e}", "Couldn't open the releases page: {e}"));
        }
    };
    for s in v.iter_mut() {
        let Some(sums) = s.assets.iter().find(|a| a.name.eq_ignore_ascii_case("SHA256SUMS.txt")).map(|a| a.browser_download_url.clone()) else { continue };
        let Some(metin) = ajan().get(&sums).call().ok().and_then(|y| y.into_string().ok()) else { continue };
        let ozetler = sums_varliklar(&metin, "");
        for a in s.assets.iter_mut() {
            if let Some(o) = ozetler.iter().find(|o| o.name == a.name) {
                a.digest = o.digest.clone();
            }
        }
    }
    api_onbellek_yaz(&yol_c, &v);
    Ok(v)
}

/// Gitea deposundaki son sürümlerin (etiket, yayın zamanı), en yeni önce; tek API çağrısı, dosya okunmaz.
fn gitea_etiketler(kok: &str) -> Vec<(String, Option<String>)> {
    let Some((sunucu, yol)) = kok.split_once("://").and_then(|(s, k)| k.split_once('/').map(|(h, y)| (format!("{s}://{h}"), y.to_string()))) else {
        return Vec::new();
    };
    ajan()
        .get(&format!("{sunucu}/api/v1/repos/{yol}/releases?limit=20"))
        .call()
        .ok()
        .and_then(|y| y.into_json::<Vec<Surum>>().ok())
        .unwrap_or_default()
        .into_iter()
        .filter(|s| !s.draft)
        .map(|s| (s.tag_name, s.published_at))
        .collect()
}

/// Atom akışından (etiket, güncellenme zamanı), akıştaki sırayla (en yeni önce).
fn atom_etiketler(atom: &str, repo: &str) -> Vec<(String, Option<String>)> {
    let on = format!("/{repo}/releases/tag/");
    atom.split("<entry>")
        .skip(1)
        .filter_map(|e| {
            let i = e.find(&on)? + on.len();
            let etiket: String = e[i..].chars().take_while(|c| *c != '"' && *c != '<').collect();
            let zaman = e.split("<updated>").nth(1).and_then(|z| z.split("</updated>").next()).map(str::to_string);
            (!etiket.is_empty() && !etiket.contains('/')).then_some((etiket, zaman))
        })
        .collect()
}

/// GitHub sürüm akışının (releases.atom) en yeni girdisi: (etiket, zaman). API istemez, istek sınırına takılmaz;
/// Son haberler'in mod satırları bununla (15 dk önbellek).
pub fn atom_son(repo: &str) -> Option<(String, Option<String>)> {
    let yol = api_onbellek_yolu(repo, "atom");
    if let Some(v) = api_onbellek_oku::<(String, Option<String>)>(&yol, true) {
        return Some(v);
    }
    let atom = ajan().get(&format!("https://github.com/{repo}/releases.atom")).call().ok()?.into_string().ok()?;
    let v = atom_etiketler(&atom, repo).into_iter().next()?;
    api_onbellek_yaz(&yol, &v);
    Some(v)
}

/// `SHA256SUMS.txt` satırları ("<64 hex>  ad" ya da "<64 hex> *ad") → doğrulanabilir sürüm dosyaları.
fn sums_varliklar(metin: &str, kok_url: &str) -> Vec<Varlik> {
    metin
        .lines()
        .filter_map(|l| {
            let (h, ad) = l.trim().split_once(char::is_whitespace)?;
            let ad = ad.trim().trim_start_matches('*').trim();
            (h.len() == 64 && h.chars().all(|c| c.is_ascii_hexdigit()) && !ad.is_empty() && !ad.contains('/') && !ad.contains('\\'))
                .then(|| Varlik {
                    name: ad.to_string(),
                    size: 0,
                    browser_download_url: format!("{kok_url}{ad}"),
                    digest: Some(format!("sha256:{}", h.to_ascii_lowercase())),
                })
        })
        .collect()
}

/// Atom akışındaki (API'siz) etiketlerden `v`de olmayanları, SHA256SUMS.txt'si olanlarla başa ekler. Döner: eklenen sayısı.
fn atom_yenileri_ekle(repo: &str, v: &mut Vec<Surum>) -> usize {
    let Some(atom) = ajan().get(&format!("https://github.com/{repo}/releases.atom")).call().ok().and_then(|y| y.into_string().ok()) else {
        return 0;
    };
    let mut n = 0;
    for (etiket, zaman) in atom_etiketler(&atom, repo).into_iter().take(5) {
        if v.iter().any(|s| s.tag_name == etiket) {
            continue;
        }
        let kok = format!("https://github.com/{repo}/releases/download/{etiket}/");
        let Some(metin) = ajan().get(&format!("{kok}SHA256SUMS.txt")).call().ok().and_then(|y| y.into_string().ok()) else { continue };
        let assets = sums_varliklar(&metin, &kok);
        if assets.is_empty() {
            continue;
        }
        v.insert(n, Surum { prerelease: etiket.contains('-'), tag_name: etiket, published_at: zaman, draft: false, assets });
        n += 1;
    }
    n
}

pub fn surumler(repo: &str, besleme_env: &str) -> Result<Vec<Surum>, String> {
    let ozel = std::env::var(besleme_env).ok();
    let onbellek = ozel.is_none().then(|| api_onbellek_yolu(repo, "list"));
    if !TAZE_ISTEK.load(Ordering::Relaxed) {
        if let Some(p) = &onbellek {
            // boş liste önbelleği sayılmaz (GitHub'ın boş döndüğü bir anı 15 dk taşımasın)
            if let Some(v) = api_onbellek_oku::<Vec<Surum>>(p, true).filter(|v| !v.is_empty()) {
                return Ok(v);
            }
        }
    }
    let yedek_olur = ozel.is_none();
    let url = ozel.unwrap_or_else(|| format!("https://api.github.com/repos/{repo}/releases?per_page=10"));
    let yanit = ajan()
        .get(&url)
        .set("Accept", "application/vnd.github+json")
        .call();
    match yanit {
        Ok(y) => {
            let v = y.into_json::<Vec<Surum>>().map_err(|e| t!("Sürüm bilgisi okunamadı: {e}", "Couldn't read the release info: {e}"))?;
            let v = if v.is_empty() && yedek_olur { surumler_yedek(repo) } else { v };
            // boş liste önbelleğe yazılmaz: sonraki istek sınırında "eski önbellek" diye boş dönüyordu (10.12 izci)
            if let (Some(p), false) = (&onbellek, v.is_empty()) {
                api_onbellek_yaz(p, &v);
            }
            Ok(v)
        }
        Err(e) => {
            if let Some(p) = &onbellek {
                if let Some(mut v) = api_onbellek_oku::<Vec<Surum>>(p, false).filter(|v| !v.is_empty()) {
                    // API sınırdayken eski önbellek yeni sürümü saklıyordu (10.12: VODKA v0.5.2 çıktı, Yiğit'in IP'si
                    // sınırda, Rampa 0.5.1'de kaldı). Atom akışı + SHA256SUMS API istemez: önbellekte olmayan etiketler eklenir
                    if yedek_olur && atom_yenileri_ekle(repo, &mut v) > 0 {
                        api_onbellek_yaz(p, &v);
                    }
                    return Ok(v);
                }
            }
            // istek sınırı / API kapalı: atom + SHA256SUMS + ayna (API istemez)
            if yedek_olur {
                let v = surumler_yedek(repo);
                if !v.is_empty() {
                    if let Some(p) = &onbellek {
                        api_onbellek_yaz(p, &v);
                    }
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

/// Gitea'daki resmi port deposundan indirme (10.12: Gimzzy 4.5.1'den beri sürümlerine SHA256SUMS koymuyor ve Rampa
/// Gimzzy'yi hiç kuramıyordu). Özet varsa `indir` gibi doğrular. Yoksa yalnız `kok` deposunun kendi sürüm adresinden
/// (HTTPS, ayna yok) indirir ve boyutu sunucunun bildirdiğiyle birebir tutmalı; tutmazsa siler.
pub fn indir_resmi_gitea(v: &Varlik, kok: &str, hedef_dir: &Path, ilerleme: impl FnMut(u64, u64), iptal: impl Fn() -> bool) -> Result<PathBuf, String> {
    if v.digest.is_some() {
        return indir(v, hedef_dir, ilerleme, iptal);
    }
    if !ozetsiz_izinli(&v.browser_download_url, kok) || v.size == 0 {
        return Err(t!("Bu sürüm dosyasının SHA-256 özeti yok; doğrulanamayan dosyayı indirmiyorum.", "This release file has no SHA-256 digest; not downloading a file that can't be verified.").into());
    }
    let yol = indir_ozetle(v, hedef_dir, None, ilerleme, iptal)?;
    let boy = fs::metadata(&yol).map(|m| m.len()).unwrap_or(0);
    if boy != v.size {
        let _ = fs::remove_file(&yol);
        return Err(t!("İndirilen dosya eksik ya da farklı ({} / {} bayt); silindi. Tekrar dene.", "The download is incomplete or different ({} / {} bytes); deleted it. Try again.", boy, v.size).into());
    }
    Ok(yol)
}

/// Özetsiz dosyaya yalnız resmi Gitea deposunun kendi sürüm adresinde izin: `<kok>/releases/download/...`, HTTPS.
pub fn ozetsiz_izinli(url: &str, kok: &str) -> bool {
    kok.starts_with("https://git.gtahub.st/")
        && url.strip_prefix(kok).is_some_and(|k| k.starts_with("/releases/download/") && !k.contains(".."))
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

    // GitHub'dan inmezse aynı dosya aynadan; özet yine GitHub'ınki, değişmiş dosya aşağıda reddedilir
    let yanit = match baslat(&v.browser_download_url) {
        Ok(y) => y,
        Err(e) => match ayna_adresi(&v.browser_download_url) {
            Some(a) => baslat(&a).map_err(|_| e)?,
            None => return Err(e),
        },
    };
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

    #[test]
    fn liste_yedegi_atom_ve_sums_okur() {
        let atom = r#"<feed><entry><id>x</id><updated>2026-12-10T03:00:00Z</updated>
            <link rel="alternate" type="text/html" href="https://github.com/larpcity/larp/releases/tag/v1.3.1-rc.3"/></entry>
            <entry><updated>2026-12-09T20:00:00Z</updated><link href="https://github.com/larpcity/larp/releases/tag/v1.3.0"/></entry></feed>"#;
        let e = atom_etiketler(atom, "larpcity/larp");
        assert_eq!(e[0], ("v1.3.1-rc.3".to_string(), Some("2026-12-10T03:00:00Z".to_string())));
        assert_eq!(e[1].0, "v1.3.0");
        let sums = "E7E207FEC26BB310BDE473882786E10E3E223BA57E42B1031380293F4B8562E0  larp-v1.3.1-rc.3-windows-FULL.zip\n\
                    01b9da7003c82354dee938b3edbec9ad6e1632c2f68120f7875560330609f07c *larp-v1.3.1-rc.3-windows-UPDATE.zip\n\
                    CB992AE9A72B8B2F34D681796BF3FDD59BF88F9EA70CAD04A57653709DAC1081  larp.exe (inside both zips)\n\
                    bozuk satır\n";
        let v = sums_varliklar(sums, "https://github.com/larpcity/larp/releases/download/v1.3.1-rc.3/");
        assert_eq!(v.len(), 3);
        assert_eq!(v[0].name, "larp-v1.3.1-rc.3-windows-FULL.zip");
        assert_eq!(v[0].digest.as_deref(), Some("sha256:e7e207fec26bb310bde473882786e10e3e223ba57e42b1031380293f4b8562e0"));
        assert_eq!(v[1].name, "larp-v1.3.1-rc.3-windows-UPDATE.zip");
        assert!(v[1].browser_download_url.ends_with("/v1.3.1-rc.3/larp-v1.3.1-rc.3-windows-UPDATE.zip"));
    }

    #[test]
    fn ozetsiz_yalniz_resmi_gitea() {
        let k = "https://git.gtahub.st/gimzzy/GimzzyLarp";
        assert!(ozetsiz_izinli("https://git.gtahub.st/gimzzy/GimzzyLarp/releases/download/v4.5.2/GimzzyLarpV4.5.2.zip", k));
        assert!(!ozetsiz_izinli("https://git.gtahub.st/baskasi/GimzzyLarp/releases/download/v4.5.2/x.zip", k));
        assert!(!ozetsiz_izinli("https://git.gtahub.st/gimzzy/GimzzyLarpX/releases/download/v1/x.zip", k));
        assert!(!ozetsiz_izinli("http://git.gtahub.st/gimzzy/GimzzyLarp/releases/download/v1/x.zip", k));
        assert!(!ozetsiz_izinli("https://github.com/larpcity/larp/releases/download/v1/x.zip", "https://github.com/larpcity/larp"));
        assert!(!ozetsiz_izinli("https://git.gtahub.st/gimzzy/GimzzyLarp/archive/main.zip", k));
    }

    #[test]
    fn ayna_adresi_yalniz_bilinen_depo_icin() {
        assert_eq!(
            ayna_adresi("https://github.com/larpcity/larp/releases/download/v1.3.1-rc.3/larp-v1.3.1-rc.3-windows-UPDATE.zip").as_deref(),
            Some("https://git.gtahub.st/gamingwithhomie69/larpcity/releases/download/v1.3.1-rc.3/larp-v1.3.1-rc.3-windows-UPDATE.zip")
        );
        assert_eq!(ayna_adresi("https://github.com/skuza-oss/vodka/releases/download/v1/vodka-win64.zip"), None);
        assert_eq!(ayna_adresi("https://github.com/larpcity/larp/archive/main.zip"), None);
    }

    /// Canlı Gitea: cargo test gitea_canli -- --ignored --nocapture
    #[test]
    #[ignore]
    fn gitea_canli() {
        let v = gitea_surumler("https://git.gtahub.st/gamingwithhomie69/larpcity", "test-ayna").unwrap();
        let s = v.iter().find(|s| s.tag_name == "v1.3.1-rc.3").unwrap();
        let a = s.assets.iter().find(|a| a.name == "larp-v1.3.1-rc.3-windows-UPDATE.zip").unwrap();
        assert_eq!(a.digest.as_deref(), Some("sha256:01b9da7003c82354dee938b3edbec9ad6e1632c2f68120f7875560330609f07c"));
        let g = gitea_surumler("https://git.gtahub.st/gimzzy/GimzzyLarp", "test-gimzzy").unwrap();
        eprintln!("gimzzy: {}", g.iter().map(|s| format!("{} ({} dosya)", s.tag_name, s.assets.len())).collect::<Vec<_>>().join(", "));
    }

    /// Canlı: cargo test liste_yedegi_canli -- --ignored --nocapture
    #[test]
    #[ignore]
    fn liste_yedegi_canli() {
        let v = surumler_yedek("larpcity/larp");
        for s in &v {
            eprintln!("{} pre={} {}", s.tag_name, s.prerelease, s.assets.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(", "));
        }
        let (tag, _) = crate::larp_indir::sec(&v, false, "UPDATE").expect("NVIDIA UPDATE paketi");
        eprintln!("secilen UPDATE: {tag}");
        assert!(crate::larp_indir::sec(&v, false, "FULL").is_some());
    }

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

#[cfg(test)]
mod atom_test {
    #[test]
    #[ignore] // gerçek ağ: cargo test atom_vodka -- --ignored
    fn atom_vodka() {
        let mut v = Vec::new();
        let n = super::atom_yenileri_ekle("skuza-oss/vodka", &mut v);
        assert!(n > 0, "atomdan etiket gelmedi");
        let z = crate::larp_indir::vodka_sec(&v).expect("zip yok");
        println!("{} {:?}", z.0, z.1.digest);
        assert!(z.1.digest.as_deref().is_some_and(|d| d.len() == 71));
    }
}
