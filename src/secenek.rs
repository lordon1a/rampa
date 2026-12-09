//! Grafik sayfasındaki ek satırlar: larp'ın başlatırken okuduğu değişkenler (ekran modu, çözünürlük, HDR),
//! Windows'un ekran kartı tercihi ve Gimzzy paketinin options.ini seçenekleri.
//! Değişkenlerin anlamı larp'ın docs/environment-variables.md'sinden; Gimzzy'ninkiler onun launch.ps1'inden.

use crate::ayar::Ayar;
use crate::larp::Paket;
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Yer {
    /// Rampa saklar (rampa.ini `ek.<id>`), oyuna ortam değişkeni olarak verir. İlk değer = değişken yok.
    Ortam(&'static str),
    /// Windows'un ekran kartı tercihi (HKCU\Software\Microsoft\DirectX\UserGpuPreferences).
    Kart,
    /// Rampa'nın pencere yönlendirmesi (rampa.ini `ek.<id>`; ortam değişkeni değil).
    Pencere,
    /// Gimzzy options.ini anahtarı.
    Gimzzy(&'static str),
}

pub struct Ek {
    pub id: &'static str,
    pub ad: (&'static str, &'static str),
    pub ac: (&'static str, &'static str),
    /// (değer, Türkçe ad, İngilizce ad); ilki varsayılan
    pub degerler: &'static [(&'static str, &'static str, &'static str)],
    pub yer: Yer,
}

pub const EKLER: &[Ek] = &[
    Ek {
        id: "ek_kart",
        ad: ("Ekran kartı", "Graphics card"),
        ac: ("İki kartlı laptopta oyun güçlü kartta açılsın. Masaüstünde fark etmez.",
             "On a laptop with two GPUs, run the game on the strong one. No effect on a desktop."),
        degerler: &[("guclu", "Güçlü kart", "Strong GPU"), ("windows", "Windows seçsin", "Let Windows pick"),
                    ("tasarruf", "Tasarruflu kart", "Power-saving GPU")],
        yer: Yer::Kart,
    },
    Ek {
        id: "ek_ekran",
        ad: ("Ekran modu", "Display mode"),
        ac: ("Pencere, kenarlıksız tam ekran ya da tam ekran. Oyunda Alt+Enter da çalışır.",
             "Window, borderless fullscreen or exclusive fullscreen. Alt+Enter works in game too."),
        degerler: &[("default", "Pencere", "Window"), ("borderless", "Kenarlıksız tam ekran", "Borderless fullscreen"),
                    ("fullscreen", "Tam ekran", "Fullscreen")],
        yer: Yer::Ortam("LARP_DISPLAY_MODE"),
    },
    Ek {
        id: "ek_monitor",
        ad: ("Monitör", "Monitor"),
        ac: ("Çift monitörde oyun hangi ekranda açılsın. Otomatik: Windows'un birincil ekranı.",
             "Which display to open the game on in multi-monitor setups. Automatic: primary monitor."),
        degerler: &[("default", "Otomatik", "Automatic"), ("1", "1. Monitör", "Monitor 1"),
                    ("2", "2. Monitör", "Monitor 2"), ("3", "3. Monitör", "Monitor 3")],
        yer: Yer::Pencere,
    },
    Ek {
        id: "ek_cozunurluk",
        ad: ("Çözünürlük", "Resolution"),
        ac: ("Oyunun çıkış boyutu. 16:10 ve geniş ekranlar (3440, 5120) oyunun 1.0.2.1 sürümünde desteklenir.",
             "The game's output size. 16:10 and ultrawide (3440, 5120) sizes work on game build 1.0.2.1."),
        degerler: &[("default", "Otomatik", "Automatic"), ("960x540", "960×540", "960×540"),
                    ("1024x576", "1024×576", "1024×576"), ("1280x720", "1280×720", "1280×720"),
                    ("1280x800", "1280×800 (16:10)", "1280×800 (16:10)"),
                    ("1366x768", "1366×768", "1366×768"), ("1600x900", "1600×900", "1600×900"),
                    ("1664x936", "1664×936", "1664×936"),
                    ("1920x1080", "1920×1080", "1920×1080"), ("1920x1200", "1920×1200 (16:10)", "1920×1200 (16:10)"),
                    ("2560x1440", "2560×1440", "2560×1440"), ("2560x1600", "2560×1600 (16:10)", "2560×1600 (16:10)"),
                    ("2880x1800", "2880×1800 (16:10)", "2880×1800 (16:10)"),
                    ("3840x2160", "3840×2160 (4K)", "3840×2160 (4K)"), ("3840x2400", "3840×2400 (16:10)", "3840×2400 (16:10)"),
                    ("3440x1440", "3440×1440 geniş", "3440×1440 ultrawide"),
                    ("5120x1440", "5120×1440 çok geniş", "5120×1440 super ultrawide"),
                    ("5120x2160", "5120×2160 (5K geniş)", "5120×2160 (5K ultrawide)")],
        yer: Yer::Ortam("LARP_RESOLUTION"),
    },
    Ek {
        id: "ek_hdr",
        ad: ("HDR10", "HDR10"),
        ac: ("Windows'ta HDR açıksa oyun da HDR10 çizer (tüm portlar). Parlaklık ayarları Tüm ayarlar'da. HDR ekranın yoksa kapalı bırak.",
             "With Windows HDR on, the game draws HDR10 (all ports). Brightness settings are under All settings. Leave off without an HDR display."),
        degerler: &[("default", "Kapalı", "Off"), ("1", "Açık", "On")],
        yer: Yer::Ortam("LARP_HDR"),
    },
    Ek {
        id: "ek_derleyici",
        ad: ("Shader derleme hızı", "Shader compile speed"),
        ac: ("Kaç iş parçacığı shader derlesin. Otomatik: 32 GB'a kadar RAM'de 12 (larp kendisi 16 GB'da 4'e düşürüyor, çok yavaş). Oyun ilk açılışta donarsa 8 dene.",
             "How many threads compile shaders. Automatic: 12 up to 32 GB of RAM (larp itself drops to 4 on 16 GB, very slow). If the first start freezes, try 8."),
        degerler: &[("default", "Otomatik (Rampa seçer)", "Automatic (Rampa picks)"), ("4", "Yavaş (4, larp'ın)", "Slow (4, larp's)"), ("8", "Hızlı (8)", "Fast (8)"), ("12", "Çok hızlı (12)", "Faster (12)"),
                    ("max", "En hızlı (hepsi)", "Fastest (all)")],
        yer: Yer::Ortam("LARP_PRELOAD_THREADS"),
    },
    Ek {
        id: "ek_bekleme",
        ad: ("Sürüşte shader bekleme", "Shader wait while driving"),
        ac: ("Yeni bir shader hazır değilken oyun onu bekler (1-4 sn donma). 4 ms: en çok 4 ms bekler, nesne bir an geç görünür ama donmaz.",
             "When a new shader isn't ready the game waits for it (1-4 s freeze). 4 ms: waits at most 4 ms; the object shows a moment late but nothing freezes."),
        degerler: &[("default", "Bekle (larp'ın)", "Wait (larp's)"), ("4", "Donma yerine atla (4 ms)", "Skip instead of freezing (4 ms)"),
                    ("8", "Atla (8 ms)", "Skip (8 ms)")],
        yer: Yer::Ortam("LARP_PIPELINE_WAIT_MS"),
    },
    Ek {
        id: "ek_fsr_fg",
        ad: ("FSR kare üretimi sürümü", "FSR frame generation version"),
        ac: ("AMD RX 9000'de kare üretimi GPU kaybı yaparsa 3.1 seç (larp-amd.2+). Otomatik: sürücünün en yeni sürümü.",
             "On AMD RX 9000, pick 3.1 if frame generation drops the GPU (larp-amd.2+). Automatic: newest driver version."),
        degerler: &[("default", "Otomatik (sürücü)", "Automatic (driver)"), ("3.1", "3.1 (RX 9000 kararlı)", "3.1 (RX 9000 stable)")],
        yer: Yer::Ortam("LARP_FSR_FG_VERSION"),
    },
    // FG gölgelenmesi (ghosting) denemeleri: Gimzzy V3+, larp-dilih ve larp 1.2.6 exe'si okur (oyun içinde
    // "Frame gen" ayarları fg_dilated / fg_jittered, aynı değişkenler). larp 1.3.0'da yok: orada satır görünmez.
    Ek {
        id: "ek_fg_dilated",
        ad: ("FG: genişletilmiş hareket (dilated)", "FG: dilated motion"),
        ac: ("Kare üretiminde hareket eden şeylerin arkasında iz (ghosting) kalıyorsa aç. Portun kendi ayarı; sonraki açılışta etkili.",
             "Turn on if moving things leave a trail (ghosting) with frame generation. The port's own setting; applies at the next start."),
        degerler: &[("default", "Portun varsayılanı", "Port default"), ("1", "Açık", "On"), ("0", "Kapalı", "Off")],
        yer: Yer::Ortam("LARP_SLFG_DILATED"),
    },
    Ek {
        id: "ek_fg_jittered",
        ad: ("FG: titreşimli hareket (jittered)", "FG: jittered motion"),
        ac: ("Gölgelenme sürerse dilated ile birlikte dene; Açık ya da Kapalı hangisi daha temizse. Sonraki açılışta etkili.",
             "If ghosting stays, try it with dilated: On or Off, whichever looks cleaner. Applies at the next start."),
        degerler: &[("default", "Portun varsayılanı", "Port default"), ("1", "Açık", "On"), ("0", "Kapalı", "Off")],
        yer: Yer::Ortam("LARP_SLFG_JITTERED"),
    },
    Ek {
        id: "ek_isin",
        ad: ("Işın izleme", "Ray tracing"),
        ac: ("Azaltılmış: ışın izlemeli gölgeler en düşükte, daha çok fps. Kapalı: hepsi kapalı.",
             "Reduced: ray-traced shadows at their lowest, more fps. Off: all of it off."),
        degerler: &[("full", "Tam", "Full"), ("reduced", "Azaltılmış", "Reduced"), ("off", "Kapalı", "Off")],
        yer: Yer::Gimzzy("ray_tracing"),
    },
    Ek {
        id: "ek_ultra",
        ad: ("Grafik düzeyi", "Graphics level"),
        ac: ("Ultra: oyunun bütün kalite ayarları en yüksekte. Çok fps götürür; güçlü kart ister.",
             "Ultra: every quality setting at its highest. Costs a lot of fps; needs a strong card."),
        degerler: &[("default", "Konsolunki", "Console's"), ("ultra", "Ultra", "Ultra")],
        yer: Yer::Gimzzy("graphics"),
    },
    Ek {
        id: "ek_shader",
        ad: ("Açılışta shader bekleme", "Shader wait at start"),
        ac: ("Atla: oyun hemen açılır ama shader'lar bitene kadar takılır. İlk açılışta tam bırak.",
             "Skip: the game starts at once but stutters until shaders are done. Leave full on first start."),
        degerler: &[("full", "Tam", "Full"), ("skip", "Atla", "Skip")],
        yer: Yer::Gimzzy("shader_wait"),
    },
    Ek {
        id: "ek_kayit",
        ad: ("Çizim iş parçacığı", "Recording threads"),
        ac: ("Kalabalık yerlerde saniyelerce donuyorsa 5 dene (oyunun kendi düzeni).",
             "If busy places freeze for seconds, try 5 (the game's own setup)."),
        degerler: &[("default", "Otomatik (8)", "Automatic (8)"), ("5", "5", "5"), ("6", "6", "6"), ("7", "7", "7"), ("8", "8", "8")],
        yer: Yer::Gimzzy("recording_threads"),
    },
    Ek {
        id: "ek_klavye",
        ad: ("Klavye ve fare", "Mouse and keyboard"),
        ac: ("Gimzzy'nin klavye düzeni (bin\\bindings.ini). Kolla oynuyorsan kapat.",
             "Gimzzy's keyboard layout (bin\\bindings.ini). Turn off if you play on a pad."),
        degerler: &[("on", "Açık", "On"), ("off", "Kapalı", "Off")],
        yer: Yer::Gimzzy("keyboard"),
    },
];

pub fn bul(id: &str) -> Option<&'static Ek> {
    EKLER.iter().find(|e| e.id == id)
}

/// Bu pakette görünen satırlar.
pub fn gorunen(p: &Paket) -> impl Iterator<Item = &'static Ek> {
    let g = p.gimzzy_tabani();
    let fg = fg_hareket_var(&p.larp_exe());
    EKLER.iter().filter(move |e| match e.yer {
        Yer::Gimzzy(_) => g,
        Yer::Ortam(ad) if ad.starts_with("LARP_SLFG_") => fg,
        _ => true,
    })
}

/// Bu larp.exe FG hareket değişkenlerini (`LARP_SLFG_DILATED/JITTERED`) okuyor mu. exe yüzlerce MB olabilir:
/// yol + değişme zamanı başına bir kez okunur.
pub fn fg_hareket_var(exe: &Path) -> bool {
    use std::sync::Mutex;
    static ON: Mutex<Option<(std::path::PathBuf, Option<std::time::SystemTime>, bool)>> = Mutex::new(None);
    let zaman = std::fs::metadata(exe).and_then(|m| m.modified()).ok();
    let mut k = ON.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((y, z, v)) = k.as_ref() {
        if y == exe && *z == zaman {
            return *v;
        }
    }
    let v = std::fs::read(exe).is_ok_and(|b| {
        let iz = b"LARP_SLFG_DILATED";
        b.windows(iz.len()).any(|w| w == iz)
    });
    *k = Some((exe.to_path_buf(), zaman, v));
    v
}

pub fn deger(p: &Paket, a: &Ayar, e: &Ek) -> String {
    let ilk = e.degerler[0].0;
    let v = match e.yer {
        Yer::Ortam(_) | Yer::Kart | Yer::Pencere => a.ek.get(e.id).cloned(),
        Yer::Gimzzy(k) => gimzzy_oku(&p.dir, k),
    };
    v.filter(|v| e.degerler.iter().any(|d| d.0 == v)).unwrap_or_else(|| ilk.into())
}

pub fn deger_adi(e: &Ek, v: &str) -> String {
    // monitör: gerçek ekranlar (çözünürlük, birincil); bağlı olmayan numara söylenir
    if e.id == "ek_monitor" {
        if let Ok(n) = v.parse::<usize>() {
            let en = crate::dil::en();
            return match crate::baslat::monitorler().get(n.wrapping_sub(1)) {
                Some((w, h, bir)) => format!("{n} · {w}×{h}{}", if *bir { if en { " (main)" } else { " (ana)" } } else { "" }),
                None => format!("{n} · {}", if en { "not connected" } else { "bağlı değil" }),
            };
        }
    }
    let d = e.degerler.iter().find(|d| d.0 == v).unwrap_or(&e.degerler[0]);
    if crate::dil::en() { d.2 } else { d.1 }.into()
}

/// Bir değer yazar: Rampa'nınkiler `a.ek`'e (çağıran kaydeder), Gimzzy'ninkiler options.ini'ye.
pub fn yaz(p: &Paket, a: &mut Ayar, e: &Ek, v: &str) -> std::io::Result<()> {
    match e.yer {
        Yer::Ortam(_) | Yer::Kart | Yer::Pencere => {
            if v == e.degerler[0].0 {
                a.ek.remove(e.id);
            } else {
                a.ek.insert(e.id.into(), v.into());
            }
            Ok(())
        }
        Yer::Gimzzy(k) => crate::baslat::secenek_yaz(&p.dir, k, v),
    }
}

fn gimzzy_oku(dir: &Path, k: &str) -> Option<String> {
    let s = crate::baslat::secenekler(dir);
    Some(match k {
        "ray_tracing" => s.isin,
        "graphics" => s.grafik,
        "shader_wait" => s.shader_bekle,
        "recording_threads" => s.kayit_is,
        "keyboard" => s.klavye,
        _ => return None,
    })
}

/// Rampa'nın sakladığı satırlardan larp'a giden değişkenler (yalnız varsayılandan farklı olanlar).
/// "Otomatik" shader derleyici sayısı: larp 1.1.10+ RAM'e göre çok düşük tutuyor (16 GB'da 4, 24 GB'da 6).
/// 32 GB'a kadar işlemcinin 3/4'ü, en çok 12 (Gimzzy 16 GB'da 15 ile sorunsuz derledi); üstünde larp'a bırakılır.
pub fn otomatik_derleyici(cekirdek: usize, ram_gb: Option<u64>) -> Option<usize> {
    match ram_gb {
        Some(gb) if gb <= 32 => Some((cekirdek * 3 / 4).clamp(4, 12)),
        _ => None,
    }
}

pub fn ortam(a: &Ayar) -> Vec<(String, String)> {
    let mut v = ortam_ekler(a);
    if !v.iter().any(|(k, _)| k == "LARP_PRELOAD_THREADS") {
        let c = std::thread::available_parallelism().map_or(4, |n| n.get());
        let gb = crate::takilma::toplam_ram().map(|b| (b + (1 << 29)) >> 30);
        if let Some(n) = otomatik_derleyici(c, gb) {
            v.push(("LARP_PRELOAD_THREADS".into(), n.to_string()));
        }
    }
    v
}

fn ortam_ekler(a: &Ayar) -> Vec<(String, String)> {
    EKLER
        .iter()
        .filter_map(|e| match e.yer {
            Yer::Ortam(ad) => a.ek.get(e.id).filter(|v| e.degerler.iter().skip(1).any(|d| d.0 == v.as_str()))
                .map(|v| (ad.to_string(), v.clone())),
            _ => None,
        })
        .collect()
}

/// Windows'un larp.exe için ekran kartı tercihi: GpuPreference=2 güçlü, 1 tasarruflu; "windows" kaydı siler.
pub fn kart_uygula(a: &Ayar, larp_exe: &Path) {
    let v = a.ek.get("ek_kart").map(String::as_str).unwrap_or("guclu");
    let anahtar = r"HKCU\Software\Microsoft\DirectX\UserGpuPreferences";
    let ad = larp_exe.display().to_string();
    let mut c = std::process::Command::new("reg");
    match v {
        "windows" => c.args(["delete", anahtar, "/v", &ad, "/f"]),
        "tasarruf" => c.args(["add", anahtar, "/v", &ad, "/t", "REG_SZ", "/d", "GpuPreference=1;", "/f"]),
        _ => c.args(["add", anahtar, "/v", &ad, "/t", "REG_SZ", "/d", "GpuPreference=2;", "/f"]),
    };
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(crate::larp::CREATE_NO_WINDOW);
    }
    let _ = c.stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
}

/// Hazır ayarın Gimzzy seçenekleri: (ışın izleme, grafik düzeyi). Sıra grafik::ONAYAR ile aynı.
/// Not: `off` zorunlu RT aydınlatmasını kapatıp shader titremesi yapabildiği için Patates'te en fazla `reduced`.
pub fn gimzzy_onayar(i: usize, toplam: usize) -> (&'static str, &'static str) {
    match i {
        0 | 1 => ("reduced", "default"),
        _ if i + 1 == toplam => ("full", "ultra"),
        _ => ("full", "default"),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn ortam_yalniz_degisenler() {
        let mut a = Ayar::default();
        assert!(ortam_ekler(&a).is_empty(), "varsayılanda değişken yok");
        a.ek.insert("ek_ekran".into(), "borderless".into());
        a.ek.insert("ek_cozunurluk".into(), "3440x1440".into());
        a.ek.insert("ek_hdr".into(), "bozuk".into());
        let o = ortam_ekler(&a);
        assert!(o.contains(&("LARP_DISPLAY_MODE".into(), "borderless".into())));
        assert_eq!(otomatik_derleyici(20, Some(16)), Some(12), "16 GB, 20 iş parçacığı: 12");
        assert_eq!(otomatik_derleyici(8, Some(16)), Some(6));
        assert_eq!(otomatik_derleyici(4, Some(8)), Some(4));
        assert_eq!(otomatik_derleyici(32, Some(64)), None, "64 GB: larp'ın kendisi");
        assert!(o.contains(&("LARP_RESOLUTION".into(), "3440x1440".into())));
        assert!(o.iter().all(|(k, _)| k != "LARP_HDR"), "geçersiz değer verilmez");
        for e in EKLER {
            assert!(e.degerler.len() >= 2, "{} en az iki değer", e.id);
        }
    }
}
