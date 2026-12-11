//! Klavye ve fare: resmi larp'ta `controls.ini` (paket klasöründe), Gimzzy ve `bindings.ini`
//! kullanan çatallarda `bin\bindings.ini` (LARP_MNK_BINDINGS) ile senkron okunur ve yazılır.
//!
//! Rampa varsayılanı (Yiğit'in oynadığı düzen): fare hassasiyeti 3, 1:1 fare kamerası, oyunda klavye tuş
//! simgeleri. Gimzzy'nin stok `bindings.ini` dosyasında `DpadRight = E` (Sağ ok eksik) olduğundan
//! Rampa yazarken `DpadRight = E, Right` yazar; fare tıkları (`Mouse1`/`Mouse2`/`Mouse3`) ve
//! tekerlek (`WheelUp`/`WheelDown`) korunur.

use std::collections::HashMap;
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
    ("look_up", "I", "Sağ çubuk yukarı", "Right stick up"),
    ("look_down", "K", "Sağ çubuk aşağı", "Right stick down"),
    ("look_left", "J", "Sağ çubuk sol", "Right stick left"),
    ("look_right", "L", "Sağ çubuk sağ", "Right stick right"),
];

pub const VARSAYILAN_HASSASIYET: f32 = 3.0;
/// Gimzzy `Sensitivity = 0.045` ↔ Rampa `3.00` (1.00 = 0.015).
const GIMZZY_HASSAS_OLCEK: f32 = 0.015;

#[derive(Clone, Debug, PartialEq)]
pub struct Duzen {
    pub hassasiyet: f32,
    pub y_ters: bool,
    pub tekerlek_ters: bool,
    pub arac_ortala: bool,
    /// larp `keyboard_driving`: W/S ile araç sürme (larp varsayılanı kapalı)
    pub klavye_surus: bool,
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
            klavye_surus: false,
            tuslar: TUSLAR.iter().map(|t| t.1.to_string()).collect(),
        }
    }
}

fn tus_idx(anahtar: &str) -> Option<usize> {
    TUSLAR.iter().position(|t| t.0 == anahtar)
}

fn bindings_yol(paket_dir: &Path) -> std::path::PathBuf {
    paket_dir.join("bin").join("bindings.ini")
}

/// `bindings.ini` token'ını Rampa'nın kanonik büyük-harf tuş adına çevirir.
/// Fare/tekerlek token'ları (`Mouse1`..`Mouse5`, `WheelUp`, `WheelDown`) `None` döner.
fn bindings_token_oku(tok: &str) -> Option<String> {
    let u = tok.trim().to_ascii_uppercase();
    if u.is_empty()
        || u.starts_with("MOUSE")
        || u.starts_with("WHEEL")
        || matches!(u.as_str(), "LMB" | "RMB" | "MMB" | "XBUTTON1" | "XBUTTON2")
    {
        return None;
    }
    Some(match u.as_str() {
        "SPACEBAR" => "SPACE".into(),
        "RETURN" => "ENTER".into(),
        "ESCAPE" => "ESC".into(),
        "BACK" => "BACKSPACE".into(),
        "CONTROL" => "CTRL".into(),
        "ALT" | "MENU" => "LALT".into(),
        "CAPS" => "CAPSLOCK".into(),
        "PAGEUP" => "PGUP".into(),
        "PAGEDOWN" => "PGDN".into(),
        "INS" => "INSERT".into(),
        "DEL" => "DELETE".into(),
        "ARROW_UP" => "UP".into(),
        "ARROW_DOWN" => "DOWN".into(),
        "ARROW_LEFT" => "LEFT".into(),
        "ARROW_RIGHT" => "RIGHT".into(),
        _ => u,
    })
}

/// Rampa kanonik tuş adını Gimzzy `bin\bindings.ini` biçimine çevirir.
fn bindings_token_yaz(ad: &str) -> String {
    match ad.trim().to_ascii_uppercase().as_str() {
        "SHIFT" | "LSHIFT" | "RSHIFT" => "Shift".into(),
        "CTRL" | "LCTRL" | "RCTRL" | "CONTROL" => "Ctrl".into(),
        "LALT" | "RALT" | "ALT" => "Alt".into(),
        "SPACE" => "Space".into(),
        "ENTER" | "RETURN" => "Enter".into(),
        "TAB" => "Tab".into(),
        "ESC" | "ESCAPE" => "Esc".into(),
        "BACKSPACE" => "Backspace".into(),
        "CAPSLOCK" => "CapsLock".into(),
        "UP" => "Up".into(),
        "DOWN" => "Down".into(),
        "LEFT" => "Left".into(),
        "RIGHT" => "Right".into(),
        "HOME" => "Home".into(),
        "END" => "End".into(),
        "PGUP" => "PgUp".into(),
        "PGDN" => "PgDn".into(),
        "INSERT" => "Insert".into(),
        "DELETE" => "Delete".into(),
        other => other.into(),
    }
}

fn mouse_veya_tekerlek_mi(tok: &str) -> bool {
    let u = tok.trim().to_ascii_uppercase();
    u.starts_with("MOUSE")
        || u.starts_with("WHEEL")
        || matches!(u.as_str(), "LMB" | "RMB" | "MMB" | "XBUTTON1" | "XBUTTON2")
}

fn birlestir_benzersiz(parcalar: &[String]) -> String {
    let mut cikti: Vec<String> = Vec::new();
    for p in parcalar {
        let p = p.trim();
        if p.is_empty() {
            continue;
        }
        if !cikti.iter().any(|x| x.eq_ignore_ascii_case(p)) {
            cikti.push(p.to_string());
        }
    }
    cikti.join(", ")
}

fn bindings_oku_ustune(yol: &Path, d: &mut Duzen) {
    let Ok(m) = fs::read_to_string(yol) else { return };
    let mut gruplar: HashMap<String, Vec<String>> = HashMap::new();
    let mut duz_deger: HashMap<String, String> = HashMap::new();
    for l in m.trim_start_matches('\u{feff}').lines() {
        let t = l.split(['#', ';']).next().unwrap_or("").trim();
        let Some((k, v)) = t.split_once('=') else { continue };
        let k_low = k.trim().to_ascii_lowercase();
        let v = v.trim();
        duz_deger.insert(k_low.clone(), v.to_string());
        let entry = gruplar.entry(k_low).or_default();
        for tok in v.split(',') {
            if let Some(norm) = bindings_token_oku(tok) {
                if !entry.iter().any(|x| x == &norm) {
                    entry.push(norm);
                }
            }
        }
    }
    if let Some(v) = duz_deger.get("sensitivity") {
        if let Ok(s) = v.replace(',', ".").parse::<f32>() {
            if s > 0.0 {
                let rampa = ((s / GIMZZY_HASSAS_OLCEK) * 4.0).round().clamp(1.0, 40.0) / 4.0;
                d.hassasiyet = rampa;
            }
        }
    }
    if let Some(v) = duz_deger.get("inverty") {
        d.y_ters = v == "1";
    }
    let ata = |d: &mut Duzen, ad: &str, deger: &str| {
        if let Some(i) = tus_idx(ad) {
            d.tuslar[i] = deger.to_string();
        }
    };
    let tek = [
        ("moveup", "move_up"),
        ("movedown", "move_down"),
        ("moveleft", "move_left"),
        ("moveright", "move_right"),
        ("sprint", "sprint"),
        ("x", "jump"),
        ("ls", "crouch"),
        ("rb", "cover"),
        ("y", "enter_vehicle"),
        ("lb", "weapon_wheel"),
        ("view", "view"),
        ("menu", "menu"),
        ("dpadup", "dpad_up"),
        ("dpaddown", "dpad_down"),
        ("lookup", "look_up"),
        ("lookdown", "look_down"),
        ("lookleft", "look_left"),
        ("lookright", "look_right"),
    ];
    for (bk, tk) in tek {
        if let Some(v) = gruplar.get(bk).and_then(|v| v.first()) {
            ata(d, tk, v);
        }
    }
    // Gimzzy V4 (Darner düzeni): SprintMode yok; `A = Shift, Enter`.
    // Eski Rampa'nın bozduğu V4 dosyasında `A = Shift` + sona eklenmiş `Sprint = Shift` (SprintMode yok) kalmış olabilir:
    // o durumda confirm'i SHIFT yapıp çakışma çıkarmak yerine ENTER'da bırak.
    let a_shift = gruplar.get("a").map_or(false, |v| v.iter().any(|t| t == "SHIFT"));
    let v4_tarz = !duz_deger.contains_key("sprintmode") && (!gruplar.contains_key("sprint") || a_shift);
    if let Some(a) = gruplar.get("a") {
        if v4_tarz {
            if a.len() >= 2 {
                ata(d, "sprint", &a[0]);
                ata(d, "confirm", &a[1]);
            } else if let Some(v) = a.first() {
                if v == "SHIFT" {
                    ata(d, "sprint", v);
                } else {
                    ata(d, "confirm", v);
                }
            }
        } else if let Some(v) = a.first() {
            ata(d, "confirm", v);
        }
    }
    if let Some(b) = gruplar.get("b") {
        if b.len() >= 2 {
            ata(d, "reload", &b[0]);
            ata(d, "cancel", &b[1]);
        } else if let Some(v) = b.first() {
            if v == "BACKSPACE" {
                ata(d, "cancel", v);
            } else {
                ata(d, "reload", v);
            }
        }
    }
    if let Some(dl) = gruplar.get("dpadleft") {
        if let Some(v) = dl.last() {
            ata(d, "dpad_left", v);
        }
    }
    if let Some(dr) = gruplar.get("dpadright") {
        if dr.len() >= 2 {
            ata(d, "interact", &dr[0]);
            ata(d, "dpad_right", &dr[1]);
        } else if let Some(v) = dr.first() {
            if v == "RIGHT" {
                ata(d, "dpad_right", v);
            } else {
                ata(d, "interact", v);
            }
        }
    }
}

/// `controls.ini`'de `keyboard_driving` satırı yokken larp ne yapar: v1.2.4'ten beri varsayılan "Classic PC"
/// düzeninde açık (larp ilk açılışta satırı kendisi yazar); öncesinde ve "Modern PC" düzeninde kapalı.
/// `profil`: dosyadaki `profile` değeri (yoksa None).
fn surus_varsayilan(paket_dir: &Path, profil: Option<&str>) -> bool {
    let surum = crate::larp::Paket { dir: paket_dir.to_path_buf() }.surum();
    crate::indir::surum_sayi(&surum) >= vec![1, 2, 4]
        && profil.map_or(true, |p| p.eq_ignore_ascii_case("classic") || p.eq_ignore_ascii_case("gta5"))
}

fn profil_oku(metin: &str) -> Option<String> {
    metin.lines().find_map(|l| {
        let t = l.split(['#', ';']).next().unwrap_or("").trim();
        let (k, v) = t.split_once('=')?;
        k.trim().eq_ignore_ascii_case("profile").then(|| v.trim().to_string())
    })
}

pub fn oku(paket_dir: &Path) -> Duzen {
    let mut d = Duzen::default();
    let metin = fs::read_to_string(paket_dir.join("controls.ini")).ok();
    d.klavye_surus = surus_varsayilan(paket_dir, metin.as_deref().and_then(profil_oku).as_deref());
    // larp-dilih: bölümlü dosya ([foot], [vehicle], …); aynı eylem birçok bölümde olabilir. Rampa'nın tek
    // satırlık listesi ilk geçeni gösterir (genelde [general]/[foot]), son bölümünki ([parachute]…) değil.
    let dilih = dilih_mi(paket_dir);
    let mut gorulen: std::collections::HashSet<String> = std::collections::HashSet::new();
    if let Some(m) = metin {
        for l in m.lines() {
            let t = l.split(['#', ';']).next().unwrap_or("").trim();
            let Some((k, v)) = t.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            if dilih && !gorulen.insert(k.to_ascii_lowercase()) {
                continue;
            }
            match k {
                "sensitivity" => d.hassasiyet = v.replace(',', ".").parse().unwrap_or(d.hassasiyet),
                "invert_y" => d.y_ters = v == "1",
                "wheel_invert" => d.tekerlek_ters = v == "1",
                "vehicle_auto_center" => d.arac_ortala = v != "0",
                "keyboard_driving" => d.klavye_surus = matches!(v.to_ascii_lowercase().as_str(), "1" | "true" | "on"),
                _ => {
                    if let Some(i) = tus_idx(k) {
                        d.tuslar[i] = v.to_ascii_uppercase();
                    }
                }
            }
        }
    }
    // Gimzzy ve bindings.ini kullanan çatallarda asıl kaynak bin\bindings.ini'dir.
    let by = bindings_yol(paket_dir);
    if by.is_file() {
        bindings_oku_ustune(&by, &mut d);
    }
    d
}

/// Rampa'nın yönettiği anahtarları `controls.ini`'de yerinde günceller; paket Gimzzy ise
/// (`bin\bindings.ini` varsa) onu da aynı anda, fare/tekerlek atamalarını koruyarak günceller.
/// İlk yazışta önce `.rampa-yedek` alınır.
pub fn yaz(paket_dir: &Path, d: &Duzen) -> std::io::Result<()> {
    controls_yaz(paket_dir, d)?;
    let by = bindings_yol(paket_dir);
    if by.is_file() {
        bindings_yaz(&by, d)?;
    }
    Ok(())
}

/// larp'ın F10 "Kontrol modu" (`menu_style.ini` `controls`, settings.ini'nin yanında). Otomatikte larp, son
/// 300 ms'de herhangi bir kol (sanal/hayalet kol da: ViGEm, Steam) kıpırdadıysa klavyeyi oyuna vermez; WASD
/// yürümez, fare kamerası çalışır. Klavye seçene `mnk` yazılır (kol yine çalışır), kol seçende Rampa'nın
/// yazdığı `mnk` kalkar. "İkisi birden"de değer açıkça `auto` yazılır: satırı silmek bazı sürümlerde
/// varsayılan `mnk`ya düşüp gamepad'i susturuyordu (11.12 Discord: "gamepad çalışmıyor"). Kullanıcının
/// F10'da kendi seçtiği başka bir değere dokunulmaz. Ortam değişkeni değil: o F10'da kilitlerdi.
pub fn kontrol_modu_yaz(settings: &Path, kol: bool, karma: bool) -> std::io::Result<bool> {
    let menu = settings.with_file_name("menu_style.ini");
    let metin = fs::read_to_string(&menu).unwrap_or_default();
    let anahtar_mi = |l: &str| l.split_once('=').is_some_and(|(k, _)| k.trim().eq_ignore_ascii_case("controls"));
    let mevcut = metin.lines().find(|l| anahtar_mi(l)).and_then(|l| l.split_once('=')).map(|(_, v)| v.trim().to_ascii_lowercase());
    let yeni = if karma {
        if mevcut.as_deref() == Some("auto") {
            return Ok(false);
        }
        let mut m: String = metin.lines().filter(|l| !anahtar_mi(l)).map(|l| format!("{l}\r\n")).collect();
        m.push_str("controls = auto\r\n");
        m
    } else {
        match (kol, mevcut.as_deref()) {
            (false, None | Some("")) => {
                let mut m = metin.clone();
                if !m.is_empty() && !m.ends_with('\n') {
                    m.push_str("\r\n");
                }
                m.push_str("controls = mnk\r\n");
                m
            }
            (true, Some("mnk")) => metin.lines().filter(|l| !anahtar_mi(l)).map(|l| format!("{l}\r\n")).collect(),
            _ => return Ok(false),
        }
    };
    if let Some(d) = menu.parent() {
        fs::create_dir_all(d)?;
    }
    fs::write(&menu, yeni)?;
    Ok(true)
}

/// Gimzzy `bin\bindings.ini` dosyasında Sağ ok (`DpadRight`) veya sağ analog çubuk
/// (`LookUp`/`LookDown`/`LookLeft`/`LookRight`) bağları eksikse ya da eski Rampa'nın bozduğu V4 `A = Shift`
/// (Enter kayıp) durumu varsa true döner.
pub fn gimzzy_eksik_baglar_var(paket_dir: &Path) -> bool {
    let by = bindings_yol(paket_dir);
    if !by.is_file() {
        return false;
    }
    let Ok(m) = fs::read_to_string(&by) else { return false };
    let mut look_left_var = false;
    let mut dpad_right_eksik = false;
    let mut sprint_mode_var = false;
    let mut a_enter_kayip = false;
    for l in m.lines() {
        let t = l.split(['#', ';']).next().unwrap_or("").trim();
        let Some((k, v)) = t.split_once('=') else { continue };
        let k = k.trim();
        if k.eq_ignore_ascii_case("LookLeft") && !v.trim().is_empty() {
            look_left_var = true;
        }
        if k.eq_ignore_ascii_case("SprintMode") {
            sprint_mode_var = true;
        }
        if k.eq_ignore_ascii_case("A") {
            let tok: Vec<_> = v.split(',').map(|x| x.trim()).filter(|x| !x.is_empty()).collect();
            if tok.len() == 1 && tok[0].eq_ignore_ascii_case("Shift") {
                a_enter_kayip = true;
            }
        }
        if k.eq_ignore_ascii_case("DpadRight") {
            let sag_var = v.split(',').any(|x| x.trim().eq_ignore_ascii_case("Right"));
            if !sag_var {
                dpad_right_eksik = true;
            }
        }
    }
    let yedek_yok = !by.with_file_name("bindings.ini.rampa-yedek").exists();
    !look_left_var || (yedek_yok && dpad_right_eksik) || (!sprint_mode_var && a_enter_kayip)
}

/// Gimzzy `bin\bindings.ini` içindeki `NativeAim = 1|0` değerini günceller (dosya yoksa dokunmaz).
pub fn gimzzy_native_aim_yaz(paket_dir: &Path, fare_1e1: bool) -> std::io::Result<()> {
    let by = bindings_yol(paket_dir);
    if !by.is_file() {
        return Ok(());
    }
    bindings_anahtarlar_yaz(&by, &[("NativeAim", if fare_1e1 { "1".into() } else { "0".into() })])
}

/// Yalnız Gimzzy'nin `bindings.ini`'sinde anlamı olan sağ çubuk tuşları: resmi larp'ın `controls.ini`'sine yazılmaz.
fn yalniz_gimzzy(anahtar: &str) -> bool {
    anahtar.starts_with("look_")
}

fn tus_ayni(a: &str, b: &str) -> bool {
    let n = |s: &str| s.split(',').map(|t| t.trim().to_ascii_uppercase()).collect::<Vec<_>>();
    n(a) == n(b)
}

/// `controls.ini`: larp'ın F10 → Controls dosyası. Rampa yalnız larp varsayılanından farklı tuşları yazar
/// (varsayılana eşit satırı siler: larp'ta anlamı aynıdır), `profile` satırına ve tanımadığı anahtarlara
/// dokunmaz. Böylece hiçbir şey değiştirmeyen kullanıcının F10 profili "Modern" kalır; eski Rampa'nın
/// döktüğü 29 satırlık tam liste ilk yazışta temizlenir.
fn dilih_mi(paket_dir: &Path) -> bool {
    crate::larp::Paket { dir: paket_dir.to_path_buf() }.dilih()
}

/// Bir atamanın tuşları: "C, MOUSE3 | HELD" → ["C", "MOUSE3"].
fn girdiler(v: &str) -> Vec<String> {
    v.split('|').next().unwrap_or("").split(',').map(|t| t.trim().to_ascii_uppercase()).filter(|t| !t.is_empty()).collect()
}

/// Rampa'nın tuş adı → larp-dilih controls.ini yazımı (dosyanın başındaki listedeki adlar). dilih'in tanımadığı
/// tuş (Sağ Shift, Insert, Page Up…) `None`: o satır yazılmaz, dilih'in dosyası bozulmaz.
fn dilih_tus(ad: &str) -> Option<String> {
    let u = ad.trim().to_ascii_uppercase();
    let sabit = match u.as_str() {
        "SPACE" => "Space",
        "SHIFT" | "LSHIFT" => "Shift",
        "CTRL" | "LCTRL" | "CONTROL" => "Ctrl",
        "ALT" | "LALT" => "Alt",
        "TAB" => "Tab",
        "ENTER" | "RETURN" => "Enter",
        "ESC" | "ESCAPE" => "Esc",
        "BACKSPACE" => "Backspace",
        "UP" => "Up",
        "DOWN" => "Down",
        "LEFT" => "Left",
        "RIGHT" => "Right",
        "WHEELUP" => "WheelUp",
        "WHEELDOWN" => "WheelDown",
        "LMB" => "Mouse1",
        "RMB" => "Mouse2",
        "MMB" => "Mouse3",
        "XBUTTON1" => "Mouse4",
        "XBUTTON2" => "Mouse5",
        _ => "",
    };
    if !sabit.is_empty() {
        return Some(sabit.into());
    }
    let mut c = u.chars();
    match (c.next(), u.len()) {
        (Some(x), 1) if x.is_ascii_alphanumeric() || ";=,-./`[\\]'".contains(x) => Some(u),
        _ if u.starts_with("MOUSE") && u[5..].parse::<u8>().is_ok_and(|n| (1..=5).contains(&n)) => Some(format!("Mouse{}", &u[5..])),
        _ if u.starts_with('F') && u[1..].parse::<u8>().is_ok_and(|n| (1..=24).contains(&n)) => Some(u),
        _ if u.starts_with("NUM") && u[3..].parse::<u8>().is_ok_and(|n| n <= 9) => Some(format!("Num{}", &u[3..])),
        _ => None,
    }
}

/// larp-dilih `controls.ini`: `[bölüm]`lü, satır `eylem = tuşlar | nasıl`. Resmi larp'ın düz yazıcısı burada
/// ikinci bölümlerdeki aynı adlı satırları siler, "| held" kısmını atar, eksik anahtarları son bölüme ekler ve
/// hassasiyeti 3'e çekerdi (dilih'in ölçeğinde 1 = 1:1). Burada yalnız oyuncunun Rampa'da değiştirdiği tuş, dosyada
/// ilk geçtiği satırda değişir (nasıl kısmı ve diğer bölümler olduğu gibi); [mouse] hassasiyet / ters Y yalnız
/// farklıysa. Dosya yoksa yazılmaz (dilih kendi yerleşik düzenini kullanır).
fn dilih_controls_yaz(paket_dir: &Path, d: &Duzen) -> std::io::Result<()> {
    let yol = paket_dir.join("controls.ini");
    let Ok(eski) = fs::read_to_string(&yol) else { return Ok(()) };
    let mut gorulen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut bolum = String::new();
    let mut degisti = false;
    let mut out: Vec<String> = Vec::new();
    for l in eski.lines() {
        let t = l.trim();
        if t.starts_with('[') && t.ends_with(']') {
            bolum = t[1..t.len() - 1].trim().to_ascii_lowercase();
            out.push(l.to_string());
            continue;
        }
        let govde = l.split(['#', ';']).next().unwrap_or("");
        let Some((k, v)) = govde.split_once('=') else {
            out.push(l.to_string());
            continue;
        };
        let k = k.trim();
        let ilk = gorulen.insert(k.to_ascii_lowercase());
        let mut yeni: Option<String> = None;
        if bolum == "mouse" && k.eq_ignore_ascii_case("sensitivity") {
            let simdi: f32 = v.trim().replace(',', ".").parse().unwrap_or(d.hassasiyet);
            if (simdi - d.hassasiyet).abs() > 0.004 {
                yeni = Some(format!("{k} = {}", format!("{:.2}", d.hassasiyet).trim_end_matches('0').trim_end_matches('.')));
            }
        } else if bolum == "mouse" && k.eq_ignore_ascii_case("invert_y") {
            if (v.trim() == "1") != d.y_ters {
                yeni = Some(format!("{k} = {}", d.y_ters as u8));
            }
        } else if ilk {
            if let Some(i) = tus_idx(k) {
                let istenen = d.tuslar.get(i).map(String::as_str).unwrap_or("");
                if girdiler(istenen) != girdiler(v) {
                    let tuslar: Option<Vec<String>> = girdiler(istenen).iter().map(|x| dilih_tus(x)).collect();
                    if let Some(tuslar) = tuslar {
                        let nasil = v.split_once('|').map(|(_, n)| n.trim()).filter(|n| !n.is_empty()).unwrap_or("held");
                        yeni = Some(format!("{k} = {} | {nasil}", tuslar.join(", ")));
                    }
                }
            }
        }
        match yeni {
            Some(y) => {
                // satır sonundaki yorum korunur
                let yorum = &l[govde.len()..];
                out.push(format!("{y}{}{yorum}", if yorum.is_empty() { "" } else { " " }));
                degisti = true;
            }
            None => out.push(l.to_string()),
        }
    }
    if !degisti {
        return Ok(());
    }
    let yedek = paket_dir.join("controls.ini.rampa-yedek");
    if !yedek.exists() {
        fs::write(&yedek, &eski)?;
    }
    let mut m = out.join("\r\n");
    m.push_str("\r\n");
    fs::write(yol, m)
}

fn controls_yaz(paket_dir: &Path, d: &Duzen) -> std::io::Result<()> {
    if dilih_mi(paket_dir) {
        return dilih_controls_yaz(paket_dir, d);
    }
    let yol = paket_dir.join("controls.ini");
    let eski = fs::read(&yol).ok();
    if let Some(eski) = &eski {
        let yedek = paket_dir.join("controls.ini.rampa-yedek");
        if !yedek.exists() {
            fs::write(yedek, eski)?;
        }
    }
    // (anahtar, değer); değer None: satır kalksın
    let mut ayar: Vec<(&str, Option<String>)> = vec![
        ("sensitivity", Some(format!("{:.2}", d.hassasiyet))),
        ("invert_y", Some((d.y_ters as u8).to_string())),
        ("wheel_invert", Some((d.tekerlek_ters as u8).to_string())),
        ("vehicle_auto_center", Some((d.arac_ortala as u8).to_string())),
    ];
    let metin_eski = eski.as_ref().map(|b| String::from_utf8_lossy(b).into_owned());
    let satirda = |k: &str| {
        metin_eski.as_deref().map_or(false, |m| {
            m.lines().any(|l| l.split(['#', ';']).next().unwrap_or("").split_once('=').map_or(false, |(a, _)| a.trim().eq_ignore_ascii_case(k)))
        })
    };
    // larp'ın kendi varsayılanından (sürüme ve düzene göre) farklıysa ya da dosyada zaten varsa yazılır
    let varsayilan = surus_varsayilan(paket_dir, metin_eski.as_deref().and_then(profil_oku).as_deref());
    if d.klavye_surus != varsayilan || satirda("keyboard_driving") {
        ayar.push(("keyboard_driving", Some((d.klavye_surus as u8).to_string())));
    }
    for (i, t) in TUSLAR.iter().enumerate() {
        let v = d.tuslar.get(i).cloned().unwrap_or_else(|| t.1.to_string());
        let deger = if yalniz_gimzzy(t.0) || tus_ayni(&v, t.1) { None } else { Some(v) };
        ayar.push((t.0, deger));
    }
    // larp 1.1.12 UTF-8 olmayan dosyayı da okur: bozmadan, kayıplı çevirerek oku
    let metin = metin_eski.unwrap_or_else(|| "# Mouse & Keyboard controls for larp (editable live via F10 -> Controls)".to_string());
    let mut satir: Vec<Option<String>> = metin.lines().map(|s| Some(s.to_string())).collect();
    let mut yazildi = vec![false; ayar.len()];
    for s in satir.iter_mut() {
        let Some(l) = s.as_deref() else { continue };
        let t = l.split(['#', ';']).next().unwrap_or("").trim();
        let Some((k, v)) = t.split_once('=') else { continue };
        let Some(i) = ayar.iter().position(|a| a.0.eq_ignore_ascii_case(k.trim())) else { continue };
        // Gimzzy tuşu: Rampa'nın eski yazdığı varsayılanı sil, elle başka bir şey yazılmışsa koru
        if yalniz_gimzzy(ayar[i].0) {
            let vars = TUSLAR.iter().find(|x| x.0 == ayar[i].0).map_or("", |x| x.1);
            if !tus_ayni(v, vars) {
                continue;
            }
        }
        // aynı anahtar ikinci kez: tek satır kalsın
        *s = match (&ayar[i].1, yazildi[i]) {
            (Some(deger), false) => Some(format!("{} = {}", ayar[i].0, deger)),
            _ => None,
        };
        yazildi[i] = true;
    }
    let mut m: Vec<String> = satir.into_iter().flatten().collect();
    m.extend(ayar.iter().zip(&yazildi).filter(|(_, y)| !**y).filter_map(|(a, _)| a.1.as_ref().map(|v| format!("{} = {}", a.0, v))));
    let mut out = m.join("\r\n");
    out.push_str("\r\n");
    fs::write(yol, out)
}

fn bindings_yaz(yol: &Path, d: &Duzen) -> std::io::Result<()> {
    let eski_metin = fs::read_to_string(yol).unwrap_or_default();
    // Mevcut satırlardaki fare/tekerlek veya ikincil tuşları (ör. WheelUp, WheelDown, G, C) koru.
    let mut eski_tokenlar: HashMap<String, Vec<String>> = HashMap::new();
    for l in eski_metin.trim_start_matches('\u{feff}').lines() {
        let t = l.split(['#', ';']).next().unwrap_or("").trim();
        let Some((k, v)) = t.split_once('=') else { continue };
        let e = eski_tokenlar.entry(k.trim().to_ascii_lowercase()).or_default();
        for tok in v.split(',') {
            let tok = tok.trim();
            if !tok.is_empty() {
                e.push(tok.to_string());
            }
        }
    }
    let al = |anahtar: &str| -> String {
        tus_idx(anahtar)
            .and_then(|i| d.tuslar.get(i))
            .map(|s| bindings_token_yaz(s))
            .unwrap_or_default()
    };

    // LB: [weapon_wheel] + eski WheelUp/WheelDown/Mouse* tokenları
    let mut lb = vec![al("weapon_wheel")];
    if let Some(prev) = eski_tokenlar.get("lb") {
        for tok in prev {
            if mouse_veya_tekerlek_mi(tok) {
                lb.push(tok.clone());
            }
        }
    }
    // LS: [crouch] + varsa eski ikincil C (look_behind) veya Mouse* tokenları
    let mut ls = vec![al("crouch")];
    if let Some(prev) = eski_tokenlar.get("ls") {
        for tok in prev.iter().skip(1) {
            if tok.eq_ignore_ascii_case("C") || mouse_veya_tekerlek_mi(tok) {
                ls.push(tok.clone());
            }
        }
    }
    let a_shift = eski_tokenlar.get("a").map_or(false, |v| v.iter().any(|t| t.eq_ignore_ascii_case("Shift")));
    let v4_tarz = !eski_tokenlar.contains_key("sprintmode") && (!eski_tokenlar.contains_key("sprint") || a_shift);
    // DpadLeft: eski G (el bombası) + [dpad_left]
    let mut dpad_left = Vec::new();
    if let Some(prev) = eski_tokenlar.get("dpadleft") {
        if prev.iter().any(|t| t.eq_ignore_ascii_case("G")) {
            dpad_left.push("G".into());
        }
    }
    dpad_left.push(al("dpad_left"));
    // DpadRight: V3'te E + Right; V4 (Darner)'da stokta yalnız Right vardır (E özel değiştiyse veya önceden varsa ekle)
    let mut dpad_right = Vec::new();
    let eski_dr_ek = eski_tokenlar.get("dpadright").map_or(false, |p| p.iter().any(|t| !t.eq_ignore_ascii_case("Right")));
    if !v4_tarz || eski_dr_ek || !al("interact").eq_ignore_ascii_case("E") {
        dpad_right.push(al("interact"));
    }
    dpad_right.push(al("dpad_right"));
    // B: [reload] + [cancel]
    let b_tus = vec![al("reload"), al("cancel")];

    let sens_val = (d.hassasiyet * GIMZZY_HASSAS_OLCEK).clamp(0.005, 0.5);
    let sens_str = format!("{sens_val:.4}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_string();

    let mut ayar: Vec<(&str, Option<String>)> = vec![
        ("MoveUp", Some(al("move_up"))),
        ("MoveLeft", Some(al("move_left"))),
        ("MoveDown", Some(al("move_down"))),
        ("MoveRight", Some(al("move_right"))),
        ("X", Some(al("jump"))),
        ("Y", Some(al("enter_vehicle"))),
        ("B", Some(birlestir_benzersiz(&b_tus))),
        ("RB", Some(al("cover"))),
        ("LB", Some(birlestir_benzersiz(&lb))),
        ("LS", Some(birlestir_benzersiz(&ls))),
        ("DpadRight", Some(birlestir_benzersiz(&dpad_right))),
        ("DpadLeft", Some(birlestir_benzersiz(&dpad_left))),
        ("DpadUp", Some(al("dpad_up"))),
        ("DpadDown", Some(al("dpad_down"))),
        ("LookUp", Some(al("look_up"))),
        ("LookDown", Some(al("look_down"))),
        ("LookLeft", Some(al("look_left"))),
        ("LookRight", Some(al("look_right"))),
        ("View", Some(al("view"))),
        ("Menu", Some(al("menu"))),
        ("Sensitivity", Some(sens_str)),
        ("InvertY", Some((d.y_ters as u8).to_string())),
    ];
    if v4_tarz {
        // Gimzzy V4: Shift, A düğmesidir (basılı tutarak koşma); ayrı Sprint satırı yok, Enter korunur.
        ayar.push(("A", Some(birlestir_benzersiz(&[al("sprint"), al("confirm")]))));
        ayar.push(("Sprint", None));
    } else {
        ayar.push(("Sprint", Some(al("sprint"))));
        ayar.push(("A", Some(al("confirm"))));
    }
    bindings_anahtarlar_yaz_opt(yol, &ayar)
}

fn bindings_anahtarlar_yaz(yol: &Path, ayar: &[(&str, String)]) -> std::io::Result<()> {
    let opt: Vec<(&str, Option<String>)> = ayar.iter().map(|(k, v)| (*k, Some(v.clone()))).collect();
    bindings_anahtarlar_yaz_opt(yol, &opt)
}

fn bindings_anahtarlar_yaz_opt(yol: &Path, ayar: &[(&str, Option<String>)]) -> std::io::Result<()> {
    let eski = fs::read(yol)?;
    let yedek = yol.with_file_name("bindings.ini.rampa-yedek");
    if !yedek.exists() {
        fs::write(&yedek, &eski)?;
    }
    let metin = String::from_utf8_lossy(&eski).into_owned();
    let mut satir: Vec<Option<String>> = metin.lines().map(|s| Some(s.to_string())).collect();
    let mut yazildi = vec![false; ayar.len()];
    for s in satir.iter_mut() {
        let Some(l) = s.as_deref() else { continue };
        let t = l.split(['#', ';']).next().unwrap_or("").trim();
        let Some((k, _)) = t.split_once('=') else { continue };
        let Some(i) = ayar.iter().position(|a| a.0.eq_ignore_ascii_case(k.trim())) else { continue };
        *s = match (&ayar[i].1, yazildi[i]) {
            (Some(val), false) => Some(format!("{} = {}", ayar[i].0, val)),
            _ => None,
        };
        yazildi[i] = true;
    }
    let mut m: Vec<String> = satir.into_iter().flatten().collect();
    m.extend(
        ayar.iter()
            .zip(&yazildi)
            .filter(|(_, y)| !**y)
            .filter_map(|(a, _)| a.1.as_ref().map(|v| format!("{} = {}", a.0, v))),
    );
    let mut out = m.join("\r\n");
    out.push_str("\r\n");
    fs::write(yol, out)
}

/// Slint'in tuş olayındaki metni larp'ın tuş adına çevirir. Desteklenmeyen tuş: None.
/// Türkçe klavyede "ı" ve "İ" I tuşudur; diğer Türkçe harfler (ğ ü ş ö ç) larp'ın tuş listesinde yok.
pub fn tus_adi(metin: &str) -> Option<String> {
    let mut c = metin.chars();
    let ch = c.next()?;
    if c.next().is_some() {
        return None;
    }
    Some(match ch {
        'a'..='z' | 'A'..='Z' | '0'..='9' => ch.to_ascii_uppercase().to_string(),
        'ı' | 'İ' => "I".into(),
        ' ' => "SPACE".into(),
        '\n' | '\r' => "ENTER".into(),
        '\t' => "TAB".into(),
        '\u{8}' => "BACKSPACE".into(),
        '\u{1b}' => "ESC".into(),
        '\u{10}' => "SHIFT".into(),
        '\u{15}' => "RSHIFT".into(),
        '\u{11}' => "CTRL".into(),
        '\u{16}' => "RCTRL".into(),
        '\u{12}' => "LALT".into(),
        '\u{13}' => "RALT".into(),
        '\u{14}' => "CAPSLOCK".into(),
        '\u{7f}' => "DELETE".into(),
        '\u{F700}' => "UP".into(),
        '\u{F701}' => "DOWN".into(),
        '\u{F702}' => "LEFT".into(),
        '\u{F703}' => "RIGHT".into(),
        '\u{F704}'..='\u{F70F}' => format!("F{}", (ch as u32) - 0xF704 + 1),
        '\u{F727}' => "INSERT".into(),
        '\u{F729}' => "HOME".into(),
        '\u{F72B}' => "END".into(),
        '\u{F72C}' => "PGUP".into(),
        '\u{F72D}' => "PGDN".into(),
        _ => return None,
    })
}

/// Atamanın tuş kısmı boş mu. larp-dilih/Gimzzy "A | HELD", "C, MOUSE3 | HELD", atanmamışsa "| HELD" yazar.
pub fn bos_mu(atama: &str) -> bool {
    atama.split('|').next().unwrap_or("").trim().is_empty()
}

/// Ekranda gösterilen atama: "C, MOUSE3 | HELD" → "C / Mouse 3", "| HELD" → "—". Basma biçimi (HELD/TAP)
/// larp'ın iç ayrıntısı, gösterilmez; dosyada olduğu gibi kalır.
pub fn gorunen(atama: &str) -> String {
    let tuslar: Vec<String> = atama
        .split('|')
        .next()
        .unwrap_or("")
        .split(',')
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(tek_gorunen)
        .collect();
    if tuslar.is_empty() {
        "—".into()
    } else {
        tuslar.join(" / ")
    }
}

fn tek_gorunen(ad: &str) -> String {
    let en = crate::dil::en();
    match ad {
        "WHEELUP" => if en { "Wheel ↑" } else { "Tekerlek ↑" }.into(),
        "WHEELDOWN" => if en { "Wheel ↓" } else { "Tekerlek ↓" }.into(),
        "LMB" | "MOUSE1" => if en { "Left click" } else { "Sol tık" }.into(),
        "RMB" | "MOUSE2" => if en { "Right click" } else { "Sağ tık" }.into(),
        "MMB" | "MOUSE3" => if en { "Middle click" } else { "Orta tık" }.into(),
        "XBUTTON1" | "MOUSE4" => if en { "Mouse 4" } else { "Fare 4" }.into(),
        "XBUTTON2" | "MOUSE5" => if en { "Mouse 5" } else { "Fare 5" }.into(),
        "SPACE" => if en { "Space" } else { "Boşluk" }.into(),
        "SHIFT" => "Shift".into(),
        "RSHIFT" => if en { "Right Shift" } else { "Sağ Shift" }.into(),
        "CTRL" => "Ctrl".into(),
        "RCTRL" => if en { "Right Ctrl" } else { "Sağ Ctrl" }.into(),
        "LALT" => "Alt".into(),
        "RALT" => "AltGr".into(),
        "ENTER" => "Enter".into(),
        "TAB" => "Tab".into(),
        "ESC" => "Esc".into(),
        "BACKSPACE" => if en { "Backspace" } else { "Geri sil" }.into(),
        "CAPSLOCK" => "Caps Lock".into(),
        "DELETE" => "Delete".into(),
        "INSERT" => "Insert".into(),
        "END" => "End".into(),
        "HOME" => "Home".into(),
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
            if !bos_mu(&d.tuslar[i]) && d.tuslar[i] == d.tuslar[j] {
                return Some((i, j));
            }
        }
    }
    None
}

/// Çakışan tuşları tek tıkla çözer: çakışan ikinci satırı önce kendi varsayılanına,
/// o da doluysa kullanılmayan güvenli bir tuşa taşır. Dönen değer: düzeltilen satır sayısı.
pub fn cakisma_duzelt(d: &mut Duzen) -> usize {
    const YEDEKLER: &[&str] = &[
        "G", "H", "B", "N", "O", "T", "U", "Y", "F1", "F2", "F3", "F4",
        "HOME", "END", "PGUP", "PGDN", "INSERT", "DELETE",
    ];
    let mut duzeltilen = 0;
    let mut gorulen: std::collections::HashSet<String> = std::collections::HashSet::new();
    for i in 0..d.tuslar.len() {
        let k = d.tuslar[i].clone();
        if bos_mu(&k) {
            continue;
        }
        if !gorulen.insert(k) {
            let varsayilan = TUSLAR.get(i).map(|t| t.1).unwrap_or("");
            let kullaniliyor = |aday: &str, liste: &[String]| -> bool {
                !aday.is_empty() && liste.iter().any(|x| x == aday)
            };
            let yeni = if !varsayilan.is_empty() && !kullaniliyor(varsayilan, &d.tuslar) {
                varsayilan.to_string()
            } else {
                YEDEKLER
                    .iter()
                    .copied()
                    .find(|a| !kullaniliyor(a, &d.tuslar))
                    .unwrap_or("")
                    .to_string()
            };
            d.tuslar[i] = yeni.clone();
            if !yeni.is_empty() {
                gorulen.insert(yeni);
            }
            duzeltilen += 1;
        }
    }
    duzeltilen
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn dilih_atamasi_okunur_gosterilir_bos_olan_cakismaz() {
        assert_eq!(gorunen("A | HELD"), "A");
        assert_eq!(gorunen("| HELD"), "—");
        assert_eq!(gorunen(""), "—");
        assert_eq!(gorunen("CTRL, C | TAP"), "Ctrl / C");
        assert!(bos_mu("| HELD") && bos_mu("  ") && !bos_mu("W"));
        // atanmamış iki satır ("| HELD") çakışma sayılmaz; gerçek aynı atama sayılır
        let mut d = Duzen::default();
        d.tuslar[0] = "| HELD".into();
        d.tuslar[1] = "| HELD".into();
        assert_eq!(cakisma(&d), None);
        assert_eq!(cakisma_duzelt(&mut d), 0);
        d.tuslar[2] = "Q | HELD".into();
        d.tuslar[3] = "Q | HELD".into();
        assert_eq!(cakisma(&d), Some((2, 3)));
    }

    #[test]
    fn dilih_bolumlu_controls_bozulmaz_yalniz_degisen_satir_yazilir() {
        let d = std::env::temp_dir().join(format!("rampa-tus-dilih-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("bin")).unwrap();
        fs::write(d.join("larp-launcher.exe"), b"MZ").unwrap();
        // dosya yoksa düz biçimde yeni dosya açılmaz (dilih yerleşik düzenini kullanır)
        yaz(&d, &Duzen::default()).unwrap();
        assert!(!d.join("controls.ini").exists());
        // larp-dilih 1.2.4.2 controls.ini'sinden kesit
        let ilk = "# larp-dilih's keyboard and mouse\r\npreset = 6\r\n\r\n[mouse]\r\nsensitivity = 1\r\ninvert_y = 0\r\n\r\n[general]\r\nmap = M | held\r\nlook_behind = Mouse3 | held\r\nlook_up =  | held\r\n\r\n[foot]\r\nmove_left = A | held\r\njump = Space | held\r\ncrouch = Ctrl, C | tap\r\n\r\n[vehicle]\r\nlook_behind = C, Mouse3 | held\r\n\r\n[swim]\r\nmove_left = A | held\r\n";
        fs::write(d.join("controls.ini"), ilk).unwrap();
        let mut duz = oku(&d);
        assert_eq!(duz.hassasiyet, 1.0);
        assert_eq!(duz.tuslar[tus_idx("look_behind").unwrap()], "MOUSE3 | HELD", "ilk geçen ([general])");
        // hiçbir şey değişmediyse dosyaya dokunulmaz (eski düz yazıcı hassasiyeti 3'e çekip satırları siliyordu)
        yaz(&d, &duz).unwrap();
        assert_eq!(fs::read_to_string(d.join("controls.ini")).unwrap(), ilk);
        assert!(!d.join("controls.ini.rampa-yedek").exists());
        // oyuncu Rampa'da "Sola"yı Z, "Eğil"i Ctrl yaptı: yalnız [foot] satırları, "| nasıl" korunur
        duz.tuslar[tus_idx("move_left").unwrap()] = "Z".into();
        duz.tuslar[tus_idx("crouch").unwrap()] = "CTRL".into();
        yaz(&d, &duz).unwrap();
        let m = fs::read_to_string(d.join("controls.ini")).unwrap();
        assert!(m.contains("[foot]\r\nmove_left = Z | held\r\n"), "{m}");
        assert!(m.contains("crouch = Ctrl | tap"), "{m}");
        assert!(m.contains("[swim]\r\nmove_left = A | held"), "diğer bölüm aynı kalır");
        assert!(m.contains("[vehicle]\r\nlook_behind = C, Mouse3 | held"), "aynı adlı satır silinmez");
        assert!(m.contains("sensitivity = 1\r\n") && m.contains("look_up =  | held"));
        assert!(!m.contains("move_up") && !m.contains("keyboard_driving") && !m.contains("wheel_invert"), "eksik anahtar eklenmez");
        assert_eq!(fs::read_to_string(d.join("controls.ini.rampa-yedek")).unwrap(), ilk);
        // dilih'in tanımadığı tuş yazılmaz; hassasiyet değişirse [mouse]'ta
        duz.tuslar[tus_idx("jump").unwrap()] = "INSERT".into();
        duz.hassasiyet = 1.5;
        yaz(&d, &duz).unwrap();
        let m = fs::read_to_string(d.join("controls.ini")).unwrap();
        assert!(m.contains("jump = Space | held") && m.contains("[mouse]\r\nsensitivity = 1.5\r\n"), "{m}");
        assert_eq!(dilih_tus("mouse3").as_deref(), Some("Mouse3"));
        assert_eq!(dilih_tus("F12").as_deref(), Some("F12"));
        assert_eq!(dilih_tus("PGUP"), None);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn klavye_surus_larp_124_classic_varsayilaninda_acik() {
        let d = std::env::temp_dir().join(format!("rampa-tus-surus-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        // eski larp (1.2.3, Modern varsayılan): satır yoksa kapalı
        fs::write(d.join("BUILD.txt"), "larp v1.2.3 [Windows NVIDIA / Stable] - main x - y
").unwrap();
        assert!(!oku(&d).klavye_surus);
        // 1.2.4: satır yoksa Classic PC → açık; açık hâliyle yazınca satır eklenmez (larp'ın varsayılanı)
        fs::write(d.join("BUILD.txt"), "LARP v1.2.4 [Windows NVIDIA / Stable] - main x - y
").unwrap();
        let mut t = oku(&d);
        assert!(t.klavye_surus);
        yaz(&d, &t).unwrap();
        assert!(!fs::read_to_string(d.join("controls.ini")).unwrap().contains("keyboard_driving"));
        // kapatınca yazılır
        t.klavye_surus = false;
        yaz(&d, &t).unwrap();
        assert!(fs::read_to_string(d.join("controls.ini")).unwrap().contains("keyboard_driving = 0"));
        assert!(!oku(&d).klavye_surus);
        // Modern düzende satır yoksa kapalı
        fs::write(d.join("controls.ini"), "profile = modern
").unwrap();
        assert!(!oku(&d).klavye_surus);
        let _ = fs::remove_dir_all(&d);
    }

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
        assert!(m.contains("sensitivity = 1.25\r\n") && m.contains("move_up = I\r\n"));
        assert!(!m.contains("aim_key") && !m.contains("look_") && !m.contains("keyboard_driving"), "varsayılan tuş yazılmaz:\n{m}");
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
        assert!(m.contains("move_up = I\r\n") && !m.contains("dpad_right"));
        assert!(m.find("profile").unwrap() < m.find("move_up").unwrap(), "yerinde güncellenir");
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn eski_rampa_tam_listesi_temizlenir_profil_kalir() {
        let d = std::env::temp_dir().join(format!("rampa-tus-temiz-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        // eski Rampa: profile = modern + 29 tuşun hepsi (look_* dahil)
        let mut eski = String::from("sensitivity = 3.00\nvehicle_auto_center = 0\nprofile = modern\n");
        for t in TUSLAR {
            eski += &format!("{} = {}\n", t.0, t.1);
        }
        eski += "look_up = U\n";
        fs::write(d.join("controls.ini"), &eski).unwrap();
        let mut y = oku(&d);
        assert!(!y.arac_ortala);
        y.klavye_surus = true;
        yaz(&d, &y).unwrap();
        let m = fs::read_to_string(d.join("controls.ini")).unwrap();
        assert!(m.contains("profile = modern") && m.contains("keyboard_driving = 1") && m.contains("vehicle_auto_center = 0"));
        assert!(!m.contains("move_up") && !m.contains("look_left") && !m.contains("menu ="), "varsayılan tuşlar kalktı:\n{m}");
        assert!(m.contains("look_up = U"), "elle yazılmış Gimzzy tuşu korunur");
        assert!(oku(&d).klavye_surus);
        // kapatınca satır 0 olur (dosyada vardı)
        y.klavye_surus = false;
        yaz(&d, &y).unwrap();
        assert!(fs::read_to_string(d.join("controls.ini")).unwrap().contains("keyboard_driving = 0"));
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn gimzzy_bindings_oku_yaz_ve_sag_ok_koruma() {
        let d = std::env::temp_dir().join(format!("rampa-tus-gimzzy-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("bin")).unwrap();
        let stok = "\
# Gimzzy bindings
MoveUp = W
MoveLeft = A
MoveDown = S
MoveRight = D
RT = Mouse1
LT = Mouse2
Sprint = Shift
SprintMode = tap
X = Space
Y = F
B = R
RB = Q
LB = Tab, WheelUp, WheelDown
LS = Ctrl, C
RS = Mouse3
DpadRight = E
DpadLeft = G, Left
DpadUp = Up
DpadDown = Down
View = V
Menu = Esc
A = Enter
B = Backspace
Sensitivity = 0.045
NativeAim = 1
InvertY = 0
MenuMouse = 0
";
        fs::write(d.join("bin").join("bindings.ini"), stok).unwrap();
        assert!(gimzzy_eksik_baglar_var(&d), "stok Gimzzy dosyasında LookLeft/Sağ ok eksik olmalı");
        let mut o = oku(&d);
        assert_eq!(o.hassasiyet, 3.0);
        assert_eq!(o.tuslar[tus_idx("move_right").unwrap()], "D");
        assert_eq!(o.tuslar[tus_idx("interact").unwrap()], "E");
        assert_eq!(o.tuslar[tus_idx("dpad_right").unwrap()], "RIGHT");
        assert_eq!(o.tuslar[tus_idx("look_left").unwrap()], "J");

        // Kullanıcı sağa gitme ve yön sağ tuşunu değiştiriyor
        o.tuslar[tus_idx("move_right").unwrap()] = "L".into();
        o.tuslar[tus_idx("dpad_right").unwrap()] = "RIGHT".into();
        o.tuslar[tus_idx("look_left").unwrap()] = "J".into();
        o.y_ters = true;
        yaz(&d, &o).unwrap();
        gimzzy_native_aim_yaz(&d, false).unwrap();

        assert!(!gimzzy_eksik_baglar_var(&d), "yazdıktan sonra eksik bağ kalmamalı");
        assert!(d.join("bin").join("bindings.ini.rampa-yedek").exists());
        let m = fs::read_to_string(d.join("bin").join("bindings.ini")).unwrap();
        assert!(m.contains("MoveRight = L\r\n"), "MoveRight güncellenmeli:\n{m}");
        assert!(m.contains("DpadRight = E, Right\r\n"), "DpadRight hem E hem Right olmalı:\n{m}");
        assert!(m.contains("LookUp = I\r\n") && m.contains("LookDown = K\r\n") && m.contains("LookLeft = J\r\n") && m.contains("LookRight = L\r\n"), "Sağ çubuk bağları yazılmalı:\n{m}");
        assert!(m.contains("DpadLeft = G, Left\r\n"), "G korunmalı:\n{m}");
        assert!(m.contains("LB = Tab, WheelUp, WheelDown\r\n"), "tekerlek korunmalı:\n{m}");
        assert!(m.contains("LS = Ctrl, C\r\n"), "LS C korunmalı:\n{m}");
        assert!(m.contains("B = R, Backspace\r\n"), "çift B satırı tek satırda birleşmeli:\n{m}");
        assert_eq!(m.matches("\nB = ").count(), 1);
        assert!(m.contains("RT = Mouse1\r\n") && m.contains("LT = Mouse2\r\n") && m.contains("RS = Mouse3\r\n"));
        assert!(m.contains("SprintMode = tap\r\n") && m.contains("MenuMouse = 0\r\n"));
        assert!(m.contains("NativeAim = 0\r\n") && m.contains("InvertY = 1\r\n"));
        assert!(m.contains("Sensitivity = 0.045\r\n"), "hassasiyet ölçeği korunmalı:\n{m}");

        let tekrar = oku(&d);
        assert_eq!(tekrar.tuslar[tus_idx("move_right").unwrap()], "L");
        assert_eq!(tekrar.tuslar[tus_idx("dpad_right").unwrap()], "RIGHT");
        assert_eq!(tekrar.y_ters, true);
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn tus_adlari_ve_cakisma() {
        assert_eq!(tus_adi("w").as_deref(), Some("W"));
        assert_eq!(tus_adi("ı").as_deref(), Some("I"));
        assert_eq!(tus_adi("İ").as_deref(), Some("I"));
        assert_eq!(tus_adi("\u{10}").as_deref(), Some("SHIFT"));
        assert_eq!(tus_adi("\u{15}").as_deref(), Some("RSHIFT"));
        assert_eq!(tus_adi("\u{16}").as_deref(), Some("RCTRL"));
        assert_eq!(tus_adi("\u{13}").as_deref(), Some("RALT"));
        assert_eq!(tus_adi("\u{7f}").as_deref(), Some("DELETE"));
        assert_eq!(tus_adi("\u{F700}").as_deref(), Some("UP"));
        assert_eq!(tus_adi("\u{F703}").as_deref(), Some("RIGHT"));
        assert_eq!(tus_adi("\u{F708}").as_deref(), Some("F5"));
        assert_eq!(tus_adi("ş"), None);
        assert_eq!(tus_adi("ab"), None);
        let mut d = Duzen::default();
        assert_eq!(cakisma(&d), None, "larp varsayılanında çakışma yok");
        d.tuslar[1] = "W".into();
        assert_eq!(cakisma(&d), Some((0, 1)));
        let n = cakisma_duzelt(&mut d);
        assert_eq!(n, 1);
        assert_eq!(cakisma(&d), None, "otomatik düzeltme sonrası çakışma kalmaz");
        assert_eq!(d.tuslar[1], "S", "boşsa kendi varsayılanına döner");
        // Varsayılanı da doluysa güvenli yedek tuş alır
        d.tuslar[0] = "S".into();
        d.tuslar[1] = "S".into();
        assert_eq!(cakisma_duzelt(&mut d), 1);
        assert_eq!(cakisma(&d), None);
    }

    #[test]
    fn kontrol_modu_klavyede_mnk_kolda_kalkar() {
        let d = std::env::temp_dir().join(format!("rampa-kontrol-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let ayar = d.join("7952987A").join("settings.ini");
        let menu = ayar.with_file_name("menu_style.ini");
        assert!(kontrol_modu_yaz(&ayar, false, false).unwrap());
        assert!(fs::read_to_string(&menu).unwrap().contains("controls = mnk"));
        assert!(!kontrol_modu_yaz(&ayar, false, false).unwrap(), "ikinci kez değişmez");
        fs::write(&menu, "prompts = keys\r\ncontrols = mnk\r\n").unwrap();
        assert!(kontrol_modu_yaz(&ayar, true, false).unwrap());
        let m = fs::read_to_string(&menu).unwrap();
        assert!(m.contains("prompts = keys") && !m.contains("controls"), "kolda Rampa'nın mnk'si kalkar: {m}");
        fs::write(&menu, "controls = pad\r\n").unwrap();
        assert!(!kontrol_modu_yaz(&ayar, false, false).unwrap(), "kullanıcının F10 seçimi korunur");
        // "İkisi birden": auto açıkça yazılır (satırı silmek gamepad'i susturuyordu)
        fs::write(&menu, "prompts = keys\r\ncontrols = mnk\r\n").unwrap();
        assert!(kontrol_modu_yaz(&ayar, false, true).unwrap());
        let m = fs::read_to_string(&menu).unwrap();
        assert!(m.contains("prompts = keys") && m.contains("controls = auto") && !m.contains("mnk"), "{m}");
        assert!(!kontrol_modu_yaz(&ayar, false, true).unwrap(), "auto zaten yazılı");
        fs::write(&menu, "controls = pad\r\n").unwrap();
        assert!(kontrol_modu_yaz(&ayar, false, true).unwrap());
        assert!(fs::read_to_string(&menu).unwrap().contains("controls = auto"));
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn gimzzy_v4_bindings_korunur_ve_bozulmus_olan_onarilir() {
        let d = std::env::temp_dir().join(format!("rampa-tus-v4-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("bin")).unwrap();
        let stok_v4 = "\
# Darner's keys
MoveUp = W
MoveLeft = A
MoveDown = S
MoveRight = D
LookUp = I
LookDown = K
LookLeft = J
LookRight = L
RT = Mouse1
LT = Mouse2
A = Shift, Enter
B = R, Backspace
X = Space
Y = F
LB = Tab
RB = Q
LS = Ctrl
RS = Mouse3
Menu = Esc
View = V
DpadUp = Up
DpadDown = Down
DpadLeft = Left
DpadRight = Right
Sensitivity = 0.045
NativeAim = 1
InvertY = 0
MenuMouse = 0
";
        let by = d.join("bin").join("bindings.ini");
        fs::write(&by, stok_v4).unwrap();
        assert!(!gimzzy_eksik_baglar_var(&d), "stok Gimzzy V4 dosyası tamdır, gereksiz yere yazılmaz");
        let o = oku(&d);
        assert_eq!(cakisma(&o), None, "V4 stok düzeninde çakışma olmamalı");
        assert_eq!(o.tuslar[tus_idx("sprint").unwrap()], "SHIFT");
        assert_eq!(o.tuslar[tus_idx("confirm").unwrap()], "ENTER");
        assert_eq!(o.tuslar[tus_idx("dpad_right").unwrap()], "RIGHT");
        yaz(&d, &o).unwrap();
        let m = fs::read_to_string(&by).unwrap();
        assert!(m.contains("A = Shift, Enter\r\n"), "A = Shift, Enter korunmalı:\n{m}");
        assert!(m.contains("DpadRight = Right\r\n"), "DpadRight = Right korunmalı:\n{m}");
        assert!(!m.contains("Sprint ="), "V4'te kullanılmayan Sprint satırı yazılmamalı:\n{m}");

        // Eski Rampa (v0.6.6) tarafından bozulmuş V4 dosyası: A = Shift, sona Sprint = Shift eklenmiş
        let bozuk = stok_v4.replace("A = Shift, Enter", "A = Shift") + "Sprint = Shift\n";
        fs::write(&by, &bozuk).unwrap();
        assert!(gimzzy_eksik_baglar_var(&d), "Enter kayıp V4 dosyası onarım için yakalanmalı");
        let o2 = oku(&d);
        assert_eq!(cakisma(&o2), None, "onarım okumasında çakışma olmamalı");
        assert_eq!(o2.tuslar[tus_idx("sprint").unwrap()], "SHIFT");
        assert_eq!(o2.tuslar[tus_idx("confirm").unwrap()], "ENTER");
        yaz(&d, &o2).unwrap();
        let m2 = fs::read_to_string(&by).unwrap();
        assert!(m2.contains("A = Shift, Enter\r\n"), "Enter geri gelmeli:\n{m2}");
        assert!(!m2.contains("Sprint ="), "artık Sprint satırı silinmeli:\n{m2}");
        let _ = fs::remove_dir_all(d);
    }
}
