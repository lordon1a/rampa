#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Rampa: larp için Türkçe başlatıcı. Oyun ya da larp dosyası içermez.

#[macro_use]
extern crate dil_makro; // t!("türkçe", "english", ..)
mod dil;
mod ayar;
mod denetle;
mod bakim;
mod baslat;
mod bul;
mod dilih;
mod discord_rpc;
mod nabiz;
mod gecmis;
mod grafik;
mod guncelle;
mod hazir_kayit;
mod helix;
mod kayit;
mod indir;
mod larp;
mod larp_indir;
mod canli_log;
mod haber;
mod katalog;
mod mfg;
mod portwatch;
mod modlar;
mod pencere;
mod paylasim;
mod profil;
mod rapor;
mod secenek;
mod sistem;
mod tablo;
mod tahmin;
mod takilma;
mod tus;
mod truekeys;
mod vodka;
mod yama;
mod yenilik;
mod spotify;
mod yetiskin;

use ayar::{Ayar, Port};
use larp::Paket;
use slint::{Model, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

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

fn test_modu() -> bool {
    std::env::var_os("RAMPA_TEST_OYUN_KAPALI").is_some()
}

/// Modun dosyalarını kullanan oyun açık mı. bin\ ve mods\'a kurulan modlar yalnız o portun klasöründen açılmış
/// oyunu ilgilendirir: başka portta oynarken ya da yolu bu klasörde olmayan bir süreç varken kurulum engellenmez
/// (10.12 Discord erhan: "başarımlar modu kurulmuyor"; başka port açıkken "Oyun açıkken kurmuyorum" diyordu).
/// Oyun klasörüne kurulanlar (TrueKeys) her portta ortak: herhangi bir oyun açıksa beklenir.
fn mod_oyunu_acik(h: &modlar::ModHedef, t: &modlar::ModTanim) -> bool {
    if !larp_acik() {
        return false;
    }
    if t.yer == modlar::Yer::OyunDir {
        return true;
    }
    let kok = h.bin_dir.parent().unwrap_or(&h.bin_dir).to_path_buf();
    let kucuk = |p: &std::path::Path| p.to_string_lossy().to_lowercase().replace('/', "\\");
    let kok_s = kucuk(&kok);
    sistem::surec_yollari(&["larp.exe", "vodka.exe"])
        .into_iter()
        .any(|y| y.map_or(true, |y| kucuk(&y).starts_with(&kok_s)))
}

fn larp_acik() -> bool {
    // ekran görüntüsü/ölçüm için: oyun açıkken de "kapalı" görünümü (Oyna'ya basılmaz, yalnız görüntü)
    if test_modu() || std::env::var_os("RAMPA_TEST_ACIK_YOK").is_some() {
        return false;
    }
    sistem::surec_var("larp.exe") || sistem::surec_var("vodka.exe")
}

/// Ayardaki klasör, yoksa RAMPA_LARP, yoksa exe'nin yanındaki "Larp" klasörü.
/// "Başka bir port"ta seçilen exe tanınan bir port klasöründeyse (`<port>\bin\larp.exe`, VODKA kökü) o klasör.
/// Grafik ve Modlar o zaman eski larp paketinin değil, gerçekten açılan portun settings.ini'sini ve mod klasörünü
/// gösterir (10.12 Discord Egee: ayarlar oyunda değişmiyordu).
fn ozel_exe_paketi(a: &Ayar) -> Option<Paket> {
    if a.port != Port::Ozel {
        return None;
    }
    let ust = a.ozel_exe.as_deref()?.parent()?;
    let kok = if ust.file_name().is_some_and(|n| n.eq_ignore_ascii_case("bin")) { ust.parent()? } else { ust };
    Paket::ac(kok)
}

fn paket_bul(a: &Ayar) -> Option<Paket> {
    if let Some(p) = ozel_exe_paketi(a) {
        return Some(p);
    }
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

fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

/// Sistem kontrolünden kalan donanım bilgisi.
#[derive(Clone, Default)]
struct SistemBilgi {
    kart: String,
    surucu: String,
    vram_gb: f32,
    ram_gb: f32,
    ram_toplam: u64,
    islemci: String,
    is_parcacigi: usize,
    nvidia: bool,
    heap: Option<bool>,
    hags: Option<bool>,
    sanal_gb: Option<f32>,
    avx2: bool,
    onbellek: u64,
    disk_bos: Option<u64>,
    ssd: Option<bool>,
    intel_monitor: bool,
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
    bilgi: Option<SistemBilgi>,
    gecmis: Vec<gecmis::Kayit>,
    tus: tus::Duzen,
    /// oyunu Rampa başlattı ve çıkışını bekliyor
    oyun_bizde: bool,
    oyun_onayar: String,
    ornek: takilma::Ornekler,
    son_agir_ornek: Option<Instant>,
    son_vram_ornek: Option<Instant>,
    son_cikis: String,
    rampa_surum: Option<indir::Surum>,
    rampa_exe: Option<PathBuf>,
    larp_surumler: Option<Vec<indir::Surum>>,
    indir_iptal: Arc<AtomicBool>,
    indiriyor: bool,
    /// Oyna öncesi kapatılacak programlar (exe)
    on_kapat: Vec<String>,
    /// onay penceresinin işi
    onay: Option<String>,
    /// MFG Unlocker'ın GitHub'daki son sürümü
    mfg_son: Option<indir::Surum>,
    /// HelixSR'ın GitHub'daki son sürümü
    helix_son: Option<indir::Surum>,
    /// Topluluk modları (Modlar Merkezi): son sürüm, indirme ilerlemesi, mesaj, filtre
    mod_son: std::collections::HashMap<String, indir::Surum>,
    mod_suruyor: std::collections::HashMap<String, f32>,
    mod_mesaj: std::collections::HashMap<String, (String, bool)>,
    mod_filtre: i32,
    mod_sorgulandi: bool,
    /// bu açılışta "YENİ" rozetli olanlar (yenilik::kur)
    yeni: std::collections::BTreeSet<String>,
    /// +18 yamalarının packs.rpf'teki hâli (yetiskin_tazele doldurur)
    yetiskin_hal: std::collections::HashMap<&'static str, Option<yetiskin::Hal>>,
    /// bu oyunda sıradaki en yüksek shader sayısı (ilk açılışta toplam yerine)
    derleme_tepe: u32,
    /// bu oyun oturumunda "Shader hazırlığı bitti" balonu gönderildi mi (oturum başına en fazla 1 kez)
    derleme_bildirildi: bool,
    /// paket seçme penceresindeki adaylar
    adaylar: Vec<bul::Aday>,
    /// Kayıtlar penceresindeki satırların kayıt klasörleri
    kayit_yollar: Vec<PathBuf>,
    /// Kayıtlar → Hazır kayıtlar listesi (pencere açıkken bir kez okunur)
    hazir_liste: Vec<hazir_kayit::HazirKayit>,
    /// Paket değiştir → Eski larp sürümü: bütün sürümler ve penceredeki satırlar (etiket, dosya, tarih)
    eski_tum: Option<Vec<indir::Surum>>,
    eski_satirlar: Vec<(String, indir::Varlik, String)>,
    /// Eski kurulumlar temizlik penceresindeki adaylar
    eski_kurulumlar: Vec<bakim::EskiKurulum>,
    /// otomatik güncelleme: bulunan sürüm, oyun kapanınca/boşta kurulacak
    oto_rampa: bool,
    oto_larp: bool,
    /// Oyun açıkken Kur'a basılan modlar: oyun kapanınca sırayla kurulur
    mod_bekleyen: Vec<String>,
    /// bozuk dilih onarımı bu oturumda bir kez kendiliğinden denendi (başarısızsa her denetimde yeniden açılmasın)
    dilih_onarim_denendi: bool,
    tus_bekliyor: bool,
    son_denetim: Instant,
    /// larp-dilih: Oyna'dan önce süren shader ön derlemesi (bitince ya da iptal edilince oyun açılır)
    on_derleme: Option<dilih::OnDerleme>,
    /// Paylaşım profili: çözülen kod, diff satırları ve eksik mod kuyruğu.
    paylasim_profil: Option<paylasim::Profil>,
    paylasim_fark: Vec<paylasim::Fark>,
    paylasim_kuyruk: Vec<String>,
    paylasim_kuruluyor: bool,
}

thread_local! {
    static DURUM: RefCell<Option<Rc<RefCell<Durum>>>> = const { RefCell::new(None) };
}

thread_local! {
    /// Paylaşım profili penceresi (dışa/içe aktarma, diff).
    static PAYLASIM: RefCell<Option<PaylasimPencere>> = const { RefCell::new(None) };
    /// larp-dilih ön derlemesinin ayrı penceresi (dilih başlatıcısının "Preparing shaders" penceresi gibi)
    static HAZIRLIK: RefCell<Option<HazirlikPencere>> = const { RefCell::new(None) };
    /// hazırlığın başlangıcı: pencerede geçen süre (ilerleme durgun görünse de çalıştığı anlaşılsın)
    static HAZIRLIK_BAS: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
    /// VODKA kalan süre tahmini için ilk ilerlemenin anı ve sayısı
    static HAZIRLIK_ILK: std::cell::Cell<Option<(Instant, u64)>> = const { std::cell::Cell::new(None) };
}

/// Hazırlık penceresini kurar (henüz göstermez): Rampa'nın görünümü ve dili, ortasına konum.
fn hazirlik_penceresi_kur(ui: &AppWindow) {
    let Ok(w) = HazirlikPencere::new() else { return };
    w.global::<T>().set_sade(ui.global::<T>().get_sade());
    w.set_ingilizce(ui.get_ingilizce());
    w.on_iptal(|| {
        let kol = durum().borrow().on_derleme.clone();
        if let Some(k) = kol {
            k.iptal_et();
        }
        HAZIRLIK.with(|h| {
            if let Some(w) = h.borrow().as_ref() {
                w.set_durduruluyor(true);
            }
        });
    });
    let zw = w.as_weak();
    w.on_surukle(move || {
        if let Some(w) = zw.upgrade() {
            use slint::winit_030::WinitWindowAccessor;
            w.window().with_winit_window(|ww| {
                let _ = ww.drag_window();
            });
        }
    });
    // Rampa penceresinin ortasına
    let ana_konum = ui.window().position();
    let ana_boyut = ui.window().size();
    let olcek = ui.window().scale_factor();
    let (gw, gy) = ((560.0 * olcek) as i32, (300.0 * olcek) as i32);
    w.window().set_position(slint::PhysicalPosition::new(
        ana_konum.x + (ana_boyut.width as i32 - gw) / 2,
        ana_konum.y + (ana_boyut.height as i32 - gy) / 2,
    ));
    HAZIRLIK.with(|h| *h.borrow_mut() = Some(w));
    HAZIRLIK_BAS.with(|b| b.set(Some(Instant::now())));
    HAZIRLIK_ILK.with(|c| c.set(None));
}

fn hazirlik_goster() {
    HAZIRLIK.with(|h| {
        if let Some(w) = h.borrow().as_ref() {
            if !w.window().is_visible() {
                let _ = w.show();
            }
        }
    });
}

fn hazirlik_kapat() {
    let w = HAZIRLIK.with(|h| h.borrow_mut().take());
    if let Some(w) = w {
        let _ = w.hide();
    }
}

// ---------------------------------------------------------------- paylaşım profili

fn paylasim_weak() -> Option<slint::Weak<PaylasimPencere>> {
    PAYLASIM.with(|p| p.borrow().as_ref().map(|w| w.as_weak()))
}

fn paylasim_penceresi_kur(ui: &AppWindow) {
    let Ok(w) = PaylasimPencere::new() else { return };
    w.global::<T>().set_sade(ui.global::<T>().get_sade());
    w.set_ingilizce(ui.get_ingilizce());
    // pencereyi ana pencerenin ortasına koy
    let ana_konum = ui.window().position();
    let ana_boyut = ui.window().size();
    let olcek = ui.window().scale_factor();
    let (gw, gy) = ((820.0 * olcek) as i32, (780.0 * olcek) as i32);
    w.window().set_position(slint::PhysicalPosition::new(
        ana_konum.x + (ana_boyut.width as i32 - gw) / 2,
        ana_konum.y + (ana_boyut.height as i32 - gy) / 2,
    ));

    let zw = w.as_weak();
    w.on_kapat(move || {
        if let Some(w) = zw.upgrade() {
            let _ = w.hide();
        }
    });

    let zw = w.as_weak();
    w.on_surukle(move || {
        if let Some(w) = zw.upgrade() {
            use slint::winit_030::WinitWindowAccessor;
            w.window().with_winit_window(|ww| {
                let _ = ww.drag_window();
            });
        }
    });

    let zw = w.as_weak();
    w.on_mod_sec(move |i| {
        if let Some(w) = zw.upgrade() {
            w.set_mod(i);
            w.set_hata("".into());
            w.set_mesaj("".into());
            w.set_qr_var(false);
        }
    });

    let ui_z = ui.as_weak();
    let zw = w.as_weak();
    w.on_kod_olustur(move || {
        let (Some(_ui), Some(w)) = (ui_z.upgrade(), zw.upgrade()) else { return };
        let d = durum();
        let dd = d.borrow();
        let Some(p) = dd.paket.as_ref() else {
            w.set_hata(t!("Önce Oyna sayfasından bir port seç.", "Choose a port on the Play page first.").into());
            return;
        };
        let kapsam = paylasim::Kapsam {
            grafik: w.get_kapsam_grafik(),
            oyun: w.get_kapsam_oyun(),
            tus: w.get_kapsam_tus(),
            modlar: w.get_kapsam_mod(),
        };
        match paylasim::topla(p, &dd.ayar, w.get_ad().as_str(), kapsam).and_then(|pr| paylasim::kod_yaz(&pr).map(|k| (pr, k))) {
            Ok((pr, kod)) => {
                w.set_kod(kod.into());
                w.set_ozet(paylasim::ozet(&pr).into());
                w.set_hata("".into());
                w.set_mesaj(t!("Kod hazır. Panoya kopyalayabilir ya da QR gösterebilirsin.", "Code ready. Copy it or show the QR.").into());
                w.set_qr_var(false);
            }
            Err(e) => {
                w.set_hata(e.into());
                w.set_mesaj("".into());
            }
        }
    });

    let zw = w.as_weak();
    w.on_kopyala(move || {
        let Some(w) = zw.upgrade() else { return };
        match bakim::panoya_kopyala(w.get_kod().as_str()) {
            Ok(()) => w.set_mesaj(t!("Kod panoya kopyalandı.", "Code copied to the clipboard.").into()),
            Err(e) => w.set_hata(e.into()),
        }
    });

    let zw = w.as_weak();
    w.on_qr_goster(move || {
        let Some(w) = zw.upgrade() else { return };
        match qr_olustur(w.get_kod().as_str()) {
            Some(img) => {
                w.set_qr_resim(img);
                w.set_qr_var(true);
                w.set_mesaj(t!("QR hazır. Telefonla okutabilirsin.", "QR ready. Scan it with your phone.").into());
            }
            None => {
                w.set_qr_var(false);
                w.set_hata(t!("Kod QR için çok uzun; panoya kopyala ya da dosya olarak paylaş.", "The code is too long for a QR; copy it or share it as a file.").into());
            }
        }
    });

    let zw = w.as_weak();
    w.on_panodan(move || {
        let Some(w) = zw.upgrade() else { return };
        match bakim::panodan_oku() {
            Ok(m) => {
                w.set_kod(m.into());
                w.set_mesaj(t!("Panodan alındı; İncele'ye bas.", "Pasted; press Inspect.").into());
                w.set_hata("".into());
            }
            Err(e) => w.set_hata(e.into()),
        }
    });

    let zw = w.as_weak();
    w.on_incele(move || {
        let Some(w) = zw.upgrade() else { return };
        let profil = match paylasim::kod_oku(w.get_kod().as_str()) {
            Ok(p) => p,
            Err(e) => {
                w.set_hata(e.into());
                w.set_mesaj("".into());
                w.set_satirlar(model(Vec::<PaylasimSatir>::new()));
                return;
            }
        };
        let d = durum();
        let (fark, mevcut_port) = {
            let dd = d.borrow();
            let Some(p) = dd.paket.as_ref() else {
                w.set_hata(t!("Önce Oyna sayfasından bir port seç.", "Choose a port on the Play page first.").into());
                return;
            };
            (paylasim::diff(&profil, p, &dd.ayar), paylasim::port_turu(p, &dd.ayar).to_string())
        };
        {
            let mut dd = d.borrow_mut();
            dd.paylasim_profil = Some(profil.clone());
            dd.paylasim_fark = fark.clone();
        }
        paylasim_satirlar_yaz(&w, &fark);
        w.set_ozet(paylasim::ozet(&profil).into());
        w.set_hata("".into());
        let port = if profil.meta.port.is_empty() { "?" } else { profil.meta.port.as_str() };
        let port_uyari = if !profil.meta.port.is_empty() && profil.meta.port != mevcut_port {
            t!(
                "Dikkat: bu profil {} için, şu an {}. Grafik/tuşlar uygulanır; modlar uyumluluğa göre filtrelenir. ",
                "Warning: this profile is for {}, you are on {}. Graphics/keys apply; mods are filtered by compatibility. ",
                port,
                mevcut_port
            )
        } else {
            String::new()
        };
        if fark.is_empty() {
            w.set_mesaj(t!("Her şey zaten aynı; uygulanacak fark yok.", "Everything is already the same; nothing to apply.").into());
        } else {
            w.set_mesaj(format!(
                "{}{}",
                port_uyari,
                t!("Profil: {} · port: {}. Satırları gözden geçir; istemediğini kapat.", "Profile: {} · port: {}. Review the rows and uncheck what you don't want.", profil.meta.ad, port)
            ).into());
        }
    });

    let zw = w.as_weak();
    w.on_satir_sec(move |i| {
        let Some(w) = zw.upgrade() else { return };
        let fark = {
            let d = durum();
            let mut dd = d.borrow_mut();
            if let Some(f) = dd.paylasim_fark.get_mut(i as usize) {
                if f.secilebilir {
                    f.secili = !f.secili;
                }
            }
            dd.paylasim_fark.clone()
        };
        paylasim_satirlar_yaz(&w, &fark);
    });

    let ui_z = ui.as_weak();
    let zw = w.as_weak();
    w.on_uygula(move || {
        let (Some(ui), Some(w)) = (ui_z.upgrade(), zw.upgrade()) else { return };
        if larp_acik() {
            w.set_hata(t!("Önce oyunu kapat.", "Close the game first.").into());
            return;
        }
        let d = durum();
        let (profil, fark, dir) = {
            let dd = d.borrow();
            let Some(pr) = dd.paylasim_profil.clone() else {
                w.set_hata(t!("Önce bir kod incele.", "Inspect a code first.").into());
                return;
            };
            let Some(dir) = dd.paket.as_ref().map(|p| p.dir.clone()) else {
                w.set_hata(t!("Önce bir port seç.", "Choose a port first.").into());
                return;
            };
            (pr, dd.paylasim_fark.clone(), dir)
        };
        let Some(p) = Paket::ac(&dir) else {
            w.set_hata(t!("Port klasörü okunamadı.", "Could not read the port folder.").into());
            return;
        };
        let mut dd = d.borrow_mut();
        let mut ayar = dd.ayar.clone();
        let sonuc = paylasim::uygula(&profil, &fark, &p, &mut ayar);
        match sonuc {
            Ok(u) => {
                dd.ayar = ayar;
                dd.ayar.yaz();
                dd.tus = tus::oku(&p.dir);
                let yeni = paylasim::diff(&profil, &p, &dd.ayar);
                dd.paylasim_fark = yeni.clone();
                paket_yaz(&ui, &dd);
                grafik_yaz(&ui, &dd);
                modlar_yaz(&ui, &dd);
                drop(dd);
                paylasim_satirlar_yaz(&w, &yeni);
                w.set_mesaj(t!(
                    "Uygulandı: {} grafik, {} oyun tercihi, {} tuş, {} mod.",
                    "Applied: {} graphics, {} gameplay, {} keys, {} mods.",
                    u.grafik, u.oyun, u.tus, u.mods
                ).into());
                w.set_hata("".into());
            }
            Err(e) => w.set_hata(e.into()),
        }
    });

    let ui_z = ui.as_weak();
    let zw = w.as_weak();
    w.on_eksik_kur(move || {
        let (Some(ui), Some(w)) = (ui_z.upgrade(), zw.upgrade()) else { return };
        let ids = {
            let d = durum();
            let dd = d.borrow();
            paylasim::eksikler(&dd.paylasim_fark)
        };
        if ids.is_empty() {
            w.set_mesaj(t!("Seçili eksik mod yok. Mod satırlarını işaretle.", "No selected missing mods. Check the mod rows.").into());
            return;
        }
        {
            let d = durum();
            let mut dd = d.borrow_mut();
            dd.paylasim_kuyruk = ids;
            dd.paylasim_kuruluyor = true;
        }
        w.set_kuruluyor(true);
        w.set_kur_metin(t!("Eksik modlar hazırlanıyor…", "Preparing missing mods…").into());
        paylasim_kuyruk_baslat(&ui);
    });

    PAYLASIM.with(|p| *p.borrow_mut() = Some(w));
}

fn paylasim_satirlar_yaz(w: &PaylasimPencere, fark: &[paylasim::Fark]) {
    let v: Vec<PaylasimSatir> = fark
        .iter()
        .map(|f| PaylasimSatir {
            tur: f.tur,
            baslik: f.baslik,
            ad: f.ad.clone().into(),
            mevcut: f.mevcut.clone().into(),
            profil: f.profil.clone().into(),
            durum: f.durum.clone().into(),
            secili: f.secili,
            secilebilir: f.secilebilir,
        })
        .collect();
    w.set_satirlar(model(v));
}

fn paylasim_ac(ui: &AppWindow, mod_: i32) {
    if !PAYLASIM.with(|p| p.borrow().is_some()) {
        paylasim_penceresi_kur(ui);
    }
    let Some(w) = paylasim_weak().and_then(|w| w.upgrade()) else { return };
    w.global::<T>().set_sade(ui.global::<T>().get_sade());
    w.set_ingilizce(ui.get_ingilizce());
    w.set_mod(mod_);
    w.set_ad("".into());
    w.set_kod("".into());
    w.set_ozet("".into());
    w.set_hata("".into());
    w.set_mesaj("".into());
    w.set_satirlar(model(Vec::<PaylasimSatir>::new()));
    w.set_kuruluyor(false);
    w.set_kur_metin("".into());
    w.set_qr_var(false);
    w.set_kapsam_grafik(true);
    w.set_kapsam_oyun(true);
    w.set_kapsam_tus(true);
    w.set_kapsam_mod(true);
    let _ = w.show();
}

fn paylasim_diff_yenile(ui: &AppWindow) {
    let Some(w) = paylasim_weak().and_then(|w| w.upgrade()) else { return };
    let d = durum();
    let dd = d.borrow();
    let Some(profil) = dd.paylasim_profil.clone() else { return };
    let Some(p) = dd.paket.as_ref() else { return };
    let fark = paylasim::diff(&profil, p, &dd.ayar);
    drop(dd);
    {
        let mut dd = d.borrow_mut();
        dd.paylasim_fark = fark.clone();
    }
    paylasim_satirlar_yaz(&w, &fark);
    w.set_ozet(paylasim::ozet(&profil).into());
    let _ = ui;
}

fn paylasim_kuyruk_baslat(ui: &AppWindow) {
    let id = {
        let d = durum();
        let mut dd = d.borrow_mut();
        if dd.paylasim_kuyruk.is_empty() {
            dd.paylasim_kuruluyor = false;
            return;
        }
        dd.paylasim_kuyruk.remove(0)
    };
    if let Some(w) = paylasim_weak().and_then(|w| w.upgrade()) {
        let ad = modlar::bul(&id).map(|t| t.ad.to_string()).unwrap_or_else(|| id.clone());
        w.set_kuruluyor(true);
        w.set_kur_metin(t!("{} kuruluyor…", "Installing {}…", ad).into());
    }
    topluluk_mod_kur(ui, id.clone());
    let z = ui.as_weak();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(700));
        ana(&z, move |ui| paylasim_kuyruk_kontrol(&ui, id));
    });
}

fn paylasim_kuyruk_kontrol(ui: &AppWindow, id: String) {
    let kosuyor = {
        let d = durum();
        let dd = d.borrow();
        dd.mod_suruyor.contains_key(&id)
    };
    if kosuyor {
        let z = ui.as_weak();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(450));
            ana(&z, move |ui| paylasim_kuyruk_kontrol(&ui, id));
        });
        return;
    }
    let bitti = {
        let d = durum();
        let mut dd = d.borrow_mut();
        if dd.paylasim_kuyruk.is_empty() {
            dd.paylasim_kuruluyor = false;
            true
        } else {
            false
        }
    };
    if bitti {
        if let Some(w) = paylasim_weak().and_then(|w| w.upgrade()) {
            w.set_kuruluyor(false);
            w.set_kur_metin("".into());
            w.set_mesaj(t!("Eksik modlar tamamlandı.", "Missing mods finished.").into());
        }
        paylasim_diff_yenile(ui);
    } else {
        paylasim_kuyruk_baslat(ui);
    }
}

/// Aynı `RAMPA2:` kodundan QR görüntüsü. Kod çok uzunsa `None`.
fn qr_olustur(kod: &str) -> Option<slint::Image> {
    let qr = qrcodegen::QrCode::encode_text(kod, qrcodegen::QrCodeEcc::Low).ok()?;
    let n = qr.size() as usize;
    let scale = 5usize;
    let border = 4usize;
    let w = (n + border * 2) * scale;
    let mut buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(w as u32, w as u32);
    {
        let data = buf.make_mut_slice();
        for y in 0..w {
            for x in 0..w {
                let black = if x >= border * scale && y >= border * scale && x < (border + n) * scale && y < (border + n) * scale {
                    qr.get_module(((x / scale) - border) as i32, ((y / scale) - border) as i32)
                } else {
                    false
                };
                let c = if black { 0 } else { 255 };
                data[y * w + x] = slint::Rgba8Pixel { r: c, g: c, b: c, a: 255 };
            }
        }
    }
    Some(slint::Image::from_rgba8(buf))
}

/// Olay döngüsündeki (ana iş parçacığı) durum. İş parçacıklarından gelen sonuçlar
/// `slint::invoke_from_event_loop` ile buraya döner.
fn durum() -> Rc<RefCell<Durum>> {
    DURUM.with(|d| d.borrow().clone().expect("durum kurulmadı"))
}

/// İş parçacığından olay döngüsüne: arayüz hâlâ açıksa `f(ui)`.
fn ana(z: &slint::Weak<AppWindow>, f: impl FnOnce(AppWindow) + Send + 'static) {
    let z = z.clone();
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(ui) = z.upgrade() {
            f(ui);
        }
    });
}

fn kart_turu(d: &Durum) -> grafik::Kart {
    let k = d.bilgi.as_ref().map(|b| grafik::kart_turu(&b.kart)).unwrap_or(grafik::Kart::Rtx);
    // MFG Unlocker kuruluysa RTX 20/30'da da DLSS kare üretimi seçilebilir: "uyumsuz" deyip FSR'a çevirme
    if k == grafik::Kart::Rtx && (mfg_kurulu(d) || helix_kurulu(d)) { grafik::Kart::RtxYeni } else { k }
}

/// DLSS kare üretimi (2x-6x) bu sistemde destekleniyor mu: RTX 40/50, MFG Unlocker veya HelixSR FG (AMD dahil).
fn dlss_fg_destekli(d: &Durum) -> bool {
    kart_turu(d) == grafik::Kart::RtxYeni || helix_kurulu(d)
}

/// HelixSR FG kuruluysa RTX 20/30 veya AMD/GTX'te DLSS kare üretimi (2x-6x) HelixSR-FG'ye gider
fn helix_kurulu(d: &Durum) -> bool {
    d.ayar.port == Port::Larp && d.paket.as_ref().map_or(false, |p| helix::durum(&p.bin()).kurulu)
}

fn mfg_kurulu(d: &Durum) -> bool {
    d.ayar.port == Port::Larp
        && d.paket.as_ref().map_or(false, |p| {
            let bin = p.bin();
            mfg::etkin(&bin) && mfg::streamline_var(&bin)
        })
}

/// MFG Unlocker için kart: 0 RTX 20/30/40, 1 RTX 50 (gerek yok), 2 NVIDIA RTX değil.
fn mfg_uygun(kart: &str) -> i32 {
    let k = kart.to_ascii_uppercase();
    if !k.contains("RTX") || k.contains("QUADRO") && !k.contains("RTX") {
        return 2;
    }
    let sayi: String = k.split("RTX").nth(1).unwrap_or("").trim().chars().take_while(|c| c.is_ascii_digit()).collect();
    match sayi.parse::<u32>() {
        Ok(n) if (5000..6000).contains(&n) || (50..60).contains(&(n / 100)) => 1,
        _ => 0,
    }
}

fn mfg_yaz(ui: &AppWindow, d: &Durum) {
    let kart = d.bilgi.as_ref().map(|b| b.kart.clone()).unwrap_or_default();
    ui.set_mfg_kart(kart.replace("NVIDIA GeForce ", "").replace(" Laptop GPU", " Laptop").into());
    ui.set_mfg_uygun(if kart.is_empty() { 0 } else { mfg_uygun(&kart) });
    ui.set_mfg_son(d.mfg_son.as_ref().map(|s| s.tag_name.clone()).unwrap_or_default().into());
    ui.set_paket_gimzzy(d.paket.as_ref().map_or(false, |p| p.gimzzy()));
    let Some(p) = d.paket.as_ref().filter(|_| d.ayar.port == Port::Larp) else {
        ui.set_mfg_durum(0);
        ui.set_mfg_3x_hazir(false);
        return;
    };
    let bin = p.bin();
    let m = mfg::durum(&bin);
    // tam kurulum: mod + NVIDIA Streamline; biri eksikse "Kur" yeniden tamamlar
    // 1 Rampa kurdu (mod + Streamline), 3 paketle geldi; biri eksikse 0: "Kur" tamamlar
    let sl = mfg::streamline_var(&bin);
    // RTX 40/50: larp'ın yerleşik açıcısı; Rampa'nın eski DLL'i de "açık" sayılır (oyun açılırken yerleşiğe geçer)
    let yerlesik = baslat::YENI_KART.load(Ordering::Relaxed) && !p.gimzzy();
    ui.set_mfg_yerlesik(yerlesik);
    let acik = if yerlesik { mfg::yerlesik(&bin) || (m.kurulu && !m.yabanci) } else { m.kurulu && sl };
    ui.set_mfg_durum(if m.kurulu && m.yabanci { 3 } else if acik { 1 } else { 0 });
    ui.set_mfg_surum(m.surum.into());
    let f = p.ayar_dosyasi();
    let hazir = matches!(grafik::deger(&f, "frame_generation").as_str(), "3x" | "4x" | "5x" | "6x")
        && matches!(grafik::deger(&f, "frame_generator").as_str(), "dlss" | "skodar")
        && matches!(grafik::deger(&f, "upscaler").as_str(), "dlss" | "dlss-rr");
    ui.set_mfg_3x_hazir((m.kurulu || acik) && hazir);
}

/// HelixSR FG için kart: 0 uygun (RTX 20/30, AMD, Intel, GTX), 1 RTX 40/50 (larp'ın kendi DLSS kare üretimi var).
fn helix_uygun(kart: &str) -> i32 {
    if grafik::kart_turu(kart) == grafik::Kart::RtxYeni {
        1
    } else {
        0
    }
}

fn helix_yaz(ui: &AppWindow, d: &Durum) {
    let kart = d.bilgi.as_ref().map(|b| b.kart.clone()).unwrap_or_default();
    ui.set_helix_uygun(if kart.is_empty() { 0 } else { helix_uygun(&kart) });
    ui.set_helix_son(d.helix_son.as_ref().map(|s| s.tag_name.clone()).unwrap_or_default().into());
    let Some(p) = d.paket.as_ref().filter(|_| d.ayar.port == Port::Larp) else {
        ui.set_helix_durum(0);
        ui.set_helix_hazir(false);
        return;
    };
    let bin = p.bin();
    let h = helix::durum(&bin);
    // 0 kurulu değil, 1 kurulu, 2 başka bir dxgi.dll var, 3 MFG Unlocker kurulu (ikisi birden olmaz)
    ui.set_helix_durum(if h.kurulu { 1 } else if h.yabanci_dxgi { 2 } else if mfg::durum(&bin).kurulu && !mfg::dilih_kopyasi(&bin) { 3 } else { 0 });
    ui.set_helix_surum(h.surum.into());
    let f = p.ayar_dosyasi();
    let hazir = matches!(grafik::deger(&f, "frame_generation").as_str(), "2x" | "3x" | "4x" | "5x" | "6x")
        && grafik::deger(&f, "frame_generator") == "dlss";
    ui.set_helix_hazir(h.kurulu && hazir);
}

fn mod_renk(hex: &str) -> slint::Color {
    let s = hex.trim_start_matches('#');
    if s.len() == 6 {
        let r = u8::from_str_radix(&s[0..2], 16).unwrap_or(255);
        let g = u8::from_str_radix(&s[2..4], 16).unwrap_or(120);
        let b = u8::from_str_radix(&s[4..6], 16).unwrap_or(180);
        return slint::Color::from_rgb_u8(r, g, b);
    }
    slint::Color::from_rgb_u8(255, 120, 180)
}

fn mod_simge(id: &str) -> &'static str {
    match id {
        // Kerosene: alev
        "kerosene" => "M12 3 C14 7 18 9 18 14 C18 17.5 15.3 20 12 20 C8.7 20 6 17.5 6 14 C6 11 8 8.5 9.5 7 C9.5 9.5 11 10.5 12 10.5 C11.5 8 12.5 5.5 12 3 Z",
        // Protagonist Swap: iki yönlü değişim / karakter
        "protagonist_swap" => "M7 7 L17 7 M14 4 L17 7 L14 10 M17 17 L7 17 M10 14 L7 17 L10 20",
        // Menyoo DX12: 3B küp
        "menyoo" => "M12 3 L20 7.5 L20 16.5 L12 21 L4 16.5 L4 7.5 Z M12 12 L20 7.5 M12 12 L4 7.5 M12 12 L12 21",
        // VISE: kod / script eklentisi
        "vise" => "M8 7 L3 12 L8 17 M16 7 L21 12 L16 17 M14 4 L10 20",
        // OptiScaler & DLSS 5 Neural Rendering: ölçekleme / katmanlı yükseltme okları
        "optiscaler" | "dlss5" => "M4 17 L10 11 L14 15 L20 7 M15 7 L20 7 L20 12",
        // DelusionFix: performans şimşeği
        "delusionfix" => "M13 2 L4 14 L11 14 L10 22 L20 10 L13 10 Z",
        // World Smith Trainer: dünya / küre
        "worldsmith" => "M12 3 A9 9 0 1 0 12.01 3 M3 12 L21 12 M12 3 C8.5 7 8.5 17 12 21 M12 3 C15.5 7 15.5 17 12 21",
        // TrueKeys: klavye
        "truekeys" => "M3 7 L21 7 L21 17 L3 17 Z M7 11 L7.01 11 M11 11 L11.01 11 M15 11 L15.01 11 M18 11 L18.01 11 M8 14 L16 14",
        // XeSS MFG Unlocker & eziogg paketi: çoklu kare katmanları
        "xemfg" | "eziogg_xemfg" => "M4 8 L14 8 L14 18 L4 18 Z M8 5 L18 5 L18 15 M12 2 L22 2 L22 12",
        // x3GPS: rota iğnesi
        "x3gps" => "M12 21 C12 21 5 14 5 9 A7 7 0 0 1 19 9 C19 14 12 21 12 21 Z M12 6.5 A2.5 2.5 0 1 0 12.01 6.5",
        // Custom Radio: radyo dalgası
        "custom_radio" => "M4 10 L20 10 L20 20 L4 20 Z M8 10 L17 4 M8 15 L8.01 15 M13 14 L17 14 M13 17 L17 17",
        // Open All Interiors: kapı
        "open_interiors" => "M5 21 L5 3 L15 3 L15 21 M3 21 L21 21 M15 6 L19 8 L19 21 M12 12 L12.01 12",
        // Modmee: karakter silueti
        "modmee" => "M12 3 A3.5 3.5 0 1 0 12.01 3 M5 21 C5 15 8 13 12 13 C16 13 19 15 19 21",
        // Spotify Radio: nota
        "spotify_radio" => "M9 18 L9 5 L20 3 L20 16 M9 18 A3 3 0 1 1 8.99 18 M20 16 A3 3 0 1 1 19.99 16",
        // ViceMon: nabız çizgisi
        "vicemon" => "M3 12 L7 12 L10 5 L14 19 L17 12 L21 12",
        // ViceCam: kamera
        "vicecam" => "M3 7 L16 7 L16 17 L3 17 Z M16 10 L21 7 L21 17 L16 14",
        // Flying Cars: kanatlı araba
        "flyingcars" => "M5 15 L7 10 L17 10 L19 15 Z M5 15 L19 15 L19 18 L5 18 Z M2 9 L7 11 M22 9 L17 11",
        // QuicksilverVI: şimşek
        "quicksilver" => "M13 2 L4 14 L11 14 L10 22 L19 10 L12 10 Z",
        // Başarımlar: kupa
        "achievements" => "M7 4 L17 4 L17 10 A5 5 0 0 1 7 10 Z M7 6 L3 6 A4 4 0 0 0 7 11 M17 6 L21 6 A4 4 0 0 1 17 11 M12 15 L12 19 M8 21 L16 21",
        // LarpFPV: drone
        "larpfpv" => "M9 9 L15 9 L15 15 L9 15 Z M9 9 L5 5 M15 9 L19 5 M9 15 L5 19 M15 15 L19 19 M3 5 L7 5 M17 5 L21 5 M3 19 L7 19 M17 19 L21 19",
        // vise-skate: kaykay (tahta + iki teker)
        "vise_skate" => "M3 10 C3 8.5 4 8 5 8 L19 8 C20 8 21 8.5 21 10 C21 11.5 20 12 19 12 L5 12 C4 12 3 11.5 3 10 Z M8 12 L8 14 M16 12 L16 14 M8 16 A1.6 1.6 0 1 0 8.01 16 M16 16 A1.6 1.6 0 1 0 16.01 16",
        // VI-Stance: alçak araba + tekerlek eğimi
        "vi_stance" => "M2 15 L4 11 L9 10 L12 7 L17 7 L20 10 L22 11 L22 15 Z M6 15 L5 19 M8 15 L9 19 M16 15 L15 19 M18 15 L19 19",
        // Dispatch Life: iş aracı (taksi)
        "dispatch_life" => "M4 15 L6 10 L9 8 L15 8 L18 10 L20 15 Z M5 15 L5 18 M19 15 L19 18 M7 16 A1.5 1.5 0 1 0 7.01 16 M17 16 A1.5 1.5 0 1 0 17.01 16 M9 6 L15 6 L15 8 L9 8 Z",
        _ => "M12 3 L21 12 L12 21 L3 12 Z",
    }
}

/// Modlar sayfasındaki hedef: paket klasörü + mods klasörü ("larp-dilih-v1.2.4.3\mods"); tam yol rozete sığmıyordu.
fn hedef_kisa(mods: &std::path::Path) -> String {
    let ad = |p: &std::path::Path| p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    match mods.parent() {
        Some(u) if !ad(u).is_empty() => format!(r"{}\{}", ad(u), ad(mods)),
        _ => ad(mods),
    }
}

fn modlar_yaz(ui: &AppWindow, d: &Durum) {
    let hedef = modlar::hedef_bul(d.paket.as_ref(), &d.ayar);
    ui.set_mod_hedef_hazir(hedef.is_some());
    ui.set_mod_hedef_etiket(
        hedef
            .as_ref()
            .map(|h| hedef_kisa(&h.mods_dir))
            .unwrap_or_default()
            .into(),
    );

    // paylaşılan dxgi.dll yuvasında eski hatanın bıraktığı karışıklığı (kapalı kartın dosyası yerinde) düzelt; oyun açıkken dokunma
    if let Some(h) = hedef.as_ref() {
        if !larp_acik() {
            let _ = modlar::paylasim_onar(h);
        }
    }
    let ing = dil::en();
    let mut liste: Vec<ToplulukMod> = Vec::new();
    let mut kurulu_toplam = 0i32;
    let mut gunc_toplam = 0i32;
    let mut oneri: Option<ToplulukMod> = None;

    for t in modlar::KATALOG {
        let md = hedef
            .as_ref()
            .map(|h| modlar::durum(t, h))
            .unwrap_or_default();
        if md.kurulu {
            kurulu_toplam += 1;
        }
        let son = d
            .mod_son
            .get(t.id)
            .map(|s| s.tag_name.clone())
            .unwrap_or_default();
        let guncelleme = md.kurulu && !md.paketin && !son.is_empty() && indir::yeni_mi(&son, &md.surum);
        if guncelleme && !d.mod_suruyor.contains_key(t.id) {
            gunc_toplam += 1;
        }
        let suruyor = d.mod_suruyor.contains_key(t.id);
        let ilerleme = d.mod_suruyor.get(t.id).copied().unwrap_or(0.0);
        let (mesaj, mesaj_hata) = d
            .mod_mesaj
            .get(t.id)
            .cloned()
            .unwrap_or_else(|| (String::new(), false));

        let gorun = match d.mod_filtre {
            0 => true,
            1 => t.kategori != 3,
            2 => t.kategori == 3,
            3 => md.kurulu,
            4 => false,
            _ => true,
        };
        let tus = if t.id == "kerosene" {
            match hedef.as_ref().map(|h| h.port_ad.as_str()) {
                Some("Darner") => "F6",
                Some("VIctory") => "F7",
                _ => t.tus,
            }
        } else {
            t.tus
        };

        let tm = ToplulukMod {
            id: t.id.into(),
            kapak_no: match t.id {
                "kerosene" => 0,
                "protagonist_swap" => 1,
                "menyoo" => 2,
                "vise" => 3,
                "optiscaler" | "dlss5" => 4,
                "delusionfix" => 5,
                "worldsmith" => 8,
                "truekeys" => 9,
                "xemfg" | "eziogg_xemfg" => 10,
                "x3gps" => 11,
                "custom_radio" => 12,
                "open_interiors" => 13,
                "modmee" => 14,
                "spotify_radio" => 15,
                "vicemon" => 16,
                "vicecam" => 17,
                "flyingcars" => 18,
                "quicksilver" => 19,
                "achievements" => 20,
                "larpfpv" => 21,
                "vise_skate" => 22,
                "vi_stance" => 23,
                "dispatch_life" => 24,
                _ => 0,
            },
            ad: t.ad.into(),
            yazar: t.yazar.into(),
            lisans: t.lisans.into(),
            tus: tus.into(),
            kategori: t.kategori,
            renk: mod_renk(t.renk_hex),
            simge: mod_simge(t.id).into(),
            aciklama: if ing { t.aciklama_en } else { t.aciklama_tr }.into(),
            uyari: if md.paketin {
                t!("Bu paket bunu kendisi getiriyor: Rampa güncellemez, kaldırmaz, kapatmaz. Paket güncellenince o da güncellenir.",
                   "This package ships it itself: Rampa does not update, remove or disable it. It updates with the package.")
            } else if ing { t.uyari_en.into() } else { t.uyari_tr.into() }.into(),
            paketin: md.paketin,
            kurulu: md.kurulu,
            pasif: md.pasif,
            ayar_var: md.ayar_dosyasi.is_some(),
            surum: md.surum.into(),
            son: son.into(),
            guncelleme,
            suruyor,
            ilerleme,
            mesaj: mesaj.into(),
            mesaj_hata,
            cakisma: md.cakisma.into(),
            yeni: d.yeni.contains(&format!("mod.{}", t.id)),
            ..Default::default()
        };
        // Oyna sayfasındaki "Önerilen mod": önce yeni gelen, sonra kurulu olmayan ilk mod. Ölçekleme/FG (3, karta
        // göre seçilir, birbiriyle çakışır), +18 (4) ve çakışan önerilmez
        let aday = !tm.kurulu && t.kategori != 3 && t.kategori != 4 && tm.cakisma.is_empty();
        if aday && (oneri.is_none() || (tm.yeni && !oneri.as_ref().is_some_and(|o: &ToplulukMod| o.yeni))) {
            oneri = Some(tm.clone());
        }
        if gorun {
            liste.push(tm);
        }
    }
    ui.set_oneri_var(oneri.is_some());
    if let Some(o) = oneri {
        ui.set_oneri_mod(o);
    }

    if d.mod_filtre == 4 && d.ayar.yetiskin {
        liste.extend(yetiskin_kartlar(d));
    }

    // FPS modları kurulu sayısını da toplam "Kurulu (N)" rozetine ekle
    if let Some(p) = d.paket.as_ref().filter(|_| d.ayar.port == Port::Larp) {
        let bin = p.bin();
        let yerlesik = baslat::YENI_KART.load(Ordering::Relaxed) && !p.gimzzy();
        let m = mfg::durum(&bin);
        if (m.kurulu && m.yabanci) || (if yerlesik { mfg::yerlesik(&bin) || (m.kurulu && !m.yabanci) } else { m.kurulu && mfg::streamline_var(&bin) }) {
            kurulu_toplam += 1;
        }
        if helix::durum(&bin).kurulu {
            kurulu_toplam += 1;
        }
    }

    mod_gruplari(&mut liste);
    ui.set_topluluk_modlar(model(liste));
    ui.set_mod_kurulu_sayi(kurulu_toplam);
    ui.set_mod_gunc_sayi(gunc_toplam);
}

/// Modlar sayfasında birbirine bağlı modlar yan yana (10.12 Yiğit: "karışık duruyor, uyumlu olanlar bir yerde"):
/// tek başına çalışanlar, VISE ve eklentileri, Kerosene (ViceHook) ve eklentileri, ölçekleme / kare üretimi, +18.
/// Her grupta önce altyapı (VISE, Kerosene). Kartın yerini Slint `grup-no`, `grup-sira` ve önceki satır
/// sayılarından hesaplar; grubun ilk kartı başlığı taşır.
fn mod_grubu(id: &str, kategori: i32) -> (i32, i32) {
    match (id, kategori) {
        (_, 4) => (4, 0),
        (_, 3) => (3, 0),
        ("vise", _) => (1, 0),
        ("custom_radio" | "open_interiors" | "modmee" | "vicemon" | "vicecam" | "flyingcars" | "quicksilver" | "vise_skate" | "vi_stance", _) => (1, 1),
        ("kerosene", _) => (2, 0),
        ("spotify_radio", _) => (2, 1),
        _ => (0, 0),
    }
}

fn mod_gruplari(liste: &mut [ToplulukMod]) {
    // sıralama kararlı: grubun içinde katalog sırası korunur
    liste.sort_by_key(|m| mod_grubu(&m.id, m.kategori));
    let baslik = |g: i32| -> (String, String) {
        match g {
            0 => (t!("Tek başına çalışanlar", "Standalone mods"),
                  t!("Hiçbiri başka mod istemez; istediğini birlikte kurabilirsin.", "None needs another mod; install any together.")),
            1 => (t!("VISE ve eklentileri", "VISE and its plugins"),
                  t!("Önce VISE'i kur; yanındakiler onun içinde çalışır.", "Install VISE first; the others run inside it.")),
            2 => (t!("Kerosene (ViceHook) ve eklentileri", "Kerosene (ViceHook) and its plugins"),
                  t!("Önce Kerosene'yi kur; ViceHook onunla gelir, yanındakiler onu kullanır.", "Install Kerosene first; ViceHook comes with it and the others use it.")),
            3 => (t!("Ölçekleme ve kare üretimi", "Upscaling and frame generation"),
                  t!("Birini seç: çoğu aynı dosyayı kullanır, birbiriyle çakışır.", "Pick one: most use the same file and clash.")),
            _ => (t!("+18 · Yetişkin içerik", "+18 · Adult content"),
                  t!("Oyunun arşivinde geri alınabilir yama.", "Reversible patch in the game archive.")),
        }
    };
    let mut grup_no = -1;
    let mut son_grup = -1;
    let mut sira = 0;
    // önceki grupların satır sayıları: liste (2 sütun), kart (3 / 4 sütun)
    let (mut o2, mut o3, mut o4) = (0, 0, 0);
    for m in liste.iter_mut() {
        let g = mod_grubu(&m.id, m.kategori).0;
        if g != son_grup {
            if grup_no >= 0 {
                o2 += (sira + 1) / 2;
                o3 += (sira + 2) / 3;
                o4 += (sira + 3) / 4;
            }
            grup_no += 1;
            son_grup = g;
            sira = 0;
            let (b, a) = baslik(g);
            m.grup_baslik = b.into();
            m.grup_alt = a.into();
        }
        m.grup_no = grup_no;
        m.grup_sira = sira;
        m.once2 = o2;
        m.once3 = o3;
        m.once4 = o4;
        sira += 1;
    }
}

// ---------------------------------------------------------------- +18 (yetiskin.rs)

fn yetiskin_arsiv(d: &Durum) -> Option<PathBuf> {
    d.paket.as_ref().and_then(|p| p.oyun_dir()).and_then(|o| yetiskin::arsiv(&o))
}

/// packs.rpf'teki hâli iş parçacığında okur (Lucia 37 bölge, birkaç MB): arayüz donmasın.
fn yetiskin_tazele(ui: &AppWindow) {
    let Some(arsiv) = yetiskin_arsiv(&durum().borrow()) else { return };
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let hal: Vec<(&'static str, yetiskin::Hal)> = yetiskin::HEPSI.iter().map(|&y| (y.id(), yetiskin::hal(y, &arsiv))).collect();
        ana(&z, move |ui| {
            let d = durum();
            let mut dd = d.borrow_mut();
            for (id, h) in hal {
                dd.yetiskin_hal.insert(id, Some(h));
            }
            modlar_yaz(&ui, &dd);
        });
    });
}

fn yetiskin_kartlar(d: &Durum) -> Vec<ToplulukMod> {
    use yetiskin::{Hal, Yama};
    let ing = dil::en();
    let arsiv = yetiskin_arsiv(d);
    yetiskin::HEPSI
        .iter()
        .map(|&y| {
            let hal = d.yetiskin_hal.get(y.id()).copied().flatten();
            let (ad, yazar, aciklama) = match y {
                Yama::Mandy => ("Mandy Nude Mod", "SloppyBro",
                    if ing { "Changes only Mandy's appearance catalogue: her clothes become bare skin with her own textures. No mesh is touched, nobody else changes." }
                    else { "Yalnız Mandy'nin görünüm kataloğunu değiştirir: kıyafetleri kendi ten dokusuyla çıplak olur. Hiçbir modele dokunmaz, başka karakter değişmez." }),
                Yama::Lucia => ("Lucia Nude Mod 2.0", "Doinkerz",
                    if ing { "Lucia is bare while she wears the leopard ribbon-tie bikini and the thong bottoms. Everything else renders normally." }
                    else { "Lucia leopar desenli bağcıklı bikiniyi ve tangayı giydiğinde çıplak görünür. Diğer her şey normal çizilir." }),
            };
            let uyari = if ing {
                "Patches the game's packs.rpf in place (1.0.2.1 only): the original bytes are backed up, Remove puts them back. It applies to every port using this game folder."
            } else {
                "Oyunun packs.rpf dosyasını yerinde yamalar (yalnız 1.0.2.1): aslı yedeklenir, Kaldır geri koyar. Bu oyun klasörünü kullanan tüm portlarda geçerli olur."
            };
            let cakisma = match (&arsiv, hal) {
                (None, _) => t!("Oyun klasöründe packs.rpf bulunamadı: Oyna sayfasından oyun klasörünü seç.", "packs.rpf not found in the game folder: pick the game folder on the Play page."),
                (_, Some(Hal::Bilinmiyor)) => t!("Arşivde tanınmayan baytlar var (başka build ya da başka bir mod): kurulmaz.", "The archive has unrecognised bytes (another build or another mod): won't install."),
                _ => String::new(),
            };
            let (mesaj, mesaj_hata) = d.mod_mesaj.get(y.id()).cloned().unwrap_or_default();
            ToplulukMod {
                id: y.id().into(),
                kapak_no: if y == Yama::Mandy { 7 } else { 6 },
                ad: ad.into(),
                yazar: yazar.into(),
                lisans: "MIT".into(),
                tus: "18+".into(),
                kategori: 4,
                renk: mod_renk("#ff4d7a"),
                simge: "M12 21 C7 17 3 14 3 9.5 A4.5 4.5 0 0 1 12 7 A4.5 4.5 0 0 1 21 9.5 C21 14 17 17 12 21 Z".into(),
                aciklama: aciklama.into(),
                uyari: uyari.into(),
                kurulu: matches!(hal, Some(Hal::Kurulu | Hal::Kismen)),
                pasif: false,
                ayar_var: false,
                surum: String::new().into(),
                son: String::new().into(),
                guncelleme: false,
                suruyor: d.mod_suruyor.contains_key(y.id()),
                ilerleme: 0.5,
                mesaj: mesaj.into(),
                mesaj_hata,
                cakisma: cakisma.into(),
                yeni: false,
                paketin: false,
                ..Default::default()
            }
        })
        .collect()
}

fn yetiskin_isle(ui: &AppWindow, y: yetiskin::Yama, kur: bool) {
    let d = durum();
    let mut dd = d.borrow_mut();
    if dd.mod_suruyor.contains_key(y.id())
        || yetiskin::HEPSI.iter().any(|o| dd.mod_suruyor.contains_key(o.id()))
    {
        return;
    }
    let hata = if larp_acik() {
        Some(t!("Oyun açıkken arşive dokunmuyorum. Kapatınca tekrar bas.", "Not touching the archive while the game runs. Close it and press again."))
    } else if yetiskin_arsiv(&dd).is_none() {
        Some(t!("Oyun klasöründe packs.rpf bulunamadı.", "packs.rpf not found in the game folder."))
    } else {
        None
    };
    if let Some(h) = hata {
        dd.mod_mesaj.insert(y.id().into(), (h, true));
        modlar_yaz(ui, &dd);
        return;
    }
    let arsiv = yetiskin_arsiv(&dd).expect("yukarıda bakıldı");
    dd.mod_suruyor.insert(y.id().into(), 0.5);
    dd.mod_mesaj.insert(y.id().into(), (if kur { t!("Yamalanıyor, aslı yedekleniyor…", "Patching, backing up the original…") } else { t!("Aslına döndürülüyor…", "Restoring the original…") }, false));
    modlar_yaz(ui, &dd);
    drop(dd);
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let sonuc = if kur { yetiskin::kur(y, &arsiv) } else { yetiskin::kaldir(y, &arsiv) };
        let hal = yetiskin::hal(y, &arsiv);
        ana(&z, move |ui| {
            let d = durum();
            let mut dd = d.borrow_mut();
            dd.mod_suruyor.remove(y.id());
            dd.yetiskin_hal.insert(y.id(), Some(hal));
            dd.mod_mesaj.insert(y.id().into(), match sonuc { Ok(m) => (m, false), Err(e) => (e, true) });
            modlar_yaz(&ui, &dd);
        });
    });
}

fn mod_surumleri_sorgula(ui: &AppWindow) {
    let d = durum();
    {
        let mut dd = d.borrow_mut();
        if dd.mod_sorgulandi {
            return;
        }
        dd.mod_sorgulandi = true;
    }
    let z = ui.as_weak();
    std::thread::spawn(move || {
        for t in modlar::KATALOG {
            let sonuc = indir::son_surum(t.repo, t.besleme_env);
            if sonuc.is_err() && indir::depo_yok(t.repo) {
                // depo kaldırılmış: eski sürüm bilgisi atılır, kartta neden yazar (Kur olmayan zip'i denemesin)
                let id = t.id.to_string();
                ana(&z, move |ui| {
                    let d = durum();
                    let mut dd = d.borrow_mut();
                    dd.mod_son.remove(&id);
                    dd.mod_mesaj.insert(id, (indir::depo_yok_mesaji(), true));
                    modlar_yaz(&ui, &dd);
                });
            }
            if let Ok(s) = sonuc {
                let id = t.id.to_string();
                ana(&z, move |ui| {
                    let oto_id = {
                        let d = durum();
                        let mut dd = d.borrow_mut();
                        let tag = s.tag_name.clone();
                        dd.mod_son.insert(id.clone(), s);
                        modlar_yaz(&ui, &dd);
                        if dd.ayar.oto_mod_gunc
                            && !larp_acik()
                            && !dd.oyun_bizde
                            && !dd.mod_suruyor.contains_key(&id)
                        {
                            modlar::bul(&id)
                                .and_then(|t| {
                                    let h = modlar::hedef_bul(dd.paket.as_ref(), &dd.ayar)?;
                                    let md = modlar::durum(t, &h);
                                    modlar::oto_guncellenir_mi(t, &md, &tag).then(|| id.clone())
                                })
                        } else {
                            None
                        }
                    };
                    if let Some(gid) = oto_id {
                        topluluk_mod_kur(&ui, gid);
                    }
                });
            }
        }
    });
}

fn topluluk_mod_kur(ui: &AppWindow, id: String) {
    if let Some(y) = yetiskin::Yama::bul(&id) {
        return yetiskin_isle(ui, y, true);
    }
    let Some(t) = modlar::bul(&id) else { return };
    let d = durum();
    let (hedef, on_surum, rakip) = {
        let mut dd = d.borrow_mut();
        if dd.mod_suruyor.contains_key(&id) {
            return;
        }
        if let Some(h) = modlar::hedef_bul(dd.paket.as_ref(), &dd.ayar).filter(|h| mod_oyunu_acik(h, t)) {
            let _ = h;
            if !dd.mod_bekleyen.contains(&id) {
                dd.mod_bekleyen.push(id.clone());
            }
            dd.mod_mesaj.insert(
                id,
                (
                    t!("Oyun bu portta açık: kapatınca kendiliğinden kurulacak.", "The game is running on this port: it installs by itself when you close it."),
                    false,
                ),
            );
            modlar_yaz(ui, &dd);
            return;
        }
        let Some(h) = modlar::hedef_bul(dd.paket.as_ref(), &dd.ayar) else {
            dd.mod_mesaj.insert(
                id,
                (
                    t!("Önce Oyna sayfasından larp veya port klasörünü seç.", "Choose a larp or port folder on the Play page first."),
                    true,
                ),
            );
            modlar_yaz(ui, &dd);
            return;
        };
        let md = modlar::durum(t, &h);
        if !md.kurulu && !md.cakisma.is_empty() {
            dd.mod_mesaj.insert(id, (md.cakisma, true));
            modlar_yaz(ui, &dd);
            return;
        }
        dd.mod_suruyor.insert(id.clone(), 0.02);
        dd.mod_mesaj.insert(
            id.clone(),
            (
                t!("{} indiriliyor ve SHA-256 doğrulanıyor…", "Downloading and verifying {}…", t.ad),
                false,
            ),
        );
        modlar_yaz(ui, &dd);
        // kapalı mod güncellenirken yuvadaki açık mod kapanmaz (modlar::kur)
        let rakip = if modlar::durum(t, &h).pasif { None } else { modlar::yuva_rakibi(t, &h).map(|r| r.ad) };
        (h, dd.mod_son.get(&id).cloned(), rakip)
    };

    let z = ui.as_weak();
    let port_adi = hedef.port_ad.clone();
    std::thread::spawn(move || {
        let surum = match on_surum {
            Some(s) => Ok(s),
            None => indir::son_surum(t.repo, t.besleme_env),
        };
        let s = match surum {
            Ok(s) => s,
            Err(e) => {
                ana(&z, move |ui| {
                    let d = durum();
                    let mut dd = d.borrow_mut();
                    dd.mod_suruyor.remove(&id);
                    dd.mod_mesaj.insert(id, (e, true));
                    modlar_yaz(&ui, &dd);
                });
                return;
            }
        };
        let Some(v) = modlar::varlik(t, &s).cloned() else {
            ana(&z, move |ui| {
                let d = durum();
                let mut dd = d.borrow_mut();
                dd.mod_suruyor.remove(&id);
                dd.mod_mesaj.insert(
                    id,
                    (
                        t!("{} sürümünde uygun arşiv bulunamadı.", "No matching archive in {} release.", t.ad),
                        true,
                    ),
                );
                modlar_yaz(&ui, &dd);
            });
            return;
        };
        let z2 = z.clone();
        let id2 = id.clone();
        let mut son_g = Instant::now() - Duration::from_secs(1);
        let zip_res = indir::indir(
            &v,
            &indir::indirme_dir(),
            move |al, top| {
                if son_g.elapsed() >= Duration::from_millis(120) {
                    son_g = Instant::now();
                    let ust = if t.id == "xemfg" { 0.25 } else { 0.96 };
                    let oran = if top > 0 { (al as f32 / top as f32 * ust).clamp(0.02, ust) } else { ust * 0.5 };
                    let id3 = id2.clone();
                    ana(&z2, move |ui| {
                        let d = durum();
                        let mut dd = d.borrow_mut();
                        dd.mod_suruyor.insert(id3, oran);
                        modlar_yaz(&ui, &dd);
                    });
                }
            },
            || false,
        );
        // dosya GitHub'da yok (404): depo silinmiş mi, yoksa yazar sürümün dosyasını mı değiştirmiş (eski önbellek)
        let yok_404 = zip_res.as_ref().err().is_some_and(|e| e.contains("404"));
        let zip_res = zip_res.map_err(|e| {
            if !yok_404 {
                e
            } else if indir::depo_web_yok(t.repo) {
                indir::depo_yok_mesaji()
            } else {
                indir::surum_onbellek_sil(t.repo);
                t!("Bu sürümün dosyası GitHub'da artık yok (yazar değiştirmiş olabilir). Sürüm bilgisi yenilendi; tekrar Kur'a bas.",
                   "This release's file is no longer on GitHub (the author may have replaced it). The release info was refreshed; press Install again.")
            }
        });
        if yok_404 {
            let id_y = id.clone();
            ana(&z, move |_| { durum().borrow_mut().mod_son.remove(&id_y); });
        }
        let sonuc = if t.id == "xemfg" {
            zip_res.and_then(|mfg_zip| {
                let id_m = id.clone();
                ana(&z, move |ui| {
                    let d = durum();
                    let mut dd = d.borrow_mut();
                    dd.mod_suruyor.insert(id_m.clone(), 0.26);
                    dd.mod_mesaj.insert(
                        id_m,
                        (
                            t!("Intel XeSS SDK 3.0.2 indiriliyor (~73 MB, SHA-256 doğrulamalı)…", "Downloading Intel XeSS SDK 3.0.2 (~73 MB, SHA-256 verified)…"),
                            false,
                        ),
                    );
                    modlar_yaz(&ui, &dd);
                });
                let x_res = indir::son_surum(modlar::XESS_REPO, modlar::XESS_BESLEME_ENV).and_then(|xs| {
                    let xv = modlar::xess_varlik(&xs).cloned().ok_or_else(|| {
                        t!("Intel XeSS sürümünde SDK zip'i bulunamadı.", "No SDK zip found in the Intel XeSS release.")
                    })?;
                    let z3 = z.clone();
                    let id4 = id.clone();
                    let mut son_x = Instant::now() - Duration::from_secs(1);
                    indir::indir(
                        &xv,
                        &indir::indirme_dir(),
                        move |al, top| {
                            if son_x.elapsed() >= Duration::from_millis(120) {
                                son_x = Instant::now();
                                let oran = if top > 0 { (0.26 + (al as f32 / top as f32) * 0.70).clamp(0.26, 0.96) } else { 0.6 };
                                let id5 = id4.clone();
                                ana(&z3, move |ui| {
                                    let d = durum();
                                    let mut dd = d.borrow_mut();
                                    dd.mod_suruyor.insert(id5, oran);
                                    modlar_yaz(&ui, &dd);
                                });
                            }
                        },
                        || false,
                    )
                });
                let r = x_res.and_then(|xess_zip| {
                    let k = modlar::xemfg_kur(&mfg_zip, &xess_zip, &hedef, &s.tag_name);
                    let _ = std::fs::remove_file(&xess_zip);
                    k
                });
                let _ = std::fs::remove_file(&mfg_zip);
                r
            })
        } else {
            zip_res.and_then(|zip_yol| {
                if t.id == "dlss5" {
                    let id_d = id.clone();
                    ana(&z, move |ui| {
                        let d = durum();
                        let mut dd = d.borrow_mut();
                        dd.mod_suruyor.insert(id_d.clone(), 0.55);
                        dd.mod_mesaj.insert(
                            id_d,
                            (
                                t!(
                                    "Kurucu indi! Şimdi DLSS 5 modeli (~200 MB) ve OptiScaler indiriliyor (1–3 dk sürebilir, Rampa'yı kapatma)…",
                                    "Installer ready! Downloading the DLSS 5 model (~200 MB) and OptiScaler (may take 1–3 min, keep Rampa open)…"
                                ),
                                false,
                            ),
                        );
                        modlar_yaz(&ui, &dd);
                    });
                }
                if t.id == spotify::ID {
                    let id_s = id.clone();
                    ana(&z, move |ui| {
                        let d = durum();
                        let mut dd = d.borrow_mut();
                        dd.mod_suruyor.insert(id_s.clone(), 0.6);
                        dd.mod_mesaj.insert(id_s, (t!(
                            "Spotify Radio kurucusu açıldı: Install'a (güncellemede Update'e) bas, sonra Set up audio ile Spotify'ı duyulmayan ayrı bir ses çıkışına ver. Bitince kurucuyu kapat.",
                            "Spotify Radio setup opened: press Install (Update when updating), then Set up audio to route Spotify to a separate silent output. Close the setup when done."), false));
                        modlar_yaz(&ui, &dd);
                    });
                }
                let r = modlar::kur(t, &zip_yol, &hedef, &s.tag_name);
                let _ = std::fs::remove_file(&zip_yol);
                r
            })
        };
        ana(&z, move |ui| {
            let d = durum();
            let mut dd = d.borrow_mut();
            dd.mod_suruyor.remove(&id);
            dd.mod_son.insert(id.clone(), s.clone());
            let mut sl_ekle = false;
            match sonuc {
                Ok(()) => {
                    let msg = if modlar::durum(t, &hedef).pasif {
                        t!("{} {} sürümüne güncellendi; kapalıydı, kapalı kaldı.", "{} updated to {}; it was off and stays off.", t.ad, s.tag_name)
                    } else if t.id == modlar::SKATE_ID {
                        t!(
                            "vise-skate kurulum sihirbazı açıldı ({}): Skate 3 ISO'nu seç, İndirilecekleri al, Install'a bas. İlk sefer 15-25 dk sürer; bitince kart kurulu görünür.",
                            "vise-skate setup wizard opened ({}): pick your Skate 3 ISO, get the downloads, press Install. The first run takes 15-25 min; the card shows installed when done.",
                            port_adi
                        )
                    } else if t.id == "delusionfix" {
                        t!(
                            "{} {} kuruldu (orijinal larp.exe yedeklendi). İlk açılışta shader'lar bir kez yeniden derlenir.",
                            "{} {} installed (original larp.exe backed up). Shaders will rebuild once on first launch.",
                            t.ad,
                            s.tag_name
                        )
                    } else if t.id == "truekeys" {
                        t!(
                            "{} {} oyun klasörüne kuruldu. Oyunda {} ile aç/kapa; çift tuş simgesi koruması otomatik açık.",
                            "{} {} installed into the game folder. Toggle in game with {}; double-prompt guard is active automatically.",
                            t.ad,
                            s.tag_name,
                            t.tus
                        )
                    } else if t.id == "xemfg" {
                        t!(
                            "{} {} + Intel XeSS 3.0.2 kuruldu. Oyunda FSR 3.1/XeSS/DLSS upscaling açık, oyunun kendi FG'si kapalıyken {} → XeMFG standalone → 2x–6x seç.",
                            "{} {} + Intel XeSS 3.0.2 installed. Enable FSR 3.1/XeSS/DLSS upscaling with in-game FG off, then press {} → XeMFG standalone → 2x–6x.",
                            t.ad,
                            s.tag_name,
                            if hedef.port_ad == "Gimzzy" { "F7" } else { "End" }
                        )
                    } else if t.id == spotify::ID {
                        t!(
                            "{} {} kuruldu. Spotify masaüstünü açık tut (cihaz: Bu bilgisayar), oyunda arabaya bin ve radyodan Spotify Radio'yu seç.",
                            "{} {} installed. Keep Spotify desktop open (device: This computer), get in a car and pick Spotify Radio on the radio.",
                            t.ad,
                            s.tag_name
                        )
                    } else {
                        t!("{} {} kuruldu. Oyunda {} ile açılır.", "{} {} installed. Press {} in game.", t.ad, s.tag_name, t.tus)
                    };
                    let msg = match rakip {
                        Some(r) => msg + &t!(
                            " {} kapatıldı (aynı dxgi.dll yuvası, oyun yalnız birini yükler); kartının anahtarıyla geri açabilirsin.",
                            " {} was turned off (same dxgi.dll slot, the game loads only one); turn it back on with its card switch.",
                            r
                        ),
                        None => msg,
                    };
                    dd.mod_mesaj.insert(id, (msg, false));
                    sl_ekle = streamline_gerekli(&dd, t.id, &hedef);
                }
                Err(e) => {
                    dd.mod_mesaj.insert(id, (e, true));
                }
            }
            mfg_yaz(&ui, &dd);
            helix_yaz(&ui, &dd);
            modlar_yaz(&ui, &dd);
            drop(dd);
            if sl_ekle {
                topluluk_mod_kur(&ui, "streamline".into());
            }
        });
    });
}

/// Resmi larp'ta OptiScaler'ın kare üretimi NVIDIA Streamline üstünden gelir (larp v1.3.1 FRAME-GENERATION.md:
/// `bin\streamline\` + `LARP_FG_BACKEND=streamline`; Streamline yokken Rampa NGX'e zorlar ve OptiScaler kare
/// üretemez). Resmi larp paketi Streamline getirmez (dilih, Gimzzy, VODKA getirir): OptiScaler / DLSS 5 açıkken
/// NVIDIA kartta eksikse Rampa Streamline kartını kendiliğinden kurar.
fn streamline_gerekli(d: &Durum, id: &str, h: &modlar::ModHedef) -> bool {
    matches!(id, "optiscaler" | "dlss5")
        && h.port_ad == "larp"
        && d.bilgi.as_ref().is_some_and(|b| b.nvidia)
        && !mfg::streamline_var(&h.bin_dir)
        && !h.bin_dir.join("streamline.kapali").is_dir()
}

fn topluluk_mod_kaldir(ui: &AppWindow, id: String) {
    if let Some(y) = yetiskin::Yama::bul(&id) {
        return yetiskin_isle(ui, y, false);
    }
    let Some(t) = modlar::bul(&id) else { return };
    let d = durum();
    let mut dd = d.borrow_mut();
    if modlar::hedef_bul(dd.paket.as_ref(), &dd.ayar).is_some_and(|h| mod_oyunu_acik(&h, t)) {
        dd.mod_mesaj.insert(
            id,
            (
                t!("Oyun açıkken kaldırmıyorum. Kapatınca tekrar bas.", "Not removing while the game is running. Close it and press again."),
                true,
            ),
        );
        modlar_yaz(ui, &dd);
        return;
    }
    let Some(h) = modlar::hedef_bul(dd.paket.as_ref(), &dd.ayar) else {
        return;
    };
    // Spotify Radio'yu modun kendi kurucusu kaldırır (oyun kaynaklarının aslını o geri koyar); pencere açık
    // kaldığı sürece Rampa donmasın diye arka planda beklenir
    if t.id == spotify::ID {
        dd.mod_suruyor.insert(id.clone(), 0.5);
        dd.mod_mesaj.insert(id.clone(), (t!(
            "Spotify Radio kurucusu açıldı: Uninstall'a bas, bitince kurucuyu kapat.",
            "Spotify Radio setup opened: press Uninstall, then close the setup when it's done."), false));
        modlar_yaz(ui, &dd);
        drop(dd);
        let z = ui.as_weak();
        std::thread::spawn(move || {
            let r = modlar::kaldir(t, &h);
            ana(&z, move |ui| {
                let d = durum();
                let mut dd = d.borrow_mut();
                dd.mod_suruyor.remove(&id);
                let m = match r {
                    Ok(()) => (t!("{} kaldırıldı; oyun dosyalarının aslı geri kondu.", "{} removed; the original game files are back.", t.ad), false),
                    Err(e) => (e, true),
                };
                dd.mod_mesaj.insert(id, m);
                modlar_yaz(&ui, &dd);
            });
        });
        return;
    }
    match modlar::kaldir(t, &h) {
        Ok(()) => {
            dd.mod_mesaj.insert(
                id,
                (
                    t!("{} kaldırıldı.", "{} removed.", t.ad),
                    false,
                ),
            );
        }
        Err(e) => {
            dd.mod_mesaj.insert(id, (e, true));
        }
    }
    helix_yaz(ui, &dd);
    modlar_yaz(ui, &dd);
}

fn topluluk_mod_ac_kapa(ui: &AppWindow, id: String, acik: bool) {
    let Some(t) = modlar::bul(&id) else { return };
    let d = durum();
    let mut dd = d.borrow_mut();
    if modlar::hedef_bul(dd.paket.as_ref(), &dd.ayar).is_some_and(|h| mod_oyunu_acik(&h, t)) {
        dd.mod_mesaj.insert(
            id,
            (
                t!("Oyun açıkken değiştirmiyorum. Kapatınca tekrar dene.", "Not changing while the game is running. Close it and try again."),
                true,
            ),
        );
        modlar_yaz(ui, &dd);
        return;
    }
    let Some(h) = modlar::hedef_bul(dd.paket.as_ref(), &dd.ayar) else { return };
    match modlar::ac_kapa(t, &h, acik) {
        Ok(()) => {
            dd.mod_mesaj.insert(
                id,
                (
                    if acik {
                        t!("{} etkinleştirildi.", "{} enabled.", t.ad)
                    } else {
                        t!("{} geçici olarak kapatıldı (dosyalar korunuyor).", "{} temporarily disabled (files kept).", t.ad)
                    },
                    false,
                ),
            );
        }
        Err(e) => {
            dd.mod_mesaj.insert(id, (e, true));
        }
    }
    helix_yaz(ui, &dd);
    modlar_yaz(ui, &dd);
}

fn topluluk_mod_ayar_ac(ui: &AppWindow, id: String) {
    let Some(t) = modlar::bul(&id) else { return };
    let d = durum();
    let dd = d.borrow();
    let Some(h) = modlar::hedef_bul(dd.paket.as_ref(), &dd.ayar) else { return };
    if let Some(p) = modlar::ayar_dosyasi(t, &h) {
        let _ = Command::new("explorer").arg(&p).spawn();
    } else {
        ui.set_bildirim(t!("Bu mod için henüz ayar dosyası oluşmamış; oyunu bir kez aç.", "No config file for this mod yet; start the game once.").into());
    }
}

fn vram(d: &Durum) -> f32 {
    d.bilgi.as_ref().map(|b| b.vram_gb).unwrap_or(0.0)
}

fn donanim(d: &Durum) -> tahmin::Donanim {
    let b = d.bilgi.clone().unwrap_or_default();
    let ram_gb = if b.ram_gb > 0.0 { b.ram_gb } else { 16.0 };
    tahmin::Donanim { kart: b.kart, vram_gb: b.vram_gb, ram_gb, is_parcacigi: b.is_parcacigi.max(4), islemci: b.islemci }
}

fn kare_siniri(d: &Durum) -> f32 {
    d.paket.as_ref().map(|p| kare_hizi(p).parse().unwrap_or(if p.vodka() { VODKA_OYUN_KARE } else { 60.0 })).unwrap_or(60.0)
}

/// Kare sınırı. Resmi larp ve Gimzzy V4'te yeri settings.ini (F10 → Picture → Frame-rate cap): Rampa onu
/// ortam değişkeniyle verirse larp F10'da kilitler. Gimzzy V2/V3'te options.ini (ortamla verilir).
/// VODKA'da "default": oyunun kendi sınırı (title'ın 30'u; VODKA'nın seçenekleri 20/30/40/60).
fn kare_hizi(p: &larp::Paket) -> String {
    if p.vodka() {
        let v = grafik::deger(&p.ayar_dosyasi(), "frame_rate");
        return if ["20", "30", "40", "60"].contains(&v.as_str()) { v } else { "default".into() };
    }
    let eski = baslat::secenekler(&p.dir).kare_hizi;
    if p.gimzzy() && !p.gimzzy_v4() {
        return eski;
    }
    let v = grafik::deger(&p.ayar_dosyasi(), "frame_rate");
    let gecerli: &[&str] = if p.gimzzy_v4() {
        &["30", "40", "60", "90", "120", "144"]
    } else {
        &["30", "40", "60"]
    };
    if gecerli.contains(&v.as_str()) { v } else { eski }
}

/// VODKA kendi başlatıcısında "default" bıraktığında oyunun kare sınırı (title 30 ile açılır).
const VODKA_OYUN_KARE: f32 = 30.0;

fn kare_yaz(p: &larp::Paket, v: &str) {
    if p.vodka() {
        let _ = grafik::yaz(&p.ayar_dosyasi(), &[("picture", "frame_rate", v.to_string())]);
        return;
    }
    if ["30", "40", "60"].contains(&v) {
        let _ = baslat::secenek_yaz(&p.dir, "frame_rate", v);
    }
    if !p.gimzzy() || p.gimzzy_v4() {
        let _ = grafik::yaz(&p.ayar_dosyasi(), &[("picture", "frame_rate", v.to_string())]);
    }
}

fn onayar_simdi(d: &Durum) -> Option<usize> {
    let p = d.paket.as_ref()?;
    grafik::onayar_bul(&p.ayar_dosyasi(), kart_turu(d), vram(d))
}

fn onayar_gorunen(i: usize) -> String {
    let o = &grafik::ONAYAR[i];
    if dil::en() { o.ad_en.into() } else { o.ad.into() }
}

/// Geçmişte saklanan ad (Türkçe) → ekrandaki ad.
fn kayitli_onayar(ad: &str) -> String {
    if ad == "Klasik" {
        return t!("Klasik", "Classic");
    }
    match grafik::ONAYAR.iter().position(|o| o.ad == ad) {
        Some(i) => onayar_gorunen(i),
        None => t!("Özel", "Custom"),
    }
}

fn oneri(d: &Durum) -> usize {
    tahmin::oneri(&donanim(d), d.ayar.series_x, kare_siniri(d), &d.gecmis)
}

fn fps_metin(t: &tahmin::Tahmin) -> String {
    if t.olculen { format!("{:.0}", t.fps) } else { format!("~{:.0}", t.fps) }
}

// ---------------------------------------------------------------- yazıcılar: durumu arayüze

fn oturum_yaz(ui: &AppWindow, d: &mut Durum) {
    let o = d.paket.as_ref().map(|p| rapor::oku(&p.log_dir())).unwrap_or_default();
    let imza = (o.kareler.len(), o.donma);
    if imza == d.son_oturum && imza != (0, 0) {
        return;
    }
    d.son_oturum = imza;
    ui.set_oturum_var(o.var);
    if !o.var {
        return;
    }
    // yalnız açık dünya (menü 60 fps'i, yükleme ekranı ve shader hazırlığı sayılmaz, 09.12 Yiğit). Dünyaya hiç
    // girilmediyse fps "—" (0) ve süre yanında not
    ui.set_o_fps(o.dunya_fps);
    ui.set_o_donma(o.dunya_donma as i32);
    ui.set_o_cizim(if o.dunya_fps > 0.0 { o.dunya_cizim } else { o.cizim } as i32);
    ui.set_o_sure(if o.dunya_fps > 0.0 {
        t!("{} dk", "{} min", o.dunya_dk.max(1))
    } else {
        t!("{} dk · açık dünyaya girilmedi", "{} min · didn't reach the open world", o.dakika)
    }.into());
    // en fazla 60 pencere göster (son 5 dk)
    let k: Vec<f32> = o.kareler.iter().rev().take(60).rev().copied().collect();
    ui.set_o_kareler(model(k));
    // kartta açık dünya donması gösterilir; shader hazırlığı donmaları ayrıca söylenir
    let oneri = if o.dunya_fps <= 0.0 {
        t!("Açık dünyaya girilmedi: fps yalnız dünyada ölçülür (menü ve yükleme ekranı sayılmaz).",
           "The open world wasn't reached: fps is measured only in the world (menus and loading screens don't count).")
    } else if o.dunya_donma > 0 {
        t!("Açık dünyada en uzun donma {:.1} sn. Nedeni Rapor sayfasında.", "Longest open-world freeze {:.1} s. The cause is on the Report page.",
           o.dunya_en_uzun_ms / 1000.0)
    } else if o.derleme_donma > 0 {
        t!("Dünyada donma yok; {} donma shader hazırlığındaydı, oynadıkça azalır.",
           "No open-world freezes; {} came from shader prep, fades as you play.", o.derleme_donma)
    } else if o.dunya_cizim > 6000 {
        t!("Donma yok. Kare başına çizim yüksek: işlemci sınırda, arka plandaki programları kapat.", "No freezes. Draws per frame are high: the CPU is at its limit, close background apps.")
    } else {
        t!("Donma yok, oturum temiz.", "No freezes, clean session.")
    };
    ui.set_o_oneri(oneri.into());
}

/// Oyuncu profilleri: liste (0 = Varsayılan, adı arayüzde çevrilir), seçili olan ve adı.
fn profil_yaz(ui: &AppWindow, a: &Ayar) {
    let mut v: Vec<slint::SharedString> = vec!["".into()];
    v.extend(a.profiller.iter().map(|x| slint::SharedString::from(x.as_str())));
    let secili = a.profiller.iter().position(|x| x == &a.profil).map_or(0, |i| i as i32 + 1);
    ui.set_profiller(model(v));
    ui.set_profil_secili(secili);
    ui.set_profil_ad(a.profil.clone().into());
}

/// Profil değiştirir (oyun kapalıyken): ayar yazılır, profil klasörü hazırlanır, kayıt özeti ve Grafik yenilenir.
fn profil_gec(ui: &AppWindow, ad: String) -> Result<(), String> {
    let d = durum();
    if d.borrow().oyun_bizde || larp_acik() {
        return Err(t!("Oyun açıkken profil değiştirilemez. Önce oyunu kapat.", "You can't switch profiles while the game is open. Close the game first."));
    }
    let mut dd = d.borrow_mut();
    dd.ayar.profil = ad;
    dd.ayar.yaz();
    profil::ayarla(&dd.ayar.profil);
    if let Some(p) = dd.paket.as_ref() {
        profil::hazirla(p);
    }
    paket_yaz(ui, &dd);
    Ok(())
}

fn paket_yaz(ui: &AppWindow, d: &Durum) {
    profil_yaz(ui, &d.ayar);
    match &d.paket {
        Some(p) => {
            let sv = p.surum();
            ui.set_surum(if sv.starts_with("Gimzzy") || sv.starts_with("SAS-CNF") || sv.starts_with("larp-dilih") { sv.clone() } else { format!("larp {sv}") }.into());
            ui.set_larp_surum_kisa(p.surum().into());
            ui.set_larp_klasoru(kisalt(&p.dir).into());
            ui.set_oyun_klasoru(p.oyun_dir().map(|o| kisalt(&o)).unwrap_or_else(|| t!("seçilmedi", "not chosen")).into());
            ui.set_kayit_ozet(kayit_ozet_metin(&kayit::ozet(&kayit_dir(p))).into());
        }
        None => {
            ui.set_surum(t!("larp yok", "no larp").into());
            ui.set_larp_surum_kisa("".into());
            ui.set_larp_klasoru(t!("seçilmedi", "not chosen").into());
            ui.set_oyun_klasoru("—".into());
            ui.set_kayit_ozet("—".into());
        }
    }
    ui.set_series_x(d.ayar.series_x);
    ui.set_port_ozel(d.ayar.port == Port::Ozel);
    ui.set_vodka_port(d.paket.as_ref().is_some_and(|p| p.vodka()));
    ui.set_ozel_exe(d.ayar.ozel_exe.as_ref().map(|p| p.display().to_string()).unwrap_or_default().into());
    ui.set_ozel_arg(d.ayar.ozel_arg.clone().into());
    ui.set_rampa_surum(format!("v{}", guncelle::SURUM).into());
    grafik_yaz(ui, d);
    tus_ozet_yaz(ui, d);
}

/// Oturumdaki kare üretimi çarpanı (F10 ayarından): 2x → 2 … ; kapalı ya da varsayılan → 1.
fn fg_carpani(p: &Paket) -> f32 {
    let v = grafik::deger(&p.ayar_dosyasi(), "frame_generation");
    v.strip_suffix('x').and_then(|n| n.parse::<f32>().ok()).filter(|n| (2.0..=8.0).contains(n)).unwrap_or(1.0)
}

/// Paketin kayıt klasörü (larp: data\7952987A\saves; Gimzzy: %APPDATA%\GimzzyLarp\data\…).
fn kayit_dir(p: &Paket) -> PathBuf {
    p.ayar_dosyasi().with_file_name("saves")
}

fn kayit_ozet_metin(o: &kayit::Ozet) -> String {
    if o.bos() {
        return t!("henüz kayıt yok", "no saves yet");
    }
    let tarih = gecmis::tarih(o.son);
    if o.yuva > 0 {
        t!("{} kayıt · son: {}", "{} saves · last: {}", o.yuva, tarih)
    } else {
        t!("{} dosya · son: {}", "{} files · last: {}", o.dosya, tarih)
    }
}

/// Kayıtlar penceresi: bu paketin kaydı, bilgisayardaki diğer kayıtlar (başka larp'lar, başka başlatıcılar)
/// ve Rampa'nın yedekleri. Diğer kayıtlar arka planda aranır (diskler taranır).
fn kayit_pencere_ac(ui: &AppWindow) {
    let d = durum();
    let dd = d.borrow();
    let Some(p) = dd.paket.as_ref() else {
        ui.set_bildirim(t!("Önce larp klasörünü seç.", "Choose the larp folder first.").into());
        return;
    };
    let simdiki = kayit_dir(p);
    let o = kayit::ozet(&simdiki);
    ui.set_kayit_mevcut(kayit_ozet_metin(&o).into());
    ui.set_kayit_dolu(!o.bos());
    ui.set_kayit_onay(-1);
    ui.set_kayit_hazir(false);
    ui.set_kayit_araniyor(true);
    ui.set_kayit_pencere(true);
    drop(dd);
    kayit_satirlar_yaz(ui, Vec::new());
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let paketler: Vec<(String, PathBuf)> = bul::adaylar()
            .into_iter()
            .filter(|a| !a.zip)
            .filter_map(|a| {
                let p = Paket::ac(&a.yol)?;
                Some((format!("larp {} · {}", a.surum, kisalt(&a.yol)), p.data_dir()))
            })
            .collect();
        let v = kayit::adaylar(&simdiki, &paketler);
        ana(&z, move |ui| {
            ui.set_kayit_araniyor(false);
            kayit_satirlar_yaz(&ui, v);
        });
    });
}

/// Pencerenin satırları: önce bulunan diğer kayıtlar, sonra Rampa yedekleri (en çok 7 satır).
fn kayit_satirlar_yaz(ui: &AppWindow, adaylar: Vec<kayit::Aday>) {
    let mut satir: Vec<KayitSatir> = Vec::new();
    let mut yollar: Vec<PathBuf> = Vec::new();
    for a in adaylar.into_iter().take(4) {
        satir.push(KayitSatir {
            ad: a.ad.into(),
            ayrinti: format!("{}  ·  {}", kayit_ozet_metin(&a.ozet), kisalt(&a.saves)).into(),
            yedek: false,
        });
        yollar.push(a.saves);
    }
    let kalan = 7 - satir.len();
    for (s, z, neden) in kayit::yedekler().into_iter().take(kalan) {
        let o = kayit::ozet(&s);
        let neden = match neden.as_str() {
            "oyna" => t!("Oyna'dan önce", "before Play"),
            "oturum-sonu" => t!("Oturum sonrası", "after session"),
            "elle" => t!("Hızlı yedek", "Quick backup"),
            "aktarma-oncesi" => t!("aktarmadan önce", "before an import"),
            _ => neden.replace('_', " "),
        };
        satir.push(KayitSatir {
            ad: t!("Rampa yedeği · {}", "Rampa backup · {}", gecmis::tarih(z)).into(),
            ayrinti: format!("{}  ·  {}", kayit_ozet_metin(&o), neden).into(),
            yedek: true,
        });
        yollar.push(s);
    }
    durum().borrow_mut().kayit_yollar = yollar;
    ui.set_kayit_satirlar(model(satir));
}

/// Seçilen kaydı bu paketin kaydı yapar (öncesinde mevcut kayıt yedeklenir).
fn kayit_al(ui: &AppWindow, kaynak: &std::path::Path) {
    kayit_degistir(ui, |h| kayit::aktar(kaynak, h));
}

/// Zip'teki kaydı bu paketin kaydı yapar (öncesinde mevcut kayıt yedeklenir).
fn kayit_zipten_al(ui: &AppWindow, zip: &std::path::Path) {
    kayit_degistir(ui, |h| kayit::zipten_al(zip, h));
}

/// Bu paketin kaydını kullanıcının seçtiği yere zip olarak yazar.
fn kayit_disa_aktar(ui: &AppWindow) {
    let saves = match durum().borrow().paket.as_ref() {
        Some(p) => kayit_dir(p),
        None => return,
    };
    let simdi = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let ad = format!("larp-kayit-{}.zip", gecmis::tarih(simdi).replace([':', ' ', '/'], "-"));
    let mut dlg = rfd::FileDialog::new()
        .set_title(t!("Kaydı nereye kaydedeyim?", "Where should I save the save?"))
        .set_file_name(&ad)
        .add_filter("Zip", &["zip"]);
    if let Some(m) = std::env::var_os("USERPROFILE").map(|u| PathBuf::from(u).join("Desktop")).filter(|m| m.is_dir()) {
        dlg = dlg.set_directory(m);
    }
    let Some(mut yol) = dlg.save_file() else { return };
    if yol.extension().is_none() {
        yol.set_extension("zip");
    }
    match kayit::zip_yaz(&saves, &yol) {
        Ok(o) => {
            ui.set_bildirim(t!("Kayıt dışa aktarıldı ({}): {}. Başka bilgisayarda Kayıtlar → \"Zip'ten al…\" ile geri alınır.",
                               "Save exported ({}): {}. On another PC, Saves → \"From zip…\" brings it back.", kayit_ozet_metin(&o), kisalt(&yol)).into());
            let _ = Command::new("explorer").arg(format!("/select,{}", yol.display())).spawn();
        }
        Err(e) => ui.set_bildirim(e.into()),
    }
}

/// Döner: kayıt değiştiyse true.
fn kayit_degistir(ui: &AppWindow, al: impl FnOnce(&std::path::Path) -> Result<(kayit::Ozet, Option<PathBuf>), String>) -> bool {
    let d = durum();
    let dd = d.borrow();
    if dd.oyun_bizde || larp_acik() {
        ui.set_bildirim(t!("Önce oyunu kapat: oyun açıkken kayıt değiştirilemez.", "Close the game first: saves can't be changed while it runs.").into());
        return false;
    }
    let Some(p) = dd.paket.as_ref() else { return false };
    let hedef = kayit_dir(p);
    match al(&hedef) {
        Ok((o, _)) => {
            ui.set_kayit_pencere(false);
            ui.set_kayit_ozet(kayit_ozet_metin(&kayit::ozet(&hedef)).into());
            ui.set_bildirim(t!("Kayıt aktarıldı ({}). Önceki kaydın yedeklendi: Kayıtlar'dan geri alabilirsin.",
                               "Save imported ({}). Your previous save was backed up: you can restore it from Saves.", kayit_ozet_metin(&o)).into());
            true
        }
        Err(e) => {
            ui.set_bildirim(e.into());
            false
        }
    }
}

/// Aynı portun önceki klasöründe kalan Türkçe yama ve modlar şu anki klasöre gelir (yenisinde olana dokunulmaz).
/// Port güncellemesi yeni klasöre kurulur; 10.12'ye kadar VODKA güncellemesi bunları taşımıyordu (0.5.0'da Türkçe
/// yama yoktu). Her paket klasörü için bir kez, yalnız aynı üst klasördeki aynı tür paketlere bakılır (disk taranmaz).
/// Açılışta mod kayıtlarını dosyalarla karşılaştırır, çelişeni düzeltir (modlar::doktor); oyun açıkken dokunmaz.
fn acilis_doktoru(ui: &AppWindow) {
    if larp_acik() {
        return;
    }
    let h = {
        let d = durum();
        let dd = d.borrow();
        modlar::hedef_bul(dd.paket.as_ref(), &dd.ayar)
    };
    let Some(h) = h else { return };
    let mut duzeltilen = modlar::doktor(&h);
    // Türkçe yama: bir kez gerçek Türkçe harflere geç (paket klasörü başına bir işaret)
    if let Some(veri) = ayar::veri_dir() {
        let ad: String = h.bin_dir.display().to_string().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
        let isaret = veri.join("tr-harf").join(ad);
        let _ = std::fs::create_dir_all(veri.join("tr-harf"));
        if yama::turkce_harf_gecisi(&h.bin_dir, &isaret) {
            duzeltilen.push(t!("Türkçe yama artık ğ ş ı İ harflerini gösteriyor (büyük başlıklarda kutu çıkarsa Türkçe sayfasından \"Türkçe harf güvenliği\"ni aç)",
                               "the Turkish patch now shows ğ ş ı İ (if big titles show boxes, turn on \"Türkçe harf güvenliği\" on the Türkçe page)"));
        }
    }
    if duzeltilen.is_empty() {
        return;
    }
    if let Some(dir) = ayar::veri_dir() {
        let simdi = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let satir = format!("{} doktor: {}\n", gecmis::tarih(simdi), duzeltilen.join(" · "));
        let _ = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("doktor.log")).and_then(|mut f| {
            use std::io::Write;
            f.write_all(satir.as_bytes())
        });
    }
    ui.set_bildirim(t!("Rampa kendini denetledi: {}.", "Rampa checked itself: {}.", duzeltilen.join("; ")).into());
    let d = durum();
    modlar_yaz(ui, &d.borrow());
}

fn ayni_port_devral(ui: &AppWindow) {
    // v2: kapalı modların ayar dosyaları da (10.12 eziogg OptiScaler.ini düzeltmesi) her klasörde bir kez daha bakılır
    let Some(liste) = ayar::veri_dir().map(|d| d.join("devralinan-v2.txt")) else { return };
    let Some(simdi) = durum().borrow().paket.as_ref().map(|p| p.dir.clone()) else { return };
    let anahtar = simdi.to_string_lossy().to_lowercase();
    if std::fs::read_to_string(&liste).unwrap_or_default().lines().any(|l| l == anahtar) || larp_acik() {
        return;
    }
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let Some(yeni) = Paket::ac(&simdi) else { return };
        let tur = |p: &Paket| (p.vodka(), p.dilih(), p.gimzzy(), p.sas_cnf());
        let mut kardesler: Vec<(std::time::SystemTime, Paket)> = simdi
            .parent()
            .and_then(|u| std::fs::read_dir(u).ok())
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path() != simdi && e.path().is_dir())
            .filter_map(|e| Paket::ac(&e.path()).map(|p| (e.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH), p)))
            .filter(|(_, p)| tur(p) == tur(&yeni))
            .collect();
        kardesler.sort_by(|a, b| b.0.cmp(&a.0));
        let mut t: Vec<String> = Vec::new();
        for (_, e) in &kardesler {
            for x in larp::eklenti_tasi(e, &yeni, true) {
                if !t.contains(&x) {
                    t.push(x);
                }
            }
        }
        let mut m = std::fs::read_to_string(&liste).unwrap_or_default();
        m.push_str(&anahtar);
        m.push('\n');
        let _ = std::fs::write(&liste, m);
        if t.is_empty() {
            return;
        }
        ana(&z, move |ui| {
            let d = durum();
            modlar_yaz(&ui, &d.borrow());
            yama_yenile(&ui, &d.borrow());
            let m: SharedString = t!("Önceki sürüm klasöründe kalan {} bu sürüme taşındı.", "{} left in the previous version's folder moved to this one.", t.join(", ")).into();
            let z = ui.as_weak();
            slint::Timer::single_shot(Duration::from_millis(4500), move || {
                if let Some(ui) = z.upgrade() {
                    ui.set_bildirim(m);
                }
            });
        });
    });
}

/// v0.6.3'ün tek tık indirmesi yeni bir paket klasörüne geçiyordu; modlar ve Türkçe yama eski pakette kaldı
/// ("mod klasörünü yanlış buluyor"). Bir kerelik: bilgisayardaki diğer larp paketlerinden (en yeni önce) şu
/// ankinde eksik olan modlar ve yama kopyalanır. Eskiler yerinde kalır; yenisinde olana dokunulmaz.
fn eklenti_kurtar(ui: &AppWindow) {
    let Some(isaret) = ayar::veri_dir().map(|d| d.join("eklenti-tasima-0.6.4")) else { return };
    let simdi = match durum().borrow().paket.as_ref() {
        Some(p) => p.dir.clone(),
        None => return,
    };
    if isaret.exists() || larp_acik() {
        return;
    }
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let Some(yeni) = Paket::ac(&simdi) else { return };
        let mut adaylar: Vec<bul::Aday> = bul::adaylar().into_iter().filter(|a| !a.zip && a.yol != simdi).collect();
        adaylar.sort_by_key(|a| std::cmp::Reverse(a.zaman));
        let mut t: Vec<String> = Vec::new();
        for a in &adaylar {
            if let Some(e) = Paket::ac(&a.yol) {
                for x in larp::eklenti_tasi(&e, &yeni, false) {
                    if !t.contains(&x) {
                        t.push(x);
                    }
                }
            }
        }
        let _ = std::fs::write(&isaret, "1");
        if t.is_empty() {
            return;
        }
        ana(&z, move |ui| {
            let d = durum();
            modlar_yaz(&ui, &d.borrow());
            yama_yenile(&ui, &d.borrow());
            // açılıştaki oyun arama / sistem kontrolü mesajı bunu ezmesin: biraz sonra yaz
            let m: SharedString = t!("Eski larp klasöründe kalan {} bu pakete taşındı. Eskisi yerinde duruyor.",
                                     "{} left in an old larp folder moved to this package. The old one is untouched.", t.join(", ")).into();
            let z = ui.as_weak();
            slint::Timer::single_shot(Duration::from_millis(4000), move || {
                if let Some(ui) = z.upgrade() {
                    ui.set_bildirim(m);
                }
            });
        });
    });
}

/// Paket değiştir → "Eski larp sürümü…": en yeni bozuk çıkarsa oyuncu önceki bir sürüme döner. Tür
/// (NVIDIA/AMD) şu anki pakete ya da ekran kartına göre açılır; pencerede değiştirilebilir.
fn eski_surum_ac(ui: &AppWindow, port: i32) {
    ui.set_eski_surum_port(port);
    if port == 4 || port == 5 {
        return eski_port_surum_ac(ui, port);
    }
    let amd = {
        let d = durum();
        let dd = d.borrow();
        let gpu_amd = dd.bilgi.as_ref().map_or(false, |b| sistem::amd_kart_mi(&b.kart, b.nvidia));
        dd.paket.as_ref().filter(|p| !p.gimzzy()).and_then(|p| larp_indir::amd_mi(&p.dir)).unwrap_or(gpu_amd)
    };
    ui.set_paket_secici(false);
    ui.set_eski_surum_amd(amd);
    ui.set_eski_surum_onay(-1);
    ui.set_eski_surum_pencere(true);
    if durum().borrow().eski_tum.is_some() {
        eski_surum_yaz(ui);
        return;
    }
    ui.set_eski_surum_satirlar(model(Vec::new()));
    ui.set_eski_surum_durum(t!("larp sürümleri alınıyor…", "Getting larp releases…").into());
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let r = larp_indir::tum_surumler();
        ana(&z, move |ui| match r {
            Ok(v) => {
                durum().borrow_mut().eski_tum = Some(v);
                eski_surum_yaz(&ui);
                // uçtan uca deneme: RAMPA_TEST_ESKI_SURUM=N liste gelince N. satırı onaysız kurar
                if let Some(n) = std::env::var("RAMPA_TEST_ESKI_SURUM").ok().and_then(|v| v.parse::<usize>().ok()) {
                    eski_surum_kur(&ui, n);
                }
            }
            Err(e) => ui.set_eski_surum_durum(t!("Sürümler alınamadı: {}", "Couldn't get the releases: {}", e).into()),
        });
    });
}

/// larp-dilih / VODKA eski sürümleri: GitHub listesi (15 dk önbellekli), her sürümün o porta uygun dosyası.
fn eski_port_surum_ac(ui: &AppWindow, port: i32) {
    ui.set_paket_secici(false);
    ui.set_eski_surum_onay(-1);
    ui.set_eski_surum_pencere(true);
    ui.set_eski_surum_satirlar(model(Vec::new()));
    ui.set_eski_surum_durum(t!("Sürümler alınıyor…", "Getting releases…").into());
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let r = if port == 5 { indir::surumler(vodka::REPO, "RAMPA_VODKA_BESLEME") } else { indir::surumler(larp_indir::DILIH_REPO, "RAMPA_DILIH_BESLEME") };
        ana(&z, move |ui| {
            if ui.get_eski_surum_port() != port {
                return;
            }
            match r {
                Ok(v) => {
                    let liste: Vec<_> = larp_indir::port_surumleri(&v, port).into_iter().take(8).collect();
                    let mevcut = {
                        let d = durum();
                        let dd = d.borrow();
                        dd.paket.as_ref().filter(|p| if port == 5 { p.vodka() } else { p.dilih() }).map(|p| p.surum())
                    };
                    eski_satirlari_yaz(&ui, liste, mevcut);
                    if let Some(n) = std::env::var("RAMPA_TEST_ESKI_SURUM").ok().and_then(|v| v.parse::<usize>().ok()) {
                        eski_surum_kur(&ui, n);
                    }
                }
                Err(e) => ui.set_eski_surum_durum(t!("Sürümler alınamadı: {}", "Couldn't get the releases: {}", e).into()),
            }
        });
    });
}

/// Eski sürüm penceresinin satırları (en fazla 8): ilk satır "en yeni", kurulu olan işaretli.
fn eski_satirlari_yaz(ui: &AppWindow, liste: Vec<(String, indir::Varlik, String)>, mevcut: Option<String>) {
    let satir: Vec<SurumSatir> = liste
        .iter()
        .enumerate()
        .map(|(i, (tag, v, tarih_iso))| SurumSatir {
            etiket: tag.clone().into(),
            ayrinti: format!("{}  ·  {}", tarih(tarih_iso), mb(v.size)).into(),
            rozet: if i == 0 { t!("en yeni", "newest") } else { String::new() }.into(),
            // paket sürümü "larp-dilih v1.3-playtest-rc4" biçiminde: son sözcük etiketle aynı olmalı
            kurulu: mevcut.as_deref().is_some_and(|m| m.rsplit(' ').next().is_some_and(|s| s.eq_ignore_ascii_case(tag))),
        })
        .collect();
    ui.set_eski_surum_durum(if satir.is_empty() { t!("Bu port için sürüm bulunamadı.", "No releases found for this port.") } else { String::new() }.into());
    durum().borrow_mut().eski_satirlar = liste;
    ui.set_eski_surum_satirlar(model(satir));
}

fn eski_surum_yaz(ui: &AppWindow) {
    let amd = ui.get_eski_surum_amd();
    let d = durum();
    let mut dd = d.borrow_mut();
    let liste: Vec<_> = dd.eski_tum.as_ref().map(|v| larp_indir::liste(v, amd, "FULL")).unwrap_or_default().into_iter().take(8).collect();
    let mevcut = dd.paket.as_ref().filter(|p| !p.gimzzy() && larp_indir::amd_mi(&p.dir).unwrap_or(false) == amd).map(|p| p.surum());
    let satir: Vec<SurumSatir> = liste
        .iter()
        .enumerate()
        .map(|(i, (tag, v, tarih_iso))| SurumSatir {
            etiket: tag.clone().into(),
            ayrinti: format!("{}  ·  {}", tarih(tarih_iso), mb(v.size)).into(),
            rozet: if i == 0 { t!("en yeni", "newest") } else { String::new() }.into(),
            kurulu: mevcut.as_deref().is_some_and(|m| larp_indir::ayni_surum(m, tag)),
        })
        .collect();
    ui.set_eski_surum_durum(if satir.is_empty() { t!("Bu tür için sürüm bulunamadı.", "No releases found for this type.") } else { String::new() }.into());
    dd.eski_satirlar = liste;
    drop(dd);
    ui.set_eski_surum_satirlar(model(satir));
}

fn eski_surum_kur(ui: &AppWindow, i: usize) {
    let Some((tag, v, _)) = durum().borrow().eski_satirlar.get(i).cloned() else { return };
    let amd = ui.get_eski_surum_amd();
    if ui.get_eski_surum_satirlar().row_data(i).is_some_and(|s| s.kurulu) {
        ui.set_bildirim(t!("{tag} zaten kurulu ve seçili.", "{tag} is already installed and selected.").into());
        return;
    }
    if larp_acik() {
        ui.set_bildirim(t!("Önce oyunu kapat.", "Close the game first.").into());
        return;
    }
    if durum().borrow().indiriyor {
        ui.set_bildirim(t!("Bir indirme zaten sürüyor.", "A download is already running.").into());
        return;
    }
    ui.set_eski_surum_pencere(false);
    // Kurulum sihirbazı başka adımda açık kalmışsa eski sürüm indirmesi görünmüyordu (12.12 Discord:
    // eski VODKA sürümü seçilince önceki sayfaya dönüyordu). İndirme akışı ilerleme sayfasını yeniden açar.
    ui.set_kurulum(0);
    match ui.get_eski_surum_port() {
        // en yeni değilse sabitlenir: otomatik port güncellemesi seçilen eski sürümü hemen ezmesin (10.12 Discord:
        // "VODKA 5.0'ı seçiyorum ama 5.1 indiriyor")
        4 => return dilih_paket_indir(ui, Some((tag, v, i != 0))),
        5 => return vodka_paket_indir(ui, Some((tag, v, i != 0))),
        _ => {}
    }
    // en yeni seçildiyse sabitlenmez: Rampa onu güncellemeye devam eder
    larp_paket_indir(ui, amd, Some((tag, v, i != 0)));
}

/// Kayıtlar → Hazır kayıtlar: topluluk kayıtlarının listesi (15 dk önbellekli) iki sütunda.
fn hazir_kayit_ac(ui: &AppWindow) {
    ui.set_kayit_onay(-1);
    ui.set_kayit_hazir(true);
    if !durum().borrow().hazir_liste.is_empty() {
        hazir_satirlar_yaz(ui);
        return;
    }
    ui.set_hazir_hata(false);
    ui.set_hazir_durum(t!("Hazır kayıt listesi alınıyor…", "Fetching the ready-made saves…").into());
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let r = hazir_kayit::liste();
        ana(&z, move |ui| match r {
            Ok(v) => {
                durum().borrow_mut().hazir_liste = v;
                ui.set_hazir_durum("".into());
                hazir_satirlar_yaz(&ui);
                // uçtan uca deneme: RAMPA_TEST_HAZIR_AL=N liste gelince N. kartı onaysız alır
                if let Some(n) = std::env::var("RAMPA_TEST_HAZIR_AL").ok().and_then(|v| v.parse::<usize>().ok()) {
                    hazir_kayit_al(&ui, n);
                }
            }
            Err(e) => {
                ui.set_hazir_hata(true);
                ui.set_hazir_durum(t!("Liste alınamadı: {}", "Couldn't get the list: {}", e).into());
            }
        });
    });
}

fn hazir_satirlar_yaz(ui: &AppWindow) {
    let dir = hazir_kayit::klasor();
    let satir: Vec<KayitSatir> = durum()
        .borrow()
        .hazir_liste
        .iter()
        .take(12)
        .map(|k| KayitSatir {
            ad: k.etiket().into(),
            ayrinti: format!("{}  ·  {}", mb(k.size), if hazir_kayit::inmis_mi(k, &dir) {
                t!("inmiş, hemen kurulur", "downloaded, installs at once")
            } else {
                t!("topluluk kaydı", "community save")
            })
            .into(),
            yedek: false,
        })
        .collect();
    ui.set_hazir_satirlar(model(satir));
}

/// Seçilen hazır kaydı indirir (doğrular), sonra bu paketin kaydı yapar: mevcut kayıt önce yedeklenir,
/// oyuncunun oyun içi ayar profili korunur.
fn hazir_kayit_al(ui: &AppWindow, i: usize) {
    let d = durum();
    let Some(k) = d.borrow().hazir_liste.get(i).cloned() else { return };
    if d.borrow().oyun_bizde || larp_acik() {
        ui.set_bildirim(t!("Önce oyunu kapat: oyun açıkken kayıt değiştirilemez.", "Close the game first: saves can't be changed while it runs.").into());
        return;
    }
    if d.borrow().paket.is_none() || ui.get_hazir_iniyor() >= 0 {
        return;
    }
    ui.set_hazir_iniyor(i as i32);
    ui.set_hazir_yuzde(0);
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let mut son_bildirim = Instant::now();
        let r = hazir_kayit::indir(&k, &hazir_kayit::klasor(), |a, t| {
            if a < t && son_bildirim.elapsed() < Duration::from_millis(100) {
                return;
            }
            son_bildirim = Instant::now();
            let y = (a.saturating_mul(100) / t.max(1)).min(100) as i32;
            ana(&z, move |ui| ui.set_hazir_yuzde(y));
        });
        ana(&z, move |ui| {
            ui.set_hazir_yuzde(100);
            ui.set_hazir_iniyor(-1);
            match r {
                Ok(zip) => {
                    if kayit_degistir(&ui, |h| kayit::hazirdan_al(&zip, h)) {
                        ui.set_kayit_hazir(false);
                        ui.set_bildirim(t!("Hazır kayıt yüklendi: {}. Önceki kaydın yedeklendi (Kayıtlar'dan geri alınır); ses ve kontrol ayarların aynen kaldı.",
                                           "Ready-made save loaded: {}. Your previous save was backed up (restore it from Saves); your sound and control settings stayed as they were.", k.etiket()).into());
                        hazir_satirlar_yaz(&ui);
                    }
                }
                Err(e) => ui.set_bildirim(e.into()),
            }
        });
    });
}

/// Hazır ayar kartları, tahmin, gerekçe, ana ve tüm ayarlar.
/// Ana ekrandaki çözünürlük seçicisi (iki temada): Grafik → Çözünürlük'ün (`ek_cozunurluk`, LARP_RESOLUTION) aynısı,
/// her portta. "Otomatik" konsol profiline göre oyunun kendi çıkış boyutunu söyler (VODKA 0.5.5 başlatıcısındaki gibi).
fn cozunurluk_yaz(ui: &AppWindow, d: &Durum) {
    let Some(e) = secenek::bul("ek_cozunurluk") else { return };
    let simdi = d.ayar.ek.get(e.id).map(String::as_str).unwrap_or("default");
    let oto = if d.ayar.series_x {
        t!("Otomatik (3840×2160 · Series X)", "Automatic (3840×2160 · Series X)")
    } else {
        t!("Otomatik (1920×1080 · Series S)", "Automatic (1920×1080 · Series S)")
    };
    let adlar: Vec<String> = e.degerler.iter().enumerate()
        .map(|(i, v)| if i == 0 { oto.clone() } else if dil::en() { v.2.to_string() } else { v.1.to_string() })
        .collect();
    let i = e.degerler.iter().position(|v| v.0 == simdi).unwrap_or(0);
    let kisa = if i == 0 { t!("Otomatik", "Automatic") } else { adlar[i].split(" (").next().unwrap_or(&adlar[i]).to_string() };
    ui.set_coz_secenekler(model(adlar.into_iter().map(SharedString::from).collect()));
    ui.set_coz_secili(i as i32);
    ui.set_coz_deger(kisa.into());
}

fn grafik_yaz(ui: &AppWindow, d: &Durum) {
    cozunurluk_yaz(ui, d);
    let h = donanim(d);
    let sinir = kare_siniri(d);
    let simdi = onayar_simdi(d);
    let oneri = oneri(d);
    let klasik = simdi.is_none() && d.paket.as_ref().map_or(false, |p| grafik::klasik_mi(&p.ayar_dosyasi(), grafik::Taban::of(p)));
    ui.set_onayar(simdi.map_or(-1, |i| i as i32));
    ui.set_grafik_klasik(klasik);
    let kt = tahmin::klasik_hesapla(&h, d.ayar.series_x, sinir, &d.gecmis);
    ui.set_klasik_fps(fps_metin(&kt).into());
    ui.set_klasik_olculen(kt.olculen);
    let kartlar: Vec<OnayarKart> = (0..grafik::ONAYAR.len())
        .map(|i| {
            let t = tahmin::hesapla(&h, i, d.ayar.series_x, sinir, &d.gecmis);
            let o = &grafik::ONAYAR[i];
            OnayarKart {
                ad: onayar_gorunen(i).into(),
                ozet: if dil::en() { o.ozet_en } else { o.ozet }.into(),
                fps: fps_metin(&t).into(),
                aralik: format!("{:.0}–{:.0} fps", t.alt, t.ust).into(),
                olculen: t.olculen,
                // önerilen: Klasik (hazır ayarlardan hiçbiri)
                oneri: false,
            }
        })
        .collect();
    ui.set_onayarlar(model(kartlar));
    let goster = simdi.unwrap_or(oneri);
    let t = tahmin::hesapla(&h, goster, d.ayar.series_x, sinir, &d.gecmis);
    ui.set_tahmin_fps(match simdi {
        Some(_) => fps_metin(&t),
        None if klasik => fps_metin(&kt),
        None => "—".into(),
    }.into());
    ui.set_tahmin_olculen(match simdi {
        Some(_) => t.olculen,
        None if klasik => kt.olculen,
        None => false,
    });
    ui.set_tahmin_alt(match simdi {
        Some(i) if t.olculen => t!("{} · senin ölçümün ({} oturum)", "{} · your measurement ({} sessions)", onayar_gorunen(i), t.oturum_sayisi),
        Some(i) => t!("{} · yaklaşık {:.0}–{:.0} fps", "{} · about {:.0}–{:.0} fps", onayar_gorunen(i), t.alt, t.ust),
        None if klasik && kt.olculen => t!("Klasik · senin ölçümün ({} oturum)", "Classic · your measurement ({} sessions)", kt.oturum_sayisi),
        None if klasik => t!("Klasik · en kararlı (yaklaşık {:.0}–{:.0} fps)", "Classic · most stable (about {:.0}–{:.0} fps)", kt.alt, kt.ust),
        None => t!("Klasik ya da senin ayarın. Tahmin için bir hazır ayar seç (donanımına uygun: {}).", "Classic or your own settings. Pick a preset for an estimate (fits your hardware: {}).", onayar_gorunen(oneri)),
    }.into());
    ui.set_tahmin_not(t.not.clone().into());
    let g = tahmin::gerekce(&h);
    ui.set_genel_seviye(tahmin::genel_seviye(&g) as i32);
    ui.set_genel_seviye_ad(tahmin::seviye_adi(tahmin::genel_seviye(&g)).to_uppercase().into());
    ui.set_gerekce(model(g.iter().map(|g| GerekceSatir {
        ad: g.ad.clone().into(), deger: g.deger.clone().into(), seviye: g.seviye as i32,
        seviye_ad: tahmin::seviye_adi(g.seviye).to_uppercase().into(), etki: g.etki.clone().into(),
    }).collect()));
    let oneri_ad = onayar_gorunen(oneri);
    ui.set_oneri_ad(if dil::en() { oneri_ad.to_uppercase() } else { oneri_ad.replace('i', "İ").to_uppercase() }.into());

    // ayarlar
    let Some(p) = &d.paket else {
        ui.set_grafik_satirlar(model(vec![]));
        ui.set_grafik_tum(model(vec![]));
        ui.set_grafik_sorun("".into());
        return;
    };
    let dosya = p.ayar_dosyasi();
    let satirlar = grafik::satirlar_exe(&dosya, Some(&p.larp_exe()));
    let sec = baslat::secenekler(&p.dir);
    let kare = kare_hizi(p);
    let vram_satir = GrafikSatir {
        anahtar: "rampa_vram".into(),
        ad: t!("Akış bütçesi (stream_budget)", "Stream budget (stream_budget)").into(),
        aciklama: t!("Doku/model akışına ayrılan bellek (MB), yalnız düşürür. Kart belleği dolup takılıyorsa düşür; doku biraz bulanıklaşır.",
                     "Texture streaming memory (MB); it only lowers it. Lower it if your VRAM fills up.").into(),
        deger: if baslat::butce_etkisiz(&sec.akis_butcesi, d.ayar.series_x) {
            t!("{} · bu konsolda etkisiz", "{} · no effect on this console", baslat::vram_adi(&sec.akis_butcesi))
        } else {
            baslat::vram_adi(&sec.akis_butcesi)
        }.into(),
        farkli: sec.akis_butcesi != "default",
        baslik: false,
    };
    let kare_satir = GrafikSatir {
        anahtar: "rampa_kare".into(),
        ad: t!("Kare sınırı", "Frame-rate cap").into(),
        aciklama: if p.vodka() {
            t!("En fazla kaç fps. Oyunun kendisi 30'da tutar, VODKA'nın başlatıcısı da değiştirmez. Akıcı oyun için 60 seç; laptop ısınıyorsa 40.",
               "The most fps allowed. The game holds 30 by itself and VODKA's launcher leaves it. Pick 60 for smooth play; 40 if your laptop runs hot.")
        } else {
            t!("En fazla kaç fps. 60 bırak; laptop ısınıyorsa 40 ya da 30.", "The most fps allowed. Leave at 60; 40 or 30 if your laptop runs hot.")
        }.into(),
        deger: if kare == "default" { t!("Oyunun kendi · 30 fps", "Game's own · 30 fps") } else { format!("{kare} fps") }.into(),
        farkli: if p.vodka() { kare != "default" } else { kare != "60" },
        baslik: false,
    };
    let satir = |s: &grafik::Satir| GrafikSatir {
        anahtar: s.anahtar.into(),
        ad: s.ad.clone().into(),
        aciklama: s.aciklama.clone().into(),
        deger: grafik::deger_adi(&s.deger).into(),
        farkli: s.deger != "default",
        baslik: false,
    };
    // ekran, ekran kartı ve (Gimzzy'de) paketin kendi seçenekleri
    let ekler: Vec<GrafikSatir> = secenek::gorunen(p)
        .map(|e| {
            let v = secenek::deger(p, &d.ayar, e);
            GrafikSatir {
                anahtar: e.id.into(),
                ad: if dil::en() { e.ad.1 } else { e.ad.0 }.into(),
                aciklama: if dil::en() { e.ac.1 } else { e.ac.0 }.into(),
                deger: secenek::deger_adi(e, &v).into(),
                farkli: v != e.degerler[0].0,
                baslik: false,
            }
        })
        .collect();
    let mut ana = vec![kare_satir.clone(), vram_satir.clone()];
    ana.extend(ekler.iter().cloned());
    for k in grafik::ANA {
        if let Some(s) = satirlar.iter().find(|s| s.anahtar == *k) {
            ana.push(satir(s));
        }
    }
    ui.set_grafik_satirlar(model(ana));
    let mut tum = Vec::new();
    for (gi, (tr, en)) in tablo::GRUPLAR.iter().enumerate() {
        tum.push(GrafikSatir { anahtar: "".into(), ad: if dil::en() { en } else { tr }.to_uppercase().into(), aciklama: "".into(),
                               deger: "".into(), farkli: false, baslik: true });
        if gi == 0 {
            tum.push(kare_satir.clone());
            tum.push(vram_satir.clone());
            tum.extend(ekler.iter().cloned());
        }
        tum.extend(satirlar.iter().filter(|s| s.grup as usize == gi).map(satir));
    }
    ui.set_grafik_tum(model(tum));
    let mut sorun = grafik::tutarlilik_fg(&dosya, kart_turu(d), dlss_fg_destekli(d)).into_iter().map(|s| s.metin).collect::<Vec<_>>().join(" ");
    if p.dilih() {
        if let Some((u, _)) = grafik::dilih_golge(&dosya) {
            if !sorun.is_empty() { sorun.push(' '); }
            sorun.push_str(&u);
        }
    }
    ui.set_grafik_sorun(sorun.into());
    let res_str = d.ayar.ek.get("ek_cozunurluk").map(|s| s.as_str()).unwrap_or("default");
    let mut vram_uy = grafik::vram_uyari(&dosya, d.ayar.series_x, res_str, &sec.isin, vram(d)).unwrap_or_default();
    if p.gimzzy_v4() {
        let aktif_res = if res_str != "default" { res_str.to_string() } else { grafik::deger(&dosya, "resolution") };
        let yuk = aktif_res.split_once('x').and_then(|(_, h)| h.parse::<u32>().ok());
        if yuk.is_some_and(|h| h > 0 && h < 900) {
            let f10_not = t!(
                "Gimzzy V4'te 720p (< 900p) çözünürlükte F10 menüsü ekrana sığmadığı için görünmez. F10 için 1600×900 veya 1920×1080 (+ DLSS/FSR Performans) seç.",
                "On Gimzzy V4, the F10 menu does not fit below 900p and won't render. Pick 1600×900 or 1920×1080 (+ DLSS/FSR Performance) to see F10."
            );
            if !vram_uy.is_empty() {
                vram_uy.push(' ');
            }
            vram_uy.push_str(&f10_not);
        }
    }
    ui.set_grafik_vram_uyari(vram_uy.into());
}

fn istem_adi(s: &str) -> String {
    match s {
        "keys" => t!("Klavye tuşları", "Keyboard keys"),
        "auto" => t!("Otomatik", "Automatic"),
        "xbox" => "Xbox".into(),
        _ => "PlayStation".into(),
    }
}

fn tus_ozet_yaz(ui: &AppWindow, d: &Durum) {
    let a = &d.ayar;
    ui.set_girdi_ozet(if a.kol {
        t!("Oyun kolu", "Controller")
    } else if a.karma {
        t!("Klavye + fare ve kol", "Keyboard + mouse and controller")
    } else {
        t!("Klavye + fare", "Keyboard + mouse")
    }.into());
    ui.set_fare_ozet(if a.kol {
        t!("Oyunda kol tuşları", "Controller prompts in game")
    } else if a.fare_1e1 {
        t!("Fare kamerası 1:1", "1:1 mouse camera")
    } else {
        t!("Fare: çubuk gibi", "Mouse: stick-like")
    }.into());
}

fn varsayilan_mi(d: &Durum) -> bool {
    d.tus == tus::Duzen::default() && !d.ayar.kol && d.ayar.istem == "keys" && d.ayar.fare_1e1
}

fn tus_yaz(ui: &AppWindow, d: &Durum) {
    // Gimzzy ve KeyboardFix: klavyesi Darner'dan (bin/bindings.ini); larp'ın araç ayarları orada yok
    ui.set_paket_bindings(d.paket.as_ref().map_or(false, |p| p.gimzzy() || p.bin().join("bindings.ini").is_file()));
    ui.set_paket_bindings_ad(d.paket.as_ref().map_or("Gimzzy", |p| if p.vodka() { "VODKA" } else if p.dilih() { "larp-dilih" } else if p.sas_cnf() { "SAS-CNF" } else { "Gimzzy" }).into());
    let a = &d.ayar;
    ui.set_kol(a.kol);
    ui.set_karma(a.karma);
    ui.set_istem_metin(istem_adi(&a.istem).into());
    ui.set_fare_1e1(a.fare_1e1);
    let h = format!("{:.2}", d.tus.hassasiyet);
    ui.set_hassasiyet_metin(if dil::en() { h } else { h.replace('.', ",") }.into());
    ui.set_y_ters(d.tus.y_ters);
    ui.set_tekerlek_ters(d.tus.tekerlek_ters);
    // TrueKeys kuruluysa araç kamerasını o yönetir: anahtar truekeys.ini'yi gösterir (oyun açıkken de değişir)
    let tk_arac = tk_oyun_dir(d).and_then(|o| std::fs::read_to_string(truekeys::yol(&o)).ok()).map(|m| truekeys::arac_takip(&m));
    ui.set_arac_ortala(tk_arac.unwrap_or(d.tus.arac_ortala));
    ui.set_klavye_surus(d.tus.klavye_surus);
    let cak = tus::cakisma(&d.tus);
    let satirlar: Vec<TusSatir> = tus::TUSLAR
        .iter()
        .enumerate()
        .map(|(i, t)| TusSatir {
            ad: if dil::en() { t.3 } else { t.2 }.into(),
            tus: tus::gorunen(&d.tus.tuslar[i]).into(),
            cakisma: cak.map_or(false, |(x, y)| x == i || y == i),
        })
        .collect();
    ui.set_tuslar(model(satirlar));
    ui.set_tus_cakisma(cak.is_some());
    ui.set_tus_varsayilan(varsayilan_mi(d));
    tus_ozet_yaz(ui, d);
    tk_yaz(ui, d);
}

/// TrueKeys kuruluysa oyun klasörü (truekeys.ini orada).
fn tk_oyun_dir(d: &Durum) -> Option<PathBuf> {
    let o = d.paket.as_ref()?.oyun_dir()?;
    (modlar::truekeys_aktif(&o) && truekeys::yol(&o).is_file()).then_some(o)
}

fn tk_yaz(ui: &AppWindow, d: &Durum) {
    let Some(o) = tk_oyun_dir(d) else {
        ui.set_tk_var(false);
        return;
    };
    let metin = std::fs::read_to_string(truekeys::yol(&o)).unwrap_or_default();
    let tuslar = truekeys::oku(&metin);
    let cak = truekeys::cakismalar(&tuslar);
    let en = dil::en();
    let mut sayac = [0i32; 3];
    let toplam: Vec<i32> = (0..3).map(|k| truekeys::BAGLAR.iter().filter(|b| b.sekme == k).count() as i32).collect();
    let satirlar: Vec<TkSatir> = truekeys::BAGLAR
        .iter()
        .enumerate()
        .map(|(i, b)| {
            let k = b.sekme as usize;
            let n = sayac[k];
            sayac[k] += 1;
            let yari = (toplam[k] + 1) / 2;
            TkSatir {
                ad: if en { b.en } else { b.tr }.into(),
                tus: tuslar[i].as_deref().map_or("—".into(), truekeys::gorunen).into(),
                cakisma: cak[i],
                native: b.native(),
                eksik: tuslar[i].is_none(),
                sekme: b.sekme,
                sut: if n < yari { 0 } else { 1 },
                sira: if n < yari { n } else { n - yari },
            }
        })
        .collect();
    let tus = |isaret: &str| {
        truekeys::BAGLAR
            .iter()
            .position(|b| b.isaret == isaret)
            .and_then(|i| tuslar[i].as_deref())
            .map_or("—".to_string(), truekeys::gorunen)
    };
    let numpad = ["@PITCH_UP", "@PITCH_DOWN"].iter().any(|a| tus(a).starts_with("Num"));
    let bilgi = match ui.get_tk_sekme() {
        0 => t!(
            "TrueKeys açıkken oyundaki klavye ve fareyi bu dosya belirler (soldaki larp tuşları değil).",
            "With TrueKeys on, this file decides the keyboard and mouse in game (not the larp keys on the left)."
        ),
        1 => t!(
            "Gaz, basınç göstergesine göre basar: araç sürünürse {} tuşuna dokun, fareyi yukarı it. Q radyo menüsünü açar.",
            "The throttle follows the pressure meter: if the car crawls, tap {} and move the mouse up. Q opens the radio menu.",
            "Alt"
        ),
        _ => {
            let temel = t!(
                "Yükselmek: {} ile hız al, {} ile burnu kaldır. Alçalmak: {} ile burnu indir, {} ile gazı azalt.",
                "Climb: build speed with {}, raise the nose with {}. Descend: lower the nose with {}, ease off with {}.",
                tus("VEH_FLY_THROTTLE_UP"),
                tus("@PITCH_UP"),
                tus("@PITCH_DOWN"),
                tus("VEH_BRAKE")
            );
            if numpad {
                temel
                    + &t!(
                        " Numpad tuşları NumLock açıkken çalışır; numpad'in yoksa burada başka tuşa ata.",
                        " Numpad keys need NumLock on; no numpad? Assign other keys here."
                    )
            } else {
                temel
            }
        }
    };
    ui.set_tk_bilgi(bilgi.into());
    ui.set_tk_satirlar(model(satirlar));
    ui.set_tk_var(true);
}

/// `i`. TrueKeys satırına `ad` tuşunu yazar ve mesajı gösterir.
fn tk_uygula(ui: &AppWindow, d: &Durum, i: usize, ad: &str) {
    let Some(o) = tk_oyun_dir(d) else { return };
    let b = &truekeys::BAGLAR[i];
    if b.native() && larp_acik() {
        ui.set_tk_mesaj(t!("Bu tuş oyunun kendi listesinde: oyunu kapatınca değiştir.", "This key is in the game's own list: change it with the game closed.").into());
        ui.set_tk_mesaj_hata(true);
        return;
    }
    let sonuc = std::fs::read_to_string(truekeys::yol(&o))
        .map_err(|e| e.to_string())
        .and_then(|m| truekeys::degistir(&m, i, ad))
        .and_then(|y| truekeys::yaz(&o, &y).map_err(|e| e.to_string()));
    match sonuc {
        Err(e) => {
            ui.set_tk_mesaj(t!("Yazılamadı: {e}", "Could not write: {e}").into());
            ui.set_tk_mesaj_hata(true);
        }
        Ok(()) => {
            let metin = std::fs::read_to_string(truekeys::yol(&o)).unwrap_or_default();
            let tuslar = truekeys::oku(&metin);
            let cak = truekeys::cakismalar(&tuslar);
            let ad_ = |x: usize| if dil::en() { truekeys::BAGLAR[x].en } else { truekeys::BAGLAR[x].tr };
            if let Some(j) = (0..cak.len()).find(|&j| j != i && cak[j] && tuslar[j] == tuslar[i]) {
                ui.set_tk_mesaj(t!("Dikkat: \"{}\" ile \"{}\" aynı tuşta.", "Note: \"{}\" and \"{}\" share a key.", ad_(i), ad_(j)).into());
                ui.set_tk_mesaj_hata(true);
            } else {
                ui.set_tk_mesaj(
                    if larp_acik() {
                        t!("Kaydedildi: \"{}\" artık {}. Oyunda bir saniye içinde geçer.", "Saved: \"{}\" is now {}. It applies in game within a second.", ad_(i), truekeys::gorunen(ad))
                    } else {
                        t!("Kaydedildi: \"{}\" artık {}.", "Saved: \"{}\" is now {}.", ad_(i), truekeys::gorunen(ad))
                    }
                    .into(),
                );
                ui.set_tk_mesaj_hata(false);
            }
        }
    }
    tk_yaz(ui, d);
}

fn rapor_yaz(ui: &AppWindow, d: &Durum) {
    // yalnız açık dünyada ölçülmüş oturumlar: menü ve iç mekân ağırlıklı eski kayıtlar 60 fps'e yakın görünür,
    // build karşılaştırmasını bozar
    let olcum: Vec<&gecmis::Kayit> = d.gecmis.iter().filter(|k| gecmis::olcum_mu(k)).collect();
    let satirlar: Vec<OturumSatir> = olcum
        .iter()
        .rev()
        .map(|k| OturumSatir {
            tarih: gecmis::tarih(k.zaman).into(),
            sure: t!("{} dk", "{} min", k.dakika).into(),
            fps: k.ort_fps,
            donma: k.donma as i32,
            ayar: kayitli_onayar(&k.onayar).into(),
            konsol: if k.series_x { "Series X" } else { "Series S" }.into(),
            build: if k.larp.is_empty() { "?".into() } else { k.larp.clone().into() },
        })
        .collect();
    ui.set_oturumlar(model(satirlar));
    // port karşılaştırması (Rapor > Portları karşılaştır)
    let konsol = match ui.get_kars_konsol() { 1 => Some(false), 2 => Some(true), _ => None };
    let portlar = gecmis::karsilastir(&d.gecmis, konsol, ui.get_kars_son().max(1) as usize);
    let en = portlar.iter().map(|p| p.ort).fold(0.0f32, f32::max);
    ui.set_rapor_port_olcek(((en / 10.0).ceil() * 10.0).max(30.0));
    ui.set_rapor_portlar(model(portlar.into_iter().map(|p| PortSatir { ad: p.larp.into(), ort: p.ort, dusuk: p.dusuk, oturum: p.oturum as i32 }).collect()));
    if olcum.is_empty() {
        ui.set_rapor_ozet("".into());
    } else {
        let dk: u32 = olcum.iter().map(|k| k.dakika).sum();
        let fps = olcum.iter().map(|k| k.ort_fps * k.dakika as f32).sum::<f32>() / dk.max(1) as f32;
        let sure = if dk < 60 { t!("{} dk", "{} min", dk) } else { t!("{} sa {} dk", "{} h {} min", dk / 60, dk % 60) };
        ui.set_rapor_ozet(t!("{} oturum · açık dünyada {} · ort. {:.0} fps", "{} sessions · {} in the open world · avg {:.0} fps",
                             olcum.len(), sure, fps).into());
    }
    ui.set_son_cikis(d.son_cikis.clone().into());
    port_onerisi_yaz(ui, d);
    teshis_yaz(ui, d);
}

/// Port seçme penceresinin indirme kartları için her portun son sürümü (kart no, etiket, yayın zamanı); gunc_denetle doldurur.
static PORT_SON_SURUM: std::sync::Mutex<Vec<(usize, String, i64)>> = std::sync::Mutex::new(Vec::new());

/// Kartına uygun portlar (port seçme penceresinin kart sırası: 0 larp, 1 larp-amd, 2 Gimzzy, 3 SAS-CNF, 4 larp-dilih, 5 VODKA)
fn kart_onerileri(b: &SistemBilgi) -> Vec<usize> {
    if b.kart.is_empty() {
        return Vec::new();
    }
    let k = b.kart.to_ascii_uppercase();
    if sistem::amd_kart_mi(&b.kart, b.nvidia) {
        vec![1, 3]
    } else if k.contains("INTEL") || k.contains(" ARC") {
        vec![0]
    } else if grafik::kart_turu(&b.kart) == grafik::Kart::RtxYeni {
        vec![0, 4]
    } else {
        vec![4, 5]
    }
}

/// Port seçme penceresi açılırken: kartların sürüm / yeni / uygun / kurulu / PortWatch bilgisi.
fn port_kart_bilgi(adaylar: &[bul::Aday], simdiki: Option<&std::path::Path>, pw: Option<&portwatch::Topluluk>, b: Option<&SistemBilgi>) -> Vec<PortKartBilgi> {
    let simdi = haber::simdi();
    let son = PORT_SON_SURUM.lock().map(|k| k.clone()).unwrap_or_default();
    let oneri = b.map(kart_onerileri).unwrap_or_default();
    let pws = pw.map(portwatch::satirlar).unwrap_or_default();
    let ad = |y: &std::path::Path| y.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let kurulu: Vec<usize> = adaylar.iter().filter(|a| !a.zip).map(|a| ad(&a.yol)).chain(simdiki.map(ad))
        .filter_map(|n| haber::kart_no(&n)).collect();
    (0..6).map(|i| {
        let (surum, yeni) = son.iter().find(|(n, _, _)| *n == i)
            .map_or((String::new(), false), |(_, t, z)| (t.clone(), *z > 0 && simdi - z <= haber::OMUR));
        let p = pws.iter().find(|s| haber::pw_kart_no(s) == Some(i));
        PortKartBilgi {
            surum: surum.into(), yeni, oneri: oneri.contains(&i), kurulu: kurulu.contains(&i),
            puan: p.map_or(0.0, |p| p.puan), fps: p.map_or(0.0, |p| p.fps),
        }
    }).collect()
}

/// Son haberler'in canlı satırları (haber.rs): öteki portların sürümleri + PortWatch değişimleri. None = o kısım aynı kalır.
fn haber_ek_yaz(ui: &AppWindow, port: Option<Vec<haber::Ek>>, pw: Option<Vec<haber::Ek>>) {
    use std::sync::Mutex;
    static SON: Mutex<(Vec<haber::Ek>, Vec<haber::Ek>)> = Mutex::new((Vec::new(), Vec::new()));
    let Ok(mut k) = SON.lock() else { return };
    if let Some(p) = port {
        k.0 = p;
    }
    if let Some(p) = pw {
        k.1 = p;
    }
    // en yeni üstte, en çok 6 satır (kart taşmasın)
    let mut hepsi: Vec<&haber::Ek> = k.0.iter().chain(k.1.iter()).collect();
    hepsi.sort_by(|a, b| b.zaman.cmp(&a.zaman));
    hepsi.truncate(6);
    let v: Vec<HaberEk> = hepsi.into_iter().map(|e| HaberEk {
        kaynak: e.kaynak.clone().into(), tur: e.tur, baslik: e.baslik.clone().into(), alt: e.alt.clone().into(),
        eylem: e.eylem.clone().into(), eylem_id: e.eylem_id.clone().into(),
    }).collect();
    ui.set_haber_ekler(model(v));
}

/// Rapor > Port durumu: PortWatch VI'nin canlı takibi (sayfa ilk açıldığında bir kez, arka planda; 15 dk önbellek).
fn portwatch_yukle(ui: &AppWindow) {
    // 10.12 Yiğit: "burda otomatik güncellenmiyor". Eskiden oturum başına bir kez çekiliyordu; uygulama saatlerce
    // açık kalınca sıralama donuyordu. Şimdi: sekme her açıldığında 10 dk'dan eskiyse yeniden çekilir, ilk açılıştan
    // sonra da 10 dk'da bir arka planda yenilenir (site ~15 dk'da bir yazıyor; disk önbelleği 15 dk).
    use std::sync::atomic::{AtomicBool, AtomicU64};
    static CEKILIYOR: AtomicBool = AtomicBool::new(false);
    static SON: AtomicU64 = AtomicU64::new(0);
    thread_local! { static SAAT: slint::Timer = slint::Timer::default(); }
    let simdi = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    if SON.load(Ordering::Relaxed) + 600 > simdi || CEKILIYOR.swap(true, Ordering::Relaxed) {
        return;
    }
    SAAT.with(|s| {
        if !s.running() {
            let z = ui.as_weak();
            s.start(slint::TimerMode::Repeated, Duration::from_secs(600), move || {
                if let Some(ui) = z.upgrade() {
                    portwatch_yukle(&ui);
                }
            });
        }
    });
    if SON.load(Ordering::Relaxed) == 0 {
        ui.set_pw_durum(t!("PortWatch VI'den port durumu alınıyor…", "Fetching port status from PortWatch VI…").into());
    }
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let r = portwatch::getir();
        CEKILIYOR.store(false, Ordering::Relaxed);
        if r.is_ok() {
            let simdi = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            SON.store(simdi, Ordering::Relaxed);
        }
        ana(&z, move |ui| match r {
            Ok(t) => {
                let s = portwatch::satirlar(&t);
                let oynanir = s.iter().filter(|x| x.asama >= 4).count();
                ui.set_pw_durum(t!("{} port · {} tanesi oynanabilir · oyuncu testlerinden, {} güncellendi",
                                   "{} ports · {} playable · from player tests, updated {}", s.len(), oynanir, portwatch::zaman(&t.updated)).into());
                ui.set_pw_satirlar(model(s.into_iter().map(|x| PwSatir {
                    ad: x.ad.into(), repo: x.repo.into(), asama: x.asama, puan: x.puan, fps: x.fps, test: x.test,
                    gpu: x.gpu.into(), ozet: x.ozet.into(),
                }).collect()));
            }
            Err(e) => {
                ui.set_pw_durum(t!("PortWatch VI'ye ulaşılamadı: {}", "Couldn't reach PortWatch VI: {}", e).into());
            }
        });
    });
}

/// Kartına göre önerilen portlar (Rampa'nın desteklediklerinden): en az iki portta ölçümün varsa senin ölçümün,
/// yoksa kart türü.
fn port_onerisi_yaz(ui: &AppWindow, d: &Durum) {
    let olcum: Vec<gecmis::PortSonuc> = gecmis::karsilastir(&d.gecmis, None, 5).into_iter().filter(|p| p.oturum >= 2).collect();
    let b = d.bilgi.clone().unwrap_or_default();
    let (baslik, v): (String, Vec<(String, String)>) = if olcum.len() >= 2 {
        (t!("Sende en hızlı", "Fastest for you"),
         olcum.iter().take(3).map(|p| (p.larp.clone(), t!("açık dünyada ort. {:.0} fps ({} oturum)", "avg {:.0} fps in the open world ({} sessions)", p.ort, p.oturum))).collect())
    } else if b.kart.is_empty() {
        (String::new(), Vec::new())
    } else {
        let kart = grafik::kart_turu(&b.kart);
        let k = b.kart.to_ascii_uppercase();
        let v = if sistem::amd_kart_mi(&b.kart, b.nvidia) {
            vec![("larp-amd".to_string(), t!("larp'ın AMD sürümü: FSR 4 / 3.1 ve FSR kare üretimi", "larp's AMD build: FSR 4 / 3.1 and FSR frame generation")),
                 ("SAS-CNF".to_string(), t!("AMD ve NVIDIA'da çalışan CNF portu", "a CNF port that runs on AMD and NVIDIA"))]
        } else if k.contains("INTEL") || k.contains(" ARC") {
            vec![("larp (Intel Arc)".to_string(), t!("larp'ın Intel Arc test sürümü", "larp's Intel Arc test build"))]
        } else if kart == grafik::Kart::RtxYeni {
            vec![("larp".to_string(), t!("RTX 40/50'de yerleşik DLSS ve kare üretimi (6x'e kadar), ek mod gerekmez", "built-in DLSS and frame generation (up to 6x) on RTX 40/50, no extra mod needed")),
                 ("larp-dilih".to_string(), t!("dilih düzeltmeleri ve kendi başlatıcı ayarları", "dilih's fixes and its own launcher settings"))]
        } else {
            vec![("larp-dilih".to_string(), t!("eziogg paketiyle 6x'e kadar kare üretimi (RTX 20/30)", "up to 6x frame generation with the eziogg bundle (RTX 20/30)")),
                 ("VODKA".to_string(), t!("kendi kare üretimi ve HDR10 ayarlarıyla", "with its own frame generation and HDR10 settings"))]
        };
        let kisa = b.kart.replace("NVIDIA GeForce ", "").replace("AMD Radeon ", "").replace(" Laptop GPU", "").replace(" GPU", "");
        let v = v.into_iter().map(|(a, n)| (a, format!("{kisa}: {n}"))).collect();
        (t!("Kartına uygun", "Fits your GPU"), v)
    };
    if v.is_empty() {
        ui.set_port_oneri("".into());
        return;
    }
    let adlar: Vec<&str> = v.iter().map(|(a, _)| a.as_str()).collect();
    ui.set_port_oneri(format!("{baslik}: {}", adlar.join(" · ")).into());
    ui.set_port_oneri_neden(v[0].1.clone().into());
}

fn teshis_yaz(ui: &AppWindow, d: &Durum) {
    let o = d.paket.as_ref().map(|p| rapor::oku(&p.log_dir())).unwrap_or_default();
    let b = d.bilgi.clone().unwrap_or_default();
    let agir = onayar_simdi(d).map_or(false, |i| i > oneri(d));
    let bil = takilma::Bilgisayar {
        ram_toplam: if b.ram_toplam > 0 { b.ram_toplam } else { 16 << 30 },
        nvidia: b.nvidia,
        heap_ayarli: b.heap,
        onbellek: sistem::gb(b.onbellek),
        agir_ayar: agir,
        ssd: b.ssd,
    };
    let n = takilma::teshis(&o, &d.ornek, &bil);
    ui.set_teshis(model(n.into_iter().map(|n| NedenSatir {
        onem: n.onem as i32,
        baslik: n.baslik.into(),
        aciklama: n.aciklama.into(),
        tus: n.eylem.as_ref().map(|e| e.0.clone()).unwrap_or_default().into(),
        tus_id: n.eylem.map(|e| e.1).unwrap_or_default().into(),
    }).collect()));
}

fn sistem_yaz(ui: &AppWindow, d: &Durum) {
    let Some(b) = &d.bilgi else { return };
    let ram_deger = match b.sanal_gb {
        Some(sg) => {
            let sf = format!("{sg:.1} GB").replace('.', if dil::en() { "." } else { "," });
            t!("{} · sanal {}", "{} · page file {}", sistem::gb(b.ram_toplam), sf)
        }
        None => sistem::gb(b.ram_toplam),
    };
    let kart_deger = if b.kart.is_empty() {
        "?".into()
    } else {
        let k = b.kart.replace("NVIDIA GeForce ", "").replace(" Laptop GPU", " Laptop");
        let mut parcalar = vec![k];
        if b.vram_gb > 0.0 {
            parcalar.push(format!("{:.0} GB", b.vram_gb));
        }
        if !b.surucu.is_empty() {
            parcalar.push(t!("sürücü {}", "driver {}", b.surucu));
        }
        parcalar.join(" · ")
    };
    let mut v = vec![
        Bilgi_ { ad: t!("İşlemci", "CPU"), deger: format!("{} · {}{}", b.islemci.replace("(R)", "").replace("(TM)", ""), t!("{} iş parçacığı", "{} threads", b.is_parcacigi), if b.avx2 { " · AVX2" } else { "" }) },
        Bilgi_ { ad: "RAM".into(), deger: ram_deger },
        Bilgi_ { ad: t!("Ekran kartı", "Graphics card"), deger: kart_deger },
    ];
    if let Some(x) = b.disk_bos {
        v.push(Bilgi_ { ad: t!("larp'ın diski", "larp's disk"), deger: t!("{} boş", "{} free", sistem::gb(x)) });
    }
    ui.set_donanim(model(v.into_iter().map(|b| Bilgi { ad: b.ad.into(), deger: b.deger.into() }).collect()));
    let k = tahmin::karar(&donanim(d), kare_siniri(d), &d.gecmis);
    ui.set_karar_seviye(k.seviye as i32);
    ui.set_karar_baslik(k.baslik.into());
    ui.set_karar_metin(k.metin.into());
    perf_yaz(ui, d);
}

/// Sistem > Performans kartı: açık dünyada ölçülen son oturumlar (aynı port), son oturumun ortalaması ve en kötü
/// %5'i, son 5 oturumun önceki 5'e göre değişimi. Tek tık optimize ya da ayar değişikliğinin etkisi burada görünür.
fn perf_yaz(ui: &AppWindow, d: &Durum) {
    let olcum: Vec<&gecmis::Kayit> = d.gecmis.iter().filter(|k| gecmis::olcum_mu(k)).collect();
    let Some(son) = olcum.last() else {
        ui.set_perf_ort(model(vec![]));
        ui.set_perf_dusuk(model(vec![]));
        ui.set_perf_son("".into());
        return;
    };
    let ayni: Vec<&gecmis::Kayit> = olcum.iter().copied().filter(|k| k.larp == son.larp && k.series_x == son.series_x).collect();
    let pencere: Vec<&gecmis::Kayit> = ayni.iter().rev().take(14).rev().copied().collect();
    let virgul = |f: f32| format!("{f:.1}").replace('.', if dil::en() { "." } else { "," });
    ui.set_perf_ort(model(pencere.iter().map(|k| k.ort_fps).collect()));
    ui.set_perf_dusuk(model(pencere.iter().map(|k| k.dusuk_fps).collect()));
    ui.set_perf_tepe(pencere.iter().map(|k| k.ort_fps).fold(1.0f32, f32::max) * 1.15);
    ui.set_perf_son(virgul(son.ort_fps).into());
    let mut alt = Vec::new();
    if son.dusuk_fps > 0.0 {
        alt.push(t!("en kötü %5: {}", "worst 5%: {}", virgul(son.dusuk_fps)));
    }
    if son.fg >= 2.0 {
        alt.push(t!("FG {:.0}x ile ekranda ~{:.0}", "~{1:.0} on screen with {0:.0}x FG", son.fg, son.ort_fps * son.fg));
    }
    alt.push(if son.donma == 1 { t!("1 donma", "1 freeze") } else { t!("{} donma", "{} freezes", son.donma) });
    ui.set_perf_alt(alt.join(" · ").into());
    let konsol = if son.series_x { "Series X" } else { "Series S" };
    ui.set_perf_etiket(format!("{} · {} · {}", son.larp, konsol, kayitli_onayar(&son.onayar)).into());
    let ort = |v: &[&gecmis::Kayit]| v.iter().map(|k| k.ort_fps).sum::<f32>() / v.len().max(1) as f32;
    let n = ayni.len();
    if n >= 4 {
        let k = (n / 2).min(5);
        let yeni = ort(&ayni[n - k..]);
        let eski = ort(&ayni[n - 2 * k..n - k]);
        let fark = yeni - eski;
        ui.set_perf_trend_renk(if fark > 0.4 { 1 } else if fark < -0.4 { 2 } else { 0 });
        ui.set_perf_trend(t!("Son {} oyun {} fps · önceki {}: {} ({}{})", "Last {} games {} fps · previous {}: {} ({}{})",
            k, virgul(yeni), k, virgul(eski), if fark >= 0.0 { "+" } else { "" }, virgul(fark)).into());
    } else {
        ui.set_perf_trend_renk(0);
        ui.set_perf_trend(t!("{} ölçüm var; birkaç oyun daha oynayınca değişimi gösteririm.", "{} measurements; after a few more games the change shows here.", n).into());
    }
}

struct Bilgi_ {
    ad: String,
    deger: String,
}

fn ram_yaz(ui: &AppWindow) {
    let (liste, bos, top) = takilma::ram_yiyenler(5);
    ui.set_ram_yiyenler(model(liste.iter().map(|r| Bilgi { ad: r.ad.clone().into(), deger: sistem::gb(r.bayt).into() }).collect()));
    ui.set_ram_eylem(model(liste.iter().map(|r| SharedString::from(if r.kapatilabilir { r.exe.as_str() } else { "" })).collect()));
    ui.set_ram_ozet(t!("{} boş / {}", "{} free / {}", sistem::gb(bos), sistem::gb(top)).into());
}

fn yardim_yaz(ui: &AppWindow, d: &Durum) {
    let b = d.bilgi.clone().unwrap_or_default();
    let mut v: Vec<Soru> = Vec::new();
    let mut ekle = |soru: String, cevap: String, durum: i32, bulgu: String, tus: String, id: &str| {
        v.push(Soru { soru: soru.into(), cevap: cevap.into(), durum, bulgu: bulgu.into(), tus: tus.into(), tus_id: id.into() });
    };
    let p = d.paket.as_ref();
    let dosya = p.map(|p| p.ayar_dosyasi());
    // 1. kare üretimi
    let sorun = dosya.as_ref().map(|f| grafik::tutarlilik_fg(f, kart_turu(d), dlss_fg_destekli(d))).unwrap_or_default();
    let fg = dosya.as_ref().map(|f| grafik::deger(f, "frame_generation")).unwrap_or_default();
    ekle(t!("Kare üretimini açtım, oyunda çalışmıyor", "I turned on frame generation but it doesn't work"),
         t!("Kare üretimi yalnız ölçekleyici (DLSS ya da FSR) açıkken çalışır. DLSS kare üretimi de yalnız RTX 40/50'de; RTX 30 ve öncesinde, AMD'de FSR seçilmeli. Rampa hazır ayarlarda bunları birlikte ayarlar ve oyunu başlatmadan önce uyumsuzluğu kendisi düzeltir.",
            "Frame generation only works with an upscaler (DLSS or FSR) on. DLSS frame generation only works on RTX 40/50; on RTX 30 and older and on AMD pick FSR. Rampa sets these together in presets and fixes mismatches itself before starting the game."),
         if sorun.is_empty() { 0 } else { 2 },
         if !sorun.is_empty() { t!("uyumsuz ayar bulundu", "mismatch found") } else if fg == "off" || fg == "default" { t!("kare üretimi kapalı", "frame generation off") } else { t!("ayarlar uyumlu", "settings match") },
         if sorun.is_empty() { "".into() } else { t!("Düzelt", "Fix") }, "duzelt");
    // 2. takılma
    let o = p.map(|p| rapor::oku(&p.log_dir())).unwrap_or_default();
    let ram_az = b.ram_gb > 0.0 && b.ram_gb < 30.0;
    ekle(t!("Oyun takılıyor, ara ara donuyor", "The game stutters and freezes now and then"),
         t!("İlk saatlerde donmaların çoğu shader hazırlanmasından olur ve oynadıkça azalır. Sürekliyse sebep genelde RAM'dir: bu port 32 GB'ta rahat. Rapor sayfasındaki \"Neden takıldı?\" kartı son oturumundaki her donmanın nedenini gösterir.",
            "Early on most freezes come from shader preparation and fade as you play. If they continue, RAM is the usual cause: this port is comfortable with 32 GB. The \"Why did it stutter?\" card on the Report page explains each freeze of your last session."),
         if o.donma > 0 && ram_az { 2 } else if o.donma > 0 || ram_az { 1 } else { 0 },
         if o.var { t!("son oturum: {} donma", "last session: {} freezes", o.donma) } else if ram_az { t!("{:.0} GB RAM", "{:.0} GB RAM", b.ram_gb) } else { t!("ölçüm yok", "no data") },
         t!("Nedenini göster", "Show why"), "sayfa:5");
    // 3. fps düşük
    let simdi = onayar_simdi(d);
    let agir = simdi.map_or(false, |i| i > oneri(d));
    ekle(t!("FPS'im düşük", "My fps is low"),
         t!("Bu oyun işlemciye ve RAM'e çok yüklenir; ekran kartı ayarı tek başına yetmez. Tek tık optimize güç modunu yükseltir, shader belleğini ayarlar ve bilgisayarına uyan hazır ayarı seçer. Laptop'ta şarja tak, monitörü ekran kartının çıkışına (çoğunlukla HDMI) bağla.",
            "This game leans on the CPU and RAM; graphics settings alone aren't enough. One-click optimize raises the power mode, sets shader memory and picks the preset that fits your PC. On a laptop, plug in and connect the monitor to the graphics card's output (usually HDMI)."),
         if b.intel_monitor || agir { 2 } else { 0 },
         if b.intel_monitor { t!("monitör Intel'e bağlı", "monitor on Intel") } else if agir { t!("ayar bilgisayarına ağır", "preset too heavy") } else { t!("ayar uygun", "preset fits") },
         t!("Tek tıkla optimize et", "One-click optimize"), "optimize");
    // 4. oyunda klavye tuşları
    let klavye = d.ayar.istem == "keys" || d.ayar.kol;
    ekle(t!("Oyunda kol tuşları görünüyor, klavye istiyorum", "The game shows controller buttons, I want keys"),
         t!("Görevlerde çıkan tuş resimlerini larp seçer. Rampa klavye kullanana klavye tuşlarını gösterir; Tuşlar sayfasından Xbox ya da PlayStation da seçebilirsin. Değişiklik oyunu yeniden açınca görünür.",
            "larp picks the button pictures in missions. Rampa shows keyboard keys to keyboard players; you can also choose Xbox or PlayStation on the Controls page. Changes show after restarting the game."),
         if klavye { 0 } else { 1 },
         istem_adi(&d.ayar.istem),
         if klavye { "".into() } else { t!("Klavye tuşlarını göster", "Show keyboard keys") }, "istem:keys");
    // 5. fare
    ekle(t!("Fare çok hızlı / yavaş ya da ters", "The mouse is too fast / slow or inverted"),
         t!("Tuşlar sayfasında fare hassasiyeti (oyunda [ ve ] ile de), fareyi ters çevirme ve 1:1 fare kamerası var. 1:1 açıkken fare kamerayı doğrudan çevirir; kapalıysa analog çubuk gibi davranır.",
            "The Controls page has mouse sensitivity (also [ and ] in game), invert and the 1:1 mouse camera. With 1:1 on the mouse turns the camera directly; off, it behaves like an analog stick."),
         0, t!("hassasiyet {:.2}", "sensitivity {:.2}", d.tus.hassasiyet), t!("Tuşlar'a git", "Go to Controls"), "sayfa:3");
    // 6. Türkçe (yalnız Türkçe arayüzde: yabancı oyuncu için Türkçe yama sorusu gürültü)
    if !dil::en() {
    let y = p.map(|p| yama::durum(&p.bin()));
    let (yd, yb) = match y.as_ref() {
        Some(y) if y.kurulu && matches!(y.calisma, yama::Calisma::Calisti) => (0, t!("çalışıyor", "working")),
        Some(y) if y.kurulu && matches!(y.calisma, yama::Calisma::SurumUyusmadi) => (2, t!("oyun sürümü uymuyor", "game version mismatch")),
        Some(y) if y.kurulu && !y.acik => (1, t!("yama kapalı", "patch off")),
        Some(y) if y.kurulu => (1, t!("kurulu, henüz denenmedi", "installed, not tried yet")),
        _ => (1, t!("kurulu değil", "not installed")),
    };
    ekle(t!("Oyun Türkçe olmadı", "The game isn't in Turkish"),
         t!("Türkçe sayfasından yamayı tek tuşla kur. Oyunu bir kez açınca yamanın çalışıp çalışmadığı orada yazar. \"Oyun sürümü uymuyor\" diyorsa yama senin oyun sürümün için değildir; yamanın sayfasında yeni sürümü bekle.",
            "Install the patch with one button on the Turkish page. After you start the game once, it shows whether the patch worked. If it says \"game version mismatch\", the patch isn't made for your game version; wait for a new patch release."),
         yd, yb, t!("Türkçe'ye git", "Go to Turkish"), "sayfa:4");
    }
    // 7. açılmıyor / çöküyor
    let eksik = eksik_adim(d);
    let heap_yok = b.nvidia && b.heap == Some(false);
    ekle(t!("Oyun açılmıyor ya da çöküyor", "The game won't start or crashes"),
         t!("NVIDIA kartlarda shader belleği 1024 MB değilse oyun takılır ve çöker; Rampa bunu tek tuşla ayarlar (Windows bir kez izin sorar). Çökme sürerse Rapor sayfasında son kapanışın nedeni yazar ve oradan hata paketi hazırlayabilirsin.",
            "On NVIDIA cards, if shader memory isn't 1024 MB the game stutters and crashes; Rampa sets it with one button (Windows asks once). If crashes continue, the Report page shows why the game last closed and lets you make a bug report."),
         if eksik != 0 || heap_yok { 2 } else if !d.son_cikis.is_empty() { 1 } else { 0 },
         if eksik == 1 { t!("larp seçilmedi", "larp not chosen") } else if eksik == 2 { t!("oyun klasörü yok", "no game folder") }
         else if heap_yok { t!("shader belleği ayarsız", "shader memory not set") } else if !d.son_cikis.is_empty() { t!("son kapanış hatalı", "last exit failed") } else { t!("sorun görünmüyor", "looks fine") },
         if eksik != 0 { t!("Kurulumu aç", "Open setup") } else if heap_yok { t!("Shader belleğini ayarla", "Set shader memory") } else { "".into() },
         if eksik != 0 { "kurulum" } else { "heap" });
    // 8. ilk açılış yavaş / önbellek
    ekle(t!("İlk açılış çok yavaş, shader hazırlıyor", "First start is slow, it's preparing shaders"),
         t!("larp ilk açılışta oyunun shader'larını senin kartın için hazırlar ve önbelleğe yazar (şu an {}). Bir kez hazırlanınca sonraki açılışlar hızlanır. Önbelleği silme; yalnız disk dolduysa ya da larp güncellemesinden sonra sürekli çöküyorsa Oyna sayfasındaki \"Önbelleği temizle\" ile sil.",
            "On first start larp prepares the game's shaders for your card and saves them to its cache (now {}). Once prepared, later starts are faster. Don't delete the cache; only if your disk is full or it keeps crashing after a larp update, clear it with \"Clear cache\" on the Play page.",
            sistem::gb(b.onbellek)),
         0, sistem::gb(b.onbellek), "".into(), "");
    // 9. bulanık
    let mod_ = dosya.as_ref().map(|f| grafik::deger(f, "upscaler_mode")).unwrap_or_default();
    let bulanik = mod_ == "ultra performance" || mod_ == "performance";
    ekle(t!("Görüntü bulanık", "The picture is blurry"),
         t!("Ölçekleme modu Performans ya da Ultra performansken oyun küçük çizilip büyütülür, görüntü yumuşar. Kartın kaldırıyorsa Dengeli ya da Kalite seç; Grafik'teki Keskinlik'i 0,5-0,7 yapmak da yardım eder.",
            "With the upscaler mode on Performance or Ultra performance the game renders small and is upscaled, so it looks soft. If your card can take it, pick Balanced or Quality; raising Sharpening in Graphics to 0.5-0.7 also helps."),
         if bulanik { 1 } else { 0 },
         grafik::deger_adi(if mod_.is_empty() { "default" } else { &mod_ }),
         t!("Grafik'e git", "Go to Graphics"), "sayfa:2");
    // 10. klavyeyle araç sürme (Discord'da en sık sorulan: Gimzzy'de W/S yok, resmi larp'ta ayar kapalı geliyor)
    let gimzzy_klavye = p.map_or(false, |p| p.gimzzy() || p.bin().join("bindings.ini").is_file());
    if gimzzy_klavye {
        ekle(t!("Klavyeyle araba nasıl sürülür?", "How do I drive with the keyboard?"),
             t!("Gimzzy klavyeyi kol gibi okur, araçta W/S yerine fare tuşları çalışır: sol tık gaz, sağ tık fren ve geri, A/D direksiyon, Space el freni, F in/bin. W ile gaz, S ile fren istiyorsan resmi larp'a geç: Paket değiştir → larp (tek tık iner; ayarların, kayıtların, modların ve Türkçe yaman yeni pakete taşınır), sonra burada \"Aç\".",
                "Gimzzy reads the keyboard like a pad, so in a vehicle the mouse buttons drive instead of W/S: left click gas, right click brake and reverse, A/D steer, Space handbrake, F get in/out. For W gas and S brake switch to official larp: Change package → larp (one click; your settings, saves, mods and Turkish patch move to the new package), then press \"Turn on\" here."),
             1, t!("Gimzzy: fareyle sürülür", "Gimzzy: drive with the mouse"), t!("Paket değiştir", "Change package"), "paket_degistir");
    } else if d.ayar.kol {
        ekle(t!("Klavyeyle araba nasıl sürülür?", "How do I drive with the keyboard?"),
             t!("Şu an oyun kolu modundasın: araç kolla sürülür. Klavyeyle oynamak için Tuşlar'da Klavye + fare'ye geç, sonra Klavye ile sürüş'ü aç (W gaz, S fren ve geri).",
                "You're in controller mode: vehicles are driven with the pad. To play on the keyboard switch to Keyboard + mouse in Controls, then turn on Keyboard driving (W gas, S brake and reverse)."),
             0, t!("oyun kolu modu", "controller mode"), t!("Tuşlar'a git", "Go to Controls"), "sayfa:3");
    } else {
        let acik = d.tus.klavye_surus;
        ekle(t!("Klavyeyle araba nasıl sürülür?", "How do I drive with the keyboard?"),
             t!("larp'ta klavyeyle sürüş ayrı bir ayar: v1.2.4'ten beri Classic PC düzeninde açık gelir, daha eski sürümlerde ve Modern PC düzeninde kapalı. Açıkken araçta W gaz, S fren ve geri, A/D direksiyon, Space el freni; Shift/Ctrl öne-arkaya yatırır. Tuşlar sayfasında \"Klavye ile sürüş\"; oyun açıksa F10 → Controls'tan da değişir.",
                "In larp keyboard driving is its own setting: since v1.2.4 it starts on in the Classic PC layout, and off in older versions and in Modern PC. With it on: W gas, S brake and reverse, A/D steer, Space handbrake; Shift/Ctrl lean. It's \"Keyboard driving\" on the Controls page; while the game runs, F10 → Controls too."),
             if acik { 0 } else { 1 },
             if acik { t!("klavye ile sürüş açık", "keyboard driving on") } else { t!("klavye ile sürüş kapalı", "keyboard driving off") },
             if acik { "".into() } else { t!("Aç", "Turn on") }, "surus_ac");
    }
    ui.set_sorular(model(v));
}

// ---------------------------------------------------------------- sistem kontrolü

/// Sistem kontrolünü arka planda yapar (nvidia-smi, larp nv-profile, powercfg ~1 sn sürebilir).
fn kontrol_baslat(ui: &AppWindow) {
    ui.set_kontrol_suruyor(true);
    let dir = durum().borrow().paket.as_ref().map(|p| p.dir.clone());
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let paket = dir.as_deref().and_then(Paket::ac);
        #[allow(unused_mut)]
        let mut s = sistem::kontrol(paket.as_ref());
        // ekran denemesi: başka bir kartın görünümü (RAMPA_TEST_KART="NVIDIA GeForce RTX 4070")
        if let Ok(k) = std::env::var("RAMPA_TEST_KART") {
            s.kart = k;
        }
        ana(&z, move |ui| {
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
            ui.set_oneri_sayi((maddeler.len() - tamam) as i32);
            ui.set_kontrol_renk(hal);
            ui.set_hal(hal);
            let vram = s.vram.map(|b| b as f32 / 1_073_741_824.0);
            if let Some(g) = vram {
                // önerilen profil: 12 GB ve üstü Series X (akış bütçesi ~6,2 GB), altı Series S (~3,9 GB)
                let x = g >= 11.5;
                ui.set_konsol_oneri(if x { 1 } else { 0 });
                ui.set_vram_not(t!("Kartın {:.0} GB: Series {} önerilir.", "Your card has {:.0} GB: Series {} is recommended.", g, if x { "X" } else { "S" }).into());
            }
            ui.set_onbellek(sistem::gb(s.onbellek).into());
            // 50 MB altı: derlenmiş shader yok sayılır (ilk açılış uzun; Kurulum kartında "Aktar")
            ui.set_onbellek_bos(s.onbellek < 50 * 1024 * 1024);
            let alt = match (hal, uyari) {
                (2, _) => t!("Oyna'ya bas, eksik olanı birlikte seçelim. Rampa oyun dosyası taşımaz, seninkini kullanır.", "Press Play and we'll pick what's missing together. Rampa carries no game files; it uses yours."),
                (1, Some(u)) => t!("Bir şey kaldı: {} ({}). Düzeltmeden de oynayabilirsin.", "One thing left: {} ({}). You can play without fixing it.", u.ad, u.deger),
                _ => t!("Sistemi kontrol ettim, ayarlar {} ekran kartına göre. Pipeline'lar hazır.", "System checked, settings picked for your {} graphics card. Pipelines are ready.",
                        vram.map(|g| format!("{g:.0} GB")).unwrap_or_else(|| "?".into())),
            };
            ui.set_altyazi(alt.into());
            ui.set_maddeler(model(maddeler));
            ui.set_kontrol_suruyor(false);
            baslat::YENI_KART.store(grafik::kart_turu(&s.kart) == grafik::Kart::RtxYeni, Ordering::Relaxed);
            baslat::CORE_ULTRA.store(s.islemci.contains("Core(TM) Ultra") || s.islemci.contains("Core Ultra"), Ordering::Relaxed);
            ui.set_kurulum_fork(if sistem::amd_kart_mi(&s.kart, s.nvidia) { 1 } else { 0 });
            let d = durum();
            let mut dd = d.borrow_mut();
            dd.bilgi = Some(SistemBilgi {
                kart: s.kart.clone(),
                surucu: s.surucu.clone(),
                vram_gb: vram.unwrap_or(0.0),
                ram_gb: s.ram_toplam as f32 / 1_073_741_824.0,
                ram_toplam: s.ram_toplam,
                islemci: s.islemci.clone(),
                is_parcacigi: s.is_parcacigi,
                nvidia: s.nvidia,
                heap: s.heap,
                hags: s.hags,
                sanal_gb: s.sanal_gb,
                avx2: s.avx2,
                onbellek: s.onbellek,
                disk_bos: s.disk_bos,
                ssd: s.ssd,
                intel_monitor: s.maddeler.iter().any(|m| m.eylem.is_none() && m.durum == sistem::Durum::Uyari && m.deger.contains("HDMI")),
            });
            paket_yaz(&ui, &dd);
            sistem_yaz(&ui, &dd);
            yardim_yaz(&ui, &dd);
            teshis_yaz(&ui, &dd);
            port_onerisi_yaz(&ui, &dd);
            // OptiScaler'ı önceki sürümle kurmuş resmi larp oyuncusunda eksik Streamline bir kez tamamlanır
            let sl_ekle = modlar::hedef_bul(dd.paket.as_ref(), &dd.ayar).is_some_and(|h| {
                ["optiscaler", "dlss5"].iter().any(|id| {
                    modlar::bul(id).is_some_and(|t| {
                        let m = modlar::durum(t, &h);
                        m.kurulu && !m.pasif
                    }) && streamline_gerekli(&dd, id, &h)
                })
            });
            drop(dd);
            if sl_ekle && !larp_acik() {
                topluluk_mod_kur(&ui, "streamline".into());
            }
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

/// Port seçimi değişince Grafik/Modlar'ın hedef klasörü: Başka port'ta exe tanınan bir port klasöründeyse orası,
/// yoksa bağlı larp paketi. ayar.larp değişmez (larp'a dönünce eski paket geri gelir).
fn paket_hedefi_yenile(ui: &AppWindow, dd: &mut Durum) {
    if !larp_acik() {
        let yeni = paket_bul(&dd.ayar);
        if yeni.as_ref().map(|p| &p.dir) != dd.paket.as_ref().map(|p| &p.dir) {
            dd.paket = yeni;
        }
    }
    paket_yaz(ui, dd);
    modlar_yaz(ui, dd);
    grafik_yaz(ui, dd);
}

/// larp klasörünü Rampa'ya bağlar (elle seçim ve kendiliğinden kurulum).
fn larp_ata(ui: &AppWindow, dir: &std::path::Path) {
    let d = durum();
    let mut dd = d.borrow_mut();
    dd.ayar.larp = Some(dir.to_path_buf());
    dd.ayar.port = Port::Larp;
    dd.ayar.yaz();
    let eski = dd.paket.take();
    dd.paket = Paket::ac(dir);
    // Eski resmi larp sürümüne geçildiğinde otomatik güncelleme onu hemen geri ezmesin: otomatik sabitle.
    if let Some(y) = dd.paket.as_ref() {
        if !y.gimzzy_tabani() && !y.sas_cnf() && !y.dilih() && !y.vodka() {
            let y_sv = y.surum();
            let amd = larp_indir::amd_mi(&y.dir).unwrap_or(false);
            let en_yeniden_eski = dd
                .larp_surumler
                .as_ref()
                .and_then(|v| larp_indir::sec(v, amd, "UPDATE"))
                .is_some_and(|(son, _)| indir::yeni_mi(&son, &y_sv));
            let eskisinden_eski = eski
                .as_ref()
                .filter(|e| !e.gimzzy_tabani() && !e.sas_cnf() && !e.dilih() && !e.vodka())
                .is_some_and(|e| indir::yeni_mi(&e.surum(), &y_sv));
            if en_yeniden_eski || eskisinden_eski {
                dd.ayar.larp_sabit = Some(y_sv);
                dd.oto_larp = false;
                dd.ayar.yaz();
            } else if dd.ayar.larp_sabit.as_deref().is_some_and(|s| !larp_indir::ayni_surum(&y_sv, s)) {
                dd.ayar.larp_sabit = None;
                dd.ayar.yaz();
            }
        } else {
            // VODKA / dilih / SAS / Gimzzy (10.12, otomatik port güncellemesi artık hepsinde): aynı türden daha yeni bir
            // paket (önceki seçili ya da bilgisayarda kurulu) varken eskisine geçildiyse sabitlenir, güncelleme ezmez
            let tur = |p: &Paket| (p.vodka(), p.dilih(), p.sas_cnf(), p.gimzzy_tabani());
            let y_sv = y.surum();
            let daha_yeni = |p: &Paket| tur(p) == tur(y) && p.dir != y.dir && indir::yeni_mi(&p.surum(), &y_sv);
            let yenisi_var = eski.as_ref().is_some_and(&daha_yeni)
                || dd.adaylar.iter().filter(|a| !a.zip).filter_map(|a| Paket::ac(&a.yol)).any(|p| daha_yeni(&p));
            if yenisi_var {
                dd.ayar.larp_sabit = Some(y_sv);
                dd.oto_larp = false;
                dd.ayar.yaz();
            } else if dd.ayar.larp_sabit.as_deref().is_some_and(|s| !larp_indir::ayni_surum(&y_sv, s)) {
                dd.ayar.larp_sabit = None;
                dd.ayar.yaz();
            }
        }
    }
    // yeni build'e geçince F10 ayarları ve kayıtlar eskisinden gelir (oyun açıkken dosyaya dokunulmaz)
    if let (Some(e), Some(y)) = (eski.as_ref(), dd.paket.as_ref()) {
        if !larp_acik() {
            let temel = larp::ayar_tasi(e, y);
            let mut t: Vec<String> = temel
                .iter()
                .map(|s| match *s {
                    "ayarlar" => t!("ayarlar", "settings"),
                    "kayıtlar" => t!("kayıtlar", "saves"),
                    "tuşlar" => t!("tuşlar", "controls"),
                    x => x.to_string(),
                })
                .collect();
            // modlar ve Türkçe yama da gelir (v0.6.3'ün tek tık indirmesi yeni klasöre geçiyordu, modlar eskide kalıyordu)
            t.extend(larp::eklenti_tasi(e, y, true));
            if !t.is_empty() {
                ui.set_bildirim(t!("Eski larp'tan taşındı: {}. Eskisi yerinde duruyor.", "Carried over from the old larp: {}. The old one is untouched.",
                                   t.join(", ")).into());
            }
            if temel.is_empty() {
                // iki pakette de kayıt var: eskisindeki daha yeniyse (kaldığın yer) yenisine gelir, oradaki yedeklenir
                match kayit::son_oynanani_getir(&kayit_dir(e), &kayit_dir(y)) {
                    Ok(Some(o)) => ui.set_bildirim(t!("Kaldığın kayıt yeni pakete taşındı ({}). Oradaki eski kayıt yedeklendi: Kayıtlar'dan geri alınır.",
                                                      "Your latest save moved to the new package ({}). The older one there was backed up: restore it from Saves.",
                                                      kayit_ozet_metin(&o)).into()),
                    Ok(None) => {}
                    Err(e) => ui.set_bildirim(e.into()),
                }
            }
        }
    }
    dd.tus = tus::oku(dir);
    paket_yaz(ui, &dd);
    tus_yaz(ui, &dd);
    grafik_yaz(ui, &dd);
}

/// İlk açılış: larp seçilmemişse Rampa kendisi arar (açılmış paketler + İndirilenler/Masaüstündeki zip'ler).
/// Tek aday varsa onu kurar; birden çoksa kullanıcıya hangisiyle oynayacağını sorar (paket seçme penceresi).
fn kendiliginden_kur(ui: &AppWindow) {
    let d = durum();
    let (larp_var, oyun_var) = {
        let dd = d.borrow();
        (dd.paket.is_some(), dd.paket.as_ref().map_or(false, |p| p.oyun_var()))
    };
    if (larp_var && oyun_var) || d.borrow().ayar.port == Port::Ozel || std::env::var_os("RAMPA_TEST_ARAMA_YOK").is_some() {
        return;
    }
    // larp seçili ama oyun yok: yalnız oyunu ara
    if let Some(l) = d.borrow().paket.as_ref().map(|p| p.dir.clone()) {
        aday_kur(ui, bul::Aday { yol: l, zip: false, surum: String::new(), zaman: std::time::UNIX_EPOCH });
        return;
    }
    paket_ara(ui, false);
}

/// Bütün larp'ları arar. `her_zaman`: kullanıcı "Paket değiştir"e bastı, tek aday olsa da pencere açılır.
fn paket_ara(ui: &AppWindow, her_zaman: bool) {
    ui.set_paket_araniyor(true);
    ui.set_bildirim(t!("larp paketleri aranıyor…", "Looking for larp packages…").into());
    let z = ui.as_weak();
    let su_an = durum().borrow().paket.as_ref().map(|p| p.dir.clone());
    std::thread::spawn(move || {
        let v = bul::adaylar();
        let pw = portwatch::getir().ok();
        // her paketin hazır shader önbelleği: oyuncu derlenmiş olanı seçsin, yeniden derlemesin
        let ob: Vec<(PathBuf, u64)> = v.iter().filter(|a| !a.zip).map(|a| a.yol.clone()).chain(su_an)
            .map(|y| { let b = Paket::ac(&y).map_or(0, |p| sistem::klasor_boyutu(&p.cache_dir()).0); (y, b) }).collect();
        ana(&z, move |ui| {
            ui.set_paket_araniyor(false);
            let dr = durum();
            let simdiki = dr.borrow().paket.as_ref().map(|p| p.dir.clone());
            let mut v = v;
            // seçili paket aramanın dışındaysa (ör. elle seçilmiş) listenin başına
            if let Some(s) = &simdiki {
                if !v.iter().any(|a| &a.yol == s) {
                    if let Some(p) = Paket::ac(s) {
                        v.insert(0, bul::Aday { yol: s.clone(), zip: false, surum: p.surum(), zaman: std::time::UNIX_EPOCH });
                    }
                }
            }
            match v.len() {
                0 if !her_zaman => ui.set_bildirim(t!("larp bulunamadı: Oyna'ya basınca kur ya da klasörünü göster.",
                                        "No larp found: press Play to install it or show its folder.").into()),
                1 if !her_zaman => {
                    let a = v.remove(0);
                    aday_kur(&ui, a);
                }
                n => {
                    ui.set_port_kart_bilgi(model(port_kart_bilgi(&v, simdiki.as_deref(), pw.as_ref(), dr.borrow().bilgi.as_ref())));
                    // pencere şu anki portla açılır (başka port exe'si kullanılıyorsa "Başka port")
                    let su_an = simdiki.as_ref().and_then(|y| y.file_name()).and_then(|n| haber::kart_no(&n.to_string_lossy())).map_or(-1, |n| n as i32);
                    let ozel = dr.borrow().ayar.port == Port::Ozel;
                    ui.set_ps_su_an(su_an);
                    ui.set_ps_secili(if ozel { 6 } else if su_an >= 0 { su_an } else { 0 });
                    ui.set_paket_adaylar(model(v.iter().map(|a| PaketAday {
                        ad: aday_adi(a).into(),
                        // zip adından sürüm çıkmazsa ("built" gibi) rozet gösterilmez
                        surum: if a.surum.chars().any(|c| c.is_ascii_digit()) { a.surum.clone() } else { String::new() }.into(),
                        yer: kisalt(&a.yol).into(),
                        zip: a.zip,
                        tur: a.yol.file_name().and_then(|n| haber::kart_no(&n.to_string_lossy())).map_or(-1, |n| n as i32),
                        secili: simdiki.as_ref() == Some(&a.yol),
                        // shader durumu rozeti: 0 bilinmiyor (zip), 1 yok (ilk açılış uzun), 2 hazır
                        shader: match ob.iter().find(|(y, _)| *y == a.yol).map_or(0, |x| x.1) {
                            0 if a.zip => 0,
                            b if b < 50 << 20 => 1,
                            _ => 2,
                        },
                        onbellek: match ob.iter().find(|(y, _)| *y == a.yol).map_or(0, |x| x.1) {
                            b if b >= 50 << 20 => format!("{:.1} GB", b as f64 / (1u64 << 30) as f64),
                            _ => String::new(),
                        }.into(),
                    }).collect()));
                    dr.borrow_mut().adaylar = v;
                    ui.set_paket_secici(true);
                    ui.set_bildirim(t!("{} larp paketi buldum: hangisiyle oynayacağını seç.", "Found {} larp packages: pick the one to play with.", n).into());
                }
            }
        });
    });
}

fn aday_adi(a: &bul::Aday) -> String {
    let ad = a.yol.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    // "Larp" gibi genel klasör adlarında üst klasör de görünsün
    if !a.zip && ad.eq_ignore_ascii_case("larp") {
        if let Some(u) = a.yol.parent().and_then(|u| u.file_name()) {
            return format!("{} / {ad}", u.to_string_lossy());
        }
    }
    ad
}

/// Seçilen adayı kurar: zip'se açar, larp'a bağlar, oyun yoksa oyunu arar.
fn aday_kur(ui: &AppWindow, a: bul::Aday) {
    ui.set_paket_secici(false);
    let z = ui.as_weak();
    if a.zip {
        let ad = a.yol.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        ui.set_bildirim(t!("{} açılıyor…", "Unpacking {}…", ad).into());
    }
    std::thread::spawn(move || {
        let (larp_dir, acilan) = if a.zip {
            match bul::zip_ac(&a.yol) {
                Ok(p) => (Ok(p), Some(a.yol.clone())),
                Err(e) => (Err(e), None),
            }
        } else {
            (Ok(a.yol.clone()), None)
        };
        let oyun = match &larp_dir {
            Ok(l) if !Paket::ac(l).map_or(false, |p| p.oyun_var()) => bul::oyun_bul(),
            _ => None,
        };
        ana(&z, move |ui| {
            let l = match larp_dir {
                Ok(l) => l,
                Err(e) => {
                    ui.set_bildirim(e.into());
                    return;
                }
            };
            if durum().borrow().paket.as_ref().map(|p| p.dir.clone()) != Some(l.clone()) {
                larp_ata(&ui, &l);
            }
            if let (Some(o), Some(p)) = (oyun, Paket::ac(&l)) {
                let _ = p.oyun_yaz(&o);
                paket_yaz(&ui, &durum().borrow());
            }
            let dr = durum();
            let dd = dr.borrow();
            let ad = dd.paket.as_ref().map(|p| p.surum()).map(|s| if s.starts_with("Gimzzy") || s.starts_with("SAS-CNF") || s.starts_with("larp-dilih") { s } else { format!("larp {s}") }).unwrap_or_default();
            let sabitli = larp_sabit_mi(&dd);
            let m = match (eksik_adim(&dd), acilan) {
                (0, Some(z)) => t!("{} açıldı, {} hazır. Oyun da bulundu: Oyna'ya bas.", "Unpacked {}, {} is ready. Found the game too: press Play.",
                                   z.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), ad),
                (0, None) if sabitli => t!("{} seçildi ve sabitlendi (oto güncelleme bu sürümü ezmez). Oyna'ya bas.", "{} selected and pinned (auto-update won't overwrite it). Press Play.", ad),
                (0, None) => t!("{} ve oyun hazır ({}). Oyna'ya bas.", "{} and the game are ready ({}). Press Play.", ad, kisalt(&l)),
                _ => t!("{} hazır ({}). Oyunu bulamadım: Oyna'ya basınca oyun klasörünü göster.",
                        "{} is ready ({}). Couldn't find the game: press Play and show its folder.", ad, kisalt(&l)),
            };
            ui.set_bildirim(m.into());
            drop(dd);
            kontrol_baslat(&ui);
        });
    });
}

fn kurulum_ac(ui: &AppWindow, adim: i32) {
    ui.set_kurulum_hata(false);
    ui.set_kurulum_bilgi(SharedString::new());
    ui.set_kurulum(adim);
}

// ---------------------------------------------------------------- oyun

/// Oyna öncesi: RAM azsa RAM yiyenler. Döner: oyun hemen başlasın mı.
fn on_kontrol(ui: &AppWindow) -> bool {
    let (liste, bos, top) = takilma::ram_yiyenler(8);
    let kapat: Vec<takilma::RamYiyen> = liste.into_iter().filter(|r| r.kapatilabilir).collect();
    let toplam: u64 = kapat.iter().map(|r| r.bayt).sum();
    let gerek = bos < 6 << 30 || (top < 30 << 30 && bos < 10 << 30);
    if !gerek || kapat.is_empty() || toplam < 700 << 20 {
        return true;
    }
    let d = durum();
    let secim = d.borrow().ayar.oto_kapat;
    match secim {
        Some(false) => true,
        Some(true) => {
            for r in &kapat {
                takilma::kapat(&r.exe);
            }
            ui.set_bildirim(t!("RAM için kapatıldı: {}", "Closed to free RAM: {}", kapat.iter().map(|r| r.ad.as_str()).collect::<Vec<_>>().join(", ")).into());
            true
        }
        None => {
            ui.set_on_liste(model(kapat.iter().map(|r| Bilgi { ad: r.ad.clone().into(), deger: sistem::gb(r.bayt).into() }).collect()));
            ui.set_on_metin(t!("Boş RAM {} kaldı. Bu oyun çok RAM ister; RAM dolunca oyun saniyelerce donar. Şunlar arka planda {} yiyor:",
                               "Only {} of RAM is free. This game needs a lot; when RAM runs out it freezes for seconds. These use {} in the background:",
                               sistem::gb(bos), sistem::gb(toplam)).into());
            d.borrow_mut().on_kapat = kapat.into_iter().map(|r| r.exe).collect();
            ui.set_on_kontrol(true);
            false
        }
    }
}

fn oyna(ui: &AppWindow) {
    let d = durum();
    if d.borrow().on_derleme.is_some() {
        ui.set_bildirim(t!("Shader'lar hazırlanıyor; bitince oyun kendiliğinden açılır.",
                           "Shaders are being prepared; the game starts by itself when this is done.").into());
        return;
    }
    let port = d.borrow().ayar.port;
    if port == Port::Ozel {
        if d.borrow().ayar.ozel_exe.is_none() {
            ui.set_port_menu(true);
            ui.set_bildirim(t!("Önce portun exe'sini seç.", "Choose the port's exe first.").into());
            return;
        }
        oyunu_baslat(ui);
        return;
    }
    let adim = eksik_adim(&d.borrow());
    if adim != 0 {
        kurulum_ac(ui, adim);
        return;
    }
    // yarım çıkarılmış paket / eksik oyun dosyası: oyun hata koduyla kapanacağına önce söylenir (VODKA'dan)
    let eksik = d.borrow().paket.as_ref().and_then(kurulum_eksigi);
    if let Some(m) = eksik {
        ui.set_bildirim(m.into());
        return;
    }
    if on_kontrol(ui) {
        oyunu_baslat(ui);
    }
}

/// Oyna'dan önce, oyunu kesin açtırmayacak eksikler. Paket dosyaları yalnız düzeni bilinen portlarda denetlenir
/// (resmi larp, larp-amd, larp-dilih, Gimzzy: bin\shader-replace + bin\D3D12\D3D12Core.dll; SAS-CNF'in düzeni
/// doğrulanmadı, VODKA'nın runtime'larını Rampa kendisi kurar). Oyun klasöründe appdata0.rpf her portta gerekir.
fn kurulum_eksigi(p: &Paket) -> Option<String> {
    if !p.vodka() && !p.sas_cnf() {
        let bin = p.bin();
        let mut yok: Vec<&str> = Vec::new();
        if !bin.join("shader-replace").is_dir() {
            yok.push("bin\\shader-replace");
        }
        if !bin.join("D3D12").join("D3D12Core.dll").is_file() {
            yok.push("bin\\D3D12\\D3D12Core.dll");
        }
        if !yok.is_empty() {
            return Some(t!(
                "Port klasöründe {} yok: paket yarım çıkarılmış ya da antivirüs silmiş. Zip'in tamamını yeniden çıkar ya da Sistem sayfasından Onar'a bas.",
                "{} is missing from the port folder: the package was only partly extracted or your antivirus removed it. Extract the whole zip again or press Repair on the System page.",
                yok.join(", ")
            ));
        }
    }
    let oyun = p.oyun_dir()?;
    if oyun.join("game_scarlett_master.exe").is_file() && !oyun.join("appdata0.rpf").is_file() {
        return Some(t!(
            "Oyun klasöründe appdata0.rpf yok: oyun dosyaları eksik kopyalanmış. Oyunun tamamını yeniden kopyala, sonra Oyna'ya bas.",
            "appdata0.rpf is missing from the game folder: the game files were copied incompletely. Copy the whole game again, then press Play."
        ));
    }
    None
}

fn oyunu_baslat(ui: &AppWindow) {
    let d = durum();
    let mut dd = d.borrow_mut();
    if dd.oyun_bizde || larp_acik() {
        ui.set_bildirim(t!("Oyun zaten açık.", "The game is already running.").into());
        return;
    }
    let baslangic = if dd.ayar.port == Port::Ozel {
        let exe = dd.ayar.ozel_exe.clone().unwrap_or_default();
        if test_modu() {
            ui.set_bildirim(t!("Test modu: oyun başlatılmadı.", "Test mode: the game was not started.").into());
            return;
        }
        baslat::ozel(&exe, &dd.ayar.ozel_arg, &dd.ayar)
    } else {
        let Some(p_dir) = dd.paket.as_ref().map(|p| p.dir.clone()) else { return };
        // resmi larp güncellemesiyle ezilmiş dilih (bin\larp.exe resmi exe: shader hazırlığı yok, dilih değil) bu hâliyle
        // açılmaz: önce onarılır (yeni klasöre temiz dilih, ayar/kayıt/mod taşınır), sonra Oyna (09.12 Yiğit: "yapmıyor")
        if dd.paket.as_ref().is_some_and(|p| p.dilih_bozuk()) {
            dd.dilih_onarim_denendi = true;
            dd.oto_larp = false;
            drop(dd);
            ui.set_bildirim(t!(
                "Bu larp-dilih klasörüne resmi larp yazılmış (Rampa'nın eski hatası): oyun bu hâliyle dilih değil, shader hazırlığı da yok. Önce larp-dilih temiz kuruluyor; bitince Oyna'ya bas.",
                "An official larp was written into this larp-dilih folder (an old Rampa bug): as it is, it isn't dilih and has no shader prep. Reinstalling larp-dilih first; press Play when it's done."
            ).into());
            dilih_paket_indir(ui, None);
            return;
        }
        // Rampa'nın klavye/fare düzeni: controls.ini yoksa, bekleyen tuş değişikliği varsa ya da
        // Gimzzy stok bindings.ini'de Sağ ok (DpadRight) eksikse yazılır
        if !p_dir.join("controls.ini").exists() || dd.tus_bekliyor || tus::gimzzy_eksik_baglar_var(&p_dir) {
            let _ = tus::yaz(&p_dir, &dd.tus);
            let _ = tus::gimzzy_native_aim_yaz(&p_dir, dd.ayar.fare_1e1);
            dd.tus_bekliyor = false;
        }
        let Some(p) = dd.paket.as_ref() else { return };
        let dosya = p.ayar_dosyasi();
        // Kare sınırı paketin kendi başlatıcısındaki gibi: larp/dilih/SAS-CNF'nin launch.ps1'i options.ini'deki değeri
        // (paketle gelen 60) LARP_FRAME_RATE ile verir, Gimzzy V4'ün launch.ps1'i settings.ini'deki "default"u options.ini
        // değerine çevirir. Rampa bunu settings.ini'ye yazar (F10'da kilitlenmesin). VODKA'nın başlatıcısı bu ayara hiç
        // dokunmaz (oyunun kendi sınırı, 30): Rampa 0.6.70'e kadar VODKA'ya da 60 yazıyordu, Klasik de seçili görünmez
        // oluyordu (11.12 Yiğit: "oyunun değerine bırak"). VODKA'da yalnız oyuncu Grafik'ten ya da F10'dan seçerse yazılır.
        if (!p.gimzzy() || p.gimzzy_v4()) && !p.vodka() && grafik::deger(&dosya, "frame_rate") == "default" {
            let _ = grafik::yaz(&dosya, &[("picture", "frame_rate", baslat::secenekler(&p.dir).kare_hizi)]);
        }
        // klavyeyle oynayana larp'ın F10 Kontrol modu "klavye + fare": sanal/hayalet bir kol WASD'yi kapatamasın
        if !p.gimzzy() {
            let _ = tus::kontrol_modu_yaz(&dosya, dd.ayar.kol, dd.ayar.karma);
        }
        // Eski Rampa'nın elle yazdığı düşük değerler (lod_scale 0.25 …: çevre yüklenmiyordu) bir kez oyunun kendi değerine
        if grafik::eski_elle_temizle(&dosya) {
            ui.set_bildirim(t!("Eski Rampa'nın yazdığı düşük görüş ayarları oyunun kendi değerine döndü.",
                               "Old low view-distance values written by an earlier Rampa were set back to the game's own.").into());
        }
        // ilk açılış: Klasik (oyunun/larp'ın kendi ayarları) temel ayardır, en kararlısı (07.12, Yiğit).
        // Rampa hazır ayar yazmaz; hazır ayarı oyuncu Grafik sekmesinden kendisi seçer.
        // F10'da kare üretimi taktı "Streamline" seçili ama Streamline'ın DLL'leri yok: larp FG'yi o oturum kapatır
        // (yeni larp ayarı `settings.ini` yerine `menu_style.ini`'ye yazar — ikisi de temizlenir)
        let bin = p.bin();
        // Resmi larp / larp-amd / SAS-CNF: eski bin\winmm.dll Türkçe yamasını bin\mods\gta6-tr-yama.dll'e taşı
        // (XeMFG, RTX 40/50 yerleşik açıcı ve OptiScaler ile sıfır çakışma)
        if !p.gimzzy() {
            yama::mods_a_tasi(&bin);
        }
        if baslat::streamline_eksik_temizle(&dosya, &bin) {
            ui.set_bildirim(t!("Kare üretimi taktı Streamline'dı ama Streamline kurulu değil (FG çalışmazdı): larp'ın kendi taktına alındı.",
                               "Frame generation pacing was Streamline but Streamline isn't installed (FG would stay off): switched to larp's own.").into());
        }
        // RTX 40/50: Rampa'nın eskiden kurduğu dış MFG Unlocker larp'ın yerleşik açıcısını kapatır (larp bin\mfg'deki
        // DLL'i görünce onu yükler; Discord: "MFG kullanılamıyor"): kaldır, yerleşik açıcıyı aç (XeSS MFG kuruluysa dokunma!)
        if baslat::YENI_KART.load(Ordering::Relaxed) && !p.gimzzy() && !modlar::xemfg_aktif(&bin) {
            let m = mfg::durum(&bin);
            if m.kurulu && !m.yabanci && mfg::yerlesik_ac(&bin).is_ok() {
                ui.set_bildirim(t!("RTX 40/50: çoklu kare üretimi artık larp'ın kendi kilit açıcısıyla; eski mod kaldırıldı (F10 → Kare üretimi'nden 2x-6x).",
                                   "RTX 40/50: multi frame generation now uses larp's own unlocker; the old mod was removed (F10 → Frame generation for 2x-6x).").into());
            }
        }
        // uyumsuz grafik ayarı (kare üretimi açık + ölçekleyici kapalı gibi): yalnız söylenir. Kare üretimi,
        // üretici ve ölçekleyici oyuncunun/larp'ın kendi seçimi; Rampa kendiliğinden değiştirmez (07.12: AMD'de
        // Rampa'nın değiştirdiği ayarlarla kare üretimi yanıp söndü). Düzeltme Grafik'teki "Düzelt" ile.
        let sorun = grafik::tutarlilik_fg(&dosya, kart_turu(&dd), dlss_fg_destekli(&dd));
        if let Some(s) = sorun.first() {
            ui.set_bildirim(t!("Grafik ayarında uyumsuzluk olabilir: {} Değiştirmedim; istersen Grafik → Düzelt.",
                               "There may be a graphics setting mismatch: {} I left it as is; Graphics → Fix if you want.", s.metin).into());
        }
        if test_modu() {
            ui.set_bildirim(t!("Test modu: oyun başlatılmadı.", "Test mode: the game was not started.").into());
            return;
        }
        // RivaTuner / Afterburner + kare üretimi: oyun açılışta çöküyordu (11.12 Discord, VODKA 0.5.5 + OptiScaler).
        // Önce Afterburner (RTSS'i yeniden açar), sonra RTSS; zorlamadan kapatılır, kapanmazsa oyuncuya söylenir.
        let fg_mod = modlar::optiscaler_aktif(&bin) || modlar::eziogg_aktif(&bin) || modlar::xemfg_aktif(&bin);
        if baslat::katman_kapatilmali(fg_mod, &grafik::deger(&dosya, "frame_generation")) {
            let acik: Vec<(&str, &str)> = sistem::KATMANLAR.iter().rev().copied().filter(|(e, _)| sistem::surec_var(e)).collect();
            if !acik.is_empty() {
                for (e, _) in &acik {
                    takilma::kapat(e);
                }
                std::thread::sleep(Duration::from_millis(500));
                let kalan: Vec<&str> = acik.iter().filter(|(e, _)| sistem::surec_var(e)).map(|(_, ad)| *ad).collect();
                if !kalan.is_empty() {
                    ui.set_bildirim(t!("{} kapanmadı: kare üretimiyle birlikte oyunu açılışta çökertir. Sistem tepsisinden kapatıp tekrar Oyna'ya bas.",
                                       "{} didn't close: together with frame generation it crashes the game at start. Close it from the system tray and press Play again.",
                                       kalan.join(", ")).into());
                    return;
                }
                let adlar = acik.iter().map(|(_, ad)| *ad).collect::<Vec<_>>().join(", ");
                ui.set_bildirim(t!("{} kapatıldı: kare üretimiyle birlikte oyunu açılışta çökertiyor. Oyundan sonra yeniden açabilirsin.",
                                   "Closed {}: together with frame generation it crashes the game at start. You can reopen it after playing.", adlar).into());
            }
        }
        // kaldığın kayıt: en son Oyna'da kullanılan kayıt (başka paket/Gimzzy) bu paketinkinden yeniyse gelir.
        // Oyuncu profili başına ayrı: bir profilin kaydı başkasınınkine hiç gelmez.
        crate::profil::hazirla(dd.paket.as_ref().unwrap());
        let simdi = kayit_dir(dd.paket.as_ref().unwrap());
        if let Some(onceki) = dd.ayar.son_kayit_al() {
            match kayit::son_oynanani_getir(&onceki, &simdi) {
                Ok(Some(o)) => ui.set_bildirim(t!("Kaldığın kayıt bu pakete getirildi ({}). Bu paketteki eski kayıt yedeklendi: Kayıtlar'dan geri alınır.",
                                                  "Your latest save was brought into this package ({}). The older one here was backed up: restore it from Saves.",
                                                  kayit_ozet_metin(&o)).into()),
                Ok(None) => {}
                Err(e) => ui.set_bildirim(e.into()),
            }
        }
        if dd.ayar.son_kayit_al().as_deref() != Some(simdi.as_path()) {
            dd.ayar.son_kayit_koy(simdi);
            dd.ayar.yaz();
        }
        let p = dd.paket.as_ref().unwrap();
        // her Oyna'da kaydın yedeği (değişmediyse alınmaz; son 15 tutulur)
        if let Err(e) = kayit::yedekle(&kayit_dir(p), "oyna") {
            ui.set_bildirim(e.into());
        }
        // larp-dilih: kendi Play'i gibi önce shader ön derlemesi (oyun kapalıyken, her çekirdekte); oyun o bitince açılır.
        // Atlanmaz (Yiğit): settings.ini prepare_shaders = off olsa da çalışır; tek çıkış oyuncunun iptali.
        // VODKA: önbellek boşsa (ilk kurulum) önce shader'lar hazırlanır; doluysa oyun bekletmeden açılır (10.12 Yiğit:
        // "pipeline derlemeden direkt oyuna giriyor"; VODKA'nın kendi başlatıcısında bu ayrı bir düğme)
        if (p.dilih() && dilih::on_derleme_var(&p.larp_exe())) || (p.vodka() && vodka::hazirlik_gerekli(&p.dir) && p.oyun_var()) {
            drop(dd);
            dilih_hazirla(ui);
            return;
        }
        baslat::larp(p, &dd.ayar)
    };
    baslangic_sonucu(ui, &mut dd, baslangic);
}

/// larp-dilih ön derlemesini başlatır; ilerleme Oyna'daki shader kartına (derleme-*), bitince `dilih_hazirlik_bitti`.
fn dilih_hazirla(ui: &AppWindow) {
    let d = durum();
    let mut dd = d.borrow_mut();
    if dd.on_derleme.is_some() || dd.oyun_bizde {
        return;
    }
    let Some(p) = dd.paket.as_ref() else { return };
    if !p.cache_dir().join("pipelines").is_dir() {
        // en yeni, pipeline listesi olan başka bir dilih klasörü
        let kaynak = dd
            .adaylar
            .iter()
            .filter(|a| !a.zip && !bakim::ayni_yol(&a.yol, &p.dir))
            .filter_map(|a| Paket::ac(&a.yol).map(|k| (a.zaman, k)))
            .filter(|(_, k)| k.dilih() && k.cache_dir().join("pipelines").is_dir())
            .max_by_key(|(z, _)| *z);
        if let Some((_, k)) = kaynak {
            if larp::dilih_onbellek_devral(&k, p) > 0 {
                ui.set_bildirim(t!("Önceki larp-dilih klasörünün shader önbelleği bu sürüme taşındı ({}).",
                                   "The shader cache of the earlier larp-dilih folder moved to this version ({}).", kisalt(&k.dir)).into());
            }
        }
    }
    let (z1, z2) = (ui.as_weak(), ui.as_weak());
    let sonuc = dilih::on_derleme_baslat(
        p,
        &dd.ayar,
        move |i| ana(&z1, move |ui| dilih_ilerleme(&ui, &i)),
        move |kod, iptal, takildi| ana(&z2, move |ui| dilih_hazirlik_bitti(&ui, kod, iptal, takildi)),
    );
    match sonuc {
        Ok(kol) => {
            dd.on_derleme = Some(kol);
            ui.set_shader_hazirlaniyor(true);
            ui.set_derleme_oran(-1.0);
            // dilih gibi ayrı pencere: bir şey değişmediyse (~3 sn) hiç görünmez; aksi hâlde 1,5 sn sonra ya da ilk
            // gerçek ilerlemede (list dışı aşama) açılır
            hazirlik_penceresi_kur(ui);
            HAZIRLIK.with(|h| {
                if let Some(w) = h.borrow().as_ref() {
                    w.set_asama(t!("Neyin değiştiğine bakılıyor", "Checking what changed").into());
                }
            });
            slint::Timer::single_shot(Duration::from_millis(1500), || {
                if durum().borrow().on_derleme.is_some() {
                    hazirlik_goster();
                }
            });
            ui.set_bildirim(t!("Shader'lar kontrol ediliyor: oyun kapalıyken, tüm çekirdeklerde. Oyun bu bitince açılır.",
                               "Checking the shaders: with the game closed, on every core. The game starts when this is done.").into());
        }
        Err(e) => {
            // dilih de böyle yapar: ön derleme başlamazsa oyun yine açılır (eksikleri oyun kendisi yapar)
            drop(dd);
            dilih_oyunu_ac(ui, Some(t!("{e} Oyun yine de açılıyor; eksik shader'ları kendisi yapar.",
                                         "{e} Starting the game anyway; it makes the missing shaders itself.")));
        }
    }
}

/// `progress` satırı geldi: Oyna'daki shader kartı (dilih'in "Preparing shaders" penceresindeki bilgiler).
fn dilih_ilerleme(ui: &AppWindow, i: &dilih::Ilerleme) {
    if durum().borrow().on_derleme.is_none() {
        return;
    }
    let mut i = i.clone();
    if i.kalan_sn == dilih::BILINMIYOR && i.yapilan > 0 {
        let ilk = HAZIRLIK_ILK.with(|c| match c.get() {
            Some(v) if v.1 <= i.yapilan => v,
            _ => {
                let v = (Instant::now(), i.yapilan);
                c.set(Some(v));
                v
            }
        });
        i.kalan_sn = dilih::kalan_tahmin(i.yapilan, i.toplam, ilk);
    }
    let i = &i;
    // "list": neyin değiştiğine bakıyor (çoğu zaman ~3 sn); dilih de penceresini bu aşamada açmaz
    if i.asama == "list" {
        return;
    }
    let oran = if i.toplam > 0 { (i.yapilan as f32 / i.toplam as f32).clamp(0.0, 1.0) } else { 0.0 };
    ui.set_derleme_oran(oran);
    ui.set_derleme_sayi(format!("{} / {}", binlik(i.yapilan), binlik(i.toplam)).into());
    ui.set_derleme_ilk(false);
    ui.set_derleme_nabiz(!ui.get_derleme_nabiz());
    ui.set_derleme_alt(
        [dilih::asama_adi(&i.asama), dilih::kalan_metni(i), t!("oyun bu bitince açılır", "the game starts when this is done")]
            .join("  ·  ")
            .into(),
    );
    HAZIRLIK.with(|h| {
        if let Some(w) = h.borrow().as_ref() {
            w.set_oran(if i.toplam > 0 { oran } else { -1.0 });
            w.set_asama(dilih::asama_adi(&i.asama).into());
            w.set_sayi(format!("{} / {}", binlik(i.yapilan), binlik(i.toplam)).into());
            let gecen = HAZIRLIK_BAS.with(|b| b.get()).map_or(0, |b| b.elapsed().as_secs());
            w.set_kalan(t!("{}  ·  geçen {}:{:02}", "{}  ·  {}:{:02} elapsed", dilih::kalan_metni(i), gecen / 60, gecen % 60).into());
            w.set_nabiz(!w.get_nabiz());
        }
    });
    hazirlik_goster();
}

/// Ön derleme bitti ya da oyuncu iptal etti: dilih'teki gibi her durumda oyun açılır.
fn dilih_hazirlik_bitti(ui: &AppWindow, kod: Option<i32>, iptal: bool, takildi: bool) {
    durum().borrow_mut().on_derleme = None;
    // VODKA: bu sürüm hazırlandı (takılıp durdurulduysa da: her Oyna'da beş dakika beklenmesin)
    if !iptal {
        if let Some(p) = durum().borrow().paket.as_ref().filter(|p| p.vodka()) {
            vodka::hazirlik_bitti_isaretle(&p.dir);
        }
    }
    hazirlik_kapat();
    ui.set_shader_hazirlaniyor(false);
    ui.set_derleme_oran(-1.0);
    let not = if iptal {
        t!("Shader hazırlığı iptal edildi: oyun eksik kalanları kendisi yapar (biraz takılabilir). Sonraki Oyna kaldığı yerden sürer.",
           "Preparing shaders was cancelled: the game makes what is missing itself (some stutter). The next Play goes on where this stopped.")
    } else if takildi {
        t!("Shader hazırlığı ilerlemiyordu (takıldı), durdurdum: oyun eksik kalanları kendisi yapar (ilk dakikalar biraz takılabilir). Sonraki Oyna kaldığı yerden sürer.",
           "Preparing shaders had stopped moving (stuck), so Rampa stopped it: the game makes what is missing itself (the first minutes may stutter). The next Play goes on where this stopped.")
    } else if kod == Some(0) {
        t!("Shader'lar hazır.", "Shaders are ready.")
    } else {
        let k = kod.map_or("?".to_string(), |k| k.to_string());
        t!("Shader hazırlığı {} koduyla bitti: oyun eksik kalanları kendisi yapar (biraz takılabilir). Nedeni logs\\precompile.log'da.",
           "Preparing shaders ended with code {}: the game makes what is missing itself (some stutter). logs\\precompile.log says why.", k)
    };
    dilih_oyunu_ac(ui, Some(not));
}

/// Ön derlemeden sonra oyunu açar (hazırlıkların hepsi `oyunu_baslat`ta yapıldı).
fn dilih_oyunu_ac(ui: &AppWindow, not: Option<String>) {
    let d = durum();
    let mut dd = d.borrow_mut();
    if dd.oyun_bizde {
        return;
    }
    let Some(p) = dd.paket.as_ref() else { return };
    let baslangic = baslat::larp(p, &dd.ayar);
    let tamam = baslangic.is_ok();
    baslangic_sonucu(ui, &mut dd, baslangic);
    if let (Some(n), true) = (not, tamam) {
        ui.set_bildirim(format!("{n} {}", ui.get_bildirim()).into());
    }
}

/// `baslat::larp` / `baslat::ozel`'in sonucu: oyun açıldıysa oturumu kurar, açılmadıysa nedenini gösterir.
fn baslangic_sonucu(ui: &AppWindow, dd: &mut Durum, baslangic: Result<baslat::Oyun, String>) {
    match baslangic {
        Ok(oyun) => {
            dd.oyun_bizde = true;
            dd.oyun_onayar = onayar_simdi(&dd)
                .map(|i| grafik::ONAYAR[i].ad.to_string())
                .unwrap_or_else(|| {
                    if dd.paket.as_ref().map_or(false, |p| grafik::klasik_mi(&p.ayar_dosyasi(), grafik::Taban::of(p))) {
                        "Klasik".into()
                    } else {
                        "Özel".into()
                    }
                });
            dd.ornek = takilma::Ornekler::default();
            dd.son_cikis.clear();
            ui.set_oyun_acik(true);
            discord_rpc::guncelle(true, dd.ayar.discord_rpc);
            ui.set_derleniyor(0);
            ui.set_derleme_oran(-1.0);
            ui.set_bildirim(if dd.ayar.port == Port::Ozel {
                t!("Port açılıyor.", "Starting the port.")
            } else {
                t!("larp açılıyor: Xbox Series {}. İlk açılışta shader hazırlığı uzun sürer.", "Starting larp as Xbox Series {}. The first start spends a while preparing shaders.",
                   if dd.ayar.series_x { "X" } else { "S" })
            }.into());
            if dd.ayar.kucul {
                ui.window().set_minimized(true);
            }
            let mon_no = dd.ayar.ek.get("ek_monitor").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
            if mon_no > 0 {
                let cercevesiz = dd.ayar.ek.get("ek_ekran").map_or(false, |v| v == "borderless" || v == "fullscreen");
                baslat::monitore_tasi(oyun.cocuk.id(), mon_no, cercevesiz);
            }
            let z = ui.as_weak();
            std::thread::spawn(move || {
                let kod = oyun.bekle();
                ana(&z, move |ui| ui.invoke_oyun_bitti(kod.unwrap_or(-1), kod.is_some()));
            });
        }
        Err(e) => {
            dd.son_cikis = e.clone();
            ui.set_bildirim(e.into());
        }
    }
}

/// Oyunun crashes.log'unun olabileceği yerler: paketin (profil dahil) data klasörü; Başka port'ta exe'nin yanı ve
/// larp'ın varsayılanı (%LOCALAPPDATA%\larp\data). `cokme_oku` yalnız az önce yazılmış kaydı alır.
fn cokme_adaylari(d: &Durum) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = Vec::new();
    if let Some(p) = &d.paket {
        v.push(p.data_dir());
        v.push(p.data_dir_varsayilan());
    }
    if d.ayar.port == Port::Ozel {
        if let Some(ust) = d.ayar.ozel_exe.as_deref().and_then(|e| e.parent()) {
            v.push(ust.join("data"));
            if let Some(kok) = ust.parent() {
                v.push(kok.join("data"));
            }
        }
        if let Some(l) = std::env::var_os("LOCALAPPDATA") {
            v.push(PathBuf::from(l).join("larp").join("data"));
        }
    }
    v.sort();
    v.dedup();
    v.into_iter().map(|d| d.join("7952987A").join("crashes.log")).collect()
}

fn oyun_bitti(ui: &AppWindow, kod: Option<i32>) {
    let d = durum();
    let mut dd = d.borrow_mut();
    dd.oyun_bizde = false;
    let acik = larp_acik();
    ui.set_oyun_acik(acik);
    discord_rpc::guncelle(acik, dd.ayar.discord_rpc);
    ui.set_derleniyor(0);
    ui.set_derleme_oran(-1.0);
    let larp_port = dd.ayar.port == Port::Larp;
    let logs = dd.paket.as_ref().map(|p| p.log_dir());
    let mut aciklama = baslat::cikis_aciklama(kod, if larp_port { logs.as_deref() } else { None }).unwrap_or_default();
    // crashes.log: çöken dosyaya göre daha kesin neden + çöken yer (hata bildirimi için)
    if !aciklama.is_empty() {
        let simdi = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        if let Some(c) = baslat::cokme_oku(&cokme_adaylari(&dd), simdi, 120) {
            if let Some(m) = baslat::cokme_aciklama(&c) {
                aciklama = m;
            }
            if let Some(y) = &c.yer {
                aciklama += &t!(" (Çöken yer: {})", " (Crashed at: {})", y);
            }
        }
    }
    if !aciklama.is_empty() && dd.bilgi.as_ref().map_or(false, |b| b.nvidia && b.heap == Some(false)) {
        aciklama += &t!(" NVIDIA shader belleği de ayarlı değil: Sistem sayfasından ayarla, çökmelerin çoğunu bu keser.",
                        " NVIDIA shader memory isn't set either: set it on the System page, it stops most crashes.");
    }
    dd.son_cikis = aciklama.clone();
    if larp_port {
        if dd.tus_bekliyor {
            if let Some(p) = dd.paket.as_ref() {
                if tus::yaz(&p.dir, &dd.tus).is_ok() {
                    let _ = tus::gimzzy_native_aim_yaz(&p.dir, dd.ayar.fare_1e1);
                    dd.tus_bekliyor = false;
                }
            }
        }
        if let (Some(l), Some(p)) = (&logs, dd.paket.as_ref()) {
            // Oturum sonu otomatik kayıt yedeği (yalnız kayıt değiştiyse alır, arka planda)
            let saves = kayit_dir(p);
            std::thread::spawn(move || { let _ = kayit::yedekle(&saves, "oturum-sonu"); });
            let onayar = dd.oyun_onayar.clone();
            if let Some(k) = gecmis::kaydet(l, &onayar, dd.ayar.series_x, &p.surum(), fg_carpani(p)) {
                ui.set_bildirim(t!("Oturum kaydedildi: {} dk, ortalama {:.0} fps, {} donma. Ayrıntı Rapor sayfasında.",
                                   "Session saved: {} min, {:.0} fps on average, {} freezes. Details on the Report page.", k.dakika, k.ort_fps, k.donma).into());
            }
        }
        dd.gecmis = gecmis::oku();
    }
    if !aciklama.is_empty() {
        ui.set_bildirim(aciklama.into());
    }
    // Gimzzy V4 F10 → Misc → Restart now: çıkış kodu 199, logu kenara alıp 1,5 sn sonra yeniden başlat
    if larp_port && kod == Some(199) {
        if let Some(l) = &logs {
            let _ = std::fs::copy(l.join("play.log"), l.join("play-before-restart.log"));
        }
        ui.set_bildirim(t!("Oyun yeniden başlatılıyor…", "Restarting the game…").into());
        drop(dd);
        let z = ui.as_weak();
        slint::Timer::single_shot(Duration::from_millis(1500), move || {
            if let Some(ui) = z.upgrade() {
                oyunu_baslat(&ui);
            }
        });
        return;
    }
    dd.derleme_tepe = 0;
    dd.derleme_bildirildi = false;
    dd.son_oturum = (usize::MAX, 0);
    oturum_yaz(ui, &mut dd);
    grafik_yaz(ui, &dd);
    rapor_yaz(ui, &dd);
    yardim_yaz(ui, &dd);
    ui.window().set_minimized(false);
}

/// Oyun açıkken 3 sn'de bir: boş RAM (ucuz), 30 sn'de bir VRAM, RAM dibe inince RAM yiyenler.
fn ornek_al(ui: &AppWindow) {
    let d = durum();
    let mut dd = d.borrow_mut();
    if let Some(b) = takilma::bos_ram() {
        let dip = dd.ornek.ram(b);
        let zaman = dd.son_agir_ornek.map_or(true, |t| t.elapsed() > Duration::from_secs(60));
        if dip && b < 3 << 30 && zaman {
            dd.son_agir_ornek = Some(Instant::now());
            let z = ui.as_weak();
            std::thread::spawn(move || {
                let (liste, _, _) = takilma::ram_yiyenler(4);
                let agir: Vec<(String, u64)> = liste.into_iter().map(|r| (r.ad, r.bayt)).collect();
                ana(&z, move |_| durum().borrow_mut().ornek.agir = agir);
            });
        }
    }
    let nvidia = dd.bilgi.as_ref().map_or(false, |b| b.nvidia);
    if nvidia && dd.son_vram_ornek.map_or(true, |t| t.elapsed() > Duration::from_secs(30)) {
        dd.son_vram_ornek = Some(Instant::now());
        let z = ui.as_weak();
        std::thread::spawn(move || {
            if let Some(o) = takilma::vram_oran() {
                ana(&z, move |_| durum().borrow_mut().ornek.vram(o));
            }
        });
    }
    if let Some(p) = &dd.paket {
        let onceki_tepe = dd.derleme_tepe;
        let ham = baslat::derleme_durumu(&p.log_dir());
        let acikca_bitti = ham.as_ref().is_some_and(|g| g.kalan == 0);
        let mut dg = ham.filter(|g| g.kalan > 0);
        if let Some(g) = dg.as_mut() {
            let t = dd.derleme_tepe.max(g.kalan);
            g.toplam = g.toplam.max(t);
            dd.derleme_tepe = t;
        } else if acikca_bitti {
            dd.derleme_tepe = 0;
            // Sadece larp loga gerçekten 0 kaldığını yazdıysa, büyük bir açılış derlemesiyse ve bu oturumda
            // henüz gönderilmediyse bildir (log penceresi kayıp None dönünce sahte bildirim spami olmaz).
            if onceki_tepe >= 500 && !dd.derleme_bildirildi {
                dd.derleme_bildirildi = true;
                bakim::bildirim_gonder(
                    &t!("Rampa · Shader hazırlığı bitti", "Rampa · Shaders ready"),
                    &t!("Shader derlemesi tamamlandı, oyuna dönebilirsin.", "Shader compilation finished, you can jump back in."),
                );
            }
        }
        let n = dg.as_ref().map_or(0, |g| g.kalan) as i32;
        if ui.get_derleniyor() != n {
            ui.set_derleniyor(n);
        }
        derleme_yaz(ui, dg.as_ref());
    }
}

/// Oyna sayfasındaki shader hazırlık kartı.
fn derleme_yaz(ui: &AppWindow, g: Option<&baslat::Derleme>) {
    let ornek = baslat::Derleme { toplam: 88716, kalan: 36452, isci: 15, hiz: 1570, ilk: false };
    let g = if std::env::var_os("RAMPA_TEST_DERLEME").is_some() { Some(&ornek) } else { g };
    let Some(g) = g else {
        ui.set_derleme_oran(-1.0);
        return;
    };
    ui.set_derleme_oran(g.yapilan() as f32 / g.toplam as f32);
    ui.set_derleme_sayi(format!("{} / {}", binlik(g.yapilan() as u64), binlik(g.toplam as u64)).into());
    ui.set_derleme_ilk(g.ilk);
    ui.set_derleme_nabiz(!ui.get_derleme_nabiz());
    let mut alt = vec![t!("{} işçi", "{} workers", g.isci)];
    if g.hiz > 0 {
        alt.push(t!("{}/sn", "{}/s", binlik(g.hiz as u64)));
    }
    if g.ilk {
        alt.push(t!("ilk açılış ~20–30 dk sürer · sonrakiler çok hızlı", "first launch takes ~20–30 min · later runs are fast"));
    } else if let Some(e) = g.eta() {
        alt.push(if e >= 90 { t!("~{} dk kaldı", "~{} min left", (e + 30) / 60) } else { t!("~{} sn kaldı", "~{} s left", e.max(1)) });
    }
    ui.set_derleme_alt(alt.join("  ·  ").into());
}

fn binlik(n: u64) -> String {
    let s = n.to_string();
    let ayr = if dil::en() { ',' } else { '.' };
    let mut o = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            o.push(ayr);
        }
        o.push(c);
    }
    o
}

// ---------------------------------------------------------------- eylemler

/// VODKA'nın eksik runtime'larını arka planda kurar (başlatıcının "Install All Missing"ı: bu kartta işe yarayanlar).
/// `elle`: Sistem'deki düğmeyle (her durumda bildirim); değilse açılışta sessiz, yalnız sonuç bildirilir.
fn vodka_runtime_tamamla(ui: &AppWindow, elle: bool) {
    let Some(dir) = durum().borrow().paket.as_ref().filter(|p| p.vodka()).map(|p| p.dir.clone()) else { return };
    static SURUYOR: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if SURUYOR.swap(true, Ordering::SeqCst) {
        if elle {
            ui.set_bildirim(t!("VODKA runtime'ları zaten kuruluyor.", "VODKA runtimes are already being installed.").into());
        }
        return;
    }
    if elle {
        ui.set_bildirim(t!("VODKA'nın eksik runtime'ları indiriliyor…", "Downloading VODKA's missing runtimes…").into());
    }
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let (kart, nvidia) = sistem::kart_bilgisi();
        let once: Vec<&str> = vodka::eksik_runtimeler_kart(&dir, nvidia, &kart).into_iter().map(|(_, a)| a).collect();
        let ek: Vec<&str> = ["DLSSRR", "DLSSINT8"].into_iter().filter(|b| vodka::gerekli_mi(b, nvidia, &kart)).collect();
        let z2 = z.clone();
        let r = if once.is_empty() {
            Ok(())
        } else {
            vodka::runtime_kur_ilerleme(&dir, None, &ek, move |ad| {
                let ad = ad.to_string();
                ana(&z2, move |ui| ui.set_bildirim(t!("VODKA runtime'ı indiriliyor: {ad}", "Downloading VODKA runtime: {ad}").into()));
            }, larp_acik)
        };
        let sonra: Vec<&str> = vodka::eksik_runtimeler_kart(&dir, nvidia, &kart).into_iter().map(|(_, a)| a).collect();
        SURUYOR.store(false, Ordering::SeqCst);
        let kurulan: Vec<&str> = once.iter().filter(|a| !sonra.contains(a)).copied().collect();
        ana(&z, move |ui| {
            let m = match (&r, kurulan.is_empty(), sonra.is_empty()) {
                (Err(e), _, _) => e.clone(),
                (Ok(()), _, true) if !kurulan.is_empty() => t!("VODKA runtime'ları tamam: {} kuruldu.", "VODKA runtimes complete: installed {}.", kurulan.join(", ")),
                (Ok(()), true, true) => t!("VODKA runtime'larının hepsi zaten kurulu.", "All VODKA runtimes are already installed."),
                (Ok(()), _, false) => t!("Şunlar inmedi: {}. İnternetini kontrol edip Sistem'den tekrar dene.", "These didn't download: {}. Check your connection and retry from System.", sonra.join(", ")),
                _ => String::new(),
            };
            if elle || !kurulan.is_empty() || r.is_err() {
                ui.set_bildirim(m.into());
            }
            kontrol_baslat(&ui);
        });
    });
}

fn heap_ayarla() {
    let d = durum();
    let dd = d.borrow();
    if let Some(p) = &dd.paket {
        // Yönetici ister: Windows izin penceresini kullanıcı onaylar (Gimzzy nvidia-profile.ps1 veya larp nv-profile).
        p.shader_heap_ayarla();
    }
}

fn onayar_uygula(ui: &AppWindow, i: usize) {
    if larp_acik() {
        ui.set_onayar_mesaj(t!("Oyun açıkken yazmıyorum (F10 üstüne yazar). Kapatınca tekrar bas.", "Not while the game runs (F10 would overwrite it). Press again after closing it.").into());
        ui.set_grafik_mesaj(t!("Oyun açıkken yazmıyorum. Kapatınca tekrar seç.", "Not while the game runs. Pick again after closing it.").into());
        ui.set_grafik_mesaj_hata(true);
        return;
    }
    let d = durum();
    let dd = d.borrow();
    let Some(p) = &dd.paket else { return };
    // Gimzzy: hazır ayar paketin ışın izleme ve grafik düzeyini de belirler
    if p.gimzzy() {
        let (isin, duzey) = secenek::gimzzy_onayar(i, grafik::ONAYAR.len());
        let _ = baslat::secenek_yaz(&p.dir, "ray_tracing", isin);
        let _ = baslat::secenek_yaz(&p.dir, "graphics", duzey);
    }
    match grafik::onayar_yaz(&p.ayar_dosyasi(), i, kart_turu(&dd), vram(&dd)) {
        Ok(()) => {
            ui.set_onayar_mesaj(SharedString::new());
            let t = tahmin::hesapla(&donanim(&dd), i, dd.ayar.series_x, kare_siniri(&dd), &dd.gecmis);
            let m = t!("{} seçildi: {} fps bekleniyor. Önceki ayarların settings.ini.rampa-yedek'te.", "{} selected: {} fps expected. Your old settings are in settings.ini.rampa-yedek.",
                       onayar_gorunen(i), fps_metin(&t));
            ui.set_grafik_mesaj(m.clone().into());
            ui.set_grafik_mesaj_hata(false);
            ui.set_bildirim(m.into());
            grafik_yaz(ui, &dd);
        }
        Err(e) => ui.set_onayar_mesaj(t!("Yazılamadı: {e}", "Could not write: {e}").into()),
    }
}

/// Klasik: Rampa'nın değiştirdiği bütün grafik ayarları oyunun/larp'ın kendi değerine döner.
fn klasik_uygula(ui: &AppWindow) {
    if larp_acik() {
        ui.set_grafik_mesaj(t!("Oyun açıkken yazmıyorum. Kapatınca tekrar seç.", "Not while the game runs. Pick again after closing it.").into());
        ui.set_grafik_mesaj_hata(true);
        return;
    }
    let d = durum();
    let mut dd = d.borrow_mut();
    let Some(p) = dd.paket.as_ref().map(|p| Paket { dir: p.dir.clone() }) else { return };
    // Klasik = paket kutudan çıktığı gibi (08.12, Yiğit): hem settings.ini hem Rampa'nın ek başlatma seçenekleri
    // (ek_cozunurluk, ek_ekran, ek_hdr, ek_vram vb.) hem de Gimzzy'nin options.ini'si stok değerlerine döner.
    if !dd.ayar.ek.is_empty() {
        dd.ayar.ek.clear();
        dd.ayar.yaz();
    }
    if p.gimzzy() {
        for (k, v) in [
            ("frame_rate", "60"),
            ("stream_budget", "default"),
            ("recording_threads", "default"),
            ("shader_wait", "full"),
            ("ray_tracing", "full"),
            ("graphics", "default"),
            ("detailed_log", "off"),
        ] {
            let _ = baslat::secenek_yaz(&p.dir, k, v);
        }
    }
    // VODKA paketinde options.ini yoktur, Rampa'nın akış bütçesi seçimiyle oluşur: Klasik VODKA'nın kendi bütçesine döner
    if p.vodka() && p.dir.join("options.ini").is_file() {
        let _ = baslat::secenek_yaz(&p.dir, "stream_budget", "default");
    }
    match grafik::klasik_yaz(&p.ayar_dosyasi(), grafik::Taban::of(&p)) {
        Ok(()) => {
            let m = t!("Klasik seçildi: tüm grafik ve başlatma ayarları paketin kutudan çıktığı haline döndü. Önceki ayarların settings.ini.klasik-oncesi'nde.",
                       "Classic selected: all graphics and launch settings reset to the package's out-of-the-box defaults. Your old settings are in settings.ini.klasik-oncesi.");
            ui.set_grafik_mesaj(m.clone().into());
            ui.set_grafik_mesaj_hata(false);
            ui.set_bildirim(m.into());
            grafik_yaz(ui, &dd);
            yardim_yaz(ui, &dd);
        }
        Err(e) => {
            ui.set_grafik_mesaj(t!("Yazılamadı: {e}", "Could not write: {e}").into());
            ui.set_grafik_mesaj_hata(true);
        }
    }
}

fn grafik_degistir(ui: &AppWindow, anahtar: &str, yon: i32) {
    if larp_acik() {
        ui.set_grafik_mesaj(t!("Oyun açıkken değiştirmiyorum: oyun kendi ayarını üstüne yazar. Kapatınca tekrar dene.", "Not while the game runs: it would overwrite the file. Try again after closing it.").into());
        ui.set_grafik_mesaj_hata(true);
        return;
    }
    let d = durum();
    if let Some(e) = secenek::bul(anahtar) {
        let mut dd = d.borrow_mut();
        let Some(p) = dd.paket.as_ref().map(|p| Paket { dir: p.dir.clone() }) else { return };
        let simdi = secenek::deger(&p, &dd.ayar, e);
        let i = e.degerler.iter().position(|x| x.0 == simdi).unwrap_or(0) as i32;
        let yeni = e.degerler[((i + yon).rem_euclid(e.degerler.len() as i32)) as usize].0;
        let sonuc = secenek::yaz(&p, &mut dd.ayar, e, yeni);
        dd.ayar.yaz();
        match sonuc {
            Ok(()) => {
                let ad = if dil::en() { e.ad.1 } else { e.ad.0 };
                ui.set_grafik_mesaj(t!("{}: {}. Oyunu bir sonraki açışında geçerli.", "{}: {}. Applies the next time you start the game.",
                                       ad, secenek::deger_adi(e, yeni)).into());
                ui.set_grafik_mesaj_hata(false);
            }
            Err(er) => {
                ui.set_grafik_mesaj(t!("Yazılamadı: {er}", "Could not write: {er}").into());
                ui.set_grafik_mesaj_hata(true);
            }
        }
        grafik_yaz(ui, &dd);
        return;
    }
    let dd = d.borrow();
    let Some(p) = &dd.paket else { return };
    let dondur = |v: &[String], simdi: &str| -> String {
        let i = v.iter().position(|x| x == simdi).unwrap_or(0) as i32;
        v[((i + yon).rem_euclid(v.len() as i32)) as usize].clone()
    };
    if anahtar == "rampa_vram" {
        // yalnız seçilen konsolda etkisi olanlar (oyunun kendi bütçesinin altı)
        let v: Vec<String> = baslat::vram_secenekleri(dd.ayar.series_x).iter().map(|b| b.to_string()).collect();
        let yeni = dondur(&v, &baslat::secenekler(&p.dir).akis_butcesi);
        let _ = baslat::secenek_yaz(&p.dir, "stream_budget", &yeni);
        let kart = vram(&dd);
        let ek = match baslat::VRAM_SINIR.iter().find(|(_, b)| *b == yeni) {
            Some((g, _)) if *g > 0 && kart > 0.0 && (*g as f32) > kart + 0.5 =>
                t!(" Dikkat: kartın {:.0} GB, bu sınır kartından büyük.", " Note: your card has {:.0} GB, this limit is bigger than your card.", kart),
            _ => String::new(),
        };
        ui.set_grafik_mesaj(t!("Akış bütçesi: {}. Oyunu bir sonraki açışında geçerli.{}", "Stream budget: {}. Applies the next time you start the game.{}",
                               baslat::vram_adi(&yeni), ek).into());
        ui.set_grafik_mesaj_hata(!ek.is_empty());
        grafik_yaz(ui, &dd);
        return;
    }
    if anahtar == "rampa_kare" {
        let sec: &[&str] = if p.gimzzy_v4() {
            &["30", "40", "60", "90", "120", "144"]
        } else if p.vodka() {
            &["default", "30", "40", "60"]
        } else {
            &["30", "40", "60"]
        };
        let v: Vec<String> = sec.iter().map(|s| s.to_string()).collect();
        let yeni = dondur(&v, &kare_hizi(p));
        kare_yaz(p, &yeni);
        let ad = if yeni == "default" { t!("oyunun kendi (30 fps)", "the game's own (30 fps)") } else { format!("{yeni} fps") };
        ui.set_grafik_mesaj(t!("Kare sınırı: {ad}. Oyunu bir sonraki açışında geçerli.", "Frame-rate cap: {ad}. Applies the next time you start the game.").into());
        ui.set_grafik_mesaj_hata(false);
        grafik_yaz(ui, &dd);
        return;
    }
    let dosya = p.ayar_dosyasi();
    let satirlar = grafik::satirlar_exe(&dosya, Some(&p.larp_exe()));
    let Some(s) = satirlar.iter().find(|s| s.anahtar == anahtar) else { return };
    let yeni = dondur(&s.degerler, &s.deger);
    let mut yaz = vec![(s.bolum, s.anahtar, yeni.clone())];
    let mut ek = String::new();
    // birbirine bağlı ayarlar: Rampa kendisi uyumlu tutar
    let kart = kart_turu(&dd);
    let fg_acik = |v: &str| v != "off" && v != "default";
    if anahtar == "frame_generation" && fg_acik(&yeni) {
        let olc = grafik::deger(&dosya, "upscaler");
        if olc == "off" || olc == "default" {
            let o = if kart == grafik::Kart::Diger { "fsr" } else { "dlss" };
            yaz.push(("picture", "upscaler", o.into()));
            ek = t!(" Kare üretimi ölçekleyici ister: ölçekleyiciyi {} yaptım.", " Frame generation needs an upscaler: set it to {}.", o.to_uppercase());
        }
        if grafik::deger(&dosya, "frame_generator") == "dlss" && kart != grafik::Kart::RtxYeni {
            yaz.push(("picture", "frame_generator", "fsr".into()));
            ek += &t!(" Kartın DLSS kare üretimini desteklemiyor: üreticiyi FSR yaptım.", " Your card can't do DLSS frame generation: set the generator to FSR.");
        }
    }
    if anahtar == "upscaler" && !fg_acik(&yeni) && fg_acik(&grafik::deger(&dosya, "frame_generation")) {
        yaz.push(("picture", "frame_generation", "off".into()));
        ek = t!(" Ölçekleyici kapalıyken kare üretimi çalışmaz: onu da kapattım.", " Frame generation can't work without an upscaler: turned it off too.");
    }
    if anahtar == "upscaler" && yeni == "dlss" && kart == grafik::Kart::Diger {
        ek = t!(" Dikkat: kartın DLSS desteklemiyor, FSR seç.", " Note: your card doesn't support DLSS, pick FSR.");
    }
    if anahtar == "frame_generator" && yeni == "dlss" && kart != grafik::Kart::RtxYeni {
        ek = t!(" Dikkat: DLSS kare üretimi yalnız RTX 40/50'de çalışır.", " Note: DLSS frame generation only works on RTX 40/50.");
    }
    match grafik::yaz(&dosya, &yaz) {
        Ok(()) => {
            ui.set_grafik_mesaj(format!("{}: {}.{ek}", s.ad, grafik::deger_adi(&yeni)).into());
            ui.set_grafik_mesaj_hata(!ek.is_empty() && ek.contains(t!("Dikkat", "Note").as_str()));
        }
        Err(e) => {
            ui.set_grafik_mesaj(t!("Yazılamadı: {e}", "Could not write: {e}").into());
            ui.set_grafik_mesaj_hata(true);
        }
    }
    grafik_yaz(ui, &dd);
}

fn grafik_duzelt(ui: &AppWindow) {
    if larp_acik() {
        ui.set_grafik_mesaj(t!("Oyun açıkken yazmıyorum. Kapatınca tekrar bas.", "Not while the game runs. Press again after closing it.").into());
        ui.set_grafik_mesaj_hata(true);
        return;
    }
    let d = durum();
    let dd = d.borrow();
    let Some(p) = &dd.paket else { return };
    let dosya = p.ayar_dosyasi();
    let sorun = grafik::tutarlilik_fg(&dosya, kart_turu(&dd), dlss_fg_destekli(&dd));
    let mut duz: Vec<_> = sorun.iter().flat_map(|s| s.duzeltme.clone()).collect();
    // dilih gölge blokları (#180): yalnız oyuncu Düzelt'e basınca
    if p.dilih() {
        duz.extend(grafik::dilih_golge(&dosya).map(|(_, d)| d).unwrap_or_default());
    }
    if duz.is_empty() {
        ui.set_grafik_mesaj(t!("Ayarlar zaten birbiriyle uyumlu.", "Settings already work together.").into());
        ui.set_grafik_mesaj_hata(false);
    } else {
        match grafik::yaz(&dosya, &duz) {
            Ok(()) => {
                ui.set_grafik_mesaj(t!("Düzeltildi: tüm uyumsuz ayarlar birbiriyle uyumlu hale getirildi.", "Fixed: all mismatched settings now work together.").into());
                ui.set_grafik_mesaj_hata(false);
            }
            Err(e) => {
                ui.set_grafik_mesaj(t!("Yazılamadı: {e}", "Could not write: {e}").into());
                ui.set_grafik_mesaj_hata(true);
            }
        }
    }
    grafik_yaz(ui, &dd);
    yardim_yaz(ui, &dd);
}

fn tus_kaydet(ui: &AppWindow, d: &mut Durum) {
    d.ayar.yaz();
    if let Some(p) = &d.paket {
        if larp_acik() {
            d.tus_bekliyor = true;
            ui.set_tus_mesaj(t!("Oyun açık: tuşlar oyun kapanınca yazılır. Oyunda F10 → Controls da var.", "The game is running: keys are written after it closes. F10 → Controls works in game too.").into());
            ui.set_tus_mesaj_hata(true);
            return;
        }
        d.tus_bekliyor = false;
        if let Err(e) = tus::yaz(&p.dir, &d.tus).and_then(|_| tus::gimzzy_native_aim_yaz(&p.dir, d.ayar.fare_1e1)) {
            ui.set_tus_mesaj(t!("Yazılamadı: {e}", "Could not write: {e}").into());
            ui.set_tus_mesaj_hata(true);
        }
    }
}

fn ram_kapat_hepsi(ui: &AppWindow) -> Vec<String> {
    let (liste, _, _) = takilma::ram_yiyenler(10);
    let mut kapanan = Vec::new();
    for r in liste.iter().filter(|r| r.kapatilabilir) {
        if takilma::kapat(&r.exe) {
            kapanan.push(r.ad.clone());
        }
    }
    ui.set_bildirim(if kapanan.is_empty() {
        t!("Kapatılacak büyük bir program yok.", "No big apps to close.")
    } else {
        t!("Kapatıldı: {}", "Closed: {}", kapanan.join(", "))
    }.into());
    kapanan
}

/// Yardım, teşhis ve kontrol satırlarındaki tuşlar.
fn yardim_eylem(ui: &AppWindow, id: &str) {
    let d = durum();
    if let Some(n) = id.strip_prefix("sayfa:").and_then(|s| s.parse::<i32>().ok()) {
        ui.set_sayfa(n);
        if n == 4 { ui.invoke_turkce_acildi(); } else { ui.invoke_sayfa_acildi(n); }
        return;
    }
    if let Some(n) = id.strip_prefix("onayar:").and_then(|s| s.parse::<usize>().ok()) {
        onayar_uygula(ui, n);
        return;
    }
    match id {
        "duzelt" => grafik_duzelt(ui),
        "paket_degistir" => ui.invoke_paket_degistir(),
        "surus_ac" => {
            {
                let mut dd = d.borrow_mut();
                dd.tus.klavye_surus = true;
                tus_kaydet(ui, &mut dd);
            }
            let dd = d.borrow();
            tus_yaz(ui, &dd);
            yardim_yaz(ui, &dd);
            ui.set_bildirim(t!("Klavye ile sürüş açıldı: araçta W gaz, S fren ve geri.", "Keyboard driving is on: W gas, S brake and reverse in vehicles.").into());
        }
        "oneri" => {
            let i = oneri(&d.borrow());
            onayar_uygula(ui, i);
        }
        "istem:keys" => {
            {
                let mut dd = d.borrow_mut();
                dd.ayar.istem = "keys".into();
                dd.ayar.kol = false;
                dd.ayar.yaz();
            }
            let dd = d.borrow();
            tus_yaz(ui, &dd);
            yardim_yaz(ui, &dd);
            ui.set_bildirim(t!("Oyunda klavye tuşları görünecek (oyunu yeniden açınca).", "The game will show keyboard keys (after restarting it).").into());
        }
        "kurulum" => {
            let a = eksik_adim(&d.borrow());
            kurulum_ac(ui, a.max(1));
        }
        "heap" => {
            heap_ayarla();
            kontrol_baslat(ui);
        }
        "optimize" => {
            ui.set_sayfa(1);
            ui.invoke_sayfa_acildi(1);
            ui.invoke_optimize();
        }
        "ramkapat" => {
            ram_kapat_hepsi(ui);
            ram_yaz(ui);
        }
        "doku" => {
            let dd = d.borrow();
            if let Some(p) = &dd.paket {
                let dosya = p.ayar_dosyasi();
                let simdi = grafik::deger(&dosya, "texture_detail");
                let yeni = match simdi.as_str() { "2 levels down" | "1 level down" => "2 levels down", _ => "1 level down" };
                if grafik::yaz(&dosya, &[("picture", "texture_detail", yeni.into())]).is_ok() {
                    ui.set_bildirim(t!("Doku ayrıntısı: {}.", "Texture detail: {}.", grafik::deger_adi(yeni)).into());
                }
                grafik_yaz(ui, &dd);
            }
        }
        _ => {}
    }
}

/// Tek tık optimize: işlemler arka planda (yönetici izni beklenebilir), sonuçlar adım adım.
fn optimize(ui: &AppWindow) {
    let d = durum();
    let dd = d.borrow();
    if dd.ayar.port == Port::Ozel {
        return;
    }
    let Some(p) = dd.paket.as_ref() else {
        kurulum_ac(ui, 1);
        return;
    };
    let dir = p.dir.clone();
    let b = dd.bilgi.clone().unwrap_or_default();
    drop(dd);
    ui.set_optimize_suruyor(true);
    ui.set_adimlar(model(vec![]));
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let mut adim: Vec<(i32, String)> = Vec::new();
        // 1) güç modu
        let g = sistem::kontrol_guc();
        match g {
            sistem::Guc::Iyi => adim.push((3, t!("Güç modu zaten yüksek", "Power mode is already high"))),
            sistem::Guc::Pilde => adim.push((1, t!("Laptop pilde: şarja tak, fps çok artar", "Laptop on battery: plug in, fps rises a lot"))),
            sistem::Guc::Dusuk => {
                if sistem::guc_yukselt() {
                    adim.push((0, t!("Güç modu yükseltildi (En iyi performans)", "Power mode raised (Best performance)")));
                } else {
                    adim.push((1, t!("Güç modu: Windows ayarlarını açtım, \"En iyi performans\"ı seç", "Power mode: opened Windows settings, pick \"Best performance\"")));
                }
            }
        }
        // 2) NVIDIA shader belleği (Gimzzy nvidia-profile.ps1 ve resmi larp nv-profile uyumlu)
        if b.nvidia {
            let paket = Paket::ac(&dir);
            let var = paket.as_ref().and_then(|p| p.shader_heap()).is_some();
            if var {
                adim.push((3, t!("NVIDIA shader belleği zaten 1024 MB", "NVIDIA shader memory is already 1024 MB")));
            } else if let Some(p) = &paket {
                ana(&z, |ui| ui.set_adimlar(model(vec![Adim { durum: 1, metin: t!("Windows izin soruyor: shader belleği için \"Evet\"e bas…", "Windows is asking: press \"Yes\" for shader memory…").into() }])));
                p.shader_heap_ayarla();
                if p.shader_heap().is_some() {
                    adim.push((0, t!("NVIDIA shader belleği 1024 MB yapıldı (takılma ve çökmeleri azaltır)", "NVIDIA shader memory set to 1024 MB (fewer stutters and crashes)")));
                } else {
                    adim.push((1, t!("Shader belleği ayarlanamadı: Windows izni verilmedi", "Shader memory not set: Windows permission was not given")));
                }
            }
        }
        // 2b) Windows: Game Bar arka plan kaydı kapalı, Oyun Modu açık (yalnız bu kullanıcı, geri alınabilir)
        if sistem::dvr_acik() {
            adim.push(if sistem::dvr_kapat() {
                (0, t!("Game Bar arka plan kaydı kapatıldı (GPU'ya pay kalır)", "Game Bar background recording off (frees GPU time)"))
            } else {
                (2, t!("Game Bar arka plan kaydı kapatılamadı", "Couldn't turn off Game Bar background recording"))
            });
        } else {
            adim.push((3, t!("Arka plan kaydı zaten kapalı", "Background recording already off")));
        }
        if !sistem::oyun_modu_acik() {
            adim.push(if sistem::oyun_modu_ac() {
                (0, t!("Windows Oyun Modu açıldı", "Windows Game Mode turned on"))
            } else {
                (2, t!("Windows Oyun Modu açılamadı", "Couldn't turn on Windows Game Mode"))
            });
        } else {
            adim.push((3, t!("Windows Oyun Modu zaten açık", "Windows Game Mode already on")));
        }
        // 3) akış bütçesi: kart belleği azsa
        if b.vram_gb > 0.0 && b.vram_gb < 7.5 {
            if baslat::secenekler(&dir).akis_butcesi == "default" {
                let mb = baslat::vram_oneri(b.vram_gb);
                let _ = baslat::secenek_yaz(&dir, "stream_budget", mb);
                adim.push((0, t!("Kart belleği az: akış bütçesi {} yapıldı", "Low graphics memory: stream budget set to {}", baslat::vram_adi(mb))));
            } else {
                adim.push((3, t!("Akış bütçesi zaten ayarlı", "Stream budget already set")));
            }
        }
        ana(&z, move |ui| {
            let d = durum();
            let dd = d.borrow_mut();
            // 4) grafik: Klasik (oyunun kendi ayarları) temel ayar, en kararlısı (07.12, Yiğit) + çakışan ayar düzeltme
            if let Some(p) = &dd.paket {
                let dosya = p.ayar_dosyasi();
                if grafik::klasik_yaz(&dosya, grafik::Taban::of(p)).is_ok() {
                    let sorun = grafik::tutarlilik_fg(&dosya, kart_turu(&dd), dlss_fg_destekli(&dd));
                    let duz: Vec<_> = sorun.iter().flat_map(|s| s.duzeltme.clone()).collect();
                    if !duz.is_empty() {
                        let _ = grafik::yaz(&dosya, &duz);
                    }
                    adim.push((0, t!("Grafik: Klasik (oyunun kendi ayarları, en kararlısı)", "Graphics: Classic (the game's own settings, the most stable)")));
                }
                // 5) kare üretimi / ölçekleyici: oyuncunun ve larp'ın kendi seçimi, kurulum dokunmaz
                // 6) klavye/fare düzeni
                if !p.dir.join("controls.ini").exists() || tus::gimzzy_eksik_baglar_var(&p.dir) {
                    let _ = tus::yaz(&p.dir, &dd.tus);
                    let _ = tus::gimzzy_native_aim_yaz(&p.dir, dd.ayar.fare_1e1);
                    adim.push((0, t!("Klavye/fare düzeni hazırlandı (hassasiyet 3, 1:1 fare, Sağ çubuk I/J/K/L)", "Keyboard/mouse layout ready (sensitivity 3, 1:1 mouse, Right stick I/J/K/L)")));
                }
            }
            // 7) RAM yiyenler: bilgi (kapatmak kullanıcıda)
            let (liste, bos, _) = takilma::ram_yiyenler(4);
            let kapat: Vec<_> = liste.iter().filter(|r| r.kapatilabilir).collect();
            if !kapat.is_empty() && bos < 8 << 30 {
                adim.push((1, t!("Arka planda RAM yiyor: {}. Oyna'ya basınca kapatmayı sorarım.", "Using RAM in the background: {}. I'll offer to close them when you press Play.",
                                 kapat.iter().map(|r| format!("{} {}", r.ad, sistem::gb(r.bayt))).collect::<Vec<_>>().join(", "))));
            } else {
                adim.push((3, t!("Boş RAM yeterli ({})", "Enough free RAM ({})", sistem::gb(bos))));
            }
            dd.ayar.yaz();
            ui.set_adimlar(model(adim.into_iter().map(|(d, m)| Adim { durum: d, metin: m.into() }).collect()));
            ui.set_optimize_suruyor(false);
            ui.set_bildirim(t!("Hazır. Oyna'ya basabilirsin.", "Ready. You can press Play.").into());
            drop(dd);
            kontrol_baslat(&ui);
        });
    });
}

// ---------------------------------------------------------------- güncellemeler

fn gunc_denetle(ui: &AppWindow, taze: bool) {
    if std::env::var_os("RAMPA_GUNCELLEME_YOK").is_some() {
        return;
    }
    ui.set_gunc_durum(t!("bakıyorum…", "checking…").into());
    let sas_kurulu = durum().borrow().paket.as_ref().map_or(false, |p| p.sas_cnf());
    let dilih_kurulu = durum().borrow().paket.as_ref().map_or(false, |p| p.dilih());
    let vodka_kurulu = durum().borrow().paket.as_ref().map_or(false, |p| p.vodka());
    let gimzzy_kurulu = durum().borrow().paket.as_ref().map_or(false, |p| p.gimzzy());
    let gimzzy_surum = durum().borrow().paket.as_ref().filter(|p| p.gimzzy()).map(|p| p.surum()).unwrap_or_default();
    let z = ui.as_weak();
    std::thread::spawn(move || {
        if taze {
            indir::taze_yenile_ac(true);
        }
        // Son haberler: öteki portların yeni sürümleri + PortWatch sıralama değişimleri (aşağıda l alındıktan sonra)
        let simdi = haber::simdi();
        let r = guncelle::kontrol();
        let l = indir::surumler(larp_indir::REPO, "RAMPA_LARP_BESLEME");
        // larp-dilih kendi deposundan güncellenir; resmi larp'ın sürümü dilih'e asla önerilmez (09.12: v0.6.31 resmi
        // v1.3.0-rc.1 UPDATE'ini dilih klasörüne açtı, 1.3.0 > 1.2.4.2 sanıldı)
        let dilih_l = if dilih_kurulu { indir::surumler(larp_indir::DILIH_REPO, "RAMPA_DILIH_BESLEME").ok() } else { None };
        let vodka_l = if vodka_kurulu { indir::surumler(vodka::REPO, "RAMPA_VODKA_BESLEME").ok() } else { None };
        let sas_l = if sas_kurulu {
            indir::surumler(larp_indir::SAS_REPO, "RAMPA_SAS_BESLEME").ok()
        } else {
            None
        };
        let mut port_haber: Vec<haber::Ek> = Vec::new();
        let mut son: Vec<(usize, String, i64)> = Vec::new();
        if let Ok(v) = &l {
            if let Some((t, z)) = haber::en_yeni(v) {
                // larp-amd aynı depodan (larpcity/larp) iner
                son.push((0, t.clone(), z));
                son.push((1, t, z));
            }
            if dilih_kurulu || vodka_kurulu || sas_kurulu || gimzzy_kurulu {
                port_haber.extend(haber::port_surumu("larp", v, simdi));
            }
        }
        for (no, ad, repo, env, kurulu) in [
            (4, "larp-dilih", larp_indir::DILIH_REPO, "RAMPA_DILIH_BESLEME", dilih_kurulu),
            (5, "VODKA", vodka::REPO, "RAMPA_VODKA_BESLEME", vodka_kurulu),
            (3, "SAS-CNF", larp_indir::SAS_REPO, "RAMPA_SAS_BESLEME", sas_kurulu),
        ] {
            if let Ok(v) = indir::surumler(repo, env) {
                if let Some((t, z)) = haber::en_yeni(&v) {
                    son.push((no, t, z));
                }
                if !kurulu {
                    port_haber.extend(haber::port_surumu(ad, &v, simdi));
                }
            }
        }
        // Gimzzy V4.5'ten beri Gitea'da (git.gtahub.st/gimzzy/GimzzyLarp): haber, port kartı ve güncelleme
        let gimzzy_l = indir::gitea_surumler(larp_indir::GIMZZY_KOK, "gimzzy-list").ok();
        if let Some(v) = &gimzzy_l {
            if let Some((t, z)) = haber::en_yeni(v) {
                son.push((2, t, z));
            }
            // kurulu Gimzzy'den yenisi çıktıysa da haber olur (derlemesi henüz yoksa güncelleme düğmesi çıkmaz)
            let yeni = v.iter().find(|s| !s.draft).is_some_and(|s| indir::yeni_mi(&s.tag_name, crate::larp::surum_etiketi(&gimzzy_surum)));
            if !gimzzy_kurulu || yeni {
                port_haber.extend(haber::port_surumu("Gimzzy", v, simdi));
            }
        }
        if let Ok(mut k) = PORT_SON_SURUM.lock() {
            *k = son;
        }
        port_haber.sort_by(|a, b| b.zaman.cmp(&a.zaman));
        let pw_haber = portwatch::getir().ok().map(|t| haber::pw_olaylari(&t, simdi));
        // katalogdaki modların yeni sürümleri (atom akışı: API istek sınırını yemez)
        for t in modlar::KATALOG {
            if let Some((e, Some(z))) = indir::atom_son(t.repo) {
                port_haber.extend(haber::mod_surumu(t.ad, &e, &z, simdi));
            }
        }
        let m = indir::son_surum(mfg::REPO, "RAMPA_MFG_BESLEME").ok();
        let h = indir::son_surum(helix::REPO, "RAMPA_HELIX_BESLEME").ok();
        if taze {
            indir::taze_yenile_ac(false);
        }
        ana(&z, move |ui| {
            haber_ek_yaz(&ui, Some(port_haber), pw_haber);
            let d = durum();
            let mut dd = d.borrow_mut();
            let mut hata = String::new();
            match r {
                Ok(s) => {
                    ui.set_rampa_yeni(s.as_ref().map(|s| s.tag_name.clone()).unwrap_or_default().into());
                    dd.rampa_surum = s;
                }
                // depo henüz yayında değilken 404 olağan: sessiz
                Err(e) if e.contains("404") => {}
                Err(e) => hata = e,
            }
            let mevcut = dd.paket.as_ref().map(|p| p.surum()).unwrap_or_default();
            let gimzzy = dd.paket.as_ref().map_or(false, |p| p.gimzzy()) || mevcut.starts_with("Gimzzy");
            let sas = dd.paket.as_ref().map_or(false, |p| p.sas_cnf()) || mevcut.starts_with("SAS-CNF");
            let dilih = dd.paket.as_ref().map_or(false, |p| p.dilih()) || mevcut.starts_with("larp-dilih");
            let dilih_bozuk = dd.paket.as_ref().map_or(false, |p| p.dilih_bozuk());
            // VODKA kendi deposundan güncellenir: resmi larp sürümü asla önerilmez
            let vodka = dd.paket.as_ref().map_or(false, |p| p.vodka()) || mevcut.starts_with("VODKA");
            match l {
                Ok(v) => {
                    let paket_amd = dd.paket.as_ref().and_then(|p| larp_indir::amd_mi(&p.dir));
                    let gpu_amd = dd.bilgi.as_ref().map_or(false, |b| sistem::amd_kart_mi(&b.kart, b.nvidia));
                    let amd = paket_amd.unwrap_or(false) || gpu_amd;
                    // AMD ekran kartında yanlışlıkla NVIDIA larp kuruluysa doğrudan larp-amd'ye geçiş önerilir
                    let yanlis_tur = gpu_amd && paket_amd == Some(false);
                    let yeni = if vodka {
                        vodka_l
                            .as_ref()
                            .and_then(|vv| larp_indir::vodka_sec(vv))
                            .map(|(t, _)| t)
                            .filter(|t| indir::yeni_mi(t, crate::larp::surum_etiketi(&mevcut)))
                    } else if dilih {
                        // dilih: yalnız dilih deposu; resmi larp güncellemesiyle bozulmuşsa aynı sürüm de "onar" için önerilir
                        dilih_l
                            .as_ref()
                            .and_then(|dv| larp_indir::dilih_sec(dv))
                            .map(|(t, _)| t)
                            .filter(|t| dilih_bozuk || indir::yeni_mi(t, crate::larp::surum_etiketi(&mevcut)))
                    } else if sas {
                        sas_l
                            .as_ref()
                            .and_then(|sv| larp_indir::sas_sec(sv))
                            .map(|(t, _)| t)
                            .filter(|t| indir::yeni_mi(t, crate::larp::surum_etiketi(&mevcut)))
                    } else if gimzzy {
                        // yalnız indirilebilir, özeti doğrulanan derleme varsa: yoksa oto güncelleme boşuna dönmesin
                        gimzzy_l
                            .as_ref()
                            .and_then(|g| larp_indir::gimzzy_sec(g))
                            .map(|(t, _)| t)
                            .filter(|t| indir::yeni_mi(t, crate::larp::surum_etiketi(&mevcut)))
                    } else {
                        larp_indir::sec(&v, amd, "UPDATE").map(|(t, _)| t)
                            .filter(|t| !gimzzy && !mevcut.is_empty() && (yanlis_tur || indir::yeni_mi(t, &mevcut)))
                    };
                    ui.set_larp_yeni(yeni.unwrap_or_default().into());
                    dd.larp_surumler = Some(v);
                }
                Err(e) => hata = e,
            }
            // eski sürüm elle seçildiyse ya da oto güncelleme kapalıysa: yenisi var ama kendiliğinden kurulmaz
            // bozuk dilih sabit/kapalı olsa da kendiliğinden onarılır: "sabit"/"kapalı" yazma
            if hata.is_empty() && !ui.get_larp_yeni().is_empty() && !dilih_bozuk {
                if larp_sabit_mi(&dd) {
                    hata = t!("larp {} sabit", "larp pinned to {}",
                              dd.ayar.larp_sabit.clone().unwrap_or_default());
                } else if !dd.ayar.oto_larp_gunc {
                    hata = t!("oto güncelleme kapalı", "auto-update off");
                }
            }
            ui.set_gunc_durum(hata.into());
            dd.mfg_son = m;
            dd.helix_son = h;
            mfg_yaz(&ui, &dd);
            helix_yaz(&ui, &dd);
            // uçtan uca deneme: RAMPA_TEST_GUNCELLE=rampa|larp bulunan güncellemeyi kendisi kurar
            let rampa_var = dd.rampa_surum.is_some();
            dd.son_denetim = Instant::now();
            // otomatik güncelleme: önce Rampa (yenisi açılınca larp'a kendisi bakar), sonra resmi larp
            if rampa_var && !ui.get_rampa_hazir() {
                dd.oto_rampa = true;
            // 10.12 Yiğit: "her portun güncel olmasına dikkat et": Gimzzy, larp-dilih ve SAS-CNF de kendiliğinden
            // güncellenir (larp_guncelle her portu kendi deposundan yeni klasöre kurar, ayar/kayıt/mod taşınır)
            } else if !rampa_var && !dilih_bozuk && dd.ayar.port != Port::Ozel && !ui.get_larp_yeni().is_empty() && dd.ayar.oto_larp_gunc && !larp_sabit_mi(&dd) {
                dd.oto_larp = true;
            } else if !rampa_var && dilih_bozuk && !ui.get_larp_yeni().is_empty() && !dd.dilih_onarim_denendi {
                // Rampa'nın kendi hatasıyla bozulan dilih kendiliğinden onarılır (yeni klasör, ayarlar taşınır);
                // oturumda bir kez: başarısızsa "güncelle" hapı kalır, oyuncu elle dener
                dd.dilih_onarim_denendi = true;
                dd.oto_larp = true;
                ui.set_bildirim(t!(
                    "Bu larp-dilih klasörüne yanlışlıkla resmi larp güncellemesi yazılmış (Rampa'nın hatası, özür). larp-dilih yeni klasöre temiz kuruluyor; ayarların, kayıtların ve modların taşınacak.",
                    "An official larp update was wrongly written into this larp-dilih folder (Rampa's bug, sorry). Reinstalling larp-dilih into a clean folder; your settings, saves and mods move over."
                ).into());
            }
            drop(dd);
            match std::env::var("RAMPA_TEST_GUNCELLE").as_deref() {
                Ok("rampa") if rampa_var => rampa_guncelle(&ui),
                Ok("larp") if !ui.get_larp_yeni().is_empty() => larp_guncelle(&ui),
                _ if std::env::var("RAMPA_TEST_MFG").as_deref() == Ok("kur") || std::env::var("RAMPA_TEST_MFG").as_deref() == Ok("kur-kaldir") => mfg_kur(&ui),
                _ if std::env::var_os("RAMPA_TEST_HELIX").is_some() => helix_kur(&ui),
                // RAMPA_TEST_FORK=0|1: paket penceresini açıp larp / larp-amd kartına kendiliğinden tıklar
                _ if std::env::var_os("RAMPA_TEST_FORK").is_some() => {
                    let f = std::env::var("RAMPA_TEST_FORK").ok().and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                    paket_ara(&ui, true);
                    let z = ui.as_weak();
                    slint::Timer::single_shot(Duration::from_millis(3000), move || {
                        if let Some(ui) = z.upgrade() {
                            paket_fork_indir(&ui, f);
                        }
                    });
                }
                _ => oto_guncelle(&ui),
            }
        });
    });
}

fn rampa_guncelle(ui: &AppWindow) {
    let d = durum();
    let Some(s) = d.borrow().rampa_surum.clone() else { return };
    let iptal = d.borrow().indir_iptal.clone();
    iptal.store(false, Ordering::Relaxed);
    ui.set_gunc_suruyor(true);
    ui.set_gunc_ilerleme(0.0);
    ui.set_gunc_metin(t!("Bağlanıyor…", "Connecting…").into());
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let z2 = z.clone();
        let mut son = Instant::now();
        let r = guncelle::indir_dogrula(&s, |al, top| {
            if son.elapsed() < Duration::from_millis(120) && al < top {
                return;
            }
            son = Instant::now();
            ana(&z2, move |ui| {
                let o = if top > 0 { al as f32 / top as f32 } else { 0.0 };
                ui.set_gunc_ilerleme(o);
                ui.set_gunc_metin(t!("Rampa indiriliyor · %{:.0}", "Downloading Rampa · {:.0}%", o * 100.0).into());
            });
        }, || iptal.load(Ordering::Relaxed));
        ana(&z, move |ui| {
            ui.set_gunc_suruyor(false);
            match r {
                Ok(yol) => {
                    durum().borrow_mut().rampa_exe = Some(yol);
                    ui.set_rampa_hazir(true);
                    ui.set_gunc_durum(t!("indirildi, imza doğru", "downloaded, signature OK").into());
                    ui.set_bildirim(t!("Rampa güncellemesi hazır: yukarıdaki \"Yeniden başlat\"a bas.", "Rampa update ready: press \"Restart\" at the top.").into());
                    oto_guncelle(&ui);
                    if std::env::var("RAMPA_TEST_GUNCELLE").as_deref() == Ok("rampa") {
                        rampa_yeniden(&ui);
                    }
                }
                Err(e) => ui.set_gunc_durum(e.into()),
            }
        });
    });
}

/// Otomatik güncelleme adımı. Oyun açıkken ya da bir indirme/kurulum sürerken hiçbir şey yapmaz:
/// Rampa kapanmaz, larp dosyaları değişmez. Oyun kapanınca 3 sn'lik saat yeniden çağırır.
fn oto_guncelle(ui: &AppWindow) {
    if std::env::var_os("RAMPA_OTO_GUNCELLEME_YOK").is_some() {
        return;
    }
    let d = durum();
    let (or, ol, bizde) = {
        let dd = d.borrow();
        (dd.oto_rampa, dd.oto_larp, dd.oyun_bizde)
    };
    if !or && !ol {
        return;
    }
    let mesgul = ui.get_gunc_suruyor() || ui.get_kurulum_indiriyor() || ui.get_derleme_oran() >= 0.0;
    if bizde || larp_acik() || mesgul {
        if !mesgul {
            ui.set_gunc_durum(if or {
                t!("Rampa güncellemesi oyun kapanınca kurulacak", "Rampa update installs when the game closes")
            } else {
                t!("larp {} oyun kapanınca kurulacak", "larp {} installs when the game closes", ui.get_larp_yeni())
            }.into());
        }
        return;
    }
    if or {
        if ui.get_rampa_hazir() {
            d.borrow_mut().oto_rampa = false;
            ui.set_bildirim(t!("Rampa güncelleniyor, birazdan yeniden açılacak…", "Updating Rampa, it reopens in a moment…").into());
            let z = ui.as_weak();
            // bildirimi okusun diye kısa bekleme
            slint::Timer::single_shot(Duration::from_millis(1500), move || {
                if let Some(ui) = z.upgrade() {
                    if !larp_acik() && !durum().borrow().oyun_bizde {
                        rampa_yeniden(&ui);
                    } else {
                        durum().borrow_mut().oto_rampa = true;
                    }
                }
            });
        } else {
            rampa_guncelle(ui);
        }
        return;
    }
    d.borrow_mut().oto_larp = false;
    if !ui.get_larp_yeni().is_empty() {
        // bozuk dilih onarımında açıklama gunc_denetle'de yazıldı
        if !d.borrow().paket.as_ref().is_some_and(|p| p.dilih_bozuk()) {
            ui.set_bildirim(t!("Yeni larp {} çıktı, kendiliğinden kuruluyor…", "New larp {} is out, installing it…", ui.get_larp_yeni()).into());
        }
        larp_guncelle(ui);
    }
}

fn rampa_yeniden(ui: &AppWindow) {
    let d = durum();
    let Some(yeni) = d.borrow().rampa_exe.clone() else { return };
    let Ok(mevcut) = std::env::current_exe() else { return };
    match guncelle::yerine_koy(&yeni, &mevcut) {
        Ok(()) => {
            let _ = Command::new(&mevcut).env_remove("RAMPA_TEST_GUNCELLE").spawn();
            let _ = slint::quit_event_loop();
        }
        Err(e) => {
            ui.set_gunc_durum(e.clone().into());
            ui.set_bildirim(e.into());
        }
    }
}

/// larp güncellemesi: UPDATE zip'i paketin üstüne açılır (ayarlar, önbellek, kayıtlar kalır).
/// Eski bir larp sürümü elle seçildi ve şu anki paket o sürüm: otomatik güncelleme onu ezmesin.
fn larp_sabit_mi(d: &Durum) -> bool {
    d.ayar.larp_sabit.as_deref().is_some_and(|s| d.paket.as_ref().is_some_and(|p| larp_indir::ayni_surum(&p.surum(), s)))
}

fn larp_guncelle(ui: &AppWindow) {
    if larp_acik() {
        ui.set_gunc_durum(t!("önce oyunu kapat", "close the game first").into());
        return;
    }
    let d = durum();
    // elle güncellemek: sabitlenmiş eski sürümden çıkılır
    if d.borrow().ayar.larp_sabit.is_some() {
        let mut dd = d.borrow_mut();
        dd.ayar.larp_sabit = None;
        dd.ayar.yaz();
    }
    let dd = d.borrow();
    if dd.paket.as_ref().is_some_and(|p| p.sas_cnf()) {
        drop(dd);
        sas_paket_indir(ui);
        return;
    }
    // VODKA: kendi deposundan yeni klasöre (ayarlar taşınır, runtime'lar VODKA'nın indiricisiyle)
    if dd.paket.as_ref().is_some_and(|p| p.vodka()) {
        drop(dd);
        vodka_paket_indir(ui, None);
        return;
    }
    // larp-dilih: kendi deposundan yeni klasöre kurulur (ayarlar, kayıtlar, modlar taşınır); resmi paket asla açılmaz
    if dd.paket.as_ref().is_some_and(|p| p.dilih()) {
        drop(dd);
        dilih_paket_indir(ui, None);
        return;
    }
    // Gimzzy: kendi deposundan (Gitea) yeni klasöre; ayarlar ve modlar taşınır
    if dd.paket.as_ref().is_some_and(|p| p.gimzzy()) {
        drop(dd);
        gimzzy_paket_indir(ui);
        return;
    }
    let (Some(p), Some(v)) = (dd.paket.as_ref(), dd.larp_surumler.as_ref()) else { return };
    let gpu_amd = dd.bilgi.as_ref().map_or(false, |b| sistem::amd_kart_mi(&b.kart, b.nvidia));
    let amd = larp_indir::amd_mi(&p.dir).unwrap_or(false) || gpu_amd;
    // AMD geçişinde veya eksik FSR/D3D12 DLL durumunda FULL paketi (kullanıcı ini'lerini koruyarak) açılır
    let fsr_eksik = amd && !p.bin().join("fsr").join("amd_fidelityfx_loader_dx12.dll").is_file();
    let d3d_eksik = !p.bin().join("D3D12").join("D3D12Core.dll").is_file();
    let tur = if fsr_eksik || d3d_eksik { "FULL" } else { "UPDATE" };
    let Some((tag, varlik)) = larp_indir::sec(v, amd, tur)
        .or_else(|| larp_indir::sec(v, amd, "UPDATE"))
    else { return };
    let dir = p.dir.clone();
    let iptal = dd.indir_iptal.clone();
    drop(dd);
    iptal.store(false, Ordering::Relaxed);
    ui.set_gunc_suruyor(true);
    ui.set_gunc_ilerleme(0.0);
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let z2 = z.clone();
        let mut son = Instant::now();
        let r = indir::indir(&varlik, &indir::indirme_dir(), |al, top| {
            if son.elapsed() < Duration::from_millis(120) && al < top {
                return;
            }
            son = Instant::now();
            ana(&z2, move |ui| {
                let o = if top > 0 { al as f32 / top as f32 } else { 0.0 };
                ui.set_gunc_ilerleme(o);
                ui.set_gunc_metin(t!("larp indiriliyor · %{:.0}", "Downloading larp · {:.0}%", o * 100.0).into());
            });
        }, || iptal.load(Ordering::Relaxed))
        .and_then(|zip| {
            let r = larp_indir::guncelle_ac(&zip, &dir);
            let _ = std::fs::remove_file(&zip);
            r
        });
        ana(&z, move |ui| {
            ui.set_gunc_suruyor(false);
            match r {
                Ok(_) => {
                    ui.set_larp_yeni("".into());
                    ui.set_gunc_durum(t!("larp {} kuruldu", "larp {} installed", tag).into());
                    let mut b = t!("larp {} kuruldu. Ayarların, önbelleğin ve Türkçe yaman yerinde.", "larp {} installed. Your settings, cache and Turkish patch are kept.", tag);
                    if larp_indir::yeniden_derler(&dir) {
                        b.push(' ');
                        b.push_str(&t!("Bu sürüm shader'ları bir kez yeniden hazırlar: ilk açılış uzun sürer (işlemciye göre 10-30 dk). Oyunu kapatmadan bir kez bitmesini bekle; sonraki açılışlar hızlıdır.", "This version rebuilds the shaders once: the first start takes long (10-30 min depending on the CPU). Let it finish once without closing the game; later starts are fast."));
                    }
                    ui.set_bildirim(b.into());
                    let d = durum();
                    let mut dd = d.borrow_mut();
                    let dir = dd.paket.as_ref().map(|p| p.dir.clone());
                    dd.paket = dir.as_deref().and_then(Paket::ac);
                    paket_yaz(&ui, &dd);
                    drop(dd);
                    kontrol_baslat(&ui);
                }
                Err(e) => ui.set_gunc_durum(e.into()),
            }
        });
    });
}

/// Kurulumda veya Paket değiştir penceresinde: seçilen forku kur (0: larp NVIDIA, 1: larp-amd AMD, 2: Gimzzy zip).
fn kurulum_indir(ui: &AppWindow) {
    let fork = ui.get_kurulum_fork();
    paket_fork_indir(ui, fork);
}

fn paket_fork_indir(ui: &AppWindow, fork: i32) {
    if fork == 2 {
        gimzzy_paket_indir(ui);
        return;
    }
    if fork == 3 {
        sas_paket_indir(ui);
        return;
    }
    if fork == 4 {
        dilih_paket_indir(ui, None);
        return;
    }
    if fork == 5 {
        vodka_paket_indir(ui, None);
        return;
    }
    larp_paket_indir(ui, fork == 1, None);
}

/// VODKA (`skuza-oss/vodka`) paketini tek tıkla indirir (GitHub SHA-256 özetiyle doğrular), açar, VODKA'nın kendi
/// runtime indiricisini çalıştırır (D3D12/DLSS/Streamline/MFG/FSR/SDL3, SHA + imza doğrulamalı) ve bağlar.
fn vodka_paket_indir(ui: &AppWindow, secim: Option<(String, indir::Varlik, bool)>) {
    let sabit = secim.as_ref().filter(|s| s.2).map(|s| s.0.clone());
    let secim = secim.map(|(t, v, _)| (t, v));
    if durum().borrow().indiriyor {
        ui.set_bildirim(t!("Bir indirme zaten sürüyor.", "A download is already running.").into());
        return;
    }
    let ust = larp_indir::otomatik_ust();
    if ui.get_kurulum() == 0 {
        ui.set_kurulum_fork(5);
        kurulum_ac(ui, 1);
    }
    let d = durum();
    let eski_oyun = d.borrow().paket.as_ref().and_then(|p| p.oyun_dir());
    let eski_dir = d.borrow().paket.as_ref().map(|p| p.dir.clone());
    let adaylar = d.borrow().adaylar.clone();
    let iptal = d.borrow().indir_iptal.clone();
    iptal.store(false, Ordering::Relaxed);
    d.borrow_mut().indiriyor = true;
    ui.set_kurulum_indiriyor(true);
    ui.set_kurulum_ilerleme(0.0);
    ui.set_kurulum_hata(false);
    ui.set_kurulum_bilgi("".into());
    ui.set_kurulum_ilerleme_metin(t!("VODKA sürümü kontrol ediliyor…", "Checking VODKA release…").into());
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let z2 = z.clone();
        let sonuc = (|| -> Result<(PathBuf, String, Option<bul::Aday>), String> {
            let (tag, varlik) = match secim.clone() {
                Some(x) => x,
                None => {
                    let v = indir::surumler(vodka::REPO, "RAMPA_VODKA_BESLEME")?;
                    larp_indir::vodka_sec(&v)
                        .ok_or_else(|| t!("VODKA sürümünde vodka-win64.zip bulunamadı.", "No vodka-win64.zip in the VODKA release."))?
                }
            };
            if let Some(i) = larp_indir::vodka_hazir_aday(&adaylar, &tag) {
                if let Some(a) = adaylar.get(i).cloned() {
                    return Ok((a.yol.clone(), tag, Some(a)));
                }
            }
            let mut son = Instant::now();
            let zip = indir::indir(&varlik, &indir::indirme_dir(), |al, top| {
                if son.elapsed() < Duration::from_millis(120) && al < top {
                    return;
                }
                son = Instant::now();
                let tag = tag.clone();
                ana(&z2, move |ui| {
                    let o = if top > 0 { al as f32 / top as f32 } else { 0.0 };
                    ui.set_kurulum_ilerleme(o);
                    ui.set_kurulum_ilerleme_metin(t!(
                        "VODKA {tag} indiriliyor · {} / {} · %{:.0}",
                        "Downloading VODKA {tag} · {} / {} · {:.0}%",
                        sistem::gb(al), sistem::gb(top), o * 100.0
                    ).into());
                });
            }, || iptal.load(Ordering::Relaxed))?;
            ana(&z2, |ui| ui.set_kurulum_ilerleme_metin(t!("Doğrulandı, açılıyor…", "Verified, unpacking…").into()));
            let kok = format!("VODKA-{tag}");
            let mut hedef = larp_indir::yeni_klasor_ad(&ust, &kok);
            if std::fs::create_dir_all(&hedef).is_err() {
                hedef = larp_indir::yeni_klasor_ad(&larp_indir::yedek_ust(), &kok);
            }
            let r = larp_indir::vodka_ac(&zip, &hedef);
            let _ = std::fs::remove_file(&zip);
            if r.is_err() {
                let _ = std::fs::remove_dir_all(&hedef);
            }
            r?;
            ana(&z2, |ui| {
                ui.set_kurulum_ilerleme(0.97);
                ui.set_kurulum_ilerleme_metin(t!(
                    "VODKA'nın runtime'ları hazırlanıyor (önceki sürümdekiler kopyalanıyor)…",
                    "Preparing VODKA's runtimes (copying the ones from the previous version)…"
                ).into())
            });
            // önceki VODKA'nın doğrulanmış runtime'ları kopyalanır, yalnız yeni/değişen iner; her adım ekranda süreyle
            let rt_bas = Instant::now();
            let eski_vodka = eski_dir.clone().filter(|e| vodka::klasoru(e));
            let z3 = z2.clone();
            let (kart, nvidia) = sistem::kart_bilgisi();
            let ek: Vec<&str> = ["DLSSRR", "DLSSINT8"].into_iter().filter(|b| vodka::gerekli_mi(b, nvidia, &kart)).collect();
            vodka::runtime_kur_ilerleme(&hedef, eski_vodka.as_deref(), &ek, move |ad| {
                let ad = ad.to_string();
                let sn = rt_bas.elapsed().as_secs();
                ana(&z3, move |ui| {
                    ui.set_kurulum_ilerleme_metin(t!(
                        "VODKA runtime'ı indiriliyor: {ad} · {}:{:02} (yavaş bağlantıda birkaç dakika sürebilir)",
                        "Downloading VODKA runtime: {ad} · {}:{:02} (can take a few minutes on a slow connection)",
                        sn / 60, sn % 60
                    ).into())
                });
            }, || iptal.load(Ordering::Relaxed))?;
            Ok((hedef, tag, None))
        })();
        ana(&z, move |ui| {
            let d = durum();
            d.borrow_mut().indiriyor = false;
            ui.set_kurulum_indiriyor(false);
            match sonuc {
                Ok((dir, tag, Some(hazir_aday))) => {
                    ui.set_kurulum(0);
                    if durum().borrow().paket.as_ref().map(|p| p.dir.clone()) == Some(dir) && !hazir_aday.zip {
                        ui.set_bildirim(t!("VODKA {tag} zaten kurulu ve seçili.", "VODKA {tag} is already installed and selected.").into());
                    } else {
                        aday_kur(&ui, hazir_aday);
                    }
                }
                Ok((dir, tag, None)) => {
                    let yeni_p = Paket::ac(&dir);
                    if let (Some(np), Some(oyun)) = (&yeni_p, &eski_oyun) {
                        if !np.oyun_var() {
                            let _ = np.oyun_yaz(oyun);
                        }
                    }
                    if let (Some(ed), Some(np)) = (eski_dir.as_deref().and_then(Paket::ac), &yeni_p) {
                        let _ = larp::ayar_tasi(&ed, np);
                        // 10.12: VODKA 0.4.15 -> 0.5.0'da Türkçe yama ve modlar eski klasörde kalmıştı
                        let _ = larp::eklenti_tasi(&ed, np, true);
                    }
                    let mut dd = d.borrow_mut();
                    dd.ayar.larp = Some(dir.clone());
                    dd.ayar.larp_sabit = sabit.clone();
                    dd.ayar.yaz();
                    dd.paket = yeni_p;
                    dd.tus = tus::oku(&dir);
                    paket_yaz(&ui, &dd);
                    ui.set_larp_yeni("".into());
                    let sonraki = eksik_adim(&dd);
                    drop(dd);
                    kurulum_ac(&ui, if sonraki == 0 { 3 } else { sonraki });
                    ui.set_kurulum_bilgi(t!("VODKA {tag} kuruldu: {}", "VODKA {tag} installed: {}", kisalt(&dir)).into());
                    ui.set_bildirim(t!(
                        "VODKA {tag} hazır. Rampa onu kendi başlatıcısı gibi açar; ayarların ve kayıtların taşındı.",
                        "VODKA {tag} ready. Rampa starts it like its own launcher does; your settings and saves moved over."
                    ).into());
                    kontrol_baslat(&ui);
                }
                Err(e) => {
                    ui.set_kurulum_hata(true);
                    ui.set_kurulum_bilgi(e.into());
                }
            }
        });
    });
}

/// larp-dilih (`RicerBoy/DropItLikeItsHot`) paketini tek tıkla indirir, SHA-256 doğrular, açar ve bağlar.
fn dilih_paket_indir(ui: &AppWindow, secim: Option<(String, indir::Varlik, bool)>) {
    let sabit = secim.as_ref().filter(|s| s.2).map(|s| s.0.clone());
    let secim = secim.map(|(t, v, _)| (t, v));
    if durum().borrow().indiriyor {
        ui.set_bildirim(t!("Bir indirme zaten sürüyor.", "A download is already running.").into());
        return;
    }
    let ust = larp_indir::otomatik_ust();
    if ui.get_kurulum() == 0 {
        ui.set_kurulum_fork(4);
        kurulum_ac(ui, 1);
    }
    let d = durum();
    let eski_oyun = d.borrow().paket.as_ref().and_then(|p| p.oyun_dir());
    let eski_dir = d.borrow().paket.as_ref().map(|p| p.dir.clone());
    let adaylar = d.borrow().adaylar.clone();
    let iptal = d.borrow().indir_iptal.clone();
    iptal.store(false, Ordering::Relaxed);
    d.borrow_mut().indiriyor = true;
    ui.set_kurulum_indiriyor(true);
    ui.set_kurulum_ilerleme(0.0);
    ui.set_kurulum_hata(false);
    ui.set_kurulum_bilgi("".into());
    ui.set_kurulum_ilerleme_metin(t!("larp-dilih sürümü kontrol ediliyor…", "Checking larp-dilih release…").into());
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let z2 = z.clone();
        let sonuc = (|| -> Result<(PathBuf, String, Option<bul::Aday>), String> {
            // eski sürüm penceresinden gelen seçim; yoksa en yenisi
            let (tag, varlik) = match secim.clone() {
                Some(x) => x,
                None => {
                    let v = indir::surumler(larp_indir::DILIH_REPO, "RAMPA_DILIH_BESLEME")?;
                    larp_indir::dilih_sec(&v)
                        .ok_or_else(|| t!("larp-dilih sürümünde zip paketi bulunamadı.", "No zip package in larp-dilih release."))?
                }
            };
            if let Some(i) = larp_indir::dilih_hazir_aday(&adaylar, &tag) {
                if let Some(a) = adaylar.get(i).cloned() {
                    return Ok((a.yol.clone(), tag, Some(a)));
                }
            }
            let mut son = Instant::now();
            let zip = indir::indir(&varlik, &indir::indirme_dir(), |al, top| {
                if son.elapsed() < Duration::from_millis(120) && al < top {
                    return;
                }
                son = Instant::now();
                let tag = tag.clone();
                ana(&z2, move |ui| {
                    let o = if top > 0 { al as f32 / top as f32 } else { 0.0 };
                    ui.set_kurulum_ilerleme(o);
                    ui.set_kurulum_ilerleme_metin(t!(
                        "larp-dilih {tag} indiriliyor · {} / {} · %{:.0}",
                        "Downloading larp-dilih {tag} · {} / {} · {:.0}%",
                        sistem::gb(al), sistem::gb(top), o * 100.0
                    ).into());
                });
            }, || iptal.load(Ordering::Relaxed))?;
            ana(&z2, |ui| ui.set_kurulum_ilerleme_metin(t!("Doğrulandı, açılıyor…", "Verified, unpacking…").into()));
            let kok = format!("larp-dilih-{tag}");
            let mut hedef = larp_indir::yeni_klasor_ad(&ust, &kok);
            if std::fs::create_dir_all(&hedef).is_err() {
                hedef = larp_indir::yeni_klasor_ad(&larp_indir::yedek_ust(), &kok);
            }
            let r = larp_indir::dilih_ac(&zip, &hedef, &tag);
            let _ = std::fs::remove_file(&zip);
            if r.is_err() {
                // yarım açılmış klasör kalmasın (yoksa her denemede yeni bir -N klasörü birikir)
                let _ = std::fs::remove_dir_all(&hedef);
            }
            r?;
            Ok((hedef, tag, None))
        })();
        ana(&z, move |ui| {
            let d = durum();
            d.borrow_mut().indiriyor = false;
            ui.set_kurulum_indiriyor(false);
            match sonuc {
                Ok((dir, tag, Some(hazir_aday))) => {
                    ui.set_kurulum(0);
                    // bilgisayardaki hazır klasöre geçildi: "güncelle" hapı kalmasın
                    ui.set_larp_yeni("".into());
                    if durum().borrow().paket.as_ref().map(|p| p.dir.clone()) == Some(dir) && !hazir_aday.zip {
                        ui.set_bildirim(t!("larp-dilih {tag} zaten kurulu ve seçili.", "larp-dilih {tag} is already installed and selected.").into());
                    } else {
                        aday_kur(&ui, hazir_aday);
                    }
                }
                Ok((dir, tag, None)) => {
                    let yeni_p = Paket::ac(&dir);
                    if let (Some(np), Some(oyun)) = (&yeni_p, &eski_oyun) {
                        if !np.oyun_var() {
                            let _ = np.oyun_yaz(oyun);
                        }
                    }
                    if let (Some(ed), Some(np)) = (eski_dir.as_deref().and_then(Paket::ac), &yeni_p) {
                        let _ = larp::ayar_tasi(&ed, np);
                        let _ = larp::eklenti_tasi(&ed, np, true);
                        // önceki dilih'in shader/pipeline önbelleği: yeni sürüm sıfırdan hazırlamasın
                        if ed.dilih() {
                            let _ = larp::dilih_onbellek_devral(&ed, np);
                        }
                    }
                    let mut dd = d.borrow_mut();
                    dd.ayar.larp = Some(dir.clone());
                    dd.ayar.larp_sabit = sabit.clone();
                    dd.ayar.yaz();
                    dd.paket = yeni_p;
                    dd.tus = tus::oku(&dir);
                    paket_yaz(&ui, &dd);
                    ui.set_larp_yeni("".into());
                    let sonraki = eksik_adim(&dd);
                    drop(dd);
                    kurulum_ac(&ui, if sonraki == 0 { 3 } else { sonraki });
                    ui.set_kurulum_bilgi(t!("larp-dilih {tag} kuruldu: {}", "larp-dilih {tag} installed: {}", kisalt(&dir)).into());
                    ui.set_bildirim(t!(
                        "larp-dilih {tag} hazır (DualSense, DLSS/bellek ve klavye/fare iyileştirmeleri dahil).",
                        "larp-dilih {tag} ready (includes DualSense, DLSS/memory and KBM fixes)."
                    ).into());
                    kontrol_baslat(&ui);
                }
                Err(e) => {
                    ui.set_kurulum_hata(true);
                    ui.set_kurulum_bilgi(e.into());
                }
            }
        });
    });
}

/// SAS-CNF (`SASKOMANDO/SAS-CNF-LARP-LAUNCHER`) paketini tek tıkla indirir, SHA-256 doğrular, açar ve bağlar.
fn sas_paket_indir(ui: &AppWindow) {
    if durum().borrow().indiriyor {
        ui.set_bildirim(t!("Bir indirme zaten sürüyor.", "A download is already running.").into());
        return;
    }
    let ust = larp_indir::otomatik_ust();
    if ui.get_kurulum() == 0 {
        ui.set_kurulum_fork(3);
        kurulum_ac(ui, 1);
    }
    let d = durum();
    let eski_oyun = d.borrow().paket.as_ref().and_then(|p| p.oyun_dir());
    let eski_dir = d.borrow().paket.as_ref().map(|p| p.dir.clone());
    let adaylar = d.borrow().adaylar.clone();
    let iptal = d.borrow().indir_iptal.clone();
    iptal.store(false, Ordering::Relaxed);
    d.borrow_mut().indiriyor = true;
    ui.set_kurulum_indiriyor(true);
    ui.set_kurulum_ilerleme(0.0);
    ui.set_kurulum_hata(false);
    ui.set_kurulum_bilgi("".into());
    ui.set_kurulum_ilerleme_metin(t!("SAS-CNF sürümü kontrol ediliyor…", "Checking SAS-CNF release…").into());
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let z2 = z.clone();
        let sonuc = (|| -> Result<(PathBuf, String, Option<bul::Aday>), String> {
            let v = indir::surumler(larp_indir::SAS_REPO, "RAMPA_SAS_BESLEME")?;
            let (tag, varlik) = larp_indir::sas_sec(&v)
                .ok_or_else(|| t!("SAS-CNF sürümünde zip paketi bulunamadı.", "No zip package in SAS-CNF release."))?;
            if let Some(i) = larp_indir::sas_hazir_aday(&adaylar, &tag) {
                if let Some(a) = adaylar.get(i).cloned() {
                    return Ok((a.yol.clone(), tag, Some(a)));
                }
            }
            let mut son = Instant::now();
            let zip = indir::indir(&varlik, &indir::indirme_dir(), |al, top| {
                if son.elapsed() < Duration::from_millis(120) && al < top {
                    return;
                }
                son = Instant::now();
                let tag = tag.clone();
                ana(&z2, move |ui| {
                    let o = if top > 0 { al as f32 / top as f32 } else { 0.0 };
                    ui.set_kurulum_ilerleme(o);
                    ui.set_kurulum_ilerleme_metin(t!(
                        "SAS-CNF {tag} indiriliyor · {} / {} · %{:.0}",
                        "Downloading SAS-CNF {tag} · {} / {} · {:.0}%",
                        sistem::gb(al), sistem::gb(top), o * 100.0
                    ).into());
                });
            }, || iptal.load(Ordering::Relaxed))?;
            ana(&z2, |ui| ui.set_kurulum_ilerleme_metin(t!("Doğrulandı, açılıyor…", "Verified, unpacking…").into()));
            let kok = format!("SAS-CNF-{tag}");
            let mut hedef = larp_indir::yeni_klasor_ad(&ust, &kok);
            if std::fs::create_dir_all(&hedef).is_err() {
                hedef = larp_indir::yeni_klasor_ad(&larp_indir::yedek_ust(), &kok);
            }
            let r = larp_indir::sas_ac(&zip, &hedef, &tag);
            let _ = std::fs::remove_file(&zip);
            r?;
            Ok((hedef, tag, None))
        })();
        ana(&z, move |ui| {
            let d = durum();
            d.borrow_mut().indiriyor = false;
            ui.set_kurulum_indiriyor(false);
            match sonuc {
                Ok((dir, tag, Some(hazir_aday))) => {
                    ui.set_kurulum(0);
                    if durum().borrow().paket.as_ref().map(|p| p.dir.clone()) == Some(dir) && !hazir_aday.zip {
                        ui.set_bildirim(t!("SAS-CNF {tag} zaten kurulu ve seçili.", "SAS-CNF {tag} is already installed and selected.").into());
                    } else {
                        aday_kur(&ui, hazir_aday);
                    }
                }
                Ok((dir, tag, None)) => {
                    let yeni_p = Paket::ac(&dir);
                    if let (Some(np), Some(oyun)) = (&yeni_p, &eski_oyun) {
                        if !np.oyun_var() {
                            let _ = np.oyun_yaz(oyun);
                        }
                    }
                    if let (Some(ed), Some(np)) = (eski_dir.as_deref().and_then(Paket::ac), &yeni_p) {
                        let _ = larp::ayar_tasi(&ed, np);
                        let _ = larp::eklenti_tasi(&ed, np, true);
                    }
                    let mut dd = d.borrow_mut();
                    dd.ayar.larp = Some(dir.clone());
                    dd.ayar.larp_sabit = None;
                    dd.ayar.yaz();
                    dd.paket = yeni_p;
                    dd.tus = tus::oku(&dir);
                    paket_yaz(&ui, &dd);
                    ui.set_larp_yeni("".into());
                    let sonraki = eksik_adim(&dd);
                    drop(dd);
                    kurulum_ac(&ui, if sonraki == 0 { 3 } else { sonraki });
                    ui.set_kurulum_bilgi(t!("SAS-CNF {tag} kuruldu: {}", "SAS-CNF {tag} installed: {}", kisalt(&dir)).into());
                    ui.set_bildirim(t!(
                        "SAS-CNF {tag} hazır (telefon YouTube/TikTok/DuckDuckGo + hava durumu yaması dahil).",
                        "SAS-CNF {tag} ready (includes in-game phone YouTube/TikTok/DuckDuckGo + weather fix)."
                    ).into());
                    kontrol_baslat(&ui);
                }
                Err(e) => {
                    ui.set_kurulum_hata(true);
                    ui.set_kurulum_bilgi(e.into());
                }
            }
        });
    });
}

/// Resmi larp / larp-amd paketini indirip geçer. `secim` yoksa en yeni sürüm (sabit sürüm kalkar); varsa elle
/// seçilen eski sürüm `(etiket, dosya, sabitle)`: `sabitle` true ise Rampa o sürümü otomatik güncellemez.
fn larp_paket_indir(ui: &AppWindow, amd: bool, secim: Option<(String, indir::Varlik, bool)>) {
    let etiket = if amd { "larp-amd" } else { "larp" };
    if durum().borrow().indiriyor {
        ui.set_bildirim(t!("Bir indirme zaten sürüyor.", "A download is already running.").into());
        return;
    }
    let sabit: Option<String> = secim.as_ref().and_then(|(t, _, s)| s.then(|| t.clone()));
    let sabit_yaz = |sabit: &Option<String>| {
        let d = durum();
        let mut dd = d.borrow_mut();
        if dd.ayar.larp_sabit != *sabit {
            dd.ayar.larp_sabit = sabit.clone();
            dd.ayar.yaz();
        }
    };
    // Tek tık: klasör sorulmaz. İstenen sürüm bilgisayarda (klasör ya da zip) zaten varsa indirmeden ona geçilir.
    let hazir = {
        let d = durum();
        let dd = d.borrow();
        match &secim {
            None => dd.larp_surumler.as_ref().and_then(|v| larp_indir::sec(v, amd, "FULL")).and_then(|(son, _)| {
                larp_indir::hazir_aday(&dd.adaylar, amd, &son).and_then(|i| dd.adaylar.get(i).cloned()).map(|a| (son, a))
            }),
            Some((tag, _, _)) => dd
                .adaylar
                .iter()
                .find(|a| !a.zip && larp_indir::amd_mi(&a.yol).unwrap_or(false) == amd && larp_indir::ayni_surum(&a.surum, tag))
                .cloned()
                .map(|a| (tag.clone(), a)),
        }
    };
    if let Some((son, a)) = hazir {
        sabit_yaz(&sabit);
        ui.set_paket_secici(false);
        if a.zip {
            aday_kur(ui, a);
        } else if durum().borrow().paket.as_ref().map(|p| p.dir.clone()) == Some(a.yol.clone()) {
            ui.set_bildirim(t!("{etiket} {son} zaten kurulu ve seçili.", "{etiket} {son} is already installed and selected.").into());
        } else {
            aday_kur(ui, a);
        }
        return;
    }
    let ust = larp_indir::otomatik_ust();
    if ui.get_kurulum() == 0 {
        ui.set_kurulum_fork(if amd { 1 } else { 0 });
        kurulum_ac(ui, 1);
    }
    let d = durum();
    let onceki = d.borrow().larp_surumler.clone();
    let eski_oyun = d.borrow().paket.as_ref().and_then(|p| p.oyun_dir());
    let eski_dir = d.borrow().paket.as_ref().map(|p| p.dir.clone());
    let iptal = d.borrow().indir_iptal.clone();
    iptal.store(false, Ordering::Relaxed);
    d.borrow_mut().indiriyor = true;
    ui.set_kurulum_indiriyor(true);
    ui.set_kurulum_ilerleme(0.0);
    ui.set_kurulum_hata(false);
    ui.set_kurulum_bilgi("".into());
    ui.set_kurulum_ilerleme_metin(t!("Sürüm bilgisi alınıyor…", "Getting release info…").into());
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let z2 = z.clone();
        let sonuc = (|| -> Result<PathBuf, String> {
            let v = match onceki { Some(v) => v, None => indir::surumler(larp_indir::REPO, "RAMPA_LARP_BESLEME")? };
            let (tag, varlik) = match secim.clone() {
                Some((t, v, _)) => (t, v),
                None => larp_indir::sec(&v, amd, "FULL").ok_or_else(|| t!("larp'ın sürümünde Windows paketi bulunamadı.", "No Windows package in larp's release."))?,
            };
            let mut son = Instant::now();
            let zip = indir::indir(&varlik, &indir::indirme_dir(), |al, top| {
                if son.elapsed() < Duration::from_millis(120) && al < top {
                    return;
                }
                son = Instant::now();
                let tag = tag.clone();
                ana(&z2, move |ui| {
                    let o = if top > 0 { al as f32 / top as f32 } else { 0.0 };
                    ui.set_kurulum_ilerleme(o);
                    ui.set_kurulum_ilerleme_metin(t!("{etiket} {tag} indiriliyor · {} / {} · %{:.0}", "Downloading {etiket} {tag} · {} / {} · {:.0}%",
                                                     sistem::gb(al), sistem::gb(top), o * 100.0).into());
                });
            }, || iptal.load(Ordering::Relaxed))?;
            ana(&z2, |ui| ui.set_kurulum_ilerleme_metin(t!("Doğrulandı, açılıyor…", "Verified, unpacking…").into()));
            // "Larp-v1.2.4" / "Larp-v1.2.4-amd": klasör adı sürümü söyler; İndirilenler'e yazılamazsa Rampa'nın klasörü
            let kok = format!("Larp-{tag}");
            let mut hedef = larp_indir::yeni_klasor_ad(&ust, &kok);
            if std::fs::create_dir_all(&hedef).is_err() {
                hedef = larp_indir::yeni_klasor_ad(&larp_indir::yedek_ust(), &kok);
            }
            let r = larp_indir::ac(&zip, &hedef);
            let _ = std::fs::remove_file(&zip);
            r?;
            Ok(hedef)
        })();
        ana(&z, move |ui| {
            let d = durum();
            d.borrow_mut().indiriyor = false;
            ui.set_kurulum_indiriyor(false);
            match sonuc {
                Ok(dir) => {
                    let yeni_p = Paket::ac(&dir);
                    if let (Some(np), Some(oyun)) = (&yeni_p, &eski_oyun) {
                        if !np.oyun_var() {
                            let _ = np.oyun_yaz(oyun);
                        }
                    }
                    if let (Some(ed), Some(np)) = (eski_dir.as_deref().and_then(Paket::ac), &yeni_p) {
                        let _ = larp::ayar_tasi(&ed, np);
                        let _ = larp::eklenti_tasi(&ed, np, true);
                    }
                    let mut dd = d.borrow_mut();
                    dd.ayar.larp = Some(dir.clone());
                    dd.ayar.larp_sabit = sabit.clone();
                    dd.ayar.yaz();
                    dd.paket = yeni_p;
                    dd.tus = tus::oku(&dir);
                    paket_yaz(&ui, &dd);
                    let sonraki = eksik_adim(&dd);
                    drop(dd);
                    kurulum_ac(&ui, if sonraki == 0 { 3 } else { sonraki });
                    ui.set_kurulum_bilgi(t!("{etiket} kuruldu: {}", "{etiket} installed: {}", kisalt(&dir)).into());
                    if let Some(s) = &sabit {
                        ui.set_bildirim(t!("larp {s} kuruldu ve seçildi. Rampa bu sürümü kendiliğinden güncellemez; en yeniye Sistem → Güncellemeler'den geçersin.",
                                           "larp {s} installed and selected. Rampa won't auto-update it; switch to the newest under System → Updates.").into());
                    }
                    kontrol_baslat(&ui);
                }
                Err(e) => {
                    ui.set_kurulum_hata(true);
                    ui.set_kurulum_bilgi(e.into());
                }
            }
        });
    });
}

/// Gimzzy (veya herhangi bir topluluk larp .zip'i): kullanıcının indirdiği .zip'i açar, kayıtları/oyunu taşır ve geçer.
fn gimzzy_zip_kur(ui: &AppWindow) {
    let Some(zip) = rfd::FileDialog::new()
        .set_title(t!("Gimzzy .zip dosyasını seç", "Select the Gimzzy .zip file"))
        .add_filter("Zip", &["zip"])
        .pick_file()
    else {
        return;
    };
    if !bul::larp_zip_mi(&zip) {
        let msg = t!("Bu zip geçerli bir Gimzzy / larp paketi içermiyor (bin\\larp.exe yok).", "This zip does not contain a valid Gimzzy / larp package (no bin\\larp.exe).");
        ui.set_bildirim(msg.clone().into());
        if ui.get_kurulum() == 1 {
            ui.set_kurulum_hata(true);
            ui.set_kurulum_bilgi(msg.into());
        }
        return;
    }
    gimzzy_zip_ac(ui, zip, false);
}

/// Gimzzy'yi kendi deposundan (Gitea) indirir: özeti doğrulanabilen derleme zip'i varsa İndirilenler'e iner ve
/// `gimzzy_zip_ac` ile kurulur (ayarlar, modlar eski paketten taşınır). Derleme yoksa zip seçtirilir.
fn gimzzy_paket_indir(ui: &AppWindow) {
    if durum().borrow().indiriyor {
        ui.set_bildirim(t!("Bir indirme zaten sürüyor.", "A download is already running.").into());
        return;
    }
    if ui.get_kurulum() == 0 {
        ui.set_kurulum_fork(2);
        kurulum_ac(ui, 1);
    }
    let d = durum();
    let iptal = d.borrow().indir_iptal.clone();
    iptal.store(false, Ordering::Relaxed);
    d.borrow_mut().indiriyor = true;
    ui.set_kurulum_indiriyor(true);
    ui.set_kurulum_ilerleme(0.0);
    ui.set_kurulum_hata(false);
    ui.set_kurulum_bilgi("".into());
    ui.set_kurulum_ilerleme_metin(t!("Gimzzy sürümü kontrol ediliyor…", "Checking Gimzzy release…").into());
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let z2 = z.clone();
        // Ok((zip, son etiket)): zip yoksa sürümün derlemesi henüz yüklenmemiş
        let r = (|| -> Result<(Option<PathBuf>, String), String> {
            let v = indir::gitea_surumler(larp_indir::GIMZZY_KOK, "gimzzy-list")?;
            let son_etiket = v.iter().find(|s| !s.draft).map(|s| s.tag_name.clone()).unwrap_or_default();
            let Some((tag, varlik)) = larp_indir::gimzzy_sec(&v) else { return Ok((None, son_etiket)) };
            let mut son = Instant::now();
            let zip = indir::indir_resmi_gitea(&varlik, larp_indir::GIMZZY_KOK, &larp_indir::otomatik_ust(), |al, top| {
                if son.elapsed() < Duration::from_millis(120) && al < top {
                    return;
                }
                son = Instant::now();
                let tag = tag.clone();
                ana(&z2, move |ui| {
                    let o = if top > 0 { al as f32 / top as f32 } else { 0.0 };
                    ui.set_kurulum_ilerleme(o);
                    ui.set_kurulum_ilerleme_metin(t!("Gimzzy {} indiriliyor · %{:.0}", "Downloading Gimzzy {} · {:.0}%", tag, o * 100.0).into());
                });
            }, || iptal.load(Ordering::Relaxed))?;
            Ok((Some(zip), tag))
        })();
        ana(&z, move |ui| {
            durum().borrow_mut().indiriyor = false;
            ui.set_kurulum_indiriyor(false);
            match r {
                Ok((Some(zip), _)) => gimzzy_zip_ac(&ui, zip, true),
                Ok((None, etiket)) => {
                    let m = if etiket.is_empty() {
                        t!("Gimzzy'nin indirilebilir derlemesi yok. Elindeki Gimzzy zip'ini seç.", "No downloadable Gimzzy build. Choose the Gimzzy zip you have.")
                    } else {
                        t!("Gimzzy {}'in hazır derlemesi henüz yüklenmedi (yalnız kaynak kod var). Elindeki Gimzzy zip'ini seç.",
                           "Gimzzy {} has no ready build uploaded yet (source only). Choose the Gimzzy zip you have.", etiket)
                    };
                    ui.set_kurulum_bilgi(m.clone().into());
                    ui.set_bildirim(m.into());
                    gimzzy_zip_kur(&ui);
                }
                Err(e) => {
                    ui.set_kurulum_hata(true);
                    ui.set_kurulum_bilgi(e.into());
                }
            }
        });
    });
}

/// Gimzzy zip'ini yanına açar ve paket yapar (eski paketin oyun yolu, ayarları, modları taşınır). `sil`: Rampa'nın
/// indirdiği zip açılınca silinir.
fn gimzzy_zip_ac(ui: &AppWindow, zip: PathBuf, sil: bool) {
    if ui.get_kurulum() == 0 {
        ui.set_kurulum_fork(2);
        kurulum_ac(ui, 1);
    }
    let d = durum();
    let eski_oyun = d.borrow().paket.as_ref().and_then(|p| p.oyun_dir());
    let eski_dir = d.borrow().paket.as_ref().map(|p| p.dir.clone());
    d.borrow_mut().indiriyor = true;
    ui.set_kurulum_indiriyor(true);
    ui.set_kurulum_ilerleme(0.5);
    ui.set_kurulum_hata(false);
    ui.set_kurulum_bilgi("".into());
    ui.set_kurulum_ilerleme_metin(t!("Gimzzy zip açılıyor…", "Unpacking Gimzzy zip…").into());
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let sonuc = bul::zip_ac(&zip);
        if sil && sonuc.is_ok() {
            let _ = std::fs::remove_file(&zip);
        }
        ana(&z, move |ui| {
            let d = durum();
            d.borrow_mut().indiriyor = false;
            ui.set_kurulum_indiriyor(false);
            match sonuc {
                Ok(dir) => {
                    let yeni_p = Paket::ac(&dir);
                    if let (Some(np), Some(oyun)) = (&yeni_p, &eski_oyun) {
                        if !np.oyun_var() {
                            let _ = np.oyun_yaz(oyun);
                        }
                    }
                    if let (Some(ed), Some(np)) = (eski_dir.as_deref().and_then(Paket::ac), &yeni_p) {
                        let _ = larp::ayar_tasi(&ed, np);
                        let _ = larp::eklenti_tasi(&ed, np, true);
                    }
                    let mut dd = d.borrow_mut();
                    dd.ayar.larp = Some(dir.clone());
                    dd.ayar.yaz();
                    dd.paket = yeni_p;
                    dd.tus = tus::oku(&dir);
                    paket_yaz(&ui, &dd);
                    let sonraki = eksik_adim(&dd);
                    drop(dd);
                    kurulum_ac(&ui, if sonraki == 0 { 3 } else { sonraki });
                    ui.set_kurulum_bilgi(t!("Gimzzy kuruldu: {}", "Gimzzy installed: {}", kisalt(&dir)).into());
                    kontrol_baslat(&ui);
                }
                Err(e) => {
                    ui.set_kurulum_hata(true);
                    ui.set_kurulum_bilgi(e.into());
                }
            }
        });
    });
}

/// MFG Unlocker: resmi GitHub sürümünden indir (SHA-256), larp'ın bin klasörüne kur.
fn mfg_kur(ui: &AppWindow) {
    let d = durum();
    let dd = d.borrow();
    if larp_acik() || dd.oyun_bizde {
        ui.set_mfg_mesaj(t!("Önce oyunu kapat.", "Close the game first.").into());
        ui.set_mfg_mesaj_hata(true);
        return;
    }
    let Some(bin) = dd.paket.as_ref().map(|p| p.bin()) else {
        kurulum_ac(ui, 1);
        return;
    };
    // RTX 40/50: indirme yok, larp'ın yerleşik açıcısı + DLSS 3x
    if baslat::YENI_KART.load(Ordering::Relaxed) && !dd.paket.as_ref().map_or(false, |p| p.gimzzy()) {
        let sonuc = mfg::yerlesik_ac(&bin);
        if let (Ok(()), Some(p)) = (&sonuc, dd.paket.as_ref()) {
            let kv = [("picture", "upscaler", "dlss".to_string()), ("picture", "frame_generation", "3x".to_string()),
                      ("picture", "frame_generator", "dlss".to_string())];
            let _ = grafik::yaz(&p.ayar_dosyasi(), &kv);
        }
        match sonuc {
            Ok(()) => {
                ui.set_mfg_mesaj(t!("Açıldı: larp'ın kendi kilit açıcısı, kare üretimi DLSS 3x. Oyunda F10 → Kare üretimi'nden 2x-6x seç.",
                                    "On: larp's own unlocker, frame generation DLSS 3x. In game, pick 2x-6x in F10 → Frame generation.").into());
                ui.set_mfg_mesaj_hata(false);
            }
            Err(e) => {
                ui.set_mfg_mesaj(e.into());
                ui.set_mfg_mesaj_hata(true);
            }
        }
        mfg_yaz(ui, &dd);
        grafik_yaz(ui, &dd);
        return;
    }
    let onceki = dd.mfg_son.clone();
    let iptal = dd.indir_iptal.clone();
    drop(dd);
    iptal.store(false, Ordering::Relaxed);
    ui.set_mfg_suruyor(true);
    ui.set_mfg_ilerleme(0.0);
    ui.set_mfg_mesaj("".into());
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let z2 = z.clone();
        let sonuc = (|| -> Result<String, String> {
            let s = match onceki { Some(s) => s, None => indir::son_surum(mfg::REPO, "RAMPA_MFG_BESLEME")? };
            let v = mfg::varlik(&s).ok_or_else(|| t!("MFG Unlocker sürümünde zip yok.", "No zip in the MFG Unlocker release."))?;
            let mut son = Instant::now();
            let zip = indir::indir(v, &indir::indirme_dir(), |al, top| {
                if son.elapsed() < Duration::from_millis(100) && al < top {
                    return;
                }
                son = Instant::now();
                ana(&z2, move |ui| ui.set_mfg_ilerleme(if top > 0 { al as f32 / top as f32 } else { 0.0 }));
            }, || iptal.load(Ordering::Relaxed))?;
            let r = mfg::kur(&zip, &bin, &s.tag_name);
            let _ = std::fs::remove_file(&zip);
            r?;
            // NVIDIA Streamline (bir kez, ~270 MB): larp'ın Streamline yolu ve mod bunu ister
            if !mfg::streamline_var(&bin) {
                ana(&z2, |ui| {
                    ui.set_mfg_mesaj(t!("NVIDIA Streamline indiriliyor (yaklaşık 270 MB, yalnız bir kez). Resmi NVIDIA sürümünden; Rampa içinden 5 dosya alır.",
                                        "Downloading NVIDIA Streamline (about 270 MB, only once) from NVIDIA's official release; Rampa takes 5 files from it.").into());
                    ui.set_mfg_mesaj_hata(false);
                    ui.set_mfg_ilerleme(0.0);
                });
                let sl = indir::son_surum(mfg::SL_REPO, "RAMPA_SL_BESLEME")?;
                let v = mfg::sl_varlik(&sl).ok_or_else(|| t!("Streamline sürümünde Windows zip'i yok.", "No Windows zip in the Streamline release."))?;
                let mut son = Instant::now();
                let zip = indir::indir(v, &indir::indirme_dir(), |al, top| {
                    if son.elapsed() < Duration::from_millis(150) && al < top {
                        return;
                    }
                    son = Instant::now();
                    ana(&z2, move |ui| ui.set_mfg_ilerleme(if top > 0 { al as f32 / top as f32 } else { 0.0 }));
                }, || iptal.load(Ordering::Relaxed))?;
                let r = mfg::sl_kur(&zip, &bin, &sl.tag_name);
                let _ = std::fs::remove_file(&zip);
                r?;
            }
            Ok(s.tag_name)
        })();
        ana(&z, move |ui| {
            ui.set_mfg_suruyor(false);
            match sonuc {
                Ok(tag) => {
                    ui.set_mfg_mesaj(t!("MFG Unlocker {} kuruldu. Şimdi \"DLSS 3x'e geç\"e bas, sonra oyunu aç.", "MFG Unlocker {} installed. Now press \"Switch to DLSS 3x\", then start the game.", tag).into());
                    ui.set_mfg_mesaj_hata(false);
                }
                Err(e) => {
                    ui.set_mfg_mesaj(e.into());
                    ui.set_mfg_mesaj_hata(true);
                }
            }
            let d = durum();
            let dd = d.borrow();
            mfg_yaz(&ui, &dd);
            grafik_yaz(&ui, &dd);
            // uçtan uca deneme: RAMPA_TEST_MFG=kaldir kurduktan sonra kaldırır
            if std::env::var("RAMPA_TEST_MFG").as_deref() == Ok("kur-kaldir") {
                drop(dd);
                let z = ui.as_weak();
                slint::Timer::single_shot(Duration::from_secs(3), move || {
                    if let Some(ui) = z.upgrade() {
                        ui.invoke_mfg_kaldir();
                    }
                });
            }
        });
    });
}

/// HelixSR FG: resmi GitHub sürümünden indir (SHA-256), HelixSR Scaler'ı larp'ın bin klasörüne kur.
fn helix_kur(ui: &AppWindow) {
    let d = durum();
    let dd = d.borrow();
    if larp_acik() || dd.oyun_bizde {
        ui.set_helix_mesaj(t!("Önce oyunu kapat.", "Close the game first.").into());
        ui.set_helix_mesaj_hata(true);
        return;
    }
    let Some(bin) = dd.paket.as_ref().map(|p| p.bin()) else {
        kurulum_ac(ui, 1);
        return;
    };
    if dd.paket.as_ref().map_or(false, |p| p.gimzzy()) && !helix::durum(&bin).kurulu {
        ui.set_helix_mesaj(t!("HelixSR Gimzzy'de denenmedi; resmi larp paketiyle kur.", "HelixSR is untested on Gimzzy; install it with the official larp package.").into());
        ui.set_helix_mesaj_hata(true);
        return;
    }
    let onceki = dd.helix_son.clone();
    let iptal = dd.indir_iptal.clone();
    let nvidia_rtx = dd.bilgi.as_ref().map_or(true, |b| grafik::kart_turu(&b.kart) != grafik::Kart::Diger);
    drop(dd);
    iptal.store(false, Ordering::Relaxed);
    ui.set_helix_suruyor(true);
    ui.set_helix_ilerleme(0.0);
    ui.set_helix_mesaj(t!("HelixSR indiriliyor (yaklaşık 300 MB). Resmi GitHub sürümünden; Rampa içinden yalnız kare üretimi kısmını alır.",
                          "Downloading HelixSR (about 300 MB) from its official GitHub release; Rampa takes only the frame generation part.").into());
    ui.set_helix_mesaj_hata(false);
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let z2 = z.clone();
        let sonuc = (|| -> Result<String, String> {
            let s = match onceki { Some(s) => s, None => indir::son_surum(helix::REPO, "RAMPA_HELIX_BESLEME")? };
            let v = helix::varlik(&s).ok_or_else(|| t!("HelixSR sürümünde zip yok.", "No zip in the HelixSR release."))?;
            let mut son = Instant::now();
            let zip = indir::indir(v, &indir::indirme_dir(), |al, top| {
                if son.elapsed() < Duration::from_millis(150) && al < top {
                    return;
                }
                son = Instant::now();
                ana(&z2, move |ui| ui.set_helix_ilerleme(if top > 0 { al as f32 / top as f32 } else { 0.0 }));
            }, || iptal.load(Ordering::Relaxed))?;
            let r = helix::kur(&zip, &bin, &s.tag_name, nvidia_rtx);
            let _ = std::fs::remove_file(&zip);
            r?;
            Ok(s.tag_name)
        })();
        ana(&z, move |ui| {
            ui.set_helix_suruyor(false);
            let d = durum();
            let dd = d.borrow();
            match sonuc {
                Ok(tag) => {
                    // kurunca kare üretimini hemen DLSS 3x yap: oyuncunun ayrıca bir şeye basması gerekmesin
                    let hazir = dd.paket.as_ref().map_or(false, |p| helix_ac(p, !nvidia_rtx).is_ok());
                    ui.set_helix_mesaj(if hazir {
                        t!("HelixSR FG {} kuruldu, kare üretimi DLSS 3x yapıldı. Oyunu aç; F10 → Kare üretimi'nden 2x-4x arası dene.",
                           "HelixSR FG {} installed and frame generation set to DLSS 3x. Start the game; try 2x to 4x in F10 → Frame generation.", tag)
                    } else {
                        t!("HelixSR FG {} kuruldu. \"DLSS 3x'e geç\"e bas, sonra oyunu aç.", "HelixSR FG {} installed. Press \"Switch to DLSS 3x\", then start the game.", tag)
                    }.into());
                    ui.set_helix_mesaj_hata(false);
                }
                Err(e) => {
                    ui.set_helix_mesaj(e.into());
                    ui.set_helix_mesaj_hata(true);
                }
            }
            helix_yaz(&ui, &dd);
            mfg_yaz(&ui, &dd);
            grafik_yaz(&ui, &dd);
        });
    });
}

/// HelixSR FG için larp ayarı: kare üretici DLSS 3x; ölçekleyici AMD/GTX'te FSR, RTX'te DLSS.
fn helix_ac(p: &larp::Paket, amd_veya_diger: bool) -> std::io::Result<()> {
    let olc = if amd_veya_diger { "fsr" } else { "dlss" };
    let kv = [("picture", "upscaler", olc.to_string()), ("picture", "frame_generation", "3x".to_string()),
              ("picture", "frame_generator", "dlss".to_string())];
    grafik::yaz(&p.ayar_dosyasi(), &kv)
}

fn teshis_kopyala(ui: &AppWindow) {
    let d = durum();
    let dd = d.borrow();
    let b = dd.bilgi.clone().unwrap_or_default();
    let mut modlar_aktif = Vec::new();
    if let Some(h) = modlar::hedef_bul(dd.paket.as_ref(), &dd.ayar) {
        for t in modlar::KATALOG {
            let md = modlar::durum(t, &h);
            if md.kurulu {
                modlar_aktif.push(format!(
                    "{} ({}{})",
                    t.ad,
                    md.surum,
                    if md.pasif { " · kapalı" } else { "" }
                ));
            }
        }
    }
    if let Some(p) = dd.paket.as_ref() {
        let bin = p.bin();
        if yama::durum(&bin).kurulu {
            modlar_aktif.push("Türkçe Yama".into());
        }
        if mfg::durum(&bin).kurulu {
            modlar_aktif.push("MFG Unlocker".into());
        }
        if helix::durum(&bin).kurulu {
            modlar_aktif.push("HelixSR FG".into());
        }
    }
    let metin = bakim::gizli_teshis_raporu(
        guncelle::SURUM,
        dd.paket.as_ref(),
        &b.kart,
        b.vram_gb,
        &b.surucu,
        b.ram_gb,
        b.sanal_gb,
        b.hags,
        b.avx2,
        &modlar_aktif,
        ui.get_rapor_ozet().as_str(),
        &dd.son_cikis,
    );
    match bakim::panoya_kopyala(&metin) {
        Ok(()) => ui.set_paket_mesaj(
            t!(
                "Gizli teşhis özeti panoya kopyalandı (kullanıcı adı ve yollar maskelendi).",
                "Redacted diagnostics summary copied to clipboard (username and paths masked)."
            )
            .into(),
        ),
        Err(e) => ui.set_paket_mesaj(e.into()),
    }
}

fn onbellek_aktar_ac(ui: &AppWindow) {
    let d = durum();
    let dd = d.borrow();
    if larp_acik() || dd.oyun_bizde {
        ui.set_bildirim(t!("Oyun açıkken önbellek aktarılmaz.", "Cannot import cache while the game is running.").into());
        return;
    }
    let Some(hedef) = dd.paket.as_ref().map(|p| p.cache_dir()) else {
        ui.set_bildirim(t!("Önce larp klasörünü seç.", "Choose the larp folder first.").into());
        return;
    };
    drop(dd);
    let Some(secilen) = klasor_sec(&t!(
        "Önbelleğini aktaracağın eski larp, Gimzzy veya Vertex klasörünü seç",
        "Choose the old larp, Gimzzy or Vertex folder to import shader cache from"
    )) else {
        return;
    };
    ui.set_bildirim(t!("Shader / pipeline önbelleği aktarılıyor…", "Importing shader / pipeline cache…").into());
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let r = bakim::onbellek_aktar(&secilen, &hedef);
        ana(&z, move |ui| {
            match r {
                Ok((n, b)) => {
                    ui.set_bildirim(
                        t!(
                            "Önbellek aktarıldı: {} dosya ({}). Sonraki açılışta daha az shader beklersin.",
                            "Cache imported: {} files ({}). Less shader compiling on next launch.",
                            n,
                            sistem::gb(b)
                        )
                        .into(),
                    );
                    kontrol_baslat(&ui);
                }
                Err(e) => ui.set_bildirim(e.into()),
            }
        });
    });
}

fn eski_kurulum_yenile(ui: &AppWindow, ac_pencere: bool) {
    let aktif = durum().borrow().paket.as_ref().map(|p| p.dir.clone());
    if ac_pencere {
        ui.set_eski_araniyor(true);
        ui.set_eski_mesaj("".into());
        ui.set_eski_mesaj_hata(false);
        ui.set_eski_pencere(true);
    }
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let liste = bakim::eski_kurulumlar(aktif.as_deref());
        ana(&z, move |ui| {
            let toplam: u64 = liste.iter().map(|e| e.boyut).sum();
            ui.set_eski_sayi(liste.len() as i32);
            ui.set_eski_boyut(sistem::gb(toplam).into());
            let satirlar: Vec<KayitSatir> = liste
                .iter()
                .map(|e| KayitSatir {
                    ad: format!("{} · {}", e.ad, sistem::gb(e.boyut)).into(),
                    ayrinti: kisalt(&e.yol).into(),
                    yedek: e.zip,
                })
                .collect();
            durum().borrow_mut().eski_kurulumlar = liste;
            ui.set_eski_satirlar(model(satirlar));
            ui.set_eski_araniyor(false);
        });
    });
}

fn paket_hazirla(ui: &AppWindow) {
    let d = durum();
    let Some((dir, loglar, ortam, ayar_dosyasi, vodka, oyun_dir)) = d.borrow().paket.as_ref().map(|p| {
        let o = vec![("LARP_DATA_DIR", p.data_dir()), ("LARP_CACHE_DIR", p.cache_dir())];
        (p.dir.clone(), p.log_dir(), o, p.ayar_dosyasi(), p.vodka(), p.oyun_dir())
    }) else { return };
    let basla = std::time::SystemTime::now();
    ui.set_paket_hazirlaniyor(true);
    ui.set_paket_mesaj("".into());
    let z = ui.as_weak();
    std::thread::spawn(move || {
        // VODKA'da zip-logs yok ve klasörüne Rampa dosyası konmaz: paketi Rampa yapar
        if vodka {
            let sonuc = bakim::hata_paketi(&dir, &loglar, &ayar_dosyasi, oyun_dir.as_deref());
            ana(&z, move |ui| {
                ui.set_paket_hazirlaniyor(false);
                match sonuc {
                    Ok(z) => {
                        ui.set_paket_mesaj(t!("Hazır: {}. Klasörü açtım.", "Ready: {}. Opened the folder.", z.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()).into());
                        let _ = Command::new("explorer").arg(format!("/select,{}", z.display())).spawn();
                    }
                    Err(e) => ui.set_paket_mesaj(t!("Hata paketi yapılamadı: {e}", "Couldn't make the bug report: {e}").into()),
                }
            });
            return;
        }
        // Gimzzy logları %APPDATA%'da: larp zip-logs paketin logs'una bakar, önce oraya kopyalanır
        if loglar != dir.join("logs") {
            let _ = std::fs::create_dir_all(dir.join("logs"));
            for e in std::fs::read_dir(&loglar).into_iter().flatten().flatten() {
                if e.path().extension().map_or(false, |x| x.eq_ignore_ascii_case("log")) {
                    let _ = std::fs::copy(e.path(), dir.join("logs").join(e.file_name()));
                }
            }
        }
        let mut c = Command::new(dir.join("bin").join("larp.exe"));
        c.arg("zip-logs").current_dir(&dir).envs(ortam);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            c.creation_flags(larp::CREATE_NO_WINDOW);
        }
        let ok = c.output().map(|o| o.status.success()).unwrap_or(false);
        // yalnız bu basışta yapılan zip (eski bir paket "hazır" diye gösterilmesin)
        let larp_zip = std::fs::read_dir(dir.join("logs")).ok().and_then(|r| {
            r.flatten()
                .filter(|e| e.path().extension().map_or(false, |x| x.eq_ignore_ascii_case("zip")))
                .filter(|e| e.metadata().and_then(|m| m.modified()).map_or(false, |t| t + Duration::from_secs(2) >= basla))
                .max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok())
                .map(|e| e.path())
        });
        // larp'ın zip-logs'u yoksa (Gimzzy gibi eski taban) ya da olmadıysa paketi Rampa yapar
        let sonuc = match larp_zip {
            Some(z) if ok => Ok(z),
            _ => bakim::hata_paketi(&dir, &loglar, &ayar_dosyasi, oyun_dir.as_deref()),
        };
        ana(&z, move |ui| {
            ui.set_paket_hazirlaniyor(false);
            match sonuc {
                Ok(z) => {
                    ui.set_paket_mesaj(t!("Hazır: {}. Klasörü açtım.", "Ready: {}. Opened the folder.", z.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()).into());
                    let _ = Command::new("explorer").arg(format!("/select,{}", z.display())).spawn();
                }
                Err(e) => ui.set_paket_mesaj(t!("Hata paketi yapılamadı: {e}", "Couldn't make the bug report: {e}").into()),
            }
        });
    });
}

fn onbellek_temizle_sor(ui: &AppWindow) {
    let d = durum();
    let dd = d.borrow();
    let Some(p) = &dd.paket else { return };
    if larp_acik() || dd.oyun_bizde {
        ui.set_bildirim(t!("Oyun açıkken önbellek silinmez.", "The cache can't be cleared while the game runs.").into());
        return;
    }
    let boy = dd.bilgi.as_ref().map(|b| b.onbellek).unwrap_or(0);
    let _ = p;
    drop(dd);
    d.borrow_mut().onay = Some("onbellek".into());
    ui.set_onay_baslik(t!("Shader önbelleği silinsin mi?", "Clear the shader cache?").into());
    ui.set_onay_metin(t!("{} silinecek ve geri alınamaz. Sonraki açılışta larp tüm shader'ları baştan hazırlar: ilk saatlerde yine takılma olur. Yalnız disk dolduysa ya da larp güncellemesinden sonra oyun sürekli çöküyorsa sil.",
                         "{} will be deleted and can't be undone. Next start larp prepares every shader again: expect stutters again early on. Only clear it if your disk is full or the game keeps crashing after a larp update.",
                         sistem::gb(boy)).into());
    ui.set_onay_tus(t!("Evet, sil", "Yes, delete").into());
    ui.set_onay_acik(true);
}

fn onay_evet(ui: &AppWindow) {
    let d = durum();
    let is = d.borrow_mut().onay.take();
    ui.set_onay_acik(false);
    if is.as_deref() != Some("onbellek") {
        return;
    }
    let Some(dir) = d.borrow().paket.as_ref().map(|p| p.cache_dir()) else { return };
    if larp_acik() {
        return;
    }
    ui.set_bildirim(t!("Önbellek siliniyor…", "Clearing the cache…").into());
    let z = ui.as_weak();
    std::thread::spawn(move || {
        let r = std::fs::remove_dir_all(&dir).or_else(|e| if e.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(e) });
        let _ = std::fs::create_dir_all(&dir);
        ana(&z, move |ui| {
            ui.set_bildirim(match r {
                Ok(()) => t!("Önbellek silindi. İlk açılışta shader'lar yeniden hazırlanacak.", "Cache cleared. Shaders will be prepared again on the next start."),
                Err(e) => t!("Önbellek silinemedi: {e}", "Couldn't clear the cache: {e}"),
            }.into());
            kontrol_baslat(&ui);
        });
    });
}

// ---------------------------------------------------------------- başlangıç

/// Arayüz dilini değiştirir (None: Windows dili), seçimi rampa.ini'ye yazar ve Rust'tan gelen tüm metinleri
/// yeni dilde yeniden doldurur.
fn dil_degistir(ui: &AppWindow, secim: Option<dil::Dil>) {
    let yeni = secim.unwrap_or_else(dil::sistem_dili);
    let d = durum();
    let mut dd = d.borrow_mut();
    let ayni = dd.ayar.dil == secim && dil::aktif() == yeni;
    dd.ayar.dil = secim;
    dd.ayar.yaz();
    if ayni {
        return;
    }
    dil::ayarla(yeni);
    ui.set_ingilizce(yeni != dil::Dil::Tr);
    // Türkçe sekmesi yalnız Türkçe arayüzde var: o sayfadayken dil değişirse Oyna'ya dön
    if yeni != dil::Dil::Tr && ui.get_sayfa() == 4 {
        ui.set_sayfa(0);
    }
    // Rust'tan gelen metinleri yeni dilde yeniden yaz
    dd.derleme_tepe = 0;
    dd.derleme_bildirildi = false;
    dd.son_oturum = (usize::MAX, 0);
    paket_yaz(ui, &dd);
    oturum_yaz(ui, &mut dd);
    yama_yenile(ui, &dd);
    tus_yaz(ui, &dd);
    rapor_yaz(ui, &dd);
    modlar_yaz(ui, &dd);
    yardim_yaz(ui, &dd);
    ui.set_tema_etiket(tema_etiket(&dd.ayar).into());
    ayarlar_yaz(ui, &dd.ayar);
    drop(dd);
    ui.set_bildirim("".into());
    ui.set_grafik_mesaj("".into());
    ui.set_tus_mesaj("".into());
    ui.set_adimlar(model(vec![]));
    kontrol_baslat(ui);
    ram_yaz(ui);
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
    // kaynak denetimi (araclar\izci.ps1): pencere açılmaz, rapor dosyaya, çıkış kodu 0/1
    let argv: Vec<String> = std::env::args().collect();
    if let Some(i) = argv.iter().position(|a| a == "--denetle") {
        let rapor = argv.get(i + 1).map(PathBuf::from).unwrap_or_else(|| indir::indirme_dir().join("denetim").join("rapor.json"));
        std::process::exit(denetle::calistir(&rapor));
    }
    // beklenmedik kapanma (panik) iz bırakmıyordu (09.12 Yiğit: "kendi kendine kapandı?"): nedeni, yeri ve yığın
    // %LOCALAPPDATA%\Rampa\cokme.log'a yazılır (son ~200 KB tutulur)
    let onceki = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |bilgi| {
        if let Some(d) = std::env::var_os("LOCALAPPDATA").map(|l| PathBuf::from(l).join("Rampa")) {
            let _ = std::fs::create_dir_all(&d);
            let yol = d.join("cokme.log");
            if std::fs::metadata(&yol).is_ok_and(|m| m.len() > 200_000) {
                let _ = std::fs::rename(&yol, d.join("cokme.eski.log"));
            }
            let zaman = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |z| z.as_secs());
            let is = std::thread::current().name().unwrap_or("?").to_string();
            let metin = format!("=== {} · Rampa {} · iş parçacığı {is}
{bilgi}
{}

", gecmis::tarih(zaman), env!("CARGO_PKG_VERSION"),
                                std::backtrace::Backtrace::force_capture());
            use std::io::Write;
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&yol) {
                let _ = f.write_all(metin.as_bytes());
            }
        }
        onceki(bilgi);
    }));
    guncelle::eskiyi_temizle();
    let mut ayar = Ayar::oku();
    larp_indir::ust_ayarla(ayar.indirme_ust.clone());
    let (yeni, yeni_yaz) = yenilik::kur(&mut ayar);
    // oyuncu profili: listede olmayan (elle silinmiş) profil seçiliyse varsayılana dönülür
    let profil_yok = !ayar.profil.is_empty() && !ayar.profiller.iter().any(|x| x == &ayar.profil);
    if profil_yok {
        ayar.profil.clear();
    }
    profil::ayarla(&ayar.profil);
    if yeni_yaz || profil_yok {
        ayar.yaz();
    }
    // dil: RAMPA_TEST_DIL (ekran görüntüsü, herhangi bir kod) > rampa.ini > Windows dili
    let arayuz_dili = std::env::var("RAMPA_TEST_DIL")
        .ok()
        .and_then(|k| dil::Dil::kodtan(&k))
        .or(ayar.dil)
        .unwrap_or_else(dil::sistem_dili);
    // %125-150 ölçekli dizüstünde pencere ekrandan taşmasın: ölçek pencere kurulmadan önce belirlenir
    let ekran_alani = pencere::hazirla(ayar.olcek);
    // ekran görüntüsü: dilih hazırlık penceresi tek başına, örnek değerlerle (RAMPA_TEST_HAZIRLIK=1)
    if std::env::var_os("RAMPA_TEST_HAZIRLIK").is_some() {
        let w = HazirlikPencere::new()?;
        // çeviri seçimi pencere (platform) kurulduktan sonra
        dil::ayarla(arayuz_dili);
        let g = std::env::var("RAMPA_TEST_GORUNUM").unwrap_or_else(|_| ayar.gorunum.clone());
        w.global::<T>().set_sade(g == "sade");
        w.set_ingilizce(arayuz_dili != dil::Dil::Tr);
        let i = dilih::Ilerleme { asama: "pipelines".into(), yapilan: 31_480, toplam: 83_799, kalan_sn: 16 * 60 };
        w.set_oran(i.yapilan as f32 / i.toplam as f32);
        w.set_asama(dilih::asama_adi(&i.asama).into());
        w.set_sayi(format!("{} / {}", binlik(i.yapilan), binlik(i.toplam)).into());
        w.set_kalan(dilih::kalan_metni(&i).into());
        w.set_nabiz(true);
        return w.run();
    }
    // ekran görüntüsü: paylaşım profili penceresi tek başına, örnek diff ile (RAMPA_TEST_PAYLASIM=1)
    if std::env::var_os("RAMPA_TEST_PAYLASIM").is_some() {
        let w = PaylasimPencere::new()?;
        dil::ayarla(arayuz_dili);
        let g = std::env::var("RAMPA_TEST_GORUNUM").unwrap_or_else(|_| ayar.gorunum.clone());
        w.global::<T>().set_sade(g == "sade");
        w.set_ingilizce(arayuz_dili != dil::Dil::Tr);
        let test = std::env::var("RAMPA_TEST_PAYLASIM").unwrap_or_default();
        let disa = test.eq_ignore_ascii_case("disa");
        let qr = test.eq_ignore_ascii_case("qr");
        w.set_mod(if disa || qr { 0 } else { 1 });
        w.set_kod("RAMPA2:ornek-profil-kodu".into());
        w.set_ozet("3 grafik · 2 tuş · 1 mod".into());
        w.set_mesaj(t!("Profil: 3050 4GB · port: vodka. Satırları gözden geçir; istemediğini kapat.", "Profile: 3050 4GB · port: vodka. Review the rows and uncheck what you don't want.").into());
        let satir = |tur, baslik, ad: &str, mevcut: &str, profil: &str, durum: &str, secili, secilebilir| PaylasimSatir {
            tur,
            baslik,
            ad: ad.into(),
            mevcut: mevcut.into(),
            profil: profil.into(),
            durum: durum.into(),
            secili,
            secilebilir,
        };
        w.set_satirlar(model(vec![
            satir(4, true, "GRAFİK", "", "", "", false, false),
            satir(0, false, "Yumuşak gölgeler", "Ultra", "Low", "", true, true),
            satir(0, false, "Doku kalitesi", "Yüksek", "Orta", "", true, true),
            satir(0, false, "Işın izlemeli güneş gölgesi", "Açık", "Kapalı", "", true, true),
            satir(4, true, "TUŞLAR", "", "", "", false, false),
            satir(2, false, "İleri", "W", "U", "", true, true),
            satir(2, false, "Sprint", "SHIFT", "CTRL", "", true, true),
            satir(4, true, "MODLAR", "", "", "", false, false),
            satir(3, false, "Kerosene", "kurulu değil", "v1.2.3 · Açık", "eksik", true, true),
            satir(3, false, "Menyoo DX12", "v1.2.3 · Açık", "v1.2.4 · Açık", "surum", false, false),
        ]));
        if qr {
            let kod = format!("RAMPA2:{}", "A".repeat(1200));
            w.set_kod(kod.clone().into());
            if let Some(img) = qr_olustur(&kod) {
                w.set_qr_resim(img);
                w.set_qr_var(true);
            }
        }
        return w.run();
    }
    let ui = AppWindow::new()?;
    if let Some(alan) = ekran_alani {
        pencere::ortala(ui.window(), alan);
    }
    dil::ayarla(arayuz_dili);
    ui.set_ingilizce(arayuz_dili != dil::Dil::Tr);
    ayarlar_yaz(&ui, &ayar);
    // görünüm bir kez sorulur: yeni kurulumda ve bu özellikten önceki sürümden güncelleyende (09.12, Yiğit).
    // Ekran testi (RAMPA_TEST_GORUNUM / RAMPA_TEST_SAYFA) sormaz.
    ui.set_gorunum_sor(std::env::var_os("RAMPA_TEST_GORUNUM_SOR").is_some() || (!ayar.gorunum_secildi && std::env::var_os("RAMPA_TEST_GORUNUM").is_none() && std::env::var_os("RAMPA_TEST_SAYFA").is_none()));
    ui.set_yilbasi(yenilik::yilbasi(&ayar));
    ui.set_tema_etiket(tema_etiket(&ayar).into());
    ui.set_yeni_modlar(yenilik::sekme_yeni(&ayar, "modlar"));
    ui.set_yetiskin_onay(ayar.yetiskin);
    let paket = paket_bul(&ayar);
    let tus = paket.as_ref().map(|p| tus::oku(&p.dir)).unwrap_or_default();
    // Rampa dışında oynanmış son oturum da geçmişe girsin
    if let Some(p) = &paket {
        if !larp_acik() {
            gecmis::kaydet(&p.log_dir(), "Özel", ayar.series_x, &p.surum(), fg_carpani(p));
        }
    }
    let d = Rc::new(RefCell::new(Durum {
        ayar,
        paket,
        son_oturum: (0, 0),
        yama_surum: None,
        yama_iptal: Arc::new(AtomicBool::new(false)),
        bilgi: None,
        gecmis: gecmis::oku(),
        tus,
        oyun_bizde: false,
        oyun_onayar: String::new(),
        ornek: takilma::Ornekler::default(),
        son_agir_ornek: None,
        son_vram_ornek: None,
        son_cikis: String::new(),
        rampa_surum: None,
        rampa_exe: None,
        larp_surumler: None,
        indir_iptal: Arc::new(AtomicBool::new(false)),
        indiriyor: false,
        on_kapat: Vec::new(),
        onay: None,
        mfg_son: None,
        helix_son: None,
        mod_son: std::collections::HashMap::new(),
        mod_suruyor: std::collections::HashMap::new(),
        mod_mesaj: std::collections::HashMap::new(),
        mod_filtre: 0,
        mod_sorgulandi: false,
        yeni,
        yetiskin_hal: std::collections::HashMap::new(),
        derleme_tepe: 0,
        derleme_bildirildi: false,
        adaylar: Vec::new(),
        kayit_yollar: Vec::new(),
        hazir_liste: Vec::new(),
        eski_tum: None,
        eski_satirlar: Vec::new(),
        eski_kurulumlar: Vec::new(),
        oto_rampa: false,
        oto_larp: false,
        mod_bekleyen: Vec::new(),
        dilih_onarim_denendi: false,
        on_derleme: None,
        tus_bekliyor: false,
        son_denetim: Instant::now(),
        paylasim_profil: None,
        paylasim_fark: Vec::new(),
        paylasim_kuyruk: Vec::new(),
        paylasim_kuruluyor: false,
    }));
    DURUM.with(|x| *x.borrow_mut() = Some(d.clone()));

    {
        let mut dd = d.borrow_mut();
        paket_yaz(&ui, &dd);
        oturum_yaz(&ui, &mut dd);
        tus_yaz(&ui, &dd);
        rapor_yaz(&ui, &dd);
        modlar_yaz(&ui, &dd);
        yardim_yaz(&ui, &dd);
    }
    let acik_bas = larp_acik();
    let rpc_bas = d.borrow().ayar.discord_rpc;
    let oto_larp_bas = d.borrow().ayar.oto_larp_gunc;
    let oto_mod_bas = d.borrow().ayar.oto_mod_gunc;
    ui.set_discord_rpc(rpc_bas);
    {
        let sayim = d.borrow().ayar.sayim;
        nabiz::ayarla(sayim);
        ui.set_sayim(sayim);
        ui.set_sayim_var(nabiz::var());
        let z = ui.as_weak();
        nabiz::baslat(move |n| {
            let z = z.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = z.upgrade() {
                    ui.set_canli_sayi(n as i32);
                }
            });
        });
    }
    ui.set_oto_larp_gunc(oto_larp_bas);
    ui.set_oto_mod_gunc(oto_mod_bas);
    ui.set_mod_kart(d.borrow().ayar.mod_kart || std::env::var("RAMPA_TEST_MOD_KART").is_ok_and(|v| v == "1"));
    if let Some(k) = std::env::var("RAMPA_TEST_MOD_KAYDIR").ok().and_then(|v| v.parse::<i32>().ok()) {
        ui.set_mod_test_kaydir(k);
    }
    if let Some(k) = std::env::var("RAMPA_TEST_GRAFIK_KAYDIR").ok().and_then(|v| v.parse::<i32>().ok()) {
        ui.set_grafik_sekme(1);
        ui.set_grafik_test_kaydir(k);
    }
    if let Some(n) = std::env::var("RAMPA_TEST_RAPOR").ok().and_then(|v| v.parse::<i32>().ok()) {
        ui.set_rapor_sol(n);
    }
    ui.set_oyun_acik(acik_bas);
    discord_rpc::guncelle(acik_bas, rpc_bas);
    ui.set_altyazi(t!("Sistemi kontrol ediyorum…", "Checking your system…").into());
    kontrol_baslat(&ui);
    gunc_denetle(&ui, false);
    if oto_mod_bas {
        mod_surumleri_sorgula(&ui);
    }
    kendiliginden_kur(&ui);
    eski_kurulum_yenile(&ui, false);

    macro_rules! bagla {
        ($ad:ident, |$ui:ident $(, $a:ident)*| $govde:block) => {{
            let z = ui.as_weak();
            ui.$ad(move |$($a),*| {
                let Some($ui) = z.upgrade() else { return };
                $govde
            });
        }};
    }

    // ---------- Oyna ve kurulum
    bagla!(on_oyna, |ui| { oyna(&ui); });
    bagla!(on_paylasim_ac, |ui| { paylasim_ac(&ui, 0); });
    // larp-dilih "Cancel and play": yalnız oyuncu açıkça basınca (arayüz bağlanmadıkça hiç çağrılmaz). Süreç
    // durdurulur, `dilih_hazirlik_bitti` oyunu açar; sonraki Oyna kaldığı yerden sürer.
    bagla!(on_shader_hazirlik_iptal, |ui| {
        let kol = durum().borrow().on_derleme.clone();
        if let Some(k) = kol {
            k.iptal_et();
            ui.set_bildirim(t!("Shader hazırlığı durduruluyor; oyun birazdan açılır.", "Stopping the shader preparation; the game starts in a moment.").into());
        }
    });
    bagla!(on_kurulum_sec, |ui| {
        let d = durum();
        let adim = ui.get_kurulum();
        let baslik = if adim == 1 { t!("larp klasörünü seç", "Choose the larp folder") } else { t!("Oyun klasörünü seç", "Choose the game folder") };
        let Some(secilen) = klasor_sec(&baslik) else { return };
        if adim == 1 {
            match larp::larp_ara(&secilen) {
                Some(dir) => larp_ata(&ui, &dir),
                None => {
                    ui.set_kurulum_hata(true);
                    // 12.12 Discord: antivirüs bin\larp.exe'yi silince Rampa "larp yok" diyordu; sebebini söyle.
                    ui.set_kurulum_bilgi(t!("{} içinde larp yok (bin\\larp.exe). larp zip'ini açtığın klasörü seç ya da \"İndir\" ile kur. Dosya duruyorsa antivirüs karantinaya almış olabilir: geri al ve klasörü dışla.",
                                            "No larp in {} (bin\\larp.exe). Pick the folder you unpacked larp into, or install it with \"Download\". If the file was there, your antivirus may have quarantined it: restore it and exclude the folder.", kisalt(&secilen)).into());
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
        let sonraki = eksik_adim(&d.borrow());
        let yol = if adim == 1 { d.borrow().paket.as_ref().map(|p| p.dir.clone()) } else { d.borrow().paket.as_ref().and_then(|p| p.oyun_dir()) };
        kurulum_ac(&ui, if sonraki == 0 { 3 } else { sonraki });
        if let Some(y) = yol {
            ui.set_kurulum_bilgi(t!("Bulundu: {}", "Found: {}", kisalt(&y)).into());
        }
        kontrol_baslat(&ui);
    });
    bagla!(on_kurulum_vazgec, |ui| {
        durum().borrow().indir_iptal.store(true, Ordering::Relaxed);
        ui.set_kurulum(0);
    });
    bagla!(on_kurulum_oyna, |ui| {
        ui.set_kurulum(0);
        if on_kontrol(&ui) {
            oyunu_baslat(&ui);
        }
    });
    bagla!(on_kurulum_indir, |ui| { kurulum_indir(&ui); });
    bagla!(on_paket_fork_indir, |ui, fork| { paket_fork_indir(&ui, fork); });
    bagla!(on_paket_sec, |ui, i| {
        let a = durum().borrow().adaylar.get(i as usize).cloned();
        if let Some(a) = a {
            aday_kur(&ui, a);
        }
    });
    bagla!(on_paket_degistir, |ui| { paket_ara(&ui, true); });
    bagla!(on_on_kapat_oyna, |ui, hep| {
        let d = durum();
        let liste = std::mem::take(&mut d.borrow_mut().on_kapat);
        for exe in &liste {
            takilma::kapat(exe);
        }
        if hep {
            let mut dd = d.borrow_mut();
            dd.ayar.oto_kapat = Some(true);
            dd.ayar.yaz();
        }
        ui.set_on_kontrol(false);
        // kapanan programlar belleği bıraksın
        let z = ui.as_weak();
        slint::Timer::single_shot(Duration::from_millis(1500), move || {
            if let Some(ui) = z.upgrade() {
                oyunu_baslat(&ui);
            }
        });
    });
    bagla!(on_on_boyle_oyna, |ui, hep| {
        let d = durum();
        if hep {
            let mut dd = d.borrow_mut();
            dd.ayar.oto_kapat = Some(false);
            dd.ayar.yaz();
        }
        ui.set_on_kontrol(false);
        oyunu_baslat(&ui);
    });
    bagla!(on_oyun_bitti, |ui, kod, var| { oyun_bitti(&ui, if var { Some(kod) } else { None }); });
    bagla!(on_konsol_sec, |ui, x| {
        let d = durum();
        let mut dd = d.borrow_mut();
        dd.ayar.series_x = x;
        dd.ayar.yaz();
        grafik_yaz(&ui, &dd);
    });
    // ana ekrandaki çözünürlük seçicisi: Grafik'teki ayarın aynısı (ortam değişkeni, oyun açıkken de yazılabilir)
    bagla!(on_coz_sec, |ui, i| {
        let d = durum();
        let mut dd = d.borrow_mut();
        let Some(e) = secenek::bul("ek_cozunurluk") else { return };
        let Some(p) = dd.paket.as_ref().map(|p| Paket { dir: p.dir.clone() }) else { return };
        let Some(v) = e.degerler.get(i.max(0) as usize) else { return };
        let sonuc = secenek::yaz(&p, &mut dd.ayar, e, v.0);
        dd.ayar.yaz();
        let ad = if v.0 == "default" { t!("Otomatik", "Automatic") } else { secenek::deger_adi(e, v.0).to_string() };
        ui.set_bildirim(match sonuc {
            Ok(()) => t!("Çözünürlük: {ad}. Oyunu bir sonraki açışında geçerli.", "Resolution: {ad}. Applies the next time you start the game."),
            Err(er) => t!("Yazılamadı: {er}", "Could not write: {er}"),
        }.into());
        grafik_yaz(&ui, &dd);
    });
    bagla!(on_onayar_sec, |ui, i| { onayar_uygula(&ui, i as usize); });
    bagla!(on_klasik_sec, |ui| { klasik_uygula(&ui); });
    bagla!(on_onbellek_temizle, |ui| { onbellek_temizle_sor(&ui); });
    bagla!(on_onay_evet, |ui| { onay_evet(&ui); });
    bagla!(on_onay_hayir, |ui| {
        durum().borrow_mut().onay = None;
        ui.set_onay_acik(false);
    });

    // ---------- kontrol satırları
    bagla!(on_eylem, |ui, id| {
        let id = id.as_str();
        if let Some(exe) = id.strip_prefix("kapat:") {
            takilma::kapat(exe);
            ui.set_bildirim(t!("{exe} kapatılması istendi.", "Asked {exe} to close.").into());
        } else if id == "klasor" {
            kurulum_ac(&ui, 1);
            return;
        } else if id == "oyun" {
            kurulum_ac(&ui, 2);
            return;
        } else if id == "heap" {
            heap_ayarla();
        } else if id == "dvr" {
            ui.set_bildirim(if sistem::dvr_kapat() {
                t!("Game Bar arka plan kaydı kapatıldı.", "Game Bar background recording turned off.")
            } else {
                t!("Arka plan kaydı kapatılamadı.", "Couldn't turn off background recording.")
            }.into());
        } else if id == "oyunmodu" {
            ui.set_bildirim(if sistem::oyun_modu_ac() {
                t!("Windows Oyun Modu açıldı.", "Windows Game Mode turned on.")
            } else {
                t!("Oyun Modu açılamadı.", "Couldn't turn on Game Mode.")
            }.into());
        } else if id == "hags" {
            let _ = Command::new("explorer").arg("ms-settings:display-advancedgraphics").spawn();
            ui.set_bildirim(t!("Windows Grafik Ayarları açıldı: Donanım hızlandırmalı GPU zamanlamasını açıp bilgisayarı yeniden başlat.", "Opened Windows Graphics Settings: turn on Hardware-accelerated GPU scheduling and restart your PC.").into());
            return;
        } else if id == "sanal" {
            // SystemPropertiesPerformance.exe yönetici manifesti ister; düz Command::spawn ERROR_ELEVATION_REQUIRED (740)
            // ile sessizce düşer. Start-Process -Verb RunAs UAC penceresini açıp Performans Seçenekleri'ni başlatır.
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                let _ = Command::new("powershell")
                    .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", "Start-Process 'SystemPropertiesPerformance.exe' -Verb RunAs"])
                    .creation_flags(larp::CREATE_NO_WINDOW)
                    .spawn();
            }
            ui.set_bildirim(t!("Performans Seçenekleri açılıyor (UAC izni ver): Gelişmiş → Sanal Bellek → Sistem tarafından yönetilen boyut seç.", "Opening Performance Options (allow UAC): Advanced → Virtual Memory → System managed size.").into());
            return;
        } else if id == "guc" {
            if sistem::guc_yukselt() {
                ui.set_bildirim(t!("Güç modu yükseltildi (En iyi performans).", "Power mode raised (Best performance).").into());
            }
        } else if id == "surucu:amd" {
            let _ = Command::new("explorer").arg("https://www.amd.com/en/support/download/drivers.html").spawn();
            ui.set_bildirim(t!("AMD sürücü indirme sayfası açıldı.", "Opened the AMD driver download page.").into());
            return;
        } else if id == "surucu:nvidia" {
            let _ = Command::new("explorer").arg("https://www.nvidia.com/Download/index.aspx").spawn();
            ui.set_bildirim(t!("NVIDIA sürücü indirme sayfası açıldı.", "Opened the NVIDIA driver download page.").into());
            return;
        } else if id == "vcredist" {
            let _ = Command::new("explorer").arg("https://aka.ms/vs/17/release/vc_redist.x64.exe").spawn();
            ui.set_bildirim(t!("Microsoft Visual C++ x64 indirme bağlantısı açıldı; kurduktan sonra Yenile'ye bas.", "Opened Microsoft Visual C++ x64 download; refresh after installing.").into());
            return;
        } else if id == "larp_amd_kur" {
            paket_fork_indir(&ui, 1);
            return;
        } else if id == "larp_nv" {
            paket_fork_indir(&ui, 0);
            return;
        } else if id == "larp_amd" {
            ui.set_sayfa(1);
            ui.invoke_sayfa_acildi(1);
            let hazir = durum().borrow().larp_surumler.is_some();
            if hazir {
                larp_guncelle(&ui);
            } else {
                durum().borrow_mut().oto_larp = true;
                gunc_denetle(&ui, true);
            }
            ui.set_bildirim(t!("AMD kartın için larp-amd indiriliyor (ayarların ve kayıtların korunur).", "Downloading larp-amd for your AMD GPU (settings and saves are kept).").into());
            return;
        } else if id == "vodka_rt" {
            vodka_runtime_tamamla(&ui, true);
            return;
        } else if id == "sanal_yonet" {
            // VODKA PC Setup'ın "Set to System Managed"ı ile aynı kayıt (yönetici ister; UAC'yi kullanıcı onaylar)
            let z = ui.as_weak();
            std::thread::spawn(move || {
                let tamam = sistem::sayfa_dosyasi_yonetimli_yap();
                ana(&z, move |ui| {
                    ui.set_bildirim(if tamam {
                        t!("Sanal bellek sistem yönetimli yapıldı. Etkili olması için Windows'u yeniden başlat.", "Page file set to system managed. Restart Windows to apply it.")
                    } else {
                        t!("Sanal bellek değiştirilmedi (yönetici izni verilmedi).", "Page file not changed (administrator approval was not given).")
                    }.into());
                    kontrol_baslat(&ui);
                });
            });
            return;
        } else if id == "larp_onar" {
            ui.set_sayfa(1);
            ui.invoke_sayfa_acildi(1);
            gunc_denetle(&ui, true);
            ui.set_bildirim(t!("Sistem → Güncellemeler'den larp'ı güncelleyebilir ya da temiz klasöre çıkarabilirsin.", "Update larp under System → Updates or unpack it into a fresh folder.").into());
            return;
        } else {
            yardim_eylem(&ui, id);
            return;
        }
        kontrol_baslat(&ui);
    });
    bagla!(on_yardim_eylem, |ui, id| { yardim_eylem(&ui, id.as_str()); });
    bagla!(on_klasor_ac, |ui, ne| {
        let _ = &ui;
        let d = durum();
        let dd = d.borrow();
        if ne.as_str() == "ayar" {
            // rampa.ini'nin klasörü (%APPDATA%\Rampa); paket seçilmemiş olsa da açılır
            if let Some(v) = ayar::veri_dir() {
                let _ = std::fs::create_dir_all(&v);
                let _ = Command::new("explorer").arg(v).spawn();
            }
            return;
        }
        let Some(p) = &dd.paket else { return };
        let yol = match ne.as_str() {
            "oyun" => p.oyun_dir(),
            "log" => Some(p.log_dir()),
            _ => Some(p.dir.clone()),
        };
        if let Some(y) = yol {
            let _ = Command::new("explorer").arg(y).spawn();
        }
    });
    // ---------- Oyuncu profilleri ("Kim oynuyor?")
    bagla!(on_profil_sec, |ui, i| {
        let ad = if i <= 0 {
            String::new()
        } else {
            match durum().borrow().ayar.profiller.get(i as usize - 1) {
                Some(a) => a.clone(),
                None => return,
            }
        };
        if ad == durum().borrow().ayar.profil {
            ui.set_profil_pencere(false);
            return;
        }
        match profil_gec(&ui, ad.clone()) {
            Ok(()) => {
                ui.set_profil_mesaj("".into());
                ui.set_profil_pencere(false);
                let gorunen = if ad.is_empty() { t!("Varsayılan", "Default") } else { ad };
                ui.set_bildirim(t!("Profil: {}. Kayıtlar ve oyun içi ayarlar bu profilin.", "Profile: {}. Saves and in-game settings are this profile's.", gorunen).into());
            }
            Err(e) => ui.set_profil_mesaj(e.into()),
        }
    });
    bagla!(on_profil_ekle, |ui, ad| {
        let d = durum();
        let sonuc = profil::ad_dogrula(&ad, &d.borrow().ayar.profiller);
        match sonuc {
            Ok(ad) => {
                let mut dd = d.borrow_mut();
                dd.ayar.profiller.push(ad.clone());
                dd.ayar.yaz();
                profil_yaz(&ui, &dd.ayar);
                ui.set_profil_yeni("".into());
                ui.set_profil_mesaj(t!("{} eklendi. Seçmek için üstüne tıkla.", "{} added. Click it to switch.", ad).into());
            }
            Err(e) => ui.set_profil_mesaj(e.into()),
        }
    });
    bagla!(on_profil_sil, |ui, i| {
        if i <= 0 {
            return;
        }
        let d = durum();
        let Some(ad) = d.borrow().ayar.profiller.get(i as usize - 1).cloned() else { return };
        // seçili profil silinince varsayılana geçilir (oyun kapalıyken)
        if ad == d.borrow().ayar.profil {
            if let Err(e) = profil_gec(&ui, String::new()) {
                ui.set_profil_mesaj(e.into());
                return;
            }
        }
        let mut dd = d.borrow_mut();
        dd.ayar.profiller.retain(|x| x != &ad);
        dd.ayar.son_kayitlar.remove(&ad);
        dd.ayar.yaz();
        profil_yaz(&ui, &dd.ayar);
        let klasor = profil::kok().map(|k| k.join(profil::slug(&ad)).display().to_string()).unwrap_or_default();
        ui.set_profil_mesaj(t!("{} listeden çıkarıldı. Kayıtları silinmedi: {}", "{} was removed from the list. Its saves were kept: {}", ad, klasor).into());
    });

    // ---------- Kayıtlar
    bagla!(on_kayit_ac, |ui| {
        ui.set_kayit_mesaj("".into());
        ui.set_kayit_mesaj_hata(false);
        kayit_pencere_ac(&ui);
    });
    bagla!(on_kayit_al, |ui, i| {
        let yol = durum().borrow().kayit_yollar.get(i as usize).cloned();
        if let Some(y) = yol {
            kayit_al(&ui, &y);
        }
    });
    bagla!(on_kayit_klasor, |ui| {
        let Some(dir) = klasor_sec(&t!("Kaydın olduğu klasörü seç (başka larp ya da başlatıcı klasörü, data ya da saves)",
                                      "Choose the folder with the save (another larp or launcher folder, data or saves)")) else { return };
        let bulunan = kayit::bul(&dir).into_iter().max_by_key(|s| kayit::ozet(s).son);
        match bulunan {
            Some(s) => kayit_al(&ui, &s),
            None => ui.set_bildirim(t!("Bu klasörde larp kaydı bulamadım.", "I found no larp save in that folder.").into()),
        }
    });
    bagla!(on_kayit_disa, |ui| { kayit_disa_aktar(&ui); });
    bagla!(on_kayit_hazir_ac, |ui| { hazir_kayit_ac(&ui); });
    bagla!(on_eski_surum_ac, |ui, port| { eski_surum_ac(&ui, port); });
    bagla!(on_eski_surum_tur, |ui, amd| {
        ui.set_eski_surum_amd(amd);
        ui.set_eski_surum_onay(-1);
        eski_surum_yaz(&ui);
    });
    bagla!(on_eski_surum_kur, |ui, i| { eski_surum_kur(&ui, i.max(0) as usize); });
    bagla!(on_hazir_al, |ui, i| { hazir_kayit_al(&ui, i.max(0) as usize); });
    bagla!(on_kayit_zip, |ui| {
        let Some(z) = rfd::FileDialog::new()
            .set_title(t!("Kayıt zip'ini seç (Rampa'nın dışa aktardığı ya da kayıt klasörünü içeren zip)",
                          "Choose the save zip (one Rampa exported, or any zip with a save folder)"))
            .add_filter("Zip", &["zip"])
            .pick_file() else { return };
        kayit_zipten_al(&ui, &z);
    });
    bagla!(on_kayit_yedekler, |ui| {
        let _ = &ui;
        if let Some(k) = ayar::veri_dir().map(|d| d.join("kayit-yedek")) {
            let _ = std::fs::create_dir_all(&k);
            let _ = Command::new("explorer").arg(k).spawn();
        }
    });
    bagla!(on_kayit_simdi_yedekle, |ui, not| {
        let d = durum();
        let dd = d.borrow();
        if dd.oyun_bizde || larp_acik() {
            let msg = t!("Oyun açıkken yedek alınmaz; oyunu kapatıp tekrar dene.", "Close the game before taking a manual backup.");
            ui.set_kayit_mesaj(msg.clone().into());
            ui.set_kayit_mesaj_hata(true);
            ui.set_bildirim(msg.into());
            return;
        }
        let Some(p) = dd.paket.as_ref() else { return };
        let saves = kayit_dir(p);
        drop(dd);
        match kayit::elle_yedekle(&saves, not.as_str()) {
            Ok(_) => {
                let msg = t!("Kayıt yedeği alındı.", "Save backup created.");
                ui.set_kayit_not("".into());
                ui.set_kayit_mesaj(msg.clone().into());
                ui.set_kayit_mesaj_hata(false);
                ui.set_bildirim(msg.into());
                kayit_pencere_ac(&ui);
            }
            Err(e) => {
                ui.set_kayit_mesaj(e.clone().into());
                ui.set_kayit_mesaj_hata(true);
                ui.set_bildirim(e.into());
            }
        }
    });
    bagla!(on_log_kopyala, |ui| {
        let Some(dir) = durum().borrow().paket.as_ref().map(|p| p.log_dir()) else { return };
        let v = canli_log::oku(&dir, &ui.get_log_ara());
        let metin: Vec<String> = v.into_iter().map(|s| s.metin).collect();
        let ok = bakim::panoya_kopyala(&metin.join("\r\n")).is_ok();
        ui.set_log_bilgi(if ok { t!("{} satır panoya kopyalandı.", "Copied {} lines to the clipboard.", metin.len()) }
                         else { t!("Panoya kopyalanamadı.", "Couldn't copy to the clipboard.") }.into());
    });
    bagla!(on_pw_ac, |_ui, repo| {
        let url = if repo.is_empty() { portwatch::SITE.to_string() } else { format!("https://github.com/{repo}") };
        let _ = Command::new("explorer").arg(url).spawn();
    });
    bagla!(on_sayfa_acildi, |ui, n| {
        // tuş beklenirken sayfa değişirse bekleme biter (başka sayfada basılan tuş atanmasın)
        if n != 3 {
            ui.set_tus_dinle(-1);
            ui.set_tk_dinle(-1);
        }
        let d = durum();
        let dd = d.borrow();
        match n {
            1 => {
                sistem_yaz(&ui, &dd);
                ram_yaz(&ui);
                drop(dd);
                eski_kurulum_yenile(&ui, false);
            }
            2 => grafik_yaz(&ui, &dd),
            3 => tus_yaz(&ui, &dd),
            5 => {
                rapor_yaz(&ui, &dd);
                drop(dd);
                portwatch_yukle(&ui);
            }
            8 => ayarlar_yaz(&ui, &dd.ayar),
            6 => {
                mfg_yaz(&ui, &dd);
                helix_yaz(&ui, &dd);
                modlar_yaz(&ui, &dd);
                drop(dd);
                {
                    let mut dd = d.borrow_mut();
                    if yenilik::modlar_goruldu(&mut dd.ayar) {
                        dd.ayar.yaz();
                    }
                }
                ui.set_yeni_modlar(false);
                mod_surumleri_sorgula(&ui);
            }
            7 => yardim_yaz(&ui, &dd),
            _ => {}
        }
    });

    // ---------- Grafik
    bagla!(on_grafik_degistir, |ui, k, yon| { grafik_degistir(&ui, k.as_str(), yon); });
    bagla!(on_grafik_duzelt, |ui| { grafik_duzelt(&ui); });
    bagla!(on_grafik_kod_kopyala, |ui| {
        let d = durum();
        let dd = d.borrow();
        let Some(p) = dd.paket.as_ref() else { return };
        let kod = grafik::ayar_kodu_olustur(&p.ayar_dosyasi(), dd.ayar.series_x, &dd.ayar.ek);
        // ters tırnak içinde: Discord kod bloğu olarak gösterir, hiçbir karakteri biçimlendirmeye çevirmez
        match bakim::panoya_kopyala(&format!("`{kod}`")) {
            Ok(()) => {
                ui.set_grafik_mesaj_hata(false);
                ui.set_grafik_mesaj(t!("Ayar kodu panoya kopyalandı: Discord'da paylaşınca başkası Yapıştır ile uygulayabilir.",
                                       "Settings code copied to clipboard: share it on Discord so others can Paste it.").into());
            }
            Err(e) => {
                ui.set_grafik_mesaj_hata(true);
                ui.set_grafik_mesaj(e.into());
            }
        }
    });
    bagla!(on_grafik_kod_yapistir, |ui| {
        let d = durum();
        let mut dd = d.borrow_mut();
        if dd.oyun_bizde || larp_acik() {
            ui.set_grafik_mesaj_hata(true);
            ui.set_grafik_mesaj(t!("Oyun açıkken ayar kodu uygulanmaz.", "Close the game before applying a settings code.").into());
            return;
        }
        let Some((dosya, taban)) = dd.paket.as_ref().map(|p| (p.ayar_dosyasi(), grafik::Taban::of(p))) else { return };
        let ham = match bakim::panodan_oku() {
            Ok(m) => m,
            Err(e) => {
                ui.set_grafik_mesaj_hata(true);
                ui.set_grafik_mesaj(e.into());
                return;
            }
        };
        match grafik::ayar_kodu_uygula(&ham, &dosya, &mut dd.ayar, taban) {
            Ok(n) => {
                dd.ayar.yaz();
                ui.set_series_x(dd.ayar.series_x);
                grafik_yaz(&ui, &dd);
                ui.set_grafik_mesaj_hata(false);
                ui.set_grafik_mesaj(t!("Paylaşım kodu uygulandı ({} ayar güncellendi).", "Shared code applied ({} settings updated).", n).into());
            }
            Err(e) => {
                ui.set_grafik_mesaj_hata(true);
                ui.set_grafik_mesaj(e.into());
            }
        }
    });

    // ---------- Tuşlar
    // 0: klavye + fare, 1: oyun kolu, 2: ikisi birden (11.12 Discord: "hem klavye hem gamepad ile oynama yolu yok mu?")
    bagla!(on_giris_sec, |ui, secim| {
        let d = durum();
        let mut dd = d.borrow_mut();
        dd.ayar.kol = secim == 1;
        dd.ayar.karma = secim == 2;
        // kol seçilince konsol simgeleri (Xbox, zaten PS/auto değilse), klavyede klavye tuşları, ikisinde
        // larp'ın canlı otomatiği (son dokunulan girişin simgesi)
        match secim {
            1 => {
                if dd.ayar.istem == "keys" {
                    dd.ayar.istem = "xbox".into();
                }
            }
            2 => dd.ayar.istem = "auto".into(),
            _ => dd.ayar.istem = "keys".into(),
        }
        dd.ayar.yaz();
        tus_yaz(&ui, &dd);
        ui.set_tus_mesaj(t!("Oyunu bir sonraki açışında geçerli.", "Applies the next time you start the game.").into());
        ui.set_tus_mesaj_hata(false);
    });
    bagla!(on_istem_degistir, |ui, yon| {
        let d = durum();
        let mut dd = d.borrow_mut();
        const S: [&str; 4] = ["keys", "auto", "xbox", "playstation"];
        let i = S.iter().position(|s| *s == dd.ayar.istem).unwrap_or(0) as i32;
        dd.ayar.istem = S[(i + yon).rem_euclid(4) as usize].into();
        dd.ayar.yaz();
        tus_yaz(&ui, &dd);
    });
    bagla!(on_tus_anahtar, |ui, k, v| {
        let d = durum();
        let mut dd = d.borrow_mut();
        match k.as_str() {
            "fare" => {
                dd.ayar.fare_1e1 = v;
                dd.ayar.yaz();
            }
            "y" => dd.tus.y_ters = v,
            "tekerlek" => dd.tus.tekerlek_ters = v,
            "arac" => {
                // TrueKeys: kamera takibi truekeys.ini'de; oyun açıkken de 1 sn içinde geçer (10.12 Yiğit: "istediğimiz
                // zaman araç takibini açabilmeliyiz"; Rampa controls.ini'ye yazıyordu, TrueKeys onu okumaz)
                if let Some(o) = tk_oyun_dir(&dd) {
                    let m = std::fs::read_to_string(truekeys::yol(&o)).unwrap_or_default();
                    match truekeys::yaz(&o, &truekeys::arac_takip_yaz(&m, v)) {
                        Ok(()) => {
                            ui.set_tus_mesaj(if v {
                                t!("Araç kamera takibi açıldı (TrueKeys): fareyi bırakınca kamera aracın arkasına döner. Oyundaysan 1 sn içinde geçer.",
                                   "Vehicle camera follow on (TrueKeys): the camera swings back behind the vehicle when you leave the mouse. Applies in game within a second.")
                            } else {
                                t!("Araç kamera takibi kapandı (TrueKeys): kamera fareyi bıraktığın yerde kalır.",
                                   "Vehicle camera follow off (TrueKeys): the camera stays where you leave the mouse.")
                            }.into());
                            ui.set_tus_mesaj_hata(false);
                        }
                        Err(e) => {
                            ui.set_tus_mesaj(t!("truekeys.ini yazılamadı: {e}", "Could not write truekeys.ini: {e}").into());
                            ui.set_tus_mesaj_hata(true);
                        }
                    }
                    dd.tus.arac_ortala = v;
                    if !larp_acik() {
                        tus_kaydet(&ui, &mut dd);
                    }
                    tus_yaz(&ui, &dd);
                    return;
                }
                dd.tus.arac_ortala = v
            }
            "surus" => dd.tus.klavye_surus = v,
            _ => {}
        }
        ui.set_tus_mesaj("".into());
        tus_kaydet(&ui, &mut dd);
        tus_yaz(&ui, &dd);
    });
    bagla!(on_hassas, |ui, yon| {
        let d = durum();
        let mut dd = d.borrow_mut();
        let h = ((dd.tus.hassasiyet * 4.0).round() + yon as f32).clamp(1.0, 40.0) / 4.0;
        dd.tus.hassasiyet = h;
        ui.set_tus_mesaj("".into());
        tus_kaydet(&ui, &mut dd);
        tus_yaz(&ui, &dd);
    });
    bagla!(on_tk_sekme_sec, |ui, n| {
        ui.set_tk_sekme(n);
        ui.set_tk_dinle(-1);
        ui.set_tk_mesaj("".into());
        tk_yaz(&ui, &durum().borrow());
    });
    bagla!(on_tk_sec, |ui, i| {
        let d = durum();
        let dd = d.borrow();
        let Some(b) = truekeys::BAGLAR.get(i as usize) else { return };
        if truekeys::oku(&tk_oyun_dir(&dd).and_then(|o| std::fs::read_to_string(truekeys::yol(&o)).ok()).unwrap_or_default())[i as usize].is_none() {
            ui.set_tk_mesaj(t!(
                "Bu satır senin truekeys.ini dosyanda yok (elle değiştirilmiş ya da eski sürüm). TrueKeys'i Modlar'dan yeniden kurunca gelir.",
                "This line isn't in your truekeys.ini (edited by hand or an old version). Reinstalling TrueKeys on the Mods page brings it back."
            ).into());
            ui.set_tk_mesaj_hata(true);
            return;
        }
        if b.native() && larp_acik() {
            ui.set_tk_mesaj(t!("Bu tuş oyunun kendi listesinde: oyunu kapatınca değiştir.", "This key is in the game's own list: change it with the game closed.").into());
            ui.set_tk_mesaj_hata(true);
            return;
        }
        ui.set_tk_dinle(i);
        ui.set_tk_mesaj(t!("Bir tuşa ya da fare düğmesine bas (Esc: vazgeç).", "Press a key or mouse button (Esc: cancel).").into());
        ui.set_tk_mesaj_hata(false);
    });
    bagla!(on_tk_iptal, |ui| {
        ui.set_tk_mesaj("".into());
        ui.set_tk_mesaj_hata(false);
    });
    bagla!(on_tk_yakala, |ui, metin| {
        let i = ui.get_tk_dinle();
        ui.set_tk_dinle(-1);
        if i < 0 {
            return;
        }
        let Some(ad) = truekeys::tus_adi(metin.as_str()) else {
            ui.set_tk_mesaj(t!("Bu tuş kullanılamaz, başka birini seç (F8 ve F11 TrueKeys'in kendi tuşları).", "That key can't be used, pick another (F8 and F11 are TrueKeys' own keys).").into());
            ui.set_tk_mesaj_hata(true);
            return;
        };
        tk_uygula(&ui, &durum().borrow(), i as usize, &ad);
    });
    bagla!(on_tk_fare, |ui, ad| {
        let i = ui.get_tk_dinle();
        ui.set_tk_dinle(-1);
        if i >= 0 {
            tk_uygula(&ui, &durum().borrow(), i as usize, ad.as_str());
        }
    });
    bagla!(on_tk_sifirla, |ui| {
        let d = durum();
        let dd = d.borrow();
        let Some(o) = tk_oyun_dir(&dd) else { return };
        let acik = larp_acik();
        let Ok(mut metin) = std::fs::read_to_string(truekeys::yol(&o)) else { return };
        let mut atlanan = 0;
        for (i, b) in truekeys::BAGLAR.iter().enumerate() {
            if b.native() && acik {
                atlanan += 1;
                continue;
            }
            if let Ok(y) = truekeys::degistir(&metin, i, b.varsayilan) {
                metin = y;
            }
        }
        ui.set_tk_dinle(-1);
        match truekeys::yaz(&o, &metin) {
            Err(e) => {
                ui.set_tk_mesaj(t!("Yazılamadı: {e}", "Could not write: {e}").into());
                ui.set_tk_mesaj_hata(true);
            }
            Ok(()) if atlanan > 0 => {
                ui.set_tk_mesaj(t!(
                    "Varsayılana dönüldü; oyunun kendi listesindeki {} tuş oyun kapanınca değişebilir (tekrar bas).",
                    "Back to defaults; {} keys in the game's own list can change once the game is closed (press again).",
                    atlanan
                ).into());
                ui.set_tk_mesaj_hata(true);
            }
            Ok(()) => {
                ui.set_tk_mesaj(t!("TrueKeys'in varsayılan tuşlarına dönüldü.", "Back to TrueKeys' default keys.").into());
                ui.set_tk_mesaj_hata(false);
            }
        }
        tk_yaz(&ui, &dd);
    });
    bagla!(on_tk_dosya_ac, |ui| {
        let _ = &ui;
        if let Some(o) = tk_oyun_dir(&durum().borrow()) {
            let _ = Command::new("notepad").arg(truekeys::yol(&o)).spawn();
        }
    });
    bagla!(on_tus_sec, |ui, i| {
        ui.set_tus_dinle(i);
        ui.set_tus_mesaj(t!("Bir tuşa bas (Esc: vazgeç).", "Press a key (Esc: cancel).").into());
        ui.set_tus_mesaj_hata(false);
    });
    bagla!(on_tus_iptal, |ui| {
        ui.set_tus_mesaj("".into());
        ui.set_tus_mesaj_hata(false);
    });
    bagla!(on_tus_yakala, |ui, metin| {
        let i = ui.get_tus_dinle();
        ui.set_tus_dinle(-1);
        if i < 0 {
            return;
        }
        let Some(ad) = tus::tus_adi(metin.as_str()) else {
            ui.set_tus_mesaj(t!("Bu tuş kullanılamaz, başka birini seç.", "That key can't be used, pick another.").into());
            ui.set_tus_mesaj_hata(true);
            return;
        };
        let d = durum();
        let mut dd = d.borrow_mut();
        dd.tus.tuslar[i as usize] = ad;
        ui.set_tus_mesaj("".into());
        tus_kaydet(&ui, &mut dd);
        if let Some((a, b)) = tus::cakisma(&dd.tus) {
            let ad = |x: usize| if dil::en() { tus::TUSLAR[x].3 } else { tus::TUSLAR[x].2 };
            ui.set_tus_mesaj(t!("Dikkat: \"{}\" ile \"{}\" aynı tuşta.", "Note: \"{}\" and \"{}\" share a key.", ad(a), ad(b)).into());
            ui.set_tus_mesaj_hata(true);
        }
        tus_yaz(&ui, &dd);
    });
    bagla!(on_tus_sifirla, |ui| {
        let d = durum();
        let mut dd = d.borrow_mut();
        dd.tus = tus::Duzen::default();
        dd.ayar.kol = false;
        dd.ayar.istem = "keys".into();
        dd.ayar.fare_1e1 = true;
        dd.ayar.yaz();
        tus_kaydet(&ui, &mut dd);
        tus_yaz(&ui, &dd);
        if !ui.get_tus_mesaj_hata() {
            ui.set_tus_mesaj(t!("Rampa'nın varsayılan düzenine dönüldü.", "Back to Rampa's default layout.").into());
        }
    });
    bagla!(on_tus_cakisma_duzelt, |ui| {
        let d = durum();
        let mut dd = d.borrow_mut();
        let n = tus::cakisma_duzelt(&mut dd.tus);
        ui.set_tus_mesaj_hata(false);
        tus_kaydet(&ui, &mut dd);
        tus_yaz(&ui, &dd);
        if !ui.get_tus_mesaj_hata() {
            ui.set_tus_mesaj(if n > 0 {
                t!("{} tuş çakışması otomatik düzeltildi.", "{} key conflict(s) fixed automatically.", n)
            } else {
                t!("Çakışan tuş yok.", "No key conflicts.")
            }.into());
        }
    });

    // ---------- Sistem, güncellemeler & bakım
    bagla!(on_optimize, |ui| { optimize(&ui); });
    bagla!(on_adimlar_kapat, |ui| { ui.set_adimlar(model(vec![])); });
    bagla!(on_onbellek_aktar, |ui| { onbellek_aktar_ac(&ui); });
    bagla!(on_eski_temizlik_ac, |ui| { eski_kurulum_yenile(&ui, true); });
    bagla!(on_eski_klasor_ac, |_ui, i| {
        if let Some(e) = durum().borrow().eski_kurulumlar.get(i as usize) {
            if e.zip {
                let _ = Command::new("explorer").arg(format!("/select,{}", e.yol.display())).spawn();
            } else {
                let _ = Command::new("explorer").arg(&e.yol).spawn();
            }
        }
    });
    // 6 GB'lık klasör silmek dakikalar sürebilir: arka planda, satırda "Siliniyor…" (10.12 Yiğit: "yanıt vermiyor")
    bagla!(on_eski_sil, |ui, i| {
        if ui.get_eski_siliniyor() >= 0 {
            return;
        }
        let (yol, aktif) = {
            let d = durum();
            let dd = d.borrow();
            let Some(e) = dd.eski_kurulumlar.get(i as usize) else { return };
            (e.yol.clone(), dd.paket.as_ref().map(|p| p.dir.clone()))
        };
        ui.set_eski_siliniyor(i);
        ui.set_eski_mesaj_hata(false);
        ui.set_eski_mesaj(SharedString::new());
        let z = ui.as_weak();
        std::thread::spawn(move || {
            let r = bakim::eski_kurulum_sil(&yol, aktif.as_deref());
            ana(&z, move |ui| {
                ui.set_eski_siliniyor(-1);
                match r {
                    Ok(b) => {
                        ui.set_eski_mesaj_hata(false);
                        ui.set_eski_mesaj(t!("Silindi: {} yer açıldı.", "Deleted: freed {}.", sistem::gb(b)).into());
                        eski_kurulum_yenile(&ui, false);
                        kontrol_baslat(&ui);
                    }
                    Err(e) => {
                        ui.set_eski_mesaj_hata(true);
                        ui.set_eski_mesaj(e.into());
                    }
                }
            });
        });
    });
    bagla!(on_kontrol_yenile, |ui| {
        kontrol_baslat(&ui);
        ram_yaz(&ui);
    });
    bagla!(on_ram_yenile, |ui| { ram_yaz(&ui); });
    bagla!(on_ram_kapat, |ui, exe| {
        if takilma::kapat(exe.as_str()) {
            ui.set_bildirim(t!("{} kapatılması istendi.", "Asked {} to close.", exe).into());
        }
        let z = ui.as_weak();
        slint::Timer::single_shot(Duration::from_millis(1200), move || {
            if let Some(ui) = z.upgrade() {
                ram_yaz(&ui);
            }
        });
    });
    bagla!(on_gunc_denetle, |ui| { gunc_denetle(&ui, true); });
    bagla!(on_rampa_guncelle, |ui| { rampa_guncelle(&ui); });
    bagla!(on_rampa_yeniden, |ui| { rampa_yeniden(&ui); });
    bagla!(on_larp_guncelle, |ui| { larp_guncelle(&ui); });
    bagla!(on_paket_hazirla, |ui| { paket_hazirla(&ui); });
    bagla!(on_teshis_kopyala, |ui| { teshis_kopyala(&ui); });

    // ---------- MFG Unlocker
    bagla!(on_mfg_kur, |ui| { mfg_kur(&ui); });
    bagla!(on_mfg_kaldir, |ui| {
        let d = durum();
        let dd = d.borrow();
        if larp_acik() || dd.oyun_bizde {
            return;
        }
        let Some(p) = &dd.paket else { return };
        mfg::yerlesik_kapat(&p.bin());
        match mfg::kaldir(&p.bin()) {
            Ok(()) => {
                // RTX 20/30'da DLSS kare üretimi modsuz çalışmaz: uyumlu hale getir
                let dosya = p.ayar_dosyasi();
                let sorun = grafik::tutarlilik_fg(&dosya, kart_turu(&dd), dlss_fg_destekli(&dd));
                let duz: Vec<_> = sorun.iter().flat_map(|s| s.duzeltme.clone()).collect();
                let _ = grafik::yaz(&dosya, &duz);
                ui.set_mfg_mesaj(if duz.is_empty() {
                    t!("MFG Unlocker kaldırıldı.", "MFG Unlocker removed.")
                } else {
                    t!("MFG Unlocker kaldırıldı; kare üretimi kartına uygun hale getirildi.", "MFG Unlocker removed; frame generation set back to what your card supports.")
                }.into());
                ui.set_mfg_mesaj_hata(false);
            }
            Err(e) => {
                ui.set_mfg_mesaj(e.into());
                ui.set_mfg_mesaj_hata(true);
            }
        }
        mfg_yaz(&ui, &dd);
        grafik_yaz(&ui, &dd);
    });
    bagla!(on_mfg_3x, |ui| {
        let d = durum();
        let dd = d.borrow();
        if larp_acik() {
            ui.set_mfg_mesaj(t!("Oyun açıkken değiştirmiyorum. Kapatınca tekrar bas.", "Not while the game runs. Press again after closing it.").into());
            ui.set_mfg_mesaj_hata(true);
            return;
        }
        let Some(p) = &dd.paket else { return };
        let kv = [("picture", "upscaler", "dlss".to_string()), ("picture", "frame_generation", "3x".to_string()),
                  ("picture", "frame_generator", "dlss".to_string())];
        if grafik::yaz(&p.ayar_dosyasi(), &kv).is_ok() {
            ui.set_mfg_mesaj(if p.gimzzy() {
                t!("Kare üretimi DLSS 3x oldu. Gimzzy'de oyunda F10 → MFG unlocker'ı aç, Kare üretimi'nden 2x-6x seç.",
                   "Frame generation set to DLSS 3x. On Gimzzy, in game: F10 → turn on MFG unlocker, then pick 2x to 6x under Frame generation.")
            } else if baslat::YENI_KART.load(Ordering::Relaxed) {
                t!("Kare üretimi DLSS 3x oldu. RTX 40/50'de larp'ın kendi kilit açıcısı çalışır: oyunda F10 → Kare üretimi'nden 2x-6x.",
                   "Frame generation set to DLSS 3x. On RTX 40/50 larp's own unlocker works: in game, F10 → Frame generation for 2x to 6x.")
            } else {
                t!("Kare üretimi DLSS 3x oldu. Oyunda Backspace ile modun menüsünden 2x-6x arası seçebilirsin.",
                   "Frame generation set to DLSS 3x. In game, Backspace opens the mod's menu for 2x to 6x.")
            }.into());
            ui.set_mfg_mesaj_hata(false);
        }
        mfg_yaz(&ui, &dd);
        grafik_yaz(&ui, &dd);
    });

    // ---------- HelixSR FG
    bagla!(on_helix_kur, |ui| { helix_kur(&ui); });
    bagla!(on_helix_kaldir, |ui| {
        let d = durum();
        let dd = d.borrow();
        if larp_acik() || dd.oyun_bizde {
            return;
        }
        let Some(p) = &dd.paket else { return };
        match helix::kaldir(&p.bin()) {
            Ok(()) => {
                // RTX 20/30'da DLSS kare üretimi modsuz çalışmaz: kartına uygun hale getir
                let dosya = p.ayar_dosyasi();
                let sorun = grafik::tutarlilik_fg(&dosya, kart_turu(&dd), dlss_fg_destekli(&dd));
                let duz: Vec<_> = sorun.iter().flat_map(|s| s.duzeltme.clone()).collect();
                let _ = grafik::yaz(&dosya, &duz);
                ui.set_helix_mesaj(if duz.is_empty() {
                    t!("HelixSR FG kaldırıldı.", "HelixSR FG removed.")
                } else {
                    t!("HelixSR FG kaldırıldı; kare üretimi kartına uygun hale getirildi.", "HelixSR FG removed; frame generation set back to what your card supports.")
                }.into());
                ui.set_helix_mesaj_hata(false);
            }
            Err(e) => {
                ui.set_helix_mesaj(e.into());
                ui.set_helix_mesaj_hata(true);
            }
        }
        helix_yaz(&ui, &dd);
        mfg_yaz(&ui, &dd);
        grafik_yaz(&ui, &dd);
    });
    bagla!(on_helix_3x, |ui| {
        let d = durum();
        let dd = d.borrow();
        if larp_acik() {
            ui.set_helix_mesaj(t!("Oyun açıkken değiştirmiyorum. Kapatınca tekrar bas.", "Not while the game runs. Press again after closing it.").into());
            ui.set_helix_mesaj_hata(true);
            return;
        }
        let Some(p) = &dd.paket else { return };
        let amd_veya_diger = dd.bilgi.as_ref().map_or(false, |b| grafik::kart_turu(&b.kart) == grafik::Kart::Diger);
        if helix_ac(p, amd_veya_diger).is_ok() {
            ui.set_helix_mesaj(t!("Kare üretimi DLSS 3x oldu. Oyunda F10 → Kare üretimi'nden 2x-4x arası seçebilirsin.",
                                  "Frame generation set to DLSS 3x. In game, pick 2x to 4x in F10 → Frame generation.").into());
            ui.set_helix_mesaj_hata(false);
        }
        helix_yaz(&ui, &dd);
        grafik_yaz(&ui, &dd);
        modlar_yaz(&ui, &dd);
    });
    bagla!(on_mod_filtre_sec, |ui, f| {
        let d = durum();
        let mut dd = d.borrow_mut();
        dd.mod_filtre = f;
        modlar_yaz(&ui, &dd);
        drop(dd);
        if f == 4 {
            yetiskin_tazele(&ui);
        }
    });
    bagla!(on_yetiskin_onayla, |ui| {
        let d = durum();
        let mut dd = d.borrow_mut();
        dd.ayar.yetiskin = true;
        dd.ayar.yaz();
        dd.mod_filtre = 4;
        ui.set_yetiskin_onay(true);
        ui.set_mod_filtre(4);
        modlar_yaz(&ui, &dd);
        drop(dd);
        yetiskin_tazele(&ui);
    });
    bagla!(on_mod_kur, |ui, id| { topluluk_mod_kur(&ui, id.to_string()); });
    bagla!(on_mod_hepsini_guncelle, |ui| {
        if larp_acik() {
            return;
        }
        let hedefler: Vec<String> = {
            let d = durum();
            let dd = d.borrow();
            let Some(h) = modlar::hedef_bul(dd.paket.as_ref(), &dd.ayar) else { return };
            modlar::KATALOG
                .iter()
                .filter_map(|t| {
                    if dd.mod_suruyor.contains_key(t.id) {
                        return None;
                    }
                    let son = dd.mod_son.get(t.id)?;
                    let md = modlar::durum(t, &h);
                    (md.kurulu && md.cakisma.is_empty() && indir::yeni_mi(&son.tag_name, &md.surum))
                        .then(|| t.id.to_string())
                })
                .collect()
        };
        for id in hedefler {
            topluluk_mod_kur(&ui, id);
        }
    });
    bagla!(on_kars_degisti, |ui| {
        let d = durum();
        rapor_yaz(&ui, &d.borrow());
    });
    bagla!(on_mod_kart_sec, |ui, v| {
        let d = durum();
        let mut dd = d.borrow_mut();
        if dd.ayar.mod_kart != v {
            dd.ayar.mod_kart = v;
            dd.ayar.yaz();
        }
        ui.set_mod_kart(v);
    });
    bagla!(on_oto_mod_gunc_degistir, |ui| {
        let d = durum();
        let yeni = {
            let mut dd = d.borrow_mut();
            dd.ayar.oto_mod_gunc = !dd.ayar.oto_mod_gunc;
            dd.ayar.yaz();
            dd.ayar.oto_mod_gunc
        };
        ui.set_oto_mod_gunc(yeni);
        ui.set_bildirim(if yeni {
            t!("Otomatik mod güncellemesi açıldı.", "Automatic mod updates turned on.")
        } else {
            t!("Otomatik mod güncellemesi kapatıldı. Modları istediğinde elle güncelleyebilirsin.",
               "Automatic mod updates turned off. You can update mods by hand anytime.")
        }.into());
    });
    bagla!(on_mod_kaldir, |ui, id| { topluluk_mod_kaldir(&ui, id.to_string()); });
    bagla!(on_mod_ac_kapa, |ui, id, acik| { topluluk_mod_ac_kapa(&ui, id.to_string(), acik); });
    bagla!(on_mod_ayar_ac, |ui, id| { topluluk_mod_ayar_ac(&ui, id.to_string()); });
    bagla!(on_mod_github, |_ui, id| {
        if let Some(y) = yetiskin::Yama::bul(id.as_str()) {
            let _ = Command::new("explorer").arg(y.sayfa()).spawn();
        } else if let Some(t) = modlar::bul(id.as_str()) {
            let _ = Command::new("explorer").arg(format!("https://github.com/{}", t.repo)).spawn();
        }
    });
    bagla!(on_mod_klasor_ac, |_ui| {
        let d = durum();
        let dd = d.borrow();
        if let Some(h) = modlar::hedef_bul(dd.paket.as_ref(), &dd.ayar) {
            let _ = std::fs::create_dir_all(&h.mods_dir);
            let _ = Command::new("explorer").arg(&h.mods_dir).spawn();
        }
    });

    // ---------- port
    bagla!(on_port_sec, |ui, ozel| {
        let d = durum();
        let mut dd = d.borrow_mut();
        dd.ayar.port = if ozel { Port::Ozel } else { Port::Larp };
        dd.ayar.yaz();
        paket_hedefi_yenile(&ui, &mut dd);
        if ozel && dd.ayar.ozel_exe.is_none() {
            drop(dd);
            ui.invoke_ozel_exe_sec();
        }
    });
    bagla!(on_ozel_exe_sec, |ui| {
        let Some(exe) = rfd::FileDialog::new().set_title(t!("Portun exe'sini seç", "Choose the port's exe")).add_filter("exe", &["exe"]).pick_file() else { return };
        let d = durum();
        let mut dd = d.borrow_mut();
        let ad = exe.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        dd.ayar.ozel_exe = Some(exe);
        dd.ayar.port = Port::Ozel;
        dd.ayar.yaz();
        paket_hedefi_yenile(&ui, &mut dd);
        ui.set_bildirim(t!("{} seçildi. OYNA'ya basınca açılır.", "{} selected. It starts when you press PLAY.", ad).into());
    });
    bagla!(on_ozel_arg_yaz, |ui, s| {
        let d = durum();
        let mut dd = d.borrow_mut();
        dd.ayar.ozel_arg = s.to_string();
        dd.ayar.yaz();
        paket_yaz(&ui, &dd);
        modlar_yaz(&ui, &dd);
    });

    // Sürekli hareketin saati: 24 fps, yalnız oyun kapalı ve pencere öndeyken
    let saat = Rc::new(slint::Timer::default());
    {
        let z = ui.as_weak();
        let bas = Instant::now();
        saat.start(slint::TimerMode::Repeated, Duration::from_millis(42), move || {
            if let Some(ui) = z.upgrade() {
                if ui.get_odakta() && !ui.get_oyun_acik() && ui.get_hareket() {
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
                    // Rampa'ya geri dönüldü: oyunda (F10) ya da elle değişen settings.ini Grafik'te görünsün (10.12)
                    if o && ui.get_sayfa() == 2 && !ui.get_oyun_acik() {
                        let d = durum();
                        if let Ok(dd) = d.try_borrow() {
                            grafik_yaz(&ui, &dd);
                        };
                    }
                }
                let canli = o && !ui.get_oyun_acik();
                if canli != saat2.running() {
                    if canli { saat2.restart(); } else { saat2.stop(); }
                }
            }
        });
    }

    // Rapor > Log açıkken: logu saniyede bir yenile (dosya değişmediyse okumaz)
    let log_saat = slint::Timer::default();
    {
        let z = ui.as_weak();
        let mut son: (u64, u64, String, PathBuf) = (0, 0, String::new(), PathBuf::new());
        log_saat.start(slint::TimerMode::Repeated, Duration::from_millis(1000), move || {
            let Some(ui) = z.upgrade() else { return };
            if ui.get_sayfa() != 5 || ui.get_rapor_sol() != 3 {
                son.2 = "\u{0}".into(); // sekmeye dönünce yeniden oku
                return;
            }
            let Some(dir) = durum().borrow().paket.as_ref().map(|p| p.log_dir()) else { return };
            let (boy, zaman) = canli_log::imza(&dir);
            let ara = ui.get_log_ara().to_string();
            if (boy, zaman) == (son.0, son.1) && ara == son.2 && dir == son.3 {
                return;
            }
            let v = canli_log::oku(&dir, &ara);
            ui.set_log_bilgi(if v.is_empty() {
                if ara.trim().is_empty() {
                    t!("Henüz log yok. Oyunu Rampa'dan açınca buraya canlı akar.", "No log yet. Start the game from Rampa and it streams here live.")
                } else {
                    t!("\"{}\" geçen satır yok.", "No lines contain \"{}\".", ara.trim())
                }
            } else {
                t!("{} · son {} satır", "{} · last {} lines", dir.join("play.log").display(), v.len())
            }.into());
            ui.set_log_satirlar(model(v.into_iter().map(|s| LogSatir { metin: s.metin.into(), tur: s.tur }).collect()));
            ui.set_log_surum(ui.get_log_surum() + 1);
            son = (boy, zaman, ara, dir);
        });
    }

    // Oyun açık mı + son oturum + örnekler: 3 sn'de bir
    let zamanlayici = slint::Timer::default();
    {
        let z = ui.as_weak();
        zamanlayici.start(slint::TimerMode::Repeated, Duration::from_secs(3), move || {
            let Some(ui) = z.upgrade() else { return };
            let d = durum();
            // larp-dilih ön derlemesi sürüyor: larp.exe açık görünür ama oyun değil. Oyun açık sayılmaz, eski
            // play.log'dan shader kartı yazılmaz, larp güncellemesi de beklemez (dosyalar kullanımda)
            if d.borrow().on_derleme.is_some() {
                return;
            }
            let (bizde, rpc_etkin) = {
                let dd = d.borrow();
                (dd.oyun_bizde, dd.ayar.discord_rpc)
            };
            let acik = bizde || larp_acik();
            let degisti = ui.get_oyun_acik() != acik;
            ui.set_oyun_acik(acik);
            discord_rpc::guncelle(acik, rpc_etkin);
            if acik {
                ornek_al(&ui);
            }
            if !acik || degisti {
                oturum_yaz(&ui, &mut d.borrow_mut());
            }
            // Rampa dışından açılmış oyun kapandı: oturumu kaydet
            if degisti && !acik && !bizde {
                let mut dd = d.borrow_mut();
                if let Some(p) = &dd.paket {
                    let saves = kayit_dir(p);
                    std::thread::spawn(move || { let _ = kayit::yedekle(&saves, "oturum-sonu"); });
                    gecmis::kaydet(&p.log_dir(), "Özel", dd.ayar.series_x, &p.surum(), fg_carpani(p));
                }
                dd.gecmis = gecmis::oku();
                rapor_yaz(&ui, &dd);
                grafik_yaz(&ui, &dd);
            }
            if !acik {
                ui.set_onayar_mesaj(SharedString::new());
                // oyun açıkken Kur'a basılan modlar şimdi kurulur
                let bekleyen_modlar = std::mem::take(&mut d.borrow_mut().mod_bekleyen);
                for id in bekleyen_modlar {
                    topluluk_mod_kur(&ui, id);
                }
                let (bekleyen, eski) = {
                    let dd = d.borrow();
                    (dd.oto_rampa || dd.oto_larp, dd.son_denetim.elapsed() > Duration::from_secs(900))
                };
                if bekleyen {
                    oto_guncelle(&ui);
                } else if eski && !ui.get_gunc_suruyor() {
                    gunc_denetle(&ui, false);
                }
            }
        });
    }

    yama_bagla(&ui, &d);
    yama_yenile(&ui, &d.borrow());

    // çerçevesiz pencere: sürükle / küçült / kapat
    bagla!(on_surukle, |ui| {
        use slint::winit_030::WinitWindowAccessor;
        ui.window().with_winit_window(|w| {
            let _ = w.drag_window();
        });
    });
    bagla!(on_dil_sec, |ui, en| {
        dil_degistir(&ui, Some(if en { dil::Dil::En } else { dil::Dil::Tr }));
    });
    bagla!(on_discord_rpc_degistir, |ui| {
        let d = durum();
        let (yeni, acik) = {
            let mut dd = d.borrow_mut();
            dd.ayar.discord_rpc = !dd.ayar.discord_rpc;
            dd.ayar.yaz();
            (dd.ayar.discord_rpc, dd.oyun_bizde || larp_acik())
        };
        ui.set_discord_rpc(yeni);
        discord_rpc::guncelle(acik, yeni);
    });
    bagla!(on_oto_larp_gunc_degistir, |ui| {
        let d = durum();
        let yeni = {
            let mut dd = d.borrow_mut();
            dd.ayar.oto_larp_gunc = !dd.ayar.oto_larp_gunc;
            if !dd.ayar.oto_larp_gunc {
                dd.oto_larp = false;
            }
            dd.ayar.yaz();
            dd.ayar.oto_larp_gunc
        };
        ui.set_oto_larp_gunc(yeni);
        ui.set_bildirim(if yeni {
            t!("Otomatik larp güncellemesi açıldı.", "Automatic larp updates turned on.")
        } else {
            t!("Otomatik larp güncellemesi kapatıldı. İstediğinde Sistem → Güncelle ile kendin geçersin.", "Automatic larp updates turned off. Update anytime from System → Update.")
        }.into());
    });
    bagla!(on_tema_degistir, |ui| {
        let d = durum();
        let (yilbasi, etiket) = {
            let mut dd = d.borrow_mut();
            dd.ayar.tema = match dd.ayar.tema.as_str() {
                "oto" => "yilbasi".into(),
                "yilbasi" => "normal".into(),
                _ => "oto".into(),
            };
            dd.ayar.yaz();
            (yenilik::yilbasi(&dd.ayar), tema_etiket(&dd.ayar))
        };
        ui.set_yilbasi(yilbasi);
        ui.set_tema_etiket(etiket.into());
        ui.set_tema_ad(tema_ad(&d.borrow().ayar).into());
    });
    bagla!(on_gorunum_degistir, |ui| {
        let d = durum();
        {
            let mut dd = d.borrow_mut();
            dd.ayar.gorunum = if dd.ayar.gorunum == "sade" { "gunbatimi".into() } else { "sade".into() };
            dd.ayar.gorunum_secildi = true;
            dd.ayar.yaz();
        }
        gorunum_uygula(&ui, &d.borrow().ayar);
    });
    bagla!(on_gorunum_sec, |ui, g| {
        let d = durum();
        {
            let mut dd = d.borrow_mut();
            dd.ayar.gorunum = if g.as_str() == "sade" { "sade".into() } else { "gunbatimi".into() };
            dd.ayar.gorunum_secildi = true;
            dd.ayar.yaz();
        }
        ui.set_gorunum_sor(false);
        ayarlar_yaz(&ui, &d.borrow().ayar);
    });
    // ---------- Ayarlar (dişli)
    bagla!(on_dil_ayarla, |ui, i| {
        let secim = usize::try_from(i).ok().and_then(|i| dil::HEPSI.get(i).copied());
        dil_degistir(&ui, secim);
        ayarlar_yaz(&ui, &durum().borrow().ayar);
    });
    bagla!(on_olcek_kaydir, |ui, adim| {
        let d = durum();
        let mut dd = d.borrow_mut();
        let i = ayar::OLCEKLER.iter().position(|o| *o == dd.ayar.olcek).unwrap_or(0) as i32;
        let yeni = (i + adim).clamp(0, ayar::OLCEKLER.len() as i32 - 1) as usize;
        dd.ayar.olcek = ayar::OLCEKLER[yeni];
        dd.ayar.yaz();
        ayarlar_yaz(&ui, &dd.ayar);
    });
    bagla!(on_yeniden_baslat, |ui| {
        let _ = &ui;
        if let Ok(exe) = std::env::current_exe() {
            // açılışta ölçek yeniden hesaplansın: bu sürecin ayarladığı SLINT_SCALE_FACTOR çocuğa geçmesin
            if Command::new(&exe).env_remove("SLINT_SCALE_FACTOR").spawn().is_ok() {
                discord_rpc::kapat();
                let _ = slint::quit_event_loop();
            }
        }
    });
    bagla!(on_hareket_degistir, |ui, a| {
        let d = durum();
        let mut dd = d.borrow_mut();
        dd.ayar.hareket = a;
        dd.ayar.yaz();
        ui.set_hareket(a);
    });
    // Ayarlar > İndirme klasörü: sonraki port indirmeleri buraya açılır; kurulu portlar yerinde kalır
    bagla!(on_indirme_klasoru_sec, |ui| {
        let Some(p) = klasor_sec(&t!("Portların indirileceği klasörü seç", "Choose the folder for port downloads")) else { return };
        let d = durum();
        let mut dd = d.borrow_mut();
        dd.ayar.indirme_ust = Some(p.clone());
        dd.ayar.yaz();
        larp_indir::ust_ayarla(Some(p));
        ayarlar_yaz(&ui, &dd.ayar);
        ui.set_bildirim(t!("Bundan sonra portlar bu klasöre iner. Kurulu portların yerinde kalır.", "Ports now download to this folder. Installed ports stay where they are.").into());
    });
    bagla!(on_indirme_klasoru_sifirla, |ui| {
        let d = durum();
        let mut dd = d.borrow_mut();
        dd.ayar.indirme_ust = None;
        dd.ayar.yaz();
        larp_indir::ust_ayarla(None);
        ayarlar_yaz(&ui, &dd.ayar);
    });
    bagla!(on_sayim_degistir, |ui| {
        let d = durum();
        let mut dd = d.borrow_mut();
        dd.ayar.sayim = !dd.ayar.sayim;
        dd.ayar.yaz();
        nabiz::ayarla(dd.ayar.sayim);
        ui.set_sayim(dd.ayar.sayim);
        if !dd.ayar.sayim {
            ui.set_canli_sayi(-1);
        }
    });
    bagla!(on_kucul_degistir, |ui, a| {
        let d = durum();
        let mut dd = d.borrow_mut();
        dd.ayar.kucul = a;
        dd.ayar.yaz();
        ui.set_kucul(a);
    });
    ui.on_discord_ac(|| {
        let _ = Command::new("explorer").arg("https://discord.gg/ssYqQsQ3gp").spawn();
    });
    bagla!(on_kucult, |ui| { ui.window().set_minimized(true); });
    ui.on_kapat(|| {
        discord_rpc::kapat();
        let _ = slint::quit_event_loop();
    });

    // giriş animasyonu: pencere görünüp ilk kare çizildikten sonra
    {
        let z = ui.as_weak();
        slint::Timer::single_shot(Duration::from_millis(180), move || {
            if let Some(ui) = z.upgrade() {
                kose_yuvarla(&ui);
                ui.set_yuklendi(true);
                ram_yaz(&ui);
                eklenti_kurtar(&ui);
                ayni_port_devral(&ui);
                acilis_doktoru(&ui);
                // eksik VODKA runtime'ları açılışta kendiliğinden indirilmez (10.12: güncelleme sonrası açılan yeni exe'nin
                // gizli PowerShell + indirme yapması Defender'da Trojan:Win32/Bearfoos.B!ml sezgisine düştü); Sistem'deki
                // "Eksikleri kur" ve VODKA kurulumu kullanıcı basınca yapar
                // ekran görüntüsü için: RAMPA_TEST_SAYFA=6 o sayfayla başlar
                if let Some(n) = std::env::var("RAMPA_TEST_TK_SEKME").ok().and_then(|v| v.parse::<i32>().ok()) {
                    ui.set_tk_sekme(n);
                }
                if std::env::var_os("RAMPA_TEST_COZ").is_some() {
                    ui.set_coz_test(true);
                }
                if let Some(n) = std::env::var("RAMPA_TEST_SAYFA").ok().and_then(|v| v.parse::<i32>().ok()) {
                    ui.set_sayfa(n);
                    ui.invoke_sayfa_acildi(n);
                }
                if std::env::var_os("RAMPA_TEST_YAS").is_some() {
                    ui.set_yetiskin_soru(true);
                }
                if let Some(f) = std::env::var("RAMPA_TEST_FILTRE").ok().and_then(|v| v.parse::<i32>().ok()) {
                    ui.set_mod_filtre(f);
                    ui.invoke_mod_filtre_sec(f);
                }
                // ekran görüntüsü için: RAMPA_TEST_KURULUM=1|2|3 kurulum penceresini açık başlatır
                if let Some(a) = std::env::var("RAMPA_TEST_KURULUM").ok().and_then(|v| v.parse().ok()) {
                    kurulum_ac(&ui, a);
                }
                // ekran görüntüsü için: RAMPA_TEST_PROFIL=1 "Kim oynuyor?" penceresini örnek profillerle açar (yazmaz)
                if std::env::var_os("RAMPA_TEST_PROFIL").is_some() {
                    // açılıştaki paket_yaz'dan sonra (yoksa gerçek liste örneğin üstüne yazılır); ayar dosyasına yazılmaz
                    let z = ui.as_weak();
                    slint::Timer::single_shot(Duration::from_millis(2500), move || {
                        let Some(ui) = z.upgrade() else { return };
                        let mut a = durum().borrow().ayar.clone();
                        if a.profiller.is_empty() {
                            a.profiller = vec!["Ali".into(), "Ayşe".into()];
                            a.profil = "Ali".into();
                        }
                        profil_yaz(&ui, &a);
                        ui.set_profil_mesaj(t!("Ayşe eklendi. Seçmek için üstüne tıkla.", "Ayşe added. Click it to switch.").into());
                        ui.set_profil_pencere(true);
                    });
                }
                if let Ok(v) = std::env::var("RAMPA_TEST_DIL_SEC") {
                    let z = ui.as_weak();
                    slint::Timer::single_shot(Duration::from_millis(1500), move || {
                        if let Some(ui) = z.upgrade() {
                            ui.invoke_dil_sec(v == "en");
                        }
                    });
                }
                // ekran görüntüsü için: shader hazırlık kartı (oyun açık gibi)
                if std::env::var_os("RAMPA_TEST_DERLEME").is_some() {
                    derleme_yaz(&ui, None);
                }
                // ekran görüntüsü için: RAMPA_TEST_SAYFA=N o sayfayla açar
                if let Some(s) = std::env::var("RAMPA_TEST_SAYFA").ok().and_then(|v| v.parse::<i32>().ok()) {
                    ui.set_sayfa(s);
                    if s == 4 { ui.invoke_turkce_acildi(); } else { ui.invoke_sayfa_acildi(s); }
                }
                if let Some(f) = std::env::var("RAMPA_TEST_MOD_FILTRE").ok().and_then(|v| v.parse::<i32>().ok()) {
                    ui.set_mod_filtre(f);
                    ui.invoke_mod_filtre_sec(f);
                }
                // uçtan uca deneme: RAMPA_TEST_MOD_KUR=<id> Modlar'da o kartın Kur düğmesine basılmış gibi
                if let Ok(id) = std::env::var("RAMPA_TEST_MOD_KUR") {
                    topluluk_mod_kur(&ui, id);
                }
                // uçtan uca deneme: RAMPA_TEST_YARDIM=<eylem> Yardım'daki düğmeye basılmış gibi
                if let Ok(e) = std::env::var("RAMPA_TEST_YARDIM") {
                    yardim_eylem(&ui, &e);
                }
                // ekran görüntüsü için: RAMPA_TEST_KAYIT=1 Kayıtlar penceresini açar
                if std::env::var_os("RAMPA_TEST_KAYIT").is_some() {
                    ui.invoke_kayit_ac();
                    // RAMPA_TEST_KAYIT=hazir: Hazır kayıtlar görünümüyle açar (RAMPA_TEST_KAYIT=eski: eski larp sürümü penceresi)
                    if std::env::var("RAMPA_TEST_KAYIT").as_deref() == Ok("hazir") {
                        ui.invoke_kayit_hazir_ac();
                    }
                    if std::env::var("RAMPA_TEST_KAYIT").as_deref() == Ok("eski") {
                        ui.set_kayit_pencere(false);
                        // RAMPA_TEST_ESKI_PORT=4|5: dilih / VODKA eski sürüm penceresi
                        ui.invoke_eski_surum_ac(std::env::var("RAMPA_TEST_ESKI_PORT").ok().and_then(|v| v.parse().ok()).unwrap_or(0));
                    }
                }
                // uçtan uca deneme: RAMPA_TEST_MFG=3x açılınca "DLSS 3x'e geç"e basar
                if std::env::var("RAMPA_TEST_MFG").as_deref() == Ok("3x") {
                    ui.invoke_mfg_3x();
                }
                if std::env::var("RAMPA_TEST_MFG").as_deref() == Ok("kaldir") {
                    ui.invoke_mfg_kaldir();
                }
                // uçtan uca deneme: RAMPA_TEST_OYNA=1 açılınca Oyna'ya basar
                if std::env::var_os("RAMPA_TEST_OYNA").is_some() {
                    // RAMPA_TEST_KONSOL=x|s: önce konsol düğmesine basılmış gibi (UI geri çağrısıyla)
                    match std::env::var("RAMPA_TEST_KONSOL").as_deref() {
                        Ok("x") => ui.invoke_konsol_sec(true),
                        Ok("s") => ui.invoke_konsol_sec(false),
                        _ => {}
                    }
                    oyna(&ui);
                }
                // ekran görüntüsü için: RAMPA_TEST_PENCERE=onay|on|port
                match std::env::var("RAMPA_TEST_PENCERE").as_deref() {
                    Ok("onay") => onbellek_temizle_sor(&ui),
                    Ok("port") => ui.set_port_menu(true),
                    Ok("paketler") => {
                        let ornek = [("larp-dilih-v1.2.4.3", "larp-dilih v1.2.4.3", 1, "", true), ("Larp-v1.3.0-rc.1", "v1.3.0-rc.1", 2, "4.0 GB", false),
                                     ("larp-dilih-v1.2.4.2", "larp-dilih v1.2.4.2", 2, "2.5 GB", false), ("Larp-v1.2.6-rc.1", "v1.2.6-rc.1", 2, "4.6 GB", false),
                                     ("GimzzyLarpV4.0.4", "Gimzzy V4", 2, "3.1 GB", false), ("Larp-v1.2.4", "v1.2.4", 1, "", false)];
                        ui.set_paket_adaylar(model(ornek.iter().map(|(ad, sv, sh, ob, sec)| PaketAday {
                            ad: (*ad).into(), surum: (*sv).into(), yer: format!(r"~\Downloads\{ad}").into(), zip: false, secili: *sec,
                            onbellek: (*ob).into(), shader: *sh, tur: haber::kart_no(ad).map_or(-1, |n| n as i32),
                        }).collect()));
                        let pk = |s: &str, y: bool, o: bool, k: bool, p: f32, f: f32| PortKartBilgi { surum: s.into(), yeni: y, oneri: o, kurulu: k, puan: p, fps: f };
                        ui.set_port_kart_bilgi(model(vec![pk("v1.3.1-rc.3", true, false, true, 89.8, 28.4), pk("v1.3.1-rc.3", true, false, false, 88.5, 28.2),
                            pk("", false, false, true, 85.2, 23.2), pk("v1.6", true, false, false, 0.0, 0.0), pk("v1.2.4.3", true, true, true, 0.0, 0.0),
                            pk("v0.4.11", true, true, false, 0.0, 0.0)]));
                        ui.set_ps_su_an(4);
                        ui.set_ps_secili(std::env::var("RAMPA_TEST_PS").ok().and_then(|v| v.parse().ok()).unwrap_or(4));
                        ui.set_paket_secici(true);
                    }
                    Ok("eski") => eski_kurulum_yenile(&ui, true),
                    Ok("on") => {
                        ui.set_on_liste(model(["Edge:2,1 GB", "Claude:1,7 GB", "Brave:1,5 GB", "Discord:0,8 GB"].iter().map(|x| {
                            let (ad, d) = x.split_once(':').unwrap();
                            Bilgi { ad: ad.into(), deger: d.into() }
                        }).collect()));
                        ui.set_on_metin(t!("Boş RAM {} kaldı. Bu oyun çok RAM ister; RAM dolunca oyun saniyelerce donar. Şunlar arka planda {} yiyor:",
                                           "Only {} of RAM is free. This game needs a lot; when RAM runs out it freezes for seconds. These use {} in the background:", "3,2 GB", "2,7 GB").into());
                        ui.set_on_kontrol(true);
                    }
                    _ => {}
                }
            }
        });
    }

    // Deneme: RAMPA_TEST_KARE="çıktı.bmp;saniye" → o kadar sonra pencereyi kendi çizip BMP'ye yazar ve kapanır.
    // araclar\gizli_ekran.ps1 bunu görünmez ayrı bir masaüstünde çalıştırır (10.12 Yiğit: "ekranıma çıkarma").
    if let Ok(v) = std::env::var("RAMPA_TEST_KARE") {
        let (yol, sn) = v.split_once(';').map(|(a, b)| (a.to_string(), b.parse::<f32>().unwrap_or(10.0))).unwrap_or((v.clone(), 10.0));
        let z = ui.as_weak();
        slint::Timer::single_shot(Duration::from_secs_f32(sn), move || {
            if let Some(ui) = z.upgrade() {
                match ui.window().take_snapshot() {
                    Ok(b) => {
                        let (w, h) = (b.width(), b.height());
                        let mut v = Vec::with_capacity(54 + (w * h * 4) as usize);
                        let boy = 54 + w * h * 4;
                        v.extend_from_slice(b"BM");
                        v.extend_from_slice(&boy.to_le_bytes());
                        v.extend_from_slice(&[0; 4]);
                        v.extend_from_slice(&54u32.to_le_bytes());
                        v.extend_from_slice(&40u32.to_le_bytes());
                        v.extend_from_slice(&(w as i32).to_le_bytes());
                        v.extend_from_slice(&(-(h as i32)).to_le_bytes()); // yukarıdan aşağı
                        v.extend_from_slice(&1u16.to_le_bytes());
                        v.extend_from_slice(&32u16.to_le_bytes());
                        v.extend_from_slice(&[0; 24]);
                        for p in b.as_slice() {
                            v.extend_from_slice(&[p.b, p.g, p.r, 255]);
                        }
                        let _ = std::fs::write(&yol, v);
                    }
                    Err(e) => {
                        let _ = std::fs::write(format!("{yol}.hata.txt"), e.to_string());
                    }
                }
            }
            std::process::exit(0);
        });
    }

    let r = ui.run();
    discord_rpc::kapat();
    // dilih'te başlatıcı kapanırken süren ön derleme durdurulur (PrepareForm: OwnerGone → Kill); sonraki Oyna kaldığı yerden sürer
    if let Some(k) = durum().borrow().on_derleme.clone() {
        k.iptal_et();
    }
    r
}

// ---------------------------------------------------------------- Türkçe yama

/// Gün batımı / Sade görünümünü arayüze uygular (T.sade). Ekran testi: RAMPA_TEST_GORUNUM=sade
fn gorunum_uygula(ui: &AppWindow, a: &Ayar) {
    let g = std::env::var("RAMPA_TEST_GORUNUM").unwrap_or_else(|_| a.gorunum.clone());
    let sade = g == "sade";
    ui.global::<T>().set_sade(sade);
    ui.set_gorunum_ad(if sade { t!("Sade", "Minimal") } else { t!("Gün batımı", "Sunset") }.into());
}

fn tema_ad(a: &Ayar) -> String {
    match a.tema.as_str() {
        "yilbasi" => t!("Yılbaşı", "Winter"),
        "normal" => t!("Klasik", "Classic"),
        _ => t!("Otomatik", "Automatic"),
    }
}

/// Ayarlar sayfası (dişli): dil listesi, arayüz boyutu, hareket, küçülme.
fn ayarlar_yaz(ui: &AppWindow, a: &Ayar) {
    let diller: Vec<slint::SharedString> = dil::HEPSI.iter().map(|d| d.yerel_ad().into()).collect();
    ui.set_diller(model(diller));
    ui.set_dil_secili(a.dil.and_then(|s| dil::HEPSI.iter().position(|d| *d == s)).map_or(-1, |i| i as i32));
    ui.set_sistem_dil(dil::sistem_dili().yerel_ad().into());
    ui.set_olcek_metin(if a.olcek == 0 { t!("Otomatik", "Automatic") } else { t!("%{}", "{}%", a.olcek) }.into());
    let acilis = pencere::acilis();
    let bekliyor = acilis.is_some_and(|o| o.yuzde != a.olcek);
    ui.set_olcek_bekliyor(bekliyor);
    let not = match acilis {
        _ if bekliyor => t!("Rampa yeniden başlayınca geçer.", "Applies when Rampa restarts."),
        Some(o) if o.sigdirildi => t!("Şu an %{:.0}: ekrana sığsın diye küçültüldü.", "Now {:.0}%: made smaller to fit your screen.", o.deger * 100.0),
        Some(o) => t!("Şu an %{:.0} (Windows ölçeği %{:.0}).", "Now {:.0}% (Windows scale {:.0}%).", o.deger * 100.0, o.sistem * 100.0),
        None => String::new(),
    };
    ui.set_olcek_not(not.into());
    ui.set_hareket(a.hareket);
    ui.set_kucul(a.kucul);
    ui.set_indirme_ozel(larp_indir::secilen_ust().is_some());
    ui.set_indirme_klasoru(kisalt(&larp_indir::otomatik_ust()).into());
    ui.set_tema_ad(tema_ad(a).into());
    gorunum_uygula(ui, a);
}

fn tema_etiket(a: &Ayar) -> String {
    match a.tema.as_str() {
        "yilbasi" => t!("Tema: Yılbaşı", "Theme: Winter"),
        "normal" => t!("Tema: Klasik", "Theme: Classic"),
        _ => t!("Tema: Otomatik", "Theme: Auto"),
    }
}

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
        ui.set_yama_kalinti(false);
        ui.set_yama_yer(t!("larp seçilmedi", "larp not chosen").into());
        ui.set_yama_calisma(0);
        ui.set_yama_calisma_metin("—".into());
        ui.set_yama_ozet(t!("Türkçe yama yok", "No Turkish patch").into());
        return;
    };
    let bin = p.bin();
    if !p.gimzzy() && !larp_acik() {
        yama::mods_a_tasi(&bin);
    }
    let y = yama::durum(&bin);
    ui.set_yama_kurulu(y.kurulu);
    ui.set_yama_kalinti(y.kalinti);
    ui.set_yama_kurulu_surum(y.surum.clone().unwrap_or_else(|| t!("elle kurulmuş", "installed by hand").into()).into());
    ui.set_yama_acik(y.acik);
    ui.set_yama_guvenli_harf(y.guvenli_harf);
    ui.set_yama_yer(kisalt(&yama::aktif_tr_yama_dir(&bin)).into());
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
        ui.set_yama_mesaj(yama::yabanci_mesaj(&bin).into());
        ui.set_yama_mesaj_hata(true);
    } else if y.kurulu && y.acik && !p.gimzzy() && !yama::mods_kurulu(&bin) && baslat::dis_mfg_dll(&bin) {
        // Yalnız eski bin\winmm.dll yerindeyse uyar (bin\mods\gta6-tr-yama.dll iken XeMFG ile birlikte çalışır)
        ui.set_yama_mesaj(t!(
            "XeSS MFG Unlocker / MFG Unlocker açıkken larp bin\\winmm.dll'i yüklemiyor. Yamayı yeniden kurunca bin\\mods\\ altına taşınır ve birlikte çalışır.",
            "While XeSS MFG Unlocker / MFG Unlocker is on, larp does not load bin\\winmm.dll. Reinstalling moves the patch into bin\\mods\\ so both work together."
        ).into());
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
                prerelease: false,
                draft: false,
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
    // Oyna'daki "Son haberler" Türkçe yama satırı için: Türkçe arayüzde açılışta bir kez sor
    if !dil::en() {
        yama_surum_sor(ui, d);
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
            let bin = p.bin();
            // Gimzzy'de yama winmm.dll olarak kurulur; o ad başka modunsa (eziogg'un MFG Unlocker'ı) bin\mods'a kurulur,
            // Rampa'nın yükleyicisi oradan yükler
            let mods_modu = !p.gimzzy() || (bin.join("winmm.dll").is_file() && !yama::durum(&bin).kurulu);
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
                    let r = yama::kur_yer(&bin, &zip, &surum.tag_name, mods_modu);
                    let _ = std::fs::remove_file(&zip);
                    r
                });
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = z2.upgrade() else { return };
                    ui.set_yama_indiriliyor(false);
                    match sonuc {
                        Ok(not) => {
                            ui.set_yama_mesaj_hata(false);
                            let tamam = t!("Kuruldu ve SHA-256 ile doğrulandı. Oyunu aç; çalışıp çalışmadığı burada görünecek.", "Installed and verified with SHA-256. Start the game; whether it worked shows up here.");
                            ui.set_yama_mesaj(match not { Some(n) => format!("{n} {tamam}"), None => tamam }.into());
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
            match yama::kaldir(&p.bin()) {
                Ok(not) => {
                    ui.set_yama_mesaj_hata(false);
                    ui.set_yama_mesaj(not.unwrap_or_else(|| t!("Yama kaldırıldı. Oyun İngilizce açılır.", "Patch removed. The game starts in English.")).into());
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
            let ini = yama::aktif_tr_yama_dir(&p.bin()).join("tr_yama.ini");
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

#[cfg(test)]
mod paylasim_qr_test {
    #[test]
    fn qr_uret() {
        assert!(super::qr_olustur("RAMPA2:test").is_some());
    }
}
