//! "Kaç fps alırım?" Oynamadan önce donanımdan yaklaşık tahmin, oynadıktan sonra kendi ölçümün.
//!
//! Dayanak: i7-12700H (20 iş parçacığı) + RTX 3070 Ti Laptop 8 GB + 16 GB RAM, Series S, "Patates" ayarı →
//! gerçek 15-20 fps (Yiğit, 07.12; 06.12'deki 24 ve 56 ölçümleri kare üretimli ekran karesiydi). Oyun bu porta göre
//! işlemciye ve RAM'e çok yükleniyor (kare başına 6.000+ çizim, 16 GB'ta 1 sn üstü donmalar), bu yüzden
//! ekran kartının etkisi kökü alınarak yumuşatılır. Bu bir tahmindir; ekranda hep "yaklaşık" yazar.
//! Kullanıcı bir hazır ayarla en az 3 dakika oynayınca o ayarın sayısı ölçüme döner, diğer ayarlar da o
//! ölçüme göre yeniden ölçeklenir.

use crate::gecmis::Kayit;
use crate::grafik::ONAYAR;

/// Ekran kartı gücü (masaüstü RTX 3070 Ti = 100). Kabaca, bilinen oyun testlerinin ortalaması.
const KARTLAR: &[(&str, f32)] = &[
    ("RTX 5090", 290.0), ("RTX 5080", 200.0), ("RTX 5070 TI", 175.0), ("RTX 5070", 140.0), ("RTX 5060 TI", 100.0), ("RTX 5060", 88.0), ("RTX 5050", 66.0),
    ("RTX 4090", 235.0), ("RTX 4080 SUPER", 185.0), ("RTX 4080", 180.0), ("RTX 4070 TI SUPER", 155.0), ("RTX 4070 TI", 145.0),
    ("RTX 4070 SUPER", 130.0), ("RTX 4070", 115.0), ("RTX 4060 TI", 88.0), ("RTX 4060", 72.0), ("RTX 4050", 58.0),
    ("RTX 3090 TI", 150.0), ("RTX 3090", 138.0), ("RTX 3080 TI", 135.0), ("RTX 3080", 120.0), ("RTX 3070 TI", 100.0),
    ("RTX 3070", 92.0), ("RTX 3060 TI", 80.0), ("RTX 3060", 63.0), ("RTX 3050", 42.0),
    ("RTX 2080 TI", 90.0), ("RTX 2080 SUPER", 80.0), ("RTX 2080", 76.0), ("RTX 2070 SUPER", 70.0), ("RTX 2070", 62.0),
    ("RTX 2060 SUPER", 60.0), ("RTX 2060", 52.0),
    ("GTX 1660 TI", 44.0), ("GTX 1660 SUPER", 43.0), ("GTX 1660", 39.0), ("GTX 1650 SUPER", 36.0), ("GTX 1650", 28.0), ("GTX 1080 TI", 68.0),
    ("GTX 1080", 54.0), ("GTX 1070 TI", 48.0), ("GTX 1070", 44.0), ("GTX 1060", 31.0), ("GTX 1050 TI", 22.0), ("GTX 1050", 18.0),
    ("RX 9070 XT", 180.0), ("RX 9070", 160.0), ("RX 9060 XT", 100.0), ("RX 9060", 84.0),
    ("RX 7900 XTX", 195.0), ("RX 7900 XT", 170.0), ("RX 7900 GRE", 140.0), ("RX 7800 XT", 130.0), ("RX 7700 XT", 110.0),
    ("RX 7600 XT", 78.0), ("RX 7600", 74.0),
    ("RX 6950 XT", 150.0), ("RX 6900 XT", 145.0), ("RX 6800 XT", 135.0), ("RX 6800", 115.0), ("RX 6750 XT", 97.0),
    ("RX 6700 XT", 92.0), ("RX 6700", 82.0), ("RX 6650 XT", 75.0), ("RX 6600 XT", 72.0), ("RX 6600", 62.0), ("RX 6500 XT", 30.0),
    ("RX 5700 XT", 64.0), ("RX 5700", 56.0), ("RX 5600 XT", 50.0), ("RX 580", 30.0), ("RX 570", 25.0),
    ("ARC B580", 82.0), ("ARC B570", 72.0), ("ARC A770", 72.0), ("ARC A750", 65.0), ("ARC A580", 55.0),
];

pub struct Donanim {
    pub kart: String,
    pub vram_gb: f32,
    pub ram_gb: f32,
    pub is_parcacigi: usize,
    pub islemci: String,
}

pub fn kart_gucu(ad: &str) -> Option<f32> {
    let a = ad.to_ascii_uppercase().replace("GEFORCE ", "").replace("RADEON ", "").replace("  ", " ");
    let dizustu = a.contains("LAPTOP") || a.contains("MOBILE") || a.contains("MAX-Q");
    let g = KARTLAR.iter().find(|(k, _)| a.contains(k))?.1;
    Some(if dizustu { g * 0.78 } else { g })
}

/// İşlemci gücü (dayanak: i7-12700H 20 iş parçacığı = 1.00):
/// - Çekirdek/iş parçacığı ölçeği (BIOS'ta X3D Turbo/SMT kapalıysa adındaki `8-Core` gibi fiziksel çekirdek ipucu korunur).
/// - Nesil/mimari IPC + 3D V-Cache (`X3D`) katkısı (oyun ana iş parçacığı + L3 önbelleğe çok duyarlıdır).
/// - Form faktörü (masaüstü, HX, H/HS, P/V, U/Y; Core Ultra 3 haneli `285K`/`155H` dahil).
fn islemci_carpani(d: &Donanim) -> f32 {
    let ad = d.islemci.to_ascii_uppercase();
    let mut etkin_n = d.is_parcacigi.clamp(4, 32);
    // Adında `8-CORE` / `16-CORE` geçip SMT kapalıysa (ör. AM5 X3D Turbo Mode → 8C/8T) gerçek çekirdek gücü ezilmesin
    for w in ad.split_whitespace() {
        if let Some(sol) = w.strip_suffix("-CORE") {
            if let Ok(fiz) = sol.parse::<usize>() {
                if (4..=32).contains(&fiz) && etkin_n <= fiz {
                    etkin_n = etkin_n.max(((fiz * 3) / 2).min(32));
                }
            }
        }
    }
    let cek = (etkin_n as f32 / 20.0).powf(0.30);

    // Model belirteci: `I7-12700H` → `12700H`, `7800X3D` → `7800X3D`, `285K` → `285K`, `370` → `370`
    let mut model = "";
    for w in ad.split_whitespace() {
        let temiz = w.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-');
        if temiz.contains('.') || temiz.ends_with("GHZ") || temiz.ends_with("MHZ") {
            continue;
        }
        let parca = temiz.rsplit('-').next().unwrap_or(temiz);
        let bas_rakam = parca.chars().take_while(|c| c.is_ascii_digit()).count();
        if (3..=5).contains(&bas_rakam)
            && parca.len() <= bas_rakam + 4
            && !parca.ends_with("TH")
            && !parca.ends_with("ND")
            && !parca.ends_with("RD")
            && !parca.ends_with("ST")
        {
            model = parca;
            break;
        }
    }
    let bas_rakam = model.chars().take_while(|c| c.is_ascii_digit()).count();
    let num: u32 = model[..bas_rakam].parse().unwrap_or(0);
    let suf = &model[bas_rakam..];
    let x3d = ad.contains("X3D");
    let amd = ad.contains("RYZEN") || ad.contains("AMD");
    let intel = ad.contains("INTEL") || ad.contains("CORE") || ad.contains("XEON") || ad.contains("PENTIUM") || ad.contains("CELERON");

    let mut mimari = if ad.contains("RYZEN") {
        let m = if ad.contains("AI ") && (300..=499).contains(&num) {
            1.20
        } else if num >= 9000 {
            1.22
        } else if num >= 8000 {
            1.04 // Hawk Point / 8000G (yarım L3)
        } else if num >= 7000 {
            // 7x20U / 7x30U / 7x35HS eski Zen 2/3 mobil mimari
            let ucuncu = (num % 100) / 10;
            if (ucuncu == 2 || ucuncu == 3) && matches!(suf, "U" | "HS" | "H" | "C") {
                if ucuncu == 2 { 0.85 } else { 0.95 }
            } else {
                1.14
            }
        } else if num >= 5000 {
            if num == 5500 || suf.starts_with('G') || suf.starts_with('U') { 0.90 } else { 0.97 }
        } else if num >= 3000 {
            0.82
        } else if num >= 2000 {
            0.72
        } else if num >= 1000 {
            0.65
        } else {
            0.90
        };
        if x3d { m + 0.16 } else { m }
    } else if ad.contains("ULTRA") && intel {
        if (200..=299).contains(&num) { 1.18 } else if (100..=199).contains(&num) { 1.04 } else { 1.10 }
    } else if ad.contains("CORE") && intel {
        match num {
            14000.. => 1.12,
            13000..=13999 => 1.08,
            12000..=12999 => 1.00,
            11000..=11999 => 0.86,
            10000..=10999 => 0.78,
            8000..=9999 => 0.72,
            6000..=7999 => 0.60,
            1000..=5999 => 0.48,
            _ => 0.85,
        }
    } else if ad.contains("XEON") {
        0.78
    } else if ad.contains("PENTIUM") || ad.contains("CELERON") || ad.contains("ATHLON") || ad.contains("FX-") {
        0.46
    } else {
        0.90
    };
    if mimari < 0.40 {
        mimari = 0.40;
    }

    let form = if ad.split_whitespace().any(|w| w == "HX") || suf.ends_with("HX") {
        1.06
    } else if suf.ends_with("HS") || suf.ends_with("HK") || suf.ends_with('H') {
        1.00
    } else if suf.ends_with('U') || suf.ends_with('Y') {
        0.76
    } else if suf.ends_with('P') || suf.ends_with('V') {
        0.86
    } else if amd || intel {
        1.10
    } else {
        1.00
    };

    cek * mimari * form
}

/// AM5 dahili grafik (iGPU) gibi donanım rezervi yüzünden 15.1 GB / 31.2 GB dönen standart RAM kitlerini
/// ekranda `16 GB` / `32 GB` olarak temiz gösterir.
fn takili_ram_gb(gb: f32) -> f32 {
    for &kit in &[8.0f32, 12.0, 16.0, 24.0, 32.0, 48.0, 64.0, 96.0, 128.0] {
        let pay = (kit * 0.10).clamp(0.8, 4.0);
        if gb >= kit - pay && gb <= kit + 0.6 {
            return kit;
        }
    }
    gb.round()
}

fn islemci_kisa(ad: &str) -> String {
    let s = ad
        .replace("(R)", "")
        .replace("(TM)", "")
        .replace("11th Gen ", "")
        .replace("12th Gen ", "")
        .replace("13th Gen ", "")
        .replace("14th Gen ", "")
        .replace("15th Gen ", "");
    let s = s.split(" CPU").next().unwrap_or(&s);
    let s = s.split(" w/").next().unwrap_or(s);
    let s = s.split(" with ").next().unwrap_or(s);
    let mut s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.starts_with("AMD Ryzen") {
        s = s.trim_start_matches("AMD ").to_string();
    } else if s.starts_with("Intel Core") {
        s = s.trim_start_matches("Intel ").to_string();
    }
    if let Some(sol) = s.strip_suffix(" Processor") {
        s = sol.to_string();
    }
    if let Some((sol, son)) = s.rsplit_once(' ') {
        if son.ends_with("-Core") {
            s = sol.to_string();
        }
    }
    s.trim().to_string()
}

fn ram_carpani(gb: f32) -> f32 {
    match gb {
        g if g >= 29.0 => 1.18,
        g if g >= 13.5 => 1.0,
        g if g >= 10.5 => 0.62,
        _ => 0.4,
    }
}

pub struct Tahmin {
    pub fps: f32,
    pub alt: f32,
    pub ust: f32,
    /// true: bu ayarla kendi ölçümün var
    pub olculen: bool,
    pub oturum_sayisi: usize,
    /// kısa, sade uyarı (RAM az, VRAM az…)
    pub not: String,
}

/// Bir hazır ayar için (i < ONAYAR.len()) fps.
pub fn hesapla(d: &Donanim, i: usize, series_x: bool, kare_siniri: f32, gecmis: &[Kayit]) -> Tahmin {
    let agirlik = |j: usize| ONAYAR[j].agirlik;
    // 1) kendi ölçümün: bu ayarla ≥3 dk oynanmış oturumların ortalaması
    let olcum = |j: usize| {
        let o: Vec<&Kayit> = gecmis.iter().filter(|k| k.onayar == ONAYAR[j].ad && k.dakika >= 3 && k.ort_fps > 0.0 && k.series_x == series_x
            // yalnız açık dünya ölçümü: menü/iç mekân ağırlıklı (eski) kayıt şişik fps verir
            && crate::gecmis::olcum_mu(k)).collect();
        (!o.is_empty()).then(|| (o.iter().map(|k| k.ort_fps).sum::<f32>() / o.len() as f32, o.len()))
    };
    let mut not = String::new();
    let ram_g = takili_ram_gb(d.ram_gb);
    if d.ram_gb < 29.0 {
        not = t!("{:.0} GB RAM: bu oyun 32 GB ister, ara ara donma olabilir.", "{:.0} GB RAM: this game wants 32 GB, expect occasional freezes.", ram_g);
    }
    let tv = tavan(d);
    if i > tv {
        let ad = if crate::dil::en() { ONAYAR[tv].ad_en } else { ONAYAR[tv].ad };
        not = t!("Bu ayar için kart belleği ({:.0} GB) ya da RAM ({:.0} GB) az: takılma olur, {} daha akıcı.",
                 "Not enough graphics memory ({:.0} GB) or RAM ({:.0} GB) for this preset: expect stutter, {} is smoother.",
                 d.vram_gb.round(), ram_g, ad);
    }
    if let Some((f, n)) = olcum(i) {
        let f = f.min(kare_siniri);
        return Tahmin { fps: f, alt: f, ust: f, olculen: true, oturum_sayisi: n, not };
    }
    // 2) başka bir ayarla ölçüm varsa ona göre ölçekle (aynı bilgisayar)
    let baz = (0..ONAYAR.len()).find_map(|j| olcum(j).map(|(f, _)| f / agirlik(j)));
    let ham = match baz {
        Some(b) => b * agirlik(i),
        None => {
            let gpu = kart_gucu(&d.kart).unwrap_or_else(|| (d.vram_gb * 9.0).clamp(25.0, 120.0));
            let mut f = 17.5 * (gpu / 78.0).sqrt() * islemci_carpani(d).min(1.45) * ram_carpani(d.ram_gb) * agirlik(i);
            if series_x {
                f *= 0.85;
            }
            if d.vram_gb > 0.0 && d.vram_gb < 7.5 && i >= 2 {
                f *= 0.75;
            } else if i > tavan(d) {
                f *= 0.85; // bellek dolunca takılma ortalamayı da düşürür
            }
            f
        }
    };
    let (alt, ust) = if baz.is_some() { (ham * 0.9, ham * 1.1) } else { (ham * 0.8, ham * 1.2) };
    Tahmin { fps: ham.min(kare_siniri), alt: alt.min(kare_siniri), ust: ust.min(kare_siniri), olculen: false, oturum_sayisi: 0, not }
}

/// Klasik (oyunun kendi ayarları) için fps: Klasik ile ≥3 dk açık dünya ölçümü varsa onu döndürür;
/// yoksa Dengeli (0.78) ölçeğiyle tahmin verir.
pub fn klasik_hesapla(d: &Donanim, series_x: bool, kare_siniri: f32, gecmis: &[Kayit]) -> Tahmin {
    let o: Vec<&Kayit> = gecmis
        .iter()
        .filter(|k| k.onayar == "Klasik" && k.dakika >= 3 && k.ort_fps > 0.0 && k.series_x == series_x && crate::gecmis::olcum_mu(k))
        .collect();
    let not = if d.ram_gb < 29.0 {
        t!("{:.0} GB RAM: bu oyun 32 GB ister, ara ara donma olabilir.", "{:.0} GB RAM: this game wants 32 GB, expect occasional freezes.", takili_ram_gb(d.ram_gb))
    } else {
        String::new()
    };
    if !o.is_empty() {
        let f = (o.iter().map(|k| k.ort_fps).sum::<f32>() / o.len() as f32).min(kare_siniri);
        return Tahmin { fps: f, alt: f, ust: f, olculen: true, oturum_sayisi: o.len(), not };
    }
    let mut t = hesapla(d, 2, series_x, kare_siniri, gecmis);
    t.olculen = false;
    t.oturum_sayisi = 0;
    t.not = not;
    t
}

/// En iyi görüntüyü verip yine de akıcı kalan ayar: gerçek kare hızı tahmini ≥ 20 olan en yüksek ayar, kart belleği ve RAM tavanını geçmeden (yoksa Patates).
pub fn oneri(d: &Donanim, series_x: bool, kare_siniri: f32, gecmis: &[Kayit]) -> usize {
    // gerçek kare hızı (kare üretimi hariç) en az 20: FG açıkken ekranda ~34 görünür
    let fps_ile = (0..ONAYAR.len()).rev().find(|i| hesapla(d, *i, series_x, kare_siniri, gecmis).fps >= 20.0).unwrap_or(0);
    fps_ile.min(tavan(d))
}

/// Kart belleği ve RAM'in izin verdiği en yüksek hazır ayar (hazır ayar açıklamalarıyla aynı eşikler): fps yetse
/// de bellek dolunca oyun takılır. 4 GB kart / 12 GB RAM → Patates; 6-8 GB kart ya da 16 GB RAM → Performans;
/// 10 GB → Dengeli; 12 GB → Kalite; 16 GB kart + 32 GB RAM → Ultra.
pub fn tavan(d: &Donanim) -> usize {
    let kart = if d.vram_gb <= 0.0 {
        ONAYAR.len() - 1
    } else {
        match d.vram_gb {
            g if g < 5.5 => 0,
            g if g < 9.5 => 1,
            g if g < 11.5 => 2,
            g if g < 15.5 => 3,
            _ => 4,
        }
    };
    let ram = match d.ram_gb {
        g if g < 13.0 => 0,
        g if g < 29.0 => 1,
        _ => 4,
    };
    kart.min(ram)
}

/// "Bu bilgisayar oyunu kaldırır mı?" sorusunun tek cümlelik cevabı.
pub struct Karar {
    /// 0 kaldırmaz, 1 zorlanır, 2 oynanır, 3 rahat
    pub seviye: u8,
    pub baslik: String,
    pub metin: String,
}

/// Kare üretimi (FG) açıkken ekranda görünen fps: her gerçek kareye bir üretilmiş kare, üretmenin kendi
/// yükü düşülür. Tepki gerçek kare hızında kalır.
pub fn fg_fps(gercek: f32) -> f32 {
    gercek * 1.7
}

pub fn karar(d: &Donanim, kare_siniri: f32, gecmis: &[Kayit]) -> Karar {
    // en hafif konsol (Series S) ve önerilen ayarla
    let i = oneri(d, false, kare_siniri, gecmis);
    let t = hesapla(d, i, false, kare_siniri, gecmis);
    let gpu = kart_gucu(&d.kart).unwrap_or_else(|| (d.vram_gb * 9.0).clamp(25.0, 120.0));
    let ayar = if crate::dil::en() { ONAYAR[i].ad_en } else { ONAYAR[i].ad };
    // seviye: en hafif ayarda ulaşılan fps (ne kadar pay var)
    let en_cok = hesapla(d, 0, false, kare_siniri, gecmis).fps;
    // eşikler gerçek kare hızına göre (FG hariç; bizim bilgisayar Patates'te 15-20 → "Oynanır" sınırı)
    let seviye = if d.ram_gb < 11.0 || (d.vram_gb > 0.0 && d.vram_gb < 3.5) || gpu < 22.0 || en_cok < 10.0 {
        0
    } else if en_cok < 17.0 {
        1
    } else if en_cok < 26.0 {
        2
    } else {
        3
    };
    let baslik = match seviye {
        0 => t!("Kaldırmaz.", "Won't run well."),
        1 => t!("Zorlanır.", "It will struggle."),
        2 => t!("Oynanır.", "Playable."),
        _ => t!("Rahat oynanır.", "Runs well."),
    };
    let fps = if t.olculen { t!("{:.0} fps (senin ölçümün)", "{:.0} fps (your measurement)", t.fps) } else { t!("yaklaşık {:.0} fps", "about {:.0} fps", t.fps) };
    let mut m = t!("Series S + {}: {}.", "Series S + {}: {}.", ayar, fps);
    if seviye >= 1 && t.fps < 33.0 {
        let fg = fg_fps(t.fps).min(kare_siniri * 2.0);
        m += &t!(" Kare üretimi (FG) açınca ekranda ~{:.0} fps görünür; tepki {:.0} fps'te kalır.",
                 " With frame generation (FG) you see ~{:.0} fps; input still feels like {:.0} fps.", fg, t.fps);
        if t.fps < 28.0 {
            m += &t!(" 30'un altında FG gecikme hissettirir.", " Below 30, FG adds noticeable lag.");
        }
    }
    if d.ram_gb < 29.0 {
        m += &t!(" {:.0} GB RAM: hapishaneden sonra şehirde donma olabilir; oynarken arka plandaki programları kapat.",
                 " {:.0} GB RAM: expect freezes in the city after the prison; close background apps while playing.", takili_ram_gb(d.ram_gb));
    }
    if d.vram_gb > 0.0 && d.vram_gb < 7.5 {
        m += &t!(" Kart belleği {:.0} GB: Grafik'te kart belleği sınırını {:.0} GB yap.", " {:.0} GB of graphics memory: set the graphics memory limit to {:.0} GB in Graphics.",
                 d.vram_gb.round(), d.vram_gb.round());
    }
    Karar { seviye, baslik, metin: m }
}

/// Donanım seviyesi: 0 Patates, 1 Zayıf, 2 Orta, 3 İyi, 4 Güçlü, 5 Canavar.
pub fn seviye_adi(s: u8) -> String {
    match s {
        0 => t!("Patates", "Potato"),
        1 => t!("Zayıf", "Weak"),
        2 => t!("Orta", "Mid"),
        3 => t!("İyi", "Good"),
        4 => t!("Güçlü", "Strong"),
        _ => t!("Canavar", "Beast"),
    }
}

fn basamak(x: f32, sinirlar: [f32; 5]) -> u8 {
    sinirlar.iter().position(|s| x < *s).unwrap_or(5) as u8
}

/// Önerinin gerekçesi: her donanım parçası için ad, değer, seviye (0 Patates … 5 Canavar) ve öneriye etkisi.
pub struct Gerekce {
    pub ad: String,
    pub deger: String,
    pub seviye: u8,
    pub etki: String,
}

pub fn gerekce(d: &Donanim) -> Vec<Gerekce> {
    let mut v = Vec::new();
    let kisa = d.kart.replace("NVIDIA GeForce ", "").replace("AMD Radeon ", "Radeon ").replace(" Laptop GPU", " Laptop");
    let g = kart_gucu(&d.kart).unwrap_or_else(|| (d.vram_gb * 9.0).clamp(25.0, 120.0));
    let s = basamak(g, [35.0, 55.0, 80.0, 120.0, 180.0]);
    let etki = match s {
        0 => t!("çok zayıf: Patates ayarı, düşük fps", "very weak: Potato preset, low fps"),
        1 => t!("zayıf: Patates", "weak: Potato"),
        2 => t!("orta: Patates ya da Performans", "mid-range: Potato or Performance"),
        3 => t!("iyi: Performans ya da Dengeli", "good: Performance or Balanced"),
        4 => t!("güçlü: Dengeli ya da Kalite", "strong: Balanced or Quality"),
        _ => t!("canavar: Kalite, Ultra da olur", "beast: Quality, Ultra works too"),
    };
    let etki = if kart_gucu(&d.kart).is_none() { t!("tanınmadı, belleğine göre: {}", "not recognized, judged by memory: {}", etki) } else { etki };
    v.push(Gerekce { ad: t!("Ekran kartı", "Graphics card"), deger: if kisa.is_empty() { "?".into() } else { kisa }, seviye: s, etki });
    if d.vram_gb > 0.0 {
        let s = basamak(d.vram_gb, [3.5, 5.5, 9.5, 11.5, 15.5]);
        let etki = match s {
            0 => t!("çok az: Patates, dokular 2 seviye düşük", "very low: Potato, textures two levels down"),
            1 => t!("az: Patates, dokular düşürülür", "low: Potato, textures are lowered"),
            2 => t!("sınırda: Performans'a kadar akıcı", "borderline: smooth up to Performance"),
            3 => t!("yeterli: Dengeli'ye kadar", "enough: up to Balanced"),
            4 => t!("iyi: Kalite'ye kadar tam doku", "good: full textures up to Quality"),
            _ => t!("bol: Ultra dahil her ayar", "plenty: any preset, Ultra included"),
        };
        v.push(Gerekce { ad: t!("Kart belleği", "Graphics memory"), deger: format!("{:.0} GB", d.vram_gb), seviye: s, etki });
    }
    let s = basamak(d.ram_gb, [10.5, 13.5, 29.0, 45.0, 60.0]);
    let etki = match s {
        0 => t!("çok az: sık donma, oyun açılmayabilir", "very low: frequent freezes, may not start"),
        1 => t!("az: sık donma, en hafif ayar", "low: frequent freezes, lightest preset"),
        2 => t!("az: Performans'a kadar, ara ara donma olabilir", "low: up to Performance, occasional freezes"),
        _ => t!("yeterli: donma beklenmez", "enough: no freezes expected"),
    };
    v.push(Gerekce { ad: "RAM".into(), deger: format!("{:.0} GB", takili_ram_gb(d.ram_gb)), seviye: s, etki });
    let s = basamak(islemci_carpani(d), [0.55, 0.72, 0.88, 1.06, 1.28]);
    let etki = match s {
        0 | 1 => t!("zayıf: fps'i en çok işlemci sınırlar", "weak: the CPU limits fps most"),
        2 => t!("orta: kalabalık yerlerde fps düşer", "mid: fps drops in busy areas"),
        3 => t!("iyi: bu oyun işlemciye yüklenir, seninki yetiyor", "good: this game leans on the CPU, yours keeps up"),
        4 => t!("güçlü: yoğun sahnelerde bile rahat", "strong: smooth even in busy scenes"),
        _ => t!("canavar: işlemci tarafında darboğaz yok", "beast: zero CPU bottleneck"),
    };
    let ad = islemci_kisa(&d.islemci);
    v.push(Gerekce { ad: t!("İşlemci", "CPU"), deger: format!("{ad} · {}T", d.is_parcacigi), seviye: s, etki });
    v
}

/// Bilgisayarın genel seviyesi: ekran kartı, RAM ve işlemcinin ortalaması; ama en zayıf parçanın bir
/// üstünü geçmez (oyun en zayıf parçanın hızında akar).
pub fn genel_seviye(g: &[Gerekce]) -> u8 {
    if g.is_empty() {
        return 2;
    }
    let ort = g.iter().map(|x| x.seviye as f32).sum::<f32>() / g.len() as f32;
    let en_zayif = g.iter().map(|x| x.seviye).min().unwrap_or(2);
    (ort.round() as u8).min(en_zayif + 1)
}

#[cfg(test)]
mod test {
    use super::*;

    fn bizimki() -> Donanim {
        Donanim { kart: "NVIDIA GeForce RTX 3070 Ti Laptop GPU".into(), vram_gb: 8.0, ram_gb: 15.7, is_parcacigi: 20,
                  islemci: "12th Gen Intel(R) Core(TM) i7-12700H".into() }
    }

    #[test]
    fn dayanak_olcumu_tutar() {
        let t = hesapla(&bizimki(), 0, false, 60.0, &[]);
        assert!(t.fps >= 15.0 && t.fps <= 20.0, "Patates, bizim bilgisayar 15-20 fps (Yiğit, 07.12): {}", t.fps);
        assert!(!t.olculen);
        assert!(t.not.contains("32 GB"));
    }

    #[test]
    fn olcum_tahminin_yerini_alir_ve_digerlerini_olcekler() {
        let g = vec![Kayit { onayar: "Performans".into(), dakika: 10, ort_fps: 40.0, cizim: 5000, fg: 1.0, ..Default::default() }];
        let t = hesapla(&bizimki(), 1, false, 60.0, &g);
        assert!(t.olculen && (t.fps - 40.0).abs() < 0.01);
        let k = hesapla(&bizimki(), 3, false, 60.0, &g);
        assert!(!k.olculen && (k.fps - 40.0 / 0.9 * 0.64).abs() < 0.1);
        // kısa oturum sayılmaz
        let kisa = vec![Kayit { onayar: "Performans".into(), dakika: 1, ort_fps: 90.0, cizim: 5000, fg: 1.0, ..Default::default() }];
        assert!(!hesapla(&bizimki(), 1, false, 60.0, &kisa).olculen);
        // menü/iç mekân ağırlıklı eski kayıt (06.12'nin 56 fps'i, 582 çizim) sayılmaz
        let eski = vec![Kayit { onayar: "Patates".into(), dakika: 20, ort_fps: 56.0, cizim: 582, ..Default::default() }];
        assert!(!hesapla(&bizimki(), 0, false, 60.0, &eski).olculen);
    }

    #[test]
    fn guclu_bilgisayar_daha_yuksek_ve_sinirli() {
        let g = Donanim { kart: "NVIDIA GeForce RTX 4090".into(), vram_gb: 24.0, ram_gb: 64.0, is_parcacigi: 32,
                          islemci: "AMD Ryzen 9 7950X3D 16-Core Processor".into() };
        let t = hesapla(&g, 0, false, 60.0, &[]);
        assert!(t.fps > 40.0 && t.fps <= 60.0 && t.ust <= 60.0);
        assert!(t.not.is_empty());
        assert!(oneri(&g, false, 60.0, &[]) >= 2);
        // bizim bilgisayar (8 GB kart, 16 GB RAM): ölçüm ne kadar yüksek olursa olsun Performans'ın üstü önerilmez
        let yuksek = vec![Kayit { onayar: "Patates".into(), dakika: 20, ort_fps: 56.0, cizim: 6000, fg: 1.0, ..Default::default() }];
        assert_eq!(tavan(&bizimki()), 1);
        assert!(oneri(&bizimki(), false, 60.0, &yuksek) <= 1);
        assert!(!hesapla(&bizimki(), 3, false, 60.0, &[]).not.is_empty(), "tavanın üstündeki ayarda uyarı");
        // zayıf: GTX 1650, 8 GB RAM
        let z = Donanim { kart: "NVIDIA GeForce GTX 1650".into(), vram_gb: 4.0, ram_gb: 8.0, is_parcacigi: 8,
                          islemci: "Intel(R) Core(TM) i5-10300H".into() };
        assert!(hesapla(&z, 0, false, 60.0, &[]).fps < 12.0);
        assert_eq!(oneri(&z, false, 60.0, &[]), 0);
    }

    #[test]
    fn gerekce_bizim_bilgisayar() {
        let g = gerekce(&bizimki());
        assert_eq!(g.len(), 4);
        assert_eq!(g[0].seviye, 2, "3070 Ti Laptop orta");
        assert_eq!(g[1].seviye, 2, "8 GB orta");
        assert_eq!(g[2].seviye, 2, "16 GB orta");
        assert_eq!(g[3].seviye, 3, "i7-12700H iyi");
        assert_eq!(genel_seviye(&g), 2);
        // 4090 + 64 GB + 32 iş parçacığı masaüstü: canavar
        let c = Donanim { kart: "NVIDIA GeForce RTX 4090".into(), vram_gb: 24.0, ram_gb: 64.0, is_parcacigi: 32,
                          islemci: "AMD Ryzen 9 7950X3D 16-Core Processor".into() };
        assert_eq!(genel_seviye(&gerekce(&c)), 5);
        // GTX 1650 4 GB + 8 GB RAM: patates
        let p = Donanim { kart: "NVIDIA GeForce GTX 1650".into(), vram_gb: 4.0, ram_gb: 8.0, is_parcacigi: 8,
                          islemci: "Intel(R) Core(TM) i5-10300H CPU @ 2.50GHz".into() };
        let gp = gerekce(&p);
        assert_eq!(gp[2].seviye, 0, "8 GB RAM patates");
        assert!(genel_seviye(&gp) <= 1);
    }

    #[test]
    fn masaustu_bilgisayarlar() {
        let pc = |kart: &str, vram: f32, ram: f32, ip: usize, cpu: &str| Donanim {
            kart: kart.into(), vram_gb: vram, ram_gb: ram, is_parcacigi: ip, islemci: cpu.into() };
        let r4060 = pc("NVIDIA GeForce RTX 4060", 8.0, 16.0, 12, "12th Gen Intel(R) Core(TM) i5-12400F");
        let r3060 = pc("NVIDIA GeForce RTX 3060", 12.0, 32.0, 12, "AMD Ryzen 5 5600X 6-Core Processor");
        let rx6600 = pc("AMD Radeon RX 6600", 8.0, 16.0, 12, "AMD Ryzen 5 5600 6-Core Processor");
        let gtx1060 = pc("NVIDIA GeForce GTX 1060 6GB", 6.0, 16.0, 8, "Intel(R) Core(TM) i7-7700 CPU @ 3.60GHz");
        let r4070s = pc("NVIDIA GeForce RTX 4070 SUPER", 12.0, 32.0, 16, "AMD Ryzen 7 7800X3D 8-Core Processor");
        let fps = |d: &Donanim| hesapla(d, 1, false, 60.0, &[]).fps;
        for d in [&r4060, &r3060, &rx6600, &gtx1060, &r4070s] {
            let t = hesapla(d, 1, false, 60.0, &[]);
            assert!(t.fps > 3.0 && t.fps <= 60.0 && t.alt <= t.fps && t.fps <= t.ust, "{}: {:?}", d.kart, (t.alt, t.fps, t.ust));
            assert!(oneri(d, false, 60.0, &[]) < 5);
            assert_eq!(gerekce(d).len(), 4);
        }
        // masaüstü kartı dizüstü çarpanı almaz
        assert!(kart_gucu("NVIDIA GeForce RTX 4060").unwrap() > kart_gucu("NVIDIA GeForce RTX 4060 Laptop GPU").unwrap());
        // sıralama mantıklı: güçlü sistem daha çok fps, zayıf daha az
        assert!(fps(&r4070s) > fps(&r3060) && fps(&r3060) > fps(&gtx1060));
        assert!(fps(&r4060) > fps(&gtx1060) && fps(&rx6600) > fps(&gtx1060));
        assert!(genel_seviye(&gerekce(&r4070s)) > genel_seviye(&gerekce(&gtx1060)));
        assert!(genel_seviye(&gerekce(&gtx1060)) <= 1, "GTX 1060 en çok Zayıf");
        assert!(oneri(&gtx1060, false, 60.0, &[]) == 0, "GTX 1060'a Patates");
        assert!(oneri(&r4070s, false, 60.0, &[]) >= oneri(&r4060, false, 60.0, &[]));
        for d in [&r4060, &r3060, &rx6600, &gtx1060, &r4070s] {
            println!("{:32} seviye {} öneri {} fps(Perf) {:.0}", d.kart, seviye_adi(genel_seviye(&gerekce(d))), oneri(d, false, 60.0, &[]), fps(d));
        }
    }

    #[test]
    fn karar_discorddaki_sorular() {
        // "RTX 3050 8 GB, 16 GB RAM, oynanır mı, FG açarak?"
        let r3050 = Donanim { kart: "NVIDIA GeForce RTX 3050".into(), vram_gb: 8.0, ram_gb: 15.8, is_parcacigi: 12,
                              islemci: "Intel(R) Core(TM) i5-12400F".into() };
        let k = karar(&r3050, 60.0, &[]);
        println!("3050: {} {}", k.baslik, k.metin);
        assert!(k.seviye <= 2 && k.metin.contains("FG") && k.metin.contains("RAM"));
        let g = Donanim { kart: "NVIDIA GeForce RTX 4070 SUPER".into(), vram_gb: 12.0, ram_gb: 32.0, is_parcacigi: 16,
                          islemci: "AMD Ryzen 7 7800X3D 8-Core Processor".into() };
        let k2 = karar(&g, 60.0, &[]);
        println!("4070S: {} {}", k2.baslik, k2.metin);
        assert!(k2.seviye > k.seviye && !k2.metin.contains("RAM"));
        let z = Donanim { kart: "NVIDIA GeForce GTX 1050".into(), vram_gb: 2.0, ram_gb: 8.0, is_parcacigi: 4, islemci: "Intel(R) Core(TM) i3-7100".into() };
        assert_eq!(karar(&z, 60.0, &[]).seviye, 0);
        let b = karar(&bizimki(), 60.0, &[]);
        println!("bizimki: {} {}", b.baslik, b.metin);
    }

    #[test]
    fn kart_tanima() {
        assert_eq!(kart_gucu("NVIDIA GeForce RTX 4060 Ti"), Some(88.0));
        assert_eq!(kart_gucu("NVIDIA GeForce RTX 4060"), Some(72.0));
        assert!((kart_gucu("NVIDIA GeForce RTX 3070 Ti Laptop GPU").unwrap() - 78.0).abs() < 0.01);
        assert_eq!(kart_gucu("AMD Radeon RX 7800 XT"), Some(130.0));
        assert_eq!(kart_gucu("Bilinmeyen Kart"), None);
    }

    #[test]
    fn klasik_tahmin_ve_olcum() {
        let t = klasik_hesapla(&bizimki(), false, 60.0, &[]);
        assert!(!t.olculen && t.fps > 10.0 && t.fps < 20.0);
        let g = vec![Kayit { onayar: "Klasik".into(), dakika: 8, ort_fps: 22.0, cizim: 4000, fg: 1.0, ..Default::default() }];
        let t2 = klasik_hesapla(&bizimki(), false, 60.0, &g);
        assert!(t2.olculen && t2.oturum_sayisi == 1 && (t2.fps - 22.0).abs() < 0.01);
    }

    #[test]
    fn islemci_nesil_x3d_ve_ram_yuvarlama() {
        let pc = |ram: f32, ip: usize, cpu: &str| Donanim {
            kart: "NVIDIA GeForce RTX 5070".into(), vram_gb: 12.0, ram_gb: ram, is_parcacigi: ip, islemci: cpu.into(),
        };
        let r7800_16 = pc(15.2, 16, "AMD Ryzen 7 7800X3D 8-Core Processor");
        let r7800_8 = pc(15.2, 8, "AMD Ryzen 7 7800X3D 8-Core Processor"); // BIOS X3D Turbo / SMT kapalı
        let r9800 = pc(31.2, 16, "AMD Ryzen 7 9800X3D 8-Core Processor");
        let r7500f = pc(15.3, 12, "AMD Ryzen 5 7500F 6-Core Processor");
        let r5600x = pc(16.0, 12, "AMD Ryzen 5 5600X 6-Core Processor");
        let u285k = pc(63.2, 24, "Intel(R) Core(TM) Ultra 9 285K");
        let i7700 = pc(16.0, 8, "Intel(R) Core(TM) i7-7700 CPU @ 3.60GHz");

        // 7800X3D her koşulda 7500F'den güçlüdür (SMT kapalı 8T olsa bile en az Güçlü, 16T'de Canavar!)
        assert!(islemci_carpani(&r7800_16) > islemci_carpani(&r7500f));
        assert!(islemci_carpani(&r7800_8) > islemci_carpani(&r7500f));
        assert!(islemci_carpani(&r9800) > islemci_carpani(&r7800_16));
        assert!(islemci_carpani(&r7500f) > islemci_carpani(&r5600x));
        assert!(islemci_carpani(&r5600x) > islemci_carpani(&i7700));

        let g7800 = gerekce(&r7800_16);
        assert_eq!(g7800[3].seviye, 5, "7800X3D 16T Canavar");
        assert_eq!(g7800[3].deger, "Ryzen 7 7800X3D · 16T");
        assert_eq!(g7800[2].deger, "16 GB", "15.2 GB AM5 iGPU rezervi 16 GB gösterilir");
        assert_eq!(g7800[2].seviye, 2);

        let g7800_smt = gerekce(&r7800_8);
        assert!(g7800_smt[3].seviye >= 4, "7800X3D SMT kapalı 8T bile en az Güçlü (asla Orta değil)");

        let g9800 = gerekce(&r9800);
        assert_eq!(g9800[3].seviye, 5, "9800X3D Canavar");
        assert_eq!(g9800[2].deger, "32 GB", "31.2 GB AM5 iGPU rezervi 32 GB gösterilir");
        assert_eq!(g9800[2].seviye, 3);

        let gu285 = gerekce(&u285k);
        assert_eq!(gu285[3].seviye, 5, "Core Ultra 9 285K Canavar");
        assert_eq!(gu285[2].deger, "64 GB");
        assert_eq!(gu285[2].seviye, 5);
    }
}
