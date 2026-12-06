//! Arayüz dili. Slint metinleri `@tr` + dil/en/LC_MESSAGES/rampa.po ile, Rust'tan gelen metinler
//! `t!("türkçe", "english", ...)` ile çevrilir. Kaynak dil Türkçe.

use std::sync::atomic::{AtomicBool, Ordering};

static INGILIZCE: AtomicBool = AtomicBool::new(false);

pub fn en() -> bool {
    INGILIZCE.load(Ordering::Relaxed)
}

pub fn ayarla(ingilizce: bool) {
    INGILIZCE.store(ingilizce, Ordering::Relaxed);
    // Slint: "" kaynak dil (Türkçe), "en" gömülü İngilizce
    let _ = slint::select_bundled_translation(if ingilizce { "en" } else { "" });
}

/// Sistem dili Türkçe değilse İngilizce başla (kullanıcı seçimi rampa.ini'de saklanır ve önce gelir).
pub fn sistem_ingilizce_mi() -> bool {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetUserDefaultUILanguage() -> u16;
        }
        // SAFETY: parametresiz Windows çağrısı. 0x1F = LANG_TURKISH (birincil dil kimliği)
        let dil = unsafe { GetUserDefaultUILanguage() };
        dil & 0x3FF != 0x1F
    }
    #[cfg(not(windows))]
    false
}

/// `t!("Türkçe {x}", "English {x}", ...)`: seçili dile göre biçimlendirir, `String` döner.
macro_rules! t {
    ($tr:literal, $en:literal $(, $a:expr)* $(,)?) => {
        if crate::dil::en() { format!($en $(, $a)*) } else { format!($tr $(, $a)*) }
    };
}
