//! Rampa'nın kendi ayarı: %APPDATA%\Rampa\rampa.ini  (larp = <klasör>, konsol = s|x)

use std::fs;
use std::path::PathBuf;

#[derive(Default, Clone)]
pub struct Ayar {
    pub larp: Option<PathBuf>,
    pub series_x: bool,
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
        let _ = fs::write(y, format!("larp = {larp}\nkonsol = {}\n", if self.series_x { "x" } else { "s" }));
    }
}
