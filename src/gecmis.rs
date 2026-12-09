//! Oturum geçmişi: %APPDATA%\Rampa\oturumlar.tsv. Her oyun oturumu bir satır: ne zaman, kaç dakika, ortalama
//! fps, donma, hangi hazır ayar ve konsol. FPS tahmini ve Rapor sayfası bunu kullanır.
//! Oturum, larp'ın logs\play.log'undan okunur; aynı log iki kez sayılmaz (log'un değişme zamanı kimliktir).

use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kayit {
    /// play.log'un değişme zamanı (unix sn): kimlik ve tarih
    pub zaman: u64,
    pub dakika: u32,
    pub ort_fps: f32,
    pub donma: u32,
    pub en_uzun_ms: f32,
    pub cizim: u32,
    pub onayar: String,
    pub series_x: bool,
    pub larp: String,
    /// Oturumdaki kare üretimi çarpanı (1 kapalı, 2 = 2x …), bilgi için. `ort_fps` zaten oyunun kendi kare
    /// hızıdır (larp üretilen kareleri saymaz). 0: eski kayıt, bilinmiyor.
    pub fg: f32,
    /// açık dünyadaki 5 sn dilimlerinin en kötü %5'i (fps). 0: eski kayıt, bilinmiyor
    pub dusuk_fps: f32,
}

/// Port karşılaştırmasının bir satırı (Rapor > Portlar).
#[derive(Clone, Debug, PartialEq)]
pub struct PortSonuc {
    pub larp: String,
    pub ort: f32,
    /// en kötü %5 dilimlerin ortalaması; 0 = bu port için ölçüm yok (eski kayıtlar)
    pub dusuk: f32,
    pub oturum: usize,
}

/// Açık dünya ölçümlerini porta göre toplar: `konsol` None = ikisi, Some(true) = Series X; her porttan en yeni
/// `son` oturum. Yüksek ortalamadan düşüğe.
pub fn karsilastir(kayitlar: &[Kayit], konsol: Option<bool>, son: usize) -> Vec<PortSonuc> {
    let mut adlar: Vec<&str> = Vec::new();
    for k in kayitlar {
        // "?" = port adı bilinmeyen eski kayıt
        if !adlar.contains(&k.larp.as_str()) && !k.larp.is_empty() && k.larp != "?" {
            adlar.push(&k.larp);
        }
    }
    let mut v: Vec<PortSonuc> = adlar
        .into_iter()
        .filter_map(|ad| {
            let mut s: Vec<&Kayit> = kayitlar
                .iter()
                .filter(|k| k.larp == ad && olcum_mu(k) && konsol.map_or(true, |x| k.series_x == x))
                .collect();
            if s.is_empty() {
                return None;
            }
            let bas = s.len().saturating_sub(son.max(1));
            s.drain(..bas);
            let ort = s.iter().map(|k| k.ort_fps).sum::<f32>() / s.len() as f32;
            let d: Vec<f32> = s.iter().map(|k| k.dusuk_fps).filter(|f| *f > 0.0).collect();
            let dusuk = if d.is_empty() { 0.0 } else { d.iter().sum::<f32>() / d.len() as f32 };
            Some(PortSonuc { larp: ad.to_string(), ort, dusuk, oturum: s.len() })
        })
        .collect();
    v.sort_by(|a, b| b.ort.total_cmp(&a.ort));
    v
}

/// Açık dünyada ölçülmüş kayıt mı (Rapor ve tahmin yalnız bunları sayar). Eski sürümler 500 çizimden
/// sayıyordu: menü/iç mekân ağırlıklı o oturumlar şişik fps taşır.
pub fn olcum_mu(k: &Kayit) -> bool {
    k.cizim as f32 >= crate::rapor::DUNYA_CIZIM && k.ort_fps > 0.0
}

fn dosya() -> Option<PathBuf> {
    crate::ayar::veri_dir().map(|d| d.join("oturumlar.tsv"))
}

fn satir(k: &Kayit) -> String {
    let temiz = |s: &str| s.replace(['\t', '\n', '\r'], " ");
    format!("{}\t{}\t{:.1}\t{}\t{:.0}\t{}\t{}\t{}\t{}\t{:.0}\t{:.1}\n", k.zaman, k.dakika, k.ort_fps, k.donma, k.en_uzun_ms, k.cizim,
            temiz(&k.onayar), if k.series_x { "x" } else { "s" }, temiz(&k.larp), k.fg, k.dusuk_fps)
}

fn ayristir(l: &str) -> Option<Kayit> {
    let p: Vec<&str> = l.split('\t').collect();
    if p.len() < 9 {
        return None;
    }
    Some(Kayit {
        zaman: p[0].parse().ok()?,
        dakika: p[1].parse().ok()?,
        ort_fps: p[2].parse().ok()?,
        donma: p[3].parse().ok()?,
        en_uzun_ms: p[4].parse().ok()?,
        cizim: p[5].parse().ok()?,
        onayar: p[6].into(),
        series_x: p[7] == "x",
        larp: p[8].trim().into(),
        fg: p.get(9).and_then(|v| v.trim().parse().ok()).unwrap_or(0.0),
        dusuk_fps: p.get(10).and_then(|v| v.trim().parse().ok()).unwrap_or(0.0),
    })
}

pub fn oku_yol(yol: &Path) -> Vec<Kayit> {
    fs::read_to_string(yol).map(|m| m.lines().filter_map(ayristir).collect()).unwrap_or_default()
}

/// Eskiden yeniye.
pub fn oku() -> Vec<Kayit> {
    dosya().map(|d| oku_yol(&d)).unwrap_or_default()
}

/// play.log'daki oturum geçmişte yoksa ekler. Döner: eklenen kayıt.
pub fn kaydet_yol(yol: &Path, log_dir: &Path, onayar: &str, series_x: bool, larp: &str, fg: f32) -> Option<Kayit> {
    let log = log_dir.join("play.log");
    let zaman = fs::metadata(&log).ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_secs();
    let mevcut = oku_yol(yol);
    if mevcut.iter().any(|k| k.zaman == zaman) {
        return None;
    }
    let o = crate::rapor::oku_dosya(&log);
    // menüde kapatılan, dünyaya girmeyen ya da yalnız shader hazırlanırken geçen oturum sayılmaz:
    // ölçüm dünyada, derleme yokken en az 1 dakikadan
    if !o.var || o.dunya_dk < 1 || o.dunya_fps <= 0.0 {
        return None;
    }
    // larp'ın fps'i oyunun kendi kareleri (kare üretimi sayılmaz, 07.12 logla doğrulandı): bölünmez
    // çarpan: larp'ın logda yazdığı (gerçekten çalışan), yoksa settings.ini'deki istek
    let fg = o.fg.unwrap_or(fg).max(1.0);
    let k = Kayit { zaman, dakika: o.dunya_dk, ort_fps: o.dunya_fps, donma: o.dunya_donma, en_uzun_ms: o.dunya_en_uzun_ms, cizim: o.dunya_cizim,
                    onayar: onayar.into(), series_x, larp: larp.into(), fg, dusuk_fps: o.dunya_dusuk };
    if let Some(d) = yol.parent() {
        let _ = fs::create_dir_all(d);
    }
    use std::io::Write;
    let mut f = fs::OpenOptions::new().create(true).append(true).open(yol).ok()?;
    f.write_all(satir(&k).as_bytes()).ok()?;
    Some(k)
}

pub fn kaydet(log_dir: &Path, onayar: &str, series_x: bool, larp: &str, fg: f32) -> Option<Kayit> {
    kaydet_yol(&dosya()?, log_dir, onayar, series_x, larp, fg)
}

/// Unix zamanı → "06.12 14:05" (yerel saat; Windows'un saat dilimiyle).
pub fn tarih(zaman: u64) -> String {
    let yerel = zaman as i64 + yerel_fark_sn();
    let gun = yerel.div_euclid(86_400);
    let sn = yerel.rem_euclid(86_400);
    // 1970-01-01'den gün → yıl/ay/gün (Howard Hinnant'ın algoritması)
    let z = gun + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    if crate::dil::en() {
        format!("{m:02}/{d:02} {:02}:{:02}", sn / 3600, sn % 3600 / 60)
    } else {
        format!("{d:02}.{m:02} {:02}:{:02}", sn / 3600, sn % 3600 / 60)
    }
}

#[cfg(windows)]
fn yerel_fark_sn() -> i64 {
    #[repr(C)]
    struct Tzi {
        bias: i32,
        _geri: [u8; 168],
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetTimeZoneInformation(t: *mut Tzi) -> u32;
    }
    let mut t = Tzi { bias: 0, _geri: [0; 168] };
    // SAFETY: TIME_ZONE_INFORMATION 172 bayt; Bias ilk alan (dakika, UTC = yerel + Bias)
    let r = unsafe { GetTimeZoneInformation(&mut t) };
    let yaz = if r == 2 { -60 } else { 0 }; // TIME_ZONE_ID_DAYLIGHT: DaylightBias çoğunlukla -60
    -(t.bias as i64 + yaz) * 60
}
#[cfg(not(windows))]
fn yerel_fark_sn() -> i64 {
    0
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn oturum_bir_kez_kaydedilir() {
        let d = std::env::temp_dir().join(format!("rampa-gecmis-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let logs = d.join("logs");
        fs::create_dir_all(&logs).unwrap();
        let mut log = String::new();
        // ilk açılış derlemesi: menüde 60 fps, 18 çizim, pipeline hazırlanıyor → ölçüme girmez
        for _ in 0..120 {
            log += "x larp_gpu::host: 60.0 fps, 16.7 ms/frame (...), 18 draws/frame; dropped per frame: 0 without a host pipeline (59000 being made), 0 indirect
";
        }
        for i in 0..36 {
            log += &format!("x larp_gpu::host: {}.0 fps, 20 ms/frame (...), 5000 draws/frame; y\n", if i < 2 { 3 } else { 30 });
            log += "x larp_gpu::host: times between presents over 150 frames: shortest 1 ms, median 33, longest 40.0; z\n";
        }
        fs::write(logs.join("play.log"), log).unwrap();
        let yol = d.join("oturumlar.tsv");
        let k = kaydet_yol(&yol, &logs, "Patates", false, "v1.1.6", 3.0).expect("ilk kayıt");
        assert_eq!(k.dakika, 3);
        assert!((k.ort_fps - 30.0).abs() < 0.01, "larp oyunun karesini sayar: kare üretimi açıkken de 30");
        assert!(olcum_mu(&k));
        assert_eq!(k.fg, 3.0);
        assert!(kaydet_yol(&yol, &logs, "Patates", false, "v1.1.6", 1.0).is_none(), "aynı log ikinci kez sayılmaz");
        let g = oku_yol(&yol);
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].onayar, "Patates");
        assert_eq!(g[0].cizim, 5000);
        assert_eq!(g[0].fg, 3.0);
        // eski 9 sütunlu satır: çarpan bilinmiyor
        let eski = ayristir("1\t5\t56.0\t0\t0\t5000\tPatates\ts\tv1.1.12").unwrap();
        assert_eq!(eski.fg, 0.0);
        let menu = ayristir("1\t5\t59.5\t0\t0\t17\tPatates\ts\tv1.1.12").unwrap();
        assert!(!olcum_mu(&menu), "menüde geçen oturum ölçüm değil");
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn tarih_bicimi() {
        // 2026-12-06 10:00 UTC; yerel fark ne olursa olsun gün.ay ve saat:dakika biçimi
        let s = tarih(1_796_551_200);
        assert_eq!(s.len(), 11);
        assert_eq!(&s[2..3], ".");
        assert_eq!(&s[5..6], " ");
    }

    #[test]
    fn portlar_konsola_ve_son_oturumlara_gore_karsilastirilir() {
        let k = |larp: &str, fps: f32, x: bool, dusuk: f32| Kayit { larp: larp.into(), ort_fps: fps, series_x: x, dusuk_fps: dusuk,
                                                                     cizim: 5000, dakika: 3, ..Default::default() };
        let g = vec![k("A", 10.0, false, 0.0), k("A", 20.0, false, 12.0), k("B", 30.0, true, 20.0), k("A", 30.0, false, 14.0),
                     Kayit { larp: "C".into(), ort_fps: 90.0, cizim: 10, ..Default::default() }];
        let v = karsilastir(&g, None, 5);
        assert_eq!(v.iter().map(|p| p.larp.as_str()).collect::<Vec<_>>(), ["B", "A"], "menü kaydı (C) sayılmaz, yüksekten düşüğe");
        assert_eq!(v[1].ort, 20.0);
        assert_eq!(v[1].dusuk, 13.0, "bilinmeyen (0) düşük ortalamaya girmez");
        let son = karsilastir(&g, Some(false), 1);
        assert_eq!(son, vec![PortSonuc { larp: "A".into(), ort: 30.0, dusuk: 14.0, oturum: 1 }]);
        assert!(karsilastir(&g, Some(true), 5).iter().all(|p| p.larp == "B"));
        // kayıt satırı yeni sütunu taşır, eski satır 0 okunur
        let s = satir(&g[1]);
        assert_eq!(ayristir(s.trim_end()).unwrap().dusuk_fps, 12.0);
        assert_eq!(ayristir("1\t2\t3.0\t0\t0\t9\tP\ts\tA\t1").unwrap().dusuk_fps, 0.0);
        assert_eq!(crate::rapor::dusuk_dilim(&[5.0, 10.0, 20.0]), 5.0);
        assert_eq!(crate::rapor::dusuk_dilim(&(1..=40).map(|i| i as f32).collect::<Vec<_>>()), 1.5);
    }
}
