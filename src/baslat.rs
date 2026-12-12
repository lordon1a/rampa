//! Oyunu Rampa'nın kendisi başlatır. larp için paketin bin\launch.ps1'inin yaptığının aynısı (v1.1.6'dan
//! okundu): LARP_* değişkenlerini temizler, kendininkileri koyar, `larp.exe run "<oyun>" --execute
//! --console series-s|series-x [--stream-budget N] -- [-skipToIIS]` çalıştırır, çıktıyı logs\play.log(.err)'e yazar,
//! oyun kapanınca .err'i play.log'a ekler. Fark: bizim klavye/fare düzenimiz (1:1 fare kamerası, oyunda
//! klavye tuş simgeleri) her kullanıcıda varsayılan olarak gelir.
//! Başka bir port seçildiyse yalnız onun exe'si, verilen argümanlarla başlatılır.

use crate::ayar::Ayar;
use crate::larp::Paket;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

/// options.ini: `anahtar = değer`, `;` ya da `#` yorum. Geçersiz değer → varsayılan (launch.ps1 durur;
/// biz oyunu açar, uyarıyı loga yazarız).
pub struct Secenekler {
    pub kare_hizi: String,
    pub akis_butcesi: String,
    /// larp v1.2.3-amd.2+: options.ini `fsr_fg_version = 3.1` → `LARP_FSR_FG_VERSION`
    pub fsr_fg_surum: String,
    /// SAS-CNF: options.ini `phone_apps = on|off` (off → `SAS_PHONE_APPS=0`)
    pub telefon_uyg: String,
    // Gimzzy paketinin fazladan seçenekleri (resmi larp'ta yok, okunmaz da yazılmaz da)
    pub kayit_is: String,
    pub klavye: String,
    pub shader_bekle: String,
    pub isin: String,
    pub grafik: String,
    pub ayrintili_log: String,
}

pub fn secenekler(paket_dir: &Path) -> Secenekler {
    let mut s = Secenekler {
        kare_hizi: "60".into(),
        akis_butcesi: "default".into(),
        fsr_fg_surum: "default".into(),
        telefon_uyg: "on".into(),
        kayit_is: "default".into(),
        klavye: "on".into(),
        shader_bekle: "full".into(),
        isin: "full".into(),
        grafik: "default".into(),
        ayrintili_log: "off".into(),
    };
    if let Ok(m) = fs::read_to_string(paket_dir.join("options.ini")) {
        for l in m.lines() {
            let t = l.split(|c| c == ';' || c == '#').next().unwrap_or("").trim();
            let Some((k, v)) = t.split_once('=') else { continue };
            let v = v.trim().to_ascii_lowercase();
            match k.trim().to_ascii_lowercase().as_str() {
                "frame_rate" if ["30", "40", "60"].contains(&v.as_str()) => s.kare_hizi = v,
                "stream_budget" if v == "default" || (v.len() <= 7 && v.parse::<u32>().map_or(false, |n| n > 0)) => s.akis_butcesi = v,
                "fsr_fg_version"
                    if v == "default"
                        || (!v.is_empty()
                            && v.len() <= 16
                            && v.chars().all(|c| c.is_ascii_digit() || c == '.')
                            && v.chars().any(|c| c.is_ascii_digit())) =>
                {
                    s.fsr_fg_surum = v;
                }
                "recording_threads" if ["default", "5", "6", "7", "8"].contains(&v.as_str()) => s.kayit_is = v,
                "phone_apps" if ["on", "off"].contains(&v.as_str()) => s.telefon_uyg = v,
                "keyboard" if ["on", "off"].contains(&v.as_str()) => s.klavye = v,
                "shader_wait" if ["full", "skip"].contains(&v.as_str()) => s.shader_bekle = v,
                "ray_tracing" if ["full", "reduced", "off"].contains(&v.as_str()) => s.isin = v,
                "graphics" if ["default", "ultra"].contains(&v.as_str()) => s.grafik = v,
                "detailed_log" if ["on", "off"].contains(&v.as_str()) => s.ayrintili_log = v,
                _ => {}
            }
        }
    }
    s
}

/// options.ini'de tek bir anahtarı değiştirir (yorumlar korunur, yoksa sona eklenir).
pub fn secenek_yaz(paket_dir: &Path, anahtar: &str, deger: &str) -> std::io::Result<()> {
    let yol = paket_dir.join("options.ini");
    let m = fs::read_to_string(&yol).unwrap_or_default();
    let mut bulundu = false;
    let mut out = String::new();
    for l in m.split_inclusive('\n') {
        let govde = l.trim_end_matches(['\r', '\n']);
        let son = &l[govde.len()..];
        let bu = !govde.trim_start().starts_with([';', '#'])
            && govde.split_once('=').map_or(false, |(k, _)| k.trim().eq_ignore_ascii_case(anahtar));
        if bu && !bulundu {
            out.push_str(&format!("{anahtar} = {deger}"));
            bulundu = true;
        } else {
            out.push_str(govde);
        }
        out.push_str(son);
    }
    if !bulundu {
        if !out.is_empty() && !out.ends_with('\n') {
            out.push_str("\r\n");
        }
        out.push_str(&format!("{anahtar} = {deger}\r\n"));
    }
    crate::grafik::guvenli_yaz(&yol, out)
}

/// Rampa'nın larp'a verdiği ortam değişkenleri (ekranda da gösterilir; testli).
/// Ekran kartı RTX 40/50 mi (sistem kontrolü bitince main yazar).
pub static YENI_KART: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// İşlemci Intel Core Ultra (Arrow Lake / Meteor Lake) mı: Gimzzy V4 launch.ps1 8 yerine 5 kayıt işçisi verir.
pub static CORE_ULTRA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

struct ExeOzellik {
    kendi_simge: bool,
    key_icons: bool,
    key_icons_v4: bool,
    pipeline_threads: bool,
    pipeline_startup_wait: bool,
}

fn icerir(b: &[u8], iz: &[u8]) -> bool {
    !iz.is_empty() && b.windows(iz.len()).any(|w| w == iz)
}

fn exe_ozellik(exe: &Path) -> ExeOzellik {
    let Ok(b) = fs::read(exe) else {
        return ExeOzellik {
            kendi_simge: false,
            key_icons: false,
            key_icons_v4: false,
            pipeline_threads: false,
            pipeline_startup_wait: false,
        };
    };
    let ps_simge = icerir(&b, b"prompts: PlayStation symbols drawn into the icon movie");
    let tus_simge = icerir(&b, b"prompts: key caps drawn into the icon movie");
    ExeOzellik {
        kendi_simge: icerir(&b, b"Keyboard key caps") || (tus_simge && ps_simge),
        key_icons: icerir(&b, b"LARP_KEY_ICONS"),
        key_icons_v4: ps_simge,
        pipeline_threads: icerir(&b, b"LARP_PIPELINE_THREADS"),
        pipeline_startup_wait: icerir(&b, b"LARP_PIPELINE_STARTUP_WAIT"),
    }
}

fn gimzzy_simge_degeri(oz: &ExeOzellik, a: &Ayar) -> Option<&'static str> {
    if oz.key_icons_v4 {
        Some(match a.istem.as_str() {
            "keys" => "keyboard",
            "playstation" => "playstation",
            "xbox" => "off",
            _ if a.kol => "off",
            _ => "keyboard",
        })
    } else if !a.kol && a.istem == "keys" {
        Some("on")
    } else if a.kol || a.istem != "keys" {
        Some("off")
    } else {
        None
    }
}

/// Rampa resmi larp'a `LARP_MFG_UNLOCKER_DLL` ile dış bir MFG Unlocker DLL'i verecek mi (`larp_ortam`'daki dallar).
/// Veriyorsa larp o DLL'i yükledikten sonra `bin\winmm.dll`'i hiç yüklemez (larp-src `apps/larp/src/mods.rs`
/// `load_winmm`: `if larp_hle::mfg::external_loaded() { … return; }`), yani Türkçe yama devreye girmez.
pub fn dis_mfg_dll(bin: &Path) -> bool {
    let yeni = YENI_KART.load(std::sync::atomic::Ordering::Relaxed);
    crate::modlar::xemfg_aktif(bin) || (!yeni && crate::mfg::etkin(bin) && crate::mfg::streamline_var(bin))
}

pub fn larp_ortam(p: &Paket, a: &Ayar, s: &Secenekler) -> Vec<(String, String)> {
    let bin = p.bin();
    let yol = |q: PathBuf| q.display().to_string();
    // TrueKeys aktifse host kendi klavye simgelerini çizmez (çift simge olmasın); TrueKeys Xbox yuvalarına çizer.
    let truekeys = !a.kol && p.oyun_dir().as_deref().is_some_and(crate::modlar::truekeys_aktif);
    let mut v = vec![
        ("LARP_CACHE_DIR".to_string(), yol(p.cache_dir())),
        ("LARP_DATA_DIR".into(), yol(p.data_dir())),
        ("LARP_DLSS_PATH".into(), yol(bin.join("dlss"))),
        ("LARP_FSR_PATH".into(), yol(bin.join("fsr"))),
        ("LARP_DS_TRIGGERS".into(), "1".into()),
        ("LARP_TRAINER".into(), "1".into()),
        // oyunda hangi tuş simgeleri görünsün: kullanıcının seçimi (TrueKeys aktifken xbox verilir)
        ("LARP_PROMPTS".into(), if truekeys { "xbox".into() } else { a.istem.clone() }),
    ];
    if p.sas_cnf() && s.telefon_uyg == "off" {
        v.push(("SAS_PHONE_APPS".into(), "0".into()));
    }
    v.extend(crate::secenek::ortam(a));
    // Gimzzy eski larp tabanında RAM sınırı yok (16 GB'da 15 işçi): otomatikte ona dokunulmaz.
    // larp-dilih: ön derleme "her çekirdekte" yapılır, başlatıcısı bu değişkeni vermez: otomatikte verilmez.
    if (p.gimzzy_tabani() || p.dilih()) && a.ek.get("ek_derleyici").map_or(true, |x| x == "default") {
        v.retain(|(k, _)| k != "LARP_PRELOAD_THREADS");
    }
    if p.dilih() {
        return dilih_ortam(p, a, v, truekeys);
    }
    if p.gimzzy_tabani() {
        return gimzzy_ortam(p, a, s, v);
    }
    // larp v1.2.3-amd.2+: options.ini `fsr_fg_version` (ör. 3.1) ortam değişkenine aktarılır (Rampa'dan seçilmediyse)
    if s.fsr_fg_surum != "default" && !v.iter().any(|(k, _)| k == "LARP_FSR_FG_VERSION") {
        v.push(("LARP_FSR_FG_VERSION".into(), s.fsr_fg_surum.clone()));
    }
    // larp 1.1.10'dan beri 1:1 varsayılan: kapatmak için açıkça "stick" verilir; kol modunda tam gamepad
    if a.kol {
        v.push(("LARP_CONTROLS".into(), "pad".into()));
        v.push(("LARP_KEYBOARD_DRIVING".into(), "0".into()));
    } else {
        v.push(("LARP_MOUSE_CAMERA".into(), if a.fare_1e1 { "direct" } else { "stick" }.into()));
    }
    // MFG Unlocker (Rampa'nın ya da paketin): larp kendi mod yolundan yükler; kare üretimi NVIDIA Streamline
    // üstünden (mod onu ister). RTX 40/50'de larp 1.1.10+ kendi kilit açıcısını kullanır: dış DLL ve Streamline
    // verilirse larp onları seçer ve yerleşik yol devre dışı kalır → yalnız LARP_MFG_UNLOCKER=1.
    // Streamline DLL'leri kurulu değilse LARP_FG_BACKEND=ngx açıkça verilir ki menu_style.ini içindeki eski
    // `fg_backend = streamline` satırı DLSS kare üretimini sessizce kapatmasın.
    let yeni = YENI_KART.load(std::sync::atomic::Ordering::Relaxed);
    let sl_hazir = crate::mfg::streamline_var(&bin) || bin.join("dlss").join("sl.interposer.dll").is_file();
    if crate::modlar::eziogg_aktif(&bin) {
        // eziogg paketi: README'nin istediği LARP_MFG_UNLOCKER=1. Unlocker paketin bin\winmm.dll'i; larp onu
        // her açılışta zaten yükler, ayrı bir DLL yolu verilmez (Rampa'nın MFG kartı ikinci kopya olurdu).
        v.push(("LARP_MFG_UNLOCKER".into(), "1".into()));
        // Portun kendi XeSS FG'si kapalı: larp 1.3+/VODKA 0.6.3 `LARP_XESS_FG` yoksa settings.ini
        // `frame_generator = xess`e düşüyor; eziogg'un OptiScaler XeFG'siyle ikinci XeSS FG açılıp
        // 2 dakika sonra çöküyordu. Açıkça 0 ver (boş bırakmak yetmez).
        eziogg_xess_fg_kapat(&mut v);
        if !sl_hazir {
            v.push(("LARP_FG_BACKEND".into(), "ngx".into()));
        }
    } else if crate::modlar::xemfg_aktif(&bin) {
        // XeSS MFG Unlocker (2x–6x): AMD, Intel ve NVIDIA kartlarda çalışır.
        // LARP_FG_BACKEND açıkça verilir ki larp (apps/larp/src/mods.rs:233) Streamline yokken DLL'i reddetmesin.
        v.push(("LARP_MFG_UNLOCKER".into(), "1".into()));
        v.push(("LARP_MFG_UNLOCKER_DLL".into(), yol(crate::mfg::dll_yolu(&bin))));
        v.push(("LARP_FG_BACKEND".into(), if sl_hazir { "streamline" } else { "ngx" }.into()));
    } else if yeni && (crate::mfg::yerlesik(&bin) || crate::mfg::durum(&bin).kurulu) {
        v.push(("LARP_MFG_UNLOCKER".into(), "1".into()));
        v.push(("LARP_FG_BACKEND".into(), if sl_hazir { "streamline" } else { "ngx" }.into()));
    } else if !yeni && crate::mfg::durum(&bin).kurulu && crate::mfg::streamline_var(&bin) {
        v.push(("LARP_MFG_UNLOCKER".into(), "1".into()));
        v.push(("LARP_MFG_UNLOCKER_DLL".into(), yol(crate::mfg::dll_yolu(&bin))));
        v.push(("LARP_FG_BACKEND".into(), "streamline".into()));
    } else if crate::modlar::optiscaler_aktif(&bin) && !crate::helix::durum(&bin).kurulu {
        // OptiScaler (Rampa'nın ya da elle kurulmuş paket): larp v1.3.1 FRAME-GENERATION.md, kare üretimi Streamline'dan
        // gelir, OptiScaler DLSS-G'nin yerine cevap verir. Yanında MFG Unlocker (bin\winmm.dll) varsa F10 6x'e kadar
        // açılsın diye LARP_MFG_UNLOCKER=1 (yoksa larp DLL'i yükler ama çarpanı kartın verdiğinde tutar).
        if mfg_winmm(&bin) {
            v.push(("LARP_MFG_UNLOCKER".into(), "1".into()));
        }
        v.push(("LARP_FG_BACKEND".into(), if sl_hazir { "streamline" } else { "ngx" }.into()));
    } else if crate::helix::durum(&bin).kurulu || !sl_hazir {
        // HelixSR FG veya Streamline DLL'i yokken: NGX yolu zorlanır
        v.push(("LARP_FG_BACKEND".into(), "ngx".into()));
    } else if crate::mfg::streamline_var(&bin) {
        // NVIDIA Streamline SDK (bin\streamline\) kurulu: FG'nin saf FPS'te kalmaması için Streamline arka ucu
        v.push(("LARP_FG_BACKEND".into(), "streamline".into()));
    }
    v
}

/// larp-dilih: dilih başlatıcısının Play'de verdiği ortam (`launcher.ini`, bkz. `dilih::baslatici_ortami`), üstüne
/// Rampa'da oyuncunun açıkça seçtikleri (tuş simgeleri, ek seçenekler, kol/fare) ve Rampa'nın kurduğu modların
/// gerektirdikleri. Resmi larp'ın dalları (LARP_MOUSE_CAMERA, LARP_DS_TRIGGERS, Streamline'a zorlama) dilih'te
/// yok ya da dilih'in kendi ayarını ezerdi: verilmez.
fn dilih_ortam(p: &Paket, a: &Ayar, rampa: Vec<(String, String)>, truekeys: bool) -> Vec<(String, String)> {
    let bin = p.bin();
    let ini = crate::dilih::baslatici_ayar();
    let mut v = crate::dilih::baslatici_ortami(&ini);
    let koy = |v: &mut Vec<(String, String)>, k: &str, d: String| {
        v.retain(|(a, _)| a != k);
        v.push((k.to_string(), d));
    };
    for (k, d) in rampa {
        // Rampa aracıdır, dilih'in build'ine karışmaz (09.12 Yiğit): dilih başlatıcısının vermediği Rampa değişkenleri
        // verilmez. LARP_DS_TRIGGERS: tetikleri settings.ini `ds_triggers` yönetir; LARP_TRAINER: Rampa'nın eğiticisi;
        // LARP_PROMPTS: dilih'in kendi "Button prompts" ayarı (launcher.ini prompts, varsayılan otomatik)
        if !matches!(k.as_str(), "LARP_DS_TRIGGERS" | "LARP_TRAINER" | "LARP_PROMPTS") {
            koy(&mut v, &k, d);
        }
    }
    // dilih başlatıcısı varsayılanı kenarlıksız tam ekran (launcher `window=borderless`: pencere açılınca Alt+Enter);
    // Rampa'da ekran modu açıkça seçilmediyse aynısı larp'ın kendi değişkeniyle
    if !v.iter().any(|(k, _)| k == "LARP_DISPLAY_MODE") && ini.get("window").map(String::as_str) != Some("window") {
        koy(&mut v, "LARP_DISPLAY_MODE", "borderless".into());
    }
    koy(&mut v, "LARP_LOG_DIR", p.log_dir().display().to_string());
    if let Some(s) = crate::dilih::larp_version(&p.surum()) {
        koy(&mut v, "LARP_VERSION", s);
    }
    if a.kol {
        koy(&mut v, "LARP_CONTROLS", "pad".into());
    } else if !a.fare_1e1 {
        koy(&mut v, "LARP_MOUSE_MODE", "stick".into());
    }
    // TrueKeys (oyun klasöründe) zaten doğal klavye/fare veriyor: dilih'in yerleşik "Keys reach: The game"i
    // (aynı native-truekeys) ikinci kez açılmasın
    if truekeys {
        v.retain(|(k, _)| k != "LARP_NATIVE_INPUT");
        // Dilih fare yakalamayı (WM_INPUT) `LARP_MNK_BINDINGS` açıkken yapar; TrueKeys'in ham fare
        // okuması için şart. Launcher'da bir bindings dosyası seçili değilse paketin bin\bindings.ini'si
        // verilir (Gimzzy'deki aynı düzeltme). TrueKeys `host_pad = ignore` ile sahte pad'i yok sayar.
        if !v.iter().any(|(k, _)| k == "LARP_MNK_BINDINGS") {
            let b = bin.join("bindings.ini");
            if b.is_file() {
                koy(&mut v, "LARP_MNK_BINDINGS", b.display().to_string());
            }
        }
    }
    let sl_hazir = crate::mfg::streamline_var(&bin);
    if crate::modlar::eziogg_aktif(&bin) {
        // eziogg paketi: tek MFG Unlocker paketin bin\winmm.dll'i. Açıkça verilir ki dilih'in kendi kopyası
        // (bin\mfg\winmm.dll, launcher mfg_unlocker=on) ikinci kez yüklenmesin: dilih 1.2.4.2 o kopyayı önce yükleyip
        // bin\winmm.dll'i de yanına alıyordu (09.12 play.log: "MFG Unlocker loaded … mfg\winmm.dll" + "winmm.dll
        // already loaded by MFG Unlocker … bin\WINMM.dll"); paket README'si: iki unlocker birlikte çalışmaz.
        // Kapalı satır (LARP_MFG_UNLOCKER=0) da paketin unlocker'ını dışarıda bırakırdı: paket açıksa açılır.
        koy(&mut v, "LARP_MFG_UNLOCKER", "1".into());
        koy(&mut v, "LARP_MFG_UNLOCKER_DLL", bin.join("winmm.dll").display().to_string());
        // dilih de `LARP_XESS_FG` yoksa settings.ini'ye düşebilir: eziogg varken portun kendi XeSS FG'si kapalı.
        koy(&mut v, "LARP_XESS_FG", "0".into());
    } else if crate::modlar::xemfg_aktif(&bin) {
        koy(&mut v, "LARP_MFG_UNLOCKER", "1".into());
        koy(&mut v, "LARP_MFG_UNLOCKER_DLL", crate::mfg::dll_yolu(&bin).display().to_string());
        if sl_hazir {
            koy(&mut v, "LARP_FG_BACKEND", "streamline".into());
        } else {
            v.retain(|(k, _)| k != "LARP_FG_BACKEND");
        }
    } else if crate::helix::durum(&bin).kurulu {
        // HelixSR FG: larp'ın kendi (NGX) yolu. dilih'in MFG Unlocker'ı (launcher mfg_unlocker=on) HelixSR ile
        // aynı anda çalışmaz (mfg::kur kuralı): kapatılır ("winmm.dll … left out (LARP_MFG_UNLOCKER=0)")
        v.retain(|(k, _)| k != "LARP_FG_BACKEND");
        koy(&mut v, "LARP_MFG_UNLOCKER", "0".into());
    } else if crate::mfg::dll_yolu(&bin).is_file() && !bin.join("mfg").join("winmm.dll").is_file() {
        // Rampa'nın MFG Unlocker kartı bin\mfg\MFGUnlocker.dll kurdu: dilih o yolu kendisi arar, yalnız açılması gerekir.
        // dilih'in kendi kopyası (bin\mfg\winmm.dll, yabancı) launcher.ini mfg_unlocker'a göre zaten açık/kapalı.
        koy(&mut v, "LARP_MFG_UNLOCKER", "1".into());
    }
    v
}

/// Gimzzy'nin launch.ps1'i ne veriyorsa o: klavye/fareyi kendi bindings.ini'si yönetir (1:1 fare kamerası ve
/// eğitici yok), MFG Unlocker'ı tam yoluyla yükler. Gimzzy V4'te kare sınırı settings.ini'dedir (F10 30-144
/// kilitlenmez), `LARP_KEY_ICONS` `keyboard|playstation|off` alır, shader işçisi `LARP_PIPELINE_THREADS`,
/// Intel Core Ultra işlemcide varsayılan kayıt işçisi 5 olur.
fn gimzzy_ortam(p: &Paket, a: &Ayar, s: &Secenekler, mut v: Vec<(String, String)>) -> Vec<(String, String)> {
    let bin = p.bin();
    let oz = exe_ozellik(&bin.join("larp.exe"));
    let v4 = p.gimzzy_v4();
    v.retain(|(k, _)| k != "LARP_TRAINER" && k != "LARP_DS_TRIGGERS" && k != "LARP_PROMPTS" && k != "LARP_PIPELINE_WAIT_MS");
    // Gimzzy V4'te shader iş parçacığı değişkeni LARP_PIPELINE_THREADS (resmi larp'ın LARP_PRELOAD_THREADS'ı okunmaz)
    if let Some(pos) = v.iter().position(|(k, _)| k == "LARP_PRELOAD_THREADS") {
        let (_, val) = v.remove(pos);
        if oz.pipeline_threads {
            let sayi = if val == "max" {
                std::thread::available_parallelism().map_or(8, |n| n.get()).to_string()
            } else {
                val
            };
            v.push(("LARP_PIPELINE_THREADS".into(), sayi));
        }
    }
    // Gimzzy V2/V3: kare sınırı yalnız ortamdan. Gimzzy V4'te F10 (30-144) kilitlenmesin diye settings.ini'ye yazılır.
    if !v4 {
        v.push(("LARP_FRAME_RATE".into(), s.kare_hizi.clone()));
    }
    // Rampa standardı: V4'te keyboard / playstation / off; V2-V3'te on / off.
    // TrueKeys aktifken Gimzzy'nin kendi simge yaması kapatılır (çift simge olmasın).
    let truekeys = !a.kol && p.oyun_dir().as_deref().is_some_and(crate::modlar::truekeys_aktif);
    let simge_env = if oz.key_icons { "LARP_KEY_ICONS" } else { "LARP_KEY_PROMPTS" };
    if truekeys {
        v.push((simge_env.into(), "off".into()));
    } else if let Some(val) = gimzzy_simge_degeri(&oz, a) {
        v.push((simge_env.into(), val.into()));
    }
    if s.kayit_is != "default" {
        v.push(("LARP_SUBRENDER_WORKERS".into(), s.kayit_is.clone()));
    }
    // TrueKeys aktifken de LARP_MNK_BINDINGS verilmeli (options.ini `keyboard = off` yapılmış olsa bile):
    // Gimzzy fare yakalamayı (WM_INPUT) yalnız bu açıkken açar; TrueKeys'in varsayılan `host_pad = ignore`
    // ayarı Gimzzy'nin sahte kol tuşlarını zaten yok sayar.
    if !a.kol && (s.klavye == "on" || truekeys) {
        let b = bin.join("bindings.ini");
        if b.is_file() || s.klavye == "on" {
            v.push(("LARP_MNK_BINDINGS".into(), b.display().to_string()));
        }
    }
    if s.shader_bekle == "skip" {
        v.push(("LARP_PIPELINE_WAIT".into(), "0".into()));
        if oz.pipeline_startup_wait {
            v.push(("LARP_PIPELINE_STARTUP_WAIT".into(), "0".into()));
        }
    }
    if s.isin != "full" {
        v.push(("LARP_RAY_TRACING".into(), s.isin.clone()));
    }
    if s.grafik == "ultra" {
        v.push(("LARP_GRAPHICS".into(), "ultra".into()));
    }
    if s.ayrintili_log == "on" {
        v.push(("LARP_LOG".into(), "info,larp=trace".into()));
        v.push(("LARP_CARD_TIMES".into(), "1".into()));
    }
    // paketin kendi launch.ps1'i ne diyorsa: Gimzzy 2 DLL yolunu LARP_MFG_UNLOCKER'a, Gimzzy 3/4
    // LARP_MFG_UNLOCKER_DLL'e verir
    let betik = fs::read_to_string(bin.join("launch.ps1")).unwrap_or_default();
    // eziogg açıkken tek unlocker paketin bin\winmm.dll'i (larp onu zaten yükler; ikinci kopya çökertir)
    let mfg = if crate::modlar::eziogg_aktif(&bin) { bin.join("winmm.dll") } else { crate::mfg::dll_yolu(&bin) };
    if mfg.is_file() {
        let ad = if betik.contains("LARP_MFG_UNLOCKER_DLL") { "LARP_MFG_UNLOCKER_DLL" } else { "LARP_MFG_UNLOCKER" };
        v.push((ad.into(), mfg.display().to_string()));
    }
    // Gimzzy 3/4: bin\extra-env.txt'teki LARP_* satırları (launch.ps1 önce bunları koyar, sonra kendininkiler
    // üstüne yazar): Rampa'nın verdiği bir değişken yoksa eklenir (LARP_OWNED, LARP_KEPT_MIPS_MB, LARP_WARM gibi)
    if betik.contains("extra-env.txt") {
        for (k, d) in ek_ortam(&bin.join("extra-env.txt")) {
            if !v.iter().any(|(a, _)| a.eq_ignore_ascii_case(&k)) {
                v.push((k, d));
            }
        }
    }
    // Gimzzy V4 launch.ps1: Intel Core Ultra işlemcilerde varsayılan 8 kayıt işçisi saniyelerce donduruyor → 5
    if v4
        && s.kayit_is == "default"
        && CORE_ULTRA.load(std::sync::atomic::Ordering::Relaxed)
        && !v.iter().any(|(k, _)| k.eq_ignore_ascii_case("LARP_SUBRENDER_WORKERS"))
    {
        v.push(("LARP_SUBRENDER_WORKERS".into(), "5".into()));
    }
    v
}

/// `LARP_AD = değer` satırları (launch.ps1'in `^\s*(LARP_\w+)\s*=\s*(.*?)\s*$` kuralıyla aynı).
fn ek_ortam(dosya: &Path) -> Vec<(String, String)> {
    let Ok(m) = fs::read_to_string(dosya) else { return vec![] };
    m.trim_start_matches('\u{feff}')
        .lines()
        .filter_map(|l| {
            let (k, d) = l.trim().split_once('=')?;
            let k = k.trim();
            let ad_ok = k.len() > 5 && k[..5].eq_ignore_ascii_case("LARP_") && k[5..].chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
            ad_ok.then(|| (k.to_string(), d.trim().to_string()))
        })
        .collect()
}

/// Streamline DLL'leri kurulu değilken `settings.ini` veya yeni `larp`'ın `menu_style.ini` dosyasında
/// `fg_backend = streamline` kalmışsa NGX/varsayılana döndürür (yoksa larp FG'yi o oturum kapatır).
pub fn streamline_eksik_temizle(dosya: &Path, bin: &Path) -> bool {
    if crate::mfg::streamline_var(bin) || bin.join("dlss").join("sl.interposer.dll").is_file() {
        return false;
    }
    let mut degisti = false;
    if crate::grafik::deger(dosya, "fg_backend").eq_ignore_ascii_case("streamline")
        && crate::grafik::yaz(dosya, &[("start", "fg_backend", "default".to_string())]).is_ok()
    {
        degisti = true;
    }
    let menu = dosya.with_file_name("menu_style.ini");
    if let Ok(m) = fs::read_to_string(&menu) {
        let nl = if m.contains("\r\n") { "\r\n" } else { "\n" };
        let mut bulundu = false;
        let satirlar: Vec<String> = m
            .lines()
            .map(|l| {
                if let Some((k, v)) = l.split_once('=') {
                    if k.trim().eq_ignore_ascii_case("fg_backend")
                        && matches!(v.trim().to_ascii_lowercase().as_str(), "streamline" | "sl")
                    {
                        bulundu = true;
                        return "fg_backend = ngx".to_string();
                    }
                }
                l.to_string()
            })
            .collect();
        if bulundu {
            let mut yeni = satirlar.join(nl);
            if m.ends_with('\n') {
                yeni.push_str(nl);
            }
            if fs::write(&menu, yeni).is_ok() {
                degisti = true;
            }
        }
    }
    degisti
}

fn klavye_simgesi(v: &[(String, String)]) -> bool {
    v.iter().any(|(k, d)| {
        (k == "LARP_PROMPTS" && d == "keys")
            || ((k == "LARP_KEY_ICONS" || k == "LARP_KEY_PROMPTS") && (d == "on" || d == "keyboard"))
    })
}

#[cfg(all(windows, rampa_tuslar))]
const TUSLAR_DLL: &[u8] = include_bytes!(env!("RAMPA_TUSLAR_DLL"));
/// larp-src'siz derleme (GitHub zip'i): DLL gömülü değil, hiçbir şey yazılmaz.
#[cfg(all(windows, not(rampa_tuslar)))]
const TUSLAR_DLL: &[u8] = &[];
const TUSLAR_IMZA: &[u8] = b"rampa-tuslar";

fn kendi_simgesini_cizer_exe(exe: &Path) -> bool {
    exe_ozellik(exe).kendi_simge
}

fn kendi_simgesini_cizer(bin: &Path) -> bool {
    kendi_simgesini_cizer_exe(&bin.join("larp.exe"))
}

fn xinput_import_eder(exe: &Path) -> bool {
    const IZ: &[u8] = b"xinput1_4.dll";
    fs::read(exe).map_or(false, |b| {
        b.windows(IZ.len()).any(|w| w.eq_ignore_ascii_case(IZ))
    })
}

pub(crate) fn bizim_xinput_mi(yol: &Path) -> bool {
    fs::read(yol).map_or(false, |b| b.windows(TUSLAR_IMZA.len()).any(|w| w == TUSLAR_IMZA))
}

#[cfg(windows)]
fn xinput_dll_yerlestir_veya_sil(bin: &Path, gerekli: bool) {
    let hedef = bin.join("xinput1_4.dll");
    if gerekli && !TUSLAR_DLL.is_empty() {
        if hedef.exists() {
            if !bizim_xinput_mi(&hedef) {
                return;
            }
            if fs::read(&hedef).map_or(false, |b| b == TUSLAR_DLL) {
                return;
            }
        }
        let _ = fs::write(&hedef, TUSLAR_DLL);
    } else if hedef.exists() && bizim_xinput_mi(&hedef) {
        let _ = fs::remove_file(&hedef);
    }
}

/// Klavyeyle oynayan kullanıcıda larp kendi klavye tuş simgelerini çizmiyorsa (ör. Gimzzy)
/// VEYA `mods\` / `vise_core.dll` altında Rampa yükleyicisi isteyen mod varsa gömülü
/// `rampa-tuslar` proxy DLL'ini `bin\xinput1_4.dll` olarak yazar (aynıysa yazmaz).
/// İkisi de gerekli değilse ve mevcut dosya bizimkiyse siler; yabancı DLL'e dokunmaz.
/// Dönen değer: klavye tuş simgesi kancası açılmalı mı (`RAMPA_TUSLAR=1|0`).
#[cfg(windows)]
pub fn tus_simgesi_dll_hazirla(p: &Paket, ortam: &[(String, String)]) -> bool {
    let bin = p.bin();
    let mods = p.dir.join("mods");
    let truekeys = p.oyun_dir().as_deref().is_some_and(crate::modlar::truekeys_aktif);
    let tus_gerekli = !truekeys && klavye_simgesi(ortam) && !kendi_simgesini_cizer(&bin);
    // Yükleyici <paket>\mods ve bin\mods'u okur (tuslar/src/mods.rs); Gimzzy'de Türkçe yama eziogg yüzünden bin\mods'ta
    let mod_gerekli = crate::modlar::xinput_yukleyici_gerekli(&bin, &mods) || crate::modlar::xinput_yukleyici_gerekli(&bin, &bin.join("mods"));
    // larp-dilih: Rampa'nın DLL'i paketin bin'ine konmaz (dilih'in larp'ı mods\'u kendisi yükler; 09.12 Yiğit:
    // "adamın buildine dokunmuyoruz"). Bizimki önceden konduysa silinir, yabancıya dokunulmaz
    if p.dilih() {
        xinput_dll_yerlestir_veya_sil(&bin, false);
        return false;
    }
    // VODKA 0.5+ (0.6.3'te de) mods\ içindeki .dll/.asi'leri kendi yükler; Rampa'nın xinput proxy'si
    // yalnız kökteki VISE çekirdeği (vise_core.dll) için gerekir. Diğer modları ikinci kez yüklemeyiz.
    if p.vodka() {
        let vise = bin.join("vise_core.dll").is_file();
        xinput_dll_yerlestir_veya_sil(&bin, vise);
        return false;
    }
    xinput_dll_yerlestir_veya_sil(&bin, tus_gerekli || mod_gerekli);
    tus_gerekli && !TUSLAR_DLL.is_empty()
}

#[cfg(not(windows))]
pub fn tus_simgesi_dll_hazirla(_p: &Paket, _ortam: &[(String, String)]) -> bool {
    false
}

/// Gimzzy (ve KeyboardFix yeniden derlemesi): klavye/PlayStation simgeleri settings.ini'ye de yazılır.
fn gimzzy_tus_simgesi(p: &Paket, a: &Ayar, _s: &Secenekler) {
    if !p.gimzzy_tabani() {
        return;
    }
    let oz = exe_ozellik(&p.bin().join("larp.exe"));
    let truekeys = !a.kol && p.oyun_dir().as_deref().is_some_and(crate::modlar::truekeys_aktif);
    let Some(istenen) = (if truekeys { Some("off") } else { gimzzy_simge_degeri(&oz, a) }) else { return };
    let dosya = p.ayar_dosyasi();
    let anahtar = if oz.key_icons { "key_icons" } else { "keyboard_prompts" };
    if crate::grafik::deger(&dosya, anahtar) != istenen && dosya.is_file() {
        let _ = crate::grafik::yaz(&dosya, &[("picture", anahtar, istenen.to_string())]);
    }
    // Gimzzy 3/4'te eski ad kalırsa larp her açılışta "unknown key" uyarısı yazar: satırı sil
    if anahtar == "key_icons" {
        if let Ok(m) = fs::read_to_string(&dosya) {
            let eski = |l: &str| l.trim_start().split('=').next().unwrap_or("").trim() == "keyboard_prompts";
            if m.lines().any(eski) {
                let temiz: String = m.split_inclusive('\n').filter(|l| !eski(l)).collect();
                let _ = fs::write(&dosya, temiz);
            }
        }
    }
}

/// Gimzzy MFG'li paket: modun menü tuşu F7 (larp'ın kendisi de F7 der; eski Rampa F24 yazıyordu, mod onu
/// "0x87 tuşuna basın" diye gösteriyordu), ilk açılışta menü kendiliğinden açılmaz.
pub fn gimzzy_mfg_menu(p: &Paket) -> std::io::Result<()> {
    let bin = p.bin();
    if !p.gimzzy() || !crate::mfg::dll_yolu(&bin).is_file() {
        return Ok(());
    }
    let ui = bin.join("RTX40MFG-UI.ini");
    let eski = fs::read_to_string(&ui).unwrap_or_default();
    let mut satir: Vec<String> = eski
        .lines()
        .filter(|l| {
            let k = l.trim_start().split('=').next().unwrap_or("").trim();
            !(k.eq_ignore_ascii_case("ToggleKey") || k.eq_ignore_ascii_case("FirstLaunchMenuShown"))
        })
        .map(str::to_string)
        .collect();
    if !satir.iter().any(|l| l == "[Overlay]") {
        satir.push("[Overlay]".into());
    }
    let mut out = String::new();
    for l in satir {
        out += &l;
        out += "\r\n";
        if l == "[Overlay]" {
            out += "ToggleKey=118\r\nFirstLaunchMenuShown=1\r\n";
        }
    }
    fs::write(ui, out)
}

pub fn larp_argumanlar(p: &Paket, a: &Ayar, s: &Secenekler) -> Option<Vec<String>> {
    let oyun = p.oyun_dir()?.join("game_scarlett_master.exe");
    let mut v = vec!["run".to_string(), oyun.display().to_string(), "--execute".into()];
    // Konsol her zaman açıkça verilir (dilih başlatıcısı da hep `--console <değer>` verir). Verilmezse resmi larp
    // (1.1.10–1.3.0) ve dilih 1.2.4.2 oyunun F10 menüsünde son seçilen konsolu kullanır: oyuncu orada bir kez
    // Series S seçtiyse Rampa'da Series X seçmek işe yaramıyordu (larp-src run.rs `chosen_console`). Bütün portların
    // exe'si series-x ve series-s'i kabul eder (`larp.exe run --help`, 09.12).
    v.extend(["--console".into(), if a.series_x { "series-x" } else { "series-s" }.into()]);
    if s.akis_butcesi != "default" {
        v.extend(["--stream-budget".into(), s.akis_butcesi.clone()]);
    }
    v.push("--".into());
    if !a.intro {
        v.push("-skipToIIS".into());
    }
    Some(v)
}

/// Başlamış oyun: çıkışını bir iş parçacığında bekleriz.
pub struct Oyun {
    pub cocuk: std::process::Child,
    pub log_dir: Option<PathBuf>,
}

impl Oyun {
    /// Oyun bitene kadar bekler; larp için launch.ps1 gibi .err'i play.log'a ekleyip siler. Çıkış kodu.
    pub fn bekle(mut self) -> Option<i32> {
        let kod = self.cocuk.wait().ok().and_then(|s| s.code());
        if let Some(d) = &self.log_dir {
            let err = d.join("play.log.err");
            if let Ok(e) = fs::read(&err) {
                use std::io::Write;
                if let Ok(mut f) = fs::OpenOptions::new().append(true).open(d.join("play.log")) {
                    let _ = f.write_all(&e);
                }
                let _ = fs::remove_file(&err);
            }
        }
        kod
    }
}

/// VODKA'yı kendi başlatıcısı gibi açar (bkz. vodka.rs). Direct3D 12 runtime'ı yoksa önce VODKA'nın kendi
/// indiricisi çalışır (başlatıcının "Install runtimes"ı ile aynı dosyalar).
/// VODKA'ya verilen LARP_* ortamı. Oyun da shader hazırlığı da bunu alır: VODKA başlatıcısında ikisi aynı
/// `prepare_command`'dan geçer (pipeline önbelleği bu ayarlara bağlı; hazırlık farklı ortamla yapılırsa oyun
/// pipeline'ları yine oynarken derler).
/// TrueKeys fareyi oyun penceresine gelen WM_INPUT'tan okur (truekeys `camera.rs`, pencere kancası). VODKA 0.5.3'ün
/// ayrı fare iş parçacığı (`mouselook.rs`, RIDEV_INPUTSINK ile gizli pencereye kayıt) ham fareyi oyun penceresinden
/// alıyor: TrueKeys'te kamera fareyle dönmüyordu (11.12; truekeys-run.log "no WM_INPUT has reached the mod's window
/// hook in 15 s"). VODKA'nın kendi kapatma anahtarı `LARP_MOUSE_RAW_THREAD=0`: fare 0.5.2'deki gibi oyun penceresine
/// kaydedilir. Yalnız TrueKeys kuruluyken; öteki oyuncularda VODKA'nın varsayılanı kalır.
pub fn truekeys_fare_ayari(ortam: &mut Vec<(String, String)>, truekeys: bool) {
    if truekeys {
        ortam.retain(|(k, _)| k != "LARP_MOUSE_RAW_THREAD");
        ortam.push(("LARP_MOUSE_RAW_THREAD".into(), "0".into()));
    }
}

/// eziogg açıkken portun kendi XeSS FG'sini kapat (`LARP_XESS_FG=0`). Boş bırakmak yetmez:
/// larp 1.3+/VODKA 0.6.3 `LARP_XESS_FG` yoksa settings.ini `frame_generator = xess`e düşüyor;
/// eziogg'un OptiScaler XeFG'siyle ikinci bir XeSS FG açılıp oyun ~2 dakikada çöküyor.
fn eziogg_xess_fg_kapat(v: &mut Vec<(String, String)>) {
    v.retain(|(k, _)| k != "LARP_XESS_FG");
    v.push(("LARP_XESS_FG".into(), "0".into()));
}

pub fn vodka_ortam(p: &Paket, a: &Ayar) -> Vec<(String, String)> {
    let mut rampa = crate::secenek::ortam(a);
    // Rampa'nın otomatik derleyici sayısı yalnız açıkça seçildiyse (VODKA başlatıcısı vermez)
    if a.ek.get("ek_derleyici").map_or(true, |x| x == "default") {
        rampa.retain(|(k, _)| k != "LARP_PRELOAD_THREADS");
    }
    let mut ortam = crate::vodka::ortam(&p.dir, rampa);
    // oyuncu profili: VODKA başlatıcısının data klasörü yerine profilinki (varsayılan profilde ikisi aynı)
    ortam.retain(|(k, _)| k != "LARP_DATA_DIR");
    ortam.push(("LARP_DATA_DIR".into(), p.data_dir().display().to_string()));
    // eziogg paketi: vodka.exe klasöründeki winmm.dll'i (paketin MFG Unlocker'ı) kendiliğinden yükler; başlatıcının
    // verdiği mfg\MFGUnlocker.dll ikinci kopya olurdu (dilih'te çökme sebebi, paket README'si: tek unlocker). Aynı
    // dosya verilir, oyun içi kare üretimi kapalı tutulur.
    if crate::modlar::eziogg_aktif(&p.bin()) {
        // VODKA'nın yerleşik XeSS kare üretimi de verilmez: kare üretimini eziogg'un OptiScaler + XeSS'i yapar.
        // VODKA 0.6.3: `LARP_XESS_FG` boşsa settings.ini `frame_generator = xess`e düşüyor; açıkça 0 ver,
        // yoksa iki XeSS FG (VODKA'nınki + OptiScaler'ınki) birlikte çalışıp ~2 dakikada çöküyor.
        ortam.retain(|(k, _)| k != "LARP_MFG_UNLOCKER" && k != "LARP_XESS_FG");
        ortam.push(("LARP_MFG_UNLOCKER".into(), p.bin().join("winmm.dll").display().to_string()));
        eziogg_xess_fg_kapat(&mut ortam);
    }
    ortam
}

fn vodka(p: &Paket, a: &Ayar) -> Result<Oyun, String> {
    let Some(oyun) = p.oyun_dir() else {
        return Err(t!("Oyun klasörü seçilmemiş.", "The game folder isn't set."));
    };
    if !p.oyun_var() {
        return Err(t!("Oyun klasöründe game_scarlett_master.exe yok.", "There's no game_scarlett_master.exe in the game folder."));
    }
    if !crate::vodka::d3d12_var(&p.dir) {
        // 12.12: Oyna'ya basınca sessizce PowerShell runtime indirme yok (Defender'ın Bearfoos ML'i bu davranışı
        // dropper gibi görüyor). Kullanıcı Sistem sayfasından ya da VODKA başlatıcısından kurar.
        return Err(t!(
            "VODKA'nın Direct3D 12 runtime'ları eksik. Sistem sayfasındaki \"Eksikleri kur\" ile (ya da VODKA başlatıcısında Runtimes → Install) kur, sonra Oyna'ya bas.",
            "VODKA's Direct3D 12 runtimes are missing. Install them from the System page (Install missing) or VODKA's launcher (Runtimes → Install), then press Play."
        ));
    }
    // VODKA'nın kendi başlatıcısının ayarı yanlış oyun/kayıt klasörü gösteriyorsa düzelt (iki başlatıcı aynı yeri görsün)
    crate::vodka::baslatici_ayarini_onar(&p.dir);
    if crate::modlar::truekeys_aktif(&oyun) {
        crate::modlar::truekeys_ini_hazirla(&oyun);
    }
    // Port değişiminde (larp → VODKA) TrueKeys'in VODKA ayarını tazele: VODKA'nın kendi klavye/fare
    // modu açık kalırsa TrueKeys ile çakışır ve tuşlar çalışmaz.
    if let Some(h) = crate::modlar::hedef_bul(Some(p), a) {
        crate::modlar::truekeys_vodka_ayarla(&h);
    }
    crate::secenek::kart_uygula(a, &p.larp_exe());
    // VODKA başlatıcısı gibi (process.rs ensure_nvprofile): her Oyna'dan önce NVIDIA sürücüsünün shader heap profili.
    // Profil vodka.exe'nin tam yoluna bağlı: her yeni VODKA klasöründe yoktur. Rampa bunu yapmıyordu; oyun yalnız
    // Rampa'dan açılınca heap sürücü varsayılanında kalıyordu (11.12 Discord: "Rampa'dan 15 fps, VODKA
    // başlatıcısında 80-90"). Bakmak ~1 sn; ayarsızsa (kod 2) bir kez yönetici izni sorulur, reddedilirse oyun yine açılır.
    if p.shader_heap().is_none() {
        p.shader_heap_ayarla();
    }
    let cfg = crate::vodka::ayar(&p.dir);
    let mut args = crate::vodka::argumanlar(&oyun, &cfg, a.series_x, a.intro);
    // Rampa'da seçilen akış bütçesi (Grafik → stream_budget, paketin options.ini'si) VODKA'da da geçerli: önceden yalnız
    // VODKA başlatıcısının `streamBudget`'ı verilirdi, Rampa'daki seçim her açılışta yok sayılırdı (09.12 Discord:
    // "VRAM olayı çözülmüştü, çık gir yaptım gene aynı")
    let butce = secenekler(&p.dir).akis_butcesi;
    if butce != "default" {
        vodka_butce_uygula(&mut args, &butce);
    }
    let mut ortam = vodka_ortam(p, a);
    truekeys_fare_ayari(&mut ortam, crate::modlar::truekeys_aktif(&oyun));
    eziogg_kare_uretimi(&p.ayar_dosyasi(), &p.bin());
    let tus_etkin = tus_simgesi_dll_hazirla(p, &ortam);
    let logs = p.log_dir();
    for d in [p.cache_dir(), p.data_dir(), logs.clone()] {
        let _ = fs::create_dir_all(d);
    }
    let cikti = fs::File::create(logs.join("play.log")).map_err(|e| t!("Log yazılamadı: {e}", "Could not write the log: {e}"))?;
    let hata = fs::File::create(logs.join("play.log.err")).map_err(|e| t!("Log yazılamadı: {e}", "Could not write the log: {e}"))?;
    let mut c = Command::new(p.larp_exe());
    c.args(&args).current_dir(&p.dir).stdin(Stdio::null()).stdout(cikti).stderr(hata);
    // başlatıcı gibi: dışarıdan gelen LARP_* silinir, sonra başlatıcının ve Rampa'nın değişkenleri
    for (k, _) in std::env::vars_os() {
        if k.to_string_lossy().to_ascii_uppercase().starts_with("LARP_") {
            c.env_remove(&k);
        }
    }
    c.envs(ortam);
    c.env("RAMPA_TUSLAR", if tus_etkin { "1" } else { "0" });
    c.env("RAMPA_MODS_DIR", p.dir.join("mods"));
    #[cfg(windows)]
    c.creation_flags(crate::larp::CREATE_NO_WINDOW);
    let cocuk = c.spawn().map_err(|e| t!("vodka.exe açılamadı: {e}", "Could not start vodka.exe: {e}"))?;
    Ok(Oyun { cocuk, log_dir: Some(logs) })
}

pub fn larp(p: &Paket, a: &Ayar) -> Result<Oyun, String> {
    // oyuncu profili: klasörü yoksa açılır, varsayılanın grafik ayarı (settings.ini) bir kez taşınır
    crate::profil::hazirla(p);
    // Visual C++ yoksa oyun Windows'un "VCRUNTIME140.dll bulunamadı" kutusuyla açılmaz: önceden açıkça söylenir
    let vc = crate::sistem::vc_eksik(&[&p.bin(), &p.dir]);
    if !vc.is_empty() {
        return Err(t!(
            "Oyun açılamaz: Microsoft Visual C++ çalışma kütüphanesi eksik ({}). Sistem sayfasında \"Visual C++ Runtime\" satırındaki İndir'e bas, kur, sonra Oyna.",
            "The game can't start: the Microsoft Visual C++ runtime is missing ({}). Press Download on the \"Visual C++ Runtime\" row on the System page, install it, then Play.",
            vc.join(", ")
        ));
    }
    if p.vodka() {
        return vodka(p, a);
    }
    let s = secenekler(&p.dir);
    let Some(args) = larp_argumanlar(p, a, &s) else {
        return Err(t!("Oyun klasörü seçilmemiş.", "The game folder isn't set."));
    };
    if !p.oyun_var() {
        return Err(t!("Oyun klasöründe game_scarlett_master.exe yok.", "There's no game_scarlett_master.exe in the game folder."));
    }
    let _ = p.gimzzy_hazirla();
    let _ = gimzzy_mfg_menu(p);
    // Oyunu düşürdüğü bilinen MFG modu açıksa önce kapatılır (Discord 09.12): larp-dilih + Rampa'nın XeSS MFG kartı
    // oyundan atıyor. Dosyalar silinmez, kart anahtarıyla geri açılır.
    if let Some(h) = crate::modlar::hedef_bul(Some(p), a) {
        crate::modlar::uyumsuz_mfg_kapat(&h);
    }
    eziogg_kare_uretimi(&p.ayar_dosyasi(), &p.bin());
    if !p.gimzzy() {
        // Resmi larp: eski Rampa'nın XeMFG için yazdığı F7 (larp'ın birinci şahıs tuşu) → End
        crate::modlar::xemfg_menu_tusu_duzelt(&p.bin());
    }
    if let Some(oyun_dir) = p.oyun_dir() {
        if crate::modlar::truekeys_aktif(&oyun_dir) {
            crate::modlar::truekeys_ini_hazirla(&oyun_dir);
        }
    }
    crate::secenek::kart_uygula(a, &p.larp_exe());
    gimzzy_tus_simgesi(p, a, &s);
    let ortam = larp_ortam(p, a, &s);
    let tus_etkin = tus_simgesi_dll_hazirla(p, &ortam);
    let logs = p.log_dir();
    for d in [p.cache_dir(), p.data_dir(), logs.clone()] {
        let _ = fs::create_dir_all(d);
    }
    let cikti = fs::File::create(logs.join("play.log")).map_err(|e| t!("Log yazılamadı: {e}", "Could not write the log: {e}"))?;
    let hata = fs::File::create(logs.join("play.log.err")).map_err(|e| t!("Log yazılamadı: {e}", "Could not write the log: {e}"))?;
    let mut c = Command::new(p.larp_exe());
    c.args(&args).current_dir(&p.dir).stdin(Stdio::null()).stdout(cikti).stderr(hata);
    // dışarıdan gelen LARP_* değişkenleri silinir (launch.ps1 de yapar), sonra bizimkiler
    for (k, _) in std::env::vars_os() {
        if k.to_string_lossy().to_ascii_uppercase().starts_with("LARP_") {
            c.env_remove(&k);
        }
    }
    c.envs(ortam);
    c.env("RAMPA_TUSLAR", if tus_etkin { "1" } else { "0" });
    c.env("RAMPA_MODS_DIR", p.dir.join("mods"));
    #[cfg(windows)]
    c.creation_flags(crate::larp::CREATE_NO_WINDOW | oncelik_bayragi(p));
    let cocuk = c.spawn().map_err(|e| t!("larp.exe açılamadı: {e}", "Could not start larp.exe: {e}"))?;
    Ok(Oyun { cocuk, log_dir: Some(logs) })
}

/// VODKA argümanlarında `--stream-budget`'ı Rampa'nın değeriyle değiştirir (yoksa `--`'den önce ekler).
fn vodka_butce_uygula(args: &mut Vec<String>, butce: &str) {
    if let Some(i) = args.iter().position(|x| x == "--stream-budget") {
        if i + 1 < args.len() {
            args[i + 1] = butce.to_string();
            return;
        }
    }
    let i = args.iter().position(|x| x == "--").unwrap_or(args.len());
    args.splice(i..i, ["--stream-budget".to_string(), butce.to_string()]);
}

/// `bin\winmm.dll` bir MFG Unlocker mı (Türkçe yamanın winmm.dll'i değil).
fn mfg_winmm(bin: &Path) -> bool {
    fs::read(bin.join("winmm.dll")).is_ok_and(|b| {
        let ara = |i: &[u8]| b.windows(i.len()).any(|w| w == i);
        let genis: Vec<u8> = "Unlocker".encode_utf16().flat_map(u16::to_le_bytes).collect();
        !ara(b"gta6-tr-yama") && (ara(b"Unlocker") || ara(&genis))
    })
}

/// eziogg paketinin README'sindeki zorunlu oyun içi ayarlar: `frame_generation = off` (larp'ın kendi FG'si OptiScaler +
/// XeMFG ile çakışır; RTX 40/50'de açık gelir), `upscaler = dlss` (OptiScaler derinlik ve hareket vektörlerini DLSS
/// çağrısından alır; FSR/kapalıyken XeMFG'ye girdi gitmez) ve `reflex = boost`. 09.12 Discord: RTX 5070'te FG açıkken
/// çöküyordu; "DLSS kalite, FG kapalı, Reflex boost yapınca yağ gibi" (AdamEvde). Paket açıkken her açılışta yazılır,
/// önceki değerler yanındaki `.rampa-eziogg-fg`'de (anahtar=değer) durur; paket kapanınca, oyuncu o ayarı bu arada
/// kendisi değiştirmediyse geri yazılır.
const EZIOGG_AYAR: &[(&str, &str)] = &[("frame_generation", "off"), ("upscaler", "dlss"), ("reflex", "boost")];

pub fn eziogg_kare_uretimi(ayar: &Path, bin: &Path) {
    eziogg_kare_uretimi_kart(ayar, bin, crate::sistem::kart_bilgisi().1);
}

/// `nvidia` değilse (AMD/Intel) yalnız `frame_generation = off` yazılır: DLSS ve Reflex o kartlarda yok; zorlamak
/// oyuncunun FSR/XeSS seçimini her açılışta eziyor, oyunu OptiScaler'la çökertiyordu (11.12 Discord eternaldem: "kartım
/// AMD ama Rampa DLSS ayarlıyor, değiştirmeme rağmen geri DLSS"). Önceki sürümlerin AMD'de zorladığı değerler,
/// oyuncu sonradan değiştirmediyse eskisine (yoksa oyunun varsayılanına) döner.
pub fn eziogg_kare_uretimi_kart(ayar: &Path, bin: &Path, nvidia: bool) {
    let not = ayar.with_extension("ini.rampa-eziogg-fg");
    if crate::modlar::eziogg_aktif(bin) {
        let onceki = fs::read_to_string(&not).unwrap_or_default();
        let mut eski: Vec<(String, String)> = eziogg_notu_oku(&onceki);
        let mut yazilacak: Vec<(&str, &str, String)> = Vec::new();
        if !nvidia {
            eski.retain(|(k, v)| {
                let Some((ak, av)) = EZIOGG_AYAR.iter().find(|(a, _)| a == k) else { return false };
                if *ak == "frame_generation" {
                    return true;
                }
                if crate::grafik::deger(ayar, ak) == *av {
                    let geri = if v.is_empty() { "default".to_string() } else { v.clone() };
                    yazilacak.push(("picture", ak, geri));
                }
                false
            });
        }
        for (k, v) in EZIOGG_AYAR.iter().filter(|(k, _)| nvidia || *k == "frame_generation") {
            let simdi = crate::grafik::deger(ayar, k);
            if simdi != *v {
                if !eski.iter().any(|(a, _)| a == k) {
                    eski.push((k.to_string(), simdi));
                }
                yazilacak.push(("picture", k, v.to_string()));
            }
        }
        let metin: String = eski.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
        if metin != onceki && !(metin.is_empty() && onceki.is_empty()) {
            if let Some(d) = ayar.parent() {
                let _ = fs::create_dir_all(d);
            }
            let _ = fs::write(&not, metin);
        }
        if !yazilacak.is_empty() {
            if let Some(d) = ayar.parent() {
                let _ = fs::create_dir_all(d);
            }
            let _ = crate::grafik::yaz(ayar, &yazilacak);
        }
    } else if let Ok(m) = fs::read_to_string(&not) {
        let mut geri: Vec<(&str, &str, String)> = Vec::new();
        for (k, v) in eziogg_notu_oku(&m) {
            let Some((ak, av)) = EZIOGG_AYAR.iter().find(|(a, _)| *a == k) else { continue };
            // oyuncu bu arada kendisi değiştirdiyse onunki kalır; boş = dosyada yoktu, oyunun varsayılanı
            if !v.is_empty() && v != "default" && crate::grafik::deger(ayar, ak) == *av {
                geri.push(("picture", ak, v));
            }
        }
        if !geri.is_empty() {
            let _ = crate::grafik::yaz(ayar, &geri);
        }
        let _ = fs::remove_file(&not);
    }
}

/// `.rampa-eziogg-fg`: satır başına anahtar=değer; v0.6.39-0.6.41'in tek satırlık notu frame_generation'ın eski değeri.
fn eziogg_notu_oku(m: &str) -> Vec<(String, String)> {
    let m = m.trim();
    if !m.is_empty() && !m.contains('=') {
        return vec![("frame_generation".into(), m.to_string())];
    }
    m.lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim().to_string(), v.trim().to_string())).collect()
}

/// larp-dilih başlatıcısının "Process priority" seçimi (launcher.ini `priority`: normal / above / high); dilih
/// oyunu başlattıktan sonra uygular, Rampa süreci o öncelikle açar. Ön derleme Normal kalır (dilih de öyle).
pub fn oncelik_bayragi(p: &Paket) -> u32 {
    if !p.dilih() {
        return 0;
    }
    oncelik_degeri(crate::dilih::baslatici_ayar().get("priority").map(String::as_str))
}

fn oncelik_degeri(v: Option<&str>) -> u32 {
    match v {
        Some("above") => 0x0000_8000, // ABOVE_NORMAL_PRIORITY_CLASS
        Some("high") => 0x0000_0080,  // HIGH_PRIORITY_CLASS
        _ => 0,
    }
}

/// Argüman metnini parçalar: boşluklar ayırır, "çift tırnak" içi tek parça.
pub fn arg_bol(s: &str) -> Vec<String> {
    let mut v = Vec::new();
    let mut cur = String::new();
    let mut tirnak = false;
    let mut dolu = false;
    for ch in s.chars() {
        match ch {
            '"' => { tirnak = !tirnak; dolu = true; }
            c if c.is_whitespace() && !tirnak => {
                if dolu { v.push(std::mem::take(&mut cur)); dolu = false; }
            }
            c => { cur.push(c); dolu = true; }
        }
    }
    if dolu { v.push(cur); }
    v
}

/// Başka bir port (Darner, VIctory, Vertex vb.): seçilen exe kendi klasöründe, verilen argümanlarla.
/// Port exe'si xinput1_4.dll import ediyorsa klavye tuş simgesi ve Rampa mod yükleyicisi de desteklenir.
pub fn ozel(exe: &Path, arg: &str, a: &Ayar) -> Result<Oyun, String> {
    if !exe.is_file() {
        return Err(t!("Seçilen port bulunamadı: {}", "The chosen port wasn't found: {}", exe.display()));
    }
    let mut c = Command::new(exe);
    c.args(arg_bol(arg));
    if let Some(d) = exe.parent() {
        c.current_dir(d);
        #[cfg(windows)]
        if xinput_import_eder(exe) {
            let tus_gerekli = !a.kol && a.istem == "keys" && !kendi_simgesini_cizer_exe(exe);
            let hedef = crate::modlar::hedef_bul(None, a);
            let mod_gerekli = hedef.as_ref().map_or(false, |h| {
                h.rampa_yukleyici && crate::modlar::xinput_yukleyici_gerekli(&h.bin_dir, &h.mods_dir)
            });
            xinput_dll_yerlestir_veya_sil(d, tus_gerekli || mod_gerekli);
            c.env("RAMPA_TUSLAR", if tus_gerekli { "1" } else { "0" });
            if let Some(h) = hedef {
                c.env("RAMPA_MODS_DIR", h.mods_dir);
            }
        }
    }
    let cocuk = c.spawn().map_err(|e| t!("Port açılamadı: {e}", "Could not start the port: {e}"))?;
    Ok(Oyun { cocuk, log_dir: None })
}

/// Bağlı monitörler, Windows'un sırasıyla (monitore_tasi ile aynı sıra): genişlik, yükseklik, birincil mi.
#[cfg(windows)]
pub fn monitorler() -> Vec<(i32, i32, bool)> {
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Rect { left: i32, top: i32, right: i32, bottom: i32 }
    #[link(name = "user32")]
    extern "system" {
        fn EnumDisplayMonitors(hdc: isize, clip: *const Rect, cb: unsafe extern "system" fn(isize, isize, *const Rect, isize) -> i32, data: isize) -> i32;
    }
    unsafe extern "system" fn cb(_hm: isize, _hdc: isize, r: *const Rect, data: isize) -> i32 {
        if !r.is_null() {
            (*(data as *mut Vec<Rect>)).push(*r);
        }
        1
    }
    let mut v: Vec<Rect> = Vec::new();
    unsafe { EnumDisplayMonitors(0, std::ptr::null(), cb, (&mut v as *mut Vec<Rect>) as isize); }
    // birincil monitör her zaman (0,0)'dan başlar
    v.iter().map(|r| (r.right - r.left, r.bottom - r.top, r.left == 0 && r.top == 0)).collect()
}

#[cfg(not(windows))]
pub fn monitorler() -> Vec<(i32, i32, bool)> {
    Vec::new()
}

/// Oyun penceresini seçilen monitöre taşır (1 tabanlı: 1 = birinci, 2 = ikinci...).
/// Resmi larp'ta LARP_MONITOR yok; bu yöntem larp, Gimzzy, DelusionFix ve özel portların hepsinde çalışır.
#[cfg(windows)]
pub fn monitore_tasi(pid: u32, monitor_no: usize, cercevesiz: bool) {
    if monitor_no == 0 {
        return;
    }
    std::thread::Builder::new()
        .name("rampa-monitor".into())
        .spawn(move || {
            use std::time::{Duration, Instant};
            #[repr(C)]
            #[derive(Clone, Copy, Default)]
            struct Rect { left: i32, top: i32, right: i32, bottom: i32 }
            #[link(name = "user32")]
            extern "system" {
                fn EnumDisplayMonitors(hdc: isize, clip: *const Rect, cb: unsafe extern "system" fn(isize, isize, *const Rect, isize) -> i32, data: isize) -> i32;
                fn EnumWindows(cb: unsafe extern "system" fn(isize, isize) -> i32, data: isize) -> i32;
                fn GetWindowThreadProcessId(hwnd: isize, pid: *mut u32) -> u32;
                fn IsWindowVisible(hwnd: isize) -> i32;
                fn GetWindowRect(hwnd: isize, r: *mut Rect) -> i32;
                fn SetWindowPos(hwnd: isize, after: isize, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
            }
            unsafe extern "system" fn mon_cb(_hm: isize, _hdc: isize, r: *const Rect, data: isize) -> i32 {
                if !r.is_null() {
                    let v = &mut *(data as *mut Vec<Rect>);
                    v.push(*r);
                }
                1
            }
            struct Ara { pid: u32, bulunan: isize }
            unsafe extern "system" fn win_cb(hwnd: isize, data: isize) -> i32 {
                let a = &mut *(data as *mut Ara);
                let mut p = 0u32;
                GetWindowThreadProcessId(hwnd, &mut p);
                if p == a.pid && IsWindowVisible(hwnd) != 0 {
                    let mut r = Rect::default();
                    if GetWindowRect(hwnd, &mut r) != 0 && (r.right - r.left) >= 320 && (r.bottom - r.top) >= 200 {
                        a.bulunan = hwnd;
                        return 0;
                    }
                }
                1
            }
            let mut monlar: Vec<Rect> = Vec::new();
            unsafe { EnumDisplayMonitors(0, std::ptr::null(), mon_cb, (&mut monlar as *mut Vec<Rect>) as isize); }
            let Some(&hedef) = monlar.get(monitor_no.saturating_sub(1)) else { return };
            let bitis = Instant::now() + Duration::from_secs(25);
            while Instant::now() < bitis {
                let mut ara = Ara { pid, bulunan: 0 };
                unsafe { EnumWindows(win_cb, (&mut ara as *mut Ara) as isize); }
                if ara.bulunan != 0 {
                    let mut wr = Rect::default();
                    unsafe { GetWindowRect(ara.bulunan, &mut wr); }
                    let mw = hedef.right - hedef.left;
                    let mh = hedef.bottom - hedef.top;
                    const SWP_NOZORDER: u32 = 0x0004;
                    const SWP_NOACTIVATE: u32 = 0x0010;
                    const SWP_NOSIZE: u32 = 0x0001;
                    if cercevesiz {
                        unsafe { SetWindowPos(ara.bulunan, 0, hedef.left, hedef.top, mw, mh, SWP_NOZORDER | SWP_NOACTIVATE); }
                    } else {
                        let ww = (wr.right - wr.left).min(mw);
                        let wh = (wr.bottom - wr.top).min(mh);
                        let x = hedef.left + (mw - ww) / 2;
                        let y = hedef.top + (mh - wh) / 2;
                        unsafe { SetWindowPos(ara.bulunan, 0, x, y, ww, wh, SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOSIZE); }
                    }
                    return;
                }
                std::thread::sleep(Duration::from_millis(250));
            }
        })
        .ok();
}

#[cfg(not(windows))]
pub fn monitore_tasi(_pid: u32, _monitor_no: usize, _cercevesiz: bool) {}

/// RivaTuner / MSI Afterburner Oyna'da kapatılsın mı: kare üretimi bir moddan (OptiScaler, eziogg, XeSS MFG) geliyorsa
/// ya da oyun içinde açıksa. RTSS'in kancası kare üretiminin takas zincirine girip oyunu açılışta düşürüyor (11.12 VODKA
/// 0.5.5 play.log: libxess_fg → dxgi → RTSSHooks64 → d3d11.dll 0xC0000005).
pub fn katman_kapatilmali(fg_mod: bool, fg_ayar: &str) -> bool {
    fg_mod || !matches!(fg_ayar.trim().to_ascii_lowercase().as_str(), "" | "off" | "default" | "0" | "false")
}

/// Oyun bitince ne oldu: kod 0 temiz (199: Gimzzy V4 F10 "Restart now"); değilse NTSTATUS çıkış kodu ve log sonundan sade açıklama.
pub fn cikis_aciklama(kod: Option<i32>, log_dir: Option<&Path>) -> Option<String> {
    if matches!(kod, Some(0) | Some(199)) {
        return None;
    }
    let son = log_dir
        .and_then(|d| fs::read(d.join("play.log")).ok())
        .map(|b| {
            let s = String::from_utf8_lossy(&b).to_string();
            let n = s.len().saturating_sub(20_000);
            s[s.char_indices().map(|(i, _)| i).find(|i| *i >= n).unwrap_or(0)..].to_lowercase()
        })
        .unwrap_or_default();
    let u32_kod = kod.map(|k| k as u32);
    // Öncelik sırası MiniXS Doctor'dan (09.12): sanal bellek dolması, ardından gelen dstorage / sürücü çökmelerinin
    // asıl nedenidir; önce o söylenir.
    // 1450 / larp'ın "commit headroom" uyarısı da aynı kök: RAM + sanal bellek toplamı bitti (09.12, 16 GB'lık dizüstü:
    // 32,5 GB'ın 30,7'si doluyken log yarıda kesildi; iki gün önceki çökmesi "yeterli sistem kaynağı yok (os error 1450)")
    let neden = if son.contains("paging file is too small") || son.contains("os error 1455") || son.contains("0xc000012d")
        || u32_kod == Some(0xC000_012D)
        || son.contains("os error 1450") || son.contains("insufficient system resources") || son.contains("yeterli sistem kaynağı yok")
        || son.contains("commit headroom fell below") || son.contains("llvm error: out of memory")
    {
        t!("Windows'un sanal belleği (page file) doldu (os error 1455). Sistem sayfasında Sanal bellek → \"Sistem yönetimli yap\", C: sürücüsünde 20 GB boş yer bırak, Windows'u yeniden başlat.",
           "Windows ran out of page file (os error 1455). On the System page, Page file → \"Make system managed\", keep 20 GB free on C:, and restart Windows.")
    } else if son.contains("not enough space on the disk") || son.contains("os error 112") {
        t!("Diskte yer kalmadı. Shader önbelleği ve kayıtlar için oyunun olduğu diskte en az 15 GB boş yer aç.",
           "The disk is full. Free at least 15 GB on the game's drive for the shader cache and saves.")
    } else if son.contains("os error 225") || son.contains("contains a virus") {
        t!("Antivirüs bir oyun dosyasını engelledi. Port klasörünü antivirüste istisnaya ekle, paketi yeniden kur.",
           "Your antivirus blocked a game file. Add the port folder to its exclusions and reinstall the package.")
    } else if son.contains("shader model 6.6") || son.contains("shader_model_6_6") || son.contains("sm 6.6") {
        t!("Ekran kartın ya da sürücün Shader Model 6.6 desteklemiyor. Sürücünü güncelle; çok eski kartlarda bu port çalışmaz.",
           "Your graphics card or driver doesn't support Shader Model 6.6. Update your driver; very old cards can't run this port.")
    } else if son.contains("out of memory") || son.contains("e_outofmemory") || son.contains("memory allocation") {
        t!("Bellek yetmedi. Arka plandaki programları kapat, Grafik'ten daha düşük bir hazır ayar seç.",
           "Ran out of memory. Close background apps and pick a lower preset in Graphics.")
    } else if son.contains("device_removed") || son.contains("device removed") || son.contains("device_hung")
        || son.contains("dxgi_error_device") || son.contains("0x887a0005") || son.contains("0x887a0006")
    {
        t!("Ekran kartı sürücüsü yanıt vermedi (GPU zaman aşımı / VRAM). Sürücünü güncelle; 8 GB kartta Series S veya düşük doku seç.",
           "The graphics driver stopped responding (GPU timeout / VRAM). Update your driver; on 8 GB GPUs pick Series S or lower textures.")
    } else if son.contains("no game at") || (son.contains("game_scarlett_master.exe") && son.contains("not found")) {
        t!("Oyun dosyası bulunamadı. Oyna'ya bas, oyun klasörünü yeniden göster.",
           "The game file wasn't found. Press Play and point to the game folder again.")
    } else if son.contains("rtsshooks") && (son.contains("exception 0xc0000005") || u32_kod == Some(0xC000_0005)) {
        // 11.12 (VODKA 0.5.5 + eziogg OptiScaler/XeFG): RivaTuner'ın kancası XeFG'nin takas zincirinde d3d11.dll'de
        // çöktü (yığın: libxess_fg → dxgi → RTSSHooks64 → d3d11). Kare üretimiyle birlikte RTSS bilinen bir çakışma.
        t!("Oyun RivaTuner'ın (RTSS / MSI Afterburner) ekran katmanında çöktü; kare üretimiyle (OptiScaler, XeSS FG, DLSS FG) birlikte çakışıyor. RivaTuner'ı ve MSI Afterburner'ı tamamen kapat (sistem tepsisinden de) ve tekrar dene.",
           "The game crashed in RivaTuner's (RTSS / MSI Afterburner) overlay; it clashes with frame generation (OptiScaler, XeSS FG, DLSS FG). Fully close RivaTuner and MSI Afterburner (including the system tray) and try again.")
    } else if son.contains("dstorage: request failed")
        && (son.contains("hr=0x8007000d") || son.contains("hr=0x80070017") || son.contains("hr=0x80070026"))
    {
        // 11.12 (VODKA 0.5.5): zlib açma isteği 0x8007000D (geçersiz veri) ile düştü, oyun boş tamponla devam edip
        // larp-image+0x32cd692'de "write 0x18" ile çöktü. Genel 0xC0000005 metni (VRAM/mod) burada yanlış yönlendiriyordu.
        t!("Oyun verisinin bir parçası açılamadı (DirectStorage, 0x8007000D) ve oyun hemen ardından kapandı. Oyun dosyaları eksik ya da bozuk olabilir: oyun klasörünü yeniden çıkar ya da indir. Dosyalar sağlamsa sorun portun açıcısında olabilir; başka bir port (ör. larp) dene ve Rapor'dan hata paketi gönder.",
           "Part of the game data couldn't be unpacked (DirectStorage, 0x8007000D) and the game closed right after. The game files may be missing or damaged: unpack or download the game folder again. If the files are fine, the port's unpacker may be at fault; try another port (e.g. larp) and send a bug report from the Report page.")
    } else if u32_kod == Some(0xC000_0135) {
        t!("Gerekli bir DLL eksik (0xC0000135: D3D12Core.dll, Visual C++ veya DLSS/FSR). Sistem sayfasındaki kontrol satırından onar.",
           "A required DLL is missing (0xC0000135: D3D12Core.dll, Visual C++ or DLSS/FSR). Repair it from the System page checks.")
    } else if u32_kod == Some(0xC000_0142) {
        t!("Bir mod DLL'i başlatılamadı (0xC0000142: OptiScaler / dxgi.dll / winmm.dll). Modlar sayfasından kurulu modu kapatıp tekrar dene.",
           "A mod DLL failed to initialize (0xC0000142: OptiScaler / dxgi.dll / winmm.dll). Disable the installed mod on the Mods page and try again.")
    } else if u32_kod == Some(0x8000_0003) {
        t!("Oyun iç kontrolde durdu (0x80000003). Çoğunlukla eksik DLSS/FSR DLL'i, eski ekran kartı sürücüsü veya 8 GB VRAM aşımı yüzünden olur; Series S ve 1080p altı dene.",
           "Hit an internal breakpoint (0x80000003). Usually missing DLSS/FSR DLLs, outdated GPU driver, or 8 GB VRAM overflow; try Series S at 1080p or lower.")
    } else if son.contains("+0x2215c35") || son.contains("+0x23cf683") {
        // VODKA 0.5.0 diagnose_exit_code: oyunun 30 sn donma bekçisi
        t!("30 saniyelik donma bekçisi (0xC0000005): bir kare ya da shader derlemesi 30 sn'den uzun takıldı. Tekrar Oyna'ya bas, derlenen shader'lar kayıtlı. Oyun içinde oluyorsa arka plandaki ağır programları kapat.",
           "30-second hang watchdog (0xC0000005): a frame or shader compile stalled for over 30 s. Press Play again, compiled shaders are kept. If it happens mid-game, close heavy background apps.")
    } else if son.contains("d3d12 xdxr error") || son.contains("887e0003") {
        t!("Direct3D 12 başlatılamadı. Sistem'den VODKA runtime'larını kontrol et, Windows Grafik Ayarları'nda vodka.exe'yi Yüksek performans (NVIDIA) yap, RivaTuner/MSI Afterburner'ı kapat.",
           "Direct3D 12 failed to start. Check VODKA runtimes on the System page, set vodka.exe to High performance (NVIDIA) in Windows Graphics Settings, and close RivaTuner/MSI Afterburner.")
    } else if u32_kod == Some(0xC000_0005) {
        t!("Bellek erişim hatası (0xC0000005). VRAM/RAM taşması, uyumsuz mod (dxgi.dll/winmm.dll) veya yanlış paket/sürücüden olur (AMD'de larp-amd gerekir, NVIDIA'da shader belleği).",
           "Memory access violation (0xC0000005). Caused by VRAM/RAM exhaustion, a clashing mod (dxgi.dll/winmm.dll), or wrong build/driver (AMD needs larp-amd; NVIDIA needs shader heap).")
    } else if u32_kod == Some(0xC000_0409) {
        t!("Hızlı güvenlik kapanışı (0xC0000409). Uyumsuz DLL veya mod varsa Modlar sayfasından kapatıp tekrar dene.",
           "Fast-fail exit (0xC0000409). Disable any incompatible DLL or mod on the Mods page and try again.")
    } else if u32_kod == Some(0xC000_001D) {
        t!("İşlemci komut hatası (0xC000001D). Bu derleme işlemcide AVX2 desteği gerektiriyor.",
           "Illegal CPU instruction (0xC000001D). This build requires AVX2 support on the processor.")
    } else if son.contains("panicked") {
        t!("larp bir hatayla kapandı. Rapor sayfasından 'Hata paketi hazırla'ya basıp paylaşabilirsin.",
           "larp closed with an error. Use 'Make a bug report' on the Report page to share logs.")
    } else {
        let kod_yazi = match (kod, u32_kod) {
            (Some(k), Some(u)) if k < 0 => format!("0x{u:08X}"),
            (Some(k), _) => k.to_string(),
            _ => "?".into(),
        };
        t!("Oyun beklenmedik şekilde kapandı (kod {}). Tekrar dene; sürerse Rapor sayfasından hata paketi hazırla.",
           "The game closed unexpectedly (code {}). Try again; if it repeats, make a bug report on the Report page.",
           kod_yazi)
    };
    Some(neden)
}

/// larp'ın `data\7952987A\crashes.log` dosyasındaki son çökme kaydı (bütün larp tabanlı portlar aynı biçimi yazar:
/// "unix time N, process P" başlığı, "unhandled exception 0x... at modul+0x...", "memory watch ... (105%)").
#[derive(Debug, Default, PartialEq)]
pub struct Cokme {
    pub zaman: u64,
    /// çöken yer: "dxgi.dll+0x1f2a3"
    pub yer: Option<String>,
    /// kart belleğinin bütçeye oranı (son ölçüm), yüzde
    pub vram_yuzde: Option<u32>,
    pub gpu_gitti: bool,
}

/// Adaylardan en yeni kaydı okur; yalnız `simdi`den en çok `pencere_sn` önce yazıldıysa (eski bir çökme bu
/// kapanışın nedeni sayılmaz). Başka portun kayıt yeri bilinmediği için birkaç aday verilebilir.
pub fn cokme_oku(adaylar: &[PathBuf], simdi: u64, pencere_sn: u64) -> Option<Cokme> {
    adaylar
        .iter()
        .filter_map(|y| fs::read(y).ok())
        .filter_map(|b| {
            let bas = b.len().saturating_sub(256 * 1024);
            cokme_coz(&String::from_utf8_lossy(&b[bas..]))
        })
        .filter(|c| c.zaman + pencere_sn >= simdi && c.zaman <= simdi + 60)
        .max_by_key(|c| c.zaman)
}

fn cokme_coz(metin: &str) -> Option<Cokme> {
    let i = metin.rfind("unix time ")?;
    let blok = &metin[i..];
    let zaman = blok["unix time ".len()..].split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()?;
    let kucuk = blok.to_ascii_lowercase();
    let yer = kucuk.find("unhandled exception ").and_then(|j| {
        let satir = blok[j..].lines().next()?;
        let k = satir.find(" at ")?;
        let t = satir[k + 4..].split_whitespace().next()?;
        (t.contains('+') || t.to_ascii_lowercase().ends_with(".dll") || t.to_ascii_lowercase().ends_with(".exe")).then(|| t.to_string())
    });
    let vram_yuzde = kucuk.find("the card's memory ").and_then(|j| {
        let satir = &kucuk[j..kucuk[j..].find('\n').map_or(kucuk.len(), |n| j + n)];
        let a = satir.find('(')?;
        let z = satir[a + 1..].find('%')?;
        satir[a + 1..a + 1 + z].trim().parse().ok()
    });
    let gpu_gitti = kucuk.contains("device removed") || kucuk.contains("0x887a0005") || kucuk.contains("0x887a0006") || kucuk.contains("0x887a0007");
    Some(Cokme { zaman, yer, vram_yuzde, gpu_gitti })
}

/// Çöken dosyaya göre oyuncunun yapacağı şey. Port/oyun kodunda çöktüyse `None`: çıkış kodunun açıklaması kalır.
pub fn cokme_aciklama(c: &Cokme) -> Option<String> {
    if c.vram_yuzde.is_some_and(|v| v >= 100) {
        return Some(t!(
            "Ekran kartı belleği doldu (bütçenin %{}'i). Grafik'te akış bütçesini düşür ya da Series S ve daha düşük doku seç.",
            "The graphics card's memory was full ({}% of the budget). Lower the stream budget in Graphics, or pick Series S and lower textures.",
            c.vram_yuzde.unwrap_or(100)
        ));
    }
    let modul = c.yer.as_deref()?.split('+').next()?.to_ascii_lowercase();
    let m = modul.as_str();
    Some(if m == "dxgi.dll" {
        t!("Oyun dxgi.dll içinde çöktü. Bu dosya bir moda ait (OptiScaler, eziogg, DLSS 5 ya da Menyoo): Modlar'dan o modu kapatıp tekrar dene.",
           "The game crashed inside dxgi.dll. That file belongs to a mod (OptiScaler, eziogg, DLSS 5 or Menyoo): turn it off in Mods and try again.")
    } else if m == "winmm.dll" {
        t!("Oyun winmm.dll içinde çöktü (MFG Unlocker ya da Türkçe yama). Kare üretimini kapat ya da Modlar'dan son kurduğun modu kapatıp tekrar dene.",
           "The game crashed inside winmm.dll (MFG Unlocker or the Turkish patch). Turn off frame generation or the last mod you installed and try again.")
    } else if m == "xinput1_4.dll" || m == "vise_core.dll" || m == "vicehook.dll" || m.ends_with(".asi") {
        t!("Oyun bir script modunda çöktü ({}). Modlar'dan son kurduğun modu (Kerosene, VISE, eklentileri) kapatıp tekrar dene.",
           "The game crashed in a script mod ({}). Turn off the last mod you installed (Kerosene, VISE, plugins) in Mods and try again.", modul)
    } else if m.starts_with("nvngx") || m.starts_with("sl.") || m.starts_with("amd_fidelityfx") || m.starts_with("libxess") {
        t!("Oyun ölçekleme / kare üretimi dosyasında çöktü ({}). Kare üretimini kapat ya da Grafik'te başka bir ölçekleyici seç.",
           "The game crashed in an upscaling / frame generation file ({}). Turn off frame generation or pick another upscaler in Graphics.", modul)
    } else if m.starts_with("nvwgf2um") || m.starts_with("nvoglv") || m.starts_with("nvlddmkm") || m.starts_with("nvgpucomp") {
        t!("Oyun NVIDIA sürücüsünde çöktü. Sürücünü güncelle (olmazsa bir önceki sürüme dön) ve Sistem sayfasından NVIDIA shader belleğini ayarla.",
           "The game crashed in the NVIDIA driver. Update your driver (or roll back one version) and set NVIDIA shader memory on the System page.")
    } else if m.starts_with("amdxc") || m.starts_with("amdxx") || m.starts_with("atidxx") || m.starts_with("amdvlk") {
        t!("Oyun AMD sürücüsünde çöktü. Sürücünü güncelle; RX 9000 kartlarda bilinen bir hata var, VODKA 0.4.7 ve sonrası bunu düzeltti.",
           "The game crashed in the AMD driver. Update your driver; RX 9000 cards have a known bug, fixed in VODKA 0.4.7 and later.")
    } else if m.starts_with("igd") || m.starts_with("igc") || m.starts_with("igxe") {
        t!("Oyun Intel ekran kartı sürücüsünde çöktü. Sürücünü güncelle; dizüstündeysen oyunun asıl ekran kartında açıldığından emin ol.",
           "The game crashed in the Intel graphics driver. Update your driver; on a laptop make sure the game runs on the dedicated GPU.")
    } else if m == "d3d12core.dll" || m == "d3d12.dll" {
        t!("Oyun Direct3D 12 içinde çöktü. Ekran kartı sürücünü güncelle; sürerse Sistem sayfasından paketi onar.",
           "The game crashed inside Direct3D 12. Update your graphics driver; if it keeps happening, repair the package on the System page.")
    } else {
        return None;
    })
}

/// Oyun açıkken: kaç pipeline (shader) hâlâ hazırlanıyor. play.log.err'in son "being made" sayısı.
pub fn derleniyor(log_dir: &Path) -> Option<u32> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = fs::File::open(log_dir.join("play.log.err")).ok()?;
    let boy = f.metadata().ok()?.len();
    f.seek(SeekFrom::Start(boy.saturating_sub(64 * 1024))).ok()?;
    let mut b = Vec::new();
    f.read_to_end(&mut b).ok()?;
    let s = String::from_utf8_lossy(&b);
    let l = s.lines().rev().find(|l| l.contains(" being made)"))?;
    let i = l.find(" being made)")?;
    l[..i].rsplit('(').next()?.trim().parse().ok()
}

/// Açılıştaki shader hazırlığının durumu (play.log.err'den).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Derleme {
    /// önceki oyunların listesinden kuyruğa alınan
    pub toplam: u32,
    /// hâlâ yapılan
    pub kalan: u32,
    pub isci: u32,
    /// saniyede biten (son iki ölçümden)
    pub hiz: u32,
    /// ilk açılış: önceki oyunlardan liste yok, shader'lar oynadıkça sıraya girer (toplam bilinmez)
    pub ilk: bool,
}

impl Derleme {
    pub fn yapilan(&self) -> u32 {
        self.toplam.saturating_sub(self.kalan)
    }
    /// Gerçekçi kalan süre tahmini (sn).
    /// İlk ~3.000 ağır shader 1-5/sn hızla derlenip ardından kalan 50.000+ shader hızla aktığı için
    /// ham `kalan / hiz` başta "900 dk" gibi abartılı sayılar üretiyordu. Ortalama ~50/sn taban tempo
    /// (~30 dk / 88k) ve 35 dk tavan uygulanır; gerçek hız daha yüksekse anlık hız kullanılır.
    pub fn eta(&self) -> Option<u32> {
        if self.kalan == 0 {
            return Some(0);
        }
        let hiz = self.hiz.max(50);
        Some((self.kalan / hiz).max(1).min(35 * 60))
    }
}

fn saniye(satir: &str) -> Option<f64> {
    // 2026-12-06T12:58:29.499251Z
    let i = satir.find('T')?;
    let z = satir.get(i + 1..i + 16)?;
    let mut p = z.split(':');
    let s: f64 = p.next()?.parse::<f64>().ok()? * 3600.0 + p.next()?.parse::<f64>().ok()? * 60.0;
    Some(s + p.next()?.trim_end_matches(|c: char| !c.is_ascii_digit()).parse::<f64>().ok()?)
}

/// ANSI renk kodlarını siler ("workers\x1b[0m\x1b[2m=\x1b[0m15" → "workers=15").
fn renksiz(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut c = s.chars().peekable();
    while let Some(x) = c.next() {
        if x == '\x1b' {
            for y in c.by_ref() {
                if y.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            o.push(x);
        }
    }
    o
}

fn sayi_sonra(satir: &str, anahtar: &str) -> Option<u32> {
    let s = renksiz(satir);
    let i = s.find(&format!("{anahtar}="))? + anahtar.len() + 1;
    s[i..].chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().ok()
}

pub fn derleme_metinden(bas: &str, son: &str) -> Option<Derleme> {
    let mut d = Derleme::default();
    for l in bas.lines() {
        if l.contains("host pipeline workers: started") {
            d.isci = sayi_sonra(l, "workers").unwrap_or(0);
        }
        if l.contains("are queued") {
            d.toplam = sayi_sonra(l, "queued").or_else(|| sayi_sonra(l, "listed")).unwrap_or(0);
        }
    }
    let satirlar: Vec<(Option<f64>, u32)> = son
        .lines()
        .filter_map(|l| {
            let i = l.find(" being made)")?;
            let n: u32 = l[..i].rsplit('(').next()?.trim().parse().ok()?;
            Some((saniye(l), n))
        })
        .collect();
    d.ilk = d.toplam == 0;
    let (t2, n2) = *satirlar.last()?;
    d.kalan = n2;
    if d.toplam < d.kalan {
        d.toplam = d.kalan;
    }
    if let (Some((Some(t1), n1)), Some(t2)) = (satirlar.len().checked_sub(2).map(|i| satirlar[i]), t2) {
        let dt = t2 - t1;
        if dt > 0.5 && n1 >= n2 {
            d.hiz = ((n1 - n2) as f64 / dt).round() as u32;
        }
    }
    Some(d)
}

/// Oyun açıkken: kaç shader kaldı, toplam, işçi, hız.
pub fn derleme_durumu(log_dir: &Path) -> Option<Derleme> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = fs::File::open(log_dir.join("play.log.err")).ok()?;
    let boy = f.metadata().ok()?.len();
    let mut bas = vec![0u8; boy.min(256 * 1024) as usize];
    f.read_exact(&mut bas).ok()?;
    f.seek(SeekFrom::Start(boy.saturating_sub(64 * 1024))).ok()?;
    let mut son = Vec::new();
    f.read_to_end(&mut son).ok()?;
    derleme_metinden(&String::from_utf8_lossy(&bas), &String::from_utf8_lossy(&son))
}

/// Kart belleği sınırı → larp'ın akış bütçesi (MB). Bütçe, oyunun akan doku ve modeller için ayırdığı
/// bellek; kartın geri kalanını görüntü tamponları, gölgeler ve ışın izleme kullanır (~2,5 GB). Oyunun kendi
/// bütçesi Series X'te 6236, Series S'te 3977 MB: üstündeki bir sayı hiçbir şeyi değiştirmez.
pub const VRAM_SINIR: [(u32, &str); 8] =
    [(0, "default"), (4, "1500"), (6, "2500"), (8, "3500"), (3800, "3800"), (10, "4500"), (12, "5500"), (16, "7000")];

/// Akış bütçesinin ekrandaki adı: "Sınırsız", "3500 MB · 8 GB kart", "3800 MB", elle yazılmışsa "2000 MB".
/// Değer MB'tır, kart belleği değil (09.12 Discord: "8" kart sınırı sanılıyordu): GB yalnız hangi karta uyduğunu söyler.
pub fn vram_adi(butce: &str) -> String {
    match VRAM_SINIR.iter().find(|(_, b)| *b == butce) {
        Some((0, _)) => t!("Sınırsız", "No limit"),
        Some((3800, _)) => "3800 MB".into(),
        Some((g, b)) => t!("{} MB · {} GB kart", "{} MB · {} GB card", b, g),
        None => format!("{butce} MB"),
    }
}

/// Oyunun kendi akış bütçesi (MB): larp'ın değeri yalnız düşürür, bunun üstü etkisizdir (larp run.rs, 09.12 denetim).
pub fn konsol_butcesi(series_x: bool) -> u32 {
    if series_x { 6236 } else { 3977 }
}

/// Seçilen konsolda bir etkisi olan seçenekler (Sınırsız dahil), döngü için.
pub fn vram_secenekleri(series_x: bool) -> Vec<&'static str> {
    VRAM_SINIR
        .iter()
        .map(|(_, b)| *b)
        .filter(|b| *b == "default" || b.parse::<u32>().is_ok_and(|mb| mb < konsol_butcesi(series_x)))
        .collect()
}

/// Değer seçilen konsolun bütçesinden büyük ya da eşitse etkisiz.
pub fn butce_etkisiz(butce: &str, series_x: bool) -> bool {
    butce.parse::<u32>().is_ok_and(|mb| mb >= konsol_butcesi(series_x))
}

/// Kartın belleğine uyan sınır (GB). 8 GB ve üstüne sınır gerekmez.
pub fn vram_oneri(vram_gb: f32) -> &'static str {
    if vram_gb <= 0.0 || vram_gb >= 7.5 {
        "default"
    } else if vram_gb < 5.0 {
        "1500"
    } else {
        "2500"
    }
}

#[cfg(test)]
mod test {
    use super::*;

    static GIMZZY_EV_KILIT: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn paket(ad: &str) -> (PathBuf, Paket) {
        let d = std::env::temp_dir().join(format!("rampa-baslat-{ad}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("bin")).unwrap();
        fs::write(d.join("bin").join("larp.exe"), b"MZ").unwrap();
        fs::write(d.join("bin").join("launch.ps1"), b"").unwrap();
        fs::write(d.join("game-dir.txt"), "C:\\Oyun\r\n").unwrap();
        (d.clone(), Paket::ac(&d).unwrap())
    }

    #[test]
    fn derleme_ilerlemesi_logdan() {
        // larp 1.1.6'nın gerçek satırları (renk kodlarıyla)
        let bas = "\x1b[2m2026-12-06T12:58:23.366712Z\x1b[0m \x1b[32m INFO\x1b[0m \x1b[2mlarp_gpu::pipeline::make\x1b[0m\x1b[2m:\x1b[0m host pipeline workers: started \x1b[3mworkers\x1b[0m\x1b[2m=\x1b[0m15\n\
                   \x1b[2m2026-12-06T12:58:25.733794Z\x1b[0m \x1b[32m INFO\x1b[0m larp_gpu::pipeline::make: pipelines: those of the title's creations in earlier runs are queued \x1b[3mlisted\x1b[0m\x1b[2m=\x1b[0m88716 \x1b[3mqueued\x1b[0m\x1b[2m=\x1b[0m88716 \x1b[3mquad_mask_variants\x1b[0m\n";
        let son = "\x1b[2m2026-12-06T12:58:29.499251Z\x1b[0m larp_gpu::host: 60.0 fps, 16.7 ms/frame (...), 1 draws/frame; dropped per frame: 0 without a host pipeline (38022 being made), 0 indirect executions\n\
                   \x1b[2m2026-12-06T12:58:35.181730Z\x1b[0m larp_gpu::host: 60.0 fps, 16.7 ms/frame (...), 11 draws/frame; dropped per frame: 0 without a host pipeline (36452 being made), 0 indirect executions\n";
        let d = derleme_metinden(bas, son).unwrap();
        assert_eq!((d.toplam, d.kalan, d.isci), (88716, 36452, 15));
        assert_eq!(d.yapilan(), 52264);
        assert_eq!(d.hiz, 276, "(38022-36452)/5,68 sn");
        assert_eq!(d.eta(), Some(132));
        assert!(!d.ilk);
        // İlk 3k ağır shader aşamasında hız 1-2/sn iken "900 dk" yerine gerçekçi ~29 dk tahmini verilir
        let yavas = Derleme { toplam: 88_000, kalan: 87_000, isci: 12, hiz: 1, ilk: false };
        let e = yavas.eta().unwrap();
        assert!((1500..=2100).contains(&e), "yavaş başlangıçta ~25-35 dk olmalı, gelen: {e} sn");
        assert!(derleme_metinden(bas, "fps yok").is_none());
        // ilk açılış (Gimzzy, 06.12): liste yok, toplam = kalan
        let ilk = derleme_metinden("x pipelines: those of the title's creations in earlier runs are queued listed=0 queued=0 warm=All
", son).unwrap();
        assert!(ilk.ilk && ilk.toplam == ilk.kalan);
    }

    #[test]
    fn dilih_ortami_kendi_baslaticisiyla_ayni() {
        let (d, p) = paket("dilih");
        fs::write(d.join("larp-launcher.exe"), b"MZ").unwrap();
        fs::write(d.join(".rampa-dilih-surum"), "v1.2.4.2\r\n").unwrap();
        // dilih bin\streamline'ı paketle getirir: resmi larp dalı burada LARP_FG_BACKEND=streamline'a zorluyordu
        fs::create_dir_all(d.join("bin").join("streamline")).unwrap();
        for f in crate::mfg::SL_DOSYALAR {
            fs::write(d.join("bin").join("streamline").join(f), b"x").unwrap();
        }
        assert!(p.dilih());
        let mut a = Ayar::default();
        a.ek.insert("ek_derleyici".into(), "default".into());
        let o = larp_ortam(&p, &a, &secenekler(&d));
        let bul = |k: &str| o.iter().find(|(x, _)| x == k).map(|(_, v)| v.as_str());
        // dilih başlatıcısının varsayılanları (launcher.ini yok)
        assert_eq!(bul("LARP_NO_VIGNETTE"), Some("1"));
        assert_eq!(bul("LARP_MFG_UNLOCKER"), Some("0"));
        assert_eq!(bul("LARP_SHARPEN_MODE"), Some("nis"));
        assert_eq!(bul("LARP_FG_BACKEND"), None, "dilih'in varsayılanı Native");
        assert_eq!(bul("LARP_DISPLAY_MODE"), Some("borderless"), "dilih başlatıcısının varsayılanı kenarlıksız");
        // dilih'te olmayan / ayarını kilitleyen değişkenler verilmez; otomatik derleyici sayısı da
        for k in ["LARP_DS_TRIGGERS", "LARP_MOUSE_CAMERA", "LARP_KEYBOARD_DRIVING", "LARP_PRELOAD_THREADS"] {
            assert_eq!(bul(k), None, "{k}");
        }
        assert_eq!(bul("LARP_LOG_DIR"), Some(d.join("logs").display().to_string()).as_deref());
        assert_eq!(bul("LARP_VERSION"), Some("1.2.4"));
        // Rampa'nın tuş simgesi seçimi ve eğiticisi dilih'e verilmez (dilih'in kendi ayarı)
        assert_eq!(bul("LARP_PROMPTS"), None);
        assert_eq!(bul("LARP_TRAINER"), None);
        assert_eq!(bul("LARP_CACHE_DIR"), Some(d.join("cache").display().to_string()).as_deref());
        // sağ çubuk seçen oyuncu
        a.fare_1e1 = false;
        let o = larp_ortam(&p, &a, &secenekler(&d));
        assert!(o.iter().any(|(k, v)| k == "LARP_MOUSE_MODE" && v == "stick"));
        // dilih'in kendi MFG Unlocker'ı (bin\mfg\winmm.dll): Rampa açmaz/kapatmaz, launcher.ini karar verir
        fs::create_dir_all(d.join("bin").join("mfg")).unwrap();
        fs::write(d.join("bin").join("mfg").join("winmm.dll"), b"MZ").unwrap();
        let md = crate::mfg::durum(&d.join("bin"));
        assert!(md.kurulu && md.yabanci, "dilih'in MFG'si paketin");
        let o = larp_ortam(&p, &a, &secenekler(&d));
        assert!(o.iter().any(|(k, v)| k == "LARP_MFG_UNLOCKER" && v == "0"), "launcher varsayılanı kapalı");
        fs::remove_file(d.join("bin").join("mfg").join("winmm.dll")).unwrap();
        // HelixSR FG kuruluysa dilih'in MFG Unlocker'ı launcher'da açık olsa da kapatılır
        fs::write(d.join("bin").join(crate::helix::IZ), "3.4.1
").unwrap();
        let o = larp_ortam(&p, &a, &secenekler(&d));
        assert!(o.iter().any(|(k, v)| k == "LARP_MFG_UNLOCKER" && v == "0"));
        fs::remove_file(d.join("bin").join(crate::helix::IZ)).unwrap();
        // Rampa'nın MFG kartı kurduysa dilih o DLL'i kendisi bulur: yalnız açılır
        fs::create_dir_all(d.join("bin").join("mfg")).unwrap();
        fs::write(crate::mfg::dll_yolu(&d.join("bin")), b"MZ").unwrap();
        let o = larp_ortam(&p, &a, &secenekler(&d));
        assert!(o.iter().any(|(k, v)| k == "LARP_MFG_UNLOCKER" && v == "1"));
        assert!(!o.iter().any(|(k, _)| k == "LARP_MFG_UNLOCKER_DLL"));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn dilih_truekeys_mnk_bindings_ve_native_input() {
        let (d, p) = paket("dilih-tk");
        fs::write(d.join("larp-launcher.exe"), b"MZ").unwrap();
        fs::write(d.join(".rampa-dilih-surum"), "v1.3.2\r\n").unwrap();
        assert!(p.dilih());
        fs::write(d.join("bin").join("bindings.ini"), "MoveUp = W\n").unwrap();
        // Launcher'da bindings seçili değil: Rampa paketin bin\bindings.ini'sini vermeli.
        let launcher = d.join("launcher");
        fs::create_dir_all(&launcher).unwrap();
        fs::write(launcher.join("launcher.ini"), "console=series-s\n").unwrap();
        crate::dilih::TEST_DIR.with(|t| *t.borrow_mut() = Some(launcher.clone()));
        let oyun = d.join("oyun");
        fs::create_dir_all(&oyun).unwrap();
        fs::write(oyun.join("game_scarlett_master.exe"), b"MZ_GAME").unwrap();
        fs::write(oyun.join("amd_fidelityfx_loader_xbox.dll"), b"MZ_TK").unwrap();
        fs::write(oyun.join("amd_fidelityfx_loader_xbox_original.dll"), b"MZ_ORIG").unwrap();
        fs::write(oyun.join("input_icons_truekeys.gfx"), b"GFX").unwrap();
        p.oyun_yaz(&oyun).unwrap();
        let a = Ayar::default();
        let o = larp_ortam(&p, &a, &secenekler(&d));
        let bul = |k: &str| o.iter().find(|(x, _)| x == k).map(|(_, v)| v.as_str());
        assert_eq!(
            bul("LARP_MNK_BINDINGS"),
            Some(d.join("bin").join("bindings.ini").display().to_string()).as_deref(),
            "TrueKeys için dilih'in WM_INPUT dosyası verilir"
        );
        assert_eq!(bul("LARP_NATIVE_INPUT"), None, "çift native input kapalı");
        crate::dilih::TEST_DIR.with(|t| *t.borrow_mut() = None);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn dilih_oncelik_degerleri() {
        assert_eq!(oncelik_degeri(Some("above")), 0x8000);
        assert_eq!(oncelik_degeri(Some("high")), 0x80);
        assert_eq!(oncelik_degeri(Some("normal")), 0);
        assert_eq!(oncelik_degeri(None), 0);
    }

    #[test]
    fn gimzzy_yeniden_derlemesi_tuslarini_alir() {
        // KeyboardFix+Stability: COPYRIGHT-GIMZZY.txt yok, CHANGES.txt "GIMZZY larp 3.0.0"; exe Gimzzy'nin.
        // LARP_MNK_BINDINGS verilmezse klavye/fare çalışmaz (07.12, Yiğit). Kayıt yeri pakette kalır.
        let (d, p) = paket("gimzzy-kbfix");
        fs::write(d.join("CHANGES.txt"), "\u{feff}GIMZZY larp 3.0.0 - CHANGES (2026-12-07)\n").unwrap();
        fs::write(d.join("options.ini"), "frame_rate = 60\nkeyboard = on\n").unwrap();
        assert!(!p.gimzzy() && p.gimzzy_tabani());
        assert_eq!(p.data_dir(), d.join("data"), "kayıtlar yerinde kalır");
        let o = larp_ortam(&p, &Ayar::default(), &secenekler(&d));
        let bul = |k: &str| o.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
        assert_eq!(bul("LARP_MNK_BINDINGS"), Some(d.join("bin").join("bindings.ini").display().to_string()));
        assert_eq!(bul("LARP_DATA_DIR"), Some(d.join("data").display().to_string()));
        assert!(bul("LARP_MOUSE_CAMERA").is_none() && bul("LARP_TRAINER").is_none());
    }

    #[test]
    fn gimzzy_paketi() {
        let _kilit = GIMZZY_EV_KILIT.lock().unwrap_or_else(|e| e.into_inner());
        let (d, p) = paket("gimzzy");
        assert!(!p.gimzzy());
        assert_eq!(p.data_dir(), d.join("data"));
        fs::write(d.join("COPYRIGHT-GIMZZY.txt"), "x").unwrap();
        let ev = d.join("appdata").join("GimzzyLarp");
        std::env::set_var("RAMPA_GIMZZY_EV", &ev);
        assert!(p.gimzzy());
        assert_eq!(p.data_dir(), ev.join("data"));
        assert_eq!(p.log_dir(), ev.join("logs"));
        assert_eq!(p.ayar_dosyasi(), ev.join("data").join("7952987A").join("settings.ini"));
        assert_eq!(p.cache_dir(), d.join("cache"), "cache-dir.txt yoksa paketin cache'i");
        // eski data\ bir kez kopyalanır, cache-dir.txt 'default' yazılır
        fs::create_dir_all(d.join("data").join("7952987A").join("saves")).unwrap();
        fs::write(d.join("data").join("7952987A").join("saves").join("s0"), "kayit").unwrap();
        p.gimzzy_hazirla().unwrap();
        assert_eq!(fs::read_to_string(ev.join("data").join("7952987A").join("saves").join("s0")).unwrap(), "kayit");
        assert_eq!(fs::read_to_string(ev.join("cache-dir.txt")).unwrap().trim(), "default");
        assert!(d.join("data").exists(), "eski klasör yerinde kalır");
        fs::write(ev.join("cache-dir.txt"), "C:\\GimzzyLarpCache\r\n").unwrap();
        assert_eq!(p.cache_dir(), PathBuf::from(r"C:\GimzzyLarpCache"));
        fs::write(ev.join("cache-dir.txt"), "Q:\\yok\r\n").unwrap();
        assert_eq!(p.cache_dir(), d.join("cache"), "sürücü yoksa paketin cache'i");
        // options.ini fazladan anahtarları ve ortam: launch.ps1 ile aynı
        fs::write(d.join("options.ini"), "frame_rate = 40
recording_threads = 5
keyboard = on
shader_wait = skip
ray_tracing = reduced
graphics = ultra
").unwrap();
        fs::create_dir_all(d.join("bin").join("mfg")).unwrap();
        fs::write(d.join("bin").join("mfg").join("MFGUnlocker.dll"), "MZ").unwrap();
        let s = secenekler(&d);
        let o = larp_ortam(&p, &Ayar::default(), &s);
        let bul = |k: &str| o.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
        assert_eq!(bul("LARP_DATA_DIR"), Some(ev.join("data").display().to_string()));
        assert_eq!(bul("LARP_FRAME_RATE").as_deref(), Some("40"));
        assert_eq!(bul("LARP_SUBRENDER_WORKERS").as_deref(), Some("5"));
        assert_eq!(bul("LARP_MNK_BINDINGS"), Some(d.join("bin").join("bindings.ini").display().to_string()));
        assert_eq!(bul("LARP_PIPELINE_WAIT").as_deref(), Some("0"));
        assert_eq!(bul("LARP_RAY_TRACING").as_deref(), Some("reduced"));
        assert_eq!(bul("LARP_GRAPHICS").as_deref(), Some("ultra"));
        assert_eq!(bul("LARP_MFG_UNLOCKER"), Some(d.join("bin").join("mfg").join("MFGUnlocker.dll").display().to_string()));
        assert_eq!(bul("LARP_KEY_PROMPTS").as_deref(), Some("on"), "klavyeyle oynayana Gimzzy'de de klavye tuşları");
        let mut kol = Ayar::default();
        kol.kol = true;
        kol.istem = "xbox".into();
        let o_kol = larp_ortam(&p, &kol, &s);
        assert!(o_kol.iter().any(|(k, v)| k == "LARP_KEY_PROMPTS" && v == "off"), "kolla oynayana klavye simgeleri kapalı");
        assert!(o_kol.iter().all(|(k, _)| k != "LARP_MNK_BINDINGS"), "kol modunda bindings verilmez");
        for k in ["LARP_MOUSE_CAMERA", "LARP_TRAINER", "LARP_MFG_UNLOCKER_DLL", "LARP_FG_BACKEND"] {
            assert!(bul(k).is_none(), "{k} Gimzzy'de verilmez");
        }
        // Gimzzy 3: launch.ps1 DLL'i LARP_MFG_UNLOCKER_DLL'e verir ve bin\extra-env.txt'i okur
        let eski_betik = fs::read(d.join("bin").join("launch.ps1")).ok();
        fs::write(d.join("bin").join("launch.ps1"), "$extraEnv = Join-Path $bin 'extra-env.txt'\r\n$env:LARP_MFG_UNLOCKER_DLL = $mfg\r\n").unwrap();
        fs::write(d.join("bin").join("extra-env.txt"), "\u{feff}LARP_OWNED=9PN4LLBR8RCH,9PLVSSH8849X\r\n# LARP_YORUM=1\r\n  LARP_KEPT_MIPS_MB = 768 \r\nLARP_FRAME_RATE=30\r\nBASKA=1\r\n").unwrap();
        let o3 = larp_ortam(&p, &Ayar::default(), &s);
        let bul3 = |k: &str| o3.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
        assert_eq!(bul3("LARP_MFG_UNLOCKER_DLL"), Some(d.join("bin").join("mfg").join("MFGUnlocker.dll").display().to_string()));
        assert!(bul3("LARP_MFG_UNLOCKER").is_none());
        assert_eq!(bul3("LARP_OWNED").as_deref(), Some("9PN4LLBR8RCH,9PLVSSH8849X"));
        assert_eq!(bul3("LARP_KEPT_MIPS_MB").as_deref(), Some("768"));
        assert_eq!(bul3("LARP_FRAME_RATE").as_deref(), Some("40"), "Rampa'nın verdiği değer kalır");
        assert!(bul3("LARP_YORUM").is_none() && bul3("BASKA").is_none());
        assert_eq!(o3.iter().filter(|(a, _)| a == "LARP_FRAME_RATE").count(), 1);
        match eski_betik {
            Some(b) => fs::write(d.join("bin").join("launch.ps1"), b).unwrap(),
            None => { let _ = fs::remove_file(d.join("bin").join("launch.ps1")); }
        }
        let _ = fs::remove_file(d.join("bin").join("extra-env.txt"));
        // settings.ini'deki keyboard_prompts da açılır (değişken tutmazsa)
        let ini = ev.join("data").join("7952987A").join("settings.ini");
        fs::write(&ini, "[picture]
; Values: default, off, on.
keyboard_prompts = default

[untested]
x = default
").unwrap();
        gimzzy_tus_simgesi(&p, &Ayar::default(), &s);
        assert_eq!(crate::grafik::deger(&ini, "keyboard_prompts"), "on");
        gimzzy_tus_simgesi(&p, &kol, &s);
        assert_eq!(crate::grafik::deger(&ini, "keyboard_prompts"), "off", "kola geçince klavye simgeleri kapanır");
        // Gimzzy 3: larp.exe LARP_KEY_ICONS okuyorsa key_icons yazılır ve o değişken verilir
        let exe = d.join("bin").join("larp.exe");
        let eski_exe = fs::read(&exe).ok();
        fs::write(&exe, b"MZ...LARP_MEMORY_SAVERkey_iconsKeyboard icons...LARP_KEY_ICONSreflex").unwrap();
        gimzzy_tus_simgesi(&p, &Ayar::default(), &s);
        assert_eq!(crate::grafik::deger(&ini, "key_icons"), "on");
        assert!(!fs::read_to_string(&ini).unwrap().contains("keyboard_prompts"), "eski ad silinir (unknown key uyarısı)");
        assert!(fs::read_to_string(&ini).unwrap().contains("x = default"), "diğer satırlar kalır");
        let o4 = larp_ortam(&p, &Ayar::default(), &s);
        assert!(o4.iter().any(|(k, v)| k == "LARP_KEY_ICONS" && v == "on"));
        assert!(o4.iter().all(|(k, _)| k != "LARP_KEY_PROMPTS"));
        match eski_exe { Some(b) => fs::write(&exe, b).unwrap(), None => { let _ = fs::remove_file(&exe); } }
        // modun Backspace menüsü F24'e
        fs::write(d.join("bin").join("RTX40MFG-UI.ini"), "[Overlay]
ToggleKey=8
Scale=1
").unwrap();
        gimzzy_mfg_menu(&p).unwrap();
        let ui = fs::read_to_string(d.join("bin").join("RTX40MFG-UI.ini")).unwrap();
        assert_eq!(ui, "[Overlay]\r\nToggleKey=118\r\nFirstLaunchMenuShown=1\r\nScale=1\r\n");
        std::env::remove_var("RAMPA_GIMZZY_EV");
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn vram_sinir_adlari() {
        assert_eq!(vram_adi("default"), "Sınırsız");
        assert!(vram_adi("3500").starts_with("3500 MB"), "değer MB gösterilir, kart belleği sanılmaz");
        // Series S'in kendi bütçesi 3977 MB: 4500/5500/7000 etkisiz, döngüde yok; Series X'te yalnız 7000 etkisiz
        assert_eq!(vram_secenekleri(false), ["default", "1500", "2500", "3500", "3800"]);
        assert_eq!(vram_secenekleri(true), ["default", "1500", "2500", "3500", "3800", "4500", "5500"]);
        assert!(butce_etkisiz("7000", true) && butce_etkisiz("4500", false) && !butce_etkisiz("3800", false) && !butce_etkisiz("default", false));
        assert_eq!(vram_adi("2000"), "2000 MB");
        assert_eq!(vram_oneri(4.0), "1500");
        assert_eq!(vram_oneri(6.0), "2500");
        assert_eq!(vram_oneri(8.0), "default");
        // her bütçe launch.ps1'in kabul ettiği biçimde
        for (_, b) in VRAM_SINIR {
            assert!(b == "default" || (b.len() <= 7 && b.parse::<u32>().unwrap() > 0));
        }
    }

    #[test]
    fn varsayilan_bizim_klavye_fare_duzenimiz() {
        let (d, p) = paket("ortam");
        let a = Ayar::default();
        let s = secenekler(&d);
        let o = larp_ortam(&p, &a, &s);
        let bul = |k: &str| o.iter().find(|(a, _)| a == k).map(|(_, v)| v.as_str());
        assert_eq!(bul("LARP_MOUSE_CAMERA"), Some("direct"), "1:1 fare varsayılan");
        assert_eq!(bul("LARP_PROMPTS"), Some("keys"), "oyunda klavye tuşları varsayılan");
        assert!(bul("LARP_FRAME_RATE").is_none(), "resmi larp'ta F10 kare sınırı kilitlenmez");
        // kol seçilince tam gamepad modu + seçilen konsol tuş simgesi (xbox / playstation)
        let mut k = Ayar::default();
        k.kol = true;
        k.istem = "playstation".into();
        let o = larp_ortam(&p, &k, &s);
        assert!(o.iter().all(|(a, _)| a != "LARP_MOUSE_CAMERA"));
        assert_eq!(o.iter().find(|(a, _)| a == "LARP_CONTROLS").unwrap().1, "pad");
        assert_eq!(o.iter().find(|(a, _)| a == "LARP_KEYBOARD_DRIVING").unwrap().1, "0");
        assert_eq!(o.iter().find(|(a, _)| a == "LARP_PROMPTS").unwrap().1, "playstation");
        assert_eq!(o.iter().find(|(a, _)| a == "LARP_DS_TRIGGERS").unwrap().1, "1");
        // 1:1 kapalı: larp 1.1.10'un varsayılanı direct olduğu için stick açıkça verilir
        let mut f = Ayar::default();
        f.fare_1e1 = false;
        let o = larp_ortam(&p, &f, &s);
        assert_eq!(o.iter().find(|(a, _)| a == "LARP_MOUSE_CAMERA").unwrap().1, "stick");
        // larp v1.2.3-amd.2+: options.ini fsr_fg_version -> LARP_FSR_FG_VERSION
        fs::write(d.join("options.ini"), "fsr_fg_version = 3.1\r\n").unwrap();
        let s2 = secenekler(&d);
        assert_eq!(s2.fsr_fg_surum, "3.1");
        let o2 = larp_ortam(&p, &a, &s2);
        assert_eq!(o2.iter().find(|(k, _)| k == "LARP_FSR_FG_VERSION").map(|(_, v)| v.as_str()), Some("3.1"));
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn vodka_rampa_akis_butcesi_uygulanir() {
        let mut a: Vec<String> = ["run", "x.exe", "--execute", "--console", "series-x", "--", "-skipToIIS"].map(String::from).to_vec();
        vodka_butce_uygula(&mut a, "3000");
        assert_eq!(a, ["run", "x.exe", "--execute", "--console", "series-x", "--stream-budget", "3000", "--", "-skipToIIS"]);
        // VODKA başlatıcısının değeri varsa Rampa'nınki geçer
        vodka_butce_uygula(&mut a, "2000");
        assert_eq!(a.iter().filter(|x| *x == "--stream-budget").count(), 1);
        assert!(a.windows(2).any(|w| w == ["--stream-budget", "2000"]));
    }

    #[test]
    fn argumanlar_launch_ps1_ile_ayni() {
        let (d, p) = paket("arg");
        let a = Ayar::default();
        fs::write(d.join("options.ini"), "; yorum\r\nframe_rate = 40\r\nstream_budget = 2000\r\n").unwrap();
        let s = secenekler(&d);
        assert_eq!(s.kare_hizi, "40");
        let v = larp_argumanlar(&p, &a, &s).unwrap();
        assert_eq!(v, ["run", "C:\\Oyun\\game_scarlett_master.exe", "--execute", "--console", "series-s",
                       "--stream-budget", "2000", "--", "-skipToIIS"]);
        let mut x = Ayar::default();
        x.series_x = true;
        x.intro = true;
        let v = larp_argumanlar(&p, &x, &secenekler(&d)).unwrap();
        assert!(!v.contains(&"-skipToIIS".to_string()));
        assert!(v.windows(2).any(|w| w == ["--console", "series-x"]), "Series X açıkça verilir (F10 seçimi ezilmesin): {v:?}");
        // bozuk değer varsayılana düşer
        fs::write(d.join("options.ini"), "frame_rate = 144\r\nstream_budget = abc\r\n").unwrap();
        let s = secenekler(&d);
        assert_eq!((s.kare_hizi.as_str(), s.akis_butcesi.as_str()), ("60", "default"));
        // tek anahtar yazımı yorumları korur
        fs::write(d.join("options.ini"), "; kare\r\nframe_rate = 60\r\n").unwrap();
        secenek_yaz(&d, "stream_budget", "3000").unwrap();
        secenek_yaz(&d, "frame_rate", "30").unwrap();
        let m = fs::read_to_string(d.join("options.ini")).unwrap();
        assert_eq!(m, "; kare\r\nframe_rate = 30\r\nstream_budget = 3000\r\n");
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn arguman_bolme_ve_derleme_sayisi() {
        assert_eq!(arg_bol(r#"-a "C:\Oyun Klasörü\x" -b"#), ["-a", r"C:\Oyun Klasörü\x", "-b"]);
        assert!(arg_bol("  ").is_empty());
        let d = std::env::temp_dir().join(format!("rampa-derle-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("play.log.err"),
            "x larp_gpu::host: 60.3 fps, ... 1 draws/frame; dropped per frame: 0 without a host pipeline (38368 being made), 0\n\
             x larp_gpu::host: 61.0 fps, ... 11 draws/frame; dropped per frame: 0 without a host pipeline (36217 being made), 0\n").unwrap();
        assert_eq!(derleniyor(&d), Some(36217));
        let _ = fs::remove_dir_all(d);
    }

    #[cfg(all(windows, rampa_tuslar))]
    #[test]
    fn tus_simgesi_dll_kosul_ve_koruma() {
        let (d, p) = paket("tuslar-dll");
        let bin = d.join("bin");
        let dll = bin.join("xinput1_4.dll");
        let s = secenekler(&d);
        let klavye = Ayar::default();
        let mut kol = Ayar::default();
        kol.kol = true;
        kol.istem = "xbox".into();

        // 1. Resmi larp ("Keyboard key caps" var) ve mod yok → DLL yazılmaz, tus_etkin=false
        fs::write(bin.join("larp.exe"), b"MZ...Keyboard key caps...").unwrap();
        let ortam = larp_ortam(&p, &klavye, &s);
        assert!(!tus_simgesi_dll_hazirla(&p, &ortam));
        assert!(!dll.exists(), "resmi larp'a xinput1_4.dll yazılmaz");

        // 1b. Resmi larp + mods\ViceHook.dll var → DLL yazılır (mod yükleyici için) AMA tus_etkin=false (çift kanca yok!)
        fs::create_dir_all(d.join("mods")).unwrap();
        fs::write(d.join("mods").join("ViceHook.dll"), b"MZ").unwrap();
        assert!(!tus_simgesi_dll_hazirla(&p, &ortam), "resmi larp'ta RAMPA_TUSLAR=0 kalır");
        assert!(dll.is_file(), "mod yükleyici için xinput1_4.dll yazılır");
        let _ = fs::remove_dir_all(d.join("mods"));
        assert!(!tus_simgesi_dll_hazirla(&p, &ortam));
        assert!(!dll.exists(), "mod kalkınca resmi larp'ta bizim DLL silinir");

        // 2. Gimzzy / simge çizmeyen larp ("Keyboard key caps" yok) + klavye → DLL yazılır, tus_etkin=true
        fs::write(d.join("COPYRIGHT-GIMZZY.txt"), "g").unwrap();
        fs::write(bin.join("larp.exe"), b"MZ...LARP_KEY_ICONS...").unwrap();
        let ortam_g = larp_ortam(&p, &klavye, &s);
        assert!(tus_simgesi_dll_hazirla(&p, &ortam_g));
        assert!(dll.is_file(), "Gimzzy + klavye için xinput1_4.dll yazılır");
        assert!(bizim_xinput_mi(&dll), "yazılan DLL bizim imzamızı taşır");
        assert_eq!(fs::read(&dll).unwrap(), TUSLAR_DLL);

        // 3. Kol kullanıcısı → bizim DLL silinir
        let ortam_kol = larp_ortam(&p, &kol, &s);
        assert!(!tus_simgesi_dll_hazirla(&p, &ortam_kol));
        assert!(!dll.exists(), "kol kullanıcısında bizim xinput1_4.dll silinir");

        // Kol kullanıcısında yeniden yazılmaz
        assert!(!tus_simgesi_dll_hazirla(&p, &ortam_kol));
        assert!(!dll.exists());

        // 4. Resmi larp'a geçilince önceden kalmış bizim DLL varsa silinir
        fs::write(&dll, TUSLAR_DLL).unwrap();
        fs::write(bin.join("larp.exe"), b"MZ...Keyboard key caps...").unwrap();
        let ortam_resmi = larp_ortam(&p, &klavye, &s);
        assert!(!tus_simgesi_dll_hazirla(&p, &ortam_resmi));
        assert!(!dll.exists(), "resmi larp'ta kalan bizim DLL silinir");

        // 5. Yabancı xinput1_4.dll → hem gerekli hem gereksiz durumda DOKUNULMAZ
        let yabanci = b"MZ_BASKA_BIRININ_XINPUT_DLL";
        fs::write(&dll, yabanci).unwrap();
        // 5a. Gimzzy + klavye (gerekli=true) → ezilmez
        fs::write(bin.join("larp.exe"), b"MZ...LARP_KEY_ICONS...").unwrap();
        assert!(tus_simgesi_dll_hazirla(&p, &ortam_g));
        assert_eq!(fs::read(&dll).unwrap(), yabanci, "yabancı DLL üzerine yazılmaz");
        // 5b. Kol kullanıcısı (gerekli=false) → silinmez
        assert!(!tus_simgesi_dll_hazirla(&p, &ortam_kol));
        assert_eq!(fs::read(&dll).unwrap(), yabanci, "yabancı DLL silinmez");

        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn crashes_log_son_kaydi_okunur() {
        // gerçek kayıtlar (larp-dilih 1.2.4.2 ve resmi larp 1.1.6), kısaltılmış
        let dilih = "unix time 1796762000, process 1\nlarp: unhandled exception 0xc0000005 at dxgi.dll+0x1234 (read 0x8)\n\n\
unix time 1796762490, process 22096\nlarp: unhandled exception 0xc0000005 at larp-image-b99f876b74d4a77f.dll+0x23cf683 (write 0x0: nothing mapped there)\n\
  #0  larp-image-b99f876b74d4a77f.dll+0x23cf683\n\
  memory watch, last look: the card's memory 7166 of a budget of 6795 MB (105%), shared 1375 MB; private 18486 MB\n";
        let c = cokme_coz(dilih).unwrap();
        assert_eq!(c.zaman, 1796762490, "son kayıt");
        assert_eq!(c.yer.as_deref(), Some("larp-image-b99f876b74d4a77f.dll+0x23cf683"));
        assert_eq!(c.vram_yuzde, Some(105));
        assert!(cokme_aciklama(&c).unwrap().contains("105"), "bellek doluluğu önce söylenir");
        let gpu = "unix time 1796538713, process 22328\nlarp: host GPU failure: host GPU device removed after 1 submissions (0x887A0007)\n";
        let g = cokme_coz(gpu).unwrap();
        assert!(g.gpu_gitti && g.yer.is_none() && cokme_aciklama(&g).is_none());
        // modül sınıfları
        let m = |yer: &str| cokme_aciklama(&Cokme { zaman: 1, yer: Some(yer.into()), vram_yuzde: Some(80), gpu_gitti: false });
        assert!(m("dxgi.dll+0x10").unwrap().contains("dxgi.dll"));
        assert!(m("nvwgf2umx.dll+0x10").unwrap().contains("NVIDIA"));
        assert!(m("amdxc64.dll+0x861b9f").unwrap().contains("AMD"));
        assert!(m("Kerosene.asi+0x5").is_some() && m("vise_core.dll+0x5").is_some());
        assert!(m("larp.exe+0x79406f").is_none() && m("vodka.exe+0x1").is_none(), "portun kendi kodu: çıkış kodu açıklaması kalır");
        // zaman penceresi: eski kayıt bu kapanışın nedeni sayılmaz
        let d = std::env::temp_dir().join(format!("rampa-crash-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&d);
        let f = d.join("crashes.log");
        fs::write(&f, dilih).unwrap();
        assert!(cokme_oku(&[f.clone()], 1796762490 + 60, 120).is_some());
        assert!(cokme_oku(&[f.clone()], 1796762490 + 600, 120).is_none());
        assert!(cokme_oku(&[d.join("yok.log")], 1796762490, 120).is_none());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn cikis_kodlari_cozulur() {
        assert!(cikis_aciklama(Some(0), None).is_none());
        assert!(cikis_aciklama(Some(199), None).is_none(), "199 = Gimzzy V4 F10 Restart now");
        let dll = cikis_aciklama(Some(0xC000_0135_u32 as i32), None).unwrap();
        assert!(dll.contains("0xC0000135") && dll.contains("D3D12Core.dll"));
        let init = cikis_aciklama(Some(0xC000_0142_u32 as i32), None).unwrap();
        assert!(init.contains("0xC0000142") && init.contains("OptiScaler"));
        let bp = cikis_aciklama(Some(0x8000_0003_u32 as i32), None).unwrap();
        assert!(bp.contains("0x80000003") && bp.contains("VRAM"));
        let av = cikis_aciklama(Some(0xC000_0005_u32 as i32), None).unwrap();
        assert!(av.contains("0xC0000005"));
        let ff = cikis_aciklama(Some(0xC000_0409_u32 as i32), None).unwrap();
        assert!(ff.contains("0xC0000409"));
        let avx = cikis_aciklama(Some(0xC000_001D_u32 as i32), None).unwrap();
        assert!(avx.contains("AVX2"));
        // sanal bellek, ardından gelen sürücü/dstorage hatasından önce söylenir
        let d = std::env::temp_dir().join(format!("rampa-cikis-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("play.log"), "dstorage: failed
The paging file is too small for this operation to complete. (os error 1455)
DXGI_ERROR_DEVICE_REMOVED
").unwrap();
        let pf = cikis_aciklama(Some(0xC000_0005_u32 as i32), Some(&d)).unwrap();
        assert!(pf.contains("page file") || pf.contains("sanal bellek"), "{pf}");
        // gerçek kayıt (VODKA 0.5.5, 11.12): zlib açma hatası, ardından oyun kodunda 0xC0000005
        fs::write(d.join("play.log"), "2026-12-11T15:06:33.845902Z  WARN larp_hle::modules::dstorage: dstorage: request failed: zlib options=0x1 offset=76025782272 source_size=20874 destination_size=65536 intermediate_size=0 tag=0 name=\"\" hr=0x8007000d
larp: unhandled exception 0xc0000005 at larp-image-b99f876b74d4a77f.dll+0x32cd692 (write 0x18: nothing mapped there)
").unwrap();
        let ds = cikis_aciklama(Some(0xC000_0005_u32 as i32), Some(&d)).unwrap();
        assert!(ds.contains("0x8007000D") && !ds.contains("VRAM"), "{ds}");
        // gerçek kayıt (VODKA 0.5.5 + eziogg, 11.12): RTSS kancası XeFG takas zincirinde çöktü
        fs::write(d.join("play.log"), "larp: first-chance exception 0xc0000005 at d3d11.dll+0x49fe1 (read 0xffffffffffffffff: outside the address space)
  #0  d3d11.dll+0x49fe1
  #2  RTSSHooks64.dll+0x44206
  #9  libxess_fg.dll+0x21f965
").unwrap();
        let rt = cikis_aciklama(Some(0xC000_0005_u32 as i32), Some(&d)).unwrap();
        assert!(rt.contains("RivaTuner"), "{rt}");
        // Oyna'da RTSS kapatma kuralı
        assert!(katman_kapatilmali(true, "off"), "kare üretimi modu kurulu");
        assert!(katman_kapatilmali(false, "4x") && katman_kapatilmali(false, "on"));
        assert!(!katman_kapatilmali(false, "off") && !katman_kapatilmali(false, "default") && !katman_kapatilmali(false, ""));
        fs::write(d.join("play.log"), "write failed: There is not enough space on the disk. (os error 112)
").unwrap();
        for satir in [
            "failed printing to stderr: İstenen hizmeti tamamlamak için yeterli sistem kaynağı yok. (os error 1450)
",
            "WARN larp_gpu::pipeline::make: pipelines: Windows commit headroom fell below 4 GiB; pausing drawn-pipeline
",
        ] {
            fs::write(d.join("play.log"), satir).unwrap();
            let r = cikis_aciklama(Some(0xC000_0005_u32 as i32), Some(&d)).unwrap();
            assert!(r.contains("page file") || r.contains("sanal bellek"), "{satir}: {r}");
        }
        fs::write(d.join("play.log"), "write failed: There is not enough space on the disk. (os error 112)
").unwrap();
        let dk = cikis_aciklama(Some(1), Some(&d)).unwrap();
        assert!(dk.contains("15 GB"), "{dk}");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn gimzzy_v4_ortam_ve_yerel_simgeler() {
        let _kilit = GIMZZY_EV_KILIT.lock().unwrap_or_else(|e| e.into_inner());
        let (d, p) = paket("gimzzy-v4");
        let bin = d.join("bin");
        fs::write(d.join("COPYRIGHT-GIMZZY.txt"), "g").unwrap();
        fs::write(d.join("CHANGES.txt"), "GIMZZY larp V4 - CHANGES (2026-12-07)\r\n").unwrap();
        fs::write(bin.join("larp.exe"), b"MZ...LARP_KEY_ICONS...LARP_PIPELINE_THREADS...LARP_PIPELINE_STARTUP_WAIT...prompts: key caps drawn into the icon movie...prompts: PlayStation symbols drawn into the icon movie...").unwrap();
        fs::write(d.join("options.ini"), "frame_rate = 60\r\nshader_wait = skip\r\ndetailed_log = on\r\n").unwrap();
        let ev = d.join("ev");
        let ini = ev.join("data").join("7952987A").join("settings.ini");
        fs::create_dir_all(ini.parent().unwrap()).unwrap();
        fs::write(&ini, "[picture]\r\nkey_icons = on\r\n").unwrap();
        std::env::set_var("RAMPA_GIMZZY_EV", &ev);

        let mut a = Ayar::default();
        a.ek.insert("ek_derleyici".into(), "8".into());
        let s = secenekler(&d);
        CORE_ULTRA.store(true, std::sync::atomic::Ordering::Relaxed);
        let o = larp_ortam(&p, &a, &s);
        CORE_ULTRA.store(false, std::sync::atomic::Ordering::Relaxed);
        let bul = |k: &str| o.iter().find(|(x, _)| x == k).map(|(_, v)| v.as_str());

        assert!(bul("LARP_FRAME_RATE").is_none(), "V4'te F10 kare sınırı kilitlenmez");
        assert!(bul("LARP_PROMPTS").is_none() && bul("LARP_PRELOAD_THREADS").is_none() && bul("LARP_PIPELINE_WAIT_MS").is_none());
        assert_eq!(bul("LARP_KEY_ICONS"), Some("keyboard"));
        assert_eq!(bul("LARP_PIPELINE_THREADS"), Some("8"));
        assert_eq!(bul("LARP_PIPELINE_STARTUP_WAIT"), Some("0"));
        assert_eq!(bul("LARP_SUBRENDER_WORKERS"), Some("5"), "Core Ultra otomatik 5 işçi");
        assert_eq!(bul("LARP_LOG"), Some("info,larp=trace"));
        assert_eq!(bul("LARP_CARD_TIMES"), Some("1"));

        // Eski key_icons = on uyarısı keyboard'a onarılır; PlayStation seçilince playstation yazılır
        gimzzy_tus_simgesi(&p, &a, &s);
        assert_eq!(crate::grafik::deger(&ini, "key_icons"), "keyboard");
        let mut ps = a.clone();
        ps.kol = true;
        ps.istem = "playstation".into();
        let o_ps = larp_ortam(&p, &ps, &s);
        assert_eq!(o_ps.iter().find(|(k, _)| k == "LARP_KEY_ICONS").map(|(_, v)| v.as_str()), Some("playstation"));
        gimzzy_tus_simgesi(&p, &ps, &s);
        assert_eq!(crate::grafik::deger(&ini, "key_icons"), "playstation");

        // V4 kendi tuş simgelerini çizdiği için rampa-tuslar çift kanca kurmaz
        assert!(kendi_simgesini_cizer(&bin));
        #[cfg(all(windows, rampa_tuslar))]
        {
            assert!(!tus_simgesi_dll_hazirla(&p, &o));
            assert!(!bin.join("xinput1_4.dll").exists());
        }

        std::env::remove_var("RAMPA_GIMZZY_EV");
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn truekeys_cift_simge_korumasi() {
        let _kilit = GIMZZY_EV_KILIT.lock().unwrap_or_else(|e| e.into_inner());
        let (d, p) = paket("truekeys-guard");
        let oyun = d.join("oyun");
        fs::create_dir_all(&oyun).unwrap();
        fs::write(oyun.join("game_scarlett_master.exe"), b"MZ_GAME").unwrap();
        fs::write(oyun.join("amd_fidelityfx_loader_xbox.dll"), b"MZ_TK").unwrap();
        fs::write(oyun.join("amd_fidelityfx_loader_xbox_original.dll"), b"MZ_ORIG").unwrap();
        fs::write(oyun.join("input_icons_truekeys.gfx"), b"GFX").unwrap();
        p.oyun_yaz(&oyun).unwrap();

        let a = Ayar::default(); // kol = false, istem = "keys"
        let s = secenekler(&d);
        let o = larp_ortam(&p, &a, &s);
        fn bul<'a>(v: &'a [(String, String)], k: &str) -> Option<&'a str> {
            v.iter().find(|(x, _)| x == k).map(|(_, d)| d.as_str())
        }
        // Resmi larp: TrueKeys aktifken LARP_PROMPTS=xbox ve LARP_CONTROLS=pad yok
        assert_eq!(bul(&o, "LARP_PROMPTS"), Some("xbox"));
        assert!(bul(&o, "LARP_CONTROLS").is_none());

        // Gimzzy: TrueKeys aktifken LARP_KEY_ICONS/PROMPTS=off ama LARP_MNK_BINDINGS verilir (WM_INPUT fare yakalama için)
        fs::write(d.join("COPYRIGHT-GIMZZY.txt"), "g").unwrap();
        fs::write(d.join("bin").join("larp.exe"), b"MZ...LARP_KEY_ICONS...").unwrap();
        fs::write(d.join("bin").join("bindings.ini"), "MoveUp = W\n").unwrap();
        let og = larp_ortam(&p, &a, &s);
        assert_eq!(bul(&og, "LARP_KEY_ICONS"), Some("off"));
        assert!(bul(&og, "LARP_MNK_BINDINGS").is_some());

        // Gimzzy'de kullanıcı options.ini'de keyboard = off yapmış olsa bile TrueKeys aktifken WM_INPUT için verilir
        fs::write(d.join("options.ini"), "keyboard = off\r\n").unwrap();
        let s_off = secenekler(&d);
        let og_off = larp_ortam(&p, &a, &s_off);
        assert_eq!(bul(&og_off, "LARP_KEY_ICONS"), Some("off"));
        assert!(bul(&og_off, "LARP_MNK_BINDINGS").is_some(), "keyboard=off olsa da TrueKeys için WM_INPUT açık kalır");

        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn streamline_eksik_menu_style_korumasi() {
        let (d, p) = paket("sl-menu-style");
        let bin = d.join("bin");
        let veri = d.join("data").join("7952987A");
        fs::create_dir_all(&veri).unwrap();
        let settings = veri.join("settings.ini");
        let menu = veri.join("menu_style.ini");
        fs::write(&settings, "[start]\r\nfg_backend = streamline\r\n").unwrap();
        fs::write(&menu, "style = new\r\nfg_backend = streamline\r\nconsole = series-s\r\n").unwrap();

        let a = Ayar::default();
        let s = secenekler(&d);
        let o = larp_ortam(&p, &a, &s);
        assert_eq!(
            o.iter().find(|(k, _)| k == "LARP_FG_BACKEND").map(|(_, v)| v.as_str()),
            Some("ngx"),
            "Streamline DLL yokken LARP_FG_BACKEND=ngx verilir"
        );

        assert!(streamline_eksik_temizle(&settings, &bin));
        assert_eq!(crate::grafik::deger(&settings, "fg_backend"), "default");
        let m = fs::read_to_string(&menu).unwrap();
        assert!(m.contains("fg_backend = ngx"));
        assert!(m.contains("style = new") && m.contains("console = series-s"));
        // İkinci çağrı idempotent
        assert!(!streamline_eksik_temizle(&settings, &bin));

        // Streamline DLL varken dokunulmaz ve ngx zorlanmaz
        fs::create_dir_all(bin.join("dlss")).unwrap();
        fs::write(bin.join("dlss").join("sl.interposer.dll"), b"MZ").unwrap();
        fs::write(&menu, "fg_backend = streamline\r\n").unwrap();
        assert!(!streamline_eksik_temizle(&settings, &bin));
        assert!(fs::read_to_string(&menu).unwrap().contains("fg_backend = streamline"));
        let o2 = larp_ortam(&p, &a, &s);
        assert!(o2.iter().all(|(k, _)| k != "LARP_FG_BACKEND"));

        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn xemfg_ortam_amd_ve_nvidia() {
        let (d, p) = paket("xemfg-env");
        let bin = d.join("bin");
        fs::create_dir_all(bin.join("mfg").join("RTXMFG-XeSS")).unwrap();
        fs::write(bin.join("mfg").join("MFGUnlocker.dll"), b"MZ_MFG").unwrap();
        fs::write(bin.join("mfg").join("RTXMFG-XeSS").join("libxess_fg.dll"), b"MZ_XESS").unwrap();
        fs::write(bin.join(".rampa-mod-xemfg.json"), r#"{"surum":"v1.7.3","dosyalar":[],"pasif":false}"#).unwrap();

        let a = Ayar::default();
        let s = secenekler(&d);
        let o = larp_ortam(&p, &a, &s);
        fn bul<'a>(v: &'a [(String, String)], k: &str) -> Option<&'a str> {
            v.iter().find(|(x, _)| x == k).map(|(_, d)| d.as_str())
        }
        // Streamline yokken (AMD / larp-amd / RTX): DLL yüklenir ve LARP_FG_BACKEND=ngx verilir
        assert_eq!(bul(&o, "LARP_MFG_UNLOCKER"), Some("1"));
        assert!(bul(&o, "LARP_MFG_UNLOCKER_DLL").is_some_and(|x| x.ends_with("MFGUnlocker.dll")));
        assert_eq!(bul(&o, "LARP_FG_BACKEND"), Some("ngx"));
        // DLL veriliyor: larp bin\winmm.dll'i (Türkçe yama) yüklemez, Türkçe sayfası bunu söyler
        assert!(dis_mfg_dll(&bin));

        // Streamline varken: LARP_FG_BACKEND=streamline
        fs::create_dir_all(bin.join("dlss")).unwrap();
        fs::write(bin.join("dlss").join("sl.interposer.dll"), b"MZ_SL").unwrap();
        let o2 = larp_ortam(&p, &a, &s);
        assert_eq!(bul(&o2, "LARP_FG_BACKEND"), Some("streamline"));

        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn eziogg_acikken_oyun_ici_fg_kapali_kapaninca_geri() {
        let d = std::env::temp_dir().join(format!("rampa-test-eziogg-fg-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let bin = d.join("bin");
        let ayar = d.join("data").join("7952987A").join("settings.ini");
        fs::create_dir_all(&bin).unwrap();
        fs::create_dir_all(ayar.parent().unwrap()).unwrap();
        fs::write(&ayar, "[picture]\r\nupscaler = fsr\r\nframe_generation = 4x\r\nreflex = on\r\n").unwrap();
        // paket yokken dokunulmaz
        eziogg_kare_uretimi(&ayar, &bin);
        assert_eq!(crate::grafik::deger(&ayar, "frame_generation"), "4x");
        // paket açık: off, eski değer saklanır; ikinci açılış saklananı ezmez
        fs::write(bin.join(".rampa-mod-eziogg_xemfg.json"), r#"{"surum":"XeMFG","dosyalar":["winmm.dll"],"pasif":false}"#).unwrap();
        fs::write(bin.join("winmm.dll"), b"MZ").unwrap();
        eziogg_kare_uretimi(&ayar, &bin);
        assert_eq!(crate::grafik::deger(&ayar, "frame_generation"), "off");
        eziogg_kare_uretimi(&ayar, &bin);
        assert_eq!(crate::grafik::deger(&ayar, "upscaler"), "dlss");
        assert_eq!(crate::grafik::deger(&ayar, "reflex"), "boost");
        assert_eq!(fs::read_to_string(ayar.with_extension("ini.rampa-eziogg-fg")).unwrap(), "frame_generation=4x\nupscaler=fsr\nreflex=on\n");
        // paket kapandı: geri yazılır; oyuncunun bu arada değiştirdiği (reflex) kalır
        crate::grafik::yaz(&ayar, &[("picture", "reflex", "off".into())]).unwrap();
        fs::write(bin.join(".rampa-mod-eziogg_xemfg.json"), r#"{"surum":"XeMFG","dosyalar":["winmm.dll"],"pasif":true}"#).unwrap();
        eziogg_kare_uretimi(&ayar, &bin);
        assert_eq!(crate::grafik::deger(&ayar, "frame_generation"), "4x");
        assert_eq!(crate::grafik::deger(&ayar, "upscaler"), "fsr");
        assert_eq!(crate::grafik::deger(&ayar, "reflex"), "off");
        // v0.6.39'un tek satırlık notu da okunur
        assert_eq!(eziogg_notu_oku("4x"), vec![("frame_generation".to_string(), "4x".to_string())]);
        assert!(!ayar.with_extension("ini.rampa-eziogg-fg").exists());
        // settings.ini hiç yokken de off yazılır (RTX 40/50'de larp'ın varsayılanı açık)
        fs::remove_file(&ayar).unwrap();
        fs::write(bin.join(".rampa-mod-eziogg_xemfg.json"), r#"{"surum":"XeMFG","dosyalar":["winmm.dll"],"pasif":false}"#).unwrap();
        eziogg_kare_uretimi(&ayar, &bin);
        assert_eq!(crate::grafik::deger(&ayar, "frame_generation"), "off");
        let _ = fs::remove_dir_all(&d);
    }
}

#[cfg(test)]
mod eziogg_amd_test {
    use std::fs;

    #[test]
    fn amd_kartta_dlss_reflex_zorlanmaz_eskisi_geri_gelir() {
        let d = std::env::temp_dir().join(format!("rampa-test-eziogg-amd-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let bin = d.join("bin");
        let ayar = d.join("data").join("7952987A").join("settings.ini");
        fs::create_dir_all(&bin).unwrap();
        fs::create_dir_all(ayar.parent().unwrap()).unwrap();
        fs::write(bin.join(".rampa-mod-eziogg_xemfg.json"), r#"{"surum":"XeMFG","dosyalar":["winmm.dll"],"pasif":false}"#).unwrap();
        fs::write(bin.join("winmm.dll"), b"MZ").unwrap();
        // önceki Rampa AMD kartta da DLSS + Boost yazmıştı (oyuncunun FSR'ı nottaydı)
        fs::write(&ayar, "[picture]\r\nupscaler = dlss\r\nframe_generation = off\r\nreflex = boost\r\n").unwrap();
        fs::write(ayar.with_extension("ini.rampa-eziogg-fg"), "frame_generation=on\nupscaler=fsr\nreflex=\n").unwrap();
        super::eziogg_kare_uretimi_kart(&ayar, &bin, false);
        assert_eq!(crate::grafik::deger(&ayar, "upscaler"), "fsr", "oyuncunun FSR'ı geri gelir");
        assert_eq!(crate::grafik::deger(&ayar, "frame_generation"), "off", "oyunun FG'si yine kapalı");
        assert_ne!(crate::grafik::deger(&ayar, "reflex"), "boost");
        // oyuncu XeSS seçti: bir daha DLSS'e çevrilmez
        crate::grafik::yaz(&ayar, &[("picture", "upscaler", "xess".to_string())]).unwrap();
        super::eziogg_kare_uretimi_kart(&ayar, &bin, false);
        assert_eq!(crate::grafik::deger(&ayar, "upscaler"), "xess");
        // NVIDIA'da paket talimatı aynen
        super::eziogg_kare_uretimi_kart(&ayar, &bin, true);
        assert_eq!(crate::grafik::deger(&ayar, "upscaler"), "dlss");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn eziogg_portun_kendi_xess_fg_kapatir() {
        let mut o = vec![
            ("LARP_XESS_FG".to_string(), "4".to_string()),
            ("LARP_X".to_string(), "1".to_string()),
        ];
        super::eziogg_xess_fg_kapat(&mut o);
        let v: Vec<_> = o.iter().filter(|(k, _)| k == "LARP_XESS_FG").collect();
        assert_eq!(v.len(), 1, "tek satır kalır");
        assert_eq!(v[0].1, "0", "portun kendi XeSS FG'si kapanır");
    }
}

#[cfg(test)]
mod truekeys_fare_test {
    #[test]
    fn truekeys_varken_vodka_fare_is_parcacigi_kapanir() {
        let mut o = vec![("LARP_X".to_string(), "1".to_string())];
        super::truekeys_fare_ayari(&mut o, false);
        assert!(!o.iter().any(|(k, _)| k == "LARP_MOUSE_RAW_THREAD"), "TrueKeys yokken VODKA'nın varsayılanı");
        super::truekeys_fare_ayari(&mut o, true);
        super::truekeys_fare_ayari(&mut o, true);
        let v: Vec<_> = o.iter().filter(|(k, _)| k == "LARP_MOUSE_RAW_THREAD").collect();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].1, "0");
    }
}
