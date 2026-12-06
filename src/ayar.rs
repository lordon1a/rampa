//! Rampa'nın kendi ayarı: %APPDATA%\Rampa\rampa.ini  (larp = <klasör>, konsol = s|x, dil = tr|en)

use std::fs;
use std::path::PathBuf;

#[derive(Default, Clone)]
pub struct Ayar {
    pub larp: Option<PathBuf>,
    pub series_x: bool,
    /// None: henüz seçilmedi, sistem diline göre
    pub ingilizce: Option<bool>,
}

fn yol() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("Rampa").join("rampa.ini"))
}

impl Ayar {
    pub fn oku() -> Ayar {
        let mut a = Ayar::default();
        if let Some(m) = yol().and_then(|y| fs::read_to_string(y).ok()) {
            for l in m.lines() {
                if let Some((k, v)) = l.split_once('=') {
                    match k.trim() {
                        "larp" if !v.trim().is_empty() => a.larp = Some(PathBuf::from(v.trim())),
                        "konsol" => a.series_x = v.trim() == "x",
                        "dil" => a.ingilizce = Some(v.trim() == "en"),
                        _ => {}
                    }
                }
            }
        }
        a
    }

    pub fn yaz(&self) {
        let Some(y) = yol() else { return };
        if let Some(d) = y.parent() {
            let _ = fs::create_dir_all(d);
        }
        let larp = self.larp.as_ref().map(|p| p.display().to_string()).unwrap_or_default();
        let mut m = format!("larp = {larp}\nkonsol = {}\n", if self.series_x { "x" } else { "s" });
        if let Some(en) = self.ingilizce {
            m += if en { "dil = en\n" } else { "dil = tr\n" };
        }
        let _ = fs::write(y, m);
    }
}
