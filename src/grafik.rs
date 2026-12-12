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
    Onayar { ad: "Patates", ad_en: "Potato", ozet: "En yüksek FPS, titreşmesiz. Zayıf kart, 4-6 GB VRAM ya da 12-16 GB RAM için.",
             ozet_en: "Maximum FPS without flicker. For weak GPUs, 4-6 GB VRAM or 12-16 GB RAM.",
             kalite: "low", mod_: "ultra performance", doku: "1 level down", agirlik: 1.0 },
    Onayar { ad: "Performans", ad_en: "Performance", ozet: "Akıcılık önce, shader ve dokular net. 6-8 GB kart ya da 16 GB RAM için doğru seçim.",
             ozet_en: "Smoothness first, sharp textures & no shader flicker. Ideal for 6-8 GB GPUs or 16 GB RAM.",
             kalite: "low", mod_: "performance", doku: "1 level down", agirlik: 0.9 },
    Onayar { ad: "Dengeli", ad_en: "Balanced", ozet: "Görüntü ve akıcılık arası. 8-10 GB kart ve 16-32 GB RAM.",
             ozet_en: "Between looks and smoothness. 8-10 GB GPUs and 16-32 GB RAM.",
             kalite: "medium", mod_: "balanced", doku: "full", agirlik: 0.78 },
    Onayar { ad: "Kalite", ad_en: "Quality", ozet: "Daha net, daha uzak görüş. 12 GB güçlü kart ve 32 GB RAM.",
             ozet_en: "Sharper, farther view. A strong 12 GB card and 32 GB of RAM.",
             kalite: "high", mod_: "quality", doku: "full", agirlik: 0.64 },
    Onayar { ad: "Ultra", ad_en: "Ultra", ozet: "Her şey en yüksekte. 16 GB kart (RTX 4080 ve üstü), 32 GB RAM.",
             ozet_en: "Everything maxed. 16 GB cards (RTX 4080 and up), 32 GB of RAM.",
             kalite: "ultra", mod_: "quality", doku: "full", agirlik: 0.5 },
];

/// Güvenli FPS anahtarları: low/medium'a alınınca shader titremesi ya da yol/kıyafet bulanıklığı yapmaz.
const KALITE_GUVENLI: &[&str] = &[
    "directional_shadow_quality", "local_shadow_quality", "mirror_quality", "particle_quality",
    "tessellation", "volumetrics_quality", "water_quality", "decal_quality", "fur_display_quality",
    "hair_gpu_memory_budget", "hair_simulation_quality", "shadow_alpha_shadow_quality",
    "shadow_grass_shadows", "shadow_soft_shadows", "tree_quality", "imposter_quality",
    "volumetrics_lighting_quality", "water_lighting_quality", "water_simulation_quality",
    "water_surface_wave_sim_quality", "water_tessellation_quality",
];

/// Hassas RT/GI/BVH, kumaş/yüzey shader ve doku akışı anahtarları: `low` yapılınca gölge/gömlek
/// titremesi (flickering) ve sürüşte yol dokusu bulanıklığı yapar (Gimzzy V4 `rt_directional_shadows = low`'u
/// reddeder). Patates/Performans/Dengeli'de oyunun kendi titremesiz varsayılanında (`default`) tutulur.
const KALITE_HASSAS: &[&str] = &[
    "rt_directional_shadows", "rt_local_shadows", "bvh_quality", "global_illumination_quality",
    "lighting_quality", "reflection_quality", "alpha_transmission", "subsurface_scatter_quality",
    "deepsurface_quality", "pom_quality", "timecycle_quality", "texture_quality",
    "texture_streaming_quality", "ped_max_texture_quality", "ped_prop_max_texture_quality",
    "vehicle_max_texture_quality", "weapon_max_texture_quality",
];

/// Hazır ayarın yazdığı tüm anahtarlar: (bölüm, anahtar, değer). Karta ve kartın belleğine göre uyarlanır:
/// bellek 5.5 GB'tan azsa dokular iki, 7.5 GB'tan azsa en az bir seviye düşük. `vram_gb` 0 = bilinmiyor.
pub fn onayar_degerleri(i: usize, _kart: Kart, vram_gb: f32) -> Vec<(&'static str, &'static str, String)> {
    let o = &ONAYAR[i];
    let doku = match vram_gb {
        g if g > 0.0 && g < 5.5 => "2 levels down",
        g if g > 0.0 && g < 7.5 && o.doku == "full" => "1 level down",
        _ => o.doku,
    };
    let hassas = if i < 3 { "default" } else { o.kalite };
    let mut v: Vec<(&str, &str, String)> = vec![("picture", "upscaler_mode", o.mod_.into()), ("picture", "texture_detail", doku.into())];
    for k in KALITE_GUVENLI {
        v.push(("untested", k, o.kalite.into()));
    }
    for k in KALITE_HASSAS {
        v.push(("untested", k, hassas.into()));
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

/// larp v1.2.4 (main) yeniden adlandırılan settings.ini anahtarları: (eski, yeni).
/// Rampa her iki adı da okur; dosyada hangi ad varsa onun üstüne yazar (çift satır oluşmaz).
pub const YENIDEN_ADLANDIRILAN: &[(&str, &str)] = &[
    ("lod_scale", "object_detail_distance"),
    ("tex_lod_scale_global", "texture_distance_all"),
    ("tex_lod_scale_mat_high", "texture_distance_high_mat"),
    ("tex_lod_scale_mat_med", "texture_distance_medium_mat"),
    ("tex_lod_scale_mat_low", "texture_distance_low_mat"),
    ("tex_lod_scale_buildings", "texture_distance_buildings"),
    ("tex_lod_scale_objects", "texture_distance_objects"),
    ("tex_lod_scale_hd", "texture_distance_hd_models"),
    ("tex_lod_scale_orphan_hd", "texture_distance_lone_hd"),
    ("tex_lod_scale_lod", "texture_distance_distant"),
    ("tex_lod_scale_slod1", "texture_distance_far_1"),
    ("tex_lod_scale_slod2", "texture_distance_far_2"),
    ("tex_lod_scale_slod3", "texture_distance_far_3"),
    ("tex_lod_scale_slod4", "texture_distance_far_4"),
    ("max_tex_upgrades_per_frame", "texture_upgrades_a_frame"),
    ("decoration_resolution_shift", "decoration_texture_shift"),
    ("manual_mip_bias", "texture_level_bias"),
    ("ped_max_texture_quality", "people_texture_limit"),
    ("ped_prop_max_texture_quality", "people_props_texture_limit"),
    ("vehicle_max_texture_quality", "vehicle_texture_limit"),
    ("weapon_max_texture_quality", "weapon_texture_limit"),
];

/// İki settings.ini anahtarı aynı ayarı mı gösteriyor (larp eski ↔ yeni ad eşlemesi dahil).
fn anahtar_eslesir(a: &str, b: &str) -> bool {
    a == b
        || YENIDEN_ADLANDIRILAN
            .iter()
            .any(|&(eski, yeni)| (a == eski && b == yeni) || (a == yeni && b == eski))
}

/// larp-dilih'in kendi notu (#180, larp.exe): "16 x 16 blocks with soft or lamp shadows above Low"; güneş gölgesi
/// Low'da da bloklu ("its Low gives blocky tiles"). Rampa bu ayarlara kendiliğinden dokunmaz: uyarır, oyuncu
/// Düzelt'e basarsa dilih'in kendi "Auto"sundaki sınırlara çeker.
pub fn dilih_golge(dosya: &Path) -> Option<(String, Vec<(&'static str, &'static str, String)>)> {
    let m = fs::read_to_string(dosya).ok()?;
    let ust = |k: &str| deger_bul(&m, k).is_some_and(|v| matches!(v.as_str(), "medium" | "high" | "ultra"));
    let mut neler = Vec::new();
    let mut duz = Vec::new();
    if ust("rt_local_shadows") {
        neler.push(t!("lamba gölgeleri", "lamp shadows"));
        duz.push(("untested", "rt_local_shadows", "low".to_string()));
    }
    if ust("shadow_soft_shadows") {
        neler.push(t!("yumuşak gölgeler", "soft shadows"));
        duz.push(("untested", "shadow_soft_shadows", "low".to_string()));
    }
    let gunes_dusuk = deger_bul(&m, "rt_directional_shadows").is_some_and(|v| v == "low");
    if gunes_dusuk {
        neler.push(t!("güneş gölgesi Low", "sun shadows on Low"));
        duz.push(("untested", "rt_directional_shadows", "medium".to_string()));
    }
    if duz.is_empty() {
        return None;
    }
    Some((t!("dilih'te {} zeminde siyah kareler yapar (dilih #180). Düzelt: Low'a çeker, güneşi Medium'da tutar.",
             "On dilih, {} makes black squares on the ground (dilih #180). Fix: sets them to Low, keeps the sun at Medium.",
             neler.join(", ")), duz))
}

/// Hazır ayar dilih'te: yumuşak ve lamba gölgesi en çok Low, güneş gölgesi en az Medium (#180).
pub fn dilih_golge_sinirla(v: &mut [(&'static str, &'static str, String)]) {
    for (_, k, d) in v.iter_mut() {
        match *k {
            "rt_local_shadows" | "shadow_soft_shadows" if matches!(d.as_str(), "medium" | "high" | "ultra") => *d = "low".into(),
            "rt_directional_shadows" if d == "low" => *d = "medium".into(),
            _ => {}
        }
    }
}

/// settings.ini bir larp-dilih paketinin mi (`<paket>\data\7952987A\settings.ini`).
fn dilih_dosyasi(dosya: &Path) -> bool {
    dosya.ancestors().nth(3).is_some_and(crate::larp::dilih_klasoru)
}

fn deger_bul(m: &str, anahtar: &str) -> Option<String> {
    m.lines().find_map(|l| {
        let t = l.trim();
        if t.starts_with(';') {
            return None;
        }
        let (k, v) = t.split_once('=')?;
        anahtar_eslesir(k.trim(), anahtar).then(|| v.trim().to_string())
    })
}

/// Ayar dosyasını yazar. Torrent / zip'ten çıkan `settings.ini` ve `options.ini` sık sık salt okunur (Read-Only)
/// gelir; Windows bunu "Erişim engellendi (os error 5)" diye bildirir. Önce salt okunur bayrağı kaldırılır,
/// antivirüs/dizinleyici kilitleri için kısa yeniden deneme yapılır; yine olmazsa ne yapılacağı söylenir.
pub fn guvenli_yaz(dosya: &Path, icerik: impl AsRef<[u8]>) -> std::io::Result<()> {
    let icerik = icerik.as_ref();
    let mut son = None;
    for deneme in 0..4 {
        match fs::write(dosya, icerik) {
            Ok(()) => return Ok(()),
            Err(e) => {
                let engel = e.kind() == std::io::ErrorKind::PermissionDenied || matches!(e.raw_os_error(), Some(32) | Some(33));
                if !engel {
                    return Err(e);
                }
                if let Ok(md) = fs::metadata(dosya) {
                    let mut p = md.permissions();
                    if p.readonly() {
                        p.set_readonly(false);
                        let _ = fs::set_permissions(dosya, p);
                    }
                }
                son = Some(e);
                if deneme < 3 {
                    std::thread::sleep(std::time::Duration::from_millis(250));
                }
            }
        }
    }
    let e = son.expect("en az bir deneme");
    let ad = dosya.file_name().map_or_else(String::new, |a| a.to_string_lossy().into_owned());
    let ne = if matches!(e.raw_os_error(), Some(32) | Some(33)) {
        t!(
            "{ad} başka bir program tarafından kullanılıyor (oyun açık mı?). Oyunu kapatıp tekrar dene.",
            "{ad} is in use by another program (is the game running?). Close the game and try again."
        )
    } else {
        t!(
            "{ad} yazılamadı: Windows izin vermiyor. Oyun klasörü korumalı olabilir (Windows Güvenliği → Kontrollü klasör erişimi: Rampa'ya izin ver) ya da klasör başka bir kullanıcıya ait; Rampa'yı yönetici olarak çalıştırmayı dene.",
            "Could not write {ad}: Windows denied access. The game folder may be protected (Windows Security → Controlled folder access: allow Rampa) or owned by another user; try running Rampa as administrator."
        )
    };
    Err(std::io::Error::new(e.kind(), ne))
}

/// Anahtarları yazar: varsa değeri değişir (yorumlar korunur), yoksa kendi bölümünün sonuna eklenir.
/// İlk yazımda settings.ini.rampa-yedek alınır.
pub fn yaz(dosya: &Path, kv: &[(&str, &str, String)]) -> std::io::Result<()> {
    let m = fs::read_to_string(dosya).unwrap_or_default();
    if !m.is_empty() {
        let yedek = dosya.with_extension("ini.rampa-yedek");
        if !yedek.exists() {
            guvenli_yaz(&yedek, &m)?;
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
            if let Some((a, _)) = t.split_once('=') {
                let mevcut_ad = a.trim();
                if anahtar_eslesir(mevcut_ad, k) {
                    *s = format!("{mevcut_ad} = {deger}");
                    bulundu = true;
                    break;
                }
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
    guvenli_yaz(dosya, out)
}

/// Dosya hangi hazır ayara uyuyor (None = kullanıcının kendi ayarı).
pub fn onayar_bul(dosya: &Path, kart: Kart, vram_gb: f32) -> Option<usize> {
    let m = fs::read_to_string(dosya).ok()?;
    let dilih = dilih_dosyasi(dosya);
    (0..ONAYAR.len()).find(|i| {
        let mut v = onayar_degerleri(*i, kart, vram_gb);
        if dilih {
            dilih_golge_sinirla(&mut v);
        }
        v.iter().all(|(_, k, v)| deger_bul(&m, k).as_deref().unwrap_or("default") == v.as_str())
    })
}

/// Gimzzy V4'ün yeni settings.ini'ye yazdığı kendi F10 seçimleri, bölümleriyle: Gimzzy kaynağı
/// `crates/larp-hle/src/settings/file.rs` `GIMZZY` (V4.0.4, birebir). Taze dosyada gerisi "default"; resmi larp'ın
/// taze dosyasında her anahtar "default" (`larp-src` aynı dosya, `{} = default`).
const GIMZZY_TAZE: &[(&str, &str, &str)] = &[
    ("picture", "frame_rate", "60"),
    ("picture", "frame_generation", "2x"),
    ("picture", "reflex", "on"),
    ("picture", "motion_blur", "off"),
    ("picture", "motion_blur_scale", "0.25"),
    ("picture", "fullscreen", "on"),
    ("picture", "mfg_unlocker", "on"),
    ("controls", "vehicle_camera", "on"),
    ("picture", "speckle_filter", "off"),
    ("picture", "ray_tracing", "full"),
    ("controls", "key_icons", "playstation"),
    ("untested", "desired_fps", "60"),
    ("untested", "rt_dynamic_shadows", "off"),
    ("misc", "intro_video", "off"),
    ("extras", "no_vignette", "on"),
];

/// Rampa'nın her açılışta kendisi yazdığı anahtarlar (TrueKeys / Rampa'daki tuş simgesi seçimi,
/// `baslat::gimzzy_tus_simgesi`): Klasik sayılırken bunlara bakılmaz, yoksa Klasik bir açılışta bozulmuş görünür.
const ACILISTA_RAMPA: &[&str] = &["key_icons", "keyboard_prompts"];

/// Bir anahtarın paketin taze settings.ini'sindeki değeri.
fn taze_deger(k: &str, gimzzy_v4: bool) -> &'static str {
    GIMZZY_TAZE.iter().find(|(_, g, _)| gimzzy_v4 && *g == k).map_or("default", |(_, _, v)| *v)
}

/// Dosyadaki ayar satırları: (anahtar, değer); değerin sonundaki `;`/`#` yorumu atılır.
fn satir_degerleri(m: &str) -> Vec<(String, String)> {
    m.lines()
        .filter_map(|l| {
            let t = l.trim();
            if t.starts_with(';') || t.starts_with('#') || t.starts_with('[') {
                return None;
            }
            let (k, v) = t.split_once('=')?;
            let v = v.split(|c| c == ';' || c == '#').next().unwrap_or("").trim();
            Some((k.trim().to_string(), v.to_string()))
        })
        .filter(|(k, _)| !k.is_empty())
        .collect()
}

/// Klasik'in tabanı: hangi paket. larp-dilih'te settings.ini'nin bir kısmını dilih başlatıcısı (larp-launcher)
/// somut değerlerle yazar ve "default"u kabul etmez (`Settings.Pull` yalnız listedeki değeri alır, sonraki Play'de
/// kendi değerini geri yazar): Klasik bu anahtarlara dokunmaz, onlar dilih'te "paketin hali"dir.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Taban {
    pub gimzzy_v4: bool,
    pub dilih: bool,
    pub vodka: bool,
}

impl Taban {
    pub const GIMZZY_V4: Taban = Taban { gimzzy_v4: true, dilih: false, vodka: false };
    pub const DILIH: Taban = Taban { gimzzy_v4: false, dilih: true, vodka: false };
    pub const VODKA: Taban = Taban { gimzzy_v4: false, dilih: false, vodka: true };

    pub fn of(p: &crate::larp::Paket) -> Taban {
        Taban { gimzzy_v4: p.gimzzy_v4(), dilih: p.dilih(), vodka: p.vodka() }
    }

    /// Kare sınırını paketin options.ini'si veriyor mu (resmi larp, larp-amd, SAS-CNF, Gimzzy V2/V3: launch.ps1
    /// `LARP_FRAME_RATE`). Rampa o değeri her Oyna'da settings.ini'ye yazar; Klasik sayılırken ona bakılmaz.
    /// VODKA'da (başlatıcısı dokunmaz) ve Gimzzy V4'te ([`GIMZZY_TAZE`]) sayılır.
    fn kare_paketten(&self) -> bool {
        !self.vodka && !self.gimzzy_v4
    }

    pub fn korunur(&self, k: &str) -> bool {
        self.dilih && DILIH_BASLATICI.iter().any(|a| anahtar_eslesir(a, k))
    }
}

/// larp-dilih başlatıcısının (larp-launcher `Settings.Push`) settings.ini'ye yazdığı anahtarlar.
pub const DILIH_BASLATICI: &[&str] = &[
    "resolution", "upscaler", "upscaler_mode", "frame_generation", "frame_rate", "first_person",
    "upscaler_sharpening", "exposure", "texture_detail", "hud_placement", "hud_scale", "perf_position",
    "perf_size", "pad_rumble", "ds_triggers", "ds_trigger_strength", "ds_haptics", "ds_lightbar",
    "mouse_sensitivity", "aim_sensitivity", "vehicle_sensitivity", "vram_limit", "frame_generator",
    "prepare_shaders", "rt_directional_shadows", "rt_local_shadows", "bvh_quality", "rt_dynamic_shadows",
    "rt_lod_light_shadows",
];

/// Klasik: settings.ini paketin kutudan çıktığı hale döner, hiçbir ayar korunmaz (08.12, Yiğit). Resmi larp'ta her
/// anahtar "default"; Gimzzy V4'te Gimzzy'nin kendi seçimleri ([`GIMZZY_TAZE`]) ve gerisi "default". Yorumlar ve
/// sıra kalır; önceki dosya her seferinde settings.ini.klasik-oncesi'ne yazılır. Dosya yoksa dokunulmaz: oyun ilk
/// açılışta taze olanı kendisi yazar.
pub fn klasik_yaz(dosya: &Path, taban: Taban) -> std::io::Result<()> {
    let gimzzy_v4 = taban.gimzzy_v4;
    let Ok(m) = fs::read_to_string(dosya) else { return Ok(()) };
    guvenli_yaz(&dosya.with_extension("ini.klasik-oncesi"), &m)?;
    let anahtarlar = satir_degerleri(&m);
    let mut kv: Vec<(&str, &str, String)> = anahtarlar
        .iter()
        .filter(|(k, _)| !taban.korunur(k))
        .map(|(k, _)| ("picture", k.as_str(), taze_deger(k, gimzzy_v4).to_string()))
        .collect();
    if gimzzy_v4 {
        kv.extend(GIMZZY_TAZE.iter().map(|(b, k, v)| (*b, *k, v.to_string())));
    }
    yaz(dosya, &kv)
}

/// Dosya Klasik mi (paketin taze hali): her satır taze değerinde, Gimzzy V4'te Gimzzy'nin her seçimi yerinde.
/// Rampa'nın açılışta yazdıkları ([`ACILISTA_RAMPA`]) sayılmaz. Dosya yoksa Klasik (oyun taze olanı yazacak).
pub fn klasik_mi(dosya: &Path, taban: Taban) -> bool {
    let gimzzy_v4 = taban.gimzzy_v4;
    let Ok(m) = fs::read_to_string(dosya) else { return true };
    let satirlar = satir_degerleri(&m);
    let sayilir = |k: &str| {
        !ACILISTA_RAMPA.iter().any(|a| anahtar_eslesir(a, k))
            && !taban.korunur(k)
            && !(taban.kare_paketten() && anahtar_eslesir("frame_rate", k))
    };
    satirlar.iter().filter(|(k, _)| sayilir(k)).all(|(k, v)| v == taze_deger(k, gimzzy_v4))
        && (!gimzzy_v4
            || GIMZZY_TAZE.iter().filter(|(_, k, _)| sayilir(k)).all(|(_, k, v)| {
                satirlar.iter().find(|(a, _)| anahtar_eslesir(a, k)).map_or("default", |(_, d)| d.as_str()) == *v
            }))
}

pub fn onayar_yaz(dosya: &Path, i: usize, kart: Kart, vram_gb: f32) -> std::io::Result<()> {
    let mut v = onayar_degerleri(i, kart, vram_gb);
    if dilih_dosyasi(dosya) {
        dilih_golge_sinirla(&mut v);
    }
    yaz(dosya, &v)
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
    satirlar_exe(dosya, None)
}

/// Grafik listesi: Rampa'nın tablosu (Türkçe ad ve açıklama) + portun exe'sindeki katalog (`katalog.rs`). Katalogdaki
/// seçenekler o portun gerçekte kabul ettikleri (dosyada "Values:" yorumu yoksa da); tabloda olmayan her ayar (portun
/// yeni eklediği) "Portun diğer ayarları" grubunda, portun kendi etiketi ve açıklamasıyla görünür.
pub fn satirlar_exe(dosya: &Path, exe: Option<&Path>) -> Vec<Satir> {
    let dosyadan = oku(dosya);
    let katalog = exe.map(crate::katalog::oku).unwrap_or_default();
    let en = crate::dil::en();
    let kat = |k: &str| katalog.iter().find(|g| anahtar_eslesir(g.anahtar, k));
    let cevir = |t: &'static crate::tablo::Tanim, d: Option<&Ayar>| {
        let degerler = d
            .map(|d| d.degerler.clone())
            .filter(|v| v.len() >= 2)
            .or_else(|| kat(t.anahtar).filter(|g| !g.degerler.is_empty()).map(|g| varsayilanli(&g.degerler)))
            .unwrap_or_else(|| crate::tablo::degerler(t));
        Satir {
            anahtar: t.anahtar,
            bolum: t.bolum,
            ad: if en { t.en.to_string() } else { t.ad.to_string() },
            aciklama: if en {
                d.map(|d| d.aciklama.split(". ").next().unwrap_or("").trim_end_matches('.').to_string()).filter(|s| !s.is_empty())
                    .or_else(|| kat(t.anahtar).map(|g| ilk_cumle(&g.aciklama)))
                    .unwrap_or_default()
            } else {
                t.aciklama.to_string()
            },
            deger: d.map(|d| d.deger.clone()).unwrap_or_else(|| "default".into()),
            degerler,
            grup: t.grup,
        }
    };
    let mut v: Vec<Satir> = crate::tablo::TUM
        .iter()
        .map(|t| cevir(t, dosyadan.iter().find(|a| anahtar_eslesir(&a.anahtar, t.anahtar))))
        .collect();
    // Gimzzy V4'e özel ayarlar: yalnız settings.ini'de varsa (veya Gimzzy V4 ise) listelenir
    for t in crate::tablo::GIMZZY_TUM {
        if let Some(d) = dosyadan.iter().find(|a| a.anahtar == t.anahtar) {
            v.push(cevir(t, Some(d)));
        }
    }
    // Rampa'nın tablosunda olmayan, portun kendi kataloğundaki ayarlar (yeni larp/dilih/VODKA ayarları)
    let son_grup = (crate::tablo::GRUPLAR.len() - 1) as u8;
    for g in katalog.iter() {
        if g.degerler.is_empty() || v.iter().any(|s| anahtar_eslesir(s.anahtar, g.anahtar)) {
            continue;
        }
        let d = dosyadan.iter().find(|a| anahtar_eslesir(&a.anahtar, g.anahtar));
        v.push(Satir {
            anahtar: g.anahtar,
            bolum: g.bolum,
            ad: g.ad.clone(),
            aciklama: ilk_cumle(&g.aciklama),
            deger: d.map(|d| d.deger.clone()).unwrap_or_else(|| "default".into()),
            degerler: varsayilanli(&g.degerler),
            grup: son_grup,
        });
    }
    v
}

/// Katalog seçeneklerinin başına oyunun kendi değeri ("default") konur.
fn varsayilanli(d: &[String]) -> Vec<String> {
    let mut v = vec!["default".to_string()];
    v.extend(d.iter().filter(|x| x.as_str() != "default").cloned());
    v
}

/// Uzun açıklamanın ilk cümlesi (satıra sığsın).
fn ilk_cumle(s: &str) -> String {
    let i = s.find(". ").map_or(s.len(), |i| i + 1);
    s[..i].trim().to_string()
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
        "dlss-rr" => "DLSS RR".into(),
        "fsr" => "FSR".into(),
        "dittosr" | "ditto" => "DittoSR".into(),
        "mvfg" => "MVFG".into(),
        "skodar" => "Skodar (DLSS)".into(),
        "auto" => if en { "Auto" } else { "Otomatik" }.into(),
        "keyboard" => if en { "Keyboard" } else { "Klavye" }.into(),
        "playstation" => "PlayStation".into(),
        "no cap" => if en { "No cap" } else { "Sınırsız" }.into(),
        "2gb" => "2 GB".into(),
        "3gb" => "3 GB".into(),
        "4gb" => "4 GB".into(),
        "6gb" => "6 GB".into(),
        "native" => if en { "Native" } else { "Doğal (1:1)" }.into(),
        "ultra quality" => if en { "Ultra quality" } else { "Ultra kalite" }.into(),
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
    tutarlilik_fg(dosya, kart, kart == Kart::RtxYeni)
}

/// `dlss_fg_var`: RTX 40/50 veya MFG Unlocker / HelixSR FG kuruluysa `true` (DLSS kare üretimi 2x-6x geçerli).
pub fn tutarlilik_fg(dosya: &Path, kart: Kart, dlss_fg_var: bool) -> Vec<Sorun> {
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
    if fg != "off" && fg != "default" && matches!(uretici.as_str(), "dlss" | "skodar") && !dlss_fg_var && !matches!(fg.as_str(), "3x" | "4x" | "5x" | "6x") {
        v.push(Sorun {
            metin: t!("Kare üretici DLSS seçili ama DLSS kare üretimi yalnız RTX 40/50'de çalışır. FSR'a geçmeli.",
                      "The frame generator is DLSS, but DLSS frame generation only works on RTX 40/50. Switch to FSR."),
            duzeltme: vec![("picture", "frame_generator", "fsr".into())],
        });
    }
    // 2x'ten fazlası: RTX 40/50 (ya da MFG Unlocker / HelixSR FG) dışında yalnız larp'ın MVFG'si yapar; FSR en çok 2x,
    // varsayılan da RTX 30'da FSR'a düşer → oyuncu 6x seçse de 2x görür
    let cok = matches!(fg.as_str(), "3x" | "4x" | "5x" | "6x");
    if cok && !dlss_fg_var && matches!(uretici.as_str(), "default" | "fsr" | "dlss" | "skodar") {
        v.push(Sorun {
            metin: t!("Kare üretimi {} ama bu kartta FSR/DLSS en çok 2x yapar: üretici MVFG yapıldı.",
                      "Frame generation is {} but FSR/DLSS does at most 2x on this card: switched the generator to MVFG.", fg),
            duzeltme: vec![("picture", "frame_generator", "mvfg".into())],
        });
    }
    if matches!(olc.as_str(), "dlss" | "dlss-rr") && kart == Kart::Diger {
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

const PAYLASIM_ONEK: &str = "RAMPA1:";
const PAYLASIM_MAX_BAYT: usize = 65_536;
const PAYLASIM_EK_IZIN: &[&str] = &["ek_ekran", "ek_cozunurluk", "ek_hdr", "ek_bekleme", "ek_isin", "ek_ultra"];

pub(crate) fn b64_kodla(girdi: &[u8]) -> String {
    // 63. karakter '.': '_' Discord'da italik işaretidir; kod ters tırnaksız paylaşılınca alt çizgiler kopyalanan
    // metinden düşüyor, kod bozuluyordu (Discord 09.12 "ayar kodunu yapıştır diyom çalışmıyo"). Çözücü üçünü de okur.
    const TAB: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-.";
    let mut out = String::with_capacity((girdi.len() * 4 + 2) / 3);
    for c in girdi.chunks(3) {
        let b0 = c[0] as u32;
        let b1 = if c.len() > 1 { c[1] as u32 } else { 0 };
        let b2 = if c.len() > 2 { c[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TAB[((n >> 18) & 63) as usize] as char);
        out.push(TAB[((n >> 12) & 63) as usize] as char);
        if c.len() > 1 {
            out.push(TAB[((n >> 6) & 63) as usize] as char);
        }
        if c.len() > 2 {
            out.push(TAB[(n & 63) as usize] as char);
        }
    }
    out
}

pub(crate) fn b64_coz(s: &str) -> Option<Vec<u8>> {
    let val = |c: u8| -> Option<u32> {
        match c {
            b'A'..=b'Z' => Some((c - b'A') as u32),
            b'a'..=b'z' => Some((c - b'a' + 26) as u32),
            b'0'..=b'9' => Some((c - b'0' + 52) as u32),
            b'-' | b'+' => Some(62),
            b'_' | b'/' | b'.' => Some(63),
            _ => None,
        }
    };
    let bytes: Vec<u8> = s.bytes().filter(|&b| b != b'=' && !b.is_ascii_whitespace()).collect();
    if bytes.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::with_capacity(bytes.len() * 3 / 4);
    for c in bytes.chunks(4) {
        let v0 = val(c[0])?;
        let v1 = val(c[1])?;
        let v2 = if c.len() > 2 { val(c[2])? } else { 0 };
        let v3 = if c.len() > 3 { val(c[3])? } else { 0 };
        let n = (v0 << 18) | (v1 << 12) | (v2 << 6) | v3;
        out.push(((n >> 16) & 0xFF) as u8);
        if c.len() > 2 {
            out.push(((n >> 8) & 0xFF) as u8);
        }
        if c.len() > 3 {
            out.push((n & 0xFF) as u8);
        }
    }
    Some(out)
}

#[derive(serde::Serialize, serde::Deserialize)]
struct PaylasimPaketi {
    v: u8,
    x: bool,
    #[serde(default)]
    s: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    e: std::collections::BTreeMap<String, String>,
}

/// Mevcut grafik ayarlarını Discord/sohbetten tek satırda paylaşılabilen `RAMPA1:...` koduna çevirir.
pub fn ayar_kodu_olustur(dosya: &Path, series_x: bool, ek: &std::collections::BTreeMap<String, String>) -> String {
    use flate2::write::ZlibEncoder;
    use flate2::Compression;
    use std::io::Write;

    let mut s = std::collections::BTreeMap::new();
    for t in crate::tablo::TUM {
        let d = deger(dosya, t.anahtar);
        if !d.is_empty() && d != "default" {
            s.insert(t.anahtar.to_string(), d);
        }
    }
    let mut e = std::collections::BTreeMap::new();
    for (k, v) in ek {
        if PAYLASIM_EK_IZIN.contains(&k.as_str()) && !v.is_empty() && v != "default" {
            e.insert(k.clone(), v.clone());
        }
    }
    let paket = PaylasimPaketi { v: 1, x: series_x, s, e };
    let json = serde_json::to_vec(&paket).unwrap_or_default();
    let mut enc = ZlibEncoder::new(Vec::new(), Compression::best());
    let _ = enc.write_all(&json);
    let sikis = enc.finish().unwrap_or(json);
    format!("{PAYLASIM_ONEK}{}", b64_kodla(&sikis))
}

/// Panodan veya metinden gelen `RAMPA1:...` kodunu doğrular, izinli ayarları `settings.ini` ve `Ayar`'a yazar.
/// Dönen değer: uygulanan ayar sayısı.
pub fn ayar_kodu_uygula(ham: &str, dosya: &Path, a: &mut crate::ayar::Ayar, taban: Taban) -> Result<usize, String> {
    use flate2::read::ZlibDecoder;
    use std::io::Read;

    let temiz = ham.trim().trim_matches('`').trim();
    // önek büyük/küçük harf fark etmez; kod satırlara bölünmüş yapıştırılmış olabilir (telefon, Discord): önekten sonra
    // kodun alfabesindeki karakterler, aradaki boşluk ve satır sonları atlanarak, ilk başka karakterde biter
    let govde_s: String = temiz
        .to_ascii_uppercase()
        .find(PAYLASIM_ONEK)
        .map(|i| {
            temiz[i + PAYLASIM_ONEK.len()..]
                .chars()
                .filter(|c| !c.is_whitespace())
                .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '+' | '/' | '='))
                .collect()
        })
        .ok_or_else(|| t!("Panoda geçerli bir RAMPA1:... ayar kodu yok.", "Clipboard has no valid RAMPA1:... settings code."))?;
    let govde = govde_s.as_str();
    let sikis = b64_coz(govde)
        .ok_or_else(|| t!("Ayar kodu bozuk (eksik kopyalanmış olabilir).", "The settings code is corrupted (may be truncated)."))?;
    let mut dec = ZlibDecoder::new(&sikis[..]);
    let mut json = Vec::new();
    dec.by_ref()
        .take((PAYLASIM_MAX_BAYT + 1) as u64)
        .read_to_end(&mut json)
        .map_err(|_| t!("Ayar kodu açılamadı.", "Could not unpack the settings code."))?;
    if json.len() > PAYLASIM_MAX_BAYT {
        return Err(t!("Ayar kodu geçersiz (çok büyük).", "Invalid settings code (too large)."));
    }
    let paket: PaylasimPaketi = serde_json::from_slice(&json)
        .map_err(|_| t!("Ayar kodu okunamadı.", "Could not parse the settings code."))?;
    if paket.v != 1 {
        return Err(t!("Bu ayar kodu daha yeni bir Rampa sürümünden.", "This settings code is from a newer Rampa version."));
    }
    // Önce temiz taban: eski özel ayarlar kalmasın
    klasik_yaz(dosya, taban).map_err(|e| t!("Ayar dosyası yazılamadı: {e}", "Could not write settings.ini: {e}"))?;
    let mut ciftler: Vec<(&str, &str, String)> = Vec::new();
    for (k, v) in &paket.s {
        if let Some(t) = crate::tablo::TUM.iter().find(|t| anahtar_eslesir(t.anahtar, k.as_str())) {
            if crate::tablo::degerler(t).iter().any(|d| d == v) {
                ciftler.push((t.bolum, t.anahtar, v.clone()));
            }
        }
    }
    if !ciftler.is_empty() {
        yaz(dosya, &ciftler).map_err(|e| t!("Ayar dosyası yazılamadı: {e}", "Could not write settings.ini: {e}"))?;
    }
    a.series_x = paket.x;
    for &id in PAYLASIM_EK_IZIN {
        a.ek.remove(id);
    }
    let mut ek_sayi = 0usize;
    for (k, v) in &paket.e {
        if PAYLASIM_EK_IZIN.contains(&k.as_str()) {
            if let Some(e) = crate::secenek::bul(k) {
                if e.degerler.iter().any(|d| d.0 == v.as_str()) && v != e.degerler[0].0 {
                    a.ek.insert(k.clone(), v.clone());
                    ek_sayi += 1;
                }
            }
        }
    }
    Ok(ciftler.len() + ek_sayi + 1)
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
    fn dilih_klasik_baslatici_secimlerini_korur() {
        // Yiğit'in dilih settings.ini'sinden: başlatıcının yazdıkları somut, gerisi Rampa/F10
        let f = gecici("dilih");
        fs::write(
            &f,
            "[picture]\r\nresolution = 1920x1080\r\nupscaler = dlss\r\nframe_generation = 4x\r\nframe_generator = mvfg\r\nprepare_shaders = auto\r\nmotion_blur = on\r\ngamma = 1.2\r\n",
        )
        .unwrap();
        assert!(!klasik_mi(&f, Taban::DILIH), "motion_blur/gamma değişik: Klasik değil");
        klasik_yaz(&f, Taban::DILIH).unwrap();
        assert_eq!(deger(&f, "resolution"), "1920x1080");
        assert_eq!(deger(&f, "upscaler"), "dlss");
        assert_eq!(deger(&f, "frame_generation"), "4x");
        assert_eq!(deger(&f, "frame_generator"), "mvfg");
        assert_eq!(deger(&f, "prepare_shaders"), "auto");
        assert_eq!(deger(&f, "motion_blur"), "default");
        assert_eq!(deger(&f, "gamma"), "default");
        assert!(klasik_mi(&f, Taban::DILIH));
        // resmi larp'ta aynı dosya hepsi default olur
        assert!(!klasik_mi(&f, Taban::default()));
        klasik_yaz(&f, Taban::default()).unwrap();
        assert_eq!(deger(&f, "upscaler"), "default");
    }

    #[test]
    fn klasik_resmi_larpta_her_anahtar_default() {
        let f = gecici("klasik");
        fs::write(&f, "; Ayarlar
[picture]
; ölçekleyici
upscaler = dlss
frame_generation = 2x ; benim
motion_blur = on
[controls]
key_icons = keyboard
first_person = on
").unwrap();
        onayar_yaz(&f, 0, Kart::Rtx, 8.0).unwrap();
        assert!(!klasik_mi(&f, Taban::default()));
        let once = fs::read_to_string(&f).unwrap();
        klasik_yaz(&f, Taban::default()).unwrap();
        assert!(klasik_mi(&f, Taban::default()));
        let m = fs::read_to_string(&f).unwrap();
        assert!(satir_degerleri(&m).iter().all(|(_, v)| v == "default"), "hiçbir ayar korunmaz: {m}");
        assert!(m.contains("; ölçekleyici"), "yorumlar kalır");
        assert_eq!(fs::read_to_string(f.with_extension("ini.klasik-oncesi")).unwrap(), once, "önceki dosya yedekte");
        assert!(onayar_bul(&f, Kart::Rtx, 8.0).is_none(), "Klasik hiçbir hazır ayara benzemez");
    }

    #[test]
    fn klasik_kare_siniri_paketin_baslaticisi_gibi() {
        // Resmi larp: Rampa her Oyna'da options.ini'nin 60'ını yazar (launch.ps1 gibi): Klasik yine Klasik
        let f = gecici("klasik-kare");
        fs::write(&f, "[picture]\r\nupscaler = default\r\nframe_rate = default\r\n").unwrap();
        klasik_yaz(&f, Taban::default()).unwrap();
        yaz(&f, &[("picture", "frame_rate", "60".into())]).unwrap();
        assert!(klasik_mi(&f, Taban::default()));
        // VODKA: başlatıcısı kare sınırına dokunmaz; 60 yazılıysa oyunun kendi hali değil
        assert!(!klasik_mi(&f, Taban::VODKA));
        klasik_yaz(&f, Taban::VODKA).unwrap();
        assert_eq!(deger(&f, "frame_rate"), "default");
        assert!(klasik_mi(&f, Taban::VODKA));
    }

    #[test]
    fn klasik_gimzzyde_gimzzynin_taze_dosyasi() {
        // V4 öncesinden taşınmış, patates + kişisel ayarlı dosya (Gimzzy'nin seçimleri hiç yazılmamış)
        let f = gecici("gimzzy-klasik");
        fs::write(&f, "[picture]
upscaler_mode = ultra performance
frame_generation = 3x
dlss_mfg_unlock = on
[controls]
key_icons = off
first_person = off
[untested]
water_quality = low
").unwrap();
        assert!(!klasik_mi(&f, Taban::GIMZZY_V4));
        klasik_yaz(&f, Taban::GIMZZY_V4).unwrap();
        assert!(klasik_mi(&f, Taban::GIMZZY_V4));
        assert!(!klasik_mi(&f, Taban::default()), "Gimzzy'nin seçimleri resmi larp'ta Klasik değil");
        for (_, k, v) in GIMZZY_TAZE {
            assert_eq!(deger(&f, k), *v, "{k}");
        }
        for k in ["upscaler_mode", "dlss_mfg_unlock", "first_person", "water_quality"] {
            assert_eq!(deger(&f, k), "default", "{k}: kişisel de olsa korunmaz");
        }
        // Rampa'nın açılışta yazdığı tuş simgesi (TrueKeys) Klasik'i bozmaz; başka bir ayar bozar
        yaz(&f, &[("controls", "key_icons", "off".into())]).unwrap();
        assert!(klasik_mi(&f, Taban::GIMZZY_V4));
        yaz(&f, &[("picture", "reflex", "off".into())]).unwrap();
        assert!(!klasik_mi(&f, Taban::GIMZZY_V4));
    }

    #[test]
    fn klasik_dosya_yoksa_dokunmaz() {
        let f = gecici("klasik-yok");
        klasik_yaz(&f, Taban::GIMZZY_V4).unwrap();
        assert!(!f.exists(), "oyun taze dosyayı kendisi yazar");
        assert!(klasik_mi(&f, Taban::GIMZZY_V4) && klasik_mi(&f, Taban::default()));
    }

    #[test]
    fn patates_titreme_yapan_ayarlari_low_yapmaz() {
        let f = gecici("titreme");
        // Eski bozuk Patates presetinden gelen low değerler temizlenir
        fs::write(&f, "[untested]\r\nrt_directional_shadows = low\r\nbvh_quality = low\r\ntexture_streaming_quality = low\r\n").unwrap();
        onayar_yaz(&f, 0, Kart::Diger, 8.0).unwrap();
        assert_eq!(deger(&f, "rt_directional_shadows"), "default");
        assert_eq!(deger(&f, "bvh_quality"), "default");
        assert_eq!(deger(&f, "global_illumination_quality"), "default");
        assert_eq!(deger(&f, "alpha_transmission"), "default");
        assert_eq!(deger(&f, "texture_streaming_quality"), "default");
        assert_eq!(deger(&f, "ped_max_texture_quality"), "default");
        // Güvenli FPS anahtarları low olur
        assert_eq!(deger(&f, "volumetrics_quality"), "low");
        assert_eq!(deger(&f, "water_simulation_quality"), "low");
        assert_eq!(deger(&f, "tree_quality"), "low");
        // Kalite/Ultra hassas anahtarları da yükseltebilir
        onayar_yaz(&f, 3, Kart::RtxYeni, 12.0).unwrap();
        assert_eq!(deger(&f, "rt_directional_shadows"), "high");
        let _ = fs::remove_dir_all(f.parent().unwrap());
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
        // AMD + HelixSR FG: FSR ölçekleyici + DLSS 3x kare üretimi geçerli
        fs::write(&f, "[picture]\nupscaler = fsr\nframe_generation = 3x\nframe_generator = dlss\n").unwrap();
        assert!(tutarlilik_fg(&f, Kart::Diger, true).is_empty(), "AMD + HelixSR FG 3x uyumlu");
        assert!(!tutarlilik_fg(&f, Kart::Diger, false).is_empty(), "HelixSR yokken AMD'de uyarır");
        // AMD'de hem 6x DLSS FG hem DLSS upscaler aynı anda tek seferde düzeltilir (erken return yok)
        fs::write(&f, "[picture]\nupscaler = dlss\nframe_generation = 6x\nframe_generator = dlss\n").unwrap();
        let coklu = tutarlilik_fg(&f, Kart::Diger, false);
        assert_eq!(coklu.len(), 2, "hem üretici hem ölçekleyici tek tıkta bulunur");
        let duz: Vec<_> = coklu.iter().flat_map(|s| s.duzeltme.clone()).collect();
        yaz(&f, &duz).unwrap();
        assert!(tutarlilik_fg(&f, Kart::Diger, false).is_empty(), "tek Düzelt sonrası sıfır sorun");
    }

    #[test]
    fn salt_okunur_ayar_dosyasi_yazilir() {
        // Discord 08.12: torrent/zip'ten gelen salt okunur settings.ini -> "Yazılamadı: Erişim engellendi (os error 5)"
        let f = gecici("salt-okunur");
        fs::write(&f, "[picture]
upscaler = default
").unwrap();
        let mut p = fs::metadata(&f).unwrap().permissions();
        p.set_readonly(true);
        fs::set_permissions(&f, p).unwrap();
        assert!(fs::write(&f, "x").is_err(), "önkoşul: salt okunur dosya yazılamaz");
        yaz(&f, &[("picture", "upscaler", "dlss".to_string())]).unwrap();
        assert!(fs::read_to_string(&f).unwrap().contains("upscaler = dlss"));
        assert!(f.with_extension("ini.rampa-yedek").exists());
        // klasik_yaz salt okunur dosyada da çalışır, yedek `klasik-oncesi` yazılır
        let mut p = fs::metadata(&f).unwrap().permissions();
        p.set_readonly(true);
        fs::set_permissions(&f, p).unwrap();
        klasik_yaz(&f, Taban::default()).unwrap();
        assert!(f.with_extension("ini.klasik-oncesi").exists());
        // izin dışı bir hata (klasör yok) kendi hatasıyla döner, boşuna yeniden denenmez
        let yok = f.with_file_name("yok-klasor").join("a.ini");
        assert_eq!(guvenli_yaz(&yok, "x").unwrap_err().kind(), std::io::ErrorKind::NotFound);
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

    #[test]
    fn ayar_paylasim_kodu_gidis_donus_ve_guvenlik() {
        let d = std::env::temp_dir().join(format!("rampa-kod-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let f1 = d.join("s1.ini");
        let f2 = d.join("s2.ini");
        fs::write(&f1, "[picture]\nupscaler = dlss\nupscaler_mode = performance\ntexture_detail = 1 level down\n[untested]\nwater_quality = low\n").unwrap();
        let mut ek = std::collections::BTreeMap::new();
        ek.insert("ek_cozunurluk".into(), "1600x900".into());
        ek.insert("ek_monitor".into(), "2".into()); // donanıma özel, koda girmez
        let kod = ayar_kodu_olustur(&f1, true, &ek);
        assert!(kod.starts_with("RAMPA1:"));
        // Discord kod bloğu içinden yapıştırma
        let mut a = crate::ayar::Ayar::default();
        let n = ayar_kodu_uygula(&format!("``` {kod} ```"), &f2, &mut a, Taban::default()).unwrap();
        assert!(n >= 5);
        assert!(a.series_x);
        assert_eq!(a.ek.get("ek_cozunurluk").map(String::as_str), Some("1600x900"));
        assert!(!a.ek.contains_key("ek_monitor"), "donanım ayarı paylaşılmaz");
        assert_eq!(deger(&f2, "upscaler_mode"), "performance");
        assert_eq!(deger(&f2, "water_quality"), "low");
        // Bozuk kod reddedilir
        assert!(ayar_kodu_uygula("rastgele metin", &f2, &mut a, Taban::default()).is_err());
        assert!(ayar_kodu_uygula("RAMPA1:!!!bozuk", &f2, &mut a, Taban::default()).is_err());
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn yeniden_adlandirilan_anahtarlar_okunur_ve_yazilir() {
        let f = gecici("renamed");
        // larp v1.2.4 yeni adlarıyla yazılmış settings.ini
        fs::write(&f, "[picture]\r\nantilag2 = on\r\n\r\n[untested]\r\nobject_detail_distance = 1.5\r\npeople_texture_limit = medium\r\n").unwrap();
        assert_eq!(deger(&f, "antilag2"), "on");
        assert_eq!(deger(&f, "lod_scale"), "1.5");
        assert_eq!(deger(&f, "ped_max_texture_quality"), "medium");
        // Eski adla yazınca dosyadaki yeni adın üstüne yazar (çift satır oluşturmaz!)
        yaz(&f, &[("untested", "lod_scale", "2".into()), ("untested", "ped_max_texture_quality", "high".into())]).unwrap();
        let m = fs::read_to_string(&f).unwrap();
        assert!(m.contains("object_detail_distance = 2"), "yeni ad yerinde güncellenir");
        assert!(!m.contains("lod_scale ="), "çift satır yazılmaz");
        assert!(m.contains("people_texture_limit = high"));
        assert!(!m.contains("ped_max_texture_quality ="));
        // satirlar() yeni adla gelen değeri bulur
        let s = satirlar(&f);
        assert_eq!(s.iter().find(|r| r.anahtar == "lod_scale").unwrap().deger, "2");
        assert_eq!(s.iter().find(|r| r.anahtar == "antilag2").unwrap().deger, "on");
    }

    #[test]
    fn dilih_golge_bloklari_uyarilir_ve_hazir_ayar_sinirlanir() {
        let d = std::env::temp_dir().join(format!("rampa_dilih_golge_{}", std::process::id()));
        let f = d.join("data").join("7952987A").join("settings.ini");
        fs::create_dir_all(f.parent().unwrap()).unwrap();
        fs::write(&f, "[untested]
rt_directional_shadows = high
rt_local_shadows = medium
shadow_soft_shadows = default
").unwrap();
        let (_, duz) = dilih_golge(&f).expect("lamba gölgesi Medium: uyarı");
        assert_eq!(duz, vec![("untested", "rt_local_shadows", "low".to_string())]);
        fs::write(&f, "[untested]
rt_directional_shadows = low
shadow_soft_shadows = low
").unwrap();
        assert_eq!(dilih_golge(&f).unwrap().1, vec![("untested", "rt_directional_shadows", "medium".to_string())]);
        fs::write(&f, "[untested]
rt_local_shadows = low
").unwrap();
        assert!(dilih_golge(&f).is_none());
        // dilih değilken hazır ayar olduğu gibi; dilih'te Dengeli/Kalite gölgeleri Low'a sınırlanır
        assert!(!dilih_dosyasi(&f));
        fs::write(d.join("larp-launcher.exe"), b"MZ").unwrap();
        assert!(dilih_dosyasi(&f));
        for i in 0..ONAYAR.len() {
            onayar_yaz(&f, i, Kart::Rtx, 8.0).unwrap();
            assert!(dilih_golge(&f).is_none(), "hazır ayar {i} dilih'te blok yapmaz");
            assert_eq!(onayar_bul(&f, Kart::Rtx, 8.0), Some(i), "hazır ayar {i} yine tanınır");
        }
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn ayar_kodu_discord_ve_bolunmus_yapistirma() {
        // yeni kodda Discord'un italik yaptığı '_' yok
        let kod = format!("{PAYLASIM_ONEK}{}", b64_kodla(&(0u8..=255).collect::<Vec<_>>()));
        assert!(!kod.contains('_'));
        assert_eq!(b64_coz(&kod[PAYLASIM_ONEK.len()..]).unwrap(), (0u8..=255).collect::<Vec<_>>());
        // eski koddaki '_' de okunur
        assert_eq!(b64_coz("__-_"), b64_coz("..-."));
        // satırlara bölünmüş, küçük harf önekli, ters tırnaklı kod uygulanır
        let d = gecici("ayar_kodu_bolunmus");
        let mut a = crate::ayar::Ayar::default();
        let tam = ayar_kodu_olustur(&d, true, &Default::default());
        let govde = &tam[PAYLASIM_ONEK.len()..];
        let (b1, b2) = govde.split_at(govde.len() / 2);
        let bolunmus = format!("`rampa1:{b1}
  {b2}` teşekkürler");
        assert!(ayar_kodu_uygula(&bolunmus, &d, &mut a, Taban::default()).is_ok());
        assert!(a.series_x);
    }
}
