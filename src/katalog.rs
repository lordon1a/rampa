//! Portun kendi ayar kataloğu, doğrudan exe'den: larp ve ondan türeyen portlar (larp-dilih, VODKA, SAS-CNF, Gimzzy)
//! settings.ini'nin her anahtarını exe'nin `.rdata`'sında bir kayıtla taşır (larp-hle `settings/file.rs`):
//! anahtar, etiket, açıklama (her biri işaretçi + uzunluk, metinler art arda), seçenek dizisi (işaretçi + adet; her
//! seçenek 24 bayt: işaretçi, uzunluk, sayı) ve bölüm (0 `[picture]`, 1 `[untested]`). 09.12 ölçümü: larp 1.3.0'da
//! 145, larp-dilih 1.2.4.3'te 134, VODKA 0.4.7'de ~100 ayar; settings.ini'deki her anahtar katalogda.
//!
//! Böylece port yeni bir ayar eklediğinde (ya da bir ayara yeni seçenek), Rampa kod değişmeden onu Grafik'te
//! etiketi, açıklaması ve geçerli seçenekleriyle gösterir. Okunamayan exe'de liste boş döner (Rampa kendi tablosuyla
//! sürer). Exe yol + boyut + değişme zamanına göre önbelleklenir.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Girdi {
    pub anahtar: &'static str,
    pub bolum: &'static str,
    pub ad: String,
    pub aciklama: String,
    /// "default" hariç, portun kabul ettiği değerler
    pub degerler: Vec<String>,
}

type Onbellek = HashMap<PathBuf, (u64, Option<std::time::SystemTime>, Arc<Vec<Girdi>>)>;

pub fn oku(exe: &Path) -> Arc<Vec<Girdi>> {
    static ONBELLEK: Mutex<Option<Onbellek>> = Mutex::new(None);
    let Ok(md) = fs::metadata(exe) else { return Arc::new(Vec::new()) };
    let anahtar = (md.len(), md.modified().ok());
    if let Ok(k) = ONBELLEK.lock() {
        if let Some((b, z, v)) = k.as_ref().and_then(|m| m.get(exe)) {
            if (*b, *z) == anahtar {
                return v.clone();
            }
        }
    }
    let v = Arc::new(fs::read(exe).map(|b| ayristir(&b)).unwrap_or_default());
    if let Ok(mut k) = ONBELLEK.lock() {
        k.get_or_insert_with(HashMap::new).insert(exe.to_path_buf(), (anahtar.0, anahtar.1, v.clone()));
    }
    v
}

fn u16_(b: &[u8], o: usize) -> Option<u16> {
    b.get(o..o + 2).map(|s| u16::from_le_bytes([s[0], s[1]]))
}
fn u32_(b: &[u8], o: usize) -> Option<u32> {
    b.get(o..o + 4).map(|s| u32::from_le_bytes(s.try_into().unwrap()))
}
fn u64_(b: &[u8], o: usize) -> Option<u64> {
    b.get(o..o + 8).map(|s| u64::from_le_bytes(s.try_into().unwrap()))
}

struct Bolum {
    ad: [u8; 8],
    va: u64,
    boyut: u64,
    ham: u64,
}

/// Anahtar adı küçük harf, rakam ve alt çizgi.
fn anahtar_mi(s: &[u8]) -> bool {
    (3..=64).contains(&s.len()) && s[0].is_ascii_lowercase() && s.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'_')
}

pub fn ayristir(b: &[u8]) -> Vec<Girdi> {
    let Some(pe) = u32_(b, 0x3c).map(|x| x as usize) else { return Vec::new() };
    if b.get(pe..pe + 4) != Some(b"PE\0\0") {
        return Vec::new();
    }
    let (Some(nsec), Some(opt)) = (u16_(b, pe + 6), u16_(b, pe + 20)) else { return Vec::new() };
    let Some(taban) = u64_(b, pe + 24 + 24) else { return Vec::new() };
    let mut bolumler = Vec::new();
    for i in 0..nsec as usize {
        let o = pe + 24 + opt as usize + i * 40;
        let Some(ad) = b.get(o..o + 8) else { return Vec::new() };
        let (Some(va), Some(boyut), Some(ham)) = (u32_(b, o + 12), u32_(b, o + 16), u32_(b, o + 20)) else { return Vec::new() };
        bolumler.push(Bolum { ad: ad.try_into().unwrap(), va: va as u64, boyut: boyut as u64, ham: ham as u64 });
    }
    let v2o = |v: u64| -> Option<usize> {
        let r = v.checked_sub(taban)?;
        bolumler.iter().find(|s| r >= s.va && r < s.va + s.boyut).map(|s| (r - s.va + s.ham) as usize)
    };
    let metin = |v: u64, n: u64| -> Option<String> {
        let o = v2o(v)?;
        String::from_utf8(b.get(o..o + n as usize)?.to_vec()).ok()
    };
    let mut v: Vec<Girdi> = Vec::new();
    for s in bolumler.iter().filter(|s| s.ad.starts_with(b".rdata")) {
        let (bas, son) = (s.ham as usize, (s.ham + s.boyut) as usize);
        let mut o = bas;
        while o + 136 <= son.min(b.len()) {
            let q = |i: usize| u64_(b, o + i * 8).unwrap_or(0);
            let (k, kl, l, ll, a, al, c, cl) = (q(0), q(1), q(2), q(3), q(4), q(5), q(6), q(7));
            let bolum_no = q(10);
            if (3..=64).contains(&kl) && (1..=100).contains(&ll) && (1..=800).contains(&al) && l == k + kl && a == l + ll
                && cl <= 64 && bolum_no <= 1
            {
                if let Some(ko) = v2o(k) {
                    let ham_anahtar = b.get(ko..ko + kl as usize).unwrap_or(&[]);
                    if anahtar_mi(ham_anahtar) {
                        let mut degerler = Vec::new();
                        let mut tamam = true;
                        if cl > 0 {
                            match v2o(c) {
                                Some(co) => {
                                    for i in 0..cl as usize {
                                        let (cp, cn) = (u64_(b, co + i * 24).unwrap_or(0), u64_(b, co + i * 24 + 8).unwrap_or(0));
                                        match (1..=40).contains(&cn).then(|| metin(cp, cn)).flatten() {
                                            Some(t) => degerler.push(t),
                                            None => {
                                                tamam = false;
                                                break;
                                            }
                                        }
                                    }
                                }
                                None => tamam = false,
                            }
                        }
                        let anahtar = std::str::from_utf8(ham_anahtar).unwrap_or("");
                        if tamam && !v.iter().any(|g| g.anahtar == anahtar) {
                            if let (Some(ad), Some(aciklama)) = (metin(l, ll), metin(a, al)) {
                                v.push(Girdi {
                                    anahtar: Box::leak(anahtar.to_string().into_boxed_str()),
                                    bolum: if bolum_no == 0 { "picture" } else { "untested" },
                                    ad,
                                    aciklama,
                                    degerler,
                                });
                            }
                        }
                    }
                }
            }
            o += 8;
        }
    }
    v
}

#[cfg(test)]
mod test {
    use super::*;

    /// Gerçek exe'ler varsa (bu PC'deki portlar) katalog okunur ve bilinen ayarlar doğru gelir.
    #[test]
    #[ignore]
    fn gercek_portlar() {
        let ev = std::env::var("USERPROFILE").unwrap();
        for (yol, en_az, anahtar) in [
            ("Downloads/Larp-v1.3.0-rc.1/bin/larp.exe", 120, "directional_shadow_quality"),
            ("Downloads/larp-dilih-v1.2.4.3/bin/larp.exe", 120, "exposure"),
            ("Downloads/VODKA-v0.4.7/vodka.exe", 80, "hdr"),
        ] {
            let p = Path::new(&ev).join(yol);
            if !p.is_file() {
                continue;
            }
            let k = oku(&p);
            assert!(k.len() >= en_az, "{yol}: {}", k.len());
            assert!(k.iter().any(|g| g.anahtar == anahtar), "{yol}: {anahtar}");
            let u = k.iter().find(|g| g.anahtar == "upscaler").unwrap();
            assert_eq!(u.bolum, "picture");
            assert!(u.degerler.contains(&"dlss".to_string()));
        }
    }

    #[test]
    fn pe_olmayan_bos() {
        assert!(ayristir(b"MZ\0\0 not a pe").is_empty());
        assert!(ayristir(&[]).is_empty());
    }
}
