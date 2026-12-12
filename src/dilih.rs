//! larp-dilih (`RicerBoy/DropItLikeItsHot`) desteği: dilih'in kendi başlatıcısının (1.4+: `dilih-stable.exe`,
//! eskiden `larp-launcher.exe`) Play'de yaptığının aynısı. Kaynak: paketteki launcher (.NET) ilspycmd ile okundu (`MainForm.Play`,
//! `MainForm.Precompile`, `Prepare`, `Settings.Environment_`, `Settings.Options`), `bin\larp.exe`'nin
//! `precompile` alt komutu ve `%LOCALAPPDATA%\larp-launcher\logs\precompile.log`.
//!
//! - Shader ön derlemesi: Play önce `larp.exe precompile --progress [--if-needed] "<oyun>\shaders.rpf"
//!   "<oyun exe>" "<oyun>\XboxBvhBuilder.dll" "<oyun>\amd_fidelityfx_upscaler_xbox.dll"` çalıştırır (yalnız var
//!   olan dosyalar), oyunun LARP_* ortamıyla, paket kökünde, penceresiz. stdout'a
//!   `progress <yapılan>/<toplam> <aşama> <kalan sn>` satırları yazar (aşama: list / shaders / pipelines).
//!   Bitince (çıkış kodu ne olursa olsun) oyun açılır; iptal = süreci öldürmek, sonra oyun açılır; bir sonraki
//!   Play kaldığı yerden sürer (larp'ın kendi önbelleği, `precompiled.txt`).
//!   `--if-needed`: settings.ini `prepare_shaders = auto` (F10 ve dilih başlatıcısıyla ortak), `on` = tam kontrol.
//! - Ortam: dilih başlatıcısının `launcher.ini`'sinden (1.4+: `%LOCALAPPDATA%\dilih-stable\launcher`,
//!   eskiden `%LOCALAPPDATA%\larp-launcher`, `LARP_LAUNCHER_DIR`) aynı tablo ile (vignette, FG arka ucu,
//!   MFG Unlocker, keskinleştirme, …). Başlatıcı hiç açılmadıysa onun varsayılanları: oyuncu Rampa'dan da
//!   dilih'in kendi Play'iyle aynı oyunu alır.

use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

use crate::larp::Paket;

/// dilih 1.4+ launcher klasörü: `%LOCALAPPDATA%\dilih-stable\launcher` (Store.Home).
pub fn yeni_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|a| PathBuf::from(a).join("dilih-stable").join("launcher"))
}

/// dilih başlatıcısının ayar klasörü: `LARP_LAUNCHER_DIR`, varsa 1.4'ün yeni yolu,
/// yoksa eski `%LOCALAPPDATA%\larp-launcher` (Store.Dir).
pub fn baslatici_dir() -> Option<PathBuf> {
    #[cfg(test)]
    {
        return TEST_DIR.with(|d| d.borrow().clone());
    }
    #[allow(unreachable_code)]
    if let Some(d) = std::env::var_os("LARP_LAUNCHER_DIR") {
        return Some(PathBuf::from(d));
    }
    let yeni = yeni_dir();
    // 1.4 launcher'ı eski launcher.ini'yi ilk açılışta yeni klasöre kopyalar; ikisi de varsa yenisini oku.
    if let Some(y) = &yeni {
        if y.join("launcher.ini").is_file() {
            return Some(y.clone());
        }
    }
    let eski = std::env::var_os("LOCALAPPDATA").map(|a| PathBuf::from(a).join("larp-launcher"));
    if eski.as_ref().is_some_and(|e| e.join("launcher.ini").is_file()) {
        return eski;
    }
    if let Some(y) = yeni.filter(|y| y.is_dir()) {
        return Some(y);
    }
    eski
}

#[cfg(test)]
thread_local! {
    pub static TEST_DIR: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

/// launcher.ini değerindeki kaçışlar (Store.Unescape): `\\` → `\`, `\n` → satır sonu.
fn kacissiz(v: &str) -> String {
    let mut o = String::with_capacity(v.len());
    let mut c = v.chars();
    while let Some(x) = c.next() {
        if x == '\\' {
            match c.next() {
                Some('n') => o.push('\n'),
                Some(y) => o.push(y),
                None => o.push('\\'),
            }
        } else {
            o.push(x);
        }
    }
    o
}

/// launcher.ini: `anahtar=değer` satırları (bölüm yok, boşluk kırpılmaz: dilih de kırpmaz).
pub fn ini_metinden(m: &str) -> HashMap<String, String> {
    let mut h = HashMap::new();
    for l in m.trim_start_matches('\u{feff}').lines() {
        if let Some(i) = l.find('=').filter(|i| *i > 0) {
            h.insert(l[..i].to_string(), kacissiz(&l[i + 1..]));
        }
    }
    h
}

/// Kullanıcının dilih başlatıcısı ayarları (dosya yoksa boş: her satır dilih'in varsayılanı).
pub fn baslatici_ayar() -> HashMap<String, String> {
    baslatici_dir()
        .and_then(|d| fs::read_to_string(d.join("launcher.ini")).ok())
        .map(|m| ini_metinden(&m))
        .unwrap_or_default()
}

/// dilih başlatıcısındaki bir klasör ayarı (`cache_dir`, `data_dir`, `streamline_dir`): yalnız klasör varsa (Settings.Folder).
pub fn klasor(ini: &HashMap<String, String>, anahtar: &str) -> Option<PathBuf> {
    ini.get(anahtar).filter(|v| !v.is_empty()).map(PathBuf::from).filter(|p| p.is_dir())
}

/// Bir başlatıcı satırı: anahtar, varsayılan, geçerli değerler, ortam değişkeni, her değerin karşılığı
/// (`None`: değişken verilmez; `karsilik` boşsa değerin kendisi verilir).
struct Satir {
    anahtar: &'static str,
    varsayilan: &'static str,
    degerler: &'static [&'static str],
    env: &'static str,
    karsilik: &'static [Option<&'static str>],
}

/// `Settings.Options()`'taki Env'li satırlar (dilih 1.2.4.2). "Screen gradient" dilih'te kilitli (Disabled), "RT position
/// fetch" yalnız geliştirici modunda: ikisi de verilmez. Yeni sürümde bilinmeyen değer → varsayılan (dilih'in `Opt.Of`'u gibi).
const SATIRLAR: &[Satir] = &[
    Satir { anahtar: "hdr", varsayilan: "off", degerler: &["off", "on"], env: "LARP_HDR", karsilik: &[None, Some("1")] },
    Satir { anahtar: "rr_model", varsayilan: "default", degerler: &["default", "d", "e", "f"], env: "LARP_DLSS_RR_PRESET", karsilik: &[None, Some("d"), Some("e"), Some("f")] },
    Satir { anahtar: "vignette", varsayilan: "off", degerler: &["off", "on"], env: "LARP_NO_VIGNETTE", karsilik: &[Some("1"), None] },
    Satir { anahtar: "overlay", varsayilan: "on", degerler: &["off", "on"], env: "LARP_NO_SCREEN_OVERLAY", karsilik: &[Some("1"), None] },
    Satir { anahtar: "flare", varsayilan: "on", degerler: &["off", "on"], env: "LARP_NO_LENS_FLARE", karsilik: &[Some("1"), None] },
    Satir { anahtar: "dof", varsayilan: "on", degerler: &["off", "on"], env: "LARP_NO_DOF", karsilik: &[Some("1"), None] },
    Satir { anahtar: "lumasharpen", varsayilan: "0", degerler: &["0", "0.2", "0.4", "0.65", "0.8", "1.0"], env: "LARP_LUMASHARPEN", karsilik: &[] },
    Satir { anahtar: "vibrance", varsayilan: "0", degerler: &["-0.3", "-0.15", "0", "0.15", "0.3", "0.5"], env: "LARP_VIBRANCE", karsilik: &[] },
    Satir { anahtar: "movies", varsayilan: "play", degerler: &["play", "1", "all"], env: "LARP_SKIP_BINK", karsilik: &[None, Some("1"), Some("all")] },
    Satir { anahtar: "prompts", varsayilan: "auto", degerler: &["auto", "xbox", "playstation", "keys"], env: "LARP_PROMPTS", karsilik: &[None, Some("xbox"), Some("playstation"), Some("keys")] },
    Satir { anahtar: "native_input", varsayilan: "pad", degerler: &["pad", "native"], env: "LARP_NATIVE_INPUT", karsilik: &[None, Some("1")] },
    Satir { anahtar: "mouse_mode", varsayilan: "direct", degerler: &["direct", "stick"], env: "LARP_MOUSE_MODE", karsilik: &[None, Some("stick")] },
    Satir { anahtar: "mouse_invert", varsayilan: "off", degerler: &["off", "on"], env: "LARP_MOUSE_INVERT_Y", karsilik: &[None, Some("1")] },
    Satir { anahtar: "melee_on_mouse1", varsayilan: "separate", degerler: &["with_shoot", "separate"], env: "LARP_MELEE_ON_MOUSE1", karsilik: &[Some("with_shoot"), None] },
    Satir { anahtar: "vehicle_auto_center", varsayilan: "auto", degerler: &["auto", "off", "on"], env: "LARP_VEHICLE_AUTO_CENTER", karsilik: &[None, Some("off"), Some("on")] },
    Satir { anahtar: "fg_backend", varsayilan: "native", degerler: &["native", "streamline"], env: "LARP_FG_BACKEND", karsilik: &[None, Some("streamline")] },
    Satir { anahtar: "mfg_unlocker", varsayilan: "off", degerler: &["off", "on"], env: "LARP_MFG_UNLOCKER", karsilik: &[Some("0"), Some("1")] },
    Satir { anahtar: "sharpen_mode", varsayilan: "nis", degerler: &["nis", "cas"], env: "LARP_SHARPEN_MODE", karsilik: &[] },
    Satir { anahtar: "log", varsayilan: "info", degerler: &["info", "warn"], env: "LARP_LOG", karsilik: &[None, Some("warn")] },
];

/// dilih başlatıcısının oyuna verdiği LARP_* değişkenleri (`Settings.Environment_`), klasörler hariç
/// (LARP_CACHE_DIR / DATA_DIR / DLSS_PATH / FSR_PATH / LOG_DIR / VERSION'ı `baslat::larp_ortam` koyar).
pub fn baslatici_ortami(ini: &HashMap<String, String>) -> Vec<(String, String)> {
    let mut v = Vec::new();
    for s in SATIRLAR {
        let deger = ini.get(s.anahtar).map(String::as_str).filter(|d| s.degerler.contains(d)).unwrap_or(s.varsayilan);
        let karsi = if s.karsilik.is_empty() {
            Some(deger)
        } else {
            s.degerler.iter().position(|d| *d == deger).and_then(|i| s.karsilik.get(i).copied().flatten())
        };
        if let Some(k) = karsi {
            v.push((s.env.to_string(), k.to_string()));
        }
    }
    if let Some(d) = klasor(ini, "streamline_dir") {
        v.push(("LARP_STREAMLINE_DIR".into(), d.display().to_string()));
    }
    if let Some(b) = ini.get("bindings").filter(|b| !b.is_empty() && Path::new(b.as_str()).is_file()) {
        v.push(("LARP_MNK_BINDINGS".into(), b.clone()));
    }
    let sahip = sahip_kimlikleri(ini.get("owned_addons").map(String::as_str).unwrap_or(""));
    if !sahip.is_empty() {
        v.push(("LARP_OWNED".into(), sahip));
    }
    for (k, d) in ek_satirlar(ini.get("extra").map(String::as_str).unwrap_or("")) {
        v.retain(|(a, _)| *a != k);
        v.push((k, d));
    }
    v
}

/// `Settings.OwnedIds`: 12 haneli büyük harf/rakam mağaza kimlikleri, virgülle.
fn sahip_kimlikleri(m: &str) -> String {
    let mut v: Vec<String> = Vec::new();
    for t in m.split(|c: char| matches!(c, ',' | ';' | ' ' | '\t' | '\r' | '\n')).filter(|t| !t.is_empty()) {
        let u = t.to_ascii_uppercase();
        if u.len() == 12 && u.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()) && !v.contains(&u) {
            v.push(u);
        }
    }
    v.join(",")
}

/// `Settings.ExtraItems`: "AD=değer" satırları (LARP_ öneki yoksa eklenir). Bir satırda boşlukla ayrılmış
/// birkaç AD=değer de olabilir.
fn ek_satirlar(m: &str) -> Vec<(String, String)> {
    let mut parca: Vec<String> = Vec::new();
    for l in m.split('\n') {
        let t = l.trim();
        if t.is_empty() || t.starts_with('#') || t.find('=').map_or(true, |i| i == 0) {
            continue;
        }
        let sozcuk: Vec<&str> = t.split([' ', '\t']).filter(|s| !s.is_empty()).collect();
        if sozcuk.len() > 1 && sozcuk.iter().all(|s| s.find('=').is_some_and(|i| i > 0)) {
            parca.extend(sozcuk.iter().map(|s| s.to_string()));
        } else {
            parca.push(t.to_string());
        }
    }
    parca
        .into_iter()
        .filter_map(|p| {
            let i = p.find('=')?;
            let mut k = p[..i].trim().to_ascii_uppercase();
            if !k.starts_with("LARP_") {
                k = format!("LARP_{k}");
            }
            Some((k, p[i + 1..].trim().to_string()))
        })
        .collect()
}

/// CHANGELOG.md'nin ilk "## 1.2.4.2 (…)" başlığı → "v1.2.4.2" (dilih her sürümde en üste yazar; README'deki
/// "larp-dilih 1.2.2" eski kalıyor, BUILD.txt'te sürüm yok, yalnız commit).
pub fn changelog_surum(m: &str) -> Option<String> {
    let l = m.lines().find(|l| l.trim_start().starts_with("## "))?;
    let s = l.trim_start().trim_start_matches('#').split_whitespace().next()?.trim_start_matches(['v', 'V']);
    (s.contains('.') && s.chars().all(|c| c.is_ascii_digit() || c == '.')).then(|| format!("v{s}"))
}

/// `LARP_VERSION`: dilih başlatıcısı kendi sürümünün ilk üç parçasını verir (F10 → About'ta görünür).
pub fn larp_version(surum: &str) -> Option<String> {
    let s = surum.rsplit(' ').next()?.trim_start_matches(['v', 'V']);
    let mut p: Vec<&str> = s.split('.').take(3).collect();
    if p.is_empty() || p.iter().any(|x| x.is_empty() || !x.chars().all(|c| c.is_ascii_digit())) {
        return None;
    }
    // dilih 1.4: launcher sürümü "1.4", AssemblyVersion.ToString(3) gibi "1.4.0" verilir.
    while p.len() < 3 {
        p.push("0");
    }
    Some(p.join("."))
}

/// `nvprofile` çıktısındaki heap boyutu: "the shader heap setting is set setting=0x001abc0f value=0x40000000" → 1024
/// (renk kodları atlanır).
pub fn heap_mb(cikti: &str) -> Option<u64> {
    let mut temiz = String::with_capacity(cikti.len());
    let mut c = cikti.chars();
    while let Some(x) = c.next() {
        if x == '\x1b' {
            for y in c.by_ref() {
                if y.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            temiz.push(x);
        }
    }
    let l = temiz.lines().find(|l| l.contains("shader heap setting") && l.contains("value=0x"))?;
    let i = l.find("value=0x")? + "value=0x".len();
    let hex: String = l[i..].chars().take_while(|c| c.is_ascii_hexdigit()).collect();
    let b = u64::from_str_radix(&hex, 16).ok()?;
    (b >= 1 << 20).then(|| b >> 20)
}

// ---------------------------------------------------------------- shader ön derlemesi

/// Bu larp.exe'de `precompile` alt komutu (ilerleme satırlarıyla) var mı. dilih 1.2.4'ten beri var.
pub fn on_derleme_var(larp_exe: &Path) -> bool {
    // ilki --progress'in yardım metni, ikincisi precompile.rs'in println'i (dilih kaynağı apps/larp/src/precompile.rs):
    // ikisi de yalnız dilih'in larp.exe'sinde var, resmi larp ve Gimzzy'de yok
    const IZLER: [&[u8]; 2] = [b"`progress <done>/<total> <phase> <seconds left>`", b"precompile: up to date (nothing changed"];
    fs::read(larp_exe).is_ok_and(|b| IZLER.iter().any(|iz| b.windows(iz.len()).any(|w| w == *iz)))
}

/// settings.ini `prepare_shaders` (dilih başlatıcısının "Prepare shaders" satırı ve F10 → Display aynı değeri yazar):
/// `on` → her Oyna'da tam kontrol (`--if-needed` yok); `auto`/yok → `--if-needed` (bir şey değiştiyse derler, değilse
/// ~3 sn'de döner). `off` (dilih'te "Skip") Rampa'da ön derlemeyi atlatmaz (Yiğit kuralı): `auto` gibi davranır.
pub fn tam_kontrol(settings_ini: &Path) -> bool {
    crate::grafik::deger(settings_ini, "prepare_shaders").eq_ignore_ascii_case("on")
}

/// `MainForm.Precompile`'ın argümanları: oyun klasöründe var olan çeviri dosyaları, bu sırayla.
pub fn on_derleme_args(oyun_exe: &Path, tam: bool) -> Vec<String> {
    let mut v = vec!["precompile".to_string(), "--progress".into()];
    if !tam {
        v.push("--if-needed".into());
    }
    let Some(dir) = oyun_exe.parent() else { return v };
    let exe_ad = oyun_exe.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    for ad in ["shaders.rpf", exe_ad.as_str(), "XboxBvhBuilder.dll", "amd_fidelityfx_upscaler_xbox.dll"] {
        let y = dir.join(ad);
        if !ad.is_empty() && y.is_file() {
            v.push(y.display().to_string());
        }
    }
    v
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ilerleme {
    pub yapilan: u64,
    pub toplam: u64,
    /// "list" (neyin değiştiği), "shaders" (çeviri), "pipelines"
    pub asama: String,
    pub kalan_sn: u64,
}

/// `progress 81641/83799 pipelines 34` (Prepare.Progress ile aynı kural: tam 4 parça).
pub fn ilerleme_ayristir(satir: &str) -> Option<Ilerleme> {
    // VODKA prepare-shaders: `PROGRESS 812/4096` (yalnız shader çevirisi sayılır)
    if let Some(k) = satir.trim().strip_prefix("PROGRESS ") {
        let (y, t) = k.trim().split_once('/')?;
        // VODKA kalan süre vermez: BILINMIYOR, Rampa hızdan kendisi hesaplar (`kalan_tahmin`)
        return Some(Ilerleme { yapilan: y.parse().ok()?, toplam: t.parse().ok()?, asama: "shaders".into(), kalan_sn: BILINMIYOR });
    }
    let p: Vec<&str> = satir.trim().split(' ').collect();
    if p.len() != 4 || p[0] != "progress" {
        return None;
    }
    let (y, t) = p[1].split_once('/')?;
    Some(Ilerleme { yapilan: y.parse().ok()?, toplam: t.parse().ok()?, asama: p[2].to_string(), kalan_sn: p[3].parse().ok()? })
}

/// Aşamanın sade adı (Prepare.Phase).
pub fn asama_adi(asama: &str) -> String {
    match asama {
        "shaders" => t!("Oyunun shader'ları çevriliyor", "Translating the game's shaders"),
        "pipelines" => t!("Pipeline'lar hazırlanıyor", "Making pipelines"),
        _ => t!("Neyin değiştiğine bakılıyor", "Checking what changed"),
    }
}

/// Kalan süre (Prepare.Count): ilk ölçümde "süre hesaplanıyor", <1 dk, ~N dk, ~N sa.
/// Kalan süre bilinmiyor (VODKA `PROGRESS a/b` yalnız sayı verir).
pub const BILINMIYOR: u64 = u64::MAX;

/// VODKA: kalan süre ilk çevrilen shader'dan bu yana geçen hızdan. `ilk` = (ilk ilerlemenin anı, o andaki sayı);
/// 20 sn dolmadan ya da sayı kıpırdamadıysa tahmin yok.
pub fn kalan_tahmin(yapilan: u64, toplam: u64, ilk: (std::time::Instant, u64)) -> u64 {
    let gecen = ilk.0.elapsed().as_secs_f64();
    let yeni = yapilan.saturating_sub(ilk.1);
    if gecen < 20.0 || yeni == 0 {
        return BILINMIYOR;
    }
    (toplam.saturating_sub(yapilan) as f64 / (yeni as f64 / gecen)) as u64
}

pub fn kalan_metni(i: &Ilerleme) -> String {
    if i.toplam > 0 && i.yapilan >= i.toplam && i.asama == "shaders" {
        // sayaç başlananları sayar: en ağır son shader'lar burada bitiyor. Boş önbellekte (ilk kurulum) birkaç dakika
        // sürer (09.12 Yiğit'in makinesi: ~2 dk), takılma sanılmasın
        t!("en ağır son shader'lar çevriliyor: ilk seferde birkaç dakika sürebilir, sonra pipeline'lar",
           "translating the heaviest last shaders: can take a few minutes the first time, pipelines next")
    } else if i.toplam > 0 && i.yapilan >= i.toplam {
        t!("bitiyor", "finishing")
    } else if i.yapilan == 0 {
        // VODKA oyun dosyasını tarar, sayaç ilk 1-2 dakika 0'da kalır (11.12 Yiğit: "hiçbir ilerleme olmuyor gibi")
        t!("başlıyor: ilk bir iki dakika sayı sıfırda durur, normal", "starting: the count stays at zero for the first minute or two, that's normal")
    } else if i.kalan_sn == BILINMIYOR {
        t!("kalan süre hesaplanıyor", "working out the time left")
    } else if i.kalan_sn < 60 {
        t!("bir dakikadan az kaldı", "under a minute left")
    } else if i.kalan_sn < 5400 {
        t!("~{} dk kaldı", "about {} min left", (i.kalan_sn + 30) / 60)
    } else {
        t!("~{} sa kaldı", "about {} h left", (i.kalan_sn + 1800) / 3600)
    }
}

/// Süren ön derleme: iptal edilebilir.
#[derive(Clone)]
pub struct OnDerleme {
    cocuk: Arc<Mutex<Option<Child>>>,
    iptal: Arc<AtomicBool>,
    takildi: Arc<AtomicBool>,
    /// son birkaç pipeline'da durduruldu: hazırlık bitmiş sayılır
    kuyruk: Arc<AtomicBool>,
}

/// larp.exe precompile ~0,5 sn'de bir `progress` satırı basar (Yiğit'in logu: 70 sn'de 121 shaders, ~25 dk'da 3019
/// pipelines satırı). Bu kadar süre hiç satır gelmezse ya da sayı hiç ilerlemezse süreç takılmıştır (Discord 09.12:
/// "25.985 / 25.985"te kaldı): durdurulur, oyun açılır, eksikleri oyun kendisi yapar.
// zayıf işlemcide son ağır shader'lar ve HDD'de "list" aşaması uzun sürebilir: gerçek takılmayı (09.12 bigmail,
// 25.985/25.985'te dakikalarca) yakalayacak kadar kısa, yavaş makineyi öldürmeyecek kadar uzun
pub const SESSIZ_SN: u64 = 180;
pub const DURGUN_SN: u64 = 300;

/// Bekçi kararı: son satırdan ve son ilerlemeden bu yana geçen saniye.
pub fn takildi_mi(satirdan_sn: u64, ilerlemeden_sn: u64) -> bool {
    satirdan_sn >= SESSIZ_SN || ilerlemeden_sn >= DURGUN_SN
}

/// Son pipeline'lar: sürücü birkaç ağır pipeline'da dakikalarca kalabiliyor (11.12 Discord: "4 pipe kaldı inmiyor",
/// önceki açılış 8-9 dk). Kalan çok azsa (en çok 8 ya da binde 2) ve 45 sn ilerleme yoksa beklenmez: oyun açılır, o
/// birkaç pipeline'ı oyun kendisi yapar (fark edilmez). Sayı tamamken (yazma/kapanış) 90 sn.
pub const KUYRUK_SN: u64 = 45;
pub const TAM_SN: u64 = 90;

pub fn kuyrukta_kaldi(asama: &str, yapilan: u64, toplam: u64, ilerlemeden_sn: u64) -> bool {
    if toplam == 0 || asama == "list" {
        return false;
    }
    if yapilan >= toplam {
        return ilerlemeden_sn >= TAM_SN;
    }
    asama == "pipelines" && toplam - yapilan <= (toplam / 500).max(8) && ilerlemeden_sn >= KUYRUK_SN
}

impl OnDerleme {
    /// Kullanıcı iptal etti: larp'ın precompile süreci durdurulur (dilih'teki "Cancel and play" gibi: `Process.Kill`).
    pub fn iptal_et(&self) {
        self.iptal.store(true, Ordering::Relaxed);
        if let Ok(mut c) = self.cocuk.lock() {
            if let Some(c) = c.as_mut() {
                let _ = c.kill();
            }
        }
    }
    pub fn iptal_edildi(&self) -> bool {
        self.iptal.load(Ordering::Relaxed)
    }
    /// Bekçi durdurdu (ilerleme kesildi)
    pub fn takildi(&self) -> bool {
        self.takildi.load(Ordering::Relaxed)
    }
    /// Bitiş bilgisi: kuyrukta durdurulduysa başarılı (kod 0) sayılır.
    fn sonuc(&self, kod: Option<i32>) -> (Option<i32>, bool, bool) {
        if self.kuyruk.load(Ordering::Relaxed) && !self.iptal_edildi() {
            return (Some(0), false, false);
        }
        (kod, self.iptal_edildi(), self.takildi())
    }
    fn durdur(&self) {
        if let Ok(mut c) = self.cocuk.lock() {
            if let Some(c) = c.as_mut() {
                let _ = c.kill();
            }
        }
    }
}

type BittiSlot = Arc<Mutex<Option<Box<dyn FnOnce(Option<i32>, bool, bool) + Send>>>>;

fn bitir(slot: &BittiSlot, kod: Option<i32>, iptal: bool, takildi: bool) {
    let f = slot.lock().ok().and_then(|mut s| s.take());
    if let Some(f) = f {
        f(kod, iptal, takildi);
    }
}

/// Öldürmeden sonra: okuma iş parçacığı 10 sn içinde bitirmezse (boru kapanmadı) bitişi bekçi yapar.
fn yedek_bitis(k: &OnDerleme, slot: &BittiSlot) {
    for _ in 0..100 {
        if slot.lock().map_or(true, |s| s.is_none()) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let kod = k.cocuk.lock().ok().and_then(|mut c| {
        let kod = c.as_mut().and_then(|c| c.try_wait().ok().flatten()).and_then(|s| s.code());
        *c = None;
        kod
    });
    let (kod, iptal, takildi) = k.sonuc(kod);
    bitir(slot, kod, iptal, takildi);
}

/// Ön derlemeyi başlatır. `ilerleme` her `progress` satırında, `bitti(çıkış kodu, iptal mi)` süreç bitince bir
/// iş parçacığından çağrılır. stdout ve stderr `logs\precompile.log`'a yazılır (dilih: launcher logs\precompile.log).
pub fn on_derleme_baslat(
    p: &Paket,
    a: &crate::ayar::Ayar,
    ilerleme: impl Fn(Ilerleme) + Send + 'static,
    bitti: impl FnOnce(Option<i32>, bool, bool) + Send + 'static,
) -> Result<OnDerleme, String> {
    let oyun = p.oyun_dir().map(|d| d.join("game_scarlett_master.exe")).filter(|e| e.is_file())
        .ok_or_else(|| t!("Oyun klasöründe game_scarlett_master.exe yok.", "There's no game_scarlett_master.exe in the game folder."))?;
    let s = crate::baslat::secenekler(&p.dir);
    // oyunla aynı ekran kartı ve aynı LARP_* ortamı: pipeline önbelleği karta, sürücüye ve ayarlara bağlı
    crate::secenek::kart_uygula(a, &p.larp_exe());
    // VODKA: kendi başlatıcısının "Prepare Shaders"ı birebir (process.rs: `prepare_command` + `prepare-shaders
    // <oyun> --pipelines`): oyunla aynı tam ortam. Önceden yalnız 5 temel değişken veriliyordu; pipeline'lar oyunun
    // ayarlarından farklı hazırlanınca oyun onları oynarken yeniden derliyordu
    let (ortam, args) = if p.vodka() {
        let g = oyun.parent().map(|d| d.display().to_string()).unwrap_or_default();
        (crate::baslat::vodka_ortam(p, a), vec!["prepare-shaders".to_string(), g, "--pipelines".into()])
    } else {
        (crate::baslat::larp_ortam(p, a, &s), on_derleme_args(&oyun, tam_kontrol(&p.ayar_dosyasi())))
    };
    let logs = p.log_dir();
    for d in [p.cache_dir(), p.data_dir(), logs.clone()] {
        let _ = fs::create_dir_all(d);
    }
    let log = fs::File::create(logs.join("precompile.log")).ok().map(|f| Arc::new(Mutex::new(f)));
    let mut c = Command::new(p.larp_exe());
    c.args(args)
        .current_dir(&p.dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (k, _) in std::env::vars_os() {
        if k.to_string_lossy().to_ascii_uppercase().starts_with("LARP_") {
            c.env_remove(&k);
        }
    }
    c.envs(ortam);
    // Rampa'nın bin\xinput1_4.dll yükleyicisi bu süreçte de açılır: tuş simgesi kancası aramasın
    c.env("RAMPA_TUSLAR", "0");
    #[cfg(windows)]
    c.creation_flags(crate::larp::CREATE_NO_WINDOW);
    let mut cocuk = c.spawn().map_err(|e| t!("Shader hazırlığı başlatılamadı: {e}", "Couldn't start preparing shaders: {e}"))?;
    let cikti = cocuk.stdout.take();
    let hata = cocuk.stderr.take();
    let kol = OnDerleme {
        cocuk: Arc::new(Mutex::new(Some(cocuk))),
        iptal: Arc::new(AtomicBool::new(false)),
        takildi: Arc::new(AtomicBool::new(false)),
        kuyruk: Arc::new(AtomicBool::new(false)),
    };
    let simdi = std::time::Instant::now();
    // (son satır, son ilerleme, son (aşama, yapılan))
    let nabiz: Arc<Mutex<(std::time::Instant, std::time::Instant, (String, u64, u64))>> =
        Arc::new(Mutex::new((simdi, simdi, (String::new(), 0, 0))));
    // stderr her durumda okunur: okunmazsa boru dolar ve larp.exe yazarken kilitlenir (log açılamasa bile)
    if let Some(h) = hata {
        let (log, nabiz) = (log.clone(), nabiz.clone());
        std::thread::spawn(move || {
            for l in BufReader::new(h).lines().map_while(Result::ok) {
                if let Ok(mut n) = nabiz.lock() {
                    n.0 = std::time::Instant::now();
                }
                if let Some(log) = &log {
                    if let Ok(mut f) = log.lock() {
                        let _ = writeln!(f, "{l}");
                    }
                }
            }
        });
    }
    // bitti bir kez çağrılır: normalde okuma iş parçacığı (stdout kapanınca), takılma/iptalden sonra boru kapanmazsa
    // (öldürülen larp.exe'nin devralınmış boruyu açık tutan bir alt süreci) bekçi 10 sn sonra kendisi çağırır:
    // yoksa Oyna sonsuza dek kilitli kalırdı
    let bitti_slot: BittiSlot = Arc::new(Mutex::new(Some(Box::new(bitti))));
    // bekçi: süreç takılırsa durdurur (bitti iş parçacığı çıkışı görür ve oyunu açtırır)
    {
        let (k, nabiz, log, bitti) = (kol.clone(), nabiz.clone(), log.clone(), bitti_slot.clone());
        std::thread::spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_secs(1));
            if k.cocuk.lock().map_or(true, |c| c.is_none()) {
                break;
            }
            if k.iptal_edildi() {
                yedek_bitis(&k, &bitti);
                break;
            }
            let (satir, ilerleme, son) = match nabiz.lock() {
                Ok(n) => (n.0.elapsed().as_secs(), n.1.elapsed().as_secs(), n.2.clone()),
                Err(_) => break,
            };
            let kuyruk = kuyrukta_kaldi(&son.0, son.1, son.2, ilerleme);
            if kuyruk || takildi_mi(satir, ilerleme) {
                if let Some(log) = &log {
                    if let Ok(mut f) = log.lock() {
                        let _ = if kuyruk {
                            writeln!(f, "rampa: {}/{} {} - son {} tane {ilerleme} sn'dir bitmiyor: beklenmeden oyun açılıyor (onları oyun yapar)", son.1, son.2, son.0, son.2.saturating_sub(son.1))
                        } else {
                            writeln!(f, "rampa: precompile {satir} sn'dir satır yazmadı / {ilerleme} sn'dir ilerlemedi: durduruldu, oyun açılıyor")
                        };
                    }
                }
                k.kuyruk.store(kuyruk, Ordering::Relaxed);
                k.takildi.store(true, Ordering::Relaxed);
                k.durdur();
                yedek_bitis(&k, &bitti);
                break;
            }
        });
    }
    let k2 = kol.clone();
    let bitti = bitti_slot.clone();
    std::thread::Builder::new()
        .name("rampa-dilih-precompile".into())
        .spawn(move || {
            if let Some(o) = cikti {
                for l in BufReader::new(o).lines().map_while(Result::ok) {
                    if let Some(log) = &log {
                        if let Ok(mut f) = log.lock() {
                            let _ = writeln!(f, "{l}");
                        }
                    }
                    let i = ilerleme_ayristir(&l);
                    if let Ok(mut n) = nabiz.lock() {
                        let an = std::time::Instant::now();
                        n.0 = an;
                        if let Some(i) = &i {
                            if n.2 .0 != i.asama || n.2 .1 != i.yapilan {
                                n.1 = an;
                            }
                            n.2 = (i.asama.clone(), i.yapilan, i.toplam);
                        }
                    }
                    if let Some(i) = i {
                        ilerleme(i);
                    }
                }
            }
            // stdout kapandı: süreç biter; kilidi kısa tutarak bekle (iptal aynı kilitle öldürür)
            let kod = loop {
                let durum = match k2.cocuk.lock() {
                    Ok(mut c) => match c.as_mut().map(|c| c.try_wait()) {
                        Some(Ok(Some(s))) => Some(s.code()),
                        Some(Ok(None)) => None,
                        _ => Some(None),
                    },
                    Err(_) => Some(None),
                };
                if let Some(k) = durum {
                    break k;
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            };
            if let Ok(mut c) = k2.cocuk.lock() {
                *c = None;
            }
            let (kod, iptal, takildi) = k2.sonuc(kod);
            bitir(&bitti, kod, iptal, takildi);
        })
        .map_err(|e| e.to_string())?;
    Ok(kol)
}

#[cfg(test)]
mod test {
    use super::*;

    fn gecici(ad: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rampa-dilih-{ad}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn ilerleme_satiri_ayristirilir() {
        assert_eq!(
            ilerleme_ayristir("progress 81641/83799 pipelines 34"),
            Some(Ilerleme { yapilan: 81641, toplam: 83799, asama: "pipelines".into(), kalan_sn: 34 })
        );
        assert_eq!(ilerleme_ayristir("progress 0/25753 shaders 0\r").map(|i| i.asama), Some("shaders".into()));
        assert_eq!(ilerleme_ayristir("precompile: up to date (nothing changed since the last precompile)"), None);
        assert_eq!(ilerleme_ayristir("progress 1/2 pipelines"), None);
        assert_eq!(ilerleme_ayristir("progress x/2 pipelines 3"), None);
        let i = |y, k| Ilerleme { yapilan: y, toplam: 10, asama: "pipelines".into(), kalan_sn: k };
        // dil testler arasında ortak (paralel): yalnız sayılara bakılır
        assert!(!kalan_metni(&i(0, 500)).chars().any(|c| c.is_ascii_digit()));
        assert!(!kalan_metni(&i(5, 34)).chars().any(|c| c.is_ascii_digit()));
        assert!(kalan_metni(&i(5, 600)).contains("10"));
        assert!(kalan_metni(&i(5, 9000)).contains('3') && !kalan_metni(&i(5, 9000)).contains("150"));
        // %100'de "bir dakikadan az kaldı" denmez (Discord 09.12: 25.985 / 25.985'te bekleyen oyuncu)
        let s = Ilerleme { yapilan: 25985, toplam: 25985, asama: "shaders".into(), kalan_sn: 0 };
        assert_ne!(kalan_metni(&s), kalan_metni(&i(5, 34)));
        assert_ne!(kalan_metni(&i(10, 0)), kalan_metni(&i(5, 34)));
    }

    #[test]
    fn takilma_bekcisi() {
        assert!(!takildi_mi(0, 0));
        assert!(!takildi_mi(1, 120), "satır geliyor, iki dakikadır aynı sayı: sürsün");
        assert!(takildi_mi(1, DURGUN_SN), "beş dakikadır sayı değişmiyor");
        assert!(takildi_mi(SESSIZ_SN, 10), "üç dakikadır hiç satır yok");
        assert!(kuyrukta_kaldi("pipelines", 88669, 88673, KUYRUK_SN), "4 pipeline kaldı, 45 sn kıpırdamıyor");
        assert!(!kuyrukta_kaldi("pipelines", 88669, 88673, 20), "20 sn: bekle");
        assert!(!kuyrukta_kaldi("pipelines", 80000, 88673, 200), "çok kaldı: normal takılma kuralı");
        assert!(!kuyrukta_kaldi("shaders", 25981, 25985, 60), "shader aşamasında pipeline'lar daha gelecek");
        assert!(kuyrukta_kaldi("shaders", 25985, 25985, TAM_SN), "tamamken kapanmıyor");
        assert!(!kuyrukta_kaldi("list", 5, 5, 999));
    }
    #[test]
    fn on_derleme_argumanlari_dilih_baslaticisiyla_ayni() {
        let d = gecici("args");
        let oyun = d.join("game_scarlett_master.exe");
        for ad in ["game_scarlett_master.exe", "shaders.rpf", "amd_fidelityfx_upscaler_xbox.dll"] {
            fs::write(d.join(ad), b"x").unwrap();
        }
        let v = on_derleme_args(&oyun, false);
        assert_eq!(
            v,
            vec![
                "precompile".to_string(),
                "--progress".into(),
                "--if-needed".into(),
                d.join("shaders.rpf").display().to_string(),
                oyun.display().to_string(),
                d.join("amd_fidelityfx_upscaler_xbox.dll").display().to_string(),
            ]
        );
        assert!(!on_derleme_args(&oyun, true).contains(&"--if-needed".to_string()));
        // prepare_shaders: on → tam kontrol; auto/off/yok → --if-needed (off atlatmaz)
        let s = d.join("settings.ini");
        assert!(!tam_kontrol(&s));
        fs::write(&s, "[picture]\r\nprepare_shaders = on\r\n").unwrap();
        assert!(tam_kontrol(&s));
        fs::write(&s, "[picture]\r\nprepare_shaders = off\r\n").unwrap();
        assert!(!tam_kontrol(&s));
        // ilerleme satırı yazan exe tanınır
        fs::write(d.join("larp.exe"), b"MZ..Progress as lines on stdout (`progress <done>/<total> <phase> <seconds left>`), for the launcher").unwrap();
        assert!(on_derleme_var(&d.join("larp.exe")));
        fs::write(d.join("larp.exe"), b"MZ eski larp").unwrap();
        assert!(!on_derleme_var(&d.join("larp.exe")));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn baslatici_ayari_ortama_ayni_tabloyla_doner() {
        // Yiğit'in launcher.ini'sinden (08.12): mfg_unlocker=on, vignette yok (varsayılan off), game_exe kaçışlı
        let ini = ini_metinden("game_exe=C:\\\\Users\\\\x\\\\gta\\\\game_scarlett_master.exe\r\nmfg_unlocker=on\r\nprecompile=auto\r\nsharpening=off\r\n");
        assert_eq!(ini["game_exe"], "C:\\Users\\x\\gta\\game_scarlett_master.exe");
        let v = baslatici_ortami(&ini);
        let bul = |k: &str| v.iter().find(|(a, _)| a == k).map(|(_, b)| b.as_str());
        // dilih başlatıcısının logundaki ortamla aynı: LARP_LUMASHARPEN=0 LARP_MFG_UNLOCKER=1 LARP_NO_VIGNETTE=1
        // LARP_SHARPEN_MODE=nis LARP_VIBRANCE=0
        assert_eq!(bul("LARP_MFG_UNLOCKER"), Some("1"));
        assert_eq!(bul("LARP_NO_VIGNETTE"), Some("1"));
        assert_eq!(bul("LARP_SHARPEN_MODE"), Some("nis"));
        assert_eq!(bul("LARP_LUMASHARPEN"), Some("0"));
        assert_eq!(bul("LARP_VIBRANCE"), Some("0"));
        assert_eq!(v.len(), 5, "{v:?}");
        // bilinmeyen değer varsayılana döner; FG arka ucu, ek satırlar, sahip olunan eklentiler
        let ini = ini_metinden("vignette=belki\nfg_backend=streamline\nextra=reflex=boost\\nLARP_HEAP_AHEAD=0 X=1\nowned_addons=9pn4llbr8rch, kisa\n");
        let v = baslatici_ortami(&ini);
        let bul = |k: &str| v.iter().find(|(a, _)| a == k).map(|(_, b)| b.as_str());
        assert_eq!(bul("LARP_NO_VIGNETTE"), Some("1"));
        assert_eq!(bul("LARP_FG_BACKEND"), Some("streamline"));
        assert_eq!(bul("LARP_MFG_UNLOCKER"), Some("0"));
        assert_eq!(bul("LARP_REFLEX"), Some("boost"));
        assert_eq!(bul("LARP_HEAP_AHEAD"), Some("0"));
        assert_eq!(bul("LARP_X"), Some("1"));
        assert_eq!(bul("LARP_OWNED"), Some("9PN4LLBR8RCH"));
    }

    #[test]
    fn nvprofile_heap_boyutu_okunur() {
        // dilih precompile.log'undaki gerçek satır (renk kodlarıyla)
        let s = "\x1b[2m2026-12-08T20:45:54.896429Z\x1b[0m \x1b[32m INFO\x1b[0m \x1b[2mlarp_gpu::nvprofile\x1b[0m\x1b[2m:\x1b[0m NVIDIA driver profile: the shader heap setting is set \x1b[3msetting\x1b[0m\x1b[2m=\x1b[0m0x001abc0f \x1b[3mvalue\x1b[0m\x1b[2m=\x1b[0m0x40000000\n";
        assert_eq!(heap_mb(s), Some(1024));
        assert_eq!(heap_mb("shader heap setting is set value=0x80000000"), Some(2048));
        assert_eq!(heap_mb("NVIDIA driver profile: the shader heap setting is set"), None);
    }

    #[test]
    fn surum_changelogdan_ve_larp_version() {
        assert_eq!(changelog_surum("# larp-dilih changelog\n\n## 1.2.4.2 (2026-12-08)\n- x\n## 1.2.4.1\n").as_deref(), Some("v1.2.4.2"));
        assert_eq!(changelog_surum("# yok\n## Unreleased\n"), None);
        assert_eq!(larp_version("larp-dilih v1.2.4.2").as_deref(), Some("1.2.4"));
        assert_eq!(larp_version("larp-dilih v1.4").as_deref(), Some("1.4.0"));
        assert_eq!(larp_version("larp-dilih").as_deref(), None);
    }
}

#[cfg(test)]
mod vodka_ilerleme_test {
    #[test]
    fn vodka_progress_satiri() {
        let i = super::ilerleme_ayristir("PROGRESS 812/4096").unwrap();
        assert_eq!((i.yapilan, i.toplam, i.asama.as_str()), (812, 4096, "shaders"));
        assert_eq!(i.kalan_sn, super::BILINMIYOR, "VODKA kalan süre vermez: 'bir dakikadan az' yazılmasın");
        assert!(!super::kalan_metni(&i).contains("dakikadan az") && !super::kalan_metni(&i).contains("under a minute"));
        // 60 sn'de 1200 shader: 3496 kalan ~175 sn
        let ilk = (std::time::Instant::now() - std::time::Duration::from_secs(60), 0);
        let k = super::kalan_tahmin(1200, 4696, ilk);
        assert!((170..=180).contains(&k), "{k}");
        assert_eq!(super::kalan_tahmin(1200, 4696, (std::time::Instant::now(), 0)), super::BILINMIYOR, "20 sn dolmadan tahmin yok");
        assert!(super::ilerleme_ayristir("prepared     0/0 shaders").is_none());
        assert!(super::ilerleme_ayristir("progress 81641/83799 pipelines 34").is_some());
    }
}
