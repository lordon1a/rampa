//! TrueKeys (`FiveNine/truekeys`) tuş atamaları: oyun klasöründeki `truekeys.ini`. TrueKeys açıkken larp'ın kendi
//! klavye düzeni devre dışıdır (`host_pad = ignore`), tuşları bu dosya belirler. Dosya 500 satır ve oyunun iç eylem
//! adlarıyla dolu; oyuncular "uçakta nasıl yükseliyoruz" diye soruyordu (10.12 Discord). Rampa sık kullanılan
//! satırları anlaşılır adlarla gösterir, bir satırın yalnız tuşunu (soldaki adı) değiştirir; eylemlere, yorumlara ve
//! başka satırlara dokunmaz.
//!
//! - Bölüm satırları (`[foot]`, `[vehicle]`, `[plane : vehicle]`…) oyun açıkken de 1 sn içinde geçer.
//! - `[native]` satırları (oyunun kendi okuduğu tuşlar) yalnız oyun kapalıyken değiştirilir (README "Using it").
//! - Tuş adları TrueKeys'in kendi adlarıdır (`assets/keycaps`: `Num8`, `LShift`, `Mouse4`, `Comma`…).

use std::fs;
use std::path::{Path, PathBuf};

pub const DOSYA: &str = "truekeys.ini";
const YEDEK: &str = "truekeys.ini.rampa-yedek";

/// Menüde gösterilen bir satır: hangi bölüm(ler)de, hangi eylemi taşıyan satır.
pub struct Bag {
    /// 0 yürürken, 1 araçta, 2 uçak & helikopter
    pub sekme: i32,
    /// bölüm adları (`[` ile `:`/`]` arası); birden çoksa hepsine aynı tuş yazılır (uçak + helikopter)
    pub bolumler: &'static [&'static str],
    /// satırın sağ tarafında geçen, onu tanıtan sözcük (eylem, grup ya da `pad:`/`tap:` ifadesi)
    pub isaret: &'static str,
    pub tr: &'static str,
    pub en: &'static str,
    /// TrueKeys'in stok tuşu ("Varsayılana dön")
    pub varsayilan: &'static str,
}

impl Bag {
    pub fn native(&self) -> bool {
        self.bolumler == ["native"]
    }
}

const N: &[&str] = &["native"];
const AYAK: &[&str] = &["foot"];
const ARAC: &[&str] = &["vehicle"];
const HAVA: &[&str] = &["plane", "heli"];

pub const BAGLAR: &[Bag] = &[
    // ---- yürürken
    Bag { sekme: 0, bolumler: AYAK, isaret: "@LS_UP", tr: "İleri", en: "Forward", varsayilan: "W" },
    Bag { sekme: 0, bolumler: AYAK, isaret: "@LS_DOWN", tr: "Geri", en: "Back", varsayilan: "S" },
    Bag { sekme: 0, bolumler: AYAK, isaret: "@LS_LEFT", tr: "Sola", en: "Left", varsayilan: "A" },
    Bag { sekme: 0, bolumler: AYAK, isaret: "@LS_RIGHT", tr: "Sağa", en: "Right", varsayilan: "D" },
    Bag { sekme: 0, bolumler: N, isaret: "SPRINT", tr: "Koş", en: "Sprint", varsayilan: "LShift" },
    Bag { sekme: 0, bolumler: N, isaret: "JUMP", tr: "Zıpla", en: "Jump", varsayilan: "Space" },
    Bag { sekme: 0, bolumler: N, isaret: "DUCK", tr: "Eğil / dal", en: "Crouch / dive", varsayilan: "LCtrl" },
    Bag { sekme: 0, bolumler: N, isaret: "COVER", tr: "Siper al", en: "Take cover", varsayilan: "Q" },
    Bag { sekme: 0, bolumler: N, isaret: "CONTEXT", tr: "Etkileşim / al", en: "Interact / pick up", varsayilan: "E" },
    Bag { sekme: 0, bolumler: N, isaret: "ENTER", tr: "Araca bin", en: "Enter vehicle", varsayilan: "F" },
    Bag { sekme: 0, bolumler: N, isaret: "RELOAD", tr: "Şarjör / yakala", en: "Reload / grab", varsayilan: "R" },
    Bag { sekme: 0, bolumler: N, isaret: "QUICK_THROW", tr: "Hızlı fırlat", en: "Quick throw", varsayilan: "G" },
    Bag { sekme: 0, bolumler: AYAK, isaret: "tap:key:Tab", tr: "Silahı kılıfa koy", en: "Holster", varsayilan: "X" },
    Bag { sekme: 0, bolumler: N, isaret: "PHONE", tr: "Telefon", en: "Phone", varsayilan: "N" },
    Bag { sekme: 0, bolumler: N, isaret: "MAP", tr: "Harita", en: "Map", varsayilan: "M" },
    Bag { sekme: 0, bolumler: N, isaret: "SELECT_RADAR_MODE", tr: "Radar", en: "Radar", varsayilan: "Z" },
    Bag { sekme: 0, bolumler: N, isaret: "PING", tr: "İşaretle", en: "Ping", varsayilan: "B" },
    Bag { sekme: 0, bolumler: N, isaret: "LOOK_BEHIND", tr: "Arkaya bak", en: "Look behind", varsayilan: "C" },
    Bag { sekme: 0, bolumler: N, isaret: "NEXT_CAMERA", tr: "Kamera görünümü", en: "Camera view", varsayilan: "V" },
    // ---- araçta
    Bag { sekme: 1, bolumler: ARAC, isaret: "VEH_ACCELERATE", tr: "Gaz", en: "Accelerate", varsayilan: "W" },
    Bag { sekme: 1, bolumler: N, isaret: "VEH_BRAKE", tr: "Fren / geri (uçakta gaz azalt)", en: "Brake / reverse (plane: less throttle)", varsayilan: "S" },
    Bag { sekme: 1, bolumler: ARAC, isaret: "@STEER_LEFT", tr: "Direksiyon sol", en: "Steer left", varsayilan: "A" },
    Bag { sekme: 1, bolumler: ARAC, isaret: "@STEER_RIGHT", tr: "Direksiyon sağ", en: "Steer right", varsayilan: "D" },
    Bag { sekme: 1, bolumler: N, isaret: "VEH_HANDBRAKE", tr: "El freni", en: "Handbrake", varsayilan: "Space" },
    Bag { sekme: 1, bolumler: N, isaret: "VEH_EXIT", tr: "Araçtan in", en: "Exit vehicle", varsayilan: "F" },
    Bag { sekme: 1, bolumler: N, isaret: "VEH_HORN", tr: "Korna", en: "Horn", varsayilan: "G" },
    Bag { sekme: 1, bolumler: N, isaret: "VEH_HEADLIGHT_NEXT", tr: "Farlar", en: "Headlights", varsayilan: "H" },
    Bag { sekme: 1, bolumler: N, isaret: "VEH_CAR_BOOST", tr: "Boost", en: "Boost", varsayilan: "B" },
    Bag { sekme: 1, bolumler: N, isaret: "VEH_DUCK", tr: "Araçta eğil", en: "Duck in vehicle", varsayilan: "X" },
    Bag { sekme: 1, bolumler: ARAC, isaret: "toggle:layer:radio", tr: "Araç / radyo menüsü", en: "Vehicle / radio menu", varsayilan: "Q" },
    Bag { sekme: 1, bolumler: ARAC, isaret: "pad:LS_UP", tr: "Motor: öne eğil", en: "Motorbike: lean forward", varsayilan: "Num8" },
    Bag { sekme: 1, bolumler: ARAC, isaret: "pad:LS_DOWN", tr: "Motor: arkaya eğil", en: "Motorbike: lean back", varsayilan: "Num5" },
    // ---- uçak & helikopter
    Bag { sekme: 2, bolumler: N, isaret: "VEH_FLY_THROTTLE_UP", tr: "Gaz (tekne de)", en: "Throttle (boat too)", varsayilan: "W" },
    Bag { sekme: 2, bolumler: HAVA, isaret: "@PITCH_UP", tr: "Burun yukarı: yüksel", en: "Nose up: climb", varsayilan: "Num5" },
    Bag { sekme: 2, bolumler: HAVA, isaret: "@PITCH_DOWN", tr: "Burun aşağı: alçal", en: "Nose down: descend", varsayilan: "Num8" },
    Bag { sekme: 2, bolumler: HAVA, isaret: "@ROLL_LEFT", tr: "Sola yatış", en: "Roll left", varsayilan: "Num4" },
    Bag { sekme: 2, bolumler: HAVA, isaret: "@ROLL_RIGHT", tr: "Sağa yatış", en: "Roll right", varsayilan: "Num6" },
    Bag { sekme: 2, bolumler: N, isaret: "VEH_FLY_YAW_LEFT", tr: "Dümen sol", en: "Rudder left", varsayilan: "A" },
    Bag { sekme: 2, bolumler: N, isaret: "VEH_FLY_YAW_RIGHT", tr: "Dümen sağ", en: "Rudder right", varsayilan: "D" },
    Bag { sekme: 2, bolumler: N, isaret: "VEH_FLY_VERTICAL_FLIGHT_MODE", tr: "Dikey uçuş modu", en: "Vertical flight mode", varsayilan: "E" },
];

pub fn yol(oyun_dir: &Path) -> PathBuf {
    oyun_dir.join(DOSYA)
}

/// Bölümün satır aralığı (başlık hariç): `[ad]` ya da `[ad : üst]`.
fn bolum_aralik(satirlar: &[&str], ad: &str) -> Option<(usize, usize)> {
    let bas = satirlar.iter().position(|s| {
        let t = s.trim();
        t.starts_with('[')
            && t[1..].trim_start().split([' ', ':', ']']).next().is_some_and(|a| a.eq_ignore_ascii_case(ad))
    })?;
    let son = (bas + 1..satirlar.len()).find(|&i| satirlar[i].trim_start().starts_with('[')).unwrap_or(satirlar.len());
    Some((bas + 1, son))
}

/// Satırın (tuş, sağ taraf) kısmı; yorum ve boş satırda `None`.
fn ayir(satir: &str) -> Option<(&str, &str)> {
    let t = satir.trim_start();
    if t.starts_with('#') || t.starts_with(';') {
        return None;
    }
    let kod = satir.split('#').next().unwrap_or("");
    let (k, v) = kod.split_once('=')?;
    let k = k.trim();
    (!k.is_empty()).then_some((k, v))
}

fn isaretli(sag: &str, isaret: &str) -> bool {
    sag.split_whitespace().any(|t| t == isaret || t.strip_prefix(isaret).is_some_and(|r| r.starts_with('*')))
}

/// Bağın satır numarası (ilk bölümünde).
fn bag_satiri(satirlar: &[&str], b: &Bag, bolum: &str) -> Option<usize> {
    let (bas, son) = bolum_aralik(satirlar, bolum)?;
    (bas..son).find(|&i| ayir(satirlar[i]).is_some_and(|(_, v)| isaretli(v, b.isaret)))
}

/// Her bağın şu anki tuşu (`None`: dosyada o satır yok, ör. eski ya da elle değiştirilmiş dosya).
pub fn oku(metin: &str) -> Vec<Option<String>> {
    let satirlar: Vec<&str> = metin.lines().collect();
    BAGLAR
        .iter()
        .map(|b| bag_satiri(&satirlar, b, b.bolumler[0]).and_then(|i| ayir(satirlar[i]).map(|(k, _)| k.to_string())))
        .collect()
}

/// `i`. bağın tuşunu `tus` yapar (bütün bölümlerinde). Döner: yeni metin; satır yoksa hata.
pub fn degistir(metin: &str, i: usize, tus: &str) -> Result<String, String> {
    let b = BAGLAR.get(i).ok_or("?")?;
    let nl = if metin.contains("\r\n") { "\r\n" } else { "\n" };
    let mut satirlar: Vec<String> = metin.lines().map(str::to_string).collect();
    let mut bulundu = false;
    for bolum in b.bolumler {
        let ref_: Vec<&str> = satirlar.iter().map(String::as_str).collect();
        let Some(n) = bag_satiri(&ref_, b, bolum) else { continue };
        let s = &satirlar[n];
        let girinti = &s[..s.len() - s.trim_start().len()];
        let esit = s.find('=').ok_or("?")?;
        satirlar[n] = format!("{girinti}{tus} {}", &s[esit..]);
        bulundu = true;
    }
    if !bulundu {
        return Err(t!(
            "truekeys.ini'de bu satır yok (dosya elle değiştirilmiş ya da eski): {}",
            "This line isn't in truekeys.ini (the file was edited by hand or is old): {}",
            b.isaret
        ));
    }
    let mut out = satirlar.join(nl);
    if metin.ends_with('\n') {
        out.push_str(nl);
    }
    Ok(out)
}

/// Aynı sekmede aynı tuşu kullanan bağlar (çakışma). Bilerek ortak olanlar (yürürken ileri ile uçakta gaz W) ayrı
/// sekmede olduğu için sayılmaz.
pub fn cakismalar(tuslar: &[Option<String>]) -> Vec<bool> {
    (0..BAGLAR.len())
        .map(|i| {
            let Some(a) = tuslar[i].as_deref() else { return false };
            (0..BAGLAR.len()).any(|j| {
                j != i && BAGLAR[j].sekme == BAGLAR[i].sekme && tuslar[j].as_deref().is_some_and(|b| b.eq_ignore_ascii_case(a))
            })
        })
        .collect()
}

/// Dosyayı yazar; ilk yazımda `truekeys.ini.rampa-yedek` alınır.
/// `vehicle_auto_center` (araç kamerası takibi): off → kapalı; on / auto → açık. Satır yoksa TrueKeys'in
/// varsayılanı (auto) sayılır.
pub fn arac_takip(metin: &str) -> bool {
    metin
        .lines()
        .filter_map(|l| ayir(l.split(['#', ';']).next().unwrap_or("")))
        .find(|(k, _)| k.eq_ignore_ascii_case("vehicle_auto_center"))
        .map_or(true, |(_, v)| !v.trim().eq_ignore_ascii_case("off"))
}

/// Takibi açar ("auto": fareyle bakınca 1,5 sn bekler, sonra kamera aracın arkasına döner) ya da kapatır ("off").
/// Satır yerinde değişir, yorumlar kalır; satır yoksa `[mouse]` bölümüne eklenir. TrueKeys dosyayı oyun açıkken de
/// 1 sn içinde yeniden okur.
pub fn arac_takip_yaz(metin: &str, acik: bool) -> String {
    let nl = if metin.contains("\r\n") { "\r\n" } else { "\n" };
    let deger = if acik { "auto" } else { "off" };
    let mut satir: Vec<String> = metin.lines().map(str::to_string).collect();
    let var = satir.iter().position(|l| {
        !l.trim_start().starts_with(['#', ';'])
            && ayir(l).is_some_and(|(k, _)| k.eq_ignore_ascii_case("vehicle_auto_center"))
    });
    match var {
        Some(i) => satir[i] = format!("vehicle_auto_center = {deger}"),
        None => {
            let yer = satir.iter().position(|l| l.trim().eq_ignore_ascii_case("[mouse]")).map_or(satir.len(), |i| i + 1);
            if yer == satir.len() && !satir.iter().any(|l| l.trim().eq_ignore_ascii_case("[mouse]")) {
                satir.push("[mouse]".into());
                satir.push(format!("vehicle_auto_center = {deger}"));
            } else {
                satir.insert(yer, format!("vehicle_auto_center = {deger}"));
            }
        }
    }
    let mut out = satir.join(nl);
    out.push_str(nl);
    out
}

pub fn yaz(oyun_dir: &Path, metin: &str) -> std::io::Result<()> {
    let y = yol(oyun_dir);
    let yedek = oyun_dir.join(YEDEK);
    if !yedek.exists() {
        let _ = fs::copy(&y, &yedek);
    }
    fs::write(y, metin)
}

/// Ekranda: "Num8" → "Num 8", "LShift" → "Sol Shift", "Mouse1" → "Sol tık".
pub fn gorunen(tus: &str) -> String {
    let en = crate::dil::en();
    let s = |tr: &str, e: &str| if en { e.to_string() } else { tr.to_string() };
    match tus {
        "Mouse1" => s("Sol tık", "Left click"),
        "Mouse2" => s("Sağ tık", "Right click"),
        "Mouse3" => s("Orta tık", "Middle click"),
        "Mouse4" => s("Fare 4", "Mouse 4"),
        "Mouse5" => s("Fare 5", "Mouse 5"),
        "WheelUp" => s("Tekerlek ↑", "Wheel ↑"),
        "WheelDown" => s("Tekerlek ↓", "Wheel ↓"),
        "LShift" => s("Sol Shift", "Left Shift"),
        "RShift" => s("Sağ Shift", "Right Shift"),
        "LCtrl" => s("Sol Ctrl", "Left Ctrl"),
        "RCtrl" => s("Sağ Ctrl", "Right Ctrl"),
        "LAlt" => s("Sol Alt", "Left Alt"),
        "RAlt" => s("Sağ Alt", "Right Alt"),
        "Space" => s("Boşluk", "Space"),
        "Up" => "↑".into(),
        "Down" => "↓".into(),
        "Left" => "←".into(),
        "Right" => "→".into(),
        "Comma" => ",".into(),
        "Period" => ".".into(),
        _ => match tus.strip_prefix("Num") {
            Some(r) if !r.is_empty() => format!("Num {r}"),
            _ => tus.to_string(),
        },
    }
}

/// Slint tuş metni → TrueKeys tuş adı. Sayı tuşu numpad'den mi, Shift/Ctrl sağdaki mi: Windows'a o an hangi tuşun
/// basılı olduğu sorulur (Slint ikisini aynı metinle verir).
pub fn tus_adi(metin: &str) -> Option<String> {
    let mut c = metin.chars();
    let ch = c.next()?;
    if c.next().is_some() {
        return None;
    }
    let numpad = |vk: i32| basili(vk);
    Some(match ch {
        '0'..='9' if numpad(0x60 + (ch as i32 - '0' as i32)) => format!("Num{ch}"),
        '+' if numpad(0x6B) => "NumAdd".into(),
        '-' if numpad(0x6D) => "NumSub".into(),
        '*' if numpad(0x6A) => "NumMul".into(),
        '/' if numpad(0x6F) => "NumDiv".into(),
        '.' | ',' if numpad(0x6E) => "NumDecimal".into(),
        'a'..='z' | 'A'..='Z' | '0'..='9' => ch.to_ascii_uppercase().to_string(),
        'ı' | 'İ' => "I".into(),
        ' ' => "Space".into(),
        '\n' | '\r' => "Enter".into(),
        '\t' => "Tab".into(),
        '\u{8}' => "Backspace".into(),
        '\u{10}' => if basili(0xA1) { "RShift" } else { "LShift" }.into(),
        '\u{15}' => "RShift".into(),
        '\u{11}' => if basili(0xA3) { "RCtrl" } else { "LCtrl" }.into(),
        '\u{16}' => "RCtrl".into(),
        '\u{12}' => "LAlt".into(),
        '\u{13}' => "RAlt".into(),
        '\u{14}' => "CapsLock".into(),
        '\u{7f}' => "Delete".into(),
        '\u{F700}' => "Up".into(),
        '\u{F701}' => "Down".into(),
        '\u{F702}' => "Left".into(),
        '\u{F703}' => "Right".into(),
        // F8 ve F11 TrueKeys'in kayıt/döküm tuşları: atanmaz
        '\u{F704}'..='\u{F70F}' if !matches!(ch as u32 - 0xF704 + 1, 8 | 11) => format!("F{}", ch as u32 - 0xF704 + 1),
        '\u{F727}' => "Insert".into(),
        '\u{F729}' => "Home".into(),
        '\u{F72B}' => "End".into(),
        '\u{F72C}' => "PageUp".into(),
        '\u{F72D}' => "PageDown".into(),
        ',' => "Comma".into(),
        '.' => "Period".into(),
        '-' => "Minus".into(),
        '=' => "Equals".into(),
        ';' => "Semicolon".into(),
        '\'' => "Quote".into(),
        '/' => "Slash".into(),
        '\\' => "Backslash".into(),
        '[' => "LBracket".into(),
        ']' => "RBracket".into(),
        '`' => "Grave".into(),
        _ => return None,
    })
}

#[cfg(windows)]
fn basili(vk: i32) -> bool {
    #[link(name = "user32")]
    extern "system" {
        fn GetAsyncKeyState(vk: i32) -> i16;
    }
    unsafe { GetAsyncKeyState(vk) as u16 & 0x8000 != 0 }
}

#[cfg(not(windows))]
fn basili(_vk: i32) -> bool {
    false
}

#[cfg(test)]
mod test {
    use super::*;

    // TrueKeys stok truekeys.ini'nin ilgili parçaları (v0.2.2)
    const ORNEK: &str = "[options]\r\naim_key = Mouse2\r\n\r\n[native]\r\nSpace = JUMP\r\nLCtrl = DUCK DIVE   # DIVE: swimming\r\n\
LShift = SPRINT ACCURATE_AIM VEH_PUSHBIKE_SPRINT_ALT\r\nF = ENTER QUICK_SWAP_WEAPON PARACHUTE_DETACH\r\nF = VEH_EXIT\r\n\
W = GAME_MENU_STICK_UP FRONTEND_NAV_UP\r\nW = VEH_BOAT_ACCELERATE VEH_FLY_THROTTLE_UP VEH_PLANE_THROTTLE_UP\r\n\
Space = SKIP_SEQUENCE COVER_TRANSITION\r\n[foot]\r\nW = @LS_UP\r\n[vehicle]\r\nW = LOCKPICK_LEFT_UD*-1 VEH_ACCELERATE*level VEH_CAR_ACCELERATE*level\r\n\
Num8 = pad:LS_UP\r\n[heli : vehicle]\r\nNum8 = @PITCH_DOWN\r\nNum5 = @PITCH_UP\r\n[plane : vehicle]\r\nA =\r\nNum8 = @PITCH_DOWN\r\nNum5 = @PITCH_UP\r\n";

    fn idx(isaret: &str) -> usize {
        BAGLAR.iter().position(|b| b.isaret == isaret).unwrap()
    }

    #[test]
    fn baglar_okunur_ve_yalniz_tusu_degisir() {
        let t = oku(ORNEK);
        assert_eq!(t[idx("JUMP")].as_deref(), Some("Space"), "JUMP, SKIP_SEQUENCE satırıyla karışmaz");
        assert_eq!(t[idx("ENTER")].as_deref(), Some("F"));
        assert_eq!(t[idx("VEH_EXIT")].as_deref(), Some("F"));
        assert_eq!(t[idx("VEH_ACCELERATE")].as_deref(), Some("W"), "VEH_ACCELERATE*level tanınır");
        assert_eq!(t[idx("VEH_FLY_THROTTLE_UP")].as_deref(), Some("W"), "menü W satırı değil, uçuş gazı satırı");
        assert_eq!(t[idx("@PITCH_UP")].as_deref(), Some("Num5"));
        assert_eq!(t[idx("VEH_HORN")], None, "dosyada olmayan satır");
        // uçak + helikopter birlikte; satırın geri kalanı ve CRLF korunur
        let y = degistir(ORNEK, idx("@PITCH_UP"), "LShift").unwrap();
        assert!(y.contains("[heli : vehicle]\r\nNum8 = @PITCH_DOWN\r\nLShift = @PITCH_UP\r\n"));
        assert!(y.contains("[plane : vehicle]\r\nA =\r\nNum8 = @PITCH_DOWN\r\nLShift = @PITCH_UP\r\n"));
        assert_eq!(y.matches("\r\n").count(), ORNEK.matches("\r\n").count());
        let y = degistir(ORNEK, idx("DUCK"), "C").unwrap();
        assert!(y.contains("\r\nC = DUCK DIVE   # DIVE: swimming\r\n"), "yorum korunur");
        assert!(degistir(ORNEK, idx("VEH_HORN"), "G").is_err());
    }

    #[test]
    fn yazarken_yedek_bir_kez_alinir() {
        let d = std::env::temp_dir().join(format!("rampa-tk-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        fs::write(yol(&d), ORNEK).unwrap();
        let y = degistir(ORNEK, idx("JUMP"), "V").unwrap();
        yaz(&d, &y).unwrap();
        let y2 = degistir(&y, idx("JUMP"), "B").unwrap();
        yaz(&d, &y2).unwrap();
        assert_eq!(fs::read_to_string(d.join(YEDEK)).unwrap(), ORNEK, "yedek ilk hâl, ikinci yazım ezmez");
        assert_eq!(oku(&fs::read_to_string(yol(&d)).unwrap())[idx("JUMP")].as_deref(), Some("B"));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn cakisma_ayni_sekmede() {
        let mut t = oku(ORNEK);
        assert!(!cakismalar(&t).iter().any(|c| *c), "stok dosyada çakışma yok (ileri W ile uçak gazı W ayrı sekmede)");
        t[idx("JUMP")] = Some("lshift".into());
        let c = cakismalar(&t);
        assert!(c[idx("JUMP")] && c[idx("SPRINT")]);
    }

    #[test]
    fn stok_varsayilanlar_tutarli() {
        // her sekmede varsayılan tuşlar çakışmasız (Varsayılana dön temiz düzen verir)
        let t: Vec<Option<String>> = BAGLAR.iter().map(|b| Some(b.varsayilan.to_string())).collect();
        let c = cakismalar(&t);
        for (i, b) in BAGLAR.iter().enumerate() {
            assert!(!c[i], "varsayılanda çakışma: {}", b.isaret);
        }
    }

    #[test]
    fn tus_adlari() {
        assert_eq!(tus_adi("a").as_deref(), Some("A"));
        assert_eq!(tus_adi(" ").as_deref(), Some("Space"));
        assert_eq!(tus_adi(",").as_deref(), Some("Comma"));
        assert_eq!(tus_adi("\u{F70B}"), None, "F8 TrueKeys'in kayıt tuşu");
        assert_eq!(tus_adi("\u{F704}").as_deref(), Some("F1"));
        assert_eq!(tus_adi("ab"), None);
        assert_eq!(gorunen("Num5"), "Num 5");
        assert_eq!(gorunen("Up"), "↑");
    }
}

#[cfg(test)]
mod gercek {
    /// Yerel oyun klasöründeki gerçek dosya (yalnız okur): `cargo test truekeys_gercek -- --ignored`
    #[test]
    #[ignore]
    fn truekeys_gercek() {
        let m = std::fs::read_to_string(r"C:\Users\lordo\Downloads\gta\cikti\gta\truekeys.ini").unwrap();
        let t = super::oku(&m);
        let c = super::cakismalar(&t);
        for (i, b) in super::BAGLAR.iter().enumerate() {
            println!("{} {:<36} {:?}{}", b.sekme, b.tr, t[i], if c[i] { " ÇAKIŞMA" } else { "" });
            assert!(t[i].is_some(), "{}", b.isaret);
            let y = super::degistir(&m, i, "F9").unwrap();
            assert_eq!(super::oku(&y)[i].as_deref(), Some("F9"));
            assert_eq!(y.lines().count(), m.lines().count());
        }
    }
}

#[cfg(test)]
mod arac_test {
    use super::*;
    #[test]
    fn arac_takip_okunur_yazilir() {
        let m = "[mouse]\r\n# Vehicles: off ...\r\nvehicle_auto_center = off\r\nmenu_hover = true\r\n";
        assert!(!arac_takip(m));
        let y = arac_takip_yaz(m, true);
        assert!(y.contains("vehicle_auto_center = auto\r\n") && y.contains("# Vehicles: off ...") && y.contains("menu_hover = true"));
        assert!(arac_takip(&y));
        assert!(!arac_takip(&arac_takip_yaz(&y, false)));
        // satır yoksa [mouse] altına eklenir; varsayılan açık (auto)
        let bos = "[options]\r\naim_key = Mouse2\r\n[mouse]\r\ncamera = native\r\n";
        assert!(arac_takip(bos));
        let e = arac_takip_yaz(bos, false);
        assert!(e.contains("[mouse]\r\nvehicle_auto_center = off\r\ncamera = native"), "{e}");
    }
}
