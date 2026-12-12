//! Bakım, önbellek aktarımı, eski kurulum temizliği ve gizlilik maskelemeli teşhis raporu.
//! Vertex Launcher'daki `import_pipelines_folder`, `list_old_installs` ve `preview_diagnostics`
//! yeteneklerinin Rampa'ya uyarlanmış, oyun dosyasına dokunmayan güvenli karşılığı.

use crate::larp::Paket;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct EskiKurulum {
    pub yol: PathBuf,
    pub ad: String,
    pub boyut: u64,
    pub zip: bool,
}

/// larp/Gimzzy'nin `cache\shaders\00\<62hex>` ve `cache\pipelines\blobs*\00\<30hex>` (`VICBLOB1`)
/// uzantısız içerik-adresli hex-hash dosyalarını tanır.
fn hex_hash_dosya_mi(ad: &str) -> bool {
    ad.len() >= 16 && ad.bytes().all(|b| b.is_ascii_hexdigit())
}

fn onbellek_dosyasi_mi(ad_lc: &str) -> bool {
    ad_lc.ends_with(".bin")
        || ad_lc.ends_with(".dxil")
        || ad_lc.ends_with(".pso")
        || ad_lc.ends_with(".cache")
        || ad_lc.ends_with(".spv")
        || ad_lc.ends_with(".dat")
        || matches!(ad_lc, "drawn-pipelines.txt" | "quad-pipelines.txt")
        || hex_hash_dosya_mi(ad_lc)
}

fn onbellek_alt_klasor_mu(ad_lc: &str) -> bool {
    matches!(ad_lc, "pipelines" | "shaders" | "d3d12" | "cache" | "dxil" | "pso" | "blobs")
        || ad_lc.starts_with("blobs-")
}

/// Hedef `pipelines\` içinde mevcut bir `blobs*` klasörü varsa (ör. resmi larp `blobs-windows-v1-...`
/// veya Gimzzy `blobs`), uyumlu blob klasörünü o isme eşler.
fn hedef_blob_klasoru(dst_ust: &Path, src_ad: &std::ffi::OsStr) -> PathBuf {
    let lc = src_ad.to_string_lossy().to_ascii_lowercase();
    if lc == "blobs" || lc.starts_with("blobs-") {
        if let Ok(rd) = fs::read_dir(dst_ust) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    let ad = e.file_name().to_string_lossy().to_ascii_lowercase();
                    if ad == "blobs" || ad.starts_with("blobs-") {
                        return p;
                    }
                }
            }
        }
    }
    dst_ust.join(src_ad)
}

/// Önbellek / pipeline dosyalarının saklandığı alt klasörü bulur (kök, `cache`, `cache\pipelines`
/// ya da doğrudan dosya klasörü seçilmiş olabilir).
fn onbellek_kaynagi_bul(secilen: &Path) -> Option<PathBuf> {
    let dosya_var = |d: &Path| -> bool {
        let Ok(rd) = fs::read_dir(d) else { return false };
        rd.flatten().any(|e| {
            let p = e.path();
            if p.is_file() {
                let ad = p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_ascii_lowercase();
                onbellek_dosyasi_mi(&ad)
            } else if p.is_dir() {
                let ad = e.file_name().to_string_lossy().to_ascii_lowercase();
                onbellek_alt_klasor_mu(&ad) || (ad.len() == 2 && ad.bytes().all(|b| b.is_ascii_hexdigit()))
            } else {
                false
            }
        })
    };
    let cache_alt = secilen.join("cache");
    if cache_alt.is_dir() {
        return Some(cache_alt);
    }
    if secilen.join("pipelines").is_dir() || secilen.join("shaders").is_dir() || dosya_var(secilen) {
        return Some(secilen.to_path_buf());
    }
    None
}

pub fn ayni_yol(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
}

fn onbellek_kopyala_ic(
    src: &Path,
    dst: &Path,
    derinlik: u8,
    sayi: &mut u32,
    atlanan: &mut u32,
    bayt: &mut u64,
) -> Result<(), String> {
    if derinlik > 5 {
        return Ok(());
    }
    let rd = fs::read_dir(src).map_err(|e| t!("Klasör okunamadı: {e}", "Could not read folder: {e}"))?;
    for e in rd.flatten() {
        let p = e.path();
        let ad = e.file_name();
        let ad_str = ad.to_string_lossy().to_ascii_lowercase();
        if p.is_dir() {
            // dstorage ve images geçici varlık önbelleğidir, shader/pipeline aktarımı kapsamı dışındadır
            if derinlik == 0 && matches!(ad_str.as_str(), "dstorage" | "images" | "logs") {
                continue;
            }
            let iki_hex = ad_str.len() == 2 && ad_str.bytes().all(|b| b.is_ascii_hexdigit());
            if onbellek_alt_klasor_mu(&ad_str) || iki_hex || derinlik >= 1 {
                let yeni_dst = hedef_blob_klasoru(dst, &ad);
                fs::create_dir_all(&yeni_dst)
                    .map_err(|e| t!("Klasör açılamadı: {e}", "Could not create folder: {e}"))?;
                onbellek_kopyala_ic(&p, &yeni_dst, derinlik + 1, sayi, atlanan, bayt)?;
            }
        } else if p.is_file() {
            if !onbellek_dosyasi_mi(&ad_str) {
                continue;
            }
            fs::create_dir_all(dst)
                .map_err(|e| t!("Klasör açılamadı: {e}", "Could not create folder: {e}"))?;
            let hedef = dst.join(&ad);
            // İçerik-adresli hex-hash dosyası hedefte aynı boyutta zaten varsa tekrar yazma (80 bin dosyada çok hızlandırır)
            if hex_hash_dosya_mi(&ad_str) {
                if let (Ok(sm), Ok(dm)) = (fs::metadata(&p), fs::metadata(&hedef)) {
                    if dm.len() == sm.len() && dm.len() > 0 {
                        *atlanan += 1;
                        continue;
                    }
                }
            }
            let kopya = fs::copy(&p, &hedef)
                .map_err(|e| t!("Önbellek kopyalanamadı: {e}", "Could not copy cache: {e}"))?;
            *sayi += 1;
            *bayt += kopya;
        }
    }
    Ok(())
}

/// Başka bir larp / Gimzzy / CNF / Vertex klasöründeki derlenmiş shader/pipeline dosyalarını
/// (`created-pipelines.bin`, `drawn-pipelines.txt`, `cache\shaders\00..ff\*` ve `VICBLOB1`
/// `cache\pipelines\blobs*\00..ff\*`) aktif paketin önbellek klasörüne aktarır.
pub fn onbellek_aktar(secilen: &Path, hedef_cache: &Path) -> Result<(u32, u64), String> {
    let Some(kaynak) = onbellek_kaynagi_bul(secilen) else {
        return Err(t!(
            "Bu klasörde shader/pipeline önbelleği bulunamadı. Eski bir larp/Gimzzy/Vertex klasörünü veya içindeki cache klasörünü seç.",
            "No shader/pipeline cache found in that folder. Pick an older larp/Gimzzy/Vertex folder or its cache folder."
        ));
    };
    if ayni_yol(&kaynak, hedef_cache) {
        return Err(t!(
            "Seçtiğin klasör zaten şu an aktif olan önbellek klasörü.",
            "That folder is already your active cache folder."
        ));
    }
    let mut sayi = 0u32;
    let mut atlanan = 0u32;
    let mut bayt = 0u64;
    onbellek_kopyala_ic(&kaynak, hedef_cache, 0, &mut sayi, &mut atlanan, &mut bayt)?;
    if sayi == 0 {
        if atlanan > 0 {
            return Err(t!(
                "Bu klasördeki tüm shader/pipeline dosyaları ({}) hedefte zaten var.",
                "All shader/pipeline files ({}) from that folder are already present.",
                atlanan
            ));
        }
        return Err(t!(
            "Aktarılacak shader/pipeline dosyası bulunamadı.",
            "No shader/pipeline files were found to import."
        ));
    }
    Ok((sayi, bayt))
}

fn oyun_dosyasi_var(yol: &Path) -> bool {
    if crate::larp::oyun_ara(yol).is_some() {
        return true;
    }
    fn tara(d: &Path, derinlik: u8) -> bool {
        if derinlik > 3 {
            return false;
        }
        let Ok(rd) = fs::read_dir(d) else { return false };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_file() {
                let ad = e.file_name().to_string_lossy().to_ascii_lowercase();
                if ad == "game_scarlett_master.exe" || ad.ends_with(".rpf") {
                    return true;
                }
            } else if p.is_dir() && tara(&p, derinlik + 1) {
                return true;
            }
        }
        false
    }
    tara(yol, 0)
}

/// Aktif larp dışındaki eski larp/Gimzzy kurulumlarını ve indirilen larp zip'lerini listeler.
pub fn eski_kurulumlar(aktif: Option<&Path>) -> Vec<EskiKurulum> {
    let mut liste = Vec::new();
    let mut goruldu: Vec<PathBuf> = Vec::new();
    let mut ekle = |yol: PathBuf, ad: String, boyut: u64, zip: bool| {
        if goruldu.iter().any(|g| ayni_yol(g, &yol)) {
            return;
        }
        goruldu.push(yol.clone());
        liste.push(EskiKurulum { yol, ad, boyut, zip });
    };
    for a in crate::bul::adaylar() {
        if let Some(ak) = aktif {
            if ayni_yol(&a.yol, ak) {
                continue;
            }
        }
        // Güvenlik: içinde oyun exe'si veya .rpf olan klasör asla silinecek eski kurulum sayılmaz!
        if !a.zip && oyun_dosyasi_var(&a.yol) {
            continue;
        }
        let boyut = if a.zip {
            fs::metadata(&a.yol).map_or(0, |m| m.len())
        } else {
            crate::sistem::klasor_boyutu(&a.yol).0
        };
        let ad = if a.zip {
            a.yol
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "larp.zip".into())
        } else {
            format!("larp {}", a.surum)
        };
        ekle(a.yol, ad, boyut, a.zip);
    }
    // Açılmış olsalar bile İndirilenler/Masaüstünde kalan eski larp/Gimzzy zip arşivleri de güvenle temizlenebilir
    if let Some(ev) = std::env::var_os("USERPROFILE").map(PathBuf::from) {
        for alt in ["Downloads", "Desktop", "OneDrive\\Desktop", "OneDrive\\Masaüstü"] {
            let k = ev.join(alt);
            let Ok(rd) = fs::read_dir(&k) else { continue };
            for e in rd.flatten() {
                let p = e.path();
                if !p.is_file() || !p.extension().is_some_and(|x| x.eq_ignore_ascii_case("zip")) {
                    continue;
                }
                let boy = e.metadata().map_or(0, |m| m.len());
                if boy == 0 || boy >= 2 << 30 || !crate::bul::larp_zip_mi(&p) {
                    continue;
                }
                let ad = p
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "larp.zip".into());
                ekle(p, ad, boy, true);
            }
        }
    }
    liste.sort_by(|a, b| b.boyut.cmp(&a.boyut));
    liste
}

/// Seçilen eski larp klasörünü veya zip'ini güvenle siler (aktif pakete ve oyun dosyasına asla dokunmaz).
pub fn eski_kurulum_sil(yol: &Path, aktif: Option<&Path>) -> Result<u64, String> {
    if let Some(ak) = aktif {
        if ayni_yol(yol, ak) {
            return Err(t!(
                "Şu an aktif olan larp paketi silinemez.",
                "Cannot delete the currently active larp package."
            ));
        }
    }
    if yol.is_file() {
        let ok_zip = yol
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("zip"));
        if !ok_zip {
            return Err(t!("Yalnız larp zip dosyası silinebilir.", "Only larp zip files can be deleted."));
        }
        let boyut = fs::metadata(yol).map_or(0, |m| m.len());
        fs::remove_file(yol).map_err(|e| t!("Silinemedi: {e}", "Could not delete: {e}"))?;
        return Ok(boyut);
    }
    if !yol.is_dir() || !(yol.join("bin").join("larp.exe").is_file() || crate::vodka::klasoru(yol)) {
        return Err(t!(
            "Bu klasör geçerli bir eski larp paketi değil.",
            "That folder is not a valid old larp package."
        ));
    }
    if oyun_dosyasi_var(yol) {
        return Err(t!(
            "Bu klasörde oyun dosyası var, güvenlik için silinmiyor.",
            "This folder contains game files and will not be deleted for safety."
        ));
    }
    let boyut = crate::sistem::klasor_boyutu(yol).0;
    fs::remove_dir_all(yol).map_err(|e| t!("Silinemedi (kullanımda olabilir): {e}", "Could not delete (may be in use): {e}"))?;
    Ok(boyut)
}

/// larp'ın `zip-logs`'u yoksa (Gimzzy gibi eski tabanlar) ya da başarısızsa hata paketini Rampa yapar:
/// loglar (`.log`, `.err`; büyükse son 2 MB), options.ini, controls.ini, settings.ini; kullanıcı adı ve yollar
/// maskelenir. Zip paketin `logs` klasörüne yazılır, yolu döner.
pub fn hata_paketi(paket_dir: &Path, log_dir: &Path, ayar_dosyasi: &Path, oyun_dir: Option<&Path>) -> Result<PathBuf, String> {
    use std::io::Write;
    const SINIR: usize = 2 << 20;
    let mut dosyalar: Vec<(String, PathBuf)> = Vec::new();
    for e in fs::read_dir(log_dir).into_iter().flatten().flatten() {
        let p = e.path();
        let ad = e.file_name().to_string_lossy().to_string();
        let uygun = ad.ends_with(".log") || ad.ends_with(".log.err") || ad.ends_with(".err");
        if p.is_file() && uygun {
            dosyalar.push((format!("logs/{ad}"), p));
        }
    }
    for ad in ["options.ini", "controls.ini"] {
        dosyalar.push((ad.to_string(), paket_dir.join(ad)));
    }
    dosyalar.push(("data/7952987A/settings.ini".to_string(), ayar_dosyasi.to_path_buf()));
    // TrueKeys + VODKA teşhisi: tuş sorunlarında `truekeys.ini`, `truekeys.log`, son üç
    // `truekeys-run*.log` ve VODKA'nın `bindings.ini` dosyası olmadan kök neden görünmüyor.
    if let Some(o) = oyun_dir {
        for ad in ["truekeys.ini", "truekeys.log"] {
            dosyalar.push((format!("truekeys/{ad}"), o.join(ad)));
        }
        let p = o.join("bindings.ini");
        if p.is_file() {
            dosyalar.push(("truekeys/bindings.ini".to_string(), p));
        }
        let mut run: Vec<(std::time::SystemTime, PathBuf)> = fs::read_dir(o)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| {
                let n = e.file_name().to_string_lossy().to_ascii_lowercase();
                n.starts_with("truekeys-run") && n.ends_with(".log")
            })
            .filter_map(|e| e.metadata().ok().and_then(|m| m.modified().ok()).map(|t| (t, e.path())))
            .collect();
        run.sort_by(|a, b| b.0.cmp(&a.0));
        for (_, p) in run.into_iter().take(3) {
            let ad = p.file_name().unwrap_or_default().to_string_lossy().to_string();
            dosyalar.push((format!("truekeys/{ad}"), p));
        }
    }
    let p = paket_dir.join("bindings.ini");
    if p.is_file() {
        dosyalar.push(("vodka/bindings.ini".to_string(), p));
    }
    dosyalar.retain(|(_, p)| p.is_file());
    if dosyalar.is_empty() {
        return Err(t!("Pakete koyacak log bulunamadı: oyunu bir kez aç.", "No logs to pack: start the game once."));
    }
    let cikti_dir = paket_dir.join("logs");
    fs::create_dir_all(&cikti_dir).map_err(|e| e.to_string())?;
    let zaman = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let zip_yol = cikti_dir.join(format!("rampa-hata-paketi-{zaman}.zip"));
    let f = fs::File::create(&zip_yol).map_err(|e| e.to_string())?;
    let mut z = zip::ZipWriter::new(f);
    let sec = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (ad, p) in &dosyalar {
        let Ok(b) = fs::read(p) else { continue };
        let b = if b.len() > SINIR { &b[b.len() - SINIR..] } else { &b[..] };
        let metin = yol_maskele(&String::from_utf8_lossy(b), None);
        z.start_file(ad.as_str(), sec).map_err(|e| e.to_string())?;
        z.write_all(metin.as_bytes()).map_err(|e| e.to_string())?;
    }
    z.finish().map_err(|e| e.to_string())?;
    Ok(zip_yol)
}

/// Metindeki kullanıcı adını ve kişisel dosya yollarını `<KULLANICI>` / `<OYUN>` ile maskeler.
pub fn yol_maskele(metin: &str, oyun_dir: Option<&Path>) -> String {
    let mut s = metin.to_string();
    if let Some(o) = oyun_dir {
        let od = o.display().to_string();
        if !od.is_empty() {
            s = s.replace(&od, "<OYUN>");
            s = s.replace(&od.replace('\\', "/"), "<OYUN>");
        }
    }
    if let Some(up) = std::env::var_os("USERPROFILE") {
        let up = up.to_string_lossy().to_string();
        if !up.is_empty() {
            s = s.replace(&up, "<KULLANICI>");
            s = s.replace(&up.replace('\\', "/"), "<KULLANICI>");
        }
    }
    if let Some(un) = std::env::var_os("USERNAME") {
        let un = un.to_string_lossy().to_string();
        if un.len() >= 3 {
            s = s.replace(&format!("\\Users\\{un}"), "\\Users\\<KULLANICI>");
            s = s.replace(&format!("/Users/{un}"), "/Users/<KULLANICI>");
        }
    }
    s
}

/// Discord veya GitHub hata kaydı için gizliliği temizlenmiş özet teşhis raporu üretir.
pub fn gizli_teshis_raporu(
    rampa_surum: &str,
    paket: Option<&Paket>,
    kart: &str,
    vram_gb: f32,
    surucu: &str,
    ram_gb: f32,
    sanal_gb: Option<f32>,
    hags: Option<bool>,
    avx2: bool,
    aktif_modlar: &[String],
    son_oturum: &str,
    son_cikis: &str,
) -> String {
    let mut out = String::new();
    out.push_str(&format!("Rampa: v{rampa_surum}\n"));
    if let Some(p) = paket {
        out.push_str(&format!(
            "Paket: {} ({})\n",
            p.surum(),
            if p.gimzzy() { "Gimzzy" } else { "resmi larp" }
        ));
    }
    out.push_str(&format!(
        "GPU: {} ({:.0} GB VRAM){}\n",
        if kart.is_empty() { "?" } else { kart },
        vram_gb,
        if surucu.is_empty() { String::new() } else { format!(" · Sürücü {surucu}") }
    ));
    let sanal = sanal_gb.map_or_else(|| "?".into(), |g| format!("{g:.1} GB"));
    let hags_s = match hags {
        Some(true) => "Açık",
        Some(false) => "Kapalı",
        None => "Bilinmiyor",
    };
    out.push_str(&format!(
        "RAM: {:.0} GB · Sanal bellek: {sanal} · HAGS: {hags_s} · AVX2: {}\n",
        ram_gb,
        if avx2 { "Var" } else { "Yok" }
    ));
    if !aktif_modlar.is_empty() {
        out.push_str(&format!("Modlar: {}\n", aktif_modlar.join(", ")));
    }
    if !son_oturum.is_empty() {
        out.push_str(&format!("Özet: {son_oturum}\n"));
    }
    if !son_cikis.is_empty() {
        out.push_str(&format!("Son kapanış: {son_cikis}\n"));
    }
    if let Some(p) = paket {
        let play_log = p.log_dir().join("play.log");
        if let Ok(m) = fs::read_to_string(&play_log) {
            let son: Vec<&str> = m.lines().rev().take(20).collect();
            if !son.is_empty() {
                out.push_str("\n--- play.log (son satırlar) ---\n");
                for l in son.into_iter().rev() {
                    out.push_str(l);
                    out.push('\n');
                }
            }
        }
    }
    let oyun_dir = paket.and_then(|p| p.oyun_dir());
    yol_maskele(&out, oyun_dir.as_deref())
}

fn utf16_pano_hazirla(metin: &str) -> Vec<u16> {
    // Windows panosu CRLF ister; UTF-16LE + NUL Türkçe karakterleri (şğüöçİı) bozmadan taşır.
    let norm = metin.replace("\r\n", "\n").replace('\n', "\r\n");
    norm.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Metni Windows panosuna UTF-16 Unicode (`CF_UNICODETEXT`) olarak kopyalar (Türkçe karakter bozulmaz).
#[cfg(windows)]
pub fn panoya_kopyala(metin: &str) -> Result<(), String> {
    const CF_UNICODETEXT: u32 = 13;
    const GMEM_MOVEABLE: u32 = 0x0002;
    #[link(name = "user32")]
    extern "system" {
        fn OpenClipboard(hwnd: isize) -> i32;
        fn EmptyClipboard() -> i32;
        fn SetClipboardData(fmt: u32, hmem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
        fn CloseClipboard() -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalAlloc(flags: u32, bytes: usize) -> *mut core::ffi::c_void;
        fn GlobalLock(hmem: *mut core::ffi::c_void) -> *mut u16;
        fn GlobalUnlock(hmem: *mut core::ffi::c_void) -> i32;
        fn GlobalFree(hmem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    }
    let w = utf16_pano_hazirla(metin);
    let bayt = w.len() * std::mem::size_of::<u16>();
    // SAFETY: Standart Win32 CF_UNICODETEXT pano akışı; SetClipboardData başarılı olunca bellek Windows'a devredilir.
    unsafe {
        if OpenClipboard(0) == 0 {
            return Err(t!("Pano şu an meşgul, tekrar dene.", "Clipboard is busy right now, try again."));
        }
        let hmem = GlobalAlloc(GMEM_MOVEABLE, bayt);
        if hmem.is_null() {
            CloseClipboard();
            return Err(t!("Pano belleği ayrılamadı.", "Could not allocate clipboard memory."));
        }
        let ptr = GlobalLock(hmem);
        if ptr.is_null() {
            GlobalFree(hmem);
            CloseClipboard();
            return Err(t!("Pano belleği kilitlenemedi.", "Could not lock clipboard memory."));
        }
        std::ptr::copy_nonoverlapping(w.as_ptr(), ptr, w.len());
        GlobalUnlock(hmem);
        EmptyClipboard();
        let res = SetClipboardData(CF_UNICODETEXT, hmem);
        CloseClipboard();
        if res.is_null() {
            GlobalFree(hmem);
            return Err(t!("Panoya kopyalanamadı.", "Could not copy to clipboard."));
        }
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn panoya_kopyala(_metin: &str) -> Result<(), String> {
    Err("Clipboard copy is only supported on Windows.".into())
}

/// Windows panosundan UTF-16 Unicode (`CF_UNICODETEXT`) metin okur (en çok 64 KB).
#[cfg(windows)]
pub fn panodan_oku() -> Result<String, String> {
    const CF_UNICODETEXT: u32 = 13;
    #[link(name = "user32")]
    extern "system" {
        fn OpenClipboard(hwnd: isize) -> i32;
        fn GetClipboardData(fmt: u32) -> *mut core::ffi::c_void;
        fn CloseClipboard() -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalLock(hmem: *mut core::ffi::c_void) -> *mut u16;
        fn GlobalUnlock(hmem: *mut core::ffi::c_void) -> i32;
        fn GlobalSize(hmem: *mut core::ffi::c_void) -> usize;
    }
    // SAFETY: Standart Win32 CF_UNICODETEXT pano okuma; bellek boyutu GlobalSize ile sınırlanır.
    unsafe {
        if OpenClipboard(0) == 0 {
            return Err(t!("Pano şu an meşgul, tekrar dene.", "Clipboard is busy right now, try again."));
        }
        let hmem = GetClipboardData(CF_UNICODETEXT);
        if hmem.is_null() {
            CloseClipboard();
            return Err(t!("Panoda metin yok.", "Clipboard has no text."));
        }
        let max_u16 = (GlobalSize(hmem) / 2).min(32_768);
        let ptr = GlobalLock(hmem);
        if ptr.is_null() {
            CloseClipboard();
            return Err(t!("Pano okunamadı.", "Could not read clipboard."));
        }
        let slice = std::slice::from_raw_parts(ptr, max_u16);
        let len = slice.iter().position(|&c| c == 0).unwrap_or(slice.len());
        let metin = String::from_utf16_lossy(&slice[..len]);
        GlobalUnlock(hmem);
        CloseClipboard();
        Ok(metin)
    }
}

#[cfg(not(windows))]
pub fn panodan_oku() -> Result<String, String> {
    Err("Clipboard read is only supported on Windows.".into())
}

/// Shader hazırlığı bittiğinde hafif sistem sesi + Windows masaüstü balonu gösterir (engellemez).
#[cfg(windows)]
pub fn bildirim_gonder(baslik: &str, metin: &str) {
    let baslik = baslik.to_string();
    let metin = metin.to_string();
    let _ = std::thread::Builder::new()
        .name("rampa-bildirim".into())
        .spawn(move || {
            use std::time::Duration;
            #[link(name = "user32")]
            extern "system" {
                fn MessageBeep(t: u32) -> i32;
                fn CreateWindowExW(
                    ex: u32, cls: *const u16, title: *const u16, style: u32,
                    x: i32, y: i32, w: i32, h: i32, parent: isize, menu: isize,
                    inst: isize, param: *const core::ffi::c_void,
                ) -> isize;
                fn DestroyWindow(hwnd: isize) -> i32;
                fn LoadIconW(inst: isize, name: usize) -> isize;
            }
            #[repr(C)]
            struct NotifyIconDataW {
                cb_size: u32,
                hwnd: isize,
                uid: u32,
                uflags: u32,
                ucallback: u32,
                hicon: isize,
                sz_tip: [u16; 128],
                dw_state: u32,
                dw_state_mask: u32,
                sz_info: [u16; 256],
                u_timeout_or_version: u32,
                sz_info_title: [u16; 64],
                dw_info_flags: u32,
            }
            #[link(name = "shell32")]
            extern "system" {
                fn Shell_NotifyIconW(msg: u32, data: *mut NotifyIconDataW) -> i32;
            }
            fn yaz_u16(hedef: &mut [u16], s: &str) {
                let sinir = hedef.len().saturating_sub(1);
                for (dst, src) in hedef.iter_mut().take(sinir).zip(s.encode_utf16()) {
                    *dst = src;
                }
            }
            unsafe {
                MessageBeep(0x0000_0040); // MB_ICONASTERISK
                let cls: Vec<u16> = "STATIC\0".encode_utf16().collect();
                let hwnd = CreateWindowExW(0, cls.as_ptr(), cls.as_ptr(), 0, 0, 0, 0, 0, -3 /* HWND_MESSAGE */, 0, 0, std::ptr::null());
                if hwnd == 0 {
                    return;
                }
                let mut nid: NotifyIconDataW = std::mem::zeroed();
                nid.cb_size = std::mem::size_of::<NotifyIconDataW>() as u32;
                nid.hwnd = hwnd;
                nid.uid = 0x5241_4D50;
                nid.uflags = 0x0002 /* NIF_ICON */ | 0x0004 /* NIF_TIP */ | 0x0010 /* NIF_INFO */;
                nid.hicon = LoadIconW(0, 32516 /* IDI_INFORMATION */);
                yaz_u16(&mut nid.sz_tip, "Rampa");
                yaz_u16(&mut nid.sz_info_title, &baslik);
                yaz_u16(&mut nid.sz_info, &metin);
                nid.dw_info_flags = 0x0000_0001; // NIIF_INFO
                if Shell_NotifyIconW(0 /* NIM_ADD */, &mut nid) != 0 {
                    std::thread::sleep(Duration::from_secs(7));
                    let _ = Shell_NotifyIconW(2 /* NIM_DELETE */, &mut nid);
                }
                DestroyWindow(hwnd);
            }
        });
}

#[cfg(not(windows))]
pub fn bildirim_gonder(_baslik: &str, _metin: &str) {}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn hata_paketi_larpsiz_yapilir() {
        let d = std::env::temp_dir().join(format!("rampa-hata-paketi-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("logs")).unwrap();
        fs::create_dir_all(d.join("data").join("7952987A")).unwrap();
        let up = std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\Users\\Deneme".into());
        fs::write(d.join("logs").join("play.log"), format!("acildi {up}\\oyun\n")).unwrap();
        fs::write(d.join("controls.ini"), "sensitivity = 3.00\n").unwrap();
        let ayar = d.join("data").join("7952987A").join("settings.ini");
        fs::write(&ayar, "[picture]\nupscaler = dlss\n").unwrap();
        let z = hata_paketi(&d, &d.join("logs"), &ayar, None).unwrap();
        let mut a = zip::ZipArchive::new(fs::File::open(&z).unwrap()).unwrap();
        let adlar: Vec<String> = (0..a.len()).map(|i| a.by_index(i).unwrap().name().to_string()).collect();
        assert!(adlar.contains(&"logs/play.log".to_string()) && adlar.contains(&"controls.ini".to_string()));
        assert!(adlar.contains(&"data/7952987A/settings.ini".to_string()));
        let mut log = String::new();
        std::io::Read::read_to_string(&mut a.by_name("logs/play.log").unwrap(), &mut log).unwrap();
        assert!(!log.contains(&up), "kullanıcı yolu maskelenir");
    }

    #[test]
    fn hata_paketi_truekeys_ve_vodka_bindings_dosyalarini_toplar() {
        let d = std::env::temp_dir().join(format!("rampa-hata-paketi-tk-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("logs")).unwrap();
        fs::create_dir_all(d.join("data").join("7952987A")).unwrap();
        let oyun = d.join("oyun");
        fs::create_dir_all(&oyun).unwrap();
        fs::write(d.join("logs").join("play.log"), "acildi\n").unwrap();
        let ayar = d.join("data").join("7952987A").join("settings.ini");
        fs::write(&ayar, "[picture]\nupscaler = dlss\n").unwrap();
        fs::write(oyun.join("truekeys.ini"), "[options]\nvodka = on\n").unwrap();
        fs::write(oyun.join("truekeys.log"), "truekeys-runtime 0.4.3 started\n").unwrap();
        fs::write(oyun.join("truekeys-run7.log"), "VODKA: its own keyboard mode is off\n").unwrap();
        fs::write(oyun.join("bindings.ini"), "Enabled = 0  # truekeys; before: Enabled = 1\n").unwrap();
        let z = hata_paketi(&d, &d.join("logs"), &ayar, Some(&oyun)).unwrap();
        let mut a = zip::ZipArchive::new(fs::File::open(&z).unwrap()).unwrap();
        let adlar: Vec<String> = (0..a.len()).map(|i| a.by_index(i).unwrap().name().to_string()).collect();
        for beklenen in [
            "truekeys/truekeys.ini",
            "truekeys/truekeys.log",
            "truekeys/truekeys-run7.log",
            "truekeys/bindings.ini",
        ] {
            assert!(adlar.iter().any(|x| x == beklenen), "{beklenen} yok: {adlar:?}");
        }
    }

    #[test]
    fn onbellek_aktarimi_ve_ayni_klasor_korumasi() {
        let kok = std::env::temp_dir().join(format!("rampa-bakim-cache-{}", std::process::id()));
        let _ = fs::remove_dir_all(&kok);
        let eski = kok.join("eski_gimzzy");
        let yeni = kok.join("yeni_cache");
        // Kaynak: .bin + drawn-pipelines.txt + uzantısız DXIL shader + uzantısız VICBLOB1 blob + atlanacak dstorage/ignore.txt
        fs::create_dir_all(eski.join("cache").join("pipelines").join("blobs").join("00")).unwrap();
        fs::create_dir_all(eski.join("cache").join("shaders").join("0a")).unwrap();
        fs::create_dir_all(eski.join("cache").join("dstorage")).unwrap();
        fs::write(eski.join("cache").join("pipelines").join("created-pipelines.bin"), b"pipe123").unwrap();
        fs::write(eski.join("cache").join("pipelines").join("drawn-pipelines.txt"), b"hash1\n").unwrap();
        fs::write(
            eski.join("cache").join("pipelines").join("blobs").join("00").join("026306ed3435fc0b3d2fcc6a52b8a8"),
            b"VICBLOB1payload",
        )
        .unwrap();
        fs::write(
            eski.join("cache").join("shaders").join("0a").join("02237ad7dacbc7e4b0a2c433122fc430d2dcbeb2821aa1a9b057b219593c29"),
            b"DXILdata",
        )
        .unwrap();
        fs::write(eski.join("cache").join("dstorage").join("temp.bin"), b"skipme").unwrap();
        fs::write(eski.join("cache").join("ignore.txt"), b"nope").unwrap();

        // Hedefte resmi larp'ın blobs-windows-v1-* klasörü varsa Gimzzy'nin blobs'u onun içine eşlenir
        let hedef_blob = yeni.join("pipelines").join("blobs-windows-v1-abc123-plain");
        fs::create_dir_all(&hedef_blob).unwrap();

        let (n, b) = onbellek_aktar(&eski, &yeni).unwrap();
        assert_eq!(n, 4);
        assert_eq!(b, 7 + 6 + 15 + 8);
        assert!(yeni.join("pipelines").join("created-pipelines.bin").is_file());
        assert!(yeni.join("pipelines").join("drawn-pipelines.txt").is_file());
        assert!(hedef_blob.join("00").join("026306ed3435fc0b3d2fcc6a52b8a8").is_file());
        assert!(yeni.join("shaders").join("0a").join("02237ad7dacbc7e4b0a2c433122fc430d2dcbeb2821aa1a9b057b219593c29").is_file());
        assert!(!yeni.join("dstorage").exists(), "dstorage geçici önbelleği taşınmaz");
        assert!(!yeni.join("ignore.txt").exists());
        assert!(onbellek_aktar(&yeni, &yeni).is_err(), "aynı klasör reddedilmeli");

        // İkinci aktarımda aynı hex-hash dosyaları atlanır (yalnız .bin + .txt yeniden yazılır)
        let (n2, _) = onbellek_aktar(&eski, &yeni).unwrap();
        assert_eq!(n2, 2);

        let _ = fs::remove_dir_all(&kok);
    }

    #[test]
    fn gizlilik_maskeleme_kullanici_ve_oyun_yolunu_gizler() {
        let oyun = Path::new(r"C:\Games\GTA6_Dump");
        let ham = "title C:\\Games\\GTA6_Dump\\game.exe\nlog C:\\Users\\TestUser\\AppData\\play.log";
        let m = yol_maskele(ham, Some(oyun));
        assert!(m.contains("<OYUN>\\game.exe"));
        assert!(!m.contains("GTA6_Dump"));
    }

    #[test]
    fn eski_kurulum_sil_oyun_ve_aktifi_korur() {
        let kok = std::env::temp_dir().join(format!("rampa-bakim-sil-{}", std::process::id()));
        let _ = fs::remove_dir_all(&kok);
        let aktif = kok.join("aktif");
        let eski = kok.join("eski");
        let oyunlu = kok.join("oyunlu");
        fs::create_dir_all(aktif.join("bin")).unwrap();
        fs::write(aktif.join("bin").join("larp.exe"), b"MZ").unwrap();
        fs::create_dir_all(eski.join("bin")).unwrap();
        fs::write(eski.join("bin").join("larp.exe"), b"MZ1234").unwrap();
        fs::create_dir_all(oyunlu.join("bin")).unwrap();
        fs::write(oyunlu.join("bin").join("larp.exe"), b"MZ").unwrap();
        fs::write(oyunlu.join("game_scarlett_master.exe"), b"MZ").unwrap();

        assert!(eski_kurulum_sil(&aktif, Some(&aktif)).is_err());
        assert!(eski_kurulum_sil(&oyunlu, Some(&aktif)).is_err());
        let b = eski_kurulum_sil(&eski, Some(&aktif)).unwrap();
        assert_eq!(b, 6);
        assert!(!eski.exists());
        let _ = fs::remove_dir_all(&kok);
    }

    #[test]
    fn utf16_pano_turkce_karakterleri_korur() {
        let ornek = "Rampa Özet: şğüöçİı\nSatır 2";
        let w = utf16_pano_hazirla(ornek);
        assert_eq!(*w.last().unwrap(), 0);
        let geri = String::from_utf16(&w[..w.len() - 1]).unwrap();
        assert_eq!(geri, "Rampa Özet: şğüöçİı\r\nSatır 2");
    }
}
