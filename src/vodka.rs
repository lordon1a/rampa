//! VODKA (`skuza-oss/vodka`, GPL-3.0): CNF tabanlı larp çatalı, kendi başlatıcısıyla (`vodka-launcher.exe`, Tauri).
//! Paket düzeni larp'tan farklı: `bin\` yok, `vodka.exe` klasörün kökünde, yanında `shader-replace\` ve başlatıcının
//! (ya da `scripts\get-runtimes.ps1`'in) indirdiği `D3D12\`, `dlss\`, `fsr\`, `streamline\`, `mfg\`.
//!
//! Rampa aracıdır, VODKA'nın build'ine karışmaz (09.12 Yiğit): oyunu VODKA başlatıcısının Play'de yaptığı gibi açar
//! (`launcher/src-tauri/src/process.rs` `prepare_command`, v0.4.6): aynı ortam değişkenleri, aynı argümanlar.
//! Başlatıcının ayarı (`launcher-config.json`) varsa oradan okunur, yoksa başlatıcının ilk açılıştaki varsayılanları.
//! Rampa'da oyuncunun açıkça seçtikleri (konsol, intro, Rampa'nın ek seçenekleri) üstüne konur; VODKA'nın exe'sinde
//! olmayan Rampa değişkenleri verilmez. Rampa'nın kendi dosyaları (log, oyun klasörü seçimi) Rampa'nın klasöründe kalır.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const REPO: &str = "skuza-oss/vodka";
pub const EXE: &str = "vodka.exe";
/// Başlatıcının Windows'taki ayar klasörü (`tauri.conf.json` identifier → %APPDATA%\app.skuza.vodka)
const KIMLIK: &str = "app.skuza.vodka";
/// VODKA'nın kendi runtime indiricisinin varsayılan bileşenleri (README "Command line", 0.6.3: D3D12, DLSS,
/// Streamline, MFG, FSR, XeSS, SDL3; DLSSRR ve DLSSINT8 ayrıca istenir).
pub const BILESENLER: &str = "D3D12,DLSS,Streamline,MFG,FSR,XeSS,SDL3";

/// Klasör VODKA paketi mi: kökte vodka.exe (PE) ve yanında shader-replace\.
pub fn klasoru(dir: &Path) -> bool {
    // yalnız ilk iki bayt okunur (her yol sorgusunda çağrılır; exe 25 MB)
    let mz = || -> std::io::Result<bool> {
        use std::io::Read;
        let mut b = [0u8; 2];
        fs::File::open(dir.join(EXE))?.read_exact(&mut b)?;
        Ok(&b == b"MZ")
    };
    dir.join("shader-replace").is_dir() && mz().unwrap_or(false)
}

/// CHANGELOG.md'nin ilk sürüm başlığı: "## 0.4.6 — Live Mid-Game …" → "v0.4.6".
pub fn changelog_surum(metin: &str) -> Option<String> {
    metin.lines().find_map(|l| {
        let s = l.trim().strip_prefix("## ")?.trim().trim_start_matches(['v', 'V']);
        let v: String = s.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-').collect();
        (v.starts_with(|c: char| c.is_ascii_digit()) && v.contains('.')).then(|| format!("v{v}"))
    })
}

pub fn surum(dir: &Path) -> String {
    match fs::read_to_string(dir.join("CHANGELOG.md")).ok().and_then(|m| changelog_surum(&m)) {
        Some(v) => format!("VODKA {v}"),
        None => "VODKA".into(),
    }
}

/// Başlatıcının ayar klasörü (`main.rs` setup): vodka-launcher.exe'nin yanında launcher-config.json varsa taşınabilir
/// kurulum, o klasör; yoksa `F:\UserData\larp-launcher` (yazarın makinesi), yoksa %APPDATA%\app.skuza.vodka.
/// Testte RAMPA_VODKA_EV.
pub fn baslatici_kok(dir: &Path) -> PathBuf {
    if let Some(e) = std::env::var_os("RAMPA_VODKA_EV") {
        return PathBuf::from(e);
    }
    // 0.6.2+: `vodka-portable.txt` varsa ayarlar launcher'ın yanında (paket kökünde) tutulur
    if dir.join("vodka-portable.txt").is_file() {
        return dir.to_path_buf();
    }
    if dir.join("launcher-config.json").is_file() {
        return dir.to_path_buf();
    }
    let ud = Path::new("F:/UserData");
    if ud.is_dir() {
        return ud.join("larp-launcher");
    }
    std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join(KIMLIK)).unwrap_or_else(|| dir.join(".vodka"))
}

/// Ekran kartı Intel mi (XeSS kare üretimi 3x/4x yalnız Intel Arc'ta).
fn intel_kart() -> bool {
    let ad = crate::sistem::kart_bilgisi().0.to_ascii_lowercase();
    ad.contains("intel") || ad.split(|c: char| !c.is_ascii_alphanumeric()).any(|k| k == "arc")
}

/// launcher-config.json (yoksa boş: başlatıcının varsayılanları kullanılır).
pub fn ayar(dir: &Path) -> serde_json::Value {
    fs::read(baslatici_kok(dir).join("launcher-config.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or(serde_json::Value::Null)
}

fn yol_al(cfg: &serde_json::Value, ad: &str) -> Option<PathBuf> {
    cfg.get("paths")?.get(ad)?.as_str().filter(|s| !s.trim().is_empty()).map(PathBuf::from)
}

fn secenek<'a>(cfg: &'a serde_json::Value, ad: &str) -> Option<&'a serde_json::Value> {
    cfg.get("launch")?.get(ad).filter(|v| !v.is_null())
}

fn metin(cfg: &serde_json::Value, ad: &str, varsayilan: &str) -> String {
    secenek(cfg, ad).and_then(|v| v.as_str()).unwrap_or(varsayilan).to_string()
}

fn evet(cfg: &serde_json::Value, ad: &str, varsayilan: bool) -> bool {
    secenek(cfg, ad).and_then(|v| v.as_bool()).unwrap_or(varsayilan)
}

fn sayi(cfg: &serde_json::Value, ad: &str) -> Option<String> {
    let v = secenek(cfg, ad)?;
    v.as_u64().map(|n| n.to_string()).or_else(|| v.as_f64().map(|n| n.to_string()))
}

/// Oyun klasörünün Rampa'daki kaydı (VODKA'nın klasörüne Rampa dosyası konmaz).
fn rampa_oyun_dosyasi(dir: &Path) -> Option<PathBuf> {
    let ad: String = dir.display().to_string().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    crate::ayar::veri_dir().map(|d| d.join("vodka").join(format!("oyun-{}.txt", ad.trim_matches('_'))))
}

/// Oyun klasörü: Rampa'da seçilen, yoksa VODKA başlatıcısında seçilen.
pub fn oyun_dir(dir: &Path) -> Option<PathBuf> {
    rampa_oyun_dosyasi(dir)
        .and_then(|f| fs::read_to_string(f).ok())
        .map(|s| s.trim_start_matches('\u{feff}').lines().next().unwrap_or("").trim().to_string())
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| yol_al(&ayar(dir), "gameDir"))
}

/// VODKA'nın gerçekten kullandığı `bindings.ini`: launcher'da seçilen dosya, yoksa oyun klasöründeki,
/// yoksa paket kökündeki. Hiçbiri yoksa `None` (çağıran, oyun klasöründe yeni bir tane oluşturabilir).
pub fn bindings_yolu(dir: &Path) -> Option<PathBuf> {
    let cfg = ayar(dir);
    yol_al(&cfg, "bindings")
        .or_else(|| oyun_dir(dir).map(|g| g.join("bindings.ini")).filter(|b| b.is_file()))
        .or_else(|| Some(dir.join("bindings.ini")).filter(|b| b.is_file()))
}

pub fn oyun_yaz(dir: &Path, oyun: &Path) -> std::io::Result<()> {
    let f = rampa_oyun_dosyasi(dir).ok_or_else(|| std::io::Error::other("APPDATA yok"))?;
    if let Some(d) = f.parent() {
        fs::create_dir_all(d)?;
    }
    fs::write(f, format!("{}\r\n", oyun.display()))
}

/// Kayıt ve ayar klasörü (LARP_DATA_DIR): başlatıcının seçtiği, yoksa `Config::initial`: oyun klasöründe data\ varsa o,
/// değilse başlatıcı klasöründeki data\.
pub fn data_dir(dir: &Path) -> PathBuf {
    let cfg = ayar(dir);
    let oyun_data = oyun_dir(dir).map(|o| o.join("data")).filter(|d| d.is_absolute() && d.is_dir());
    if let Some(d) = yol_al(&cfg, "dataDir") {
        // 10.12: VODKA başlatıcısı ilk açılışta oyun klasörünü yanlış bulunca (Downloads'taki başıboş
        // game_scarlett_master.exe) dataDir'i boş AppData\data yaptı; Rampa onu okuyup oyunu kayıtsız açtı. Başlatıcının
        // oyun klasörü geçersizse ya da onun kayıt klasörü boşken oyunun data\'sında kayıt varsa oyunun data\'sı kalır.
        let gecersiz = !baslatici_oyunu_gecerli(&cfg);
        let bos_ama_oyunda_var = oyun_data.as_deref().is_some_and(|o| o != d && !kayit_var(&d) && kayit_var(o));
        match (&oyun_data, gecersiz || bos_ama_oyunda_var) {
            (Some(o), true) => return o.clone(),
            _ => return d,
        }
    }
    if let Some(d) = oyun_data {
        return d;
    }
    baslatici_kok(dir).join("data")
}

/// Başlatıcının ayarındaki oyun klasörü gerçek oyun mu (appdata0.rpf yanında).
fn baslatici_oyunu_gecerli(cfg: &serde_json::Value) -> bool {
    yol_al(cfg, "gameDir").is_some_and(|g| g.join("appdata0.rpf").is_file())
}

/// Klasörde hikâye kaydı var mı (`7952987A\saves\<profil>\<başlık>\SARC*`).
pub fn kayit_var(data: &Path) -> bool {
    let saves = data.join("7952987A").join("saves");
    let alt = |d: &Path| fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
    alt(&saves).iter().flat_map(|p| alt(p)).flat_map(|p| alt(&p)).any(|f| {
        f.file_name().is_some_and(|n| n.to_string_lossy().starts_with("SARC"))
    })
}

/// VODKA başlatıcısının ayarında oyun klasörü geçersizse (ya da kayıt klasörü kayıtsızken oyunda kayıt varsa) onu
/// Rampa'nın oyun ve kayıt klasörüyle düzeltir; öteki her alan aynen kalır. Böylece VODKA'nın kendi başlatıcısı da
/// aynı oyunu ve kayıtları açar ("appdata0.rpf eksik" hatası vermez). Başlatıcı açıkken dokunulmaz (kendi
/// kaydıyla ezer). Döner: düzeltildi mi.
pub fn baslatici_ayarini_onar(dir: &Path) -> bool {
    if crate::sistem::surec_var("vodka-launcher.exe") {
        return false;
    }
    let yol = baslatici_kok(dir).join("launcher-config.json");
    let Ok(b) = fs::read(&yol) else { return false };
    let Ok(mut cfg) = serde_json::from_slice::<serde_json::Value>(&b) else { return false };
    let Some(oyun) = oyun_dir(dir).filter(|o| o.join("appdata0.rpf").is_file()) else { return false };
    let veri = data_dir(dir);
    let simdiki_veri = yol_al(&cfg, "dataDir");
    if baslatici_oyunu_gecerli(&cfg) && simdiki_veri.as_deref() == Some(veri.as_path()) {
        return false;
    }
    let Some(paths) = cfg.get_mut("paths").and_then(|p| p.as_object_mut()) else { return false };
    let gecerli = paths.get("gameDir").and_then(|g| g.as_str()).is_some_and(|g| Path::new(g).join("appdata0.rpf").is_file());
    if !gecerli {
        paths.insert("gameDir".into(), serde_json::Value::String(oyun.display().to_string()));
    }
    paths.insert("dataDir".into(), serde_json::Value::String(veri.display().to_string()));
    let _ = fs::copy(&yol, yol.with_extension("json.rampa-yedek"));
    serde_json::to_vec_pretty(&cfg).is_ok_and(|m| fs::write(&yol, m).is_ok())
}

/// İlk Oyna'dan önce shader hazırlığı gerekir mi: önbellekte çevrilmiş shader yoksa (yeni kurulum ya da silinmiş
/// önbellek; `prepare-shaders` buraya yazar). Doluysa VODKA eski pipeline'ları menüde kendisi kuyruğa alır
/// (`earlier runs are queued`), beklenmez.
pub fn hazirlik_gerekli(dir: &Path) -> bool {
    let bos = |p: PathBuf| !fs::read_dir(&p).is_ok_and(|mut d| d.any(|e| e.is_ok()));
    bos(cache_dir(dir).join("shaders")) || hazirlik_isareti(dir).is_some_and(|i| !i.is_file())
}

/// Bu vodka.exe için hazırlık bitti işareti (Rampa'nın klasöründe; VODKA'nın önbelleğine dokunulmaz). Önbellek
/// içerik anahtarlı ve her VODKA sürümü shader'ları yeniden çevirir (11.12 ölçüm: 0.5.1'le dolu 2,1 GB önbellekte
/// 0.5.2 26 bin shader'ı baştan çevirdi). Yalnız "önbellek boş mu"ya bakınca güncellemeden sonra hazırlık atlanıyor,
/// oyun shader'ları oynarken derliyordu (11.12 Discord: Rampa'dan 15 fps). Anahtar: klasör + exe boyu + tarihi.
pub fn hazirlik_isareti(dir: &Path) -> Option<PathBuf> {
    let m = fs::metadata(dir.join(EXE)).ok()?;
    let t = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
    let ad: String = dir.display().to_string().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    crate::ayar::veri_dir().map(|d| d.join("vodka").join(format!("hazir-{}-{}-{t}", ad.trim_matches('_'), m.len())))
}

/// Hazırlık bitti (ya da son birkaç pipeline'a kadar geldi): bu sürüm için bir daha beklenmez.
pub fn hazirlik_bitti_isaretle(dir: &Path) {
    if let Some(i) = hazirlik_isareti(dir) {
        if let Some(d) = i.parent() {
            let _ = fs::create_dir_all(d);
        }
        let _ = fs::write(i, b"1");
    }
}

/// Shader önbelleği (LARP_CACHE_DIR).
pub fn cache_dir(dir: &Path) -> PathBuf {
    yol_al(&ayar(dir), "cacheDir").unwrap_or_else(|| baslatici_kok(dir).join("cache"))
}

/// Rampa'nın yakaladığı oyun çıktısı (play.log): Rampa'nın klasöründe (VODKA'nın kendi logu başlatıcı klasöründe).
pub fn log_dir(dir: &Path) -> PathBuf {
    let ad: String = dir.display().to_string().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    crate::ayar::veri_dir()
        .map(|d| d.join("vodka").join(format!("logs-{}", ad.trim_matches('_'))))
        .unwrap_or_else(|| dir.join("logs"))
}

/// Başlatıcının `resolve_runtime_dir`'i: önce VODKA'nın yanında, sonra oyunun bin\'inde, işaret dosyasıyla.
fn runtime_dir(dir: &Path, oyun: Option<&Path>, alt: &str, isaret: &str) -> Option<PathBuf> {
    std::iter::once(dir.join(alt))
        .chain(oyun.map(|o| o.join("bin").join(alt)))
        .find(|d| d.join(isaret).is_file())
}

/// VODKA'nın başlaması için şart olan runtime (Direct3D 12 Agility SDK). Eksikse oyun hiç açılmaz.
pub fn d3d12_var(dir: &Path) -> bool {
    dir.join("D3D12").join("D3D12Core.dll").is_file()
}

/// VODKA başlatıcısının Runtimes sayfasındaki 9 paket (`runtimes.rs` PACKAGES, v0.5.1): betikteki bileşen adı,
/// görünen ad, klasör, işaret dosyası. DLSSRR ve DLSSINT8 betiğin varsayılanında yok, ayrıca istenir.
pub const RUNTIMELER: &[(&str, &str, &str, &str)] = &[
    ("D3D12", "Direct3D 12 Agility SDK", "D3D12", "D3D12Core.dll"),
    ("SDL3", "SDL3", "", "SDL3.dll"),
    ("DLSS", "NVIDIA DLSS", "dlss", "nvngx_dlss.dll"),
    ("DLSSRR", "DLSS Ray Reconstruction", "dlss", "nvngx_dlssd.dll"),
    ("DLSSINT8", "DLSS INT8 Accelerator", "dlss-int8", "dlssg_sm86.dll"),
    ("FSR", "AMD FidelityFX", "fsr", "amd_fidelityfx_loader_dx12.dll"),
    ("XeSS", "Intel XeSS", "xess", "libxess.dll"),
    ("Streamline", "NVIDIA Streamline", "streamline", "sl.interposer.dll"),
    ("MFG", "MFG-Unlocker", "mfg", "MFGUnlocker.dll"),
];

/// Bu bilgisayarda işe yarayan runtime'lar: DLSS RR yalnız NVIDIA'da, INT8 hızlandırıcı yalnız RTX 20/30'da
/// (sm86 tensör çekirdeği yolu; 40/50'de gereksiz). Ötekiler herkese (VODKA'nın varsayılan bileşenleri).
pub fn gerekli_mi(bilesen: &str, nvidia: bool, kart: &str) -> bool {
    let k = kart.to_ascii_uppercase();
    match bilesen {
        "DLSSRR" => nvidia,
        "DLSSINT8" => nvidia && (k.contains("RTX 20") || k.contains("RTX 30")),
        _ => true,
    }
}

/// Eksik runtime'lar (betikteki bileşen adı, görünen ad); bu bilgisayarda gerekmeyenler sayılmaz.
pub fn eksik_runtimeler_kart(dir: &Path, nvidia: bool, kart: &str) -> Vec<(&'static str, &'static str)> {
    RUNTIMELER
        .iter()
        .filter(|(b, ..)| gerekli_mi(b, nvidia, kart))
        .filter(|(_, _, klasor, isaret)| !dir.join(klasor).join(isaret).is_file())
        .map(|(b, ad, ..)| (*b, *ad))
        .collect()
}

/// Eksik runtime'ların adları (karttan bağımsız: varsayılan bileşenler).
pub fn eksik_runtimeler(dir: &Path) -> Vec<&'static str> {
    eksik_runtimeler_kart(dir, false, "").into_iter().map(|(b, _)| b).collect()
}

/// VODKA'nın kendi runtime indiricisi (`scripts\get-runtimes.ps1`): yalnız sabitlenmiş resmi adreslerden indirir,
/// her dosyayı SHA-256 ve imzayla doğrular. Başlatıcının "Install runtimes"ı ile aynı dosyalar, aynı yerlere.
pub fn runtime_kur(dir: &Path) -> Result<(), String> {
    runtime_kur_ilerleme(dir, None, &[], |_| {}, || false)
}

/// Önceki VODKA klasöründeki runtime'lar (D3D12, dlss, streamline, mfg, fsr, xess, SDL3) yenisinde yoksa kopyalanır.
/// get-runtimes.ps1 her dosyayı SHA-256 + imzayla yeniden doğrular: uyan "already verified" geçer, uymayan yeniden iner.
/// 10.12: 0.5.0 güncellemesinde her şey sıfırdan iniyordu, yavaş bağlantıda "runtime'larda takıldı" sanıldı.
pub fn runtime_devral(eski: &Path, yeni: &Path) -> usize {
    fn kopyala(k: &Path, h: &Path) -> std::io::Result<()> {
        fs::create_dir_all(h)?;
        for e in fs::read_dir(k)?.flatten() {
            if e.file_type()?.is_dir() {
                kopyala(&e.path(), &h.join(e.file_name()))?;
            } else {
                fs::copy(e.path(), h.join(e.file_name()))?;
            }
        }
        Ok(())
    }
    if eski == yeni || !klasoru(eski) {
        return 0;
    }
    let mut n = 0;
    for alt in ["D3D12", "dlss", "dlss-int8", "dlss-rr", "streamline", "mfg", "fsr", "xess"] {
        let (k, h) = (eski.join(alt), yeni.join(alt));
        if k.is_dir() && !h.exists() {
            if kopyala(&k, &h).is_ok() {
                n += 1;
            } else {
                let _ = fs::remove_dir_all(&h);
            }
        }
    }
    for f in ["SDL3.dll", "sdl3-license.txt"] {
        if eski.join(f).is_file() && !yeni.join(f).exists() && fs::copy(eski.join(f), yeni.join(f)).is_ok() {
            n += 1;
        }
    }
    n
}

/// En uzun bekleme: bundan sonra indirici durdurulur (takılı kalmasın, kullanıcı ne olduğunu görsün).
const RUNTIME_SURE_SINIRI: std::time::Duration = std::time::Duration::from_secs(20 * 60);

/// `runtime_kur`, satır satır ilerlemeyle: `adim` betiğin "Downloading X..." satırlarını alır, `iptal` true dönerse
/// süreç kapatılır. D3D12 indiyse öteki bileşenlerin hatası kurulumu durdurmaz (oyun açılır; eksik özellik uyarısı
/// Oyna sayfasında kalır).
pub fn runtime_kur_ilerleme(
    dir: &Path,
    eski: Option<&Path>,
    ek: &[&str],
    adim: impl Fn(&str),
    iptal: impl Fn() -> bool,
) -> Result<(), String> {
    if let Some(e) = eski {
        runtime_devral(e, dir);
    }
    // varsayılan bileşenler eksikse betik bir kez; isteğe bağlılar (DLSS RR, INT8) tek tek, hataları kurulumu durdurmaz
    if !eksik_runtimeler(dir).is_empty() || !d3d12_var(dir) {
        betik(dir, None, &adim, &iptal)?;
    }
    for b in ek {
        if iptal() {
            break;
        }
        let eksik = RUNTIMELER.iter().any(|(ad, _, klasor, isaret)| ad == b && !dir.join(klasor).join(isaret).is_file());
        if eksik {
            let _ = betik(dir, Some(b), &adim, &iptal);
        }
    }
    Ok(())
}

/// get-runtimes.ps1'i bir kez çalıştırır (`bilesen` verilirse yalnız o; `-File` ile tek değer ValidateSet'ten geçer).
fn betik(dir: &Path, bilesen: Option<&str>, adim: &impl Fn(&str), iptal: &impl Fn() -> bool) -> Result<(), String> {
    let ps1 = dir.join("scripts").join("get-runtimes.ps1");
    if !ps1.is_file() {
        return Err(t!(
            "VODKA klasöründe scripts\\get-runtimes.ps1 yok: zip'in tamamını aç ya da VODKA'nın başlatıcısından runtime'ları kur.",
            "scripts\\get-runtimes.ps1 is missing in the VODKA folder: extract the whole zip or install runtimes from the VODKA launcher."
        ));
    }
    let mut c = std::process::Command::new("powershell");
    c.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(&ps1)
        .arg("-Destination")
        .arg(dir)
        .args(bilesen.map(|b| vec!["-Components".to_string(), b.to_string()]).unwrap_or_default())
        // -Components verilmez: `-File` ile virgüllü liste tek değer gider, betiğin ValidateSet'i reddeder (09.12 denendi).
        // Betiğin varsayılanı zaten BILESENLER'in aynısı.
        .current_dir(dir)
        .env("PATH", tek_curl_path(&std::env::var("PATH").unwrap_or_default(), |d| Path::new(d).join("curl.exe").is_file()))
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(crate::larp::CREATE_NO_WINDOW);
    }
    let mut cocuk = c.spawn().map_err(|e| t!("Runtime indirici açılamadı: {e}", "Could not start the runtime downloader: {e}"))?;
    // çıktı ayrı thread'lerde okunur (boru dolup betik beklemesin); satırlar kanaldan gelir
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    let mut okuyucular = Vec::new();
    for akis in [cocuk.stdout.take().map(|o| Box::new(o) as Box<dyn std::io::Read + Send>), cocuk.stderr.take().map(|o| Box::new(o) as Box<dyn std::io::Read + Send>)].into_iter().flatten() {
        let tx = tx.clone();
        okuyucular.push(std::thread::spawn(move || {
            use std::io::BufRead;
            for l in std::io::BufReader::new(akis).lines().map_while(Result::ok) {
                let _ = tx.send(l);
            }
        }));
    }
    drop(tx);
    let bas = std::time::Instant::now();
    let mut satirlar: Vec<String> = Vec::new();
    let durum = loop {
        while let Ok(l) = rx.try_recv() {
            let l = l.trim().to_string();
            if let Some(ad) = l.strip_prefix("Downloading ").map(|a| a.trim_end_matches('.').to_string()) {
                adim(&ad);
            }
            if !l.is_empty() {
                satirlar.push(l);
            }
        }
        match cocuk.try_wait() {
            Ok(Some(s)) => break Some(s),
            Ok(None) => {}
            Err(_) => break None,
        }
        if iptal() || bas.elapsed() > RUNTIME_SURE_SINIRI {
            let _ = cocuk.kill();
            let _ = cocuk.wait();
            if iptal() {
                return Err(t!("İndirme durduruldu.", "Download stopped."));
            }
            let son = satirlar.iter().rev().find(|l| l.starts_with("Downloading ")).cloned().unwrap_or_default();
            if d3d12_var(dir) {
                return Ok(());
            }
            return Err(t!(
                "VODKA runtime'ları 20 dakikada inmedi ({son}). İnternetini kontrol edip tekrar dene ya da VODKA'nın başlatıcısında Runtimes → Install.",
                "VODKA's runtimes didn't finish in 20 minutes ({son}). Check your connection and retry, or use Runtimes → Install in VODKA's launcher."
            ));
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    };
    for o in okuyucular {
        let _ = o.join();
    }
    while let Ok(l) = rx.try_recv() {
        if !l.trim().is_empty() {
            satirlar.push(l.trim().to_string());
        }
    }
    if !durum.is_some_and(|s| s.success()) {
        let son = satirlar.iter().rev().find(|l| !l.trim().is_empty()).cloned().unwrap_or_default();
        // oyunun açılması için şart olan D3D12 yerindeyse (ör. yalnız XeSS inmedi) kurulum durmaz
        if d3d12_var(dir) {
            return Ok(());
        }
        return Err(t!("VODKA runtime'ları indirilemedi: {son}", "Could not download the VODKA runtimes: {son}"));
    }
    if !d3d12_var(dir) {
        return Err(t!("Runtime indirildi ama D3D12\\D3D12Core.dll yok.", "Runtimes downloaded but D3D12\\D3D12Core.dll is missing."));
    }
    Ok(())
}

/// get-runtimes.ps1 `Get-Command curl.exe`'nin tek sonuç vereceğini varsayar; PATH'te iki curl.exe varsa (Windows'unki
/// ve Git'inki) iki yolu birleştirip "komut bulunamadı" ile durur (09.12 denendi). PATH'ten ikinci ve sonraki curl.exe
/// klasörleri çıkarılır; ilki (genelde System32) kalır.
fn tek_curl_path(path: &str, curl_var: impl Fn(&str) -> bool) -> String {
    let mut goruldu = false;
    path.split(';')
        .filter(|d| {
            if d.trim().is_empty() || !curl_var(d) {
                return true;
            }
            let ilk = !goruldu;
            goruldu = true;
            ilk
        })
        .collect::<Vec<_>>()
        .join(";")
}

/// exe'nin okuduğu LARP_* değişkenleri (exe'deki metinlerden; yol + değişme zamanına göre önbellekli).
pub fn exe_degiskenleri(exe: &Path) -> HashSet<String> {
    static ONBELLEK: Mutex<Option<(PathBuf, Option<std::time::SystemTime>, HashSet<String>)>> = Mutex::new(None);
    let zaman = fs::metadata(exe).and_then(|m| m.modified()).ok();
    let mut o = ONBELLEK.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((y, z, v)) = o.as_ref() {
        if y == exe && *z == zaman {
            return v.clone();
        }
    }
    let mut v = HashSet::new();
    if let Ok(b) = fs::read(exe) {
        let mut i = 0;
        while let Some(j) = b[i..].windows(5).position(|w| w == b"LARP_").map(|j| i + j) {
            let son = b[j..].iter().position(|c| !(c.is_ascii_uppercase() || c.is_ascii_digit() || *c == b'_')).map_or(b.len(), |k| j + k);
            if son - j > 5 {
                v.insert(String::from_utf8_lossy(&b[j..son]).into_owned());
            }
            i = son.max(j + 5);
        }
    }
    *o = Some((exe.to_path_buf(), zaman, v.clone()));
    v
}

/// Başlatıcının oyun içi tema değişkeni (`overlay_theme_env`): "ön_ayar;anahtar=renk;…".
fn tema(cfg: &serde_json::Value) -> String {
    let t = cfg.get("theme");
    let mut v = vec![t.and_then(|t| t.get("preset")).and_then(|p| p.as_str()).unwrap_or("ember").to_string()];
    if let Some(r) = t.and_then(|t| t.get("colors")).and_then(|c| c.as_object()) {
        for (k, d) in r {
            if let Some(d) = d.as_str() {
                v.push(format!("{k}={d}"));
            }
        }
    }
    v.join(";")
}

/// VODKA başlatıcısının `prepare_command`'i (0.6.3) MFG Unlocker açıkken `RTX40MFG-UI.ini`'ye
/// `[Overlay] FirstLaunchMenuShown=1` yazar: Unlocker ilk açılışta menüsünü oyunun üstünde açmaz,
/// kullanıcı kendi kısayoluyla açar. Rampa doğrudan `vodka.exe` açtığı için bunu kendisi yapar.
fn mfg_ilk_menu_kapat(dir: &Path) {
    let yol = dir.join("RTX40MFG-UI.ini");
    let metin = fs::read_to_string(&yol).unwrap_or_default();
    let mut satirlar: Vec<String> = metin.lines().map(str::to_owned).collect();
    let mut bolum = String::new();
    let mut ekle = None;
    for (i, s) in satirlar.iter().enumerate() {
        let t = s.trim();
        if t.starts_with('[') {
            bolum = t.to_ascii_lowercase();
            continue;
        }
        if bolum == "[overlay]" {
            if let Some((k, v)) = t.split_once('=') {
                if k.trim().eq_ignore_ascii_case("FirstLaunchMenuShown") {
                    if v.trim() == "1" {
                        return;
                    }
                    satirlar[i] = "FirstLaunchMenuShown=1".into();
                    let _ = fs::write(&yol, satirlar.join("\r\n") + "\r\n");
                    return;
                }
            }
            ekle = Some(i + 1);
        }
    }
    match ekle {
        Some(i) => satirlar.insert(i, "FirstLaunchMenuShown=1".into()),
        None => {
            if satirlar.last().is_some_and(|s| !s.trim().is_empty()) {
                satirlar.push(String::new());
            }
            satirlar.push("[Overlay]".into());
            satirlar.push("FirstLaunchMenuShown=1".into());
        }
    }
    let _ = fs::write(&yol, satirlar.join("\r\n") + "\r\n");
}

/// VODKA başlatıcısının Play'de verdiği ortam (`prepare_command`, v0.5.1 ile satır satır karşılaştırıldı 10.12).
pub fn baslatici_ortami(dir: &Path, cfg: &serde_json::Value) -> Vec<(String, String)> {
    let yol = |q: &Path| q.display().to_string();
    let oyun = oyun_dir(dir);
    let o = oyun.as_deref();
    let mut v: Vec<(String, String)> = vec![("LARP_LOG".into(), "info".into()), ("NO_COLOR".into(), "1".into())];
    if let Some(g) = o {
        v.push(("LARP_GAME_DIR".into(), yol(g)));
    }
    v.push(("LARP_CACHE_DIR".into(), yol(&cache_dir(dir))));
    let sr = yol_al(cfg, "shaderReplace").filter(|p| p.is_dir()).unwrap_or_else(|| dir.join("shader-replace"));
    v.push(("LARP_SHADER_REPLACE".into(), yol(&sr)));
    v.push(("LARP_DATA_DIR".into(), yol(&data_dir(dir))));
    let dlss = runtime_dir(dir, o, "dlss", "nvngx_dlss.dll").unwrap_or_else(|| dir.join("dlss"));
    let fsr = runtime_dir(dir, o, "fsr", "amd_fidelityfx_loader_dx12.dll").unwrap_or_else(|| dir.join("fsr"));
    let sl = runtime_dir(dir, o, "streamline", "sl.interposer.dll");
    // 0.5.0: Intel XeSS (SR + FG) runtime'ı
    let xess = runtime_dir(dir, o, "xess", "libxess.dll")
        .or_else(|| runtime_dir(dir, o, "xess", "libxess_fg.dll"))
        .unwrap_or_else(|| dir.join("xess"));
    v.push(("LARP_DLSS_PATH".into(), yol(&dlss)));
    v.push(("LARP_FSR_PATH".into(), yol(&fsr)));
    v.push(("LARP_XESS_PATH".into(), yol(&xess)));
    if let Some(s) = &sl {
        v.push(("LARP_STREAMLINE_DIR".into(), yol(s)));
    }
    // tuşlar: başlatıcıda seçilen dosya, yoksa oyun klasöründeki bindings.ini (başlatıcı yoksa varsayılanını yazar;
    // Rampa oyun klasörüne dosya yazmaz, yoksa vermez: VODKA kendi varsayılan düzenini kullanır)
    if let Some(b) = yol_al(cfg, "bindings").or_else(|| o.map(|g| g.join("bindings.ini")).filter(|b| b.is_file())) {
        v.push(("LARP_MNK_BINDINGS".into(), yol(&b)));
    }
    v.push(("LARP_OVERLAY_THEME".into(), tema(cfg)));
    // 0.5.0: oyun içinde kare üretici XeSS ve 2x-4x seçiliyse MFG Unlocker yerine XeSS FG (başlatıcı da böyle yapar)
    let oyun_ayari = data_dir(dir).join("7952987A").join("settings.ini");
    let xess_fg = crate::grafik::deger(&oyun_ayari, "frame_generator").eq_ignore_ascii_case("xess")
        .then(|| match crate::grafik::deger(&oyun_ayari, "frame_generation").to_ascii_lowercase().as_str() {
            "2x" => Some("2"),
            // 0.5.2: XeSS FG NVIDIA/AMD'de yalnız 2x (3x/4x Intel Arc ister); başlatıcı 2x'e indirir
            "3x" if intel_kart() => Some("3"),
            "4x" if intel_kart() => Some("4"),
            "3x" | "4x" => Some("2"),
            _ => None,
        })
        .flatten();
    if let Some(n) = xess_fg {
        v.push(("LARP_XESS_FG".into(), n.into()));
    } else if evet(cfg, "useMfgUnlocker", true) && sl.is_some() {
        let elle = secenek(cfg, "mfgUnlocker").and_then(|p| p.as_str()).filter(|s| !s.is_empty()).map(PathBuf::from);
        let mfg = elle.or_else(|| {
            std::iter::once(dir.join("mfg").join("MFGUnlocker.dll"))
                .chain(o.map(|g| g.join("bin").join("mfg").join("MFGUnlocker.dll")))
                .find(|f| f.is_file())
        });
        if let Some(m) = mfg {
            v.push(("LARP_MFG_UNLOCKER".into(), yol(&m)));
            // VODKA 0.6.3 launcher'ı gibi: Unlocker ilk açılış menüsünü oyunun üstünde açmasın
            mfg_ilk_menu_kapat(dir);
        }
    }
    let res = metin(cfg, "resolution", "default");
    if res != "default" {
        v.push(("LARP_RESOLUTION".into(), res));
    }
    let preset = metin(cfg, "dlssPreset", "default");
    if preset != "default" {
        v.push(("LARP_DLSS_PRESET".into(), preset));
    }
    let int8 = metin(cfg, "dlssInt8", "off");
    if int8 != "off" {
        let d = runtime_dir(dir, o, "dlss-int8", "dlssg_sm86.dll").unwrap_or_else(|| dir.join("dlss-int8"));
        v.push(("LARP_DLSS_INT8".into(), int8));
        v.push(("LARP_DLSS_INT8_DIR".into(), yol(&d)));
    }
    let sahip: Vec<&str> = [(evet(cfg, "ultimateEdition", false), "9PN4LLBR8RCH"), (evet(cfg, "viceCityPack", false), "9PLVSSH8849X")]
        .into_iter()
        .filter_map(|(var, id)| var.then_some(id))
        .collect();
    if !sahip.is_empty() {
        v.push(("LARP_OWNED".into(), sahip.join(",")));
    }
    // 0.5.2: "off" bozuktu, başlatıcı kaldırdı ve eski "off" ayarını hardware'e çevirir
    let rt = metin(cfg, "rt", "hardware");
    v.push(("LARP_RT".into(), if rt == "off" { "hardware".into() } else { rt }));
    // 0.5.0: başlatıcı 5-8'e sıkıştırır (eski ayardaki 4 ya da 16 sessizce 5'e düşüyordu)
    let isci = secenek(cfg, "subrenderWorkers").and_then(|v| v.as_u64()).unwrap_or(8).clamp(5, 8);
    v.push(("LARP_SUBRENDER_WORKERS".into(), isci.to_string()));
    v.push(("LARP_LAZY_PIPELINES".into(), if evet(cfg, "lazyPipelines", false) { "1" } else { "0" }.into()));
    v.push(("LARP_PERF_OVERLAY".into(), if evet(cfg, "perfOverlay", false) { "1" } else { "0" }.into()));
    v.push(("LARP_ULTRAWIDE".into(), if evet(cfg, "ultrawide", false) { "1" } else { "0" }.into()));
    if !evet(cfg, "allowTearing", true) {
        v.push(("LARP_NO_TEARING".into(), "1".into()));
    }
    // 0.5.2: VSync anahtarı ve deneysel dinamik hava düzeltmesi (ikisi de varsayılan kapalı)
    if evet(cfg, "vsync", false) {
        v.push(("LARP_VSYNC".into(), "1".into()));
    }
    // 0.5.3: Settings → Advanced "Async Compute Queue" (varsayılan açık); kapalıyken LARP_ASYNC_COMPUTE=0
    if !evet(cfg, "asyncCompute", true) {
        v.push(("LARP_ASYNC_COMPUTE".into(), "0".into()));
    }
    if evet(cfg, "weatherFix", false) {
        v.push(("LARP_WEATHER_FIX".into(), "1".into()));
    }
    // DualSense (0.4.14): açıkken verilmez, yalnız PlayStation kolu takılıyken devreye girer
    if !evet(cfg, "dsTriggers", true) {
        v.push(("LARP_DS_TRIGGERS".into(), "0".into()));
    }
    if !evet(cfg, "dsHaptics", true) {
        v.push(("LARP_DS_HAPTICS".into(), "0".into()));
    }
    let guc = metin(cfg, "dsTriggerStrength", "strong");
    if matches!(guc.as_str(), "strong" | "medium" | "weak" | "off") {
        v.push(("LARP_DS_TRIGGER_STRENGTH".into(), guc));
    }
    let isik = metin(cfg, "dsLightbar", "dynamic");
    if isik != "dynamic" && !isik.is_empty() {
        v.push(("LARP_DS_LIGHTBAR".into(), isik));
    }
    if let Some(b) = sayi(cfg, "mipBias") {
        v.push(("LARP_MIP_BIAS".into(), b));
    }
    if let Some(g) = sayi(cfg, "dstorageCacheGb") {
        v.push(("LARP_DSTORAGE_CACHE_GB".into(), g));
    }
    // 0.5.5 (process.rs prepare_command): Settings → Graphics "Hide Compiling Pipelines Banner", Advanced "Texture
    // Retention Cache Budget (MiB)", Game & Paths "Game Language" ("auto" verilmez: oyun Windows'un dilini okur, önceki
    // sürümlerdeki gibi; başlatıcı listede olmayan dili açılışta "auto"ya çevirir)
    if evet(cfg, "hidePipelineBanner", false) {
        v.push(("LARP_HIDE_PIPELINE_BANNER".into(), "1".into()));
    }
    if let Some(m) = sayi(cfg, "keptMipsMb") {
        v.push(("LARP_KEPT_MIPS_MB".into(), m));
    }
    let dil = metin(cfg, "gameLanguage", "auto");
    if OYUN_DILLERI.contains(&dil.as_str()) && dil != "auto" {
        v.push(("LARP_GAME_LANGUAGE".into(), dil));
    }
    v
}

/// VODKA 0.5.5 başlatıcısının `SUPPORTED_GAME_LANGUAGES`'i (config.rs).
const OYUN_DILLERI: &[&str] = &[
    "auto", "en-US", "fr-FR", "de-DE", "it-IT", "es-ES", "es-MX", "pt-BR", "pt-PT", "ru-RU", "pl-PL", "ko-KR", "zh-CN", "zh-TW",
];

/// Başlatıcının `run` argümanları; konsol ve intro Rampa'daki seçimden.
pub fn argumanlar(oyun: &Path, cfg: &serde_json::Value, series_x: bool, intro: bool) -> Vec<String> {
    let mut v = vec!["run".to_string(), oyun.join("game_scarlett_master.exe").display().to_string(), "--execute".into(),
                     "--console".into(), if series_x { "series-x" } else { "series-s" }.into()];
    for (bayrak, ad) in [("--stream-budget", "streamBudget"), ("--card-budget", "cardBudget")] {
        if let Some(n) = sayi(cfg, ad) {
            v.extend([bayrak.to_string(), n]);
        }
    }
    v.push("--".into());
    if !intro {
        v.push("-skipToIIS".into());
    }
    v
}

/// Oyunun ortamı: başlatıcınınki + Rampa'da açıkça seçilenler. Rampa'nın değişkenlerinden VODKA'nın exe'sinde
/// olmayanlar ve VODKA'nın kendi ayarıyla çakışanlar (tuş simgeleri: settings.ini `prompts`) verilmez.
pub fn ortam(dir: &Path, rampa: Vec<(String, String)>) -> Vec<(String, String)> {
    let cfg = ayar(dir);
    let mut v = baslatici_ortami(dir, &cfg);
    let bilinen = exe_degiskenleri(&dir.join(EXE));
    for (k, d) in rampa {
        if k == "LARP_PROMPTS" || !bilinen.contains(&k) {
            continue;
        }
        v.retain(|(a, _)| a != &k);
        v.push((k, d));
    }
    v
}

#[cfg(test)]
mod test {
    use super::*;

    /// Oyunu açmadan bağlama denemesi (`run` --execute'suz): Rampa'nın ortamıyla VODKA oyunu hazırlayıp bağlıyor mu.
    /// `RAMPA_VODKA_DENEME=<VODKA> RAMPA_VODKA_OYUN=<oyun> cargo test -- --ignored gercek_baglama`
    #[test]
    #[ignore]
    fn gercek_baglama() {
        let d = PathBuf::from(std::env::var("RAMPA_VODKA_DENEME").expect("RAMPA_VODKA_DENEME"));
        let oyun = PathBuf::from(std::env::var("RAMPA_VODKA_OYUN").expect("RAMPA_VODKA_OYUN"));
        oyun_yaz(&d, &oyun).unwrap();
        let mut a = argumanlar(&oyun, &ayar(&d), false, true);
        a.retain(|x| x != "--execute");
        let o = std::process::Command::new(d.join(EXE)).args(&a).current_dir(&d).envs(ortam(&d, vec![])).output().unwrap();
        let m = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
        let son: Vec<&str> = m.lines().rev().take(15).collect();
        println!("{}", son.into_iter().rev().collect::<Vec<_>>().join("
"));
        assert!(o.status.success(), "çıkış {:?}", o.status.code());
    }

    /// Gerçek indirme (ağ, ~300 MB): `RAMPA_VODKA_DENEME=<VODKA klasörü> cargo test -- --ignored gercek_runtime`
    #[test]
    #[ignore]
    fn gercek_runtime() {
        let d = PathBuf::from(std::env::var("RAMPA_VODKA_DENEME").expect("RAMPA_VODKA_DENEME"));
        runtime_kur(&d).unwrap();
        // devral: yeni klasöre kopyalanınca betik indirmeden "already verified" geçer
        let y = d.with_file_name(format!("{}-devral", d.file_name().unwrap().to_string_lossy()));
        let _ = fs::remove_dir_all(&y);
        fs::create_dir_all(y.join("scripts")).unwrap();
        fs::copy(d.join("scripts").join("get-runtimes.ps1"), y.join("scripts").join("get-runtimes.ps1")).unwrap();
        fs::copy(d.join(EXE), y.join(EXE)).ok();
        assert!(runtime_devral(&d, &y) >= 6 || !klasoru(&d));
        let adimlar = std::sync::Mutex::new(Vec::<String>::new());
        let bas = std::time::Instant::now();
        runtime_kur_ilerleme(&y, None, &["DLSSRR"], |a: &str| adimlar.lock().unwrap().push(a.to_string()), || false).unwrap();
        println!("devral sonrası {} sn, inen: {:?}", bas.elapsed().as_secs(), adimlar.lock().unwrap());
        let _ = fs::remove_dir_all(&y);
        assert!(eksik_runtimeler(&d).is_empty(), "{:?}", eksik_runtimeler(&d));
    }

    #[test]
    fn path_tek_curl() {
        let p = tek_curl_path(r"C:\Windows\system32;C:\Git\mingw64\bin;C:\Tools;C:\Git\usr\bin", |d| d.contains("system32") || d.contains("Git"));
        assert_eq!(p, r"C:\Windows\system32;C:\Tools");
    }

    #[test]
    fn changelog_surumu() {
        assert_eq!(changelog_surum("# Changelog\n\n## 0.4.6 – Live Mid-Game KBM\n\n## 0.4.5 – x").as_deref(), Some("v0.4.6"));
        assert_eq!(changelog_surum("## v0.5.0-rc1 (12.12)").as_deref(), Some("v0.5.0-rc1"));
        assert_eq!(changelog_surum("## Unreleased\n## 0.3.0").as_deref(), Some("v0.3.0"));
        assert_eq!(changelog_surum("yok"), None);
    }

    #[test]
    fn mfg_ilk_menu_kapat_ekler_ve_korur() {
        let d = std::env::temp_dir().join(format!("rampa-vodka-mfg-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let yol = d.join("RTX40MFG-UI.ini");
        mfg_ilk_menu_kapat(&d);
        let m = fs::read_to_string(&yol).unwrap();
        assert!(m.contains("[Overlay]") && m.contains("FirstLaunchMenuShown=1"), "{m}");
        fs::write(&yol, "[Overlay]\r\nLayoutScale=2\r\n[Diagnostics]\r\nLogging=0\r\n").unwrap();
        mfg_ilk_menu_kapat(&d);
        let m = fs::read_to_string(&yol).unwrap();
        assert!(
            m.contains("LayoutScale=2") && m.contains("FirstLaunchMenuShown=1") && m.contains("[Diagnostics]") && m.contains("Logging=0"),
            "{m}"
        );
        let once = m.clone();
        mfg_ilk_menu_kapat(&d);
        assert_eq!(fs::read_to_string(&yol).unwrap(), once, "zaten işaretliyse dokunmaz");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn baslaticinin_ortami_ve_argumanlari() {
        let kok = std::env::temp_dir().join(format!("rampa-test-vodka-{}", std::process::id()));
        let paket = kok.join("vodka");
        let oyun = kok.join("oyun");
        let ev = kok.join("ev");
        for d in [&paket.join("shader-replace"), &paket.join("streamline"), &paket.join("mfg"), &oyun, &ev] {
            fs::create_dir_all(d).unwrap();
        }
        fs::write(paket.join(EXE), b"MZ LARP_DEPTH_OF_FIELD\0LARP_DISPLAY_MODE\0LARP_PROMPTS\0").unwrap();
        fs::write(paket.join("streamline").join("sl.interposer.dll"), b"MZ").unwrap();
        fs::write(paket.join("mfg").join("MFGUnlocker.dll"), b"MZ").unwrap();
        fs::write(oyun.join("game_scarlett_master.exe"), b"MZ").unwrap();
        assert!(klasoru(&paket));
        // başlatıcı ayarı (camelCase, launcher-config.json)
        let cfg = serde_json::json!({
            "paths": { "gameDir": oyun.display().to_string(), "dataDir": "", "cacheDir": "" },
            "launch": { "console": "series-s", "resolution": "2560x1440", "rt": "software", "subrenderWorkers": 6,
                        "lazyPipelines": true, "streamBudget": 3000, "viceCityPack": true, "useMfgUnlocker": true },
            "theme": { "preset": "ember", "colors": {} }
        });
        fs::write(ev.join("launcher-config.json"), serde_json::to_vec(&cfg).unwrap()).unwrap();
        std::env::set_var("RAMPA_VODKA_EV", &ev);
        let v = baslatici_ortami(&paket, &ayar(&paket));
        let bul = |k: &str| v.iter().find(|(a, _)| a == k).map(|(_, d)| d.clone());
        assert_eq!(bul("LARP_LOG").as_deref(), Some("info"));
        assert_eq!(bul("LARP_GAME_DIR"), Some(oyun.display().to_string()));
        assert_eq!(bul("LARP_SHADER_REPLACE"), Some(paket.join("shader-replace").display().to_string()));
        assert_eq!(bul("LARP_DATA_DIR"), Some(ev.join("data").display().to_string()), "oyun klasöründe data yok: başlatıcınınki");
        assert_eq!(bul("LARP_CACHE_DIR"), Some(ev.join("cache").display().to_string()));
        assert_eq!(bul("LARP_STREAMLINE_DIR"), Some(paket.join("streamline").display().to_string()));
        assert_eq!(bul("LARP_MFG_UNLOCKER"), Some(paket.join("mfg").join("MFGUnlocker.dll").display().to_string()));
        assert_eq!(bul("LARP_RESOLUTION").as_deref(), Some("2560x1440"));
        assert_eq!(bul("LARP_RT").as_deref(), Some("software"));
        assert_eq!(bul("LARP_SUBRENDER_WORKERS").as_deref(), Some("6"));
        assert_eq!(bul("LARP_LAZY_PIPELINES").as_deref(), Some("1"));
        assert_eq!(bul("LARP_OWNED").as_deref(), Some("9PLVSSH8849X"));
        assert_eq!(bul("LARP_OVERLAY_THEME").as_deref(), Some("ember"));
        assert_eq!(bul("LARP_MNK_BINDINGS"), None, "oyun klasöründe bindings.ini yok: verilmez, yazılmaz");
        assert!(!oyun.join("bindings.ini").exists());
        // 0.5.x: XeSS yolu her zaman, ultrawide/tearing/DualSense varsayılanları başlatıcıyla aynı
        assert_eq!(bul("LARP_XESS_PATH"), Some(paket.join("xess").display().to_string()));
        assert_eq!(bul("LARP_ULTRAWIDE").as_deref(), Some("0"));
        assert_eq!(bul("LARP_NO_TEARING"), None);
        assert_eq!(bul("LARP_DS_TRIGGERS"), None);
        assert_eq!(bul("LARP_DS_TRIGGER_STRENGTH").as_deref(), Some("strong"));
        assert_eq!(bul("LARP_DS_LIGHTBAR"), None);
        assert_eq!(bul("LARP_XESS_FG"), None);
        // oyun içinde XeSS 3x seçilince MFG Unlocker yerine XeSS FG; tearing kapalı, işçi 16 -> 8, kol ayarları
        let ini = ev.join("data").join("7952987A");
        fs::create_dir_all(&ini).unwrap();
        fs::write(ini.join("settings.ini"), "[picture]\r\nframe_generator = xess\r\nframe_generation = 3x\r\n").unwrap();
        let mut cfg2 = cfg.clone();
        let l = cfg2["launch"].as_object_mut().unwrap();
        for (k, d) in [("allowTearing", serde_json::json!(false)), ("subrenderWorkers", serde_json::json!(16)), ("ultrawide", serde_json::json!(true)),
                       ("dsTriggers", serde_json::json!(false)), ("dsHaptics", serde_json::json!(false)), ("dsLightbar", serde_json::json!("off")),
                       ("dsTriggerStrength", serde_json::json!("weak")), ("vsync", serde_json::json!(true)), ("weatherFix", serde_json::json!(true)), ("asyncCompute", serde_json::json!(false)),
                       ("rt", serde_json::json!("off")), ("hidePipelineBanner", serde_json::json!(true)), ("keptMipsMb", serde_json::json!(1024)),
                       ("gameLanguage", serde_json::json!("de-DE"))] {
            l.insert(k.into(), d);
        }
        let v2 = baslatici_ortami(&paket, &cfg2);
        let bul2 = |k: &str| v2.iter().find(|(a, _)| a == k).map(|(_, d)| d.clone());
        // 0.5.2: XeSS FG 3x/4x yalnız Intel Arc'ta; başka kartta 2x
        assert_eq!(bul2("LARP_XESS_FG").as_deref(), Some(if intel_kart() { "3" } else { "2" }));
        assert_eq!(bul2("LARP_VSYNC").as_deref(), Some("1"));
        assert_eq!(bul2("LARP_WEATHER_FIX").as_deref(), Some("1"));
        assert_eq!(bul2("LARP_ASYNC_COMPUTE").as_deref(), Some("0"), "0.5.3 Async Compute kapalı");
        assert_eq!(bul2("LARP_RT").as_deref(), Some("hardware"), "eski rt=off hardware olur");
        assert_eq!(bul("LARP_VSYNC"), None);
        assert_eq!(bul("LARP_WEATHER_FIX"), None);
        assert_eq!(bul("LARP_ASYNC_COMPUTE"), None, "varsayılan açık: verilmez");
        assert_eq!(bul2("LARP_HIDE_PIPELINE_BANNER").as_deref(), Some("1"));
        assert_eq!(bul2("LARP_KEPT_MIPS_MB").as_deref(), Some("1024"));
        assert_eq!(bul2("LARP_GAME_LANGUAGE").as_deref(), Some("de-DE"));
        for k in ["LARP_HIDE_PIPELINE_BANNER", "LARP_KEPT_MIPS_MB", "LARP_GAME_LANGUAGE"] {
            assert_eq!(bul(k), None, "0.5.5 varsayılanında {k} verilmez");
        }
        assert_eq!(bul2("LARP_MFG_UNLOCKER"), None, "XeSS FG varken MFG Unlocker verilmez");
        assert_eq!(bul2("LARP_NO_TEARING").as_deref(), Some("1"));
        assert_eq!(bul2("LARP_SUBRENDER_WORKERS").as_deref(), Some("8"));
        assert_eq!(bul2("LARP_ULTRAWIDE").as_deref(), Some("1"));
        assert_eq!(bul2("LARP_DS_TRIGGERS").as_deref(), Some("0"));
        assert_eq!(bul2("LARP_DS_HAPTICS").as_deref(), Some("0"));
        assert_eq!(bul2("LARP_DS_TRIGGER_STRENGTH").as_deref(), Some("weak"));
        assert_eq!(bul2("LARP_DS_LIGHTBAR").as_deref(), Some("off"));
        fs::remove_dir_all(ev.join("data")).unwrap();
        // 10.12: başlatıcı yanlış oyun klasörü + boş AppData kayıt klasörü yazınca oyunun data\'sı kalır, ayar onarılır
        let oyun_kayit = oyun.join("data").join("7952987A").join("saves").join("p").join("t");
        fs::create_dir_all(&oyun_kayit).unwrap();
        fs::write(oyun_kayit.join("SARC0"), b"x").unwrap();
        fs::write(oyun.join("appdata0.rpf"), b"x").unwrap();
        oyun_yaz(&paket, &oyun).unwrap();
        let yanlis = serde_json::json!({ "paths": { "gameDir": kok.display().to_string(), "dataDir": ev.join("data").display().to_string() },
                                         "launch": { "subrenderWorkers": 7 } });
        fs::write(ev.join("launcher-config.json"), serde_json::to_vec(&yanlis).unwrap()).unwrap();
        assert_eq!(data_dir(&paket), oyun.join("data"), "geçersiz başlatıcı ayarındaki boş kayıt klasörü kullanılmaz");
        assert!(baslatici_ayarini_onar(&paket));
        let duz = ayar(&paket);
        assert_eq!(yol_al(&duz, "gameDir"), Some(oyun.clone()));
        assert_eq!(yol_al(&duz, "dataDir"), Some(oyun.join("data")));
        assert_eq!(duz["launch"]["subrenderWorkers"], 7, "öteki alanlar aynen kalır");
        assert!(!baslatici_ayarini_onar(&paket), "doğruysa dokunulmaz");
        // geçerli ayarda kayıtlı başka klasör seçilmişse o kalır
        let baska = kok.join("baska");
        fs::create_dir_all(baska.join("7952987A").join("saves").join("p").join("t")).unwrap();
        fs::write(baska.join("7952987A").join("saves").join("p").join("t").join("SARC1"), b"x").unwrap();
        let secili = serde_json::json!({ "paths": { "gameDir": oyun.display().to_string(), "dataDir": baska.display().to_string() } });
        fs::write(ev.join("launcher-config.json"), serde_json::to_vec(&secili).unwrap()).unwrap();
        assert_eq!(data_dir(&paket), baska);
        let _ = fs::remove_file(rampa_oyun_dosyasi(&paket).unwrap());
        fs::remove_file(ev.join("launcher-config.json")).unwrap();
        fs::write(ev.join("launcher-config.json"), serde_json::to_vec(&cfg).unwrap()).unwrap();
        let a = argumanlar(&oyun, &ayar(&paket), true, false);
        assert_eq!(&a[2..5], ["--execute", "--console", "series-x"]);
        assert!(a.windows(2).any(|w| w == ["--stream-budget", "3000"]));
        assert_eq!(a.last().map(String::as_str), Some("-skipToIIS"));
        // Rampa'nın değişkenleri: exe'de olanlar geçer, tuş simgesi ve exe'de olmayanlar geçmez
        let o = ortam(&paket, vec![("LARP_DEPTH_OF_FIELD".into(), "0".into()), ("LARP_PROMPTS".into(), "keyboard".into()),
                                   ("LARP_PRELOAD_THREADS".into(), "6".into()), ("LARP_RT".into(), "off".into())]);
        let ob = |k: &str| o.iter().filter(|(a, _)| a == k).map(|(_, d)| d.as_str()).collect::<Vec<_>>();
        assert_eq!(ob("LARP_DEPTH_OF_FIELD"), ["0"]);
        assert!(ob("LARP_PROMPTS").is_empty() && ob("LARP_PRELOAD_THREADS").is_empty());
        assert_eq!(ob("LARP_RT"), ["software"], "exe'de olmayan Rampa değişkeni başlatıcınınkini ezmez");
        // başlatıcı hiç açılmadıysa varsayılanlar
        fs::remove_file(ev.join("launcher-config.json")).unwrap();
        let v = baslatici_ortami(&paket, &ayar(&paket));
        let bul = |k: &str| v.iter().find(|(a, _)| a == k).map(|(_, d)| d.clone());
        assert_eq!(bul("LARP_RT").as_deref(), Some("hardware"));
        assert_eq!(bul("LARP_SUBRENDER_WORKERS").as_deref(), Some("8"));
        assert_eq!(bul("LARP_GAME_DIR"), None);
        std::env::remove_var("RAMPA_VODKA_EV");
        let _ = fs::remove_dir_all(&kok);
    }
}

#[cfg(test)]
#[test]
#[ignore]
fn gercek_data_dir() {
    let Some(d) = std::env::var_os("RAMPA_TEST_BIN").map(PathBuf::from) else { return };
    println!("oyun={:?} data={:?} gecerli={}", oyun_dir(&d), data_dir(&d), baslatici_oyunu_gecerli(&ayar(&d)));
}
