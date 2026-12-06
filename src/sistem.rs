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

fn m(durum: Durum, ad: &str, deger: impl Into<String>) -> Madde {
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

pub fn gb(b: u64) -> String {
    format!("{:.1} GB", b as f64 / 1_073_741_824.0).replace('.', ",")
}

fn ekran_karti() -> (Madde, Option<u64>) {
    let Some(s) = calistir("nvidia-smi", &["--query-gpu=display_active,name,memory.total", "--format=csv,noheader,nounits"])
    else {
        return (m(Durum::Hata, "NVIDIA ekran kartı", "bulunamadı"), None);
    };
    let p: Vec<&str> = s.lines().next().unwrap_or("").split(',').map(str::trim).collect();
    let ad = p.get(1).copied().unwrap_or("NVIDIA").replace("NVIDIA GeForce ", "").replace(" Laptop GPU", "");
    let vram = p.get(2).and_then(|v| v.parse::<u64>().ok()).map(|mb| mb * 1024 * 1024);
    let madde = if p.first() == Some(&"Enabled") {
        m(Durum::Tamam, "Monitör ekran kartında", ad)
    } else {
        // Optimus: monitör Intel'e bağlıysa oyun görüntüsü Intel üzerinden kopyalanır.
        m(Durum::Uyari, "Monitör Intel'e bağlı", "HDMI'ya tak")
    };
    (madde, vram)
}

fn guc() -> Madde {
    // "Güç Düzeni GUID'si: ... (Nihai Performans)" — parantez içi, dil fark etmez.
    let ad = calistir("powercfg", &["/getactivescheme"])
        .and_then(|s| Some(s[s.rfind('(')? + 1..s.rfind(')')?].to_string()))
        .unwrap_or_else(|| "?".into());
    let sarj = sarjda();
    let yuksek = ["Nihai", "Ultimate", "Yüksek", "High"].iter().any(|k| ad.contains(k));
    let deger = match sarj {
        Some(false) => format!("{ad} · pilde"),
        _ => format!("{ad} · şarjda"),
    };
    if sarj == Some(false) {
        m(Durum::Uyari, "Laptop pilde", deger)
    } else if yuksek {
        m(Durum::Tamam, "Güç modu", deger)
    } else {
        m(Durum::Uyari, "Güç modu düşük", deger)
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
            ad: "Boş RAM az".into(),
            deger: format!("{ad} {}", gb(*b)),
            eylem: Some(("Kapat".into(), format!("kapat:{exe}"))),
        },
        (true, None) => m(Durum::Uyari, "Boş RAM az", format!("{} boş", gb(bos))),
        _ => m(Durum::Tamam, "Boş RAM", format!("{} boş", gb(bos))),
    }
}

fn klasor_boyutu(d: &Path) -> (u64, u32) {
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
}

pub fn kontrol(p: Option<&Paket>) -> Sonuc {
    let mut v = Vec::new();
    match p {
        None => v.push(Madde {
            durum: Durum::Hata,
            ad: "larp klasörü".into(),
            deger: "seçilmedi".into(),
            eylem: Some(("Seç".into(), "klasor".into())),
        }),
        Some(p) if !p.oyun_var() => v.push(Madde {
            durum: Durum::Hata,
            ad: "Oyun klasörü".into(),
            deger: "bulunamadı".into(),
            eylem: Some(("Seç".into(), "oyun".into())),
        }),
        Some(_) => v.push(m(Durum::Tamam, "Oyun klasörü", "bulundu")),
    }
    let (kart, vram) = ekran_karti();
    v.push(kart);
    if let Some(p) = p {
        v.push(match p.shader_heap() {
            Some(h) => m(Durum::Tamam, "NVIDIA shader heap", h),
            None => Madde {
                durum: Durum::Uyari,
                ad: "NVIDIA shader heap".into(),
                deger: "ayarsız".into(),
                eylem: Some(("Ayarla".into(), "heap".into())),
            },
        });
    }
    v.push(guc());
    v.push(ram());
    let onbellek = p.map(|p| klasor_boyutu(&p.dir.join("cache")).0).unwrap_or(0);
    Sonuc { maddeler: v, vram, onbellek }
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
        let mut ok = Process32FirstW(snap, &mut pe) != 0;
        while ok {
            let n = pe.exe.iter().position(|&c| c == 0).unwrap_or(pe.exe.len());
            if String::from_utf16_lossy(&pe.exe[..n]).eq_ignore_ascii_case(ad) {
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
