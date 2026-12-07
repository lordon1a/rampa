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
    for l in metin.lines() {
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
        } else if l.contains("times between presents") {
            if let Some(u) = sayi_sonra(l, "longest ") {
                uzun.push(u);
            }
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
    let ort_i = |v: &[f32]| if dunya.is_empty() { 0.0 } else { dunya.iter().map(|i| v.get(*i).copied().unwrap_or(0.0)).sum::<f32>() / dunya.len() as f32 };
    Oturum {
        dunya_fps: ort_i(&fps),
        dunya_dk: (dunya.len() as u32 * 5).div_ceil(60),
        dunya_cizim: ort_i(&cizim) as u32,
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
        for (fps, hazir, uzun) in [(20.0, 300, 1500.0), (30.0, 0, 40.0), (25.0, 0, 1200.0)] {
            m += &format!("I larp_gpu::host: {fps} fps, 40 ms/frame (x), 6000 draws/frame; dropped per frame: 0 without a host pipeline ({hazir} being made), 0 indirect
");
            m += &format!("I larp_gpu::host: times between presents over 100 frames: shortest 1 ms, median 30, longest {uzun}; z
");
        }
        m += "W stall: no frame begun for 20 s (frame 9354)
";
        let y = d.join("play.log");
        fs::write(&y, m).unwrap();
        let o = oku_dosya(&y);
        assert_eq!((o.donma, o.derleme_donma, o.en_cok_derleme, o.takilma), (2, 1, 300, 1));
        let _ = fs::remove_dir_all(d);
    }
}
