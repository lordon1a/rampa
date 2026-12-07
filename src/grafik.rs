//! larp'ın grafik ayarları: data\7952987A\settings.ini. Dosyanın kendi yorumlarındaki "Values:" listesinden
//! her ayarın geçerli değerleri okunur; Rampa yalnız bu değerleri yazar, yorumları ve sırayı korur.
//! Dosya yoksa (larp hiç açılmamışsa) bölümleriyle birlikte oluşturulur: larp bilinmeyen anahtarı yok sayar.
//!
//! Hazır ayarlar yalnız larp'ın kendi seçeneklerini, oyunun kendi değerleriyle yazar: görüntü ölçeği
//! (upscaler_mode), doku ayrıntısı ve "low/medium/high/ultra" kalite basamakları. Ölçekleyiciye, kare
//! üretimine, üreticiye ve Reflex'e dokunmaz (oyuncunun ya da larp'ın kendi seçimi). v0.3.13'e kadar yazılan
//! elle sayılar (LOD 0.25, su yansıması 256 …) AMD'de kare üretimini yanıp söndürdü (07.12, Klasik'le düzeldi):
//! hazır ayar seçilince onlar larp'ın varsayılanına döner.

use std::fs;
use std::path::Path;

/// Kartın türü: hazır ayarın ölçekleyici/kare üretici seçimi buna göre.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kart {
    /// RTX 40 / 50: DLSS + DLSS kare üretimi
    RtxYeni,
    /// RTX 20 / 30: DLSS + FSR kare üretimi
    Rtx,
    /// GTX, AMD, Intel ya da bilinmeyen: FSR + FSR kare üretimi
    Diger,
}

pub fn kart_turu(ad: &str) -> Kart {
    let a = ad.to_ascii_uppercase();
    if !a.contains("RTX") {
        return Kart::Diger;
    }
    let seri = a.split("RTX").nth(1).unwrap_or("").trim_start().chars().take(2).collect::<String>();
    match seri.as_str() {
        "40" | "50" | "60" => Kart::RtxYeni,
        _ => Kart::Rtx,
    }
}

/// Kalite basamağı tüm "low, medium, high, ultra" ayarlarına aynı yazılır.
pub struct Onayar {
    pub ad: &'static str,
    pub ad_en: &'static str,
    pub ozet: &'static str,
    pub ozet_en: &'static str,
    /// low / medium / high / ultra
    pub kalite: &'static str,
    pub mod_: &'static str,
    pub doku: &'static str,
    /// FPS tahmininde göreli ağırlık (Patates = 1)
    pub agirlik: f32,
}

pub const ONAYAR: [Onayar; 5] = [
    Onayar { ad: "Patates", ad_en: "Potato", ozet: "En düşük her şey. Zayıf kart, 4 GB kart belleği ya da 12 GB RAM için.",
             ozet_en: "Everything lowest. For weak cards, 4 GB of graphics memory or 12 GB of RAM.",
             kalite: "low", mod_: "ultra performance", doku: "2 levels down", agirlik: 1.0 },
    Onayar { ad: "Performans", ad_en: "Performance", ozet: "Akıcılık önce. 6-8 GB kart ya da 16 GB RAM için doğru seçim.",
             ozet_en: "Smoothness first. The right pick for 6-8 GB cards or 16 GB of RAM.",
             kalite: "low", mod_: "performance", doku: "1 level down", agirlik: 0.9 },
    Onayar { ad: "Dengeli", ad_en: "Balanced", ozet: "Görüntü ve akıcılık arası. 10 GB kart ve 32 GB RAM.",
             ozet_en: "Between looks and smoothness. 10 GB cards and 32 GB of RAM.",
             kalite: "medium", mod_: "balanced", doku: "1 level down", agirlik: 0.78 },
    Onayar { ad: "Kalite", ad_en: "Quality", ozet: "Daha net, daha uzak görüş. 12 GB güçlü kart ve 32 GB RAM.",
             ozet_en: "Sharper, farther view. A strong 12 GB card and 32 GB of RAM.",
             kalite: "high", mod_: "quality", doku: "full", agirlik: 0.64 },
    Onayar { ad: "Ultra", ad_en: "Ultra", ozet: "Her şey en yüksekte. 16 GB kart (RTX 4080 ve üstü), 32 GB RAM.",
             ozet_en: "Everything maxed. 16 GB cards (RTX 4080 and up), 32 GB of RAM.",
             kalite: "ultra", mod_: "quality", doku: "full", agirlik: 0.5 },
];

/// "low … ultra" alan kalite anahtarları ([untested] bölümü; larp etkilerini "denenmemiş" diye işaretler).
const KALITE_ANAHTARLARI: &[&str] = &[
    "directional_shadow_quality", "global_illumination_quality", "lighting_quality", "local_shadow_quality",
    "mirror_quality", "particle_quality", "reflection_quality", "subsurface_scatter_quality", "tessellation",
    "texture_quality", "volumetrics_quality", "water_quality", "alpha_transmission", "bvh_quality", "decal_quality",
    "deepsurface_quality", "fur_display_quality", "hair_gpu_memory_budget", "hair_simulation_quality",
    "texture_streaming_quality", "ped_max_texture_quality", "ped_prop_max_texture_quality", "pom_quality",
    "rt_directional_shadows", "rt_local_shadows", "shadow_alpha_shadow_quality", "shadow_grass_shadows",
    "shadow_soft_shadows", "tree_quality", "imposter_quality", "vehicle_max_texture_quality",
    "volumetrics_lighting_quality", "water_lighting_quality", "water_simulation_quality",
    "water_surface_wave_sim_quality", "water_tessellation_quality", "weapon_max_texture_quality", "timecycle_quality",
];

/// Hazır ayarın yazdığı tüm anahtarlar: (bölüm, anahtar, değer). Karta ve kartın belleğine göre uyarlanır:
/// ölçekleyici/kare üretici kart türüne göre; bellek 6 GB'tan azsa dokular iki, 8 GB'tan azsa en az bir
/// seviye düşük (kart belleği dolunca oyun takılır). `vram_gb` 0 = bilinmiyor.
pub fn onayar_degerleri(i: usize, _kart: Kart, vram_gb: f32) -> Vec<(&'static str, &'static str, String)> {
    let o = &ONAYAR[i];
    let doku = match vram_gb {
        g if g > 0.0 && g < 5.5 => "2 levels down",
        g if g > 0.0 && g < 7.5 && o.doku == "full" => "1 level down",
        _ => o.doku,
    };
    let mut v: Vec<(&str, &str, String)> = vec![("picture", "upscaler_mode", o.mod_.into()), ("picture", "texture_detail", doku.into())];
    for k in KALITE_ANAHTARLARI {
        v.push(("untested", k, o.kalite.into()));
    }
    for k in ESKI_ELLE {
        v.push(("untested", k, "default".into()));
    }
    v
}

/// v0.3.13'e kadar hazır ayarların elle verdiği değerler (oyunun kendi basamakları değil). Artık hep "default".
const ESKI_ELLE: &[&str] = &[
    "lod_scale", "grass_lod", "small_cull_threshold", "decoration_resolution_shift", "vehicle_hd_count",
    "ssro_sample_count", "water_reflection_res_x", "water_reflection_res_y", "rt_lod_light_shadows", "rt_dynamic_shadows",
    "shadow_long_shadows", "tree_tessellation_enabled", "water_reflection_ssr", "volumetrics_raymarch_resolution_unclamped",
    "map_msaa", "lens_flares_screen_res_div_exponent", "directional_screen_space_shadow_quality", "world_height_shadow_quality",
];

/// Eski Rampa'nın (v0.3.13 ve öncesi) [untested]'a yazdığı elle değerleri bir kez oyunun kendi değerine ("default")
/// döndürür: lod_scale 0.25 gibi değerler çevrenin yüklenmemesine yol açabiliyordu. Bir kez çalışır (iz dosyası);
/// sonra F10'dan verilen değerlere dokunulmaz. Döndürür: bir şey değişti mi.
pub fn eski_elle_temizle(dosya: &Path) -> bool {
    let iz = dosya.with_extension("ini.rampa-eski-temiz");
    if iz.exists() || !dosya.is_file() {
        return false;
    }
    let m = fs::read_to_string(dosya).unwrap_or_default();
    let kv: Vec<(&str, &str, String)> = ESKI_ELLE
        .iter()
        .filter(|k| deger_bul(&m, k).is_some_and(|v| v != "default"))
        .map(|k| ("untested", *k, "default".to_string()))
        .collect();
    if !kv.is_empty() && yaz(dosya, &kv).is_err() {
        return false;
    }
    let _ = fs::write(&iz, "Rampa: eski elle değerler oyunun kendi değerine döndü\r\n");
    !kv.is_empty()
}

/// Klasik'in ayrıca varsayılana aldığı (hazır ayarın dokunmadığı) ölçekleyici ve kare üretimi anahtarları.
const KLASIK_EK: &[&str] = &["upscaler", "frame_generation", "frame_generator", "reflex"];

// ---------------------------------------------------------------- settings.ini

/// Bir ayarın bilgisi: dosyadaki yorumlardan.
#[derive(Clone, Debug, Default)]
pub struct Ayar {
    pub bolum: String,
    pub anahtar: String,
    pub deger: String,
    pub ad: String,
    pub aciklama: String,
    pub degerler: Vec<String>,
}

/// "; Values: default, 0 to 30. ..." → ["default","0",…,"30"]; "default, off, on." → […]
fn degerler_ayristir(s: &str) -> Vec<String> {
    let s = s.trim();
    let govde = s.split(". ").next().unwrap_or(s).trim_end_matches('.');
    let mut v = Vec::new();
    for p in govde.split(", ") {
        let p = p.trim();
        if let Some((a, b)) = p.split_once(" to ") {
            if let (Ok(a), Ok(b)) = (a.trim().parse::<i32>(), b.trim().parse::<i32>()) {
                if b >= a && b - a <= 40 {
                    v.extend((a..=b).map(|n| n.to_string()));
                    continue;
                }
            }
        }
        if !p.is_empty() {
            v.push(p.to_string());
        }
    }
    v
}

pub fn oku(dosya: &Path) -> Vec<Ayar> {
    let Ok(m) = fs::read_to_string(dosya) else { return Vec::new() };
    let mut v = Vec::new();
    let mut bolum = String::new();
    let mut yorum: Vec<&str> = Vec::new();
    for l in m.lines() {
        let t = l.trim();
        if t.starts_with('[') && t.ends_with(']') {
            bolum = t[1..t.len() - 1].to_string();
            yorum.clear();
        } else if let Some(y) = t.strip_prefix(';') {
            yorum.push(y.trim());
        } else if let Some((k, d)) = t.split_once('=') {
            let mut a = Ayar { bolum: bolum.clone(), anahtar: k.trim().into(), deger: d.trim().into(), ..Default::default() };
            if let Some(ilk) = yorum.first() {
                // "Upscaler. What upscales …"
                let (ad, acik) = ilk.split_once(". ").unwrap_or((ilk, ""));
                a.ad = ad.trim_end_matches('.').to_string();
                a.aciklama = acik.to_string();
            }
            if let Some(d) = yorum.iter().find_map(|y| y.strip_prefix("Values:")) {
                a.degerler = degerler_ayristir(d);
            }
            v.push(a);
            yorum.clear();
        } else if t.is_empty() {
            yorum.clear();
        }
    }
    v
}

fn deger_bul(m: &str, anahtar: &str) -> Option<String> {
    m.lines().find_map(|l| {
        let t = l.trim();
        if t.starts_with(';') {
            return None;
        }
        let (k, v) = t.split_once('=')?;
        (k.trim() == anahtar).then(|| v.trim().to_string())
    })
}

/// Anahtarları yazar: varsa değeri değişir (yorumlar korunur), yoksa kendi bölümünün sonuna eklenir.
/// İlk yazımda settings.ini.rampa-yedek alınır.
pub fn yaz(dosya: &Path, kv: &[(&str, &str, String)]) -> std::io::Result<()> {
    let m = fs::read_to_string(dosya).unwrap_or_default();
    if !m.is_empty() {
        let yedek = dosya.with_extension("ini.rampa-yedek");
        if !yedek.exists() {
            fs::write(&yedek, &m)?;
        }
    } else if let Some(d) = dosya.parent() {
        fs::create_dir_all(d)?;
    }
    let nl = if m.contains("\r\n") || m.is_empty() { "\r\n" } else { "\n" };
    let mut satirlar: Vec<String> = m.lines().map(str::to_string).collect();
    for (bolum, k, deger) in kv {
        let mut bulundu = false;
        for s in satirlar.iter_mut() {
            let t = s.trim();
            if t.starts_with(';') {
                continue;
            }
            if t.split_once('=').map_or(false, |(a, _)| a.trim() == *k) {
                *s = format!("{k} = {deger}");
                bulundu = true;
                break;
            }
        }
        if bulundu {
            continue;
        }
        let baslik = format!("[{bolum}]");
        let bas = satirlar.iter().position(|s| s.trim() == baslik);
        let Some(bas) = bas else {
            if satirlar.last().map_or(false, |s| !s.trim().is_empty()) {
                satirlar.push(String::new());
            }
            satirlar.push(baslik);
            satirlar.push(format!("{k} = {deger}"));
            continue;
        };
        // bölümün son dolu satırından sonra
        let mut son = bas;
        for (i, s) in satirlar.iter().enumerate().skip(bas + 1) {
            let t = s.trim();
            if t.starts_with('[') {
                break;
            }
            if !t.is_empty() {
                son = i;
            }
        }
        satirlar.insert(son + 1, format!("{k} = {deger}"));
    }
    let mut out = satirlar.join(nl);
    out.push_str(nl);
    fs::write(dosya, out)
}

/// Dosya hangi hazır ayara uyuyor (None = kullanıcının kendi ayarı).
pub fn onayar_bul(dosya: &Path, kart: Kart, vram_gb: f32) -> Option<usize> {
    let m = fs::read_to_string(dosya).ok()?;
    (0..ONAYAR.len()).find(|i| onayar_degerleri(*i, kart, vram_gb).iter()
        .all(|(_, k, v)| deger_bul(&m, k).as_deref().unwrap_or("default") == v.as_str()))
}

/// Klasik: Rampa'nın hazır ayarlarda değiştirdiği her anahtar "default" (oyunun/larp'ın kendi değeri).
pub fn klasik_degerleri() -> Vec<(&'static str, &'static str, String)> {
    onayar_degerleri(0, Kart::Rtx, 8.0)
        .into_iter()
        .map(|(b, k, _)| (b, k, "default".to_string()))
        .chain(KLASIK_EK.iter().map(|k| ("picture", *k, "default".to_string())))
        .collect()
}

pub fn klasik_mi(dosya: &Path) -> bool {
    let m = fs::read_to_string(dosya).unwrap_or_default();
    klasik_degerleri().iter().all(|(_, k, _)| deger_bul(&m, k).map_or(true, |v| v == "default"))
}

pub fn onayar_yaz(dosya: &Path, i: usize, kart: Kart, vram_gb: f32) -> std::io::Result<()> {
    yaz(dosya, &onayar_degerleri(i, kart, vram_gb))
}

/// Dosyadaki değer (yoksa "default").
pub fn deger(dosya: &Path, anahtar: &str) -> String {
    fs::read_to_string(dosya).ok().and_then(|m| deger_bul(&m, anahtar)).unwrap_or_else(|| "default".into())
}

/// Ana ayarlar (Grafik sayfasının ilk sekmesi), sırayla.
pub const ANA: &[&str] = &["upscaler", "upscaler_mode", "frame_generation", "frame_generator", "reflex", "texture_detail",
                           "upscaler_sharpening", "motion_blur", "gamma"];

/// Bir ayarın gösterimi: tablo + dosyadaki güncel değer, geçerli değerler ve (İngilizcede) larp'ın açıklaması.
pub struct Satir {
    pub anahtar: &'static str,
    pub bolum: &'static str,
    pub ad: String,
    pub aciklama: String,
    pub deger: String,
    pub degerler: Vec<String>,
    pub grup: u8,
}

pub fn satirlar(dosya: &Path) -> Vec<Satir> {
    let dosyadan = oku(dosya);
    let en = crate::dil::en();
    crate::tablo::TUM
        .iter()
        .map(|t| {
            let d = dosyadan.iter().find(|a| a.anahtar == t.anahtar);
            let degerler = d.map(|d| d.degerler.clone()).filter(|v| v.len() >= 2).unwrap_or_else(|| crate::tablo::degerler(t));
            Satir {
                anahtar: t.anahtar,
                bolum: t.bolum,
                ad: if en { t.en.to_string() } else { t.ad.to_string() },
                aciklama: if en {
                    d.map(|d| d.aciklama.split(". ").next().unwrap_or("").trim_end_matches('.').to_string()).filter(|s| !s.is_empty())
                        .unwrap_or_default()
                } else {
                    t.aciklama.to_string()
                },
                deger: d.map(|d| d.deger.clone()).unwrap_or_else(|| "default".into()),
                degerler,
                grup: t.grup,
            }
        })
        .collect()
}

/// Değerin ekranda okunuşu.
pub fn deger_adi(v: &str) -> String {
    let en = crate::dil::en();
    match v {
        "default" => if en { "Game's own" } else { "Oyunun kendi" }.into(),
        "off" => if en { "Off" } else { "Kapalı" }.into(),
        "on" => if en { "On" } else { "Açık" }.into(),
        "boost" => if en { "Boost" } else { "Güçlü" }.into(),
        "dlss" => "DLSS".into(),
        "fsr" => "FSR".into(),
        "quality" => if en { "Quality" } else { "Kalite" }.into(),
        "balanced" => if en { "Balanced" } else { "Dengeli" }.into(),
        "performance" => if en { "Performance" } else { "Performans" }.into(),
        "ultra performance" => if en { "Ultra performance" } else { "Ultra performans" }.into(),
        "full" => if en { "Full" } else { "Tam" }.into(),
        "1 level down" => if en { "1 level down" } else { "1 seviye düşük" }.into(),
        "2 levels down" => if en { "2 levels down" } else { "2 seviye düşük" }.into(),
        "low" => if en { "Low" } else { "Düşük" }.into(),
        "medium" => if en { "Medium" } else { "Orta" }.into(),
        "high" => if en { "High" } else { "Yüksek" }.into(),
        "ultra" => "Ultra".into(),
        x if !en => x.replace('.', ","),
        x => x.into(),
    }
}

/// Birbirine bağlı ayarların tutarlılığı: kullanıcıya sade dille ne yanlış, Rampa ne düzeltecek.
pub struct Sorun {
    pub metin: String,
    pub duzeltme: Vec<(&'static str, &'static str, String)>,
}

pub fn tutarlilik(dosya: &Path, kart: Kart) -> Vec<Sorun> {
    let m = fs::read_to_string(dosya).unwrap_or_default();
    let al = |k: &str| deger_bul(&m, k).unwrap_or_else(|| "default".into());
    let mut v = Vec::new();
    let fg = al("frame_generation");
    let olc = al("upscaler");
    let uretici = al("frame_generator");
    let iyi_olc = if kart == Kart::Diger { "fsr" } else { "dlss" };
    if fg != "off" && fg != "default" && (olc == "off" || olc == "default") {
        v.push(Sorun {
            metin: t!("Kare üretimi açık ama ölçekleyici kapalı: bu hâliyle kare üretimi çalışmaz.",
                      "Frame generation is on but the upscaler is off: frame generation can't work like this."),
            duzeltme: vec![("picture", "upscaler", iyi_olc.into())],
        });
    }
    if fg != "off" && fg != "default" && uretici == "dlss" && kart != Kart::RtxYeni && !matches!(fg.as_str(), "3x" | "4x" | "5x" | "6x") {
        v.push(Sorun {
            metin: t!("Kare üretici DLSS seçili ama DLSS kare üretimi yalnız RTX 40/50'de çalışır. FSR'a geçmeli.",
                      "The frame generator is DLSS, but DLSS frame generation only works on RTX 40/50. Switch to FSR."),
            duzeltme: vec![("picture", "frame_generator", "fsr".into())],
        });
    }
    // 2x'ten fazlası: RTX 40/50 (ya da MFG Unlocker) dışında yalnız larp'ın MVFG'si yapar; FSR en çok 2x,
    // varsayılan da RTX 30'da FSR'a düşer → oyuncu 6x seçse de 2x görür
    let cok = matches!(fg.as_str(), "3x" | "4x" | "5x" | "6x");
    if cok && kart != Kart::RtxYeni && matches!(uretici.as_str(), "default" | "fsr" | "dlss") {
        v.push(Sorun {
            metin: t!("Kare üretimi {} ama bu kartta FSR/DLSS en çok 2x yapar: üretici MVFG yapıldı.",
                      "Frame generation is {} but FSR/DLSS does at most 2x on this card: switched the generator to MVFG.", fg),
            duzeltme: vec![("picture", "frame_generator", "mvfg".into())],
        });
        return v;
    }
    if olc == "dlss" && kart == Kart::Diger {
        v.push(Sorun {
            metin: t!("Ölçekleyici DLSS ama ekran kartın DLSS desteklemiyor. FSR'a geçmeli.",
                      "The upscaler is DLSS but your card doesn't support DLSS. Switch to FSR."),
            duzeltme: vec![("picture", "upscaler", "fsr".into())],
        });
    }
    v
}

/// Mevcut ayarların tahmini VRAM kullanımı (GB) — Vertex bellek sayım modeli:
/// hedefler + dokular/sürücü tabanı + çözünürlük + ölçekleyici + kare üretimi + ışın izleme.
pub fn vram_tahmin(dosya: &Path, series_x: bool, res: &str, gimzzy_rt: &str) -> f32 {
    let m = fs::read_to_string(dosya).unwrap_or_default();
    let al = |k: &str| deger_bul(&m, k).unwrap_or_else(|| "default".into());
    let mut gb = if series_x { 5.4f32 } else { 4.2 };
    let r = res.to_ascii_lowercase();
    if r.contains("3840") || r.contains("2160") {
        gb += 1.9;
    } else if r.contains("2560") || r.contains("1440") {
        gb += 0.7;
    } else if r.contains("960") || r.contains("540") || r.contains("1024") || r.contains("576") {
        gb -= 0.6;
    } else if r.contains("1280") || r.contains("720") {
        gb -= 0.4;
    } else if r.contains("1366") || r.contains("1600") {
        gb -= 0.2;
    }
    let olc = al("upscaler");
    if olc != "off" && olc != "default" {
        gb += 0.65;
    }
    let fg = al("frame_generation");
    if fg != "off" && fg != "default" {
        gb += 0.45;
    }
    let rt_kapali = gimzzy_rt == "off"
        || (al("rt_directional_shadows") == "low"
            && al("rt_local_shadows") == "low"
            && al("rt_lod_light_shadows") == "off"
            && al("rt_dynamic_shadows") == "off");
    if !rt_kapali {
        gb += if gimzzy_rt == "reduced" { 0.45 } else { 0.9 };
    }
    match al("texture_detail").as_str() {
        "1 level down" => gb -= 0.7,
        "2 levels down" => gb -= 1.3,
        _ => {}
    }
    gb.max(2.5)
}

/// Tahmini VRAM kartın %90'ını aşıyorsa sade Türkçe/İngilizce uyarı döner.
pub fn vram_uyari(dosya: &Path, series_x: bool, res: &str, gimzzy_rt: &str, kart_vram_gb: f32) -> Option<String> {
    if kart_vram_gb <= 0.5 {
        return None;
    }
    let t_gb = vram_tahmin(dosya, series_x, res, gimzzy_rt);
    if t_gb <= kart_vram_gb * 0.90 {
        return None;
    }
    let fmt = |v: f32| format!("{v:.1}").replace('.', if crate::dil::en() { "." } else { "," });
    Some(t!(
        "VRAM uyarısı: bu ayarlar yaklaşık {} GB ister, kartın {:.0} GB (%90 üstü). Takılma olursa Series S, daha düşük çözünürlük ya da 1 seviye düşük doku seç.",
        "VRAM warning: these settings need about {} GB on your {:.0} GB card (over 90%). If it stutters, switch to Series S, lower resolution, or 1 level down textures.",
        fmt(t_gb),
        kart_vram_gb
    ))
}

#[cfg(test)]
mod test {
    use super::*;

    fn gecici(ad: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("rampa-grafik-{ad}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d.join("settings.ini")
    }

    const ORNEK: &str = "; baş\r\n[picture]\r\n\r\n; Upscaler. What upscales the picture.\r\n; Values: default, off, dlss, fsr. Takes effect at once.\r\nupscaler = default\r\n\r\n; Gamma. The picture's gamma.\r\n; Values: default, 0 to 3. Takes effect at once.\r\ngamma = default\r\n\r\n[untested]\r\n\r\n; Tree quality. Quality of trees.\r\n; Values: default, low, medium, high, ultra. Takes effect at once.\r\ntree_quality = low\r\n";

    #[test]
    fn eski_elle_degerler_bir_kez_temizlenir() {
        let f = gecici("eski");
        fs::write(&f, "[picture]\r\nupscaler = dlss\r\n\r\n[untested]\r\nlod_scale = 0.25\r\nsmall_cull_threshold = 4\r\ntree_quality = low\r\n").unwrap();
        assert!(eski_elle_temizle(&f));
        assert_eq!(deger(&f, "lod_scale"), "default");
        assert_eq!(deger(&f, "small_cull_threshold"), "default");
        assert_eq!(deger(&f, "tree_quality"), "low", "hazır ayarın larp seçeneğine dokunulmaz");
        assert_eq!(deger(&f, "upscaler"), "dlss");
        // sonra F10'dan verilen değer kalır
        yaz(&f, &[("untested", "lod_scale", "0.5".into())]).unwrap();
        assert!(!eski_elle_temizle(&f));
        assert_eq!(deger(&f, "lod_scale"), "0.5");
    }

    #[test]
    fn klasik_her_seyi_varsayilana_alir() {
        let f = gecici("klasik");
        onayar_yaz(&f, 0, Kart::Rtx, 8.0).unwrap();
        assert!(!klasik_mi(&f));
        yaz(&f, &klasik_degerleri()).unwrap();
        assert!(klasik_mi(&f));
        assert!(onayar_bul(&f, Kart::Rtx, 8.0).is_none(), "Klasik hiçbir hazır ayara benzemez");
        assert_eq!(deger(&f, "frame_generation"), "default");
    }

    #[test]
    fn rtx30_6x_mvfg_olur() {
        let f = gecici("mvfg");
        fs::write(&f, "[picture]
upscaler = dlss
frame_generation = 6x
frame_generator = default
").unwrap();
        let s = tutarlilik(&f, Kart::Rtx);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].duzeltme[0].2, "mvfg");
        assert!(tutarlilik(&f, Kart::RtxYeni).is_empty(), "RTX 40/50'de dokunulmaz");
        fs::write(&f, "[picture]
upscaler = dlss
frame_generation = 2x
frame_generator = fsr
").unwrap();
        assert!(tutarlilik(&f, Kart::Rtx).is_empty(), "2x FSR doğru");
    }

    #[test]
    fn yorumlardan_degerler_okunur() {
        let f = gecici("oku");
        fs::write(&f, ORNEK).unwrap();
        let a = oku(&f);
        assert_eq!(a.len(), 3);
        assert_eq!(a[0].anahtar, "upscaler");
        assert_eq!(a[0].ad, "Upscaler");
        assert_eq!(a[0].degerler, ["default", "off", "dlss", "fsr"]);
        assert_eq!(a[1].degerler, ["default", "0", "1", "2", "3"]);
        assert_eq!(a[2].bolum, "untested");
    }

    #[test]
    fn onayar_yazilir_bulunur_yorumlar_korunur() {
        let f = gecici("yaz");
        fs::write(&f, ORNEK).unwrap();
        for kart in [Kart::Rtx, Kart::RtxYeni, Kart::Diger] {
            for i in 0..ONAYAR.len() {
                onayar_yaz(&f, i, kart, 8.0).unwrap();
                assert_eq!(onayar_bul(&f, kart, 8.0), Some(i), "{kart:?} {i}");
                assert!(tutarlilik(&f, kart).is_empty(), "hazır ayar kendi içinde tutarlı olmalı: {kart:?} {i}");
            }
        }
        let m = fs::read_to_string(&f).unwrap();
        assert!(m.contains("; Values: default, off, dlss, fsr. Takes effect at once.\r\nupscaler = default\r\n"), "ölçekleyiciye dokunmaz");
        assert!(!m.contains("frame_generation") && !m.contains("reflex"), "kare üretimine ve Reflex'e dokunmaz");
        assert!(m.contains("gamma = default\r\n"), "hazır ayar gamma'ya dokunmaz");
        // eksik anahtarlar kendi bölümüne eklendi, [picture] olanlar [untested]'a düşmedi
        let p = m.find("[picture]").unwrap();
        let u = m.find("[untested]").unwrap();
        let fg = m.find("upscaler_mode = ").unwrap();
        let lod = m.find("lod_scale = default").unwrap();
        assert!(p < fg && fg < u && u < lod);
        assert!(f.with_extension("ini.rampa-yedek").exists());
    }

    #[test]
    fn dosya_yoksa_olusur() {
        let f = gecici("yok");
        onayar_yaz(&f, 1, Kart::Rtx, 8.0).unwrap();
        assert_eq!(onayar_bul(&f, Kart::Rtx, 8.0), Some(1));
        // 4 GB kart: dokular iki seviye düşük, yine aynı ayar olarak tanınır
        onayar_yaz(&f, 3, Kart::Diger, 4.0).unwrap();
        assert_eq!(deger(&f, "texture_detail"), "2 levels down");
        assert_eq!(onayar_bul(&f, Kart::Diger, 4.0), Some(3));
        assert_eq!(deger(&f, "frame_generation"), "default");
        // eski sürümün elle değerleri hazır ayarla varsayılana döner; o hâliyle hiçbir hazır ayara benzemez
        yaz(&f, &[("untested", "lod_scale", "0.25".into())]).unwrap();
        assert!(onayar_bul(&f, Kart::Diger, 4.0).is_none());
        onayar_yaz(&f, 0, Kart::Diger, 4.0).unwrap();
        assert_eq!(deger(&f, "lod_scale"), "default");
    }

    #[test]
    fn kare_uretimi_sorunu_bulunur_ve_duzelir() {
        let f = gecici("fg");
        fs::write(&f, "[picture]\r\nupscaler = off\r\nframe_generation = 2x\r\nframe_generator = dlss\r\n").unwrap();
        let s = tutarlilik(&f, Kart::Rtx);
        assert_eq!(s.len(), 2, "ölçekleyici kapalı + RTX 30'da DLSS üretici");
        let d: Vec<_> = s.iter().flat_map(|s| s.duzeltme.clone()).collect();
        yaz(&f, &d).unwrap();
        assert!(tutarlilik(&f, Kart::Rtx).is_empty());
        // RTX 4060: DLSS kare üretimi doğru, ölçekleyici açık olmalı
        fs::write(&f, "[picture]\r\nupscaler = default\r\nframe_generation = 2x\r\nframe_generator = dlss\r\n").unwrap();
        assert_eq!(tutarlilik(&f, Kart::RtxYeni).len(), 1);
    }

    #[test]
    fn kart_turleri() {
        assert_eq!(kart_turu("NVIDIA GeForce RTX 3070 Ti Laptop GPU"), Kart::Rtx);
        assert_eq!(kart_turu("NVIDIA GeForce RTX 4060"), Kart::RtxYeni);
        assert_eq!(kart_turu("NVIDIA GeForce RTX 5090"), Kart::RtxYeni);
        assert_eq!(kart_turu("NVIDIA GeForce GTX 1660 SUPER"), Kart::Diger);
        assert_eq!(kart_turu("AMD Radeon RX 7800 XT"), Kart::Diger);
    }

    #[test]
    fn vram_tahmin_ve_uyari_hesabi() {
        let f = gecici("vram");
        // Series X + 4K + DLSS + FG + RT açık -> 8 GB kartta %90 üstü uyarı verir
        fs::write(&f, "[picture]\r\nupscaler = dlss\r\nframe_generation = 2x\r\ntexture_detail = full\r\n").unwrap();
        let agir = vram_tahmin(&f, true, "3840x2160", "full");
        assert!(agir > 8.0, "Series X 4K RT tahmini 8 GB üstü olmalı: {agir}");
        assert!(vram_uyari(&f, true, "3840x2160", "full", 8.0).is_some());
        assert!(vram_uyari(&f, true, "3840x2160", "full", 16.0).is_none());
        // Series S + 720p + 2 seviye düşük doku + RT kapalı -> rahat, uyarı yok
        fs::write(&f, "[picture]\r\nupscaler = dlss\r\ntexture_detail = 2 levels down\r\n").unwrap();
        let hafif = vram_tahmin(&f, false, "1280x720", "off");
        assert!(hafif < 4.5, "Series S 720p düşük doku tahmini hafif olmalı: {hafif}");
        assert!(vram_uyari(&f, false, "1280x720", "off", 8.0).is_none());
    }
}
