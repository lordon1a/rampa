//! larp paketiyle ilgili her şey: klasör, sürüm, oyun klasörü, başlatma, settings.ini ön ayarları.
//! Rampa oyun ya da larp dosyası taşımaz; kullanıcının indirdiği resmi larp paketini kullanır.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub struct Paket {
    pub dir: PathBuf,
}

impl Paket {
    /// Klasör larp paketi mi: bin\larp.exe ve bin\launch.ps1 olmalı.
    pub fn ac(dir: &Path) -> Option<Paket> {
        let bin = dir.join("bin");
        (bin.join("larp.exe").is_file() && bin.join("launch.ps1").is_file()).then(|| Paket { dir: dir.to_path_buf() })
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
        let s = s.lines().next()?.trim();
        (!s.is_empty()).then(|| PathBuf::from(s))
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

pub fn onayar_ozet(i: usize) -> &'static str {
    match i {
        0 => "DLSS Performans · FSR 2x · doku −2",
        1 => "DLSS Dengeli · FSR 2x · doku −1",
        _ => "DLSS Kalite · kare üretimi kapalı · doku tam",
    }
}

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
