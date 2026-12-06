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
    let Ok(bayt) = fs::read(&yol) else { return Oturum::default() };
    let metin = String::from_utf8_lossy(&bayt);

    let mut fps = Vec::new();
    let mut cizim = Vec::new();
    let mut uzun = Vec::new();
    for l in metin.lines() {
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
    Oturum {
        var: true,
        dakika: (fps.len() as u32 * 5).div_ceil(60),
        ort_fps: ort,
        donma: donma_i.len() as u32,
        en_uzun_ms: uzun.iter().copied().fold(0.0, f32::max),
        donma_dk: donma_i.last().map(|i| (*i as u32 * 5) / 60 + 1),
        cizim: if cizim.is_empty() { 0 } else { (cizim.iter().sum::<f32>() / cizim.len() as f32) as u32 },
        kareler: uzun,
    }
}
