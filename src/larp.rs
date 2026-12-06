//! larp paketiyle ilgili her şey: klasör, sürüm, oyun klasörü, başlatma, settings.ini ön ayarları.
//! Rampa oyun ya da larp dosyası taşımaz; kullanıcının indirdiği resmi larp paketini kullanır.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Dosya bir Windows programı mı (MZ başlığı). Bozuk ya da yarım inmiş larp.exe'yi çalıştırmak
/// Windows'un "16 bit uygulama" hata penceresini açtırıyordu.
fn pe_mi(yol: &Path) -> bool {
    use std::io::Read;
    let mut b = [0u8; 2];
    fs::File::open(yol).and_then(|mut f| f.read_exact(&mut b)).is_ok() && &b == b"MZ"
}

pub struct Paket {
    pub dir: PathBuf,
}

impl Paket {
    /// Klasör larp paketi mi: bin\larp.exe ve bin\launch.ps1 olmalı.
    pub fn ac(dir: &Path) -> Option<Paket> {
        let bin = dir.join("bin");
        (pe_mi(&bin.join("larp.exe")) && bin.join("launch.ps1").is_file()).then(|| Paket { dir: dir.to_path_buf() })
    }

    /// BUILD.txt ilk satırı: "larp v1.1.6 [Windows NVIDIA / Stable] - main c048b3a - ..." -> "v1.1.6"
    pub fn surum(&self) -> String {
        fs::read_to_string(self.dir.join("BUILD.txt"))
            .ok()
            .and_then(|s| s.split_whitespace().nth(1).map(str::to_string))
            .unwrap_or_else(|| "?".into())
    }

    pub fn oyun_dir(&self) -> Option<PathBuf> {
        let s = fs::read_to_string(self.dir.join("game-dir.txt")).ok()?;
        // configure.ps1 (PowerShell 5.1 Set-Content -Encoding utf8) dosyanın başına BOM koyar
        let s = s.trim_start_matches('\u{feff}').lines().next()?.trim();
        (!s.is_empty()).then(|| PathBuf::from(s))
    }

    /// configure.cmd'nin yaptığını yapar: oyun klasörünü game-dir.txt'ye yazar (BOM'suz; launch.ps1 ikisini de okur).
    pub fn oyun_yaz(&self, oyun: &Path) -> std::io::Result<()> {
        fs::write(self.dir.join("game-dir.txt"), format!("{}\r\n", oyun.display()))
    }

    pub fn oyun_var(&self) -> bool {
        self.oyun_dir().map_or(false, |d| d.join("game_scarlett_master.exe").is_file())
    }

    pub fn ayar_dosyasi(&self) -> PathBuf {
        self.dir.join("data").join("7952987A").join("settings.ini")
    }

    pub fn larp_exe(&self) -> PathBuf {
        self.dir.join("bin").join("larp.exe")
    }

    /// Paketin kendi series-s.cmd / series-x.cmd betiğini yeni konsol penceresinde açar.
    /// Rampa kapanınca oyun kapanmasın diye `start` ile bağımsız başlatılır.
    pub fn baslat(&self, series_x: bool) -> std::io::Result<()> {
        let cmd = if series_x { "series-x.cmd" } else { "series-s.cmd" };
        let mut c = Command::new("cmd");
        // `start`'ın ilk tırnaklı argümanı pencere başlığıdır; tırnaklar olduğu gibi gitsin diye raw_arg.
        #[cfg(windows)]
        c.raw_arg(format!("/c start \"larp\" {cmd}"));
        #[cfg(not(windows))]
        c.args(["-c", cmd]);
        c.current_dir(&self.dir);
        #[cfg(windows)]
        c.creation_flags(CREATE_NO_WINDOW);
        c.spawn().map(|_| ())
    }

    /// NVIDIA shader heap: `larp.exe nv-profile` -> `profile "larp", shader heap 1024 MiB (0x40000000)`
    pub fn shader_heap(&self) -> Option<String> {
        let mut c = Command::new(self.larp_exe());
        c.arg("nv-profile");
        #[cfg(windows)]
        c.creation_flags(CREATE_NO_WINDOW);
        let o = c.output().ok()?;
        if !o.status.success() {
            return None;
        }
        let s = String::from_utf8_lossy(&o.stdout);
        let i = s.find("shader heap ")? + "shader heap ".len();
        let mb: u32 = s[i..].split_whitespace().next()?.parse().ok()?;
        Some(if mb % 1024 == 0 { format!("{} GB", mb / 1024) } else { format!("{mb} MB") })
    }
}

/// Hazır ayarlar: settings.ini [picture] anahtarları. Değerler larp'ın dosyadaki "Values:" listesinden.
pub const ONAYAR: [(&str, &[(&str, &str)]); 3] = [
    ("Performans", &[("upscaler", "dlss"), ("upscaler_mode", "performance"), ("frame_generation", "2x"),
                     ("frame_generator", "fsr"), ("texture_detail", "2 levels down")]),
    ("Dengeli", &[("upscaler", "dlss"), ("upscaler_mode", "balanced"), ("frame_generation", "2x"),
                  ("frame_generator", "fsr"), ("texture_detail", "1 level down")]),
    ("Kalite", &[("upscaler", "dlss"), ("upscaler_mode", "quality"), ("frame_generation", "off"),
                 ("frame_generator", "default"), ("texture_detail", "full")]),
];

fn ini_oku(metin: &str, anahtar: &str) -> Option<String> {
    metin.lines().find_map(|l| {
        let (k, v) = l.split_once('=')?;
        (!l.trim_start().starts_with(';') && k.trim() == anahtar).then(|| v.trim().to_string())
    })
}

/// settings.ini hangi ön ayara uyuyor (hiçbiri değilse None = "Özel").
pub fn onayar_bul(dosya: &Path) -> Option<usize> {
    let m = fs::read_to_string(dosya).ok()?;
    ONAYAR.iter().position(|(_, kv)| kv.iter().all(|(k, v)| ini_oku(&m, k).as_deref() == Some(*v)))
}

/// Yalnız `anahtar = değer` satırlarını değiştirir; yorumlar ve sıra korunur. Önce .rampa-yedek alınır.
pub fn onayar_yaz(dosya: &Path, i: usize) -> std::io::Result<()> {
    let m = fs::read_to_string(dosya)?;
    let yedek = dosya.with_extension("ini.rampa-yedek");
    if !yedek.exists() {
        fs::write(&yedek, &m)?;
    }
    let kv = ONAYAR[i].1;
    let mut out = String::with_capacity(m.len());
    for l in m.split_inclusive('\n') {
        let govde = l.trim_end_matches(['\r', '\n']);
        let son = &l[govde.len()..];
        let yeni = govde.split_once('=').and_then(|(k, _)| {
            if govde.trim_start().starts_with(';') {
                return None;
            }
            kv.iter().find(|(a, _)| *a == k.trim()).map(|(a, v)| format!("{a} = {v}"))
        });
        out.push_str(yeni.as_deref().unwrap_or(govde));
        out.push_str(son);
    }
    fs::write(dosya, out)
}

/// Gezinmeye değmeyen klasörler (oyun ya da larp bunların içinde olmaz, taraması uzun sürer).
fn atla(ad: &str) -> bool {
    let a = ad.to_ascii_lowercase();
    a.starts_with('.')
        || a.starts_with('$')
        || ["windows", "node_modules", "programdata", "appdata", "system volume information", "winsxs", "cache", "logs"]
            .contains(&a.as_str())
}

/// Katman katman (genişlik öncelikli) arar; ilk uyan klasörü döndürür. En çok `derinlik` alt seviye,
/// en çok 4000 klasör: yanlışlıkla C:\ seçilse de kısa sürede biter.
fn ara(kok: &Path, derinlik: usize, uyar: impl Fn(&Path) -> bool) -> Option<PathBuf> {
    let mut katman = vec![kok.to_path_buf()];
    let mut sayac = 0usize;
    for _ in 0..=derinlik {
        let mut sonraki = Vec::new();
        for d in &katman {
            if uyar(d) {
                return Some(d.clone());
            }
            sayac += 1;
            if sayac > 4000 {
                return None;
            }
            let Ok(rd) = fs::read_dir(d) else { continue };
            for e in rd.flatten() {
                if e.file_type().map(|t| t.is_dir()).unwrap_or(false) && !atla(&e.file_name().to_string_lossy()) {
                    sonraki.push(e.path());
                }
            }
        }
        katman = sonraki;
    }
    None
}

/// Seçilen klasörde ya da altında larp paketi (bin\larp.exe + bin\launch.ps1).
pub fn larp_ara(kok: &Path) -> Option<PathBuf> {
    ara(kok, 3, |d| Paket::ac(d).is_some())
}

/// Seçilen klasörde ya da altında oyun (game_scarlett_master.exe).
pub fn oyun_ara(kok: &Path) -> Option<PathBuf> {
    ara(kok, 4, |d| d.join("game_scarlett_master.exe").is_file())
}

#[cfg(test)]
mod test {
    use super::*;

    fn gecici(ad: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rampa-test-{ad}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn larp_ust_klasorden_bulunur() {
        let k = gecici("larp");
        let paket = k.join("indirilen").join("Larp");
        fs::create_dir_all(paket.join("bin")).unwrap();
        fs::write(paket.join("bin").join("larp.exe"), b"MZ").unwrap();
        fs::write(paket.join("bin").join("launch.ps1"), b"").unwrap();
        assert_eq!(larp_ara(&k), Some(paket.clone()));
        assert_eq!(larp_ara(&paket), Some(paket.clone()));
        assert_eq!(larp_ara(&paket.join("bin")), None);
        let _ = fs::remove_dir_all(&k);
    }

    #[test]
    fn oyun_bulunur_ve_bomlu_dosya_okunur() {
        let k = gecici("oyun");
        let oyun = k.join("a").join("b").join("oyun");
        fs::create_dir_all(&oyun).unwrap();
        fs::write(oyun.join("game_scarlett_master.exe"), b"").unwrap();
        assert_eq!(oyun_ara(&k), Some(oyun.clone()));
        // configure.ps1'in yazdığı gibi BOM'lu game-dir.txt
        let p = Paket { dir: k.clone() };
        fs::write(k.join("game-dir.txt"), format!("\u{feff}{}\r\n", oyun.display())).unwrap();
        assert_eq!(p.oyun_dir(), Some(oyun.clone()));
        assert!(p.oyun_var());
        // bizim yazdığımız da okunur
        p.oyun_yaz(&oyun).unwrap();
        assert_eq!(p.oyun_dir(), Some(oyun));
        let _ = fs::remove_dir_all(&k);
    }

    #[test]
    fn onayar_yalniz_degerleri_degistirir() {
        let k = gecici("ini");
        let f = k.join("settings.ini");
        fs::write(&f, "; yorum\r\n[picture]\r\n; upscaler_mode = x\r\nupscaler_mode = default\r\nreflex = on\r\n").unwrap();
        onayar_yaz(&f, 1).unwrap();
        let m = fs::read_to_string(&f).unwrap();
        assert!(m.contains("; upscaler_mode = x\r\n"), "yorum korunmalı");
        assert!(m.contains("upscaler_mode = balanced\r\n"));
        assert!(m.contains("reflex = on\r\n"), "ilgisiz anahtar korunmalı");
        assert_eq!(onayar_bul(&f), None, "eksik anahtarlar varken ön ayar sayılmaz");
        assert!(f.with_extension("ini.rampa-yedek").exists());
        let _ = fs::remove_dir_all(&k);
    }
}
