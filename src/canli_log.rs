//! Rapor > Log: oyunun logu programın içinde (ayrı pencere ya da Not Defteri yerine). Rampa portu
//! `logs\play.log` (stdout) + `play.log.err` (stderr) olarak başlatır; oyun kapanınca .err play.log'a eklenir.
//! Oyun açıkken ikisi birlikte, kapalıyken birleşmiş play.log gösterilir. Yalnız son ~512 KB okunur.

use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

pub const EN_COK_SATIR: usize = 600;
const OKUMA: u64 = 512 * 1024;

/// tur: 0 normal, 1 uyarı, 2 hata
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Satir {
    pub metin: String,
    pub tur: i32,
}

/// Dosyaların boyut + değişme zamanı: değişmediyse yeniden okunmaz.
pub fn imza(log_dir: &Path) -> (u64, u64) {
    let f = |ad: &str| {
        fs::metadata(log_dir.join(ad)).map_or((0, 0), |m| {
            let z = m.modified().ok().and_then(|z| z.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as u64);
            (m.len(), z)
        })
    };
    let (a, b) = (f("play.log"), f("play.log.err"));
    (a.0 + b.0, a.1 ^ b.1.rotate_left(17))
}

fn son_kisim(yol: &Path) -> String {
    let Ok(mut f) = fs::File::open(yol) else { return String::new() };
    let boy = f.metadata().map_or(0, |m| m.len());
    let bas = boy.saturating_sub(OKUMA);
    if f.seek(SeekFrom::Start(bas)).is_err() {
        return String::new();
    }
    let mut b = Vec::new();
    let _ = f.read_to_end(&mut b);
    let s = String::from_utf8_lossy(&b).into_owned();
    // ortadan kesildiyse yarım ilk satırı at
    if bas > 0 {
        s.split_once('\n').map_or(String::new(), |(_, k)| k.to_string())
    } else {
        s
    }
}

/// Renk kodlarını (ESC [ … harf) atar, "2026-12-09T15:58:09.148567Z" zaman damgasını "15:58:09"a kısaltır,
/// boşlukları sıkıştırır.
fn temizle(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c == '\u{1b}' {
            if it.peek() == Some(&'[') {
                it.next();
                for n in it.by_ref() {
                    if n.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
            continue;
        }
        o.push(c);
    }
    let o = o.trim_start();
    let b = o.as_bytes();
    let o = if b.len() > 20 && b[4] == b'-' && b[7] == b'-' && b[10] == b'T' && b[13] == b':' && b[16] == b':' {
        let son = o.find(char::is_whitespace).unwrap_or(o.len());
        format!("{} {}", &o[11..19], &o[son..])
    } else {
        o.to_string()
    };
    o.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn tur(s: &str) -> i32 {
    // logda seviye yazıyorsa (larp: "INFO", "WARN", "ERROR") onu kullan
    for k in s.split_whitespace().take(4) {
        match k {
            "ERROR" | "FATAL" => return 2,
            "WARN" | "WARNING" => return 1,
            "INFO" | "DEBUG" | "TRACE" => return 0,
            _ => {}
        }
    }
    let k = s.to_ascii_lowercase();
    if k.contains("error") || k.contains("panic") || k.contains("fatal") || k.contains("exception") || k.contains("failed") || k.contains("crash") {
        2
    } else if k.contains("warn") {
        1
    } else {
        0
    }
}

/// Son satırlar (eskiden yeniye). `ara` boş değilse yalnız onu içerenler (büyük/küçük harf fark etmez).
pub fn oku(log_dir: &Path, ara: &str) -> Vec<Satir> {
    let mut metin = son_kisim(&log_dir.join("play.log"));
    let err = son_kisim(&log_dir.join("play.log.err"));
    if !err.is_empty() {
        if !metin.is_empty() && !metin.ends_with('\n') {
            metin.push('\n');
        }
        metin.push_str(&err);
    }
    let ara = ara.trim().to_lowercase();
    let mut v: Vec<Satir> = metin
        .lines()
        .map(|l| l.trim_end_matches('\r'))
        .filter(|l| !l.trim().is_empty())
        .map(temizle)
        .filter(|l| ara.is_empty() || l.to_lowercase().contains(&ara))
        .map(|l| Satir { tur: tur(&l), metin: l.chars().take(400).collect() })
        .collect();
    let fazla = v.len().saturating_sub(EN_COK_SATIR);
    v.drain(..fazla);
    v
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn birlesik_ve_arama() {
        let d = std::env::temp_dir().join(format!("rampa-canli-log-{}", std::process::id()));
        let _ = fs::create_dir_all(&d);
        fs::write(d.join("play.log"), "larp 1.3.1\r\nstarting title\n").unwrap();
        fs::write(d.join("play.log.err"), "WARN slow pipeline\n\nerror: device removed\n").unwrap();
        let v = oku(&d, "");
        assert_eq!(v.iter().map(|s| s.metin.as_str()).collect::<Vec<_>>(), ["larp 1.3.1", "starting title", "WARN slow pipeline", "error: device removed"]);
        assert_eq!(v.iter().map(|s| s.tur).collect::<Vec<_>>(), [0, 0, 1, 2]);
        assert_eq!(oku(&d, "PIPE").len(), 1);
        assert!(oku(&d.join("yok"), "").is_empty());
        fs::write(d.join("play.log"), "\u{1b}[2m2026-12-09T15:58:09.148567Z\u{1b}[0m \u{1b}[32m INFO\u{1b}[0m \u{1b}[2mlarp_gpu::host\u{1b}[0m 16.6 fps failed\n").unwrap();
        let _ = fs::remove_file(d.join("play.log.err"));
        let v = oku(&d, "");
        assert_eq!(v[0].metin, "15:58:09 INFO larp_gpu::host 16.6 fps failed");
        assert_eq!(v[0].tur, 0, "seviye INFO: 'failed' kelimesi hata yapmaz");
        let _ = fs::remove_dir_all(&d);
    }
}
