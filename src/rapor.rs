//! Son oturum raporu: larp'ın logs\play.log(.err) dosyasındaki 5 saniyelik satırlardan.
//!   "... larp_gpu::host: 60.6 fps, 16.5 ms/frame (...), 7 draws/frame; ..."
//!   "... times between presents over 258 frames: shortest 0.9 ms, median 16.7, ..., longest 1011.9; ..."
//! Oyun açıkken satırlar play.log.err'de; kapanınca launch.ps1 onları play.log'un sonuna ekler.

use std::fs;
use std::path::Path;

#[derive(Default, Clone)]
pub struct Oturum {
    pub var: bool,
    pub dakika: u32,
    pub ort_fps: f32,
    pub donma: u32,       // >1 sn süren kare arası
    pub en_uzun_ms: f32,
    pub kareler: Vec<f32>, // 5 sn'lik pencerelerin en uzun kare arası (ms), şerit için
    pub donma_dk: Option<u32>,
    pub cizim: u32,       // ort. draw/frame
    /// shader hazırlanırken olan donmalar (pencerede hazırlanan pipeline vardı)
    pub derleme_donma: u32,
    /// oturumdaki en yüksek "hazırlanan pipeline" sayısı
    pub en_cok_derleme: u32,
    /// "no frame begun" takılmaları (oyun saniyelerce kare başlatmadı)
    pub takilma: u32,
    /// yalnız açık dünyada, shader hazırlanmazken geçen pencereler (≥ DUNYA_CIZIM çizim/kare, derleme yok):
    /// Rapor ve tahmin bunlarla yapılır. Menü (< 500 çizim) 60 fps sabit, iç mekân ve geçişler (500-1500)
    /// dünyadan çok daha akıcı gösterir: ikisi de build karşılaştırmasını bozar, sayılmaz
    pub dunya_fps: f32,
    pub dunya_dk: u32,
    pub dunya_cizim: u32,
    /// açık dünyada, shader hazırlanmazken olan >1 sn donmalar (menü, yükleme ekranı ve derleme donmaları hariç;
    /// 09.12: kayıtta "3 donma, 17,7 sn" görünen oturumun dünyada 0 donması, en uzunu 536 ms vardı)
    pub dunya_donma: u32,
    pub dunya_en_uzun_ms: f32,
    /// açık dünyadaki 5 sn'lik dilimlerin en kötü %5'inin fps'i (larp kare kare süre yazmaz; gerçek "%1 low"
    /// hesaplanamaz). Port karşılaştırmasında takılmaların göstergesi
    pub dunya_dusuk: f32,
    /// larp'ın gerçekten çalıştırdığı kare üretimi çarpanı (logdaki son "… of the title (Nx)" / "… asked; … so Nx").
    /// settings.ini istenen değeri tutar; kart desteklemezse larp düşürür (09.12: 4x istendi, 2x çalıştı)
    pub fg: Option<f32>,
}

/// Sıralı (küçükten büyüğe) dilim fps'lerinin en kötü %5'i: o dilimlerin ortalaması (en az bir dilim).
pub fn dusuk_dilim(sirali: &[f32]) -> f32 {
    if sirali.is_empty() {
        return 0.0;
    }
    let n = (sirali.len() as f32 * 0.05).ceil().max(1.0) as usize;
    sirali[..n].iter().sum::<f32>() / n as f32
}

/// Açık dünya eşiği (kare başına çizim). 07.12 ölçümü, 3070 Ti Laptop: < 500 menü (60+ fps), 500-1500 iç
/// mekân/geçiş (~27), ≥ 1500 açık dünya (16-25). larp'ın fps'i oyunun kendi kareleridir, kare üretimi sayılmaz.
pub const DUNYA_CIZIM: f32 = 1500.0;

/// "… without a host pipeline (38368 being made), …" → 38368
fn hazirlanan(l: &str) -> Option<u32> {
    let i = l.find(" being made)")?;
    l[..i].rsplit('(').next()?.trim().parse().ok()
}

fn sayi_once(s: &str, son: &str) -> Option<f32> {
    let i = s.find(son)?;
    s[..i].rsplit(|c: char| c == ' ' || c == ':').next()?.trim().parse().ok()
}

fn sayi_sonra(s: &str, bas: &str) -> Option<f32> {
    let i = s.find(bas)? + bas.len();
    let t: String = s[i..].chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    t.parse().ok()
}

/// "… generated to each frame of the title (2x)" ya da "frame generation: 4x asked; … so 2x" → 2
fn fg_satiri(l: &str) -> Option<f32> {
    let parca = if let Some(i) = l.find("of the title (") {
        &l[i + "of the title (".len()..]
    } else if l.contains("frame generation: ") && l.contains(" asked;") {
        &l[l.rfind(", so ")? + ", so ".len()..]
    } else {
        return None;
    };
    let n: String = parca.chars().take_while(|c| c.is_ascii_digit()).collect();
    let n: f32 = n.parse().ok()?;
    (parca[n.to_string().len()..].starts_with('x') && (1.0..=8.0).contains(&n)).then_some(n)
}

pub fn oku(log_dir: &Path) -> Oturum {
    let err = log_dir.join("play.log.err");
    let ana = log_dir.join("play.log");
    // açık oyunun .err'i daha yeniyse onu oku
    let yol = match (fs::metadata(&err).and_then(|m| m.modified()), fs::metadata(&ana).and_then(|m| m.modified())) {
        (Ok(a), Ok(b)) if a >= b => err,
        (Ok(_), Err(_)) => err,
        _ => ana,
    };
    oku_dosya(&yol)
}

/// Tek bir log dosyasından oturum.
pub fn oku_dosya(yol: &Path) -> Oturum {
    let Ok(bayt) = fs::read(yol) else { return Oturum::default() };
    let metin = String::from_utf8_lossy(&bayt);

    let mut fps = Vec::new();
    let mut cizim = Vec::new();
    let mut uzun = Vec::new();
    let mut derleme: Vec<u32> = Vec::new();
    let mut takilma = 0u32;
    // larp her raporda önce "times between presents", sonra fps satırını basar; pencerede ≤1 present varsa
    // present satırı hiç gelmez. Ayrı listeler sırayla eşlenirse bir kayar (09.12: 142 fps satırına 141 present):
    // present bekletilir, fps satırı gelince o pencereye yazılır
    let mut bekleyen_uzun: Option<f32> = None;
    let mut fg: Option<f32> = None;
    for l in metin.lines() {
        if let Some(n) = fg_satiri(l) {
            fg = Some(n);
        }
        if l.contains("stall: no frame begun") {
            takilma += 1;
        }
        if !l.contains("larp_gpu::host") {
            continue;
        }
        if l.contains(" fps, ") {
            if let Some(f) = sayi_once(l, " fps, ") {
                fps.push(f);
            }
            if let Some(d) = sayi_once(l, " draws/frame") {
                cizim.push(d);
            }
            // hazırlanan + hazır olmadığı için atlanan
            let atlanan = sayi_once(l, " without a host pipeline").unwrap_or(0.0) as u32;
            derleme.push(hazirlanan(l).unwrap_or(0) + atlanan);
            uzun.push(bekleyen_uzun.take().unwrap_or(0.0));
        } else if l.contains("times between presents") {
            bekleyen_uzun = sayi_sonra(l, "longest ");
        }
    }
    if fps.is_empty() {
        return Oturum::default();
    }
    // ilk pencereler yükleme ekranı: 10 fps altını ortalamaya katma
    let oyun: Vec<f32> = fps.iter().copied().filter(|f| *f >= 10.0).collect();
    let ort = if oyun.is_empty() { 0.0 } else { oyun.iter().sum::<f32>() / oyun.len() as f32 };
    let donma_i: Vec<usize> = uzun.iter().enumerate().filter(|(_, u)| **u > 1000.0).map(|(i, _)| i).collect();
    // donma penceresinde ya da hemen öncesinde shader hazırlanıyorduysa: derleme donması
    let derleme_donma = donma_i
        .iter()
        .filter(|i| derleme.get(**i).copied().unwrap_or(0) > 0 || (**i > 0 && derleme.get(**i - 1).copied().unwrap_or(0) > 0))
        .count() as u32;
    let dunya: Vec<usize> = (0..fps.len())
        .filter(|i| fps[*i] >= 10.0 && cizim.get(*i).copied().unwrap_or(0.0) >= DUNYA_CIZIM && derleme.get(*i).copied().unwrap_or(0) == 0)
        .collect();
    // dünya donması: açık dünya penceresi (çizim eşiği), bu ve önceki pencerede derleme yok. fps alt sınırı yok:
    // gerçek donma penceresinin fps'i zaten düşüktür
    // kapanış: sondaki 5 fps altı pencereler (en az son pencere). 09.12 gerçek log: "title: ending"den önce 2,0 fps
    // (3,6 sn donma) ve 2,9 fps iki pencere
    let kuyruk = fps.iter().rev().take_while(|f| **f < 5.0).count().max(1);
    let kapanis_bas = fps.len().saturating_sub(kuyruk);
    let dunya_donma_i: Vec<usize> = donma_i
        .iter()
        .copied()
        .filter(|i| {
            cizim.get(*i).copied().unwrap_or(0.0) >= DUNYA_CIZIM
                && derleme.get(*i).copied().unwrap_or(0) == 0
                && (*i == 0 || derleme.get(*i - 1).copied().unwrap_or(0) == 0)
                // oyunun kapanışı oyun içi donma sayılmaz
                && *i < kapanis_bas
        })
        .collect();
    let dunya_en_uzun_ms = (0..uzun.len())
        .filter(|i| {
            cizim.get(*i).copied().unwrap_or(0.0) >= DUNYA_CIZIM
                && derleme.get(*i).copied().unwrap_or(0) == 0
                && (*i == 0 || derleme.get(*i - 1).copied().unwrap_or(0) == 0)
                // oyunun kapanışı oyun içi donma sayılmaz
                && *i < kapanis_bas
        })
        .map(|i| uzun[i])
        .fold(0.0, f32::max);
    let ort_i = |v: &[f32]| if dunya.is_empty() { 0.0 } else { dunya.iter().map(|i| v.get(*i).copied().unwrap_or(0.0)).sum::<f32>() / dunya.len() as f32 };
    let dunya_dusuk = {
        let mut v: Vec<f32> = dunya.iter().filter_map(|i| fps.get(*i).copied()).collect();
        v.sort_by(|a, b| a.total_cmp(b));
        dusuk_dilim(&v)
    };
    Oturum {
        dunya_fps: ort_i(&fps),
        dunya_dusuk,
        dunya_dk: (dunya.len() as u32 * 5).div_ceil(60),
        dunya_cizim: ort_i(&cizim) as u32,
        dunya_donma: dunya_donma_i.len() as u32,
        dunya_en_uzun_ms,
        fg,
        var: true,
        dakika: (fps.len() as u32 * 5).div_ceil(60),
        ort_fps: ort,
        donma: donma_i.len() as u32,
        en_uzun_ms: uzun.iter().copied().fold(0.0, f32::max),
        donma_dk: donma_i.last().map(|i| (*i as u32 * 5) / 60 + 1),
        cizim: if cizim.is_empty() { 0 } else { (cizim.iter().sum::<f32>() / cizim.len() as f32) as u32 },
        kareler: uzun,
        derleme_donma,
        en_cok_derleme: derleme.iter().copied().max().unwrap_or(0),
        takilma,
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn donmalar_shader_ve_diger_diye_ayrilir() {
        let d = std::env::temp_dir().join(format!("rampa-rapor-{}", std::process::id()));
        let _ = fs::create_dir_all(&d);
        let mut m = String::new();
        // 3 pencere: 1. shader hazırlanırken donma, 2. temiz, 3. shader yokken donma
        // larp'ın gerçek sırası: önce "times between presents", sonra fps satırı (09.12 play.log)
        let mut ekle = |m: &mut String, fps: f32, cizim: u32, hazir: u32, uzun: Option<f32>| {
            if let Some(u) = uzun {
                *m += &format!("I larp_gpu::host::meter: times between presents over 100 frames: shortest 1 ms, median 30, longest {u}; z\n");
            }
            *m += &format!("I larp_gpu::host::meter: {fps} fps, 40 ms/frame (x), {cizim} draws/frame; dropped per frame: 0 without a host pipeline ({hazir} being made), 0 indirect\n");
        };
        // 1 yükleme ekranı donması (çizim az), 2 shader hazırlanırken donma, 3 hemen sonrası (önceki pencerede derleme),
        // 4 present satırı yok (≤1 kare), 5 temiz dünya, 6 dünyada gerçek donma, 7 menü 60 fps
        ekle(&mut m, 2.0, 1, 0, Some(1200.0));
        ekle(&mut m, 20.0, 6000, 300, Some(17730.0));
        ekle(&mut m, 25.0, 6000, 0, Some(1100.0));
        ekle(&mut m, 0.5, 6000, 0, None);
        ekle(&mut m, 18.0, 6000, 0, Some(60.0));
        ekle(&mut m, 4.0, 7000, 0, Some(3600.0));
        ekle(&mut m, 60.0, 12, 0, Some(17.0));
        // kapanış: sondaki iki düşük fps penceresi dünyada donar, sayılmaz
        ekle(&mut m, 2.0, 12661, 0, Some(3637.0));
        ekle(&mut m, 2.9, 11176, 0, Some(952.0));
        m += "W stall: no frame begun for 20 s (frame 9354)\n";
        let y = d.join("play.log");
        fs::write(&y, m).unwrap();
        let o = oku_dosya(&y);
        assert_eq!(o.kareler, vec![1200.0, 17730.0, 1100.0, 0.0, 60.0, 3600.0, 17.0, 3637.0, 952.0], "pencere başına bir değer, kaymadan");
        assert_eq!((o.donma, o.derleme_donma, o.en_cok_derleme, o.takilma), (5, 2, 300, 1));
        assert_eq!(o.dunya_donma, 1, "yalnız 6. pencere: dünyada, derleme yok");
        assert_eq!(o.dunya_en_uzun_ms, 3600.0);
        assert_eq!(o.fg, None);
        assert_eq!(fg_satiri("I larp: DLSS frame generation: 2 frames generated to each frame of the title (4x)"), Some(4.0));
        assert_eq!(fg_satiri("W larp: FSR frame generation: 4x asked; this card and driver generate at most 1 to each frame, so 2x"), Some(2.0));
        assert_eq!(fg_satiri("I larp_gpu::host: 22.5 fps"), None);
        assert!((o.dunya_fps - 21.5).abs() < 0.01, "dünya fps yalnız 3. ve 5. pencere: menü (60), yükleme ve derleme sayılmaz, {}", o.dunya_fps);
        let _ = fs::remove_dir_all(d);
    }
}
