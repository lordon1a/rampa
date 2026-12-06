#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Rampa: larp için Türkçe başlatıcı. Oyun ya da larp dosyası içermez.

#[macro_use]
mod dil;
mod ayar;
mod indir;
mod yama;
mod larp;
mod rapor;
mod sistem;

use ayar::Ayar;
use larp::Paket;
use slint::{ModelRc, SharedString, VecModel};
use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

slint::include_modules!();

/// Pencere önde mi (simge durumunda ya da arkadaysa animasyon durur).
#[cfg(windows)]
fn onde(ui: &AppWindow) -> bool {
    if std::env::var_os("RAMPA_TEST_ODAKTA").is_some() {
        return true; // ölçüm: arkadayken de "önde" say
    }
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    #[link(name = "user32")]
    extern "system" {
        fn GetForegroundWindow() -> isize;
    }
    let pencere = ui.window().window_handle();
    let Ok(h) = pencere.window_handle() else { return true };
    match h.as_raw() {
        // SAFETY: parametresiz Windows çağrısı
        RawWindowHandle::Win32(w) => (unsafe { GetForegroundWindow() }) == w.hwnd.get(),
        _ => true,
    }
}
#[cfg(not(windows))]
fn onde(_: &AppWindow) -> bool {
    true
}

/// Çerçevesiz pencerede Windows 11 yuvarlak köşeleri (DWMWA_WINDOW_CORNER_PREFERENCE = DWMWCP_ROUND).
#[cfg(windows)]
fn kose_yuvarla(ui: &AppWindow) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(h: isize, attr: u32, val: *const u32, size: u32) -> i32;
    }
    let pencere = ui.window().window_handle();
    if let Ok(h) = pencere.window_handle() {
        if let RawWindowHandle::Win32(w) = h.as_raw() {
            let yuvarlak: u32 = 2;
            // SAFETY: geçerli pencere tutamacı, 4 baytlık değer
            unsafe { DwmSetWindowAttribute(w.hwnd.get(), 33, &yuvarlak, 4) };
        }
    }
}
#[cfg(not(windows))]
fn kose_yuvarla(_: &AppWindow) {}

fn larp_acik() -> bool {
    // ekran görüntüsü/ölçüm için: oyun açıkken de "kapalı" görünümü (Oyna'ya basılmaz, yalnız görüntü)
    if std::env::var_os("RAMPA_TEST_OYUN_KAPALI").is_some() {
        return false;
    }
    sistem::surec_var("larp.exe")
}

/// Ayardaki klasör, yoksa RAMPA_LARP, yoksa exe'nin yanındaki "Larp" klasörü.
fn paket_bul(a: &Ayar) -> Option<Paket> {
    let mut adaylar: Vec<PathBuf> = Vec::new();
    adaylar.extend(a.larp.clone());
    adaylar.extend(std::env::var_os("RAMPA_LARP").map(PathBuf::from));
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            adaylar.push(d.join("Larp"));
            adaylar.push(d.to_path_buf());
        }
    }
    adaylar.iter().find_map(|d| Paket::ac(d))
}

fn kisalt(p: &std::path::Path) -> String {
    let s = p.display().to_string();
    match std::env::var("USERPROFILE") {
        Ok(h) if s.starts_with(&h) => format!("~{}", &s[h.len()..]),
        _ => s,
    }
}

struct Durum {
    ayar: Ayar,
    paket: Option<Paket>,
    /// son gösterilen oturumun imzası (pencere sayısı, donma): değişmediyse arayüz yeniden kurulmaz,
    /// yoksa şerit her 3 sn'de sıfırdan büyür
    son_oturum: (usize, u32),
    /// Türkçe yamanın son sürüm bilgisi (bir kez sorulur)
    yama_surum: Option<indir::Surum>,
    yama_iptal: Arc<AtomicBool>,
}

fn oturum_yaz(ui: &AppWindow, d: &mut Durum) {
    let o = d.paket.as_ref().map(|p| rapor::oku(&p.dir.join("logs"))).unwrap_or_default();
    let imza = (o.kareler.len(), o.donma);
    if imza == d.son_oturum && imza != (0, 0) {
        return;
    }
    d.son_oturum = imza;
    ui.set_oturum_var(o.var);
    if !o.var {
        return;
    }
    ui.set_o_fps(o.ort_fps);
    ui.set_o_donma(o.donma as i32);
    ui.set_o_cizim(o.cizim as i32);
    ui.set_o_sure(t!("{} dk", "{} min", o.dakika).into());
    // en fazla 60 pencere göster (son 5 dk)
    let k: Vec<f32> = o.kareler.iter().rev().take(60).rev().copied().collect();
    ui.set_o_kareler(ModelRc::new(VecModel::from(k)));
    let oneri = if o.donma > 0 {
        t!("En uzun donma {:.1} sn, son donma {}. dakikada. Boş RAM'i artırmak en çok işe yarayan şey.", "Longest freeze {:.1} s, last one at minute {}. Freeing up RAM helps the most.",
                o.en_uzun_ms / 1000.0, o.donma_dk.unwrap_or(0))
    } else if o.cizim > 6000 {
        t!("Donma yok. Kare başına çizim yüksek: işlemci sınırda, arka plandaki programları kapat.", "No freezes. Draws per frame are high: the CPU is at its limit, close background apps.").to_string()
    } else {
        t!("Donma yok, oturum temiz.", "No freezes, clean session.").to_string()
    };
    ui.set_o_oneri(oneri.into());
}

fn paket_yaz(ui: &AppWindow, d: &Durum) {
    match &d.paket {
        Some(p) => {
            ui.set_surum(format!("larp {}", p.surum()).into());
            ui.set_larp_klasoru(kisalt(&p.dir).into());
            ui.set_oyun_klasoru(p.oyun_dir().map(|o| kisalt(&o)).unwrap_or_else(|| t!("seçilmedi", "not chosen").into()).into());
            let i = larp::onayar_bul(&p.ayar_dosyasi());
            ui.set_onayar(i.map_or(-1, |i| i as i32));
        }
        None => {
            ui.set_surum(t!("larp yok", "no larp").into());
            ui.set_larp_klasoru(t!("seçilmedi", "not chosen").into());
            ui.set_oyun_klasoru("—".into());
        }
    }
    ui.set_series_x(d.ayar.series_x);
}

/// Sistem kontrolünü arka planda yapar (nvidia-smi, larp nv-profile, powercfg ~1 sn sürebilir).
fn kontrol_baslat(ui: &AppWindow, d: &Rc<RefCell<Durum>>) {
    ui.set_kontrol_suruyor(true);
    let dir = d.borrow().paket.as_ref().map(|p| p.dir.clone());
    let zayif = ui.as_weak();
    std::thread::spawn(move || {
        let paket = dir.as_deref().and_then(Paket::ac);
        let s = sistem::kontrol(paket.as_ref());
        let _ = slint::invoke_from_event_loop(move || {
            let Some(ui) = zayif.upgrade() else { return };
            let maddeler: Vec<Madde> = s
                .maddeler
                .iter()
                .map(|m| Madde {
                    durum: match m.durum { sistem::Durum::Tamam => 0, sistem::Durum::Uyari => 1, sistem::Durum::Hata => 2 },
                    ad: m.ad.clone().into(),
                    deger: m.deger.clone().into(),
                    eylem: m.eylem.as_ref().map(|e| e.0.clone()).unwrap_or_default().into(),
                    eylem_id: m.eylem.as_ref().map(|e| e.1.clone()).unwrap_or_default().into(),
                })
                .collect();
            let tamam = maddeler.iter().filter(|m| m.durum == 0).count();
            let hata = maddeler.iter().any(|m| m.durum == 2);
            let uyari = maddeler.iter().find(|m| m.durum == 1);
            let hal = if hata { 2 } else if uyari.is_some() { 1 } else { 0 };
            ui.set_kontrol_ozet(format!("{tamam}/{}", maddeler.len()).into());
            ui.set_kontrol_renk(hal);
            ui.set_hal(hal);
            let vram = s.vram.map(|b| (b as f64 / 1_073_741_824.0).round() as u32);
            if let Some(g) = vram {
                ui.set_vram_not(t!("{g} GB için", "for {g} GB").into());
            }
            ui.set_onbellek(sistem::gb(s.onbellek).into());
            let alt = match (hal, uyari) {
                (2, _) => t!("Oyna'ya bas, eksik olanı birlikte seçelim. Rampa oyun dosyası taşımaz, seninkini kullanır.", "Press Play and we'll pick what's missing together. Rampa carries no game files; it uses yours.").to_string(),
                (1, Some(u)) => t!("Bir şey kaldı: {} ({}). Düzeltmeden de oynayabilirsin.", "One thing left: {} ({}). You can play without fixing it.", u.ad, u.deger),
                _ => t!("Sistemi kontrol ettim, ayarlar {} ekran kartına göre. Pipeline'lar hazır.", "System checked, settings picked for your {} graphics card. Pipelines are ready.",
                             vram.map(|g| format!("{g} GB")).unwrap_or_else(|| "senin".into())),
            };
            ui.set_altyazi(alt.into());
            ui.set_maddeler(ModelRc::new(VecModel::from(maddeler)));
            ui.set_kontrol_suruyor(false);
        });
    });
}

fn klasor_sec(baslik: &str) -> Option<PathBuf> {
    rfd::FileDialog::new().set_title(baslik).pick_folder()
}

/// Oynamak için eksik olan ilk adım: 1 larp klasörü, 2 oyun klasörü, 0 eksik yok.
fn eksik_adim(d: &Durum) -> i32 {
    match &d.paket {
        None => 1,
        Some(p) if !p.oyun_var() => 2,
        Some(_) => 0,
    }
}

fn kurulum_ac(ui: &AppWindow, adim: i32) {
    ui.set_kurulum_hata(false);
    ui.set_kurulum_bilgi(SharedString::new());
    ui.set_kurulum(adim);
}

fn oyunu_baslat(ui: &AppWindow, d: &Durum) {
    let Some(p) = &d.paket else { return };
    if std::env::var_os("RAMPA_TEST_OYUN_KAPALI").is_some() {
        ui.set_bildirim(t!("Test modu: oyun başlatılmadı.", "Test mode: the game was not started.").into());
        return;
    }
    match p.baslat(d.ayar.series_x) {
        Ok(()) => {
            ui.set_oyun_acik(true);
            ui.set_bildirim(t!("larp açılıyor: Xbox Series {}. Konsol penceresi oyunla birlikte kapanır.", "Starting larp as Xbox Series {}. The console window closes with the game.",
                                    if d.ayar.series_x { "X" } else { "S" }).into());
        }
        Err(e) => ui.set_bildirim(t!("Açılamadı: {e}", "Could not start: {e}").into()),
    }
}

fn main() -> Result<(), slint::PlatformError> {
    // Çalıştırdığımız programlar (nvidia-smi, larp nv-profile, powercfg) bozuksa Windows'un modal hata
    // pencereleri açılmasın: SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX | SEM_NOOPENFILEERRORBOX
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn SetErrorMode(mode: u32) -> u32;
        }
        // SAFETY: süreç genelinde bir bayrak; alt süreçler bunu miras alır
        unsafe { SetErrorMode(0x0001 | 0x0002 | 0x8000) };
    }
    let ayar = Ayar::oku();
    // dil: RAMPA_TEST_DIL (ekran görüntüsü) > rampa.ini > sistem dili
    let ingilizce = match std::env::var("RAMPA_TEST_DIL").as_deref() {
        Ok("en") => true,
        Ok("tr") => false,
        _ => ayar.ingilizce.unwrap_or_else(dil::sistem_ingilizce_mi),
    };
    let ui = AppWindow::new()?;
    dil::ayarla(ingilizce);
    ui.set_ingilizce(ingilizce);
    let paket = paket_bul(&ayar);
    let d = Rc::new(RefCell::new(Durum { ayar, paket, son_oturum: (0, 0), yama_surum: None, yama_iptal: Arc::new(AtomicBool::new(false)) }));

    paket_yaz(&ui, &d.borrow());
    oturum_yaz(&ui, &mut d.borrow_mut());
    ui.set_oyun_acik(larp_acik());
    ui.set_altyazi(t!("Sistemi kontrol ediyorum…", "Checking your system…").into());
    kontrol_baslat(&ui, &d);

    // Oyna: eksik bir şey varsa önce kurulum penceresi, yoksa başlat
    {
        let (z, d) = (ui.as_weak(), d.clone());
        ui.on_oyna(move || {
            let ui = z.unwrap();
            let adim = eksik_adim(&d.borrow());
            if adim != 0 {
                kurulum_ac(&ui, adim);
                return;
            }
            oyunu_baslat(&ui, &d.borrow());
        });
    }
    // Kurulum penceresi
    {
        let d0 = d.clone();
        let (z, d) = (ui.as_weak(), d.clone());
        ui.on_kurulum_sec(move || {
            let ui = z.unwrap();
            let adim = ui.get_kurulum();
            let baslik = if adim == 1 { t!("larp klasörünü seç", "Choose the larp folder") } else { t!("Oyun klasörünü seç", "Choose the game folder") };
            let Some(secilen) = klasor_sec(&baslik) else { return };
            if adim == 1 {
                match larp::larp_ara(&secilen) {
                    Some(dir) => {
                        let mut dd = d.borrow_mut();
                        dd.ayar.larp = Some(dir.clone());
                        dd.ayar.yaz();
                        dd.paket = Paket::ac(&dir);
                        paket_yaz(&ui, &dd);
                    }
                    None => {
                        ui.set_kurulum_hata(true);
                        ui.set_kurulum_bilgi(format!("{} içinde larp yok (bin\\larp.exe). larp zip'ini açtığın klasörü seç.",
                                                     kisalt(&secilen)).into());
                        return;
                    }
                }
            } else {
                let bulunan = larp::oyun_ara(&secilen);
                let dd = d.borrow();
                match (bulunan, dd.paket.as_ref()) {
                    (Some(oyun), Some(p)) => {
                        if let Err(e) = p.oyun_yaz(&oyun) {
                            ui.set_kurulum_hata(true);
                            ui.set_kurulum_bilgi(t!("game-dir.txt yazılamadı: {e}", "Could not write game-dir.txt: {e}").into());
                            return;
                        }
                        paket_yaz(&ui, &dd);
                    }
                    _ => {
                        ui.set_kurulum_hata(true);
                        ui.set_kurulum_bilgi(t!("{} içinde game_scarlett_master.exe yok. Oyunun ana klasörünü seç.", "No game_scarlett_master.exe in {}. Pick the game's main folder.",
                                                     kisalt(&secilen)).into());
                        return;
                    }
                }
            }
            // sıradaki eksik adım; hepsi tamamsa "Hepsi tamam" ekranı
            let sonraki = eksik_adim(&d.borrow());
            let yol = if adim == 1 {
                d.borrow().paket.as_ref().map(|p| p.dir.clone())
            } else {
                d.borrow().paket.as_ref().and_then(|p| p.oyun_dir())
            };
            kurulum_ac(&ui, if sonraki == 0 { 3 } else { sonraki });
            if let Some(y) = yol {
                ui.set_kurulum_bilgi(format!("Bulundu: {}", kisalt(&y)).into());
            }
            kontrol_baslat(&ui, &d);
        });
        let z = ui.as_weak();
        ui.on_kurulum_vazgec(move || {
            if let Some(ui) = z.upgrade() {
                ui.set_kurulum(0);
            }
        });
        let (z, d) = (ui.as_weak(), d0);
        ui.on_kurulum_oyna(move || {
            let ui = z.unwrap();
            ui.set_kurulum(0);
            oyunu_baslat(&ui, &d.borrow());
        });
    }
    // Series S / X
    {
        let d = d.clone();
        ui.on_konsol_sec(move |x| {
            let mut d = d.borrow_mut();
            d.ayar.series_x = x;
            d.ayar.yaz();
        });
    }
    // Hazır ayar
    {
        let (z, d) = (ui.as_weak(), d.clone());
        ui.on_onayar_sec(move |i| {
            let ui = z.unwrap();
            if larp_acik() {
                ui.set_onayar_mesaj(t!("Oyun açıkken yazmıyorum (F10 üstüne yazar). Kapatınca tekrar bas.", "Not while the game runs (F10 would overwrite it). Press again after closing it.").into());
                return;
            }
            let d = d.borrow();
            let Some(p) = &d.paket else { return };
            match larp::onayar_yaz(&p.ayar_dosyasi(), i as usize) {
                Ok(()) => {
                    ui.set_onayar_mesaj(SharedString::new());
                    paket_yaz(&ui, &d);
                    ui.set_bildirim(t!("{} ayarı yazıldı (eski hali settings.ini.rampa-yedek).", "{} preset written (old copy in settings.ini.rampa-yedek).", larp::ONAYAR[i as usize].0).into());
                }
                Err(e) => ui.set_onayar_mesaj(t!("Yazılamadı: {e}", "Could not write: {e}").into()),
            }
        });
    }
    // Kontrol satırındaki tuşlar
    {
        let (z, d) = (ui.as_weak(), d.clone());
        ui.on_eylem(move |id| {
            let ui = z.unwrap();
            let id = id.as_str();
            if let Some(exe) = id.strip_prefix("kapat:") {
                // /F yok: program normal kapanır (Chrome sekmeleri geri yükler).
                let mut c = Command::new("taskkill");
                c.args(["/IM", exe]);
                #[cfg(windows)]
                { use std::os::windows::process::CommandExt; c.creation_flags(larp::CREATE_NO_WINDOW); }
                let _ = c.status();
                ui.set_bildirim(t!("{exe} kapatılması istendi.", "Asked {exe} to close.").into());
            } else if id == "klasor" {
                kurulum_ac(&ui, 1);
                return;
            } else if id == "oyun" {
                kurulum_ac(&ui, 2);
                return;
            } else if id == "heap" {
                // Yönetici ister: Windows izin penceresini kullanıcı onaylar.
                if let Some(p) = &d.borrow().paket {
                    let exe = p.larp_exe().display().to_string().replace('\'', "''");
                    let _ = Command::new("powershell")
                        .args(["-NoProfile", "-Command",
                               &format!("Start-Process -FilePath '{exe}' -ArgumentList 'nv-profile','--mb','1024' -Verb RunAs -Wait")])
                        .status();
                }
            }
            kontrol_baslat(&ui, &d);
        });
    }
    // Klasör aç
    {
        let d = d.clone();
        ui.on_klasor_ac(move |ne| {
            let d = d.borrow();
            let Some(p) = &d.paket else { return };
            let yol = match ne.as_str() {
                "oyun" => p.oyun_dir(),
                "log" => Some(p.dir.join("logs")),
                _ => Some(p.dir.clone()),
            };
            if let Some(y) = yol {
                let _ = Command::new("explorer").arg(y).spawn();
            }
        });
    }

    // Sürekli hareketin saati: 24 fps, yalnız oyun kapalı ve pencere öndeyken
    let saat = Rc::new(slint::Timer::default());
    {
        let z = ui.as_weak();
        let bas = std::time::Instant::now();
        saat.start(slint::TimerMode::Repeated, Duration::from_millis(42), move || {
            if let Some(ui) = z.upgrade() {
                if ui.get_odakta() && !ui.get_oyun_acik() {
                    // 28600 = 2600 (zemin) ile 2200 (halka) döngülerinin ekoku: sarmada atlama olmaz
                    ui.set_saat_ms((bas.elapsed().as_millis() % 28_600) as f32);
                }
            }
        });
    }

    // Pencere önde mi: 400 ms'de bir (tek Windows çağrısı)
    let odak = slint::Timer::default();
    {
        let z = ui.as_weak();
        let saat2 = saat.clone();
        odak.start(slint::TimerMode::Repeated, Duration::from_millis(400), move || {
            if let Some(ui) = z.upgrade() {
                let o = onde(&ui);
                if ui.get_odakta() != o {
                    ui.set_odakta(o);
                }
                // saat yalnız canlıyken tıkar; durunca 42 ms'lik uyanma da biter
                let canli = o && !ui.get_oyun_acik();
                if canli != saat2.running() {
                    if canli { saat2.restart(); } else { saat2.stop(); }
                }
            }
        });
    }

    // Oyun açık mı + son oturum: 3 sn'de bir (ucuz: süreç listesi + log okuma)
    let zamanlayici = slint::Timer::default();
    {
        let (z, d) = (ui.as_weak(), d.clone());
        zamanlayici.start(slint::TimerMode::Repeated, Duration::from_secs(3), move || {
            let Some(ui) = z.upgrade() else { return };
            let acik = larp_acik();
            let degisti = ui.get_oyun_acik() != acik;
            ui.set_oyun_acik(acik);
            // oyun açıkken oturum kartı güncellenmez (her güncelleme pencereyi çizdirir, oyun CPU'ya aç);
            // oyun kapanınca bir kez yazılır
            if !acik || degisti {
                oturum_yaz(&ui, &mut d.borrow_mut());
            }
            if !acik {
                ui.set_onayar_mesaj(SharedString::new());
            }
        });
    }

    yama_bagla(&ui, &d);
    yama_yenile(&ui, &d.borrow());

    // çerçevesiz pencere: sürükle / küçült / kapat
    {
        let z = ui.as_weak();
        ui.on_surukle(move || {
            use slint::winit_030::WinitWindowAccessor;
            if let Some(ui) = z.upgrade() {
                ui.window().with_winit_window(|w| {
                    let _ = w.drag_window();
                });
            }
        });
        ui.on_dil_sec({
            let (z, d) = (ui.as_weak(), d.clone());
            move |en| {
                let Some(ui) = z.upgrade() else { return };
                if dil::en() == en {
                    return;
                }
                dil::ayarla(en);
                ui.set_ingilizce(en);
                let mut dd = d.borrow_mut();
                dd.ayar.ingilizce = Some(en);
                dd.ayar.yaz();
                // Rust'tan gelen metinleri yeni dilde yeniden yaz
                dd.son_oturum = (usize::MAX, 0);
                paket_yaz(&ui, &dd);
                oturum_yaz(&ui, &mut dd);
                yama_yenile(&ui, &dd);
                drop(dd);
                ui.set_bildirim("".into());
                kontrol_baslat(&ui, &d);
            }
        });
        let z = ui.as_weak();
        ui.on_kucult(move || {
            if let Some(ui) = z.upgrade() {
                ui.window().set_minimized(true);
            }
        });
        ui.on_kapat(|| {
            let _ = slint::quit_event_loop();
        });
    }

    // giriş animasyonu: pencere görünüp ilk kare çizildikten sonra
    {
        let z = ui.as_weak();
        slint::Timer::single_shot(Duration::from_millis(180), move || {
            if let Some(ui) = z.upgrade() {
                kose_yuvarla(&ui);
                ui.set_yuklendi(true);
                // ekran görüntüsü için: RAMPA_TEST_KURULUM=1|2|3 kurulum penceresini açık başlatır
                if let Some(a) = std::env::var("RAMPA_TEST_KURULUM").ok().and_then(|v| v.parse().ok()) {
                    kurulum_ac(&ui, a);
                }
                // test: RAMPA_TEST_DIL_SEC=en|tr açıldıktan 1,5 sn sonra dil düğmesine basılmış gibi davranır
                if let Ok(v) = std::env::var("RAMPA_TEST_DIL_SEC") {
                    let z = ui.as_weak();
                    slint::Timer::single_shot(Duration::from_millis(1500), move || {
                        if let Some(ui) = z.upgrade() {
                            ui.invoke_dil_sec(v == "en");
                        }
                    });
                }
                // ekran görüntüsü için: RAMPA_TEST_SAYFA=4 Türkçe sayfasıyla açar
                if let Some(s) = std::env::var("RAMPA_TEST_SAYFA").ok().and_then(|v| v.parse::<i32>().ok()) {
                    ui.set_sayfa(s);
                    if s == 4 {
                        ui.invoke_turkce_acildi();
                    }
                }
            }
        });
    }

    ui.run()
}

// ---------------------------------------------------------------- Türkçe yama

fn mb(b: u64) -> String {
    format!("{:.1} MB", b as f64 / 1_048_576.0).replace('.', if crate::dil::en() { "." } else { "," })
}

/// "2026-11-29T04:04:15Z" -> "29.11.2026"
fn tarih(iso: &str) -> String {
    let p: Vec<&str> = iso.get(..10).unwrap_or("").split('-').collect();
    if p.len() != 3 { return String::new() }
    if crate::dil::en() { format!("{}-{}-{}", p[0], p[1], p[2]) } else { format!("{}.{}.{}", p[2], p[1], p[0]) }
}

fn yama_yenile(ui: &AppWindow, d: &Durum) {
    let Some(p) = &d.paket else {
        ui.set_yama_kurulu(false);
        ui.set_yama_yer(t!("larp seçilmedi", "larp not chosen").into());
        ui.set_yama_calisma(0);
        ui.set_yama_calisma_metin("—".into());
        ui.set_yama_ozet(t!("Türkçe yama yok", "No Turkish patch").into());
        return;
    };
    let bin = p.dir.join("bin");
    let y = yama::durum(&bin);
    ui.set_yama_kurulu(y.kurulu);
    ui.set_yama_kurulu_surum(y.surum.clone().unwrap_or_else(|| t!("elle kurulmuş", "installed by hand").into()).into());
    ui.set_yama_acik(y.acik);
    ui.set_yama_guvenli_harf(y.guvenli_harf);
    ui.set_yama_yer(format!("{}\\tr_yama", kisalt(&bin)).into());
    let (k, metin) = match (&y.calisma, y.kurulu) {
        (_, false) => (0, "—".to_string()),
        (yama::Calisma::Calisti, _) => (1, t!("Evet, Türkçe metin geldi", "Yes, Turkish text came through").into()),
        (yama::Calisma::Kuruldu, _) => (2, t!("Oyuna bağlandı, çeviri bekleniyor", "Hooked into the game, waiting for text").into()),
        (yama::Calisma::SurumUyusmadi, _) => (3, t!("Hayır: oyun sürümü yamanınkiyle uyuşmuyor", "No: the game version doesn't match the patch").into()),
        (yama::Calisma::Hata(e), _) => (4, t!("Hata: {e}", "Error: {e}")),
        (yama::Calisma::Bilinmiyor, _) => (0, t!("Henüz bilinmiyor: oyunu bir kez aç", "Not known yet: start the game once").into()),
    };
    ui.set_yama_calisma(k);
    ui.set_yama_calisma_metin(metin.into());
    ui.set_yama_ozet(match (y.kurulu, y.acik) {
        (true, true) => t!("Türkçe yama açık", "Turkish patch on"),
        (true, false) => t!("Türkçe yama kapalı", "Turkish patch off"),
        _ => t!("Türkçe yama yok", "No Turkish patch"),
    }.into());
    if y.yabanci_winmm && !y.kurulu {
        ui.set_yama_mesaj(t!("bin klasöründe başka bir winmm.dll var (başka bir mod). Rampa onun üstüne kurmaz.", "There's another winmm.dll in the bin folder (another mod). Rampa won't install over it.").into());
        ui.set_yama_mesaj_hata(true);
    }
    let son = d.yama_surum.as_ref().map(|s| s.tag_name.clone()).unwrap_or_default();
    ui.set_yama_guncel(y.kurulu && !son.is_empty() && y.surum.as_deref() == Some(son.as_str()));
}

/// Son sürümü arka planda sorar (bir kez; hata olursa sayfa her açılışta yeniden dener).
fn yama_surum_sor(ui: &AppWindow, d: &Rc<RefCell<Durum>>) {
    if d.borrow().yama_surum.is_some() {
        return;
    }
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let s = indir::son_surum(yama::REPO, "RAMPA_YAMA_BESLEME");
        let _ = slint::invoke_from_event_loop(move || {
            let Some(ui) = z.upgrade() else { return };
            match s {
                Ok(s) => {
                    ui.set_yama_son_surum(s.tag_name.clone().into());
                    ui.set_yama_son_tarih(s.published_at.as_deref().map(tarih).unwrap_or_default().into());
                    if let Some(v) = s.assets.iter().find(|v| v.name == yama::VARLIK) {
                        ui.set_yama_boyut(mb(v.size).into());
                    }
                    ui.invoke_yama_surum_geldi(s.tag_name.clone().into(), serde_json::to_string(&s.assets.iter()
                        .map(|v| (v.name.clone(), v.size, v.browser_download_url.clone(), v.digest.clone()))
                        .collect::<Vec<_>>()).unwrap_or_default().into());
                }
                Err(e) => {
                    ui.set_yama_son_surum("".into());
                    ui.set_yama_mesaj(t!("Son sürüme bakılamadı: {e}", "Couldn't check the latest version: {e}").into());
                    ui.set_yama_mesaj_hata(true);
                }
            }
        });
    });
}

fn yama_bagla(ui: &AppWindow, d: &Rc<RefCell<Durum>>) {
    // sürüm bilgisi gelince Durum'a yaz (iş parçacığından Rc'ye erişilmez; olay döngüsünden geçer)
    {
        let (z, d) = (ui.as_weak(), d.clone());
        ui.on_yama_surum_geldi(move |tag, varliklar| {
            let v: Vec<(String, u64, String, Option<String>)> = serde_json::from_str(&varliklar).unwrap_or_default();
            d.borrow_mut().yama_surum = Some(indir::Surum {
                tag_name: tag.to_string(),
                published_at: None,
                assets: v.into_iter().map(|(name, size, browser_download_url, digest)| indir::Varlik { name, size, browser_download_url, digest }).collect(),
            });
            if let Some(ui) = z.upgrade() {
                yama_yenile(&ui, &d.borrow());
            }
        });
    }
    {
        let (z, d) = (ui.as_weak(), d.clone());
        ui.on_turkce_acildi(move || {
            let ui = z.unwrap();
            yama_yenile(&ui, &d.borrow());
            yama_surum_sor(&ui, &d);
        });
    }
    // Kur / güncelle
    {
        let (z, d) = (ui.as_weak(), d.clone());
        ui.on_yama_kur(move || {
            let ui = z.unwrap();
            ui.set_yama_mesaj_hata(true);
            if larp_acik() {
                ui.set_yama_mesaj(t!("Oyun açıkken kurulmaz (winmm.dll kullanımda). Oyunu kapatıp tekrar bas.", "Can't install while the game runs (winmm.dll is in use). Close it and press again.").into());
                return;
            }
            let dd = d.borrow();
            let Some(p) = &dd.paket else {
                ui.set_yama_mesaj(t!("Önce larp klasörünü seç (Oyna'ya bas, kurulum sorar).", "Choose the larp folder first (press Play, setup asks).").into());
                return;
            };
            let Some(surum) = dd.yama_surum.clone() else {
                ui.set_yama_mesaj(t!("Son sürüm bilgisi henüz gelmedi; birazdan tekrar bas.", "Release info hasn't arrived yet; press again in a moment.").into());
                drop(dd);
                yama_surum_sor(&ui, &d);
                return;
            };
            let Some(varlik) = surum.assets.iter().find(|v| v.name == yama::VARLIK).cloned() else {
                ui.set_yama_mesaj(t!("{} sürümünde {} yok.", "Release {} has no {}.", surum.tag_name, yama::VARLIK).into());
                return;
            };
            let bin = p.dir.join("bin");
            let iptal = dd.yama_iptal.clone();
            iptal.store(false, Ordering::Relaxed);
            ui.set_yama_mesaj(SharedString::new());
            ui.set_yama_ilerleme(0.0);
            ui.set_yama_ilerleme_metin(t!("Bağlanıyor…", "Connecting…").into());
            ui.set_yama_indiriliyor(true);
            let z2 = ui.as_weak();
            std::thread::spawn(move || {
                let mut son_bildirim = std::time::Instant::now();
                let z3 = z2.clone();
                let sonuc = indir::indir(&varlik, &indir::indirme_dir(), |al, top| {
                    if son_bildirim.elapsed() < Duration::from_millis(120) && al < top {
                        return;
                    }
                    son_bildirim = std::time::Instant::now();
                    let z = z3.clone();
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(ui) = z.upgrade() {
                            let oran = if top > 0 { al as f32 / top as f32 } else { 0.0 };
                            ui.set_yama_ilerleme(oran);
                            ui.set_yama_ilerleme_metin(t!("İndiriliyor · {} / {} · %{:.0}", "Downloading · {} / {} · {:.0}%", mb(al), mb(top), oran * 100.0).into());
                        }
                    });
                }, || iptal.load(Ordering::Relaxed))
                .and_then(|zip| {
                    let z = z2.clone();
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(ui) = z.upgrade() {
                            ui.set_yama_ilerleme(1.0);
                            ui.set_yama_ilerleme_metin(t!("Doğrulandı, kuruluyor…", "Verified, installing…").into());
                        }
                    });
                    let r = yama::kur(&bin, &zip, &surum.tag_name);
                    let _ = std::fs::remove_file(&zip);
                    r
                });
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = z2.upgrade() else { return };
                    ui.set_yama_indiriliyor(false);
                    match sonuc {
                        Ok(()) => {
                            ui.set_yama_mesaj_hata(false);
                            ui.set_yama_mesaj(t!("Kuruldu ve SHA-256 ile doğrulandı. Oyunu aç; çalışıp çalışmadığı burada görünecek.", "Installed and verified with SHA-256. Start the game; whether it worked shows up here.").into());
                        }
                        Err(e) => {
                            ui.set_yama_mesaj_hata(true);
                            ui.set_yama_mesaj(e.into());
                        }
                    }
                    ui.invoke_turkce_acildi();
                });
            });
        });
    }
    {
        let d = d.clone();
        ui.on_yama_iptal(move || d.borrow().yama_iptal.store(true, Ordering::Relaxed));
    }
    // Kaldır
    {
        let (z, d) = (ui.as_weak(), d.clone());
        ui.on_yama_kaldir(move || {
            let ui = z.unwrap();
            if larp_acik() {
                ui.set_yama_mesaj_hata(true);
                ui.set_yama_mesaj(t!("Oyun açıkken kaldırılmaz (winmm.dll kullanımda).", "Can't remove while the game runs (winmm.dll is in use).").into());
                return;
            }
            let dd = d.borrow();
            let Some(p) = &dd.paket else { return };
            match yama::kaldir(&p.dir.join("bin")) {
                Ok(()) => {
                    ui.set_yama_mesaj_hata(false);
                    ui.set_yama_mesaj(t!("Yama kaldırıldı. Oyun İngilizce açılır.", "Patch removed. The game starts in English.").into());
                }
                Err(e) => {
                    ui.set_yama_mesaj_hata(true);
                    ui.set_yama_mesaj(e.into());
                }
            }
            yama_yenile(&ui, &dd);
        });
    }
    // Ayarlar (tr_yama.ini)
    {
        let (z, d) = (ui.as_weak(), d.clone());
        ui.on_yama_ayar(move |k, v| {
            let ui = z.unwrap();
            let dd = d.borrow();
            let Some(p) = &dd.paket else { return };
            let ini = p.dir.join("bin").join("tr_yama").join("tr_yama.ini");
            if let Err(e) = yama::ini_yaz(&ini, k.as_str(), if v { "1" } else { "0" }) {
                ui.set_yama_mesaj_hata(true);
                ui.set_yama_mesaj(t!("Ayar yazılamadı: {e}", "Could not save the setting: {e}").into());
            }
            yama_yenile(&ui, &dd);
        });
    }
    ui.on_yama_github(|| {
        let _ = Command::new("explorer").arg(format!("https://github.com/{}", yama::REPO)).spawn();
    });
}
