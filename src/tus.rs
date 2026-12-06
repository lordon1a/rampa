//! Klavye ve fare: larp'ın controls.ini dosyası (paket klasöründe, options.ini'nin yanında).
//! Anahtarlar ve varsayılan tuşlar larp'ın kendi controls.example.ini'sinden (v1.1.6). larp oyun içinde
//! F10 → Controls'tan da bu dosyaya yazar; Rampa oyun açıkken yazmaz.
//!
//! Rampa varsayılanı (Yiğit'in oynadığı düzen): fare hassasiyeti 3, 1:1 fare kamerası, oyunda klavye tuş
//! simgeleri. Son ikisi ortam değişkeni (baslat.rs); hassasiyet ve tuşlar bu dosyada.

use std::fs;
use std::path::Path;

/// (anahtar, larp'ın varsayılan tuşu, Türkçe ad, İngilizce ad)
pub const TUSLAR: &[(&str, &str, &str, &str)] = &[
    ("move_up", "W", "İleri", "Forward"),
    ("move_down", "S", "Geri", "Back"),
    ("move_left", "A", "Sola", "Left"),
    ("move_right", "D", "Sağa", "Right"),
    ("sprint", "SHIFT", "Koş", "Sprint"),
    ("jump", "SPACE", "Zıpla", "Jump"),
    ("crouch", "CTRL", "Eğil", "Crouch"),
    ("cover", "Q", "Siper al", "Take cover"),
    ("interact", "E", "Etkileşim", "Interact"),
    ("enter_vehicle", "F", "Araca bin / in", "Enter / exit vehicle"),
    ("reload", "R", "Şarjör değiştir", "Reload"),
    ("weapon_wheel", "TAB", "Silah çarkı", "Weapon wheel"),
    ("look_behind", "C", "Arkaya bak", "Look behind"),
    ("view", "V", "Kamera görünümü", "Camera view"),
    ("map", "M", "Harita", "Map"),
    ("pause", "P", "Duraklat", "Pause"),
    ("menu", "ESC", "Menü", "Menu"),
    ("confirm", "ENTER", "Onayla", "Confirm"),
    ("cancel", "BACKSPACE", "Vazgeç", "Cancel"),
    ("aim_key", "Z", "Nişan al (tuşla)", "Aim (key)"),
    ("shoot_key", "X", "Ateş et (tuşla)", "Shoot (key)"),
    ("dpad_up", "UP", "Yön yukarı", "D-pad up"),
    ("dpad_down", "DOWN", "Yön aşağı", "D-pad down"),
    ("dpad_left", "LEFT", "Yön sol", "D-pad left"),
    ("dpad_right", "RIGHT", "Yön sağ", "D-pad right"),
];

pub const VARSAYILAN_HASSASIYET: f32 = 3.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Duzen {
    pub hassasiyet: f32,
    pub y_ters: bool,
    pub tekerlek_ters: bool,
    pub arac_ortala: bool,
    /// TUSLAR sırasıyla
    pub tuslar: Vec<String>,
}

impl Default for Duzen {
    fn default() -> Self {
        Duzen {
            hassasiyet: VARSAYILAN_HASSASIYET,
            y_ters: false,
            tekerlek_ters: false,
            arac_ortala: true,
            tuslar: TUSLAR.iter().map(|t| t.1.to_string()).collect(),
        }
    }
}

pub fn oku(paket_dir: &Path) -> Duzen {
    let mut d = Duzen::default();
    let Ok(m) = fs::read_to_string(paket_dir.join("controls.ini")) else { return d };
    for l in m.lines() {
        let t = l.split(['#', ';']).next().unwrap_or("").trim();
        let Some((k, v)) = t.split_once('=') else { continue };
        let (k, v) = (k.trim(), v.trim());
        match k {
            "sensitivity" => d.hassasiyet = v.replace(',', ".").parse().unwrap_or(d.hassasiyet),
            "invert_y" => d.y_ters = v == "1",
            "wheel_invert" => d.tekerlek_ters = v == "1",
            "vehicle_auto_center" => d.arac_ortala = v != "0",
            _ => {
                if let Some(i) = TUSLAR.iter().position(|t| t.0 == k) {
                    d.tuslar[i] = v.to_ascii_uppercase();
                }
            }
        }
    }
    d
}

/// Rampa'nın yönettiği anahtarları dosyada yerinde günceller (yoksa sona ekler); larp'ın F10'dan yazdığı
/// diğer her şey (1.1.12'den beri profile, walk, horn, radio_wheel, headlights, nişan hassasiyeti…) kalır.
/// İlk yazışta önce controls.ini.rampa-yedek.
pub fn yaz(paket_dir: &Path, d: &Duzen) -> std::io::Result<()> {
    let yol = paket_dir.join("controls.ini");
    let eski = fs::read(&yol).ok();
    if let Some(eski) = &eski {
        let yedek = paket_dir.join("controls.ini.rampa-yedek");
        if !yedek.exists() {
            fs::write(yedek, eski)?;
        }
    }
    let mut ayar: Vec<(&str, String)> = vec![
        ("sensitivity", format!("{:.2}", d.hassasiyet)),
        ("invert_y", (d.y_ters as u8).to_string()),
        ("wheel_invert", (d.tekerlek_ters as u8).to_string()),
        ("vehicle_auto_center", (d.arac_ortala as u8).to_string()),
    ];
    for (i, t) in TUSLAR.iter().enumerate() {
        ayar.push((t.0, d.tuslar.get(i).cloned().unwrap_or_else(|| t.1.to_string())));
    }
    // larp 1.1.12 UTF-8 olmayan dosyayı da okur: bozmadan, kayıplı çevirerek oku
    let metin = match &eski {
        Some(b) => String::from_utf8_lossy(b).into_owned(),
        None => "# Mouse & Keyboard controls for larp (editable live via F10 -> Controls)".to_string(),
    };
    let mut satir: Vec<Option<String>> = metin.lines().map(|s| Some(s.to_string())).collect();
    let mut yazildi = vec![false; ayar.len()];
    for s in satir.iter_mut() {
        let Some(l) = s.as_deref() else { continue };
        let t = l.split(['#', ';']).next().unwrap_or("").trim();
        let Some((k, _)) = t.split_once('=') else { continue };
        let Some(i) = ayar.iter().position(|a| a.0.eq_ignore_ascii_case(k.trim())) else { continue };
        // aynı anahtar ikinci kez: tek satır kalsın
        *s = (!yazildi[i]).then(|| format!("{} = {}", ayar[i].0, ayar[i].1));
        yazildi[i] = true;
    }
    let mut m: Vec<String> = satir.into_iter().flatten().collect();
    m.extend(ayar.iter().zip(&yazildi).filter(|(_, y)| !**y).map(|(a, _)| format!("{} = {}", a.0, a.1)));
    let mut out = m.join("\r\n");
    out.push_str("\r\n");
    fs::write(yol, out)
}

/// Slint'in tuş olayındaki metni larp'ın tuş adına çevirir. Desteklenmeyen tuş: None.
/// Türkçe klavyede "ı" I tuşudur; diğer Türkçe harfler (ğ ü ş ö ç i) larp'ın tuş listesinde yok.
pub fn tus_adi(metin: &str) -> Option<String> {
    let mut c = metin.chars();
    let ch = c.next()?;
    if c.next().is_some() {
        return None;
    }
    Some(match ch {
        'a'..='z' | 'A'..='Z' | '0'..='9' => ch.to_ascii_uppercase().to_string(),
        'ı' => "I".into(),
        ' ' => "SPACE".into(),
        '\n' | '\r' => "ENTER".into(),
        '\t' => "TAB".into(),
        '\u{8}' => "BACKSPACE".into(),
        '\u{1b}' => "ESC".into(),
        '\u{10}' => "SHIFT".into(),
        '\u{11}' => "CTRL".into(),
        '\u{12}' => "LALT".into(),
        '\u{14}' => "CAPSLOCK".into(),
        '\u{F700}' => "UP".into(),
        '\u{F701}' => "DOWN".into(),
        '\u{F702}' => "LEFT".into(),
        '\u{F703}' => "RIGHT".into(),
        '\u{F729}' => "HOME".into(),
        '\u{F72C}' => "PGUP".into(),
        '\u{F72D}' => "PGDN".into(),
        _ => return None,
    })
}

/// Ekranda gösterilen tuş adı.
pub fn gorunen(ad: &str) -> String {
    let en = crate::dil::en();
    match ad {
        "SPACE" => if en { "Space" } else { "Boşluk" }.into(),
        "SHIFT" => "Shift".into(),
        "CTRL" => "Ctrl".into(),
        "LALT" => "Alt".into(),
        "ENTER" => "Enter".into(),
        "TAB" => "Tab".into(),
        "ESC" => "Esc".into(),
        "BACKSPACE" => if en { "Backspace" } else { "Geri sil" }.into(),
        "CAPSLOCK" => "Caps Lock".into(),
        "UP" => "↑".into(),
        "DOWN" => "↓".into(),
        "LEFT" => "←".into(),
        "RIGHT" => "→".into(),
        "PGUP" => "Page Up".into(),
        "PGDN" => "Page Down".into(),
        "" => "—".into(),
        x => x.into(),
    }
}

/// Aynı tuşa bağlı iki eylem (ilk çakışan çift).
pub fn cakisma(d: &Duzen) -> Option<(usize, usize)> {
    for i in 0..d.tuslar.len() {
        for j in i + 1..d.tuslar.len() {
            if !d.tuslar[i].is_empty() && d.tuslar[i] == d.tuslar[j] {
                return Some((i, j));
            }
        }
    }
    None
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn yaz_oku_ve_f10_dosyasi() {
        let d = std::env::temp_dir().join(format!("rampa-tus-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        // larp F10'un yazdığı kısa dosya: yalnız hassasiyet; tuşlar larp varsayılanı
        fs::write(d.join("controls.ini"), "# Mouse & Keyboard controls for larp (editable live via F10 -> Controls)\nsensitivity = 3.00\n").unwrap();
        let o = oku(&d);
        assert_eq!(o, Duzen::default(), "bizim varsayılan = F10'daki 3.00 + larp tuşları");
        let mut y = o.clone();
        y.hassasiyet = 1.25;
        y.y_ters = true;
        y.tuslar[0] = "I".into();
        yaz(&d, &y).unwrap();
        assert_eq!(oku(&d), y);
        assert!(d.join("controls.ini.rampa-yedek").exists());
        let m = fs::read_to_string(d.join("controls.ini")).unwrap();
        assert!(m.contains("sensitivity = 1.25\r\n") && m.contains("move_up = I\r\n") && m.contains("aim_key = Z\r\n"));
        // larp 1.1.12 F10'un yazdığı yeni anahtarlar korunur, Rampa'nınkiler yerinde güncellenir
        fs::write(d.join("controls.ini"), "# F10\r\nprofile = classic\r\nsensitivity = 2.00\r\nhorn = G\r\nwalk = Alt\r\nads_sensitivity = 0.50\r\nmove_up = W\r\nmove_up = W\r\n").unwrap();
        let mut y = oku(&d);
        y.tuslar[0] = "I".into();
        yaz(&d, &y).unwrap();
        let m = fs::read_to_string(d.join("controls.ini")).unwrap();
        for s in ["# F10\r\n", "profile = classic\r\n", "horn = G\r\n", "walk = Alt\r\n", "ads_sensitivity = 0.50\r\n", "sensitivity = 2.00\r\n"] {
            assert!(m.contains(s), "{s:?} yok:\n{m}");
        }
        assert_eq!(m.matches("move_up").count(), 1);
        assert!(m.contains("move_up = I\r\n") && m.contains("dpad_right = RIGHT\r\n"));
        assert!(m.find("profile").unwrap() < m.find("move_up").unwrap(), "yerinde güncellenir");
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn tus_adlari_ve_cakisma() {
        assert_eq!(tus_adi("w").as_deref(), Some("W"));
        assert_eq!(tus_adi("ı").as_deref(), Some("I"));
        assert_eq!(tus_adi("\u{10}").as_deref(), Some("SHIFT"));
        assert_eq!(tus_adi("\u{F700}").as_deref(), Some("UP"));
        assert_eq!(tus_adi("ş"), None);
        assert_eq!(tus_adi("ab"), None);
        let mut d = Duzen::default();
        assert_eq!(cakisma(&d), None, "larp varsayılanında çakışma yok");
        d.tuslar[1] = "W".into();
        assert_eq!(cakisma(&d), Some((0, 1)));
    }
}
