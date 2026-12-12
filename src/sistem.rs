//! Kalkış öncesi kontrol. Her madde gerçek bir ölçümden: nvidia-smi, larp nv-profile, powercfg, RAM, önbellek.

use crate::larp::Paket;
use std::collections::HashMap;
use std::path::Path;
use std::process::Command;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, RefreshKind, System};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[derive(Clone, PartialEq)]
pub enum Durum {
    Tamam,
    Uyari,
    Hata,
}

#[derive(Clone)]
pub struct Madde {
    pub durum: Durum,
    pub ad: String,
    pub deger: String,
    /// Tuş metni ve eylem kimliği ("kapat:chrome.exe", "klasor" ...)
    pub eylem: Option<(String, String)>,
}

fn m(durum: Durum, ad: impl Into<String>, deger: impl Into<String>) -> Madde {
    Madde { durum, ad: ad.into(), deger: deger.into(), eylem: None }
}

fn calistir(exe: &str, args: &[&str]) -> Option<String> {
    let mut c = Command::new(exe);
    c.args(args);
    #[cfg(windows)]
    c.creation_flags(crate::larp::CREATE_NO_WINDOW);
    let o = c.output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}

/// Windows 10/11 güç modu katmanı (Ayarlar → Güç modu: "En iyi performans"). Plan "Dengeli" kalırken
/// üstüne biner; modern bekleme dizüstülerinde "Yüksek performans" planı hiç yoktur, tek yol budur.
#[cfg(windows)]
mod katman {
    #[repr(C)]
    #[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
    pub struct Guid {
        d1: u32,
        d2: u16,
        d3: u16,
        d4: [u8; 8],
    }
    /// "En iyi performans" (OVERLAY_SCHEME_MAX)
    pub const EN_IYI: Guid = Guid { d1: 0xded5_74b5, d2: 0x45a0, d3: 0x4f42, d4: [0x87, 0x37, 0x46, 0x34, 0x5c, 0x09, 0xc2, 0x38] };

    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryA(ad: *const u8) -> isize;
        fn GetProcAddress(m: isize, ad: *const u8) -> *const core::ffi::c_void;
    }

    /// powrprof.dll'den işlev (Windows 10 1709 öncesinde yok: None).
    fn islev(ad: &[u8]) -> Option<*const core::ffi::c_void> {
        // SAFETY: sıfırla biten sabit adlar; dönen tutamak süreç boyunca yüklü kalır
        unsafe {
            let m = LoadLibraryA(b"powrprof.dll\0".as_ptr());
            if m == 0 {
                return None;
            }
            let p = GetProcAddress(m, ad.as_ptr());
            (!p.is_null()).then_some(p)
        }
    }

    pub fn simdiki() -> Option<Guid> {
        let f = islev(b"PowerGetEffectiveOverlayScheme\0")?;
        // SAFETY: DWORD PowerGetEffectiveOverlayScheme(GUID *EffectiveOverlayGuid)
        let f: extern "system" fn(*mut Guid) -> u32 = unsafe { std::mem::transmute(f) };
        let mut g = Guid::default();
        (f(&mut g) == 0).then_some(g)
    }

    pub fn ayarla(g: Guid) -> bool {
        let Some(f) = islev(b"PowerSetActiveOverlayScheme\0") else { return false };
        // SAFETY: DWORD PowerSetActiveOverlayScheme(GUID OverlaySchemeGuid)
        let f: extern "system" fn(Guid) -> u32 = unsafe { std::mem::transmute(f) };
        f(g) == 0
    }
}

#[cfg(windows)]
fn katman_en_iyi() -> bool {
    // "Güç tasarrufu" planında katman yok sayılır (Windows'ta da kaydırıcı orada kapalıdır)
    let tasarruf = calistir("powercfg", &["/getactivescheme"]).map_or(false, |s| s.contains("a1841308-3541-4fab-bc81-f71556f20b4a"));
    !tasarruf && katman::simdiki() == Some(katman::EN_IYI)
}
#[cfg(not(windows))]
fn katman_en_iyi() -> bool {
    false
}

fn plan_adi() -> String {
    // "Güç Düzeni GUID'si: ... (Nihai Performans)" — parantez içi, dil fark etmez.
    calistir("powercfg", &["/getactivescheme"])
        .and_then(|s| Some(s[s.rfind('(')? + 1..s.rfind(')')?].to_string()))
        .unwrap_or_else(|| "?".into())
}

fn plan_yuksek(ad: &str) -> bool {
    ["Nihai", "Ultimate", "Yüksek", "High"].iter().any(|k| ad.contains(k))
}

/// Güç modunu yükseltir. Önce Windows'un güç modu katmanı ("En iyi performans", Ayarlar'daki kaydırıcının
/// yaptığı), olmazsa "Yüksek performans" planı. Sonucu geri okuyarak doğrular. Hiçbiri olmazsa Windows'un güç
/// ayarları sayfasını açar. Döner: gerçekten yükseldi mi.
pub fn guc_yukselt() -> bool {
    #[cfg(windows)]
    if katman::ayarla(katman::EN_IYI) && katman_en_iyi() {
        return true;
    }
    if calistir("powercfg", &["/setactive", "SCHEME_MIN"]).is_some() && plan_yuksek(&plan_adi()) {
        return true;
    }
    let _ = Command::new("explorer").arg("ms-settings:powersleep").spawn();
    false
}

pub fn gb(b: u64) -> String {
    format!("{:.1} GB", b as f64 / 1_073_741_824.0).replace('.', if crate::dil::en() { "." } else { "," })
}

/// (kart adı, NVIDIA mı): ilk sorguda okunur, sonra önbellekten (nvidia-smi/PowerShell her seferinde yavaş).
pub fn kart_bilgisi() -> (String, bool) {
    static K: std::sync::OnceLock<(String, bool)> = std::sync::OnceLock::new();
    K.get_or_init(|| {
        let (_, ad, _, nvidia, _) = ekran_karti();
        (ad, nvidia)
    })
    .clone()
}

/// Windows sayfa dosyası ayarı (kayıt defteri `PagingFiles`, VODKA PC Setup'ın `parse_pagefile`'ı ile aynı okuma).
#[derive(Debug, PartialEq)]
pub enum SayfaDosyasi {
    /// Sistem yönetimli: gerektikçe büyür
    Yonetimli,
    /// Elle: en büyük üst sınır (MB)
    Ozel(u64),
    /// Kapalı
    Yok,
}

pub fn sayfa_dosyasi_ayristir(veri: &str) -> SayfaDosyasi {
    let girdiler: Vec<&str> = veri.split("\\0").flat_map(|p| p.split('\0')).map(str::trim).filter(|e| !e.is_empty()).collect();
    if girdiler.is_empty() {
        return SayfaDosyasi::Yok;
    }
    let mut en_buyuk = 0;
    for g in girdiler {
        let boyut: Vec<u64> = g.split_whitespace().skip(1).filter_map(|p| p.parse().ok()).collect();
        if g.starts_with('?') || boyut.is_empty() || boyut.iter().all(|&s| s == 0) {
            return SayfaDosyasi::Yonetimli;
        }
        en_buyuk = en_buyuk.max(*boyut.last().unwrap_or(&0));
    }
    SayfaDosyasi::Ozel(en_buyuk)
}

fn sayfa_dosyasi() -> Option<SayfaDosyasi> {
    let s = calistir("reg", &["query", r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management", "/v", "PagingFiles"])?;
    let l = s.lines().find(|l| l.contains("PagingFiles"))?;
    let veri = l.split("REG_MULTI_SZ").nth(1).unwrap_or("").trim();
    Some(sayfa_dosyasi_ayristir(veri))
}

/// Sayfa dosyasını sistem yönetimli yapar (VODKA PC Setup ile aynı değer: `<SystemDrive>\pagefile.sys 0 0`).
/// Yönetici ister: UAC'yi kullanıcı onaylar; reddedilirse false. Etkisi Windows yeniden başlayınca.
/// PowerShell yok: Windows'un kendi reg.exe'si UAC ile ("runas") açılır (10.12: gizli yönetici PowerShell'i Defender'ın
/// makine öğrenmesi sezgisine benziyordu).
#[cfg(windows)]
pub fn sayfa_dosyasi_yonetimli_yap() -> bool {
    let surucu = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
    let arg = format!(
        r#"add "HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management" /v PagingFiles /t REG_MULTI_SZ /d "{surucu}\pagefile.sys 0 0" /f"#
    );
    yonetici_calistir("reg.exe", &arg) && matches!(sayfa_dosyasi(), Some(SayfaDosyasi::Yonetimli))
}

#[cfg(not(windows))]
pub fn sayfa_dosyasi_yonetimli_yap() -> bool {
    false
}

/// Programı UAC onayıyla (ShellExecuteEx "runas") çalıştırıp bitmesini bekler; onaylanmaz ya da hata dönerse false.
#[cfg(windows)]
fn yonetici_calistir(program: &str, arg: &str) -> bool {
    #[repr(C)]
    struct Sei {
        size: u32,
        mask: u32,
        hwnd: isize,
        verb: *const u16,
        file: *const u16,
        params: *const u16,
        dir: *const u16,
        show: i32,
        inst: isize,
        idlist: *mut std::ffi::c_void,
        class: *const u16,
        hkey: isize,
        hotkey: u32,
        icon: isize,
        process: isize,
    }
    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteExW(p: *mut Sei) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn WaitForSingleObject(h: isize, ms: u32) -> u32;
        fn GetExitCodeProcess(h: isize, kod: *mut u32) -> i32;
        fn CloseHandle(h: isize) -> i32;
    }
    let g = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let (verb, file, params) = (g("runas"), g(program), g(arg));
    const SEE_MASK_NOCLOSEPROCESS: u32 = 0x40;
    // SAFETY: belgelenmiş ShellExecuteExW; yapı boyutu bildirilir, dizgiler çağrı boyunca yaşar, tutamaç kapatılır.
    unsafe {
        let mut s: Sei = std::mem::zeroed();
        s.size = std::mem::size_of::<Sei>() as u32;
        s.mask = SEE_MASK_NOCLOSEPROCESS;
        s.verb = verb.as_ptr();
        s.file = file.as_ptr();
        s.params = params.as_ptr();
        s.show = 0;
        if ShellExecuteExW(&mut s) == 0 || s.process == 0 {
            return false;
        }
        WaitForSingleObject(s.process, 60_000);
        let mut kod = 1u32;
        GetExitCodeProcess(s.process, &mut kod);
        CloseHandle(s.process);
        kod == 0
    }
}

/// VODKA'nın kuralı (0.5.0, os error 1455 çökmeleri): RAM + sayfa dosyası en az 36 GB, sayfa dosyası en az 16 GB.
pub fn sayfa_dosyasi_istenen_mb(ram_mb: u64) -> u64 {
    (36 * 1024u64).saturating_sub(ram_mb).max(16 * 1024)
}

/// Ekran kartı: (madde, ad, VRAM bayt, NVIDIA mı, sürücü sürümü).
fn ekran_karti() -> (Madde, String, Option<u64>, bool, String) {
    if let Some(s) = calistir("nvidia-smi", &["--query-gpu=display_active,name,memory.total,driver_version", "--format=csv,noheader,nounits"]) {
        let p: Vec<&str> = s.lines().next().unwrap_or("").split(',').map(str::trim).collect();
        let tam = p.get(1).copied().unwrap_or("NVIDIA").to_string();
        let ad = tam.replace("NVIDIA GeForce ", "").replace(" Laptop GPU", "");
        let vram = p.get(2).and_then(|v| v.parse::<u64>().ok()).map(|mb| mb * 1024 * 1024);
        let surucu = p.get(3).copied().unwrap_or("").to_string();
        let madde = if p.first() == Some(&"Enabled") {
            m(Durum::Tamam, t!("Monitör ekran kartında", "Monitor on the GPU"), ad)
        } else {
            // Optimus: monitör Intel'e bağlıysa oyun görüntüsü Intel üzerinden kopyalanır.
            m(Durum::Uyari, t!("Monitör Intel'e bağlı", "Monitor on Intel graphics"), t!("HDMI'ya tak", "use the HDMI port"))
        };
        return (madde, tam, vram, true, surucu);
    }
    // NVIDIA değil: en çok belleği olan bağdaştırıcı
    let komut = r"$k='HKLM:\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}'; Get-ChildItem $k -ErrorAction SilentlyContinue | ForEach-Object { $p = Get-ItemProperty $_.PSPath -ErrorAction SilentlyContinue; if ($p.DriverDesc) { '{0}|{1}|{2}' -f $p.DriverDesc, [uint64]$p.'HardwareInformation.qwMemorySize', $p.DriverVersion } }";
    let mut satirlar = calistir("powershell", &["-NoProfile", "-NonInteractive", "-Command", komut]).unwrap_or_default();
    // kayıt defteri okunamadıysa (izin, bozuk değer): Windows'un listesi. AdapterRAM 4 GB'ta takılır, ad yeter
    if !satirlar.lines().any(|l| l.contains('|') && !l.contains("Microsoft Basic")) {
        let k2 = "Get-CimInstance Win32_VideoController | ForEach-Object { '{0}|{1}|{2}' -f $_.Name, [uint64]$_.AdapterRAM, $_.DriverVersion }";
        satirlar = calistir("powershell", &["-NoProfile", "-NonInteractive", "-Command", k2]).unwrap_or_default();
    }
    let en_iyi = satirlar
        .lines()
        .filter_map(|l| {
            let p: Vec<&str> = l.trim().split('|').collect();
            let ad = p.first()?.trim().to_string();
            let b = p.get(1).and_then(|v| v.trim().parse::<u64>().ok()).unwrap_or(0);
            let sv = p.get(2).map(|v| v.trim().to_string()).unwrap_or_default();
            Some((ad, b, sv))
        })
        .filter(|(a, _, _)| !a.is_empty() && !a.contains("Microsoft Basic"))
        .max_by_key(|(_, b, _)| *b);
    match en_iyi {
        Some((ad, b, surucu)) => {
            let amd = ad.to_ascii_uppercase().contains("RADEON") || ad.to_ascii_uppercase().contains("AMD");
            let madde = if amd {
                m(Durum::Tamam, t!("Ekran kartı", "Graphics card"), ad.replace("AMD Radeon ", "Radeon "))
            } else {
                m(Durum::Uyari, t!("Ekran kartı", "Graphics card"), t!("{} · larp NVIDIA ya da AMD ister", "{} · larp needs NVIDIA or AMD", ad))
            };
            // Windows'un AdapterRAM'i 4 GB'ta takılır, kayıt defteri kimi sürücüde boş: bilinen kartın belleği
            let b = match bilinen_vram(&ad) {
                Some(gb) if b < (gb << 30) => gb << 30,
                _ => b,
            };
            (madde, ad, (b > 0).then_some(b), false, surucu)
        }
        None => (m(Durum::Hata, t!("Ekran kartı", "Graphics card"), t!("bulunamadı", "not found")), String::new(), None, false, String::new()),
    }
}

/// Windows HAGS (Donanım Hızlandırmalı GPU Zamanlaması): `HwSchMode == 2` açık.
/// DLSS kare üretimi (RTX 40/50 + MFG/HelixSR) için şarttır.
fn hags_acik() -> Option<bool> {
    let s = calistir("reg", &["query", r"HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "/v", "HwSchMode"])?;
    for tok in s.split_whitespace() {
        if let Some(hex) = tok.strip_prefix("0x").or_else(|| tok.strip_prefix("0X")) {
            if let Ok(v) = u32::from_str_radix(hex, 16) {
                return Some(v == 2);
            }
        }
    }
    None
}

/// HKCU/HKLM DWORD değeri (`reg query`).
fn reg_dword(anahtar: &str, ad: &str) -> Option<u32> {
    let s = calistir("reg", &["query", anahtar, "/v", ad])?;
    s.split_whitespace()
        .find_map(|t| t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")).and_then(|h| u32::from_str_radix(h, 16).ok()))
}

fn reg_dword_yaz(anahtar: &str, ad: &str, deger: u32) -> bool {
    calistir("reg", &["add", anahtar, "/v", ad, "/t", "REG_DWORD", "/d", &deger.to_string(), "/f"]).is_some()
}

const DVR_ANAHTAR: &str = r"HKCU\System\GameConfigStore";
const YAKALAMA_ANAHTAR: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\GameDVR";
const OYUN_MODU_ANAHTAR: &str = r"HKCU\Software\Microsoft\GameBar";

/// Xbox Game Bar arka plan kaydı (Game DVR) açık mı: oyun açıkken son saniyeleri sürekli kodlar, GPU'dan pay alır.
/// Değer yoksa Windows varsayılanı açık.
pub fn dvr_acik() -> bool {
    reg_dword(DVR_ANAHTAR, "GameDVR_Enabled").unwrap_or(1) == 1 || reg_dword(YAKALAMA_ANAHTAR, "AppCaptureEnabled").unwrap_or(0) == 1
}

/// Arka plan kaydını kapatır (yalnız bu kullanıcı, yönetici gerekmez; Game Bar'ın kendisi açık kalır).
pub fn dvr_kapat() -> bool {
    reg_dword_yaz(DVR_ANAHTAR, "GameDVR_Enabled", 0) && reg_dword_yaz(YAKALAMA_ANAHTAR, "AppCaptureEnabled", 0)
}

/// Windows Oyun Modu (oyun açıkken arka plan güncellemelerini ve sürücü kurulumunu bekletir). Değer yoksa açık.
pub fn oyun_modu_acik() -> bool {
    reg_dword(OYUN_MODU_ANAHTAR, "AutoGameModeEnabled").unwrap_or(1) == 1
}

pub fn oyun_modu_ac() -> bool {
    reg_dword_yaz(OYUN_MODU_ANAHTAR, "AutoGameModeEnabled", 1) && reg_dword_yaz(OYUN_MODU_ANAHTAR, "AllowAutoGameMode", 1)
}

/// Oyunla çakışan arka plan araçları (VODKA PC Setup listesi): kumanda eşleyiciler tuşları karıştırır, D3D12'ye
/// kanca atan katmanlar (RivaTuner/Afterburner) larp'ta çökme ve takılma yapar.
pub const ESLEYICILER: &[(&str, &str)] = &[
    ("ds4windows.exe", "DS4Windows"), ("dsx.exe", "DSX"), ("rewasd.exe", "reWASD"), ("rewasdengine.exe", "reWASD"),
    ("x360ce.exe", "x360ce"), ("joytokey.exe", "JoyToKey"), ("antimicrox.exe", "AntiMicroX"),
];
pub const KATMANLAR: &[(&str, &str)] = &[("rtss.exe", "RivaTuner"), ("msiafterburner.exe", "MSI Afterburner")];

/// Oyunun başlarken aradığı dosyalar (eksik döküm: siyah ekran / açılmama).
fn oyun_dosyalari_eksik(oyun: &Path) -> Vec<&'static str> {
    [("appdata0.rpf", "appdata0.rpf"), (r"data\ttdb\graphics\ttdb_graphics.ttpf", "ttdb_graphics.ttpf")]
        .into_iter()
        .filter(|(y, _)| !oyun.join(y).is_file())
        .map(|(_, ad)| ad)
        .collect()
}

/// Windows sanal bellek (page file) boyutu GB olarak (`ullTotalPageFile - ullTotalPhys`).
#[cfg(windows)]
fn sanal_bellek_gb() -> Option<f32> {
    #[repr(C)]
    struct MemStatEx {
        len: u32,
        load: u32,
        total_phys: u64,
        avail_phys: u64,
        total_page: u64,
        avail_page: u64,
        total_virt: u64,
        avail_virt: u64,
        avail_ext: u64,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalMemoryStatusEx(p: *mut MemStatEx) -> i32;
    }
    let mut m: MemStatEx = unsafe { std::mem::zeroed() };
    m.len = std::mem::size_of::<MemStatEx>() as u32;
    if unsafe { GlobalMemoryStatusEx(&mut m) } == 0 {
        return None;
    }
    let ek = m.total_page.saturating_sub(m.total_phys);
    Some(ek as f32 / 1_073_741_824.0)
}
#[cfg(not(windows))]
fn sanal_bellek_gb() -> Option<f32> {
    None
}

fn avx2_var() -> bool {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    {
        false
    }
}

/// AMD kartların bellek miktarı (GB), adından. Uzun ad önce ("RX 7600 XT" "RX 7600"dan önce).
fn bilinen_vram(ad: &str) -> Option<u64> {
    const T: &[(&str, u64)] = &[
        ("RX 9070 XT", 16), ("RX 9070", 16), ("RX 9060 XT", 16), ("RX 7900 XTX", 24), ("RX 7900 XT", 20), ("RX 7900 GRE", 16),
        ("RX 7800 XT", 16), ("RX 7700 XT", 12), ("RX 7600 XT", 16), ("RX 7600", 8), ("RX 6950 XT", 16), ("RX 6900 XT", 16),
        ("RX 6800 XT", 16), ("RX 6800", 16), ("RX 6750 XT", 12), ("RX 6700 XT", 12), ("RX 6700", 10), ("RX 6650 XT", 8),
        ("RX 6600 XT", 8), ("RX 6600", 8), ("RX 6500 XT", 4),
    ];
    let a = ad.to_ascii_uppercase();
    T.iter().find(|(k, _)| a.contains(k)).map(|(_, g)| *g)
}

/// Klasörün sürücüsü SSD mi: Windows'un fiziksel disk türü (SSD/HDD; "Unspecified" → bilinmiyor).
fn ssd_mi(d: &Path) -> Option<bool> {
    let harf = d.to_string_lossy().chars().next().filter(|c| c.is_ascii_alphabetic())?;
    let k = format!("$n=(Get-Partition -DriveLetter {harf} -ErrorAction Stop).DiskNumber; (Get-PhysicalDisk | Where-Object {{ $_.DeviceId -eq \"$n\" }}).MediaType");
    let s = calistir("powershell", &["-NoProfile", "-NonInteractive", "-Command", &k])?;
    match s.trim() {
        "SSD" => Some(true),
        "HDD" => Some(false),
        _ => None,
    }
}

pub enum Guc {
    Iyi,
    Pilde,
    Dusuk,
}

/// Güç modu: yüksek mi, pilde mi, düşük mü.
pub fn kontrol_guc() -> Guc {
    if sarjda() == Some(false) {
        Guc::Pilde
    } else if plan_yuksek(&plan_adi()) || katman_en_iyi() {
        Guc::Iyi
    } else {
        Guc::Dusuk
    }
}

fn guc() -> Madde {
    let plan = plan_adi();
    let katman = katman_en_iyi();
    // plan "Dengeli" + güç modu "En iyi performans" da yüksektir
    let ad = if katman && !plan_yuksek(&plan) { t!("{plan} · En iyi performans", "{plan} · Best performance") } else { plan.clone() };
    let sarj = sarjda();
    let yuksek = plan_yuksek(&plan) || katman;
    let deger = match sarj {
        Some(false) => t!("{ad} · pilde", "{ad} · on battery"),
        Some(true) => t!("{ad} · şarjda", "{ad} · plugged in"),
        None => ad.clone(), // masaüstü
    };
    if sarj == Some(false) {
        m(Durum::Uyari, t!("Laptop pilde", "Laptop on battery"), deger)
    } else if yuksek {
        m(Durum::Tamam, t!("Güç modu", "Power mode"), deger)
    } else {
        Madde {
            durum: Durum::Uyari,
            ad: t!("Güç modu düşük", "Power mode is low"),
            deger,
            eylem: Some((t!("Yükselt", "Raise"), "guc".into())),
        }
    }
}

#[cfg(windows)]
fn sarjda() -> Option<bool> {
    #[repr(C)]
    struct Sps { ac: u8, flag: u8, yuzde: u8, sys: u8, sure: u32, tam: u32 }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetSystemPowerStatus(p: *mut Sps) -> i32;
    }
    let mut s = Sps { ac: 255, flag: 0, yuzde: 0, sys: 0, sure: 0, tam: 0 };
    // SAFETY: Windows API, yazılabilir yapı işaretçisi veriyoruz.
    let ok = unsafe { GetSystemPowerStatus(&mut s) } != 0;
    // BatteryFlag 128 = pil yok (masaüstü): "şarjda/pilde" sorusu anlamsız
    if ok && s.flag == 128 {
        return None;
    }
    match (ok, s.ac) {
        (true, 1) => Some(true),
        (true, 0) => Some(false),
        _ => None,
    }
}
#[cfg(not(windows))]
fn sarjda() -> Option<bool> {
    None
}

/// Oyunla RAM yarışan bilinen programlar (ada göre toplanır).
const OBUR: [(&str, &str); 6] = [
    ("chrome.exe", "Chrome"), ("msedge.exe", "Edge"), ("discord.exe", "Discord"),
    ("claude.exe", "Claude"), ("brave.exe", "Brave"), ("opera.exe", "Opera"),
];

fn ram() -> Madde {
    let mut s = System::new_with_specifics(RefreshKind::nothing().with_memory(sysinfo::MemoryRefreshKind::everything()));
    s.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing().with_memory());
    let bos = s.available_memory();
    let mut top: HashMap<&str, (u64, &str)> = HashMap::new();
    for p in s.processes().values() {
        let ad = p.name().to_string_lossy().to_lowercase();
        if let Some((exe, gorunen)) = OBUR.iter().find(|(e, _)| *e == ad) {
            top.entry(exe).or_insert((0, gorunen)).0 += p.memory();
        }
    }
    let mut liste: Vec<_> = top.into_iter().filter(|(_, (b, _))| *b > 300 * 1024 * 1024).collect();
    liste.sort_by(|a, b| b.1 .0.cmp(&a.1 .0));
    let az = bos < 6 * 1024 * 1024 * 1024;
    match (az, liste.first()) {
        (true, Some((exe, (b, ad)))) => Madde {
            durum: Durum::Uyari,
            ad: t!("Boş RAM az", "Low free RAM").into(),
            deger: format!("{ad} {}", gb(*b)),
            eylem: Some((t!("Kapat", "Close").into(), format!("kapat:{exe}"))),
        },
        (true, None) => m(Durum::Uyari, t!("Boş RAM az", "Low free RAM"), t!("{} boş", "{} free", gb(bos))),
        _ => m(Durum::Tamam, t!("Boş RAM", "Free RAM"), t!("{} boş", "{} free", gb(bos))),
    }
}

pub fn klasor_boyutu(d: &Path) -> (u64, u32) {
    let mut t = (0u64, 0u32);
    let Ok(rd) = std::fs::read_dir(d) else { return t };
    for e in rd.flatten() {
        let Ok(md) = e.metadata() else { continue };
        if md.is_dir() {
            let (b, n) = klasor_boyutu(&e.path());
            t.0 += b;
            t.1 += n;
        } else {
            t.0 += md.len();
            t.1 += 1;
        }
    }
    t
}

pub struct Sonuc {
    pub maddeler: Vec<Madde>,
    pub vram: Option<u64>,
    pub onbellek: u64,
    pub kart: String,
    pub surucu: String,
    pub nvidia: bool,
    pub ram_toplam: u64,
    pub islemci: String,
    pub is_parcacigi: usize,
    /// larp'ın diskinde boş yer
    pub disk_bos: Option<u64>,
    /// oyunun diski SSD mi (None: bilinmiyor)
    pub ssd: Option<bool>,
    /// NVIDIA shader belleği ayarlı mı (NVIDIA değilse ya da larp yoksa None)
    pub heap: Option<bool>,
    /// Windows HAGS (Donanım Hızlandırmalı GPU Zamanlaması)
    pub hags: Option<bool>,
    /// Sanal bellek (page file) boyutu GB
    pub sanal_gb: Option<f32>,
    /// İşlemcide AVX2 desteği var mı
    pub avx2: bool,
}

#[cfg(windows)]
fn disk_bos(yol: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    extern "system" {
        fn GetDiskFreeSpaceExW(yol: *const u16, bos: *mut u64, top: *mut u64, tum: *mut u64) -> i32;
    }
    let w: Vec<u16> = yol.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let (mut a, mut b, mut c) = (0u64, 0u64, 0u64);
    // SAFETY: sıfırla biten UTF-16 yol, yazılabilir çıktı işaretçileri
    (unsafe { GetDiskFreeSpaceExW(w.as_ptr(), &mut a, &mut b, &mut c) } != 0).then_some(a)
}
#[cfg(not(windows))]
fn disk_bos(_: &Path) -> Option<u64> {
    None
}

fn islemci() -> (String, usize, u64) {
    let s = System::new_with_specifics(RefreshKind::nothing().with_cpu(sysinfo::CpuRefreshKind::nothing())
        .with_memory(sysinfo::MemoryRefreshKind::nothing().with_ram()));
    let ad = s.cpus().first().map(|c| c.brand().trim().to_string()).unwrap_or_default();
    (ad, s.cpus().len(), s.total_memory())
}

pub fn kontrol(p: Option<&Paket>) -> Sonuc {
    let mut v = Vec::new();
    match p {
        None => v.push(Madde {
            durum: Durum::Hata,
            ad: t!("larp klasörü", "larp folder").into(),
            deger: t!("seçilmedi", "not chosen").into(),
            eylem: Some((t!("Seç", "Choose").into(), "klasor".into())),
        }),
        Some(p) if !p.oyun_var() => v.push(Madde {
            durum: Durum::Hata,
            ad: t!("Oyun klasörü", "Game folder").into(),
            deger: t!("bulunamadı", "not found").into(),
            eylem: Some((t!("Seç", "Choose").into(), "oyun".into())),
        }),
        Some(p) => {
            let eksik = p.oyun_dir().map(|o| oyun_dosyalari_eksik(&o)).unwrap_or_default();
            if eksik.is_empty() {
                v.push(m(Durum::Tamam, t!("Oyun klasörü", "Game folder"), t!("bulundu · dosyalar tam", "found · files complete")));
            } else {
                v.push(m(Durum::Hata, t!("Oyun dosyası eksik", "Game files missing"), eksik.join(", ")));
            }
        }
    }
    let (kart, kart_adi, vram, nvidia, surucu) = ekran_karti();
    v.push(kart);
    if let Some(uyari) = surucu_sorunu(&kart_adi, &surucu, nvidia) {
        v.push(uyari);
    }
    if let Some(p) = p {
        if let Some(uyari) = amd_paket_kontrol(p, &kart_adi, nvidia) {
            v.push(uyari);
        }
        v.extend(runtime_kontrol(p, nvidia));
    }
    let mut heap = None;
    if let (Some(p), true) = (p, nvidia) {
        let h = p.shader_heap();
        heap = Some(h.is_some());
        v.push(match h {
            // VODKA PC Setup da bunu "NVIDIA shader cache profile" diye anıyor; ayarladığı şey shader heap.
            // Sınırsız "Shader Cache Size" ayrı bir NVIDIA Denetim Masası ayarı: nerede olduğunu satırda söyle.
            Some(h) => m(
                Durum::Tamam,
                t!("NVIDIA shader cache", "NVIDIA shader cache"),
                format!(
                    "{} — {}",
                    h,
                    t!("Shader Cache Size: NVIDIA Denetim Masası → Sınırsız", "Shader Cache Size: NVIDIA Control Panel → Unlimited")
                ),
            ),
            None => Madde {
                durum: Durum::Uyari,
                ad: t!("NVIDIA shader cache", "NVIDIA shader cache").into(),
                deger: t!("ayarsız — 0x887A0005 ile kapanabilir", "not set — may close with 0x887A0005").into(),
                eylem: Some((t!("Ayarla", "Set").into(), "heap".into())),
            },
        });
    }
    let hags = hags_acik();
    if nvidia {
        match hags {
            Some(true) => v.push(m(Durum::Tamam, t!("GPU zamanlaması (HAGS)", "GPU scheduling (HAGS)"), t!("açık", "on"))),
            Some(false) => v.push(Madde {
                durum: Durum::Uyari,
                ad: t!("GPU zamanlaması (HAGS)", "GPU scheduling (HAGS)").into(),
                deger: t!("kapalı · DLSS FG ister", "off · needed for DLSS FG").into(),
                eylem: Some((t!("Aç", "Open").into(), "hags".into())),
            }),
            None => {}
        }
    }
    v.push(guc());
    v.push(ram());
    v.push(if dvr_acik() {
        Madde {
            durum: Durum::Uyari,
            ad: t!("Arka plan kaydı (Game Bar)", "Background recording (Game Bar)").into(),
            deger: t!("açık · GPU'dan pay alır", "on · costs GPU time").into(),
            eylem: Some((t!("Kapat", "Turn off").into(), "dvr".into())),
        }
    } else {
        m(Durum::Tamam, t!("Arka plan kaydı (Game Bar)", "Background recording (Game Bar)"), t!("kapalı", "off"))
    });
    v.push(if oyun_modu_acik() {
        m(Durum::Tamam, t!("Windows Oyun Modu", "Windows Game Mode"), t!("açık", "on"))
    } else {
        Madde {
            durum: Durum::Uyari,
            ad: t!("Windows Oyun Modu", "Windows Game Mode").into(),
            deger: t!("kapalı · arka plan işleri araya girer", "off · background jobs interrupt").into(),
            eylem: Some((t!("Aç", "Turn on").into(), "oyunmodu".into())),
        }
    });
    for (exe, ad) in ESLEYICILER.iter().chain(KATMANLAR) {
        if surec_var(exe) {
            let katman = KATMANLAR.iter().any(|(e, _)| e == exe);
            v.push(Madde {
                durum: Durum::Uyari,
                ad: (*ad).into(),
                deger: if katman {
                    t!("açık · larp'ta çökme/takılma yapar", "running · causes crashes/stutter in larp")
                } else {
                    t!("açık · kol tuşlarını karıştırır", "running · swaps controller buttons")
                },
                eylem: Some((t!("Kapat", "Close").into(), format!("kapat:{exe}"))),
            });
        }
    }
    let (islemci, is_parcacigi, ram_toplam) = islemci();
    let sanal_gb = sanal_bellek_gb();
    let ram_mb = ram_toplam / (1024 * 1024);
    let sistem_bos = std::env::var("SystemDrive").ok().and_then(|d| disk_bos(Path::new(&format!("{d}\\"))));
    let duzelt = || Some((t!("Sistem yönetimli yap", "Make system managed").into(), "sanal_yonet".into()));
    let sd = sayfa_dosyasi();
    match &sd {
        Some(SayfaDosyasi::Yonetimli) => match sistem_bos {
            Some(b) if b < 20 << 30 => v.push(m(
                Durum::Uyari,
                t!("Sanal bellek", "Page file"),
                t!("sistem yönetimli ama C: sürücüsünde {} boş · büyüyebilmesi için ~20 GB lazım (yoksa 1455 çökmesi)",
                   "system managed, but {} free on C: · needs ~20 GB to grow (else error 1455 crashes)", gb(b)),
            )),
            _ => v.push(m(Durum::Tamam, t!("Sanal bellek", "Page file"), t!("sistem yönetimli", "system managed"))),
        },
        Some(SayfaDosyasi::Ozel(mb)) if *mb >= sayfa_dosyasi_istenen_mb(ram_mb) => {
            v.push(m(Durum::Tamam, t!("Sanal bellek", "Page file"), t!("elle · en çok {} GB", "custom · up to {} GB", mb / 1024)))
        }
        Some(SayfaDosyasi::Ozel(mb)) => v.push(Madde {
            durum: Durum::Uyari,
            ad: t!("Sanal bellek", "Page file").into(),
            deger: t!("elle ve küçük · en çok {} GB, {} GB lazım (1455 / 0xC0000409 çökmesi)",
                      "custom and small · up to {} GB, needs {} GB (error 1455 / 0xC0000409 crashes)",
                      mb / 1024, sayfa_dosyasi_istenen_mb(ram_mb) / 1024),
            eylem: duzelt(),
        }),
        Some(SayfaDosyasi::Yok) => v.push(Madde {
            durum: Durum::Hata,
            ad: t!("Sanal bellek", "Page file").into(),
            deger: t!("kapalı · oyun 1455 hatasıyla çöker", "off · the game crashes with error 1455").into(),
            eylem: duzelt(),
        }),
        None => {}
    }
    if ram_toplam > 0 && ram_toplam < 15 << 30 {
        v.push(m(Durum::Uyari, "RAM", t!("{} · en az 16 GB gerekir; sanal belleği sistem yönetimli tut, öteki uygulamaları kapat",
                                         "{} · 16 GB or more is needed; keep the page file system managed and close other apps", gb(ram_toplam))));
    }
    // kayıt defteri okunamadıysa eski ölçü: o anki sayfa dosyası boyutu
    if let (Some(sg), None) = (sanal_gb, &sd) {
        let ram_g = ram_toplam as f32 / 1_073_741_824.0;
        let sg_txt = format!("{sg:.1} GB").replace('.', if crate::dil::en() { "." } else { "," });
        if sg < 8.0 && ram_g <= 34.0 {
            v.push(Madde {
                durum: Durum::Uyari,
                ad: t!("Sanal bellek", "Page file").into(),
                deger: t!("{sg_txt} · az (çökmeyi artırır)", "{sg_txt} · small (raises crash risk)"),
                eylem: Some((t!("Ayarla", "Open").into(), "sanal".into())),
            });
        } else {
            v.push(m(Durum::Tamam, t!("Sanal bellek", "Page file"), sg_txt));
        }
    }
    let avx2 = avx2_var();
    if !avx2 {
        v.push(m(Durum::Hata, t!("İşlemci AVX2", "CPU AVX2"), t!("desteklemiyor", "unsupported")));
    }
    let onbellek = p.map(|p| klasor_boyutu(&p.cache_dir()).0).unwrap_or(0);
    let bos = p.and_then(|p| disk_bos(&p.dir));
    // shader önbelleğinin sürücüsü: VODKA 20 GB boş ister (önbellek 9+ GB'a çıkıyor); öteki portlarda 8 GB yeter
    let onb_bos = p.and_then(|p| {
        let d = p.cache_dir();
        disk_bos(d.ancestors().find(|a| a.exists()).unwrap_or(&d))
    });
    let esik: u64 = if p.is_some_and(|p| p.vodka()) { 20 } else { 8 };
    if let Some(b) = onb_bos.or(bos) {
        if b < esik << 30 {
            v.push(m(Durum::Uyari, t!("Diskte yer az", "Low disk space"),
                     t!("shader önbelleği sürücüsünde {} boş · {} GB lazım", "{} free on the shader cache drive · needs {} GB", gb(b), esik)));
        }
    }
    let ssd = p.and_then(|p| p.oyun_dir().or_else(|| Some(p.dir.clone()))).and_then(|d| ssd_mi(&d));
    Sonuc { maddeler: v, vram, onbellek, kart: kart_adi, surucu, nvidia, ram_toplam, islemci, is_parcacigi, disk_bos: bos, heap, ssd, hags, sanal_gb, avx2 }
}

/// Süreç açık mı (ada göre, büyük/küçük harf duyarsız). Toolhelp anlık görüntüsü: yalnız ad listesi,
/// bellek/CPU toplamaz; 3 sn'de bir çağrılır, sysinfo'nun tam taramasından çok ucuz.
#[cfg(windows)]
pub fn surec_var(ad: &str) -> bool {
    #[repr(C)]
    struct Pe32 {
        size: u32, usage: u32, pid: u32, heap: usize, module: u32, threads: u32,
        parent: u32, prio: i32, flags: u32, exe: [u16; 260],
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> isize;
        fn Process32FirstW(snap: isize, pe: *mut Pe32) -> i32;
        fn Process32NextW(snap: isize, pe: *mut Pe32) -> i32;
        fn CloseHandle(h: isize) -> i32;
    }
    const TH32CS_SNAPPROCESS: u32 = 0x2;
    // SAFETY: belgelenmiş Toolhelp çağrıları; yapı boyutu dwSize ile bildirilir, tutamaç kapatılır.
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == -1 {
            return false;
        }
        let mut pe: Pe32 = std::mem::zeroed();
        pe.size = std::mem::size_of::<Pe32>() as u32;
        let mut var = false;
        let benim = std::process::id();
        let mut ok = Process32FirstW(snap, &mut pe) != 0;
        while ok {
            let n = pe.exe.iter().position(|&c| c == 0).unwrap_or(pe.exe.len());
            // Rampa'nın kendi alt süreçleri (sistem kontrolündeki "larp nv-profile" gibi) sayılmaz:
            // Rampa'nın başlattığı oyun ayrıca izlenir
            if pe.parent != benim && String::from_utf16_lossy(&pe.exe[..n]).eq_ignore_ascii_case(ad) {
                var = true;
                break;
            }
            ok = Process32NextW(snap, &mut pe) != 0;
        }
        CloseHandle(snap);
        var
    }
}
#[cfg(not(windows))]
pub fn surec_var(_: &str) -> bool {
    false
}

/// Adı verilen süreçlerin exe yolları (Rampa'nın kendi alt süreçleri hariç). Yolu okunamayan süreç `None`.
#[cfg(windows)]
pub fn surec_yollari(adlar: &[&str]) -> Vec<Option<std::path::PathBuf>> {
    #[repr(C)]
    struct Pe32 {
        size: u32, usage: u32, pid: u32, heap: usize, module: u32, threads: u32,
        parent: u32, prio: i32, flags: u32, exe: [u16; 260],
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> isize;
        fn Process32FirstW(snap: isize, pe: *mut Pe32) -> i32;
        fn Process32NextW(snap: isize, pe: *mut Pe32) -> i32;
        fn CloseHandle(h: isize) -> i32;
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
        fn QueryFullProcessImageNameW(h: isize, flags: u32, ad: *mut u16, boy: *mut u32) -> i32;
    }
    const TH32CS_SNAPPROCESS: u32 = 0x2;
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    let mut v = Vec::new();
    // SAFETY: belgelenmiş Toolhelp ve süreç sorgu çağrıları; tamponlar boyutlarıyla verilir, tutamaçlar kapatılır.
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == -1 {
            return v;
        }
        let mut pe: Pe32 = std::mem::zeroed();
        pe.size = std::mem::size_of::<Pe32>() as u32;
        let benim = std::process::id();
        let mut ok = Process32FirstW(snap, &mut pe) != 0;
        while ok {
            let n = pe.exe.iter().position(|&c| c == 0).unwrap_or(pe.exe.len());
            let ad = String::from_utf16_lossy(&pe.exe[..n]);
            if pe.parent != benim && adlar.iter().any(|a| ad.eq_ignore_ascii_case(a)) {
                let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pe.pid);
                let mut yol = None;
                if h != 0 {
                    let mut tampon = [0u16; 1024];
                    let mut boy = tampon.len() as u32;
                    if QueryFullProcessImageNameW(h, 0, tampon.as_mut_ptr(), &mut boy) != 0 {
                        yol = Some(std::path::PathBuf::from(String::from_utf16_lossy(&tampon[..boy as usize])));
                    }
                    CloseHandle(h);
                }
                v.push(yol);
            }
            ok = Process32NextW(snap, &mut pe) != 0;
        }
        CloseHandle(snap);
    }
    v
}
#[cfg(not(windows))]
pub fn surec_yollari(_: &[&str]) -> Vec<Option<std::path::PathBuf>> {
    Vec::new()
}

/// AMD Radeon ekran kartı mı (NVIDIA dışında adı AMD/Radeon geçen kartlar).
pub fn amd_kart_mi(kart: &str, nvidia: bool) -> bool {
    let k = kart.to_ascii_uppercase();
    !nvidia && (k.contains("AMD") || k.contains("RADEON"))
}

/// Ekran kartı ↔ larp paketi uyumunu denetler:
/// - AMD kart + Gimzzy: Gimzzy AMD desteklemez → tek tık `larp-amd indir`
/// - AMD kart + NVIDIA larp: → tek tık `AMD'ye geç`
/// - NVIDIA kart + AMD larp: → tek tık `NVIDIA'ya geç`
pub fn amd_paket_kontrol(p: &Paket, kart: &str, nvidia: bool) -> Option<Madde> {
    if p.sas_cnf() {
        return None;
    }
    if amd_kart_mi(kart, nvidia) {
        if p.gimzzy_tabani() {
            if p.gimzzy_v4() {
                return Some(Madde {
                    durum: Durum::Uyari,
                    ad: t!("Gimzzy V4 AMD (deneysel)", "Gimzzy V4 AMD (experimental)").into(),
                    deger: t!("AMD desteği henüz denenmedi · sorun çıkarsa larp-amd önerilir", "AMD support is untested · use larp-amd if issues occur").into(),
                    eylem: Some((t!("larp-amd indir", "Get larp-amd").into(), "larp_amd_kur".into())),
                });
            }
            return Some(Madde {
                durum: Durum::Uyari,
                ad: t!("Gimzzy AMD desteklemez", "Gimzzy doesn't support AMD").into(),
                deger: t!("AMD kartta Gimzzy çöker · larp-amd kurmalısın", "Gimzzy crashes on AMD GPUs · install larp-amd").into(),
                eylem: Some((t!("larp-amd indir", "Get larp-amd").into(), "larp_amd_kur".into())),
            });
        }
        if crate::larp_indir::amd_mi(&p.dir) == Some(false) {
            return Some(Madde {
                durum: Durum::Uyari,
                ad: t!("AMD larp paketi", "AMD larp package").into(),
                deger: t!("NVIDIA sürümü kurulu · AMD kartta larp-amd gerekir", "NVIDIA build installed · AMD GPUs need larp-amd").into(),
                eylem: Some((t!("AMD'ye geç", "Switch to AMD").into(), "larp_amd".into())),
            });
        }
    } else if nvidia && !p.gimzzy_tabani() && crate::larp_indir::amd_mi(&p.dir) == Some(true) {
        return Some(Madde {
            durum: Durum::Uyari,
            ad: t!("NVIDIA larp paketi", "NVIDIA larp package").into(),
            deger: t!("AMD sürümü kurulu · NVIDIA kartta resmi larp gerekir", "AMD build installed · NVIDIA GPUs need official larp").into(),
            eylem: Some((t!("NVIDIA'ya geç", "Switch to NVIDIA").into(), "larp_nv".into())),
        });
    }
    None
}
/// AMD RX 6000 (32.0.21045.29003) / RX 9000 (32.0.32029.2010) güncel sürümlerinde DX12 çökmesi
/// raporlandığı için "eski" değil "eski kararlı sürüme dön" şeklinde açıkça belirtilir.
pub fn surucu_sorunu(kart: &str, surucu: &str, nvidia: bool) -> Option<Madde> {
    let s = surucu.trim();
    if s.is_empty() {
        return None;
    }
    let k = kart.to_ascii_uppercase();
    if nvidia {
        let mut parca = s.split('.');
        let ana = parca.next().and_then(|x| x.parse::<u32>().ok())?;
        let alt = parca.next().and_then(|x| x.parse::<u32>().ok()).unwrap_or(0);
        // VODKA PC Setup'ın MIN_NVIDIA_DRIVER'ı (572.16): DLSS 4 / kare üretimi ve daha az sürücü sıfırlanması
        if ana > 0 && (ana, alt) < (572, 16) {
            return Some(Madde {
                durum: Durum::Uyari,
                ad: t!("NVIDIA sürücüsü", "NVIDIA driver").into(),
                deger: t!("{s} · eski (572.16+ önerilir)", "{s} · outdated (572.16+ recommended)"),
                eylem: Some((t!("İndir", "Download").into(), "surucu:nvidia".into())),
            });
        }
        return None;
    }
    if (k.contains("RX 90") || k.contains("RX90")) && s == "32.0.32029.2010" {
        return Some(Madde {
            durum: Durum::Uyari,
            ad: t!("AMD sürücüsü", "AMD driver").into(),
            deger: t!("{s} · RX 9000'de shader çökmesi (larp-amd.2 veya farklı sürüm)", "{s} · RX 9000 shader crash (larp-amd.2 or different driver)"),
            eylem: Some((t!("Sürümler", "Drivers").into(), "surucu:amd".into())),
        });
    }
    if (k.contains("RX 6") || k.contains("RX6")) && s == "32.0.21045.29003" {
        return Some(Madde {
            durum: Durum::Uyari,
            ad: t!("AMD sürücüsü", "AMD driver").into(),
            deger: t!("{s} · RX 6000'de çökme (eski sürüme dön: 25.9.1)", "{s} · RX 6000 crash (roll back to 25.9.1)"),
            eylem: Some((t!("Sürümler", "Drivers").into(), "surucu:amd".into())),
        });
    }
    None
}

/// Portların exe'lerinin istediği Visual C++ 2015-2022 x64 dosyaları (vodka.exe ve larp.exe üçünü de yükler; 11.12
/// Discord: Redistributable'ı olmayan bilgisayar). Önce paketin kendi klasörü, sonra System32. Döner: eksikler.
pub fn vc_eksik(paket_dizinleri: &[&std::path::Path]) -> Vec<&'static str> {
    let sys = std::env::var_os("SystemRoot").map(|r| std::path::PathBuf::from(r).join("System32"));
    ["vcruntime140.dll", "vcruntime140_1.dll", "msvcp140.dll"]
        .into_iter()
        .filter(|ad| !paket_dizinleri.iter().any(|d| d.join(ad).is_file()) && !sys.as_ref().is_some_and(|s| s.join(ad).is_file()))
        .collect()
}

fn vc_madde(eksik: &[&str]) -> Madde {
    Madde {
        durum: Durum::Hata,
        ad: "Visual C++ Runtime".into(),
        deger: t!("eksik: {} (oyun açılmaz)", "missing: {} (the game won't start)", eksik.join(", ")),
        eylem: Some((t!("İndir", "Download").into(), "vcredist".into())),
    }
}

/// Paketteki kritik çalışma zamanı dosyalarını denetler: D3D12Core.dll, Visual C++, DLSS/FSR.
pub fn runtime_kontrol(p: &Paket, nvidia: bool) -> Vec<Madde> {
    let mut v = Vec::new();
    let vc = vc_eksik(&[&p.bin(), &p.dir]);
    if !vc.is_empty() {
        v.push(vc_madde(&vc));
    }
    if p.vodka() {
        let (kart, _) = kart_bilgisi();
        let toplam = crate::vodka::RUNTIMELER.iter().filter(|(b, ..)| crate::vodka::gerekli_mi(b, nvidia, &kart)).count();
        let eksik = crate::vodka::eksik_runtimeler_kart(&p.dir, nvidia, &kart);
        if eksik.is_empty() {
            // Hepsi hazırsa düğme gösterme: "Tümünü kur" yanıltıyordu (12.12 Discord).
            v.push(m(Durum::Tamam, t!("VODKA runtime'ları", "VODKA runtimes"), t!("{toplam}/{toplam} hazır", "{toplam}/{toplam} ready")));
        } else {
            let adlar: Vec<&str> = eksik.iter().map(|(_, a)| *a).collect();
            v.push(Madde {
                durum: if eksik.iter().any(|(b, _)| *b == "D3D12") { Durum::Hata } else { Durum::Uyari },
                ad: t!("VODKA runtime'ları", "VODKA runtimes").into(),
                deger: t!("{}/{toplam} · eksik: {}", "{}/{toplam} · missing: {}", toplam - eksik.len(), adlar.join(", ")),
                eylem: Some((t!("Eksikleri kur", "Install missing").into(), "vodka_rt".into())),
            });
        }
        return v;
    }
    let bin = p.bin();
    if !bin.join("D3D12").join("D3D12Core.dll").is_file() {
        v.push(Madde {
            durum: Durum::Hata,
            ad: "D3D12 Agility SDK".into(),
            deger: t!("D3D12Core.dll eksik", "D3D12Core.dll missing").into(),
            eylem: Some((t!("Onar", "Repair").into(), "larp_onar".into())),
        });
    }
    let dlss_var = bin.join("dlss").join("nvngx_dlss.dll").is_file();
    let fsr_var = bin.join("fsr").join("amd_fidelityfx_loader_dx12.dll").is_file();
    if nvidia && !dlss_var && !fsr_var {
        v.push(Madde {
            durum: Durum::Uyari,
            ad: t!("Ölçekleyici DLL", "Upscaler DLLs").into(),
            deger: t!("DLSS/FSR eksik · paketi kontrol et", "DLSS/FSR missing · check package").into(),
            eylem: Some((t!("Onar", "Repair").into(), "larp_onar".into())),
        });
    } else if !nvidia && !fsr_var {
        v.push(Madde {
            durum: Durum::Uyari,
            ad: t!("Ölçekleyici DLL", "Upscaler DLLs").into(),
            deger: t!("FSR eksik · paketi kontrol et", "FSR missing · check package").into(),
            eylem: Some((t!("Onar", "Repair").into(), "larp_onar".into())),
        });
    }
    v
}

#[cfg(all(test, windows))]
mod guc_testi {
    #[test]
    fn guc_modu_katmani_okunur() {
        // Windows 10 1709+: işlev var ve bir GUID döner (bu bilgisayarda plan Nihai, katman boş ya da sıfır)
        let g = super::katman::simdiki();
        assert!(g.is_some(), "PowerGetEffectiveOverlayScheme okunamadı");
        println!("katman: {:?}, en iyi mi: {}", g, super::katman_en_iyi());
    }
}

#[cfg(test)]
mod surucu_ve_runtime_test {
    use super::*;

    #[test]
    fn amd_bellegi_adindan() {
        assert_eq!(bilinen_vram("AMD Radeon RX 7700 XT"), Some(12));
        assert_eq!(bilinen_vram("AMD Radeon RX 7600 XT"), Some(16));
        assert_eq!(bilinen_vram("AMD Radeon RX 7600"), Some(8));
        assert_eq!(bilinen_vram("AMD Radeon(TM) Graphics"), None);
    }

    #[test]
    fn bilinen_sorunlu_suruculer_yakalanir() {
        let rx9 = surucu_sorunu("AMD Radeon RX 9070 XT", "32.0.32029.2010", false).expect("RX 9000 uyarısı");
        assert_eq!(rx9.eylem.as_ref().map(|e| e.1.as_str()), Some("surucu:amd"));
        let rx6 = surucu_sorunu("AMD Radeon RX 6700 XT", "32.0.21045.29003", false).expect("RX 6000 uyarısı");
        assert_eq!(rx6.eylem.as_ref().map(|e| e.1.as_str()), Some("surucu:amd"));
        assert!(rx6.deger.contains("25.9.1"));
        assert!(surucu_sorunu("AMD Radeon RX 6700 XT", "32.0.21030.2001", false).is_none());
        let nv_eski = surucu_sorunu("NVIDIA GeForce RTX 3070 Ti", "551.86", true).expect("eski NVIDIA uyarısı");
        assert_eq!(nv_eski.eylem.as_ref().map(|e| e.1.as_str()), Some("surucu:nvidia"));
        assert!(surucu_sorunu("NVIDIA GeForce RTX 3070 Ti", "576.28", true).is_none());
    }

    #[test]
    fn vodka_runtime_hazirsa_dugme_yok() {
        let d = std::env::temp_dir().join(format!("rampa-vodka-rt-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("shader-replace")).unwrap();
        std::fs::write(d.join("vodka.exe"), b"MZ").unwrap();
        for (_, _, klasor, isaret) in crate::vodka::RUNTIMELER {
            let p = d.join(klasor).join(isaret);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, b"mz").unwrap();
        }
        let p = Paket { dir: d.clone() };
        let hazir = runtime_kontrol(&p, false);
        let satir = hazir.iter().find(|x| x.ad.contains("VODKA")).expect("VODKA runtime satırı");
        assert!(satir.eylem.is_none(), "9/9 hazırken 'Tümünü kur' düğmesi görünmemeli");
        // bir dosya eksilince düğme geri gelir
        std::fs::remove_file(d.join("D3D12").join("D3D12Core.dll")).unwrap();
        let eksik = runtime_kontrol(&p, false);
        let satir = eksik.iter().find(|x| x.ad.contains("VODKA")).expect("VODKA runtime satırı");
        assert_eq!(satir.eylem.as_ref().map(|e| e.1.as_str()), Some("vodka_rt"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn eksik_d3d12_ve_olcekleyici_yakalanir() {
        let d = std::env::temp_dir().join(format!("rampa-rt-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("bin")).unwrap();
        let p = Paket { dir: d.clone() };
        let m = runtime_kontrol(&p, true);
        assert!(m.iter().any(|x| x.ad == "D3D12 Agility SDK"));
        assert!(m.iter().any(|x| x.eylem.as_ref().map(|e| e.1.as_str()) == Some("larp_onar")));
        std::fs::create_dir_all(d.join("bin").join("D3D12")).unwrap();
        std::fs::write(d.join("bin").join("D3D12").join("D3D12Core.dll"), b"mz").unwrap();
        std::fs::create_dir_all(d.join("bin").join("dlss")).unwrap();
        std::fs::write(d.join("bin").join("dlss").join("nvngx_dlss.dll"), b"mz").unwrap();
        std::fs::write(d.join("bin").join("vcruntime140.dll"), b"mz").unwrap();
        assert!(runtime_kontrol(&p, true).is_empty());
        // AMD ekran kartında NVIDIA larp paketi kuruluysa tek tık "AMD'ye geç" uyarısı çıkar
        std::fs::write(d.join("BUILD.txt"), "LARP v1.2.3 (Windows)\r\n").unwrap();
        let u = amd_paket_kontrol(&p, "AMD Radeon RX 6700 XT", false).expect("AMD kartta NVIDIA larp uyarısı");
        assert_eq!(u.eylem.as_ref().map(|e| e.1.as_str()), Some("larp_amd"));
        assert!(amd_paket_kontrol(&p, "NVIDIA GeForce RTX 4070", true).is_none());
        std::fs::write(d.join("BUILD.txt"), "LARP v1.2.3-amd.2 (Windows AMD)\r\n").unwrap();
        assert!(amd_paket_kontrol(&p, "AMD Radeon RX 6700 XT", false).is_none());
        // NVIDIA kartta AMD larp paketi kuruluysa uyarır
        let nv_u = amd_paket_kontrol(&p, "NVIDIA GeForce RTX 4070", true).expect("NVIDIA kartta AMD larp uyarısı");
        assert_eq!(nv_u.eylem.as_ref().map(|e| e.1.as_str()), Some("larp_nv"));
        // AMD kartta Gimzzy V3 "desteklemez", V4 "deneysel" uyarısı verir
        std::fs::write(d.join("COPYRIGHT-GIMZZY.txt"), "g").unwrap();
        let g_u = amd_paket_kontrol(&p, "AMD Radeon RX 9060 XT", false).expect("AMD kartta Gimzzy uyarısı");
        assert_eq!(g_u.eylem.as_ref().map(|e| e.1.as_str()), Some("larp_amd_kur"));
        assert!(g_u.ad.contains("desteklemez") || g_u.ad.contains("doesn't support"));
        std::fs::write(d.join("CHANGES.txt"), "GIMZZY larp V4 - CHANGES (2026-12-07)\r\n").unwrap();
        let g4_u = amd_paket_kontrol(&p, "AMD Radeon RX 9060 XT", false).expect("AMD kartta Gimzzy V4 uyarısı");
        assert!(g4_u.ad.contains("V4") && (g4_u.ad.contains("deneysel") || g4_u.ad.contains("experimental")));
        assert!(amd_paket_kontrol(&p, "NVIDIA GeForce RTX 4070", true).is_none());
        let _ = std::fs::remove_dir_all(d);
    }
}



#[cfg(test)]
mod sayfa_test {
    use super::*;
    #[test]
    fn sayfa_dosyasi_okunur_ve_esik() {
        assert_eq!(sayfa_dosyasi_ayristir(r"?:\pagefile.sys"), SayfaDosyasi::Yonetimli);
        assert_eq!(sayfa_dosyasi_ayristir(r"C:\pagefile.sys 0 0"), SayfaDosyasi::Yonetimli);
        assert_eq!(sayfa_dosyasi_ayristir(r"C:\pagefile.sys"), SayfaDosyasi::Yonetimli);
        assert_eq!(sayfa_dosyasi_ayristir(r"C:\pagefile.sys 16384 40960"), SayfaDosyasi::Ozel(40960));
        assert_eq!(sayfa_dosyasi_ayristir(r"C:\pagefile.sys 1024 4096\0D:\pagefile.sys 2048 8192"), SayfaDosyasi::Ozel(8192));
        assert_eq!(sayfa_dosyasi_ayristir(""), SayfaDosyasi::Yok);
        // 16 GB RAM: 20 GB sayfa dosyası; 32 GB RAM: en az 16 GB
        assert_eq!(sayfa_dosyasi_istenen_mb(16 * 1024), 20 * 1024);
        assert_eq!(sayfa_dosyasi_istenen_mb(32 * 1024), 16 * 1024);
        assert!(crate::vodka::gerekli_mi("DLSSINT8", true, "NVIDIA GeForce RTX 3070 Ti Laptop GPU"));
        assert!(!crate::vodka::gerekli_mi("DLSSINT8", true, "NVIDIA GeForce RTX 4070"));
        assert!(!crate::vodka::gerekli_mi("DLSSRR", false, "AMD Radeon RX 7800 XT"));
        assert!(crate::vodka::gerekli_mi("XeSS", false, "AMD Radeon RX 7800 XT"));
    }
}

#[cfg(test)]
mod vc_test {
    #[test]
    fn vc_paket_klasorunden_ya_da_system32den() {
        let d = std::env::temp_dir().join(format!("rampa-test-vc-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        for ad in ["vcruntime140.dll", "vcruntime140_1.dll", "msvcp140.dll"] {
            std::fs::write(d.join(ad), b"mz").unwrap();
        }
        assert!(super::vc_eksik(&[&d]).is_empty(), "pakette varsa eksik yok");
        // bu makinede System32'de kurulu: boş klasörle de eksik çıkmaz
        assert!(super::vc_eksik(&[&d.join("yok")]).is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }
}
