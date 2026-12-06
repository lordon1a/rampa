//! Oyunu Rampa'nın kendisi başlatır. larp için paketin bin\launch.ps1'inin yaptığının aynısı (v1.1.6'dan
//! okundu): LARP_* değişkenlerini temizler, kendininkileri koyar, `larp.exe run "<oyun>" --execute
//! [--console series-s] [--stream-budget N] -- [-skipToIIS]` çalıştırır, çıktıyı logs\play.log(.err)'e yazar,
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
}

pub fn secenekler(paket_dir: &Path) -> Secenekler {
    let mut s = Secenekler { kare_hizi: "60".into(), akis_butcesi: "default".into() };
    if let Ok(m) = fs::read_to_string(paket_dir.join("options.ini")) {
        for l in m.lines() {
            let t = l.split(|c| c == ';' || c == '#').next().unwrap_or("").trim();
            let Some((k, v)) = t.split_once('=') else { continue };
            let v = v.trim().to_ascii_lowercase();
            match k.trim().to_ascii_lowercase().as_str() {
                "frame_rate" if ["30", "40", "60"].contains(&v.as_str()) => s.kare_hizi = v,
                "stream_budget" if v == "default" || (v.len() <= 7 && v.parse::<u32>().map_or(false, |n| n > 0)) => s.akis_butcesi = v,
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
    fs::write(yol, out)
}

/// Rampa'nın larp'a verdiği ortam değişkenleri (ekranda da gösterilir; testli).
pub fn larp_ortam(p: &Paket, a: &Ayar, s: &Secenekler) -> Vec<(String, String)> {
    let bin = p.dir.join("bin");
    let yol = |q: PathBuf| q.display().to_string();
    let mut v = vec![
        ("LARP_CACHE_DIR".to_string(), yol(p.dir.join("cache"))),
        ("LARP_DATA_DIR".into(), yol(p.dir.join("data"))),
        ("LARP_FRAME_RATE".into(), s.kare_hizi.clone()),
        ("LARP_DLSS_PATH".into(), yol(bin.join("dlss"))),
        ("LARP_FSR_PATH".into(), yol(bin.join("fsr"))),
        ("LARP_DS_TRIGGERS".into(), "1".into()),
        ("LARP_TRAINER".into(), "1".into()),
        // oyunda hangi tuş simgeleri görünsün: klavye kullanan için klavye tuşları
        ("LARP_PROMPTS".into(), if a.kol { "auto".to_string() } else { a.istem.clone() }),
    ];
    if !a.kol && a.fare_1e1 {
        v.push(("LARP_MOUSE_CAMERA".into(), "direct".into()));
    }
    v
}

pub fn larp_argumanlar(p: &Paket, a: &Ayar, s: &Secenekler) -> Option<Vec<String>> {
    let oyun = p.oyun_dir()?.join("game_scarlett_master.exe");
    let mut v = vec!["run".to_string(), oyun.display().to_string(), "--execute".into()];
    if !a.series_x {
        v.extend(["--console".into(), "series-s".into()]);
    }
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

pub fn larp(p: &Paket, a: &Ayar) -> Result<Oyun, String> {
    let s = secenekler(&p.dir);
    let Some(args) = larp_argumanlar(p, a, &s) else {
        return Err(t!("Oyun klasörü seçilmemiş.", "The game folder isn't set."));
    };
    if !p.oyun_var() {
        return Err(t!("Oyun klasöründe game_scarlett_master.exe yok.", "There's no game_scarlett_master.exe in the game folder."));
    }
    let logs = p.dir.join("logs");
    for d in [p.dir.join("cache"), p.dir.join("data"), logs.clone()] {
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
    c.envs(larp_ortam(p, a, &s));
    #[cfg(windows)]
    c.creation_flags(crate::larp::CREATE_NO_WINDOW);
    let cocuk = c.spawn().map_err(|e| t!("larp.exe açılamadı: {e}", "Could not start larp.exe: {e}"))?;
    Ok(Oyun { cocuk, log_dir: Some(logs) })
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

/// Başka bir port: seçilen exe kendi klasöründe, verilen argümanlarla.
pub fn ozel(exe: &Path, arg: &str) -> Result<Oyun, String> {
    if !exe.is_file() {
        return Err(t!("Seçilen port bulunamadı: {}", "The chosen port wasn't found: {}", exe.display()));
    }
    let mut c = Command::new(exe);
    c.args(arg_bol(arg));
    if let Some(d) = exe.parent() {
        c.current_dir(d);
    }
    let cocuk = c.spawn().map_err(|e| t!("Port açılamadı: {e}", "Could not start the port: {e}"))?;
    Ok(Oyun { cocuk, log_dir: None })
}

/// Oyun bitince ne oldu: kod 0 temiz; değilse log'un son satırlarından sade bir açıklama.
pub fn cikis_aciklama(kod: Option<i32>, log_dir: Option<&Path>) -> Option<String> {
    if kod == Some(0) {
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
    let neden = if son.contains("out of memory") || son.contains("e_outofmemory") || son.contains("memory allocation") {
        t!("Bellek yetmedi. Arka plandaki programları kapat, Grafik'ten daha düşük bir hazır ayar seç.",
           "Ran out of memory. Close background apps and pick a lower preset in Graphics.")
    } else if son.contains("device_removed") || son.contains("device removed") || son.contains("device_hung") {
        t!("Ekran kartı sürücüsü yanıt vermedi. NVIDIA/AMD sürücünü güncelle; olmazsa daha düşük bir hazır ayar dene.",
           "The graphics driver stopped responding. Update your NVIDIA/AMD driver; if it repeats, try a lower preset.")
    } else if son.contains("no game at") || son.contains("game_scarlett_master.exe") && son.contains("not found") {
        t!("Oyun dosyası bulunamadı. Oyna'ya bas, oyun klasörünü yeniden göster.",
           "The game file wasn't found. Press Play and point to the game folder again.")
    } else if son.contains("panicked") {
        t!("larp bir hatayla kapandı. Rapor sayfasından 'Hata paketi hazırla'ya basıp larp'ın GitHub'ına gönderebilirsin.",
           "larp closed with an error. Use 'Make a bug report' on the Report page and send it to larp's GitHub.")
    } else {
        t!("Oyun beklenmedik şekilde kapandı (kod {}). Tekrar dene; sürerse Rapor sayfasından hata paketi hazırla.",
           "The game closed unexpectedly (code {}). Try again; if it repeats, make a bug report on the Report page.",
           kod.map(|k| k.to_string()).unwrap_or_else(|| "?".into()))
    };
    Some(neden)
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

/// Kart belleği sınırı → larp'ın akış bütçesi (MB). Bütçe, oyunun akan doku ve modeller için ayırdığı
/// bellek; kartın geri kalanını görüntü tamponları, gölgeler ve ışın izleme kullanır (~2,5 GB). Oyunun kendi
/// bütçesi Series X'te 6236, Series S'te 3977 MB: üstündeki bir sayı hiçbir şeyi değiştirmez.
pub const VRAM_SINIR: [(u32, &str); 7] =
    [(0, "default"), (4, "1500"), (6, "2500"), (8, "3500"), (10, "4500"), (12, "5500"), (16, "7000")];

/// Akış bütçesinin ekrandaki adı: "Sınırsız", "8 GB", elle yazılmışsa "2000 MB".
pub fn vram_adi(butce: &str) -> String {
    match VRAM_SINIR.iter().find(|(_, b)| *b == butce) {
        Some((0, _)) => t!("Sınırsız", "No limit"),
        Some((g, _)) => format!("{g} GB"),
        None => format!("{butce} MB"),
    }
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
    fn vram_sinir_adlari() {
        assert_eq!(vram_adi("default"), "Sınırsız");
        assert_eq!(vram_adi("3500"), "8 GB");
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
        assert_eq!(bul("LARP_FRAME_RATE"), Some("60"));
        // kol seçilince fare kamerası verilmez, tuş simgeleri kola göre
        let mut k = Ayar::default();
        k.kol = true;
        let o = larp_ortam(&p, &k, &s);
        assert!(o.iter().all(|(a, _)| a != "LARP_MOUSE_CAMERA"));
        assert_eq!(o.iter().find(|(a, _)| a == "LARP_PROMPTS").unwrap().1, "auto");
        let _ = fs::remove_dir_all(d);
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
        assert!(!v.contains(&"--console".to_string()) && !v.contains(&"-skipToIIS".to_string()));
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
}
