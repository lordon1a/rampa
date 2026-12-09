//! Rapor > Port durumu: PortWatch VI'nin (portwatch-vi.xyz) ana sıralaması. Site bunu `data/community.json`'dan
//! çizer: PortWatch Lab'e oyuncuların gönderdiği test raporları (puan, ulaşılan aşama, fps, kaç kişi test etti,
//! "çalışıyor" oranı, saatte çökme), yaklaşık 15 dakikada bir yenilenir. Rampa 15 dk önbellekler (`indir::api_json`).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const KAYNAK: &str = "portwatch-vi.xyz";
const URL: &str = "https://portwatch-vi.xyz/data/community.json";
pub const SITE: &str = "https://portwatch-vi.xyz/";

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
pub struct Lab {
    #[serde(default)]
    pub score: f32,
    #[serde(default)]
    pub reached: String,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
pub struct Gta {
    #[serde(default)]
    pub fps: Option<f32>,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
pub struct Satici {
    #[serde(default)]
    pub reports: u32,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
pub struct Build {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub repo: Option<String>,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub lab: Option<Lab>,
    #[serde(default)]
    pub gta: Option<Gta>,
    #[serde(default)]
    pub testers: u32,
    #[serde(default, rename = "worksShare")]
    pub works_share: Option<f32>,
    #[serde(default, rename = "crashesPerHour")]
    pub crashes_per_hour: Option<f32>,
    #[serde(default, rename = "byVendor")]
    pub by_vendor: BTreeMap<String, Satici>,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
pub struct Topluluk {
    #[serde(default)]
    pub updated: String,
    #[serde(default)]
    pub builds: BTreeMap<String, Build>,
}

/// Ekrandaki bir satır.
#[derive(Clone, Debug, PartialEq)]
pub struct Satir {
    pub ad: String,
    pub repo: String,
    /// 0 hazırlık, 1 açılıyor, 2 menü, 3 dünya, 4 oynanabilir
    pub asama: i32,
    pub puan: f32,
    /// 0 = ölçülmedi
    pub fps: f32,
    pub test: i32,
    /// "NVIDIA · AMD": en az 10 raporu olan kart üreticileri
    pub gpu: String,
    /// "%89 çalışıyor diyor · saatte 0,6 çökme"
    pub ozet: String,
}

pub fn getir() -> Result<Topluluk, String> {
    let url = std::env::var("RAMPA_PORTWATCH_BESLEME").unwrap_or_else(|_| URL.to_string());
    crate::indir::api_json(&url, KAYNAK, "community", true)
}

fn asama(s: &str) -> i32 {
    match s {
        "playable" => 4,
        "world" => 3,
        "menu" => 2,
        "boots" | "loads" => 1,
        _ => 0,
    }
}

/// Bekletilenler (status "held") çıkar; puana, sonra test sayısına göre.
pub fn satirlar(t: &Topluluk) -> Vec<Satir> {
    let en = crate::dil::en();
    let mut v: Vec<Satir> = t
        .builds
        .iter()
        .filter(|(_, b)| b.status != "held")
        .map(|(id, b)| {
            let lab = b.lab.clone().unwrap_or_default();
            let mut ozet = Vec::new();
            if let Some(w) = b.works_share.filter(|_| b.testers > 0) {
                ozet.push(if en { format!("{:.0}% say it works", w * 100.0) } else { format!("%{:.0} çalışıyor diyor", w * 100.0) });
            }
            if let Some(c) = b.crashes_per_hour {
                let c = format!("{c:.1}");
                ozet.push(if en { format!("{c} crashes per hour") } else { format!("saatte {} çökme", c.replace('.', ",")) });
            }
            Satir {
                ad: if b.name.is_empty() { id.clone() } else { b.name.clone() },
                repo: b.repo.clone().unwrap_or_default(),
                asama: asama(&lab.reached),
                puan: lab.score.max(0.0),
                fps: b.gta.as_ref().and_then(|g| g.fps).unwrap_or(0.0).max(0.0),
                test: b.testers as i32,
                gpu: b.by_vendor.iter().filter(|(_, s)| s.reports >= 10).map(|(k, _)| k.as_str()).collect::<Vec<_>>().join(" · "),
                ozet: ozet.join(" · "),
            }
        })
        .collect();
    v.sort_by(|a, b| b.puan.total_cmp(&a.puan).then(b.test.cmp(&a.test)));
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
        let j = r#"{"updated":"2026-12-09T16:14:27.888Z","builds":{
            "cnf":{"name":"LarpCity","repo":"larpcity/larp","status":"testing","lab":{"score":89.8,"reached":"playable"},
                   "gta":{"fps":28.4},"testers":1188,"worksShare":0.89,"crashesPerHour":0.64,
                   "byVendor":{"NVIDIA":{"reports":900},"AMD":{"reports":120},"Intel":{"reports":3}},"extra":{"x":1}},
            "nv":{"name":"NVIctory","repo":"n/NVIctory","status":"testing","lab":{"score":21,"reached":"menu"},"gta":{},"testers":67},
            "gw":{"name":"","status":"testing","lab":{"score":21,"reached":"groundwork"},"testers":90},
            "h":{"name":"Held","status":"held"}
        }}"#;
        let t: Topluluk = serde_json::from_str(j).unwrap();
        let s = satirlar(&t);
        assert_eq!(s.iter().map(|x| x.ad.as_str()).collect::<Vec<_>>(), ["LarpCity", "gw", "NVIctory"]);
        assert_eq!(s[0].asama, 4);
        assert_eq!(s[0].gpu, "AMD · NVIDIA");
        assert_eq!(s[2].asama, 2);
        assert_eq!(s[2].fps, 0.0);
        assert_eq!(s[1].asama, 0);
        assert_eq!(zaman(&t.updated), "09.12 16:14 UTC");
    }
}
