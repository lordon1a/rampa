//! Rapor > Port durumu: PortWatch VI'nin (portwatch-vi.xyz, `4lwayz/portwatch-vi` `data/tracker.json`) canlı
//! takibi. Her port denemesi için açılış/menü/dünya/oynanabilirlik aşamaları, ölçülen fps, yıldız ve kısa özet.
//! Veri günde birkaç kez güncellenir; Rampa 15 dk önbellekler (`indir::api_json`).

use serde::{Deserialize, Serialize};

pub const KAYNAK: &str = "4lwayz/portwatch-vi";
const URL: &str = "https://raw.githubusercontent.com/4lwayz/portwatch-vi/main/data/tracker.json";
pub const SITE: &str = "https://portwatch-vi.xyz/";

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
pub struct Asama {
    #[serde(default)]
    pub boots: f32,
    #[serde(default)]
    pub menu: f32,
    #[serde(default)]
    pub world: f32,
    #[serde(default)]
    pub playable: f32,
    #[serde(default)]
    pub fps: f32,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
pub struct Istatistik {
    #[serde(default)]
    pub stars: Option<u64>,
    #[serde(default)]
    pub missing: bool,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
pub struct Deneme {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub repo: Option<String>,
    #[serde(default)]
    pub gpu: Vec<String>,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub gta: Asama,
    #[serde(default)]
    pub stats: Option<Istatistik>,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
pub struct Takip {
    #[serde(default)]
    pub updated: String,
    #[serde(default)]
    pub efforts: Vec<Deneme>,
}

/// Ekrandaki bir satır.
#[derive(Clone, Debug, PartialEq)]
pub struct Satir {
    pub ad: String,
    pub repo: String,
    /// 0 hiç, 1 açılıyor, 2 menü, 3 dünya, 4 oynanabilir
    pub asama: i32,
    pub fps: f32,
    pub yildiz: i64,
    pub gpu: String,
    pub ozet: String,
    /// GitHub'dan kaldırılmış (DMCA)
    pub kalkti: bool,
}

pub fn getir() -> Result<Takip, String> {
    let url = std::env::var("RAMPA_PORTWATCH_BESLEME").unwrap_or_else(|_| URL.to_string());
    crate::indir::api_json(&url, KAYNAK, "tracker", true)
}

fn asama(g: &Asama) -> i32 {
    if g.playable >= 1.0 {
        4
    } else if g.world >= 0.5 {
        3
    } else if g.menu >= 1.0 {
        2
    } else if g.boots >= 1.0 {
        1
    } else {
        0
    }
}

/// Oynanabilir olanlar önce (fps'e göre), sonra aşamaya ve yıldıza göre.
pub fn satirlar(t: &Takip) -> Vec<Satir> {
    let mut v: Vec<Satir> = t
        .efforts
        .iter()
        .filter(|d| !d.name.is_empty())
        .map(|d| {
            let st = d.stats.clone().unwrap_or_default();
            Satir {
                ad: d.name.clone(),
                repo: d.repo.clone().unwrap_or_default(),
                asama: asama(&d.gta),
                fps: d.gta.fps.max(0.0),
                yildiz: st.stars.map_or(-1, |s| s as i64),
                gpu: d.gpu.join(" · "),
                ozet: d.summary.split(". ").next().unwrap_or("").trim_end_matches('.').to_string(),
                kalkti: st.missing,
            }
        })
        .collect();
    v.sort_by(|a, b| {
        b.asama
            .cmp(&a.asama)
            .then(b.fps.partial_cmp(&a.fps).unwrap_or(std::cmp::Ordering::Equal))
            .then(b.yildiz.cmp(&a.yildiz))
    });
    v
}

/// "2026-12-09T13:56:28.815Z" → "09.12 13:56 UTC"
pub fn zaman(s: &str) -> String {
    let (t, saat) = s.split_once('T').unwrap_or((s, ""));
    let p: Vec<&str> = t.split('-').collect();
    if p.len() == 3 && saat.len() >= 5 {
        format!("{}.{} {} UTC", p[2], p[1], &saat[..5])
    } else {
        s.to_string()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn ayristir_ve_sirala() {
        let j = r#"{"updated":"2026-12-09T13:56:28.815Z","efforts":[
            {"id":"a","name":"Menüde","repo":"x/a","gpu":["AMD"],"summary":"Boots to the menu. More text.","gta":{"boots":1,"menu":1,"world":0,"playable":0,"fps":0},"stats":{"stars":50}},
            {"id":"b","name":"Hızlı","repo":"x/b","gpu":["NVIDIA"],"summary":"Plays well.","gta":{"boots":1,"menu":1,"world":1,"playable":1,"fps":20},"stats":{"stars":10,"missing":true}},
            {"id":"c","name":"Yavaş","gta":{"boots":1,"menu":1,"world":1,"playable":1,"fps":3}},
            {"id":"d","name":"Dünya yarım","gta":{"boots":1,"menu":1,"world":0.5,"playable":0,"fps":0}, "unknownField": 1}
        ]}"#;
        let t: Takip = serde_json::from_str(j).unwrap();
        let s = satirlar(&t);
        assert_eq!(s.iter().map(|x| x.ad.as_str()).collect::<Vec<_>>(), ["Hızlı", "Yavaş", "Dünya yarım", "Menüde"]);
        assert!(s[0].kalkti);
        assert_eq!(s[3].ozet, "Boots to the menu");
        assert_eq!(s[2].yildiz, -1);
        assert_eq!(zaman(&t.updated), "09.12 13:56 UTC");
    }
}
