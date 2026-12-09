//! Pencere ekrana sığsın. Tasarım 1280x800 mantıksal piksel; Windows ölçeği %125-150 olan dizüstünde
//! (1920x1080 ekranda 1920x1200 fiziksel) pencere ekrandan taşıyor, alt ve sağ kesiliyordu. Açılışta
//! imlecin olduğu ekranın çalışma alanına (görev çubuğu hariç) bakılır, sığmıyorsa ölçek küçültülür
//! (SLINT_SCALE_FACTOR) ve pencere ortalanır.

/// Tasarım boyutu (ui/app.slint `width`/`height`).
pub const GEN: f32 = 1280.0;
pub const YUK: f32 = 800.0;

/// Çalışma alanı (fiziksel piksel) ve sistem ölçeği verildiğinde sığdıran ölçek.
/// `None`: sistem ölçeği zaten sığıyor, dokunma.
pub fn sigdiran_olcek(is_gen: i32, is_yuk: i32, sistem: f32) -> Option<f32> {
    if is_gen <= 0 || is_yuk <= 0 || sistem <= 0.0 {
        return None;
    }
    let sigan = (is_gen as f32 / GEN).min(is_yuk as f32 / YUK);
    if sigan >= sistem {
        return None;
    }
    // aşağı yuvarla: 1.29 → 1.29, 1.2999 → 1.29 (bir piksel taşmasın); çok küçük ekranda bile okunur kalsın
    Some(((sigan * 100.0).floor() / 100.0).max(0.6))
}

/// Kullanıcının seçtiği arayüz boyutu (yüzde, 0 = otomatik) ile istenen ölçek; ekrana sığmıyorsa küçültülür.
/// Döner: (ölçek, sığdırmak için küçültüldü mü).
pub fn olcek_hesapla(is_gen: i32, is_yuk: i32, sistem: f32, yuzde: u32) -> (f32, bool) {
    let istenen = if yuzde == 0 { sistem } else { sistem * yuzde as f32 / 100.0 };
    match sigdiran_olcek(is_gen, is_yuk, istenen) {
        Some(o) => (o, true),
        None => (istenen, false),
    }
}

/// Açılıştaki ölçek bilgisi (Ayarlar sayfası gösterir).
#[derive(Clone, Copy, Default)]
pub struct Olcek {
    pub deger: f32,
    pub sistem: f32,
    pub sigdirildi: bool,
    /// açılışta uygulanan Ayarlar yüzdesi (değişirse "yeniden başlatınca geçer")
    pub yuzde: u32,
}

static ACILIS: std::sync::Mutex<Option<Olcek>> = std::sync::Mutex::new(None);

pub fn acilis() -> Option<Olcek> {
    *ACILIS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Açılışta, pencere kurulmadan önce çağrılır. `yuzde`: Ayarlar > Arayüz boyutu (0 = otomatik).
/// Döner: (çalışma alanı x, y, genişlik, yükseklik, ölçek). SLINT_SCALE_FACTOR zaten verilmişse ona dokunmaz.
pub fn hazirla(yuzde: u32) -> Option<(i32, i32, i32, i32, f32)> {
    // deneme: RAMPA_TEST_EKRAN=1920x1032@1.5 (dizüstü %150 çalışma alanı gibi davran)
    let deneme = std::env::var("RAMPA_TEST_EKRAN").ok().and_then(|v| {
        let (boyut, olcek) = v.split_once('@')?;
        let (g, h) = boyut.split_once('x')?;
        Some((0, 0, g.parse().ok()?, h.parse().ok()?, olcek.parse().ok()?))
    });
    let (x, y, g, h, sistem) = deneme.or_else(calisma_alani)?;
    let verilen = std::env::var("SLINT_SCALE_FACTOR").ok().and_then(|v| v.parse::<f32>().ok());
    let (olcek, sigdirildi) = match verilen {
        Some(v) => (v, false),
        None => {
            let (o, s) = olcek_hesapla(g, h, sistem, yuzde);
            if (o - sistem).abs() > 0.001 {
                std::env::set_var("SLINT_SCALE_FACTOR", format!("{o:.2}"));
            }
            (o, s)
        }
    };
    *ACILIS.lock().unwrap_or_else(|e| e.into_inner()) = Some(Olcek { deger: olcek, sistem, sigdirildi, yuzde });
    Some((x, y, g, h, olcek))
}

/// Pencereyi çalışma alanının ortasına koyar (fiziksel piksel). Sığmayan pencerede üst-sol köşe ekranda kalır.
pub fn ortala(ui: &slint::Window, alan: (i32, i32, i32, i32, f32)) {
    let (x, y, g, h, olcek) = alan;
    let pg = (GEN * olcek).round() as i32;
    let ph = (YUK * olcek).round() as i32;
    let px = x + ((g - pg) / 2).max(0);
    let py = y + ((h - ph) / 2).max(0);
    ui.set_position(slint::PhysicalPosition::new(px, py));
}

#[cfg(windows)]
fn calisma_alani() -> Option<(i32, i32, i32, i32, f32)> {
    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct Nokta {
        x: i32,
        y: i32,
    }
    #[repr(C)]
    #[derive(Default)]
    struct Dortgen {
        sol: i32,
        ust: i32,
        sag: i32,
        alt: i32,
    }
    #[repr(C)]
    #[derive(Default)]
    struct EkranBilgi {
        boy: u32,
        ekran: Dortgen,
        is: Dortgen,
        bayrak: u32,
    }
    #[link(name = "user32")]
    extern "system" {
        fn SetProcessDpiAwarenessContext(baglam: isize) -> i32;
        fn GetCursorPos(n: *mut Nokta) -> i32;
        fn MonitorFromPoint(n: Nokta, bayrak: u32) -> isize;
        fn GetMonitorInfoW(ekran: isize, bilgi: *mut EkranBilgi) -> i32;
    }
    #[link(name = "shcore")]
    extern "system" {
        fn GetDpiForMonitor(ekran: isize, tur: u32, dx: *mut u32, dy: *mut u32) -> i32;
    }
    // SAFETY: yalnız okuma yapan Windows çağrıları; yapılar repr(C) ve boyutu verildi.
    unsafe {
        // Ekran bilgisini fiziksel pikselde okumak için (winit de aynısını yapar; ikinci çağrı zararsız hata döner)
        SetProcessDpiAwarenessContext(-4); // DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2
        let mut n = Nokta::default();
        GetCursorPos(&mut n);
        let ekran = MonitorFromPoint(n, 1); // MONITOR_DEFAULTTOPRIMARY
        if ekran == 0 {
            return None;
        }
        let mut b = EkranBilgi { boy: std::mem::size_of::<EkranBilgi>() as u32, ..Default::default() };
        if GetMonitorInfoW(ekran, &mut b) == 0 {
            return None;
        }
        let (mut dx, mut dy) = (96u32, 96u32);
        if GetDpiForMonitor(ekran, 0, &mut dx, &mut dy) != 0 || dx == 0 {
            dx = 96;
        }
        let w = &b.is;
        Some((w.sol, w.ust, w.sag - w.sol, w.alt - w.ust, dx as f32 / 96.0))
    }
}

#[cfg(not(windows))]
fn calisma_alani() -> Option<(i32, i32, i32, i32, f32)> {
    None
}

#[cfg(test)]
mod testler {
    use super::{olcek_hesapla, sigdiran_olcek};

    #[test]
    fn dizustu_yuzde_150_sigar() {
        // 1920x1080, görev çubuğu 48 px, %150: 1280x800x1.5 = 1920x1200 taşar → 1.29
        assert_eq!(sigdiran_olcek(1920, 1032, 1.5), Some(1.29));
        // %125: 1600x1000 çalışma alanına (1920x1032) sığar, dokunulmaz
        assert_eq!(sigdiran_olcek(1920, 1032, 1.25), None);
        // %175 (14" 1080p): 2240x1400 taşar → 1.29
        assert_eq!(sigdiran_olcek(1920, 1032, 1.75), Some(1.29));
    }

    #[test]
    fn sigan_ekrana_dokunulmaz() {
        assert_eq!(sigdiran_olcek(1920, 1032, 1.0), None);
        assert_eq!(sigdiran_olcek(2560, 1400, 1.5), None); // 1920x1200 sığar
    }

    #[test]
    fn kucuk_ekran_kuculur_ama_okunur_kalir() {
        // 1366x768, %100, görev çubuğu 40 → 728/800 = 0.91
        assert_eq!(sigdiran_olcek(1366, 728, 1.0), Some(0.91));
        assert_eq!(sigdiran_olcek(800, 400, 1.0), Some(0.6));
    }

    #[test]
    fn kullanici_boyutu_ekrana_sigdirilir() {
        // otomatik = sistem ölçeği
        assert_eq!(olcek_hesapla(2560, 1400, 1.0, 0), (1.0, false));
        // %125 seçildi, sığıyor
        assert_eq!(olcek_hesapla(2560, 1400, 1.0, 125), (1.25, false));
        // %150 seçildi, 1080p'ye sığmaz → 1.29
        assert_eq!(olcek_hesapla(1920, 1032, 1.0, 150), (1.29, true));
        // %80: küçültmek her zaman olur
        assert_eq!(olcek_hesapla(1920, 1032, 1.5, 80), (1.2, false));
    }
}
