//! "YENİ" rozetleri ve mevsim teması.
//!
//! Yenilik kimlikleri: `sekme.<ad>` (üst menü sekmesi), `mod.<katalog id>` (Modlar kartı). Görülenler
//! rampa.ini `gorulen` satırında. Katalogdaki her yeni mod kendiliğinden "YENİ" olur: kullanıcı Modlar
//! sayfasını açınca görülmüş sayılır, rozet o açılışta durur, bir sonraki açılışta kalkar.
//! Yeni bir sekme eklenince TUM_SEKMELER'e ve (mevcut kullanıcılar görsün diye) TAZE'ye yazılır.

use std::collections::BTreeSet;

use crate::ayar::Ayar;

/// Rozet sistemi gelmeden önce (anahtar yokken) Rampa'yı kullanan için hâlâ yeni sayılanlar.
const TAZE: &[&str] = &["sekme.modlar", "mod.optiscaler", "mod.delusionfix"];
const TUM_SEKMELER: &[&str] = &["sekme.modlar"];

pub fn hepsi() -> BTreeSet<String> {
    TUM_SEKMELER
        .iter()
        .map(|s| s.to_string())
        .chain(crate::modlar::KATALOG.iter().map(|t| format!("mod.{}", t.id)))
        .collect()
}

/// Açılışta bir kez: bu açılışta "YENİ" görünecekleri döndürür. `gorulen` hiç yoksa doldurur (ilk kurulumda
/// her şey görülmüş sayılır; eski kullanıcıda TAZE dışındakiler) ve true döner: ayar yazılmalı.
pub fn kur(a: &mut Ayar) -> (BTreeSet<String>, bool) {
    let tum = hepsi();
    let mut yaz = false;
    if a.gorulen.is_none() {
        let ilk = a.larp.is_none();
        a.gorulen = Some(tum.iter().filter(|k| ilk || !TAZE.contains(&k.as_str())).cloned().collect());
        yaz = true;
    }
    let g = a.gorulen.as_ref().expect("yukarıda dolduruldu");
    (tum.difference(g).cloned().collect(), yaz)
}

/// Modlar sayfası açıldı: sekme ve tüm kartlar görüldü. Değiştiyse true.
pub fn modlar_goruldu(a: &mut Ayar) -> bool {
    let g = a.gorulen.get_or_insert_with(BTreeSet::new);
    let once = g.len();
    g.insert("sekme.modlar".into());
    for t in crate::modlar::KATALOG {
        g.insert(format!("mod.{}", t.id));
    }
    g.len() != once
}

pub fn sekme_yeni(a: &Ayar, sekme: &str) -> bool {
    a.gorulen.as_ref().map_or(false, |g| !g.contains(&format!("sekme.{sekme}")))
}

/// Yılbaşı teması: `tema = yilbasi|normal` ya da otomatikte 1 Aralık – 10 Ocak (yerel tarih).
/// RAMPA_TEST_TEMA ekran görüntüsü için önce gelir.
pub fn yilbasi(a: &Ayar) -> bool {
    let tema = std::env::var("RAMPA_TEST_TEMA").unwrap_or_else(|_| a.tema.clone());
    match tema.as_str() {
        "yilbasi" => true,
        "normal" => false,
        _ => yerel_ay_gun().map_or(false, |(ay, gun)| yilbasi_donemi(ay, gun)),
    }
}

fn yilbasi_donemi(ay: u16, gun: u16) -> bool {
    ay == 12 || (ay == 1 && gun <= 10)
}

#[cfg(windows)]
fn yerel_ay_gun() -> Option<(u16, u16)> {
    #[repr(C)]
    #[derive(Default)]
    struct SystemTime {
        yil: u16,
        ay: u16,
        hafta_gunu: u16,
        gun: u16,
        saat: u16,
        dakika: u16,
        saniye: u16,
        ms: u16,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetLocalTime(t: *mut SystemTime);
    }
    let mut t = SystemTime::default();
    // SAFETY: yazılabilir, doğru düzenli bir yapı
    unsafe { GetLocalTime(&mut t) };
    Some((t.ay, t.gun))
}

#[cfg(not(windows))]
fn yerel_ay_gun() -> Option<(u16, u16)> {
    None
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn ilk_kurulumda_yeni_yok_eskide_taze_var() {
        let mut a = Ayar::default();
        let (yeni, yaz) = kur(&mut a);
        assert!(yaz && yeni.is_empty(), "ilk kurulum: her şey görülmüş");

        let mut a = Ayar::default();
        a.larp = Some("C:/larp".into());
        let (yeni, _) = kur(&mut a);
        assert!(yeni.contains("mod.optiscaler") && yeni.contains("sekme.modlar"));
        assert!(!yeni.contains("mod.kerosene"), "eski mod yeni değil");
        assert!(sekme_yeni(&a, "modlar"));

        assert!(modlar_goruldu(&mut a));
        let (yeni, yaz) = kur(&mut a);
        assert!(!yaz && yeni.is_empty() && !sekme_yeni(&a, "modlar"));
        assert!(!modlar_goruldu(&mut a), "ikinci kez değişmez");
    }

    #[test]
    fn katalogdaki_yeni_mod_kendiliginden_yeni() {
        let mut a = Ayar::default();
        a.gorulen = Some(["sekme.modlar".to_string()].into());
        let (yeni, _) = kur(&mut a);
        assert!(yeni.contains("mod.kerosene"), "görülmemiş her mod YENİ");
    }

    #[test]
    fn yilbasi_tarihleri() {
        assert!(yilbasi_donemi(12, 1) && yilbasi_donemi(12, 31) && yilbasi_donemi(1, 10));
        assert!(!yilbasi_donemi(1, 11) && !yilbasi_donemi(11, 30));
    }
}
