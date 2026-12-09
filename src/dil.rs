//! Arayüz dili. Kaynak dil Türkçe.
//! - Slint metinleri: `@tr("...")` + `dil/<kod>/LC_MESSAGES/rampa.po` (exe'ye gömülü, msgid = Türkçe).
//! - Rust metinleri: `t!("türkçe", "english", ...)` (dil_makro): Türkçe/İngilizce çağrı yerinde, diğer diller
//!   derlemede aynı po dosyalarından gömülür. Çevirisi olmayan metin o dilde İngilizce görünür.
//! Çevirileri güncellemek: `python araclar\ceviri.py cikar` / `denetle`.

use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dil {
    Tr = 0,
    En,
    Es,
    PtBr,
    De,
    Fr,
    It,
    Pl,
    Ru,
}

/// Ayarlar sayfasındaki sıra.
pub const HEPSI: [Dil; 9] = [Dil::En, Dil::Tr, Dil::Es, Dil::PtBr, Dil::De, Dil::Fr, Dil::It, Dil::Pl, Dil::Ru];

impl Dil {
    /// po klasörü ve rampa.ini değeri.
    pub fn kod(self) -> &'static str {
        match self {
            Dil::Tr => "tr",
            Dil::En => "en",
            Dil::Es => "es",
            Dil::PtBr => "pt_BR",
            Dil::De => "de",
            Dil::Fr => "fr",
            Dil::It => "it",
            Dil::Pl => "pl",
            Dil::Ru => "ru",
        }
    }

    /// Kendi dilinde adı (dil listesi bu adlarla gösterilir).
    pub fn yerel_ad(self) -> &'static str {
        match self {
            Dil::Tr => "Türkçe",
            Dil::En => "English",
            Dil::Es => "Español",
            Dil::PtBr => "Português (Brasil)",
            Dil::De => "Deutsch",
            Dil::Fr => "Français",
            Dil::It => "Italiano",
            Dil::Pl => "Polski",
            Dil::Ru => "Русский",
        }
    }

    /// "pt_BR", "pt-br", "PT" gibi yazımları da kabul eder.
    pub fn kodtan(k: &str) -> Option<Dil> {
        let k = k.trim().to_ascii_lowercase().replace('-', "_");
        let ana = k.split('_').next().unwrap_or("");
        HEPSI.iter().copied().find(|d| d.kod().to_ascii_lowercase() == k).or_else(|| {
            HEPSI.iter().copied().find(|d| d.kod().split('_').next() == Some(ana))
        })
    }

    fn sayidan(n: u8) -> Dil {
        HEPSI.iter().copied().find(|d| *d as u8 == n).unwrap_or(Dil::Tr)
    }
}

static AKTIF: AtomicU8 = AtomicU8::new(Dil::Tr as u8);

pub fn aktif() -> Dil {
    Dil::sayidan(AKTIF.load(Ordering::Relaxed))
}

/// Türkçe dışı her dil. Eski `if en { .. } else { .. }` dalları: Türkçe olmayan her dilde İngilizce.
pub fn en() -> bool {
    aktif() != Dil::Tr
}

pub fn ayarla(d: Dil) {
    AKTIF.store(d as u8, Ordering::Relaxed);
    // Slint: "" kaynak dil (Türkçe); diğerleri gömülü po. Bulunamazsa İngilizce (Türkçe görünmesin).
    let kod = if d == Dil::Tr { "" } else { d.kod() };
    if slint::select_bundled_translation(kod).is_err() && d != Dil::Tr {
        let _ = slint::select_bundled_translation("en");
    }
}

/// Windows arayüz dilinin birincil dil kimliğinden (LANGID & 0x3FF).
pub fn kimlikten(birincil: u16) -> Dil {
    match birincil {
        0x1F => Dil::Tr,
        0x0A => Dil::Es,
        0x16 => Dil::PtBr,
        0x07 => Dil::De,
        0x0C => Dil::Fr,
        0x10 => Dil::It,
        0x15 => Dil::Pl,
        0x19 | 0x22 | 0x23 => Dil::Ru, // Rusça, Ukraynaca, Belarusça
        _ => Dil::En,
    }
}

/// Windows'un arayüz dili (kullanıcı Ayarlar'da seçtiyse rampa.ini'deki seçim önce gelir).
pub fn sistem_dili() -> Dil {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetUserDefaultUILanguage() -> u16;
        }
        // SAFETY: parametresiz Windows çağrısı
        kimlikten(unsafe { GetUserDefaultUILanguage() } & 0x3FF)
    }
    #[cfg(not(windows))]
    Dil::En
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn kodlar_ve_windows_dili() {
        for d in HEPSI {
            assert_eq!(Dil::kodtan(d.kod()), Some(d));
            assert_eq!(Dil::sayidan(d as u8), d);
        }
        assert_eq!(Dil::kodtan("pt-br"), Some(Dil::PtBr));
        assert_eq!(Dil::kodtan("PT"), Some(Dil::PtBr));
        assert_eq!(Dil::kodtan("de_AT"), Some(Dil::De));
        assert_eq!(Dil::kodtan("xx"), None);
        assert_eq!(kimlikten(0x1F), Dil::Tr);
        assert_eq!(kimlikten(0x0416 & 0x3FF), Dil::PtBr);
        assert_eq!(kimlikten(0x22), Dil::Ru);
        assert_eq!(kimlikten(0x04), Dil::En); // Çince: henüz yok, İngilizce
    }
}
