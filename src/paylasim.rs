//! Paylaşım profili: grafik ayarları + oyun tercihleri + tuşlar + katalog modları.
//!
//! Tek satır kod (`RAMPA2:...`) JSON'u zlib ile sıkıştırıp Base64URL'e çevirir; QR aynı kodu taşır.
//! Kod yalnızca izinli anahtarları taşır: yol, kayıt, `ozel_exe`, indirme klasörü, tema gibi şeyler yoktur.
//! İçe aktarma önce diff üretir; hiçbir şey kullanıcı onayı olmadan yazılmaz.

use crate::ayar::{Ayar, Port};
use crate::grafik;
use crate::larp::Paket;
use crate::modlar;
use crate::tablo;
use crate::tus;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::{Read, Write};

pub const ONEK: &str = "RAMPA2:";
const MAX_SIKIS: usize = 65_536;
const MAX_JSON: usize = 262_144;
const MAX_MOD: usize = 100;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Meta {
    #[serde(default)]
    pub ad: String,
    #[serde(default)]
    pub port: String,
    #[serde(default)]
    pub port_surum: String,
    #[serde(default)]
    pub rampa: String,
    #[serde(default)]
    pub tarih: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Grafik {
    #[serde(default)]
    pub x: bool,
    #[serde(default)]
    pub s: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Oyun {
    #[serde(default)]
    pub giris: Option<String>,
    #[serde(default)]
    pub istem: Option<String>,
    #[serde(default)]
    pub fare: Option<String>,
    #[serde(default)]
    pub intro: Option<bool>,
    #[serde(default)]
    pub konsol: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Tus {
    #[serde(default)]
    pub hassasiyet: Option<f32>,
    #[serde(default)]
    pub y_ters: Option<bool>,
    #[serde(default)]
    pub tekerlek_ters: Option<bool>,
    #[serde(default)]
    pub arac_ortala: Option<bool>,
    #[serde(default)]
    pub klavye_surus: Option<bool>,
    #[serde(default)]
    pub tuslar: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ModKaydi {
    pub id: String,
    #[serde(default)]
    pub surum: String,
    #[serde(default)]
    pub acik: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Profil {
    pub v: u8,
    #[serde(default)]
    pub meta: Meta,
    #[serde(default)]
    pub grafik: Option<Grafik>,
    #[serde(default)]
    pub oyun: Option<Oyun>,
    #[serde(default)]
    pub tus: Option<Tus>,
    #[serde(default)]
    pub modlar: Vec<ModKaydi>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Kapsam {
    pub grafik: bool,
    pub oyun: bool,
    pub tus: bool,
    pub modlar: bool,
}

/// Diff satırı. `tur`: 0 grafik, 1 oyun, 2 tuş, 3 mod, 4 bölüm başlığı.
#[derive(Clone, Debug, Default)]
pub struct Fark {
    pub tur: i32,
    pub baslik: bool,
    pub ad: String,
    pub mevcut: String,
    pub profil: String,
    pub durum: String,
    pub anahtar: String,
    pub mod_id: String,
    pub ham: String,
    pub mod_acik: Option<bool>,
    pub secilebilir: bool,
    pub secili: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Uygulama {
    pub grafik: usize,
    pub oyun: usize,
    pub tus: usize,
    pub mods: usize,
}

fn en() -> bool {
    crate::dil::en()
}

fn simdi() -> String {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_default()
}

pub fn port_turu(p: &Paket, a: &Ayar) -> &'static str {
    if a.port == Port::Ozel {
        "ozel"
    } else if p.vodka() {
        "vodka"
    } else if p.dilih() {
        "dilih"
    } else if p.sas_cnf() {
        "sas"
    } else if p.gimzzy() {
        "gimzzy"
    } else {
        "larp"
    }
}

fn giris_ham(a: &Ayar) -> &'static str {
    if a.karma {
        "both"
    } else if a.kol {
        "pad"
    } else {
        "mnk"
    }
}

fn giris_adi(v: &str) -> String {
    match (v, en()) {
        ("pad", false) => "Kol".into(),
        ("pad", true) => "Controller".into(),
        ("both", false) => "İkisi birden".into(),
        ("both", true) => "Both".into(),
        ("mnk", false) => "Klavye + fare".into(),
        _ => "Keyboard + mouse".into(),
    }
}

fn istem_adi(v: &str) -> String {
    match (v, en()) {
        ("keys", false) => "Klavye".into(),
        ("keys", true) => "Keyboard".into(),
        ("xbox", _) => "Xbox".into(),
        ("playstation", _) => "PlayStation".into(),
        ("auto", false) => "Otomatik".into(),
        ("auto", true) => "Auto".into(),
        _ => v.into(),
    }
}

fn fare_adi(v: &str) -> String {
    match (v, en()) {
        ("direct", false) => "1:1".into(),
        ("direct", true) => "1:1".into(),
        ("stick", false) => "Çubuk".into(),
        ("stick", true) => "Stick".into(),
        _ => v.into(),
    }
}

fn konsol_adi(v: &str) -> String {
    match (v, en()) {
        ("series_x", _) => "Series X".into(),
        ("series_s", _) => "Series S".into(),
        _ => v.into(),
    }
}

fn evet_adi(v: bool) -> String {
    if v {
        if en() { "On".into() } else { "Açık".into() }
    } else if en() {
        "Off".into()
    } else {
        "Kapalı".into()
    }
}

/// Geçerli paketten paylaşım profilini toplar.
pub fn topla(p: &Paket, a: &Ayar, ad: &str, kapsam: Kapsam) -> Result<Profil, String> {
    let mut profil = Profil {
        v: 2,
        meta: Meta {
            ad: ad.trim().chars().take(40).collect(),
            port: port_turu(p, a).into(),
            port_surum: p.surum(),
            rampa: env!("CARGO_PKG_VERSION").into(),
            tarih: simdi(),
        },
        ..Default::default()
    };

    if kapsam.grafik {
        let dosya = p.ayar_dosyasi();
        let mut s = BTreeMap::new();
        for t in tablo::TUM {
            let v = grafik::deger(&dosya, t.anahtar);
            if !v.is_empty() && v != "default" {
                s.insert(t.anahtar.to_string(), v);
            }
        }
        profil.grafik = Some(Grafik { x: a.series_x, s });
    }

    if kapsam.oyun {
        profil.oyun = Some(Oyun {
            giris: Some(giris_ham(a).into()),
            istem: Some(a.istem.clone()),
            fare: Some(if a.fare_1e1 { "direct" } else { "stick" }.into()),
            intro: Some(a.intro),
            konsol: Some(if a.series_x { "series_x" } else { "series_s" }.into()),
        });
    }

    if kapsam.tus {
        let d = tus::oku(&p.dir);
        let mut tuslar = BTreeMap::new();
        for (i, t) in tus::TUSLAR.iter().enumerate() {
            if let Some(v) = d.tuslar.get(i).filter(|v| !v.is_empty()) {
                tuslar.insert(t.0.to_string(), v.clone());
            }
        }
        profil.tus = Some(Tus {
            hassasiyet: Some(d.hassasiyet),
            y_ters: Some(d.y_ters),
            tekerlek_ters: Some(d.tekerlek_ters),
            arac_ortala: Some(d.arac_ortala),
            klavye_surus: Some(d.klavye_surus),
            tuslar,
        });
    }

    if kapsam.modlar {
        if let Some(h) = modlar::hedef_bul(Some(p), a) {
            for t in modlar::KATALOG {
                let d = modlar::durum(t, &h);
                if d.kurulu && !d.paketin {
                    profil.modlar.push(ModKaydi {
                        id: t.id.to_string(),
                        surum: d.surum,
                        acik: !d.pasif,
                    });
                }
            }
        }
    }

    Ok(profil)
}

/// Profili `RAMPA2:` koduna çevirir.
pub fn kod_yaz(profil: &Profil) -> Result<String, String> {
    let json = serde_json::to_vec(profil).map_err(|e| e.to_string())?;
    let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    enc.write_all(&json).map_err(|e| e.to_string())?;
    let sikis = enc.finish().map_err(|e| e.to_string())?;
    Ok(format!("{ONEK}{}", grafik::b64_kodla(&sikis)))
}

/// `RAMPA2:` kodunu çözer ve izinli alanları doğrular.
pub fn kod_oku(ham: &str) -> Result<Profil, String> {
    let temiz = ham.trim().trim_matches('`').trim();
    let buyuk = temiz.to_ascii_uppercase();
    if !buyuk.contains(ONEK) {
        if buyuk.contains("RAMPA1:") {
            return Err(if en() {
                "RAMPA1 is the old graphics-only code; apply it from the Graphics page, not here.".into()
            } else {
                "RAMPA1 eski, yalnızca grafik kodu; Grafik sayfasından uygula.".into()
            });
        }
        return Err(if en() {
            "No valid RAMPA2:... profile code found.".into()
        } else {
            "Geçerli bir RAMPA2:... profil kodu yok.".into()
        });
    }
    let i = buyuk.find(ONEK).ok_or_else(|| "Kod öneki okunamadı.".to_string())?;
    let govde: String = temiz[i + ONEK.len()..]
        .chars()
        .filter(|c| !c.is_whitespace())
        .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '+' | '/' | '='))
        .take(MAX_SIKIS * 2)
        .collect();
    if govde.len() >= MAX_SIKIS * 2 {
        return Err(if en() {
            "Invalid profile code (too large).".into()
        } else {
            "Profil kodu geçersiz (çok büyük).".into()
        });
    }
    let sikis = grafik::b64_coz(&govde).ok_or_else(|| {
        if en() {
            "The profile code is corrupted (it may be truncated).".to_string()
        } else {
            "Profil kodu bozuk (eksik kopyalanmış olabilir).".to_string()
        }
    })?;
    if sikis.len() > MAX_SIKIS {
        return Err(if en() {
            "Invalid profile code (too large).".into()
        } else {
            "Profil kodu geçersiz (çok büyük).".into()
        });
    }
    let mut dec = flate2::read::ZlibDecoder::new(&sikis[..]);
    let mut json = Vec::new();
    dec.by_ref()
        .take((MAX_JSON + 1) as u64)
        .read_to_end(&mut json)
        .map_err(|_| {
            if en() {
                "Could not unpack the profile code.".to_string()
            } else {
                "Profil kodu açılamadı.".to_string()
            }
        })?;
    if json.len() > MAX_JSON {
        return Err(if en() {
            "Invalid profile code (too large).".into()
        } else {
            "Profil kodu geçersiz (çok büyük).".into()
        });
    }
    let mut profil: Profil = serde_json::from_slice(&json).map_err(|_| {
        if en() {
            "Could not parse the profile code.".to_string()
        } else {
            "Profil kodu okunamadı.".to_string()
        }
    })?;
    if profil.v != 2 {
        return Err(if en() {
            "This profile code is from a different/newer Rampa version.".into()
        } else {
            "Bu profil kodu farklı/daha yeni bir Rampa sürümünden.".into()
        });
    }
    dogrula(&mut profil);
    Ok(profil)
}

/// Güvenlik: yalnızca bilinen anahtarlar ve sınırlı metinler kalsın.
fn dogrula(p: &mut Profil) {
    p.meta.ad = p.meta.ad.chars().filter(|c| !c.is_control()).take(40).collect();
    p.meta.port = p.meta.port.chars().take(16).collect();
    p.meta.port_surum = p.meta.port_surum.chars().take(64).collect();
    p.meta.rampa = p.meta.rampa.chars().take(32).collect();
    p.meta.tarih = p.meta.tarih.chars().take(32).collect();

    if let Some(g) = &mut p.grafik {
        g.s.retain(|k, v| {
            let Some(t) = tablo::TUM.iter().find(|t| t.anahtar == k) else { return false };
            !v.is_empty() && v.len() <= 64 && tablo::degerler(t).iter().any(|d| d == v)
        });
        if g.s.len() > 500 {
            let keys: Vec<String> = g.s.keys().skip(500).cloned().collect();
            for k in keys {
                g.s.remove(&k);
            }
        }
    }

    if let Some(o) = &mut p.oyun {
        o.giris = o.giris.take().filter(|v| matches!(v.as_str(), "mnk" | "pad" | "both"));
        o.istem = o.istem.take().filter(|v| matches!(v.as_str(), "keys" | "auto" | "xbox" | "playstation"));
        o.fare = o.fare.take().filter(|v| matches!(v.as_str(), "direct" | "stick"));
        o.konsol = o.konsol.take().filter(|v| matches!(v.as_str(), "series_s" | "series_x"));
    }

    if let Some(t) = &mut p.tus {
        t.hassasiyet = t.hassasiyet.filter(|v| v.is_finite() && (0.1..=20.0).contains(v));
        t.tuslar.retain(|k, v| {
            tus::TUSLAR.iter().any(|x| x.0 == k) && !v.is_empty() && v.len() <= 32 && !v.chars().any(|c| c.is_control())
        });
        if t.tuslar.len() > tus::TUSLAR.len() {
            let keys: Vec<String> = t.tuslar.keys().skip(tus::TUSLAR.len()).cloned().collect();
            for k in keys {
                t.tuslar.remove(&k);
            }
        }
    }

    p.modlar.retain(|m| {
        !m.id.is_empty()
            && m.id.len() <= 64
            && m.surum.len() <= 64
            && m.id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
    });
    if p.modlar.len() > MAX_MOD {
        p.modlar.truncate(MAX_MOD);
    }
}

fn baslik(ad: &str) -> Fark {
    Fark {
        tur: 4,
        baslik: true,
        ad: ad.into(),
        ..Default::default()
    }
}

fn satir(tur: i32, ad: impl Into<String>, mevcut: impl Into<String>, profil: impl Into<String>, anahtar: impl Into<String>, ham: impl Into<String>) -> Fark {
    Fark {
        tur,
        ad: ad.into(),
        mevcut: mevcut.into(),
        profil: profil.into(),
        anahtar: anahtar.into(),
        ham: ham.into(),
        secilebilir: true,
        secili: true,
        ..Default::default()
    }
}

/// Profil ile mevcut ayarlar arasındaki farkı üretir.
pub fn diff(profil: &Profil, p: &Paket, a: &Ayar) -> Vec<Fark> {
    let mut v = Vec::new();

    if let Some(g) = &profil.grafik {
        let dosya = p.ayar_dosyasi();
        let mut rows = Vec::new();
        for (k, istenen) in &g.s {
            let Some(t) = tablo::TUM.iter().find(|t| t.anahtar == k) else { continue };
            let mevcut = grafik::deger(&dosya, k);
            if mevcut != *istenen {
                rows.push(satir(
                    0,
                    if en() { t.en } else { t.ad },
                    grafik::deger_adi(&mevcut),
                    grafik::deger_adi(istenen),
                    t.anahtar,
                    istenen.clone(),
                ));
            }
        }
        if !rows.is_empty() {
            v.push(baslik(if en() { "Graphics" } else { "Grafik" }));
            v.extend(rows);
        }
    }

    if let Some(o) = &profil.oyun {
        let mut rows = Vec::new();
        if let Some(g) = &o.giris {
            let m = giris_ham(a);
            if g != m {
                rows.push(satir(1, if en() { "Controls" } else { "Kontrol" }, giris_adi(m), giris_adi(g), "giris", g.clone()));
            }
        }
        if let Some(i) = &o.istem {
            if i != &a.istem {
                rows.push(satir(1, if en() { "Button prompts" } else { "Tuş simgeleri" }, istem_adi(&a.istem), istem_adi(i), "istem", i.clone()));
            }
        }
        if let Some(f) = &o.fare {
            let m = if a.fare_1e1 { "direct" } else { "stick" };
            if f != m {
                rows.push(satir(1, if en() { "Mouse camera" } else { "Fare kamerası" }, fare_adi(m), fare_adi(f), "fare", f.clone()));
            }
        }
        if let Some(i) = o.intro {
            if i != a.intro {
                rows.push(satir(1, "Intro", evet_adi(a.intro), evet_adi(i), "intro", i.to_string()));
            }
        }
        if let Some(k) = &o.konsol {
            let m = if a.series_x { "series_x" } else { "series_s" };
            if k != m {
                rows.push(satir(1, "Konsol / Console", konsol_adi(m), konsol_adi(k), "konsol", k.clone()));
            }
        }
        if !rows.is_empty() {
            v.push(baslik(if en() { "Gameplay" } else { "Oyun tercihleri" }));
            v.extend(rows);
        }
    }

    if let Some(t) = &profil.tus {
        let d = tus::oku(&p.dir);
        let mut rows = Vec::new();
        if let Some(h) = t.hassasiyet {
            if (h - d.hassasiyet).abs() > 0.001 {
                rows.push(satir(2, if en() { "Sensitivity" } else { "Hassasiyet" }, format!("{:.2}", d.hassasiyet), format!("{:.2}", h), "hassasiyet", h.to_string()));
            }
        }
        for (ad, mevcut, istenen, anahtar) in [
            ("Y ekseni ters", d.y_ters, t.y_ters, "y_ters"),
            ("Tekerlek ters", d.tekerlek_ters, t.tekerlek_ters, "tekerlek_ters"),
            ("Aracı ortala", d.arac_ortala, t.arac_ortala, "arac_ortala"),
            ("Klavye ile sürüş", d.klavye_surus, t.klavye_surus, "klavye_surus"),
        ] {
            if let Some(i) = istenen {
                if i != mevcut {
                    rows.push(satir(2, ad, evet_adi(mevcut), evet_adi(i), anahtar, i.to_string()));
                }
            }
        }
        for (i, x) in tus::TUSLAR.iter().enumerate() {
            let Some(istenen) = t.tuslar.get(x.0) else { continue };
            let mevcut = d.tuslar.get(i).cloned().unwrap_or_default();
            if &mevcut != istenen {
                rows.push(satir(2, if en() { x.3 } else { x.2 }, mevcut, istenen, x.0, istenen.clone()));
            }
        }
        if !rows.is_empty() {
            v.push(baslik(if en() { "Keys" } else { "Tuşlar" }));
            v.extend(rows);
        }
    }

    if !profil.modlar.is_empty() {
        let h = modlar::hedef_bul(Some(p), a);
        let mut rows = Vec::new();
        for m in &profil.modlar {
            let Some(t) = modlar::bul(&m.id) else {
                let mut f = Fark {
                    tur: 3,
                    ad: m.id.clone(),
                    mevcut: if en() { "not in catalog".into() } else { "katalogda yok".into() },
                    profil: m.surum.clone(),
                    durum: "bilinmeyen".into(),
                    mod_id: m.id.clone(),
                    ham: m.surum.clone(),
                    mod_acik: Some(m.acik),
                    secilebilir: false,
                    secili: false,
                    ..Default::default()
                };
                f.ad = m.id.clone();
                rows.push(f);
                continue;
            };
            let Some(h) = h.as_ref() else {
                rows.push(Fark {
                    tur: 3,
                    ad: t.ad.into(),
                    mevcut: if en() { "no mod target".into() } else { "mod hedefi yok".into() },
                    profil: m.surum.clone(),
                    durum: "uyumsuz".into(),
                    mod_id: m.id.clone(),
                    ham: m.surum.clone(),
                    mod_acik: Some(m.acik),
                    secilebilir: false,
                    secili: false,
                    ..Default::default()
                });
                continue;
            };
            let md = modlar::durum(t, h);
            if !md.cakisma.is_empty() {
                rows.push(Fark {
                    tur: 3,
                    ad: t.ad.into(),
                    mevcut: md.cakisma,
                    profil: m.surum.clone(),
                    durum: "uyumsuz".into(),
                    mod_id: m.id.clone(),
                    ham: m.surum.clone(),
                    mod_acik: Some(m.acik),
                    secilebilir: false,
                    secili: false,
                    ..Default::default()
                });
                continue;
            }
            if !md.kurulu {
                rows.push(Fark {
                    tur: 3,
                    ad: t.ad.into(),
                    mevcut: if en() { "not installed".into() } else { "kurulu değil".into() },
                    profil: format!("{} · {}", m.surum, evet_adi(m.acik)),
                    durum: "eksik".into(),
                    mod_id: m.id.clone(),
                    ham: m.surum.clone(),
                    mod_acik: Some(m.acik),
                    secilebilir: true,
                    secili: true,
                    ..Default::default()
                });
            } else if md.pasif != m.acik {
                // durum aynı (pasif=false + açık=true, pasif=true + açık=false); yalnızca sürüm farkı bilgisi
                if md.surum != m.surum {
                    rows.push(Fark {
                        tur: 3,
                        ad: t.ad.into(),
                        mevcut: md.surum,
                        profil: m.surum.clone(),
                        durum: "surum".into(),
                        mod_id: m.id.clone(),
                        ham: m.surum.clone(),
                        mod_acik: Some(m.acik),
                        secilebilir: false,
                        secili: false,
                        ..Default::default()
                    });
                }
            } else {
                rows.push(Fark {
                    tur: 3,
                    ad: t.ad.into(),
                    mevcut: format!("{} · {}", md.surum, evet_adi(!md.pasif)),
                    profil: format!("{} · {}", m.surum, evet_adi(m.acik)),
                    durum: if md.surum != m.surum { "durum+surum".into() } else { "durum".into() },
                    mod_id: m.id.clone(),
                    ham: m.surum.clone(),
                    mod_acik: Some(m.acik),
                    secilebilir: true,
                    secili: true,
                    ..Default::default()
                });
            }
        }
        if !rows.is_empty() {
            v.push(baslik(if en() { "Mods" } else { "Modlar" }));
            v.extend(rows);
        }
    }

    v
}

/// Seçili satırları uygular: grafik/oyun/tuşlar + kurulu modların aç/kapa durumu.
/// Eksik modlar burada kurulmaz; `eksikler` + "Eksikleri kur" kullanılır.
pub fn uygula(_profil: &Profil, fark: &[Fark], p: &Paket, a: &mut Ayar) -> Result<Uygulama, String> {
    let mut sonuc = Uygulama::default();

    let mut ciftler: Vec<(&str, &str, String)> = Vec::new();
    for f in fark.iter().filter(|f| f.secili && f.tur == 0) {
        let Some(t) = tablo::TUM.iter().find(|t| t.anahtar == f.anahtar) else { continue };
        if !tablo::degerler(t).iter().any(|d| d == &f.ham) {
            continue;
        }
        ciftler.push((t.bolum, t.anahtar, f.ham.clone()));
    }
    if !ciftler.is_empty() {
        grafik::yaz(&p.ayar_dosyasi(), &ciftler).map_err(|e| {
            if en() {
                format!("Could not write settings.ini: {e}")
            } else {
                format!("settings.ini yazılamadı: {e}")
            }
        })?;
        sonuc.grafik = ciftler.len();
    }

    let mut oyun = false;
    for f in fark.iter().filter(|f| f.secili && f.tur == 1) {
        match f.anahtar.as_str() {
            "giris" => {
                a.kol = f.ham == "pad";
                a.karma = f.ham == "both";
                oyun = true;
            }
            "istem" if matches!(f.ham.as_str(), "keys" | "auto" | "xbox" | "playstation") => {
                a.istem = f.ham.clone();
                oyun = true;
            }
            "fare" => {
                a.fare_1e1 = f.ham == "direct";
                oyun = true;
            }
            "intro" => {
                a.intro = f.ham == "true";
                oyun = true;
            }
            "konsol" => {
                a.series_x = f.ham == "series_x";
                oyun = true;
            }
            _ => {}
        }
    }
    if oyun {
        a.yaz();
        sonuc.oyun = fark.iter().filter(|f| f.secili && f.tur == 1).count();
    }

    let mut d = tus::oku(&p.dir);
    let mut tus_var = false;
    for f in fark.iter().filter(|f| f.secili && f.tur == 2) {
        match f.anahtar.as_str() {
            "hassasiyet" => {
                if let Ok(v) = f.ham.parse::<f32>() {
                    if v.is_finite() && (0.1..=20.0).contains(&v) {
                        d.hassasiyet = v;
                        tus_var = true;
                    }
                }
            }
            "y_ters" => { d.y_ters = f.ham == "true"; tus_var = true; }
            "tekerlek_ters" => { d.tekerlek_ters = f.ham == "true"; tus_var = true; }
            "arac_ortala" => { d.arac_ortala = f.ham == "true"; tus_var = true; }
            "klavye_surus" => { d.klavye_surus = f.ham == "true"; tus_var = true; }
            k => {
                if let Some(i) = tus::TUSLAR.iter().position(|t| t.0 == k) {
                    if !f.ham.is_empty() && f.ham.len() <= 32 && i < d.tuslar.len() {
                        d.tuslar[i] = f.ham.clone();
                        tus_var = true;
                    }
                }
            }
        }
    }
    if tus_var {
        if let Some((a1, a2)) = tus::cakisma(&d) {
            return Err(if en() {
                format!("Key conflict: {} and {} use the same key. Uncheck one of them.", tus::TUSLAR[a1].3, tus::TUSLAR[a2].3)
            } else {
                format!("Tuş çakışması: {} ve {} aynı tuşu kullanıyor. Birinin işaretini kaldır.", tus::TUSLAR[a1].2, tus::TUSLAR[a2].2)
            });
        }
        tus::yaz(&p.dir, &d).map_err(|e| {
            if en() {
                format!("Could not write controls.ini/bindings.ini: {e}")
            } else {
                format!("controls.ini/bindings.ini yazılamadı: {e}")
            }
        })?;
        sonuc.tus = fark.iter().filter(|f| f.secili && f.tur == 2).count();
    }

    if let Some(h) = modlar::hedef_bul(Some(p), a) {
        for f in fark.iter().filter(|f| f.secili && f.tur == 3 && f.durum != "eksik") {
            let Some(t) = modlar::bul(&f.mod_id) else { continue };
            let Some(acik) = f.mod_acik else { continue };
            if modlar::durum(t, &h).paketin {
                continue;
            }
            if let Err(e) = modlar::ac_kapa(t, &h, acik) {
                return Err(if en() {
                    format!("Could not change {}: {e}", t.ad)
                } else {
                    format!("{} aç/kapa değiştirilemedi: {e}", t.ad)
                });
            }
            sonuc.mods += 1;
        }
    }

    Ok(sonuc)
}

/// Seçili ve eksik katalog modlarının kimlikleri.
pub fn eksikler(fark: &[Fark]) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for f in fark.iter().filter(|f| f.secili && f.tur == 3 && f.durum == "eksik") {
        if !f.mod_id.is_empty() && !v.contains(&f.mod_id) {
            v.push(f.mod_id.clone());
        }
    }
    v
}

/// Profil kodunun kısa özeti (modal başlığı için).
pub fn ozet(profil: &Profil) -> String {
    let g = profil.grafik.as_ref().map_or(0, |g| g.s.len());
    let t = profil.tus.as_ref().map_or(0, |t| t.tuslar.len());
    let m = profil.modlar.len();
    if en() {
        format!("{g} graphics · {t} keys · {m} mods")
    } else {
        format!("{g} grafik · {t} tuş · {m} mod")
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn ornek() -> Profil {
        let mut s = BTreeMap::new();
        s.insert("shadow_soft_shadows".into(), "low".into());
        let mut tuslar = BTreeMap::new();
        tuslar.insert("move_up".into(), "W".into());
        Profil {
            v: 2,
            meta: Meta { ad: "test".into(), port: "larp".into(), ..Default::default() },
            grafik: Some(Grafik { x: false, s }),
            oyun: Some(Oyun { giris: Some("mnk".into()), ..Default::default() }),
            tus: Some(Tus { hassasiyet: Some(3.0), tuslar, ..Default::default() }),
            modlar: vec![ModKaydi { id: "kerosene".into(), surum: "v1".into(), acik: true }],
        }
    }

    #[test]
    fn kod_gidis_donus() {
        let p = ornek();
        let kod = kod_yaz(&p).unwrap();
        assert!(kod.starts_with(ONEK));
        let q = kod_oku(&format!("``` {kod} ```")).unwrap();
        assert_eq!(q.v, 2);
        assert_eq!(q.meta.ad, "test");
        assert_eq!(q.grafik.unwrap().s.get("shadow_soft_shadows").map(String::as_str), Some("low"));
        assert_eq!(q.modlar[0].id, "kerosene");
    }

    #[test]
    fn bozuk_ve_yeni_kod_reddedilir() {
        assert!(kod_oku("rastgele").is_err());
        assert!(kod_oku("RAMPA1:abc").is_err());
        assert!(kod_oku("RAMPA2:!!!").is_err());
        let mut p = ornek();
        p.v = 3;
        let kod = kod_yaz(&p).unwrap();
        assert!(kod_oku(&kod).is_err());
    }

    #[test]
    fn gercek_paket_grafik_ve_tus_gidis_donus() {
        let k = std::env::temp_dir().join(format!("rampa-paylasim-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&k);
        std::fs::create_dir_all(k.join("bin")).unwrap();
        std::fs::write(k.join("bin").join("larp.exe"), b"MZ").unwrap();
        std::fs::write(k.join("bin").join("launch.ps1"), b"#").unwrap();
        let paket = Paket::ac(&k).unwrap();
        let dosya = paket.ayar_dosyasi();
        std::fs::create_dir_all(dosya.parent().unwrap()).unwrap();
        std::fs::write(&dosya, "[untested]\r\nshadow_soft_shadows = low\r\n").unwrap();
        tus::yaz(&k, &tus::Duzen::default()).unwrap();

        let a = Ayar::default();
        let mut pr = topla(&paket, &a, "test", Kapsam { grafik: true, oyun: true, tus: true, modlar: true }).unwrap();
        assert!(pr.modlar.is_empty());
        pr.grafik.as_mut().unwrap().s.insert("shadow_soft_shadows".into(), "high".into());
        pr.tus.as_mut().unwrap().tuslar.insert("move_up".into(), "U".into());
        let kod = kod_yaz(&pr).unwrap();
        let pr2 = kod_oku(&kod).unwrap();

        let fark = diff(&pr2, &paket, &Ayar::default());
        assert!(fark.iter().any(|f| f.tur == 0 && f.anahtar == "shadow_soft_shadows" && f.secili));
        assert!(fark.iter().any(|f| f.tur == 2 && f.anahtar == "move_up" && f.secili));

        let mut ayar = Ayar::default();
        uygula(&pr2, &fark, &paket, &mut ayar).unwrap();
        assert_eq!(grafik::deger(&dosya, "shadow_soft_shadows"), "high");
        assert_eq!(tus::oku(&k).tuslar[0], "U");
        let _ = std::fs::remove_dir_all(&k);
    }

    #[test]
    fn izinsiz_alanlar_temizlenir() {
        let mut p = ornek();
        p.grafik.as_mut().unwrap().s.insert("larp".into(), "C:\\gizli".into());
        p.grafik.as_mut().unwrap().s.insert("shadow_soft_shadows".into(), "bogus".into());
        p.tus.as_mut().unwrap().tuslar.insert("olmayan".into(), "X".into());
        p.modlar.push(ModKaydi { id: "../kacak".into(), surum: "x".into(), acik: true });
        let mut kod = p.clone();
        kod.v = 2;
        dogrula(&mut kod);
        assert!(!kod.grafik.as_ref().unwrap().s.contains_key("larp"));
        assert!(!kod.grafik.as_ref().unwrap().s.contains_key("shadow_soft_shadows"));
        assert!(!kod.tus.as_ref().unwrap().tuslar.contains_key("olmayan"));
        assert!(kod.modlar.iter().all(|m| m.id != "../kacak"));
    }
}
