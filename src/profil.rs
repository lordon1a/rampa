//! Oyuncu profilleri (Discord isteği, 09.12): bir bilgisayarı paylaşan iki kişinin kayıtları ve oyun içi ayarları
//! ayrı olsun. larp ve türevleri kaydı ve settings.ini'yi LARP_DATA_DIR'de tutar; Rampa bunu her port için verir.
//! Profil = başka bir data klasörü: `%APPDATA%\Rampa\profiller\<ad>\<paket anahtarı>\data`. Varsayılan profil
//! paketin kendi data klasörünü kullanır (profilden önceki gibi). Shader önbelleği ve loglar ortak kalır.
//! Rampa portun dosyalarına dokunmaz: profil klasörleri Rampa'nın kendi klasöründedir.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

/// Seçili profilin adı (boş = varsayılan).
static AKTIF: RwLock<String> = RwLock::new(String::new());

pub fn ayarla(ad: &str) {
    if let Ok(mut a) = AKTIF.write() {
        *a = ad.trim().to_string();
    }
}

pub fn aktif() -> String {
    AKTIF.read().map(|a| a.clone()).unwrap_or_default()
}

/// Ad sınırı (karakter).
pub const AD_EN_COK: usize = 24;

/// Klasör adı: Türkçe harfler sadeleşir, harf/rakam dışı `-` olur ("Ali Veli" → "ali-veli").
pub fn slug(ad: &str) -> String {
    let mut s = String::new();
    for c in ad.trim().chars().flat_map(char::to_lowercase) {
        let c = match c {
            'ç' => 'c',
            'ğ' => 'g',
            'ı' => 'i',
            'ö' => 'o',
            'ş' => 's',
            'ü' => 'u',
            'â' => 'a',
            'î' => 'i',
            'û' => 'u',
            c => c,
        };
        if c.is_ascii_alphanumeric() {
            s.push(c);
        } else if !s.ends_with('-') && !s.is_empty() {
            s.push('-');
        }
    }
    let s = s.trim_end_matches('-').to_string();
    if s.is_empty() {
        // yalnız harf dışı karakterlerden oluşan ad (ör. emoji): adın özetiyle
        format!("profil-{:08x}", fnv1a(ad.trim().to_lowercase().as_bytes()) as u32)
    } else {
        s
    }
}

/// FNV-1a (64 bit): sürümler arasında değişmeyen kısa özet (klasör anahtarı).
fn fnv1a(b: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for x in b {
        h ^= *x as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Paketin profil klasöründeki adı: klasör adı (küçük harf) + tam yolunun özeti (aynı adlı iki paket karışmasın;
/// Windows yolu büyük/küçük harf ayırmaz).
pub fn paket_anahtari(paket_dir: &Path) -> String {
    let ad: String = paket_dir
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-' { c.to_ascii_lowercase() } else { '_' })
        .take(40)
        .collect();
    let ad = if ad.is_empty() { "paket".to_string() } else { ad };
    let yol = paket_dir.to_string_lossy().replace('/', "\\").trim_end_matches('\\').to_lowercase();
    format!("{ad}-{:08x}", fnv1a(yol.as_bytes()) as u32)
}

/// Profillerin kökü: `%APPDATA%\Rampa\profiller`.
pub fn kok() -> Option<PathBuf> {
    crate::ayar::veri_dir().map(|d| d.join("profiller"))
}

/// Profilin bu paketteki data klasörü. Varsayılan profil (boş ad) ya da Rampa klasörü bilinmiyorsa `varsayilan`.
pub fn data_dir_icin(ad: &str, varsayilan: &Path, paket_dir: &Path) -> PathBuf {
    let ad = ad.trim();
    if ad.is_empty() {
        return varsayilan.to_path_buf();
    }
    match kok() {
        Some(k) => k.join(slug(ad)).join(paket_anahtari(paket_dir)).join("data"),
        None => varsayilan.to_path_buf(),
    }
}

/// Varsayılan profil adı (arayüzde de bu görünür): bu adlar profil adı olamaz.
fn ayrilmis(ad: &str) -> bool {
    let k = ad.to_lowercase();
    k == "varsayılan" || k == "varsayilan" || k == "default"
}

/// Yeni profil adını denetler; geçerliyse kırpılmış adı döndürür.
pub fn ad_dogrula(ad: &str, mevcut: &[String]) -> Result<String, String> {
    let ad = ad.trim();
    if ad.is_empty() {
        return Err(t!("Profil için bir ad yaz.", "Type a name for the profile."));
    }
    if ad.chars().count() > AD_EN_COK {
        return Err(t!("Ad en çok {} karakter olabilir.", "The name can be at most {} characters.", AD_EN_COK));
    }
    if ad.chars().any(|c| c.is_control() || matches!(c, '|' | '=' | ';')) {
        return Err(t!("Adda | = ; kullanılamaz.", "The name can't contain | = ;"));
    }
    if ayrilmis(ad) {
        return Err(t!("Bu ad varsayılan profilin adı; başka bir ad seç.", "That's the default profile's name; pick another one."));
    }
    let lc = ad.to_lowercase();
    let sl = slug(ad);
    if mevcut.iter().any(|m| m.to_lowercase() == lc || slug(m) == sl) {
        return Err(t!("Bu adda bir profil zaten var.", "A profile with that name already exists."));
    }
    Ok(ad.to_string())
}

/// Varsayılan data klasöründeki her oyunun settings.ini'sini, profilde henüz yoksa profile kopyalar (grafik ayarı
/// bir kez taşınsın). Kayıtlar kopyalanmaz. Döner: kopyalanan dosya sayısı.
pub fn ayar_tasi(varsayilan: &Path, profil: &Path) -> std::io::Result<usize> {
    if varsayilan == profil {
        return Ok(0);
    }
    fs::create_dir_all(profil)?;
    let Ok(rd) = fs::read_dir(varsayilan) else { return Ok(0) };
    let mut n = 0;
    for e in rd.flatten() {
        let kaynak = e.path().join("settings.ini");
        if !e.path().is_dir() || !kaynak.is_file() {
            continue;
        }
        let hedef_dir = profil.join(e.file_name());
        let hedef = hedef_dir.join("settings.ini");
        if hedef.exists() {
            continue;
        }
        fs::create_dir_all(&hedef_dir)?;
        fs::copy(&kaynak, &hedef)?;
        n += 1;
    }
    Ok(n)
}

/// Seçili profil için paketi hazırlar (profil değişince ve Oyna'dan hemen önce): profil klasörü yoksa açılır,
/// varsayılanın settings.ini'leri taşınır. Varsayılan profilde bir şey yapmaz.
pub fn hazirla(p: &crate::larp::Paket) {
    if aktif().is_empty() {
        return;
    }
    let _ = ayar_tasi(&p.data_dir_varsayilan(), &p.data_dir());
}

#[cfg(test)]
mod test {
    use super::*;

    /// Testler aynı süreçte koşar: RAMPA_AYAR_DIR hep aynı geçici klasöre ayarlanır.
    fn ayar_kok() -> PathBuf {
        let d = std::env::temp_dir().join(format!("rampa-test-profil-ayar-{}", std::process::id()));
        std::env::set_var("RAMPA_AYAR_DIR", &d);
        d
    }

    #[test]
    fn ad_kurallari() {
        let mevcut = vec!["Ali".to_string(), "Ayşe Nur".to_string()];
        assert_eq!(ad_dogrula("  Veli  ", &mevcut).unwrap(), "Veli");
        assert!(ad_dogrula("", &mevcut).is_err());
        assert!(ad_dogrula("   ", &mevcut).is_err());
        assert!(ad_dogrula(&"x".repeat(25), &mevcut).is_err());
        assert!(ad_dogrula(&"ş".repeat(24), &mevcut).is_ok(), "24 karakter (bayt değil)");
        for kotu in ["a|b", "a=b", "a;b", "a\tb", "a\nb"] {
            assert!(ad_dogrula(kotu, &mevcut).is_err(), "{kotu:?}");
        }
        assert!(ad_dogrula("ali", &mevcut).is_err(), "büyük/küçük harf ayrımı yok");
        assert!(ad_dogrula("ayse-nur", &mevcut).is_err(), "aynı klasöre düşen ad");
        for v in ["Varsayılan", "varsayilan", "Default", "DEFAULT"] {
            assert!(ad_dogrula(v, &mevcut).is_err(), "{v}");
        }
        assert_eq!(slug("Ayşe Nur"), "ayse-nur");
        assert_eq!(slug("  Çağrı!! 2 "), "cagri-2");
        assert!(slug("🎮").starts_with("profil-"));
    }

    #[test]
    fn data_dir_varsayilan_profil_ve_iki_paket() {
        let k = ayar_kok();
        let paket = PathBuf::from(r"C:\Oyunlar\Larp");
        let varsayilan = paket.join("data");
        assert_eq!(data_dir_icin("", &varsayilan, &paket), varsayilan);
        assert_eq!(data_dir_icin("  ", &varsayilan, &paket), varsayilan);
        let a = data_dir_icin("Ali", &varsayilan, &paket);
        assert!(a.starts_with(k.join("profiller").join("ali")), "{}", a.display());
        assert!(a.ends_with("data"));
        assert_eq!(a, data_dir_icin(" Ali ", &varsayilan, &paket), "kararlı");
        // aynı adlı iki paket ayrı klasörde; aynı paketin yolu büyük/küçük harf ya da sondaki \ ile değişmez
        let b = data_dir_icin("Ali", &PathBuf::from(r"D:\Larp\data"), &PathBuf::from(r"D:\Larp"));
        assert_ne!(a, b);
        assert_eq!(a, data_dir_icin("Ali", &varsayilan, &PathBuf::from(r"c:\oyunlar\larp\")));
        let anahtar = a.parent().unwrap().file_name().unwrap().to_string_lossy().to_string();
        assert!(anahtar.starts_with("larp-") && anahtar.len() == "larp-".len() + 8, "{anahtar}");
        // iki profil ayrı
        assert_ne!(a, data_dir_icin("Veli", &varsayilan, &paket));
    }

    #[test]
    fn ayar_tasinir_kayit_tasinmaz() {
        let d = std::env::temp_dir().join(format!("rampa-test-profil-tasi-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let v = d.join("varsayilan");
        let p = d.join("profil");
        fs::create_dir_all(v.join("7952987A").join("saves")).unwrap();
        fs::write(v.join("7952987A").join("settings.ini"), "[picture]\nupscaler = dlss\n").unwrap();
        fs::write(v.join("7952987A").join("saves").join("slot0.sav"), b"KAYIT").unwrap();
        fs::create_dir_all(v.join("bos")).unwrap();
        assert_eq!(ayar_tasi(&v, &p).unwrap(), 1);
        assert_eq!(fs::read_to_string(p.join("7952987A").join("settings.ini")).unwrap(), "[picture]\nupscaler = dlss\n");
        assert!(!p.join("7952987A").join("saves").exists(), "kayıt kopyalanmaz");
        assert!(!p.join("bos").exists());
        // profil kendi ayarını değiştirdiyse ezilmez
        fs::write(p.join("7952987A").join("settings.ini"), "[picture]\nupscaler = fsr\n").unwrap();
        assert_eq!(ayar_tasi(&v, &p).unwrap(), 0);
        assert!(fs::read_to_string(p.join("7952987A").join("settings.ini")).unwrap().contains("fsr"));
        // varsayılan profil kendi üstüne kopyalanmaz
        assert_eq!(ayar_tasi(&v, &v).unwrap(), 0);
        let _ = fs::remove_dir_all(&d);
    }
}
