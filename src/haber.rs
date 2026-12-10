//! Oyna > Son haberler'in canlı satırları (09.12 Yiğit: "bir porta güncelleme geldiğinde, PortWatch'ta biri liderliği
//! aldığında orada hemen belirsin"). Rampa'nın ve kurulu portun güncellemesi, mod/yama satırları Slint'te sabit;
//! buradakiler onlara eklenir:
//! - desteklenen öteki portların son 3 gündeki sürümleri (larp, larp-dilih, VODKA, SAS-CNF),
//! - PortWatch VI sıralamasındaki değişimler: lider değişti, bir port dünyaya ulaştı / oynanabilir oldu.
//!   Önceki durum `api-cache/portwatch-onceki.json`'da tutulur; olay 3 gün görünür.

use crate::portwatch;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Haber ne kadar süre görünür (sn)
pub const OMUR: i64 = 3 * 24 * 3600;
/// Aşama değişimi en az bu kadar test edilmiş portlar için haber olur (tek kişilik denemeler gürültü)
const EN_AZ_TEST: u32 = 20;

#[derive(Clone, Debug, PartialEq)]
pub struct Ek {
    pub kaynak: String,
    /// 0 port sürümü, 1 PortWatch
    pub tur: i32,
    pub baslik: String,
    pub alt: String,
    pub eylem: String,
    /// "port-degistir" ya da "pw"
    pub eylem_id: String,
    pub zaman: i64,
}

pub fn simdi() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

/// "2026-12-09T13:56:28Z" → unix saniye (UTC)
pub fn iso_sn(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() < 19 || b[4] != b'-' || b[7] != b'-' || b[10] != b'T' {
        return None;
    }
    let n = |a: usize, z: usize| s.get(a..z)?.parse::<i64>().ok();
    let (y, m, d) = (n(0, 4)?, n(5, 7)?, n(8, 10)?);
    let (sa, dk, sn) = (n(11, 13)?, n(14, 16)?, n(17, 19)?);
    // Howard Hinnant'ın days_from_civil'i
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let gun = era * 146097 + doe - 719468;
    Some(gun * 86400 + sa * 3600 + dk * 60 + sn)
}

/// "5 dk önce", "3 sa önce", "2 gün önce"
pub fn once(sn: i64, simdi: i64) -> String {
    let f = (simdi - sn).max(0);
    let en = crate::dil::en();
    if f < 3600 {
        let d = (f / 60).max(1);
        if en { format!("{d} min ago") } else { format!("{d} dk önce") }
    } else if f < 86400 {
        let h = f / 3600;
        if en { format!("{h} h ago") } else { format!("{h} sa önce") }
    } else {
        let g = f / 86400;
        if en { format!("{g} d ago") } else { format!("{g} gün önce") }
    }
}

/// En yeni sürüm (taslak hariç): etiket ve yayın zamanı.
pub fn en_yeni(surumler: &[crate::indir::Surum]) -> Option<(String, i64)> {
    let s = surumler.iter().find(|s| !s.draft)?;
    Some((s.tag_name.clone(), s.published_at.as_deref().and_then(iso_sn).unwrap_or(0)))
}

/// Port seçme penceresindeki indirme kartlarının sırası (app.slint): 0 larp, 1 larp-amd, 2 Gimzzy, 3 SAS-CNF,
/// 4 larp-dilih, 5 VODKA. Klasör ya da paket adından hangisi olduğu.
pub fn kart_no(ad: &str) -> Option<usize> {
    let a = ad.to_lowercase();
    if a.contains("dilih") {
        Some(4)
    } else if a.contains("vodka") {
        Some(5)
    } else if a.contains("gimzzy") || a.contains("gimmzy") {
        Some(2)
    } else if a.contains("sas") {
        Some(3)
    } else if a.contains("amd") {
        Some(1)
    } else if a.contains("larp") {
        Some(0)
    } else {
        None
    }
}

/// PortWatch sıralamasında kartın karşılığı (depo ya da ad ile)
pub fn pw_kart_no(s: &portwatch::Satir) -> Option<usize> {
    let r = s.repo.to_lowercase();
    let a = s.ad.to_lowercase();
    match r.as_str() {
        "larpcity/larp" => Some(0),
        "iceboerg00/larp-amd" => Some(1),
        "ricerboy/dropitlikeitshot" => Some(4),
        "skuza-oss/vodka" => Some(5),
        _ if r.contains("sas-cnf") || a.contains("sas-cnf") => Some(3),
        _ if a == "gimmzy" || a == "gimzzy" || a.starts_with("gimzzy") => Some(2),
        _ => None,
    }
}

/// Bir portun en yeni sürümü (taslak hariç; GitHub en yeniyi başa koyar) son 3 gündeyse haber.
pub fn port_surumu(ad: &str, surumler: &[crate::indir::Surum], simdi: i64) -> Option<Ek> {
    let s = surumler.iter().find(|s| !s.draft)?;
    let z = iso_sn(s.published_at.as_deref()?)?;
    if simdi - z > OMUR {
        return None;
    }
    let en = crate::dil::en();
    Some(Ek {
        kaynak: "Port".into(),
        tur: 0,
        baslik: if en { format!("{ad} {} is out", s.tag_name) } else { format!("{ad} {} çıktı", s.tag_name) },
        alt: format!("{} · {}", once(z, simdi), if en { "switch ports to try it" } else { "denemek için portu değiştir" }),
        eylem: if en { "Switch" } else { "Değiştir" }.into(),
        eylem_id: "port-degistir".into(),
        zaman: z,
    })
}

/// Katalogdaki bir modun son 3 gündeki sürümü (Son haberler, tur 2). Tıklanınca Modlar açılır.
pub fn mod_surumu(ad: &str, etiket: &str, zaman: &str, simdi: i64) -> Option<Ek> {
    let z = iso_sn(zaman)?;
    if simdi - z > OMUR || z > simdi + 3600 {
        return None;
    }
    let en = crate::dil::en();
    Some(Ek {
        kaynak: "Mod".into(),
        tur: 2,
        baslik: if en { format!("{ad} {etiket} is out") } else { format!("{ad} {etiket} çıktı") },
        alt: format!("{} · {}", once(z, simdi), if en { "install or update in Mods" } else { "Modlar'da tek tıkla kur ya da güncelle" }),
        eylem: if en { "Mods" } else { "Modlar" }.into(),
        eylem_id: "modlar".into(),
        zaman: z,
    })
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
struct Onceki {
    #[serde(default)]
    lider: String,
    /// id → aşama (0-4)
    #[serde(default)]
    asama: BTreeMap<String, i32>,
    /// (zaman, başlık TR, başlık EN)
    #[serde(default)]
    olaylar: Vec<(i64, String, String)>,
}

fn onceki_yolu() -> PathBuf {
    crate::indir::indirme_dir().join("api-cache").join("portwatch-onceki.json")
}

/// Yeni sıralamayı öncekiyle karşılaştırır, olayları biriktirir (3 günden eskiyi atar), dosyaya yazar.
/// İlk çalıştırmada yalnız durumu kaydeder: geçmişi olmayan oyuncuya 50 "yeni" haber yağmaz.
pub fn pw_olaylari(t: &portwatch::Topluluk, simdi: i64) -> Vec<Ek> {
    let yol = onceki_yolu();
    let mut o: Onceki = fs::read_to_string(&yol).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    let ilk = o.lider.is_empty() && o.asama.is_empty();
    let v = pw_karsilastir(&mut o, t, simdi, ilk);
    if let Some(u) = yol.parent() {
        let _ = fs::create_dir_all(u);
    }
    if let Ok(j) = serde_json::to_string(&o) {
        let _ = fs::write(&yol, j);
    }
    v
}

fn pw_karsilastir(o: &mut Onceki, t: &portwatch::Topluluk, simdi: i64, ilk: bool) -> Vec<Ek> {
    let en = crate::dil::en();
    let sirali = portwatch::satirlar(t);
    // satirlar() id vermiyor: ad + depo ile eşle
    let mut idler: BTreeMap<String, (&str, &portwatch::Build)> = BTreeMap::new();
    for (id, b) in &t.builds {
        let ad = if b.name.is_empty() { id.clone() } else { b.name.clone() };
        idler.insert(ad, (id.as_str(), b));
    }
    if !ilk {
        if let Some(l) = sirali.first() {
            if let Some((id, _)) = idler.get(&l.ad) {
                if !o.lider.is_empty() && o.lider != *id {
                    o.olaylar.push((simdi, format!("{} liderliği aldı ({:.0} puan)", l.ad, l.puan),
                                    format!("{} took the lead ({:.0} score)", l.ad, l.puan)));
                }
            }
        }
        for s in &sirali {
            let Some((id, b)) = idler.get(&s.ad) else { continue };
            let eski = o.asama.get(*id).copied().unwrap_or(0);
            if s.asama > eski && s.asama >= 3 && b.testers >= EN_AZ_TEST {
                let (tr, en_) = if s.asama >= 4 { ("oynanabilir oldu", "is now playable") } else { ("dünyaya ulaştı", "reached the open world") };
                o.olaylar.push((simdi, format!("{} {tr}", s.ad), format!("{} {en_}", s.ad)));
            }
        }
    }
    if let Some(l) = sirali.first() {
        if let Some((id, _)) = idler.get(&l.ad) {
            o.lider = id.to_string();
        }
    }
    o.asama = sirali.iter().filter_map(|s| idler.get(&s.ad).map(|(id, _)| (id.to_string(), s.asama))).collect();
    o.olaylar.retain(|(z, _, _)| simdi - z <= OMUR);
    o.olaylar.truncate(20);
    let mut v: Vec<Ek> = o
        .olaylar
        .iter()
        .rev()
        .take(3)
        .map(|(z, tr, e)| Ek {
            kaynak: "PW".into(),
            tur: 1,
            baslik: if en { e.clone() } else { tr.clone() },
            alt: format!("{} · {}", once(*z, simdi), if en { "PortWatch VI ranking" } else { "PortWatch VI sıralaması" }),
            eylem: if en { "Ranking" } else { "Sıralama" }.into(),
            eylem_id: "pw".into(),
            zaman: *z,
        })
        .collect();
    // olay yoksa lideri bilgi olarak göster
    if v.is_empty() {
        if let Some(l) = sirali.first() {
            v.push(Ek {
                kaynak: "PW".into(),
                tur: 1,
                baslik: if en { format!("Leader: {} · {:.0} score", l.ad, l.puan) } else { format!("Lider: {} · {:.0} puan", l.ad, l.puan) },
                alt: if en { format!("{:.0} fps · {} testers", l.fps, l.test) } else { format!("{:.0} fps · {} test", l.fps, l.test) },
                eylem: if en { "Ranking" } else { "Sıralama" }.into(),
                eylem_id: "pw".into(),
                zaman: 0,
            });
        }
    }
    v
}

#[cfg(test)]
mod test {
    use super::*;

    fn topluluk(j: &str) -> portwatch::Topluluk {
        serde_json::from_str(j).unwrap()
    }

    #[test]
    fn kart_eslesmeleri() {
        assert_eq!(kart_no("larp-dilih-v1.2.4.3"), Some(4));
        assert_eq!(kart_no("VODKA-v0.4.7"), Some(5));
        assert_eq!(kart_no("GimzzyLarpV4.0.4"), Some(2));
        assert_eq!(kart_no("Larp-v1.3.1-rc.1"), Some(0));
        assert_eq!(kart_no("larp-amd-v1.3.0"), Some(1));
        assert_eq!(kart_no("oyun"), None);
        let s = |ad: &str, repo: &str| portwatch::Satir { ad: ad.into(), repo: repo.into(), asama: 4, puan: 1.0, fps: 1.0, test: 1, gpu: String::new(), ozet: String::new() };
        assert_eq!(pw_kart_no(&s("LarpCity", "larpcity/larp")), Some(0));
        assert_eq!(pw_kart_no(&s("Gimmzy", "")), Some(2));
        assert_eq!(pw_kart_no(&s("MiniXS", "Androtim/MiniXS")), None);
    }

    #[test]
    fn iso_ve_once() {
        assert_eq!(iso_sn("1970-01-02T00:00:00Z"), Some(86400));
        assert_eq!(iso_sn("2026-12-09T13:56:28.815Z"), Some(1796824588));
        assert_eq!(iso_sn("bozuk"), None);
        let s = 1_000_000;
        assert!(once(s - 120, s).contains('2'));
        assert!(once(s - 3 * 3600, s).contains('3'));
    }

    #[test]
    fn port_surumu_son_3_gun() {
        let s = |t: &str, z: &str, d: bool| crate::indir::Surum { tag_name: t.into(), published_at: Some(z.into()), prerelease: false, draft: d, assets: vec![] };
        let simdi = iso_sn("2026-12-09T12:00:00Z").unwrap();
        let v = [s("v2", "2026-12-09T10:00:00Z", true), s("v1.9", "2026-12-08T12:00:00Z", false)];
        let e = port_surumu("VODKA", &v, simdi).unwrap();
        assert!(e.baslik.contains("VODKA v1.9"));
        assert_eq!(e.eylem_id, "port-degistir");
        assert!(port_surumu("VODKA", &[s("v1", "2026-12-01T00:00:00Z", false)], simdi).is_none());
    }

    #[test]
    fn lider_ve_asama_degisimi() {
        let a = topluluk(r#"{"builds":{
            "a":{"name":"A","status":"testing","lab":{"score":80,"reached":"playable"},"testers":100},
            "b":{"name":"B","status":"testing","lab":{"score":70,"reached":"menu"},"testers":50}}}"#);
        let mut o = Onceki::default();
        // ilk çalıştırma: olay yok, lider bilgi satırı
        let v = pw_karsilastir(&mut o, &a, 1000, true);
        assert_eq!(v.len(), 1);
        assert!(v[0].baslik.contains('A'));
        assert_eq!(o.lider, "a");
        let b = topluluk(r#"{"builds":{
            "a":{"name":"A","status":"testing","lab":{"score":80,"reached":"playable"},"testers":100},
            "b":{"name":"B","status":"testing","lab":{"score":90,"reached":"playable"},"testers":50}}}"#);
        let v = pw_karsilastir(&mut o, &b, 2000, false);
        assert_eq!(v.len(), 2, "{v:?}");
        assert!(v.iter().any(|e| e.baslik.starts_with("B") && e.eylem_id == "pw"));
        assert_eq!(o.lider, "b");
        // aynı veri tekrar: yeni olay yok, eskiler 3 gün durur
        assert_eq!(pw_karsilastir(&mut o, &b, 3000, false).len(), 2);
        assert!(pw_karsilastir(&mut o, &b, 2000 + OMUR + 10, false).iter().all(|e| e.zaman == 0));
    }
}
