#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Rampa: larp için Türkçe başlatıcı. Oyun ya da larp dosyası içermez.

mod ayar;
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
use std::time::Duration;

slint::include_modules!();

fn larp_acik() -> bool {
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};
    let mut s = System::new();
    s.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    s.processes().values().any(|p| p.name().eq_ignore_ascii_case("larp.exe"))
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
}

fn oturum_yaz(ui: &AppWindow, p: Option<&Paket>) {
    let o = p.map(|p| rapor::oku(&p.dir.join("logs"))).unwrap_or_default();
    ui.set_oturum_var(o.var);
    if !o.var {
        return;
    }
    ui.set_o_fps(format!("{:.0}", o.ort_fps).into());
    ui.set_o_donma(o.donma.to_string().into());
    // 7412 -> "7.412" (Türkçe binlik ayırıcı)
    let c = o.cizim.to_string();
    let cizim = if c.len() > 3 { format!("{}.{}", &c[..c.len() - 3], &c[c.len() - 3..]) } else { c };
    ui.set_o_cizim(cizim.into());
    ui.set_o_sure(format!("{} dk", o.dakika).into());
    // en fazla 60 pencere göster (son 5 dk)
    let k: Vec<f32> = o.kareler.iter().rev().take(60).rev().copied().collect();
    ui.set_o_kareler(ModelRc::new(VecModel::from(k)));
    let oneri = if o.donma > 0 {
        format!("En uzun donma {:.1} sn, son donma {}. dakikada. Boş RAM'i artırmak en çok işe yarayan şey.",
                o.en_uzun_ms / 1000.0, o.donma_dk.unwrap_or(0))
    } else if o.cizim > 6000 {
        "Donma yok. Kare başına çizim yüksek: işlemci sınırda, arka plandaki programları kapat.".to_string()
    } else {
        "Donma yok, oturum temiz.".to_string()
    };
    ui.set_o_oneri(oneri.into());
}

fn paket_yaz(ui: &AppWindow, d: &Durum) {
    match &d.paket {
        Some(p) => {
            ui.set_surum(format!("larp {}", p.surum()).into());
            ui.set_larp_klasoru(kisalt(&p.dir).into());
            ui.set_oyun_klasoru(p.oyun_dir().map(|o| kisalt(&o)).unwrap_or_else(|| "seçilmedi".into()).into());
            let i = larp::onayar_bul(&p.ayar_dosyasi());
            ui.set_onayar(i.map_or(-1, |i| i as i32));
            ui.set_onayar_ozet(match i {
                Some(i) => larp::onayar_ozet(i).into(),
                None => "Senin F10'da yaptığın ayarlar. Birine basarsan o yazılır.".into(),
            });
        }
        None => {
            ui.set_surum("larp yok".into());
            ui.set_larp_klasoru("seçilmedi".into());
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
                ui.set_vram_not(format!("{g} GB için").into());
            }
            ui.set_onbellek(sistem::gb(s.onbellek).into());
            let alt = match (hal, uyari) {
                (2, _) => "Önce larp ve oyun klasörünü seçelim. Rampa oyun dosyası taşımaz, seninkini kullanır.".to_string(),
                (1, Some(u)) => format!("Bir şey kaldı: {} ({}). Düzeltmeden de oynayabilirsin.", u.ad, u.deger),
                _ => format!("Sistemi kontrol ettim, ayarlar {} ekran kartına göre. Pipeline'lar hazır.",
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

fn main() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;
    let ayar = Ayar::oku();
    let paket = paket_bul(&ayar);
    let d = Rc::new(RefCell::new(Durum { ayar, paket }));

    paket_yaz(&ui, &d.borrow());
    oturum_yaz(&ui, d.borrow().paket.as_ref());
    ui.set_oyun_acik(larp_acik());
    ui.set_altyazi("Sistemi kontrol ediyorum…".into());
    kontrol_baslat(&ui, &d);

    // Oyna
    {
        let (z, d) = (ui.as_weak(), d.clone());
        ui.on_oyna(move || {
            let ui = z.unwrap();
            let d = d.borrow();
            let Some(p) = &d.paket else { return };
            match p.baslat(d.ayar.series_x) {
                Ok(()) => {
                    ui.set_oyun_acik(true);
                    ui.set_bildirim(format!("larp açılıyor: Xbox Series {}. Konsol penceresi oyunla birlikte kapanır.",
                                            if d.ayar.series_x { "X" } else { "S" }).into());
                }
                Err(e) => ui.set_bildirim(format!("Açılamadı: {e}").into()),
            }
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
                ui.set_onayar_mesaj("Oyun açıkken yazmıyorum (F10 üstüne yazar). Kapatınca tekrar bas.".into());
                return;
            }
            let d = d.borrow();
            let Some(p) = &d.paket else { return };
            match larp::onayar_yaz(&p.ayar_dosyasi(), i as usize) {
                Ok(()) => {
                    ui.set_onayar_mesaj(SharedString::new());
                    paket_yaz(&ui, &d);
                    ui.set_bildirim(format!("{} ayarı yazıldı (eski hali settings.ini.rampa-yedek).", larp::ONAYAR[i as usize].0).into());
                }
                Err(e) => ui.set_onayar_mesaj(format!("Yazılamadı: {e}").into()),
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
                ui.set_bildirim(format!("{exe} kapatılması istendi.").into());
            } else if id == "klasor" {
                if let Some(dir) = klasor_sec("larp klasörünü seç (içinde bin\\larp.exe olan)") {
                    let mut d = d.borrow_mut();
                    match Paket::ac(&dir) {
                        Some(p) => {
                            d.ayar.larp = Some(dir);
                            d.ayar.yaz();
                            d.paket = Some(p);
                        }
                        None => ui.set_bildirim("Bu klasörde bin\\larp.exe yok.".into()),
                    }
                    paket_yaz(&ui, &d);
                }
            } else if id == "oyun" {
                let d = d.borrow();
                if let (Some(p), Some(dir)) = (&d.paket, klasor_sec("Oyun klasörünü seç (içinde game_scarlett_master.exe olan)")) {
                    if dir.join("game_scarlett_master.exe").is_file() {
                        let _ = std::fs::write(p.dir.join("game-dir.txt"), format!("{}\r\n", dir.display()));
                        paket_yaz(&ui, &d);
                    } else {
                        ui.set_bildirim("Bu klasörde game_scarlett_master.exe yok.".into());
                    }
                }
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

    // Oyun açık mı + son oturum: 3 sn'de bir (ucuz: süreç listesi + log okuma)
    let zamanlayici = slint::Timer::default();
    {
        let (z, d) = (ui.as_weak(), d.clone());
        zamanlayici.start(slint::TimerMode::Repeated, Duration::from_secs(3), move || {
            let Some(ui) = z.upgrade() else { return };
            let acik = larp_acik();
            ui.set_oyun_acik(acik);
            oturum_yaz(&ui, d.borrow().paket.as_ref());
            if !acik {
                ui.set_onayar_mesaj(SharedString::new());
            }
        });
    }

    ui.run()
}
