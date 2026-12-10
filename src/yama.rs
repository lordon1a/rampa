//! Türkçe yama (topluluk projesi github.com/emretascii/gta6-tr-yama, MIT): kurma, kaldırma, ayar, durum.
//! Rampa yamayı barındırmaz; kullanıcı isteyince projenin resmi sürümünü indirir ve doğrular.
//!
//! larp'ta yer: larp.exe winmm.dll'yi gecikmeli içe aktarır, Windows onu önce exe'nin klasöründe arar.
//! Bu yüzden `winmm.dll` + `tr_yama\` larp'ın `bin\` klasörüne gider (yamanın kendi belgesi VIctory için
//! oyun klasörünü söyler; larp'ta exe bin\larp.exe). Yama `tr_yama\`'yı kendi DLL'inin yanında arar.
//! Çalışıp çalışmadığını yamanın kendi `tr_yama.log`'u söyler; Rampa onu okur, tahmin etmez.

use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

pub const REPO: &str = "emretascii/gta6-tr-yama";
pub const VARLIK: &str = "GTA6-TR-Yama.zip";
pub const MOD_DLL: &str = "gta6-tr-yama.dll";
const ISARET: &str = ".rampa-kurulum";

fn mods_yolu(bin: &Path) -> (PathBuf, PathBuf) {
    let m = bin.join("mods");
    (m.join(MOD_DLL), m.join("tr_yama"))
}

/// Eski kurulumlarda bir kez: yamanın varsayılanı olan harf güvenliğini (ğ ş ı İ → g s i I) kapatır. `isaret` dosyası
/// yazılınca bir daha bakılmaz; oyuncu sonradan açarsa dokunulmaz. Döner: değiştirildi mi.
pub fn turkce_harf_gecisi(bin: &Path, isaret: &Path) -> bool {
    if isaret.exists() {
        return false;
    }
    let d = durum(bin);
    if !d.kurulu {
        return false;
    }
    let _ = fs::write(isaret, b"1");
    d.guvenli_harf && ini_yaz(&aktif_tr_yama_dir(bin).join("tr_yama.ini"), "safe_font", "0").is_ok()
}

/// Türkçe yamanın etkin `tr_yama` klasörü: `bin\mods\gta6-tr-yama.dll` kuruluysa `bin\mods\tr_yama`, değilse `bin\tr_yama`.
pub fn aktif_tr_yama_dir(bin: &Path) -> PathBuf {
    let (mdll, mdir) = mods_yolu(bin);
    if mdll.is_file() && mdir.is_dir() { mdir } else { bin.join("tr_yama") }
}

/// Türkçe yama `bin\mods\gta6-tr-yama.dll` üzerinden mi kurulu?
pub fn mods_kurulu(bin: &Path) -> bool {
    let (mdll, mdir) = mods_yolu(bin);
    mdll.is_file() && mdir.is_dir()
}

#[derive(Clone, Debug, PartialEq)]
pub enum Calisma {
    /// tr_yama.log yok: oyun yamayla hiç açılmadı ya da winmm.dll yüklenmedi
    Bilinmiyor,
    /// "hook installed" + "first Turkish translation served"
    Calisti,
    /// "hook installed" ama henüz çeviri istenmedi
    Kuruldu,
    /// "skipped large module ... (bytes differ)": oyun sürümü yamanın beklediği değil
    SurumUyusmadi,
    Hata(String),
}

#[derive(Clone, Debug)]
pub struct Durum {
    pub kurulu: bool,
    pub surum: Option<String>,
    pub acik: bool,
    pub guvenli_harf: bool,
    pub calisma: Calisma,
    /// winmm.dll var ama bizim kurduğumuz değil (başka bir mod; ya da Rampa kurduktan sonra başkası, ör. elle
    /// kurulan OptiScaler, üstüne yazmış): üstüne yazılmaz, silinmez
    pub yabanci_winmm: bool,
    /// Rampa'nın tr_yama\ klasörü duruyor ama yama devrede değil (winmm.dll yok ya da başka modun): kaldırılabilir
    pub kalinti: bool,
}

/// Dosya Türkçe yamanın kendi DLL'i mi: yamanın log satırları DLL'e gömülü "gta6-tr-yama" metnini taşır
/// (emretascii/gta6-tr-yama `src/hook.rs`, `src/lib.rs`). Elle kurulmuş ya da elle güncellenmiş yama böyle tanınır;
/// eskiden OptiScaler.ini duruyorsa yamanın kendi winmm.dll'i "OptiScaler'ın" sanılıyor ve adının dxgi.dll
/// yapılması öneriliyordu (yama böylece hiç yüklenmez).
pub fn tr_yama_dll_mi(yol: &Path) -> bool {
    fs::read(yol).is_ok_and(|b| b.windows(12).any(|w| w == b"gta6-tr-yama"))
}

/// bin\winmm.dll OptiScaler'ın kendisi mi (dosyanın içeriğinden; OptiScaler.ini'nin durması yetmez).
fn winmm_optiscaler(bin: &Path) -> bool {
    crate::modlar::optiscaler_dll_mi(&bin.join("winmm.dll"))
}

/// Yabancı winmm.dll varken ne yapılacağı (kurma reddi ve Türkçe sayfası).
pub fn yabanci_mesaj(bin: &Path) -> String {
    let dxgi = bin.join("dxgi.dll");
    if !winmm_optiscaler(bin) {
        return t!(
            "bin klasöründe başka bir modun winmm.dll'i var. Rampa onun üstüne kurmaz; o modu kaldırınca yamayı kurabilirsin.",
            "There's another mod's winmm.dll in the bin folder. Rampa won't install over it; remove that mod, then install the patch."
        );
    }
    if !dxgi.exists() {
        t!(
            "bin\\winmm.dll şu an OptiScaler'ın; Türkçe yama da bu adı kullanır. Yamayı kur'a bastığında Rampa OptiScaler'ı bin\\dxgi.dll adına taşır (Modlar'dan kurulan OptiScaler de bu adla çalışır), sonra yamayı kurar.",
            "bin\\winmm.dll belongs to OptiScaler now; the Turkish patch uses the same name. When you press install, Rampa moves OptiScaler to bin\\dxgi.dll (OptiScaler from the Mods page runs under that name too), then installs the patch."
        )
    } else if crate::modlar::optiscaler_dll_mi(&dxgi) {
        t!(
            "OptiScaler iki kez kurulu: bin\\winmm.dll ve bin\\dxgi.dll. bin\\winmm.dll'i sil (dxgi.dll yeter), sonra yamayı kur.",
            "OptiScaler is installed twice: bin\\winmm.dll and bin\\dxgi.dll. Delete bin\\winmm.dll (dxgi.dll is enough), then install the patch."
        )
    } else {
        t!(
            "bin\\winmm.dll OptiScaler'ın, bin\\dxgi.dll de başka bir modun (Menyoo / ReShade / HelixSR). Türkçe yama winmm.dll adını kullanır ve OptiScaler'ı taşıyacak boş ad yok: dxgi.dll'deki modu ya da OptiScaler'ı kaldır, sonra yamayı kur.",
            "bin\\winmm.dll is OptiScaler and bin\\dxgi.dll is another mod (Menyoo / ReShade / HelixSR). The Turkish patch needs the winmm.dll name and there's no free name to move OptiScaler to: remove the dxgi.dll mod or OptiScaler, then install the patch."
        )
    }
}

/// İşaretteki özet (Rampa'nın kurduğu winmm.dll'in SHA-256'sı); eski işarette yok.
fn isaret_ozeti(isaret: &str) -> Option<&str> {
    // Rampa hep 64 haneli SHA-256 yazar; başka bir şeyse karşılaştırma yapılmaz (yama yabancı sayılmaz)
    isaret.lines().nth(1).map(str::trim).filter(|o| o.len() == 64 && o.bytes().all(|b| b.is_ascii_hexdigit()))
}

fn ini_deger(ini: &str, anahtar: &str) -> Option<String> {
    ini.lines().find_map(|l| {
        let t = l.trim();
        if t.starts_with('#') || t.starts_with(';') {
            return None;
        }
        let (k, v) = t.split_once('=')?;
        (k.trim() == anahtar).then(|| v.trim().to_string())
    })
}

/// `anahtar = değer` satırını değiştirir (yorumlar korunur); yoksa [tr_yama] sonuna ekler.
pub fn ini_yaz(ini_yol: &Path, anahtar: &str, deger: &str) -> std::io::Result<()> {
    let m = fs::read_to_string(ini_yol).unwrap_or_else(|_| "[tr_yama]\r\n".into());
    let mut bulundu = false;
    let mut out = String::with_capacity(m.len() + 32);
    for l in m.split_inclusive('\n') {
        let govde = l.trim_end_matches(['\r', '\n']);
        let son = &l[govde.len()..];
        let t = govde.trim();
        let eslesti = !t.starts_with('#') && !t.starts_with(';') && t.split_once('=').is_some_and(|(k, _)| k.trim() == anahtar);
        if eslesti {
            out.push_str(&format!("{anahtar} = {deger}"));
            bulundu = true;
        } else {
            out.push_str(govde);
        }
        out.push_str(son);
    }
    if !bulundu {
        if !out.ends_with('\n') {
            out.push_str("\r\n");
        }
        out.push_str(&format!("{anahtar} = {deger}\r\n"));
    }
    fs::write(ini_yol, out)
}

fn log_oku(log: &Path) -> Calisma {
    let Ok(m) = fs::read_to_string(log) else { return Calisma::Bilinmiyor };
    // log birden çok oyun açılışını içerir: son "active" satırından sonrasına bak
    let son_oturum = m.rfind("[gta6-tr-yama] active").map_or(&m[..], |i| &m[i..]);
    if son_oturum.contains("first Turkish translation served") {
        Calisma::Calisti
    } else if son_oturum.contains("hook installed") {
        Calisma::Kuruldu
    } else if let Some(i) = son_oturum.find("ERROR:") {
        Calisma::Hata(son_oturum[i + 6..].lines().next().unwrap_or("").trim().to_string())
    } else if son_oturum.contains("bytes differ") {
        Calisma::SurumUyusmadi
    } else {
        Calisma::Bilinmiyor
    }
}

pub fn durum(bin: &Path) -> Durum {
    let (mdll, mdir) = mods_yolu(bin);
    if mdll.is_file() && mdir.is_dir() {
        let isaret = fs::read_to_string(mdir.join(ISARET)).ok();
        let ini = fs::read_to_string(mdir.join("tr_yama.ini")).unwrap_or_default();
        return Durum {
            kurulu: true,
            surum: isaret.as_deref().and_then(|m| m.lines().next()).map(str::to_string),
            acik: ini_deger(&ini, "enabled").as_deref() != Some("0"),
            guvenli_harf: ini_deger(&ini, "safe_font").as_deref() != Some("0"),
            calisma: log_oku(&mdir.join("tr_yama.log")),
            yabanci_winmm: false,
            kalinti: false,
        };
    }
    let dll = bin.join("winmm.dll");
    let dir = bin.join("tr_yama");
    let isaret = fs::read_to_string(dir.join(ISARET)).ok();
    // Rampa kurmuş ama winmm.dll sonradan değişmiş (başka mod üstüne yazmış): artık yamanın dosyası değil
    let degismis = dll.is_file()
        && isaret.as_deref().and_then(isaret_ozeti).is_some_and(|o| crate::indir::sha256_dosya(&dll).unwrap_or_default() != o);
    // İşaret yok ya da özet tutmuyorsa: dosya yine de yamanın kendisiyse (elle kurulmuş/güncellenmiş) yabancı değildir
    let yabanci_winmm = dll.is_file() && (isaret.is_none() || degismis) && !tr_yama_dll_mi(&dll);
    let kurulu = dll.is_file() && dir.is_dir() && !yabanci_winmm;
    let ini = fs::read_to_string(dir.join("tr_yama.ini")).unwrap_or_default();
    Durum {
        kurulu,
        surum: isaret.as_deref().and_then(|m| m.lines().next()).map(str::to_string),
        acik: ini_deger(&ini, "enabled").as_deref() != Some("0"),
        guvenli_harf: ini_deger(&ini, "safe_font").as_deref() != Some("0"),
        calisma: if kurulu { log_oku(&dir.join("tr_yama.log")) } else { Calisma::Bilinmiyor },
        yabanci_winmm,
        kalinti: isaret.is_some() && !kurulu,
    }
}

/// Eski `bin\winmm.dll` + `bin\tr_yama\` kurulumunu (resmi larp'ta) otomatik olarak
/// `bin\mods\gta6-tr-yama.dll` + `bin\mods\tr_yama\` altına taşır.
/// Böylece XeMFG, RTX 40/50 yerleşik açıcı ve OptiScaler ile hiç çakışmaz (kullanıcı ayarları korunur).
pub fn mods_a_tasi(bin: &Path) -> bool {
    let (mdll, mdir) = mods_yolu(bin);
    if mdll.is_file() && mdir.is_dir() {
        return false;
    }
    let dll = bin.join("winmm.dll");
    let dir = bin.join("tr_yama");
    if !dll.is_file() || !dir.is_dir() || !tr_yama_dll_mi(&dll) {
        return false;
    }
    let mods = bin.join("mods");
    if fs::create_dir_all(&mods).is_err() {
        return false;
    }
    if fs::rename(&dir, &mdir).is_err() {
        return false;
    }
    if fs::rename(&dll, &mdll).is_err() {
        let _ = fs::rename(&mdir, &dir);
        return false;
    }
    true
}

/// Zip yolunu güvenli göreli yola çevirir: `..`, kök ya da sürücü içeren girdi reddedilir (zip-slip).
fn guvenli(ad: &str) -> Option<PathBuf> {
    let p = Path::new(ad);
    p.components().all(|c| matches!(c, Component::Normal(_))).then(|| p.to_path_buf())
}

/// Zip'ten yalnız `winmm.dll` ve `tr_yama/` altını `bin`'e açar (eski/Gimzzy modu).
pub fn kur(bin: &Path, zip_yol: &Path, surum: &str) -> Result<Option<String>, String> {
    kur_yer(bin, zip_yol, surum, false)
}

/// `mods_klasorune == true` (resmi larp / larp-amd / SAS-CNF): yamayı `bin\mods\gta6-tr-yama.dll` + `bin\mods\tr_yama\`
/// olarak kurar (`larp` `load_mods` ile yükler; `winmm.dll` hiç kullanılmaz, XeMFG / RTX 40-50 / OptiScaler ile sıfır çakışma).
/// `mods_klasorune == false` (Gimzzy): `bin\winmm.dll` + `bin\tr_yama\` olarak kurar.
pub fn kur_yer(bin: &Path, zip_yol: &Path, surum: &str, mods_klasorune: bool) -> Result<Option<String>, String> {
    let (dll_hedef, dir) = if mods_klasorune { mods_yolu(bin) } else { (bin.join("winmm.dll"), bin.join("tr_yama")) };
    let eski = durum(bin);
    let optiscaler_tasi = !mods_klasorune && eski.yabanci_winmm && winmm_optiscaler(bin) && !bin.join("dxgi.dll").exists();
    if !mods_klasorune && eski.yabanci_winmm && !optiscaler_tasi {
        return Err(yabanci_mesaj(bin));
    }
    let f = fs::File::open(zip_yol).map_err(|e| t!("Zip açılamadı: {e}", "Could not open the zip: {e}"))?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| format!("Zip bozuk: {e}"))?;
    // zip'te dosyalar bir üst klasörün içinde olabilir: tr_yama bileşeninden sonrasını al
    let mut dll_var = false;
    let mut yazilacak: Vec<(usize, PathBuf)> = Vec::new();
    for i in 0..z.len() {
        let g = z.by_index(i).map_err(|e| t!("Zip okunamadı: {e}", "Could not read the zip: {e}"))?;
        if g.is_dir() {
            continue;
        }
        let Some(yol) = guvenli(g.name()) else { continue };
        let parca: Vec<String> = yol.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
        if parca.last().is_some_and(|s| s.eq_ignore_ascii_case("winmm.dll")) && !parca.iter().any(|s| s.eq_ignore_ascii_case("tr_yama")) {
            yazilacak.push((i, dll_hedef.clone()));
            dll_var = true;
        } else if let Some(k) = parca.iter().position(|s| s.eq_ignore_ascii_case("tr_yama")) {
            let ic: PathBuf = parca[k + 1..].iter().collect();
            if !ic.as_os_str().is_empty() {
                yazilacak.push((i, dir.join(ic)));
            }
        }
    }
    if !dll_var {
        return Err(t!("Zip'te winmm.dll yok; bu yamanın beklenen paketi değil.", "No winmm.dll in the zip; not the expected patch package.").into());
    }
    // Paket doğru: şimdi OptiScaler'a yer aç (zip bozuksa OptiScaler'a hiç dokunulmamış olur)
    let not = if optiscaler_tasi {
        fs::rename(&dll_hedef, bin.join("dxgi.dll")).map_err(|e| {
            t!(
                "OptiScaler bin\\winmm.dll'den dxgi.dll'e taşınamadı (oyun açık mı?): {e}",
                "Could not move OptiScaler from bin\\winmm.dll to dxgi.dll (is the game running?): {e}"
            )
        })?;
        Some(t!(
            "OptiScaler bin\\winmm.dll'den bin\\dxgi.dll'e taşındı (çalışmaya devam eder); Türkçe yama winmm.dll olarak kuruldu.",
            "OptiScaler moved from bin\\winmm.dll to bin\\dxgi.dll (it keeps working); the Turkish patch went in as winmm.dll."
        ))
    } else {
        None
    };
    // güncellemede kullanıcının ayarlarını koru
    let ini = dir.join("tr_yama.ini");
    let korunan = eski.kurulu.then(|| (eski.acik, eski.guvenli_harf));
    for (i, hedef) in yazilacak {
        let mut g = z.by_index(i).map_err(|e| t!("Zip okunamadı: {e}", "Could not read the zip: {e}"))?;
        if let Some(d) = hedef.parent() {
            fs::create_dir_all(d).map_err(|e| t!("Klasör açılamadı: {e}", "Could not create the folder: {e}"))?;
        }
        let mut veri = Vec::with_capacity(g.size() as usize);
        g.read_to_end(&mut veri).map_err(|e| t!("Zip okunamadı: {e}", "Could not read the zip: {e}"))?;
        fs::write(&hedef, veri).map_err(|e| t!("{} yazılamadı: {e}", "Could not write {}: {e}", hedef.display()))?;
    }
    if let Some((acik, guvenli_harf)) = korunan {
        let _ = ini_yaz(&ini, "enabled", if acik { "1" } else { "0" });
        let _ = ini_yaz(&ini, "safe_font", if guvenli_harf { "1" } else { "0" });
    } else {
        // ilk kurulum: gerçek Türkçe harfler (11.12 Discord: "türkçe karakter kullanmıyor, asagida yazıyor"). Yamacı:
        // safe_font = 0 ile menü, altyazı ve HUD ğ ş ı İ'yi sorunsuz gösteriyor; yalnız büyük ekran başlıklarında yok
        let _ = ini_yaz(&ini, "safe_font", "0");
    }
    // Rampa'nın kurduğunu işaretle (kaldırırken yalnız kendi kurduğumuzu sileriz)
    fs::write(dir.join(ISARET), format!("{surum}\r\n{}\r\n", crate::indir::sha256_dosya(&dll_hedef).unwrap_or_default()))
        .map_err(|e| t!("İşaret yazılamadı: {e}", "Could not write the marker: {e}"))?;
    // mods'a kurulduysa eski bin\winmm.dll (yalnız Türkçe yamanın kendisiyse) ve bin\tr_yama\ kalıntısını temizle (çift yüklenmesin)
    if mods_klasorune {
        let eski_dll = bin.join("winmm.dll");
        if eski_dll.is_file() && tr_yama_dll_mi(&eski_dll) {
            let _ = fs::remove_file(&eski_dll);
        }
        let eski_dir = bin.join("tr_yama");
        if eski_dir.is_dir() && eski_dir.join(ISARET).is_file() {
            let _ = fs::remove_dir_all(&eski_dir);
        }
    }
    Ok(not)
}

/// Yeni larp paketine geçerken: eskisinde Rampa'nın kurduğu yama varsa (mods\ veya bin\) yeni pakete kopyalanır.
pub fn pakete_tasi(eski_bin: &Path, yeni_bin: &Path) -> bool {
    let d = durum(eski_bin);
    if !d.kurulu || d.yabanci_winmm || eski_bin == yeni_bin || !yeni_bin.is_dir() {
        return false;
    }
    fn kopyala(k: &Path, h: &Path) -> std::io::Result<()> {
        fs::create_dir_all(h)?;
        for e in fs::read_dir(k)?.flatten() {
            if e.file_type()?.is_dir() {
                kopyala(&e.path(), &h.join(e.file_name()))?;
            } else if e.file_name() != "tr_yama.log" {
                fs::copy(e.path(), h.join(e.file_name()))?;
            }
        }
        Ok(())
    }
    if mods_kurulu(eski_bin) {
        let (eski_dll, eski_dir) = mods_yolu(eski_bin);
        let (yeni_dll, yeni_dir) = mods_yolu(yeni_bin);
        if yeni_dll.exists() {
            return false;
        }
        let tamam = fs::create_dir_all(yeni_bin.join("mods")).is_ok()
            && kopyala(&eski_dir, &yeni_dir).is_ok()
            && fs::copy(&eski_dll, &yeni_dll).is_ok();
        if !tamam {
            let _ = fs::remove_file(&yeni_dll);
            let _ = fs::remove_dir_all(&yeni_dir);
        }
        return tamam;
    }
    if yeni_bin.join("winmm.dll").exists() {
        return false;
    }
    let tamam = kopyala(&eski_bin.join("tr_yama"), &yeni_bin.join("tr_yama")).is_ok()
        && fs::copy(eski_bin.join("winmm.dll"), yeni_bin.join("winmm.dll")).is_ok();
    if !tamam {
        let _ = fs::remove_file(yeni_bin.join("winmm.dll"));
        let _ = fs::remove_dir_all(yeni_bin.join("tr_yama"));
    }
    tamam
}

/// Yalnız Rampa'nın kurduğu yamayı kaldırır (hem `bin\mods\` hem eski `bin\` konumu).
pub fn kaldir(bin: &Path) -> Result<Option<String>, String> {
    let (mdll, mdir) = mods_yolu(bin);
    if mdll.is_file() || mdir.join(ISARET).is_file() {
        if mdll.is_file() {
            fs::remove_file(&mdll).map_err(|e| t!("gta6-tr-yama.dll silinemedi (oyun açık mı?): {e}", "Could not delete gta6-tr-yama.dll (is the game running?): {e}"))?;
        }
        if mdir.is_dir() {
            fs::remove_dir_all(&mdir).map_err(|e| t!("tr_yama silinemedi: {e}", "Could not delete tr_yama: {e}"))?;
        }
        // varsa eski bin\ kalıntısını da sessizce temizle
        let eski_dll = bin.join("winmm.dll");
        if eski_dll.is_file() && tr_yama_dll_mi(&eski_dll) {
            let _ = fs::remove_file(&eski_dll);
        }
        if bin.join("tr_yama").join(ISARET).is_file() {
            let _ = fs::remove_dir_all(bin.join("tr_yama"));
        }
        return Ok(None);
    }
    let dir = bin.join("tr_yama");
    let dll = bin.join("winmm.dll");
    let isaret = fs::read_to_string(dir.join(ISARET)).map_err(|_| t!("Bu yamayı Rampa kurmamış; elle kaldır.", "Rampa didn't install this patch; remove it by hand.").to_string())?;
    let mut not = None;
    if dll.is_file() {
        let ozet = crate::indir::sha256_dosya(&dll).unwrap_or_default();
        if isaret_ozeti(&isaret).is_some_and(|o| ozet != o) && !tr_yama_dll_mi(&dll) {
            not = Some(match winmm_optiscaler(bin) {
                true => t!(
                    "Yama kaldırıldı. bin\\winmm.dll OptiScaler'ın olduğu için ona dokunmadım.",
                    "Patch removed. bin\\winmm.dll belongs to OptiScaler, so I left it alone."
                ),
                false => t!(
                    "Yama kaldırıldı. bin\\winmm.dll başka bir modun olduğu için ona dokunmadım.",
                    "Patch removed. bin\\winmm.dll belongs to another mod, so I left it alone."
                ),
            });
        } else {
            fs::remove_file(&dll).map_err(|e| t!("winmm.dll silinemedi (oyun açık mı?): {e}", "Could not delete winmm.dll (is the game running?): {e}"))?;
        }
    }
    fs::remove_dir_all(&dir).map_err(|e| t!("tr_yama silinemedi: {e}", "Could not delete tr_yama: {e}"))?;
    Ok(not)
}

#[cfg(test)]
mod test {
    use super::*;
    use std::io::Write;

    fn gecici(ad: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rampa-yama-{ad}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn zip_yap(yol: &Path, girdiler: &[(&str, &[u8])]) {
        let mut z = zip::ZipWriter::new(fs::File::create(yol).unwrap());
        for (ad, veri) in girdiler {
            z.start_file(*ad, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(veri).unwrap();
        }
        z.finish().unwrap();
    }

    #[test]
    fn kur_ayar_koru_kaldir() {
        let k = gecici("kur");
        let bin = k.join("bin");
        fs::create_dir_all(&bin).unwrap();
        let zp = k.join("y.zip");
        zip_yap(&zp, &[
            ("GTA6-TR-Yama/winmm.dll", b"dll1"),
            ("GTA6-TR-Yama/tr_yama/tr_yama.ini", b"[tr_yama]\r\n# yorum\r\nenabled = 1\r\nsafe_font = 1\r\n"),
            ("GTA6-TR-Yama/tr_yama/01.tsv", b"AA\tMerhaba\n"),
            ("../kacak.txt", b"x"),
        ]);
        kur(&bin, &zp, "v1.0.1").unwrap();
        assert!(bin.join("winmm.dll").is_file());
        assert!(bin.join("tr_yama").join("01.tsv").is_file());
        assert!(!k.join("kacak.txt").exists(), "zip-slip girdisi yazılmamalı");
        let d = durum(&bin);
        assert!(d.kurulu && d.acik && !d.guvenli_harf && !d.yabanci_winmm, "ilk kurulumda Türkçe harfler açık");
        assert_eq!(d.surum.as_deref(), Some("v1.0.1"));
        // eski kurulum (harf güvenliği açık): bir kez kapanır, sonra oyuncunun seçimine dokunulmaz
        let isaret = k.join("harf-isaret");
        ini_yaz(&bin.join("tr_yama").join("tr_yama.ini"), "safe_font", "1").unwrap();
        assert!(turkce_harf_gecisi(&bin, &isaret));
        assert!(!durum(&bin).guvenli_harf);
        ini_yaz(&bin.join("tr_yama").join("tr_yama.ini"), "safe_font", "1").unwrap();
        assert!(!turkce_harf_gecisi(&bin, &isaret), "ikinci kez dokunmaz");
        assert!(durum(&bin).guvenli_harf);

        // kullanıcı kapattı, güncelleme ayarı ezmemeli
        ini_yaz(&bin.join("tr_yama").join("tr_yama.ini"), "enabled", "0").unwrap();
        kur(&bin, &zp, "v1.0.2").unwrap();
        let d = durum(&bin);
        assert!(!d.acik);
        assert_eq!(d.surum.as_deref(), Some("v1.0.2"));
        assert!(fs::read_to_string(bin.join("tr_yama").join("tr_yama.ini")).unwrap().contains("# yorum"));

        assert_eq!(kaldir(&bin).unwrap(), None);
        assert!(!bin.join("winmm.dll").exists() && !bin.join("tr_yama").exists());
        let _ = fs::remove_dir_all(&k);
    }

    #[test]
    fn optiscaler_winmm_ustune_yazarsa_ezilmez_silinmez() {
        // Discord 08.12: yama Rampa'dan kuruldu, sonra OptiScaler elle winmm.dll olarak üstüne kuruldu
        let k = gecici("opti");
        let zp = k.join("y.zip");
        zip_yap(&zp, &[("winmm.dll", b"yama dll"), ("tr_yama/a.tsv", b"")]);
        kur(&k, &zp, "v1").unwrap();
        assert!(durum(&k).kurulu);
        fs::write(k.join("winmm.dll"), b"MZ OptiScaler dll").unwrap();
        fs::write(k.join("OptiScaler.ini"), b"[Upscalers]\r\n").unwrap();
        let d = durum(&k);
        assert!(d.yabanci_winmm && !d.kurulu && d.kalinti, "yama artık devrede değil, dosya OptiScaler'ın; kaldır düğmesi görünür");
        assert!(yabanci_mesaj(&k).contains("dxgi.dll"));
        // kaldırma: tr_yama gider, OptiScaler'ın winmm.dll'i kalır
        let not = kaldir(&k).unwrap().expect("not");
        assert!(not.contains("OptiScaler"), "{not}");
        assert!(!k.join("tr_yama").exists());
        assert_eq!(fs::read(k.join("winmm.dll")).unwrap(), b"MZ OptiScaler dll");
        let _ = fs::remove_dir_all(&k);
    }

    #[test]
    fn elle_optiscaler_winmm_dxgi_yapilip_yama_kurulur() {
        // Discord 08.12 (TheShadyBabyTR): elle OptiScaler winmm.dll; yamayı kurunca Rampa OptiScaler'ı dxgi.dll'e
        // kendisi taşır, oyuncu dosya adıyla uğraşmaz
        let k = gecici("opti-tasi");
        fs::write(k.join("winmm.dll"), b"MZ OptiScaler dll").unwrap();
        fs::write(k.join("OptiScaler.ini"), b"[Upscalers]\r\n").unwrap();
        let zp = k.join("y.zip");
        zip_yap(&zp, &[("winmm.dll", b"yama dll"), ("tr_yama/a.tsv", b"")]);
        // zip bozuksa OptiScaler'a dokunulmaz
        let bozuk = k.join("b.zip");
        zip_yap(&bozuk, &[("tr_yama/a.tsv", b"")]);
        assert!(kur(&k, &bozuk, "v1").is_err());
        assert_eq!(fs::read(k.join("winmm.dll")).unwrap(), b"MZ OptiScaler dll");
        assert!(!k.join("dxgi.dll").exists());
        let not = kur(&k, &zp, "v1").unwrap().expect("taşıma notu");
        assert!(not.contains("dxgi.dll"), "{not}");
        assert_eq!(fs::read(k.join("dxgi.dll")).unwrap(), b"MZ OptiScaler dll");
        assert_eq!(fs::read(k.join("winmm.dll")).unwrap(), b"yama dll");
        let d = durum(&k);
        assert!(d.kurulu && !d.yabanci_winmm);
        // Modlar'dan / elle zaten dxgi.dll olan OptiScaler: yama düz kurulur, OptiScaler'a dokunulmaz
        assert_eq!(kur(&k, &zp, "v2").unwrap(), None);
        assert_eq!(fs::read(k.join("dxgi.dll")).unwrap(), b"MZ OptiScaler dll");
        let _ = fs::remove_dir_all(&k);
    }

    #[test]
    fn optiscaler_tasinamazsa_dokunulmaz() {
        let zp_dll: &[u8] = b"yama dll";
        // dxgi.dll başka bir modun (Menyoo): taşıma yok, ikisi de yerinde
        let k = gecici("opti-menyoo");
        fs::write(k.join("winmm.dll"), b"MZ OptiScaler dll").unwrap();
        fs::write(k.join("dxgi.dll"), b"MZ menyoo").unwrap();
        fs::write(k.join("OptiScaler.ini"), b"").unwrap();
        let zp = k.join("y.zip");
        zip_yap(&zp, &[("winmm.dll", zp_dll), ("tr_yama/a.tsv", b"")]);
        let e = kur(&k, &zp, "v1").unwrap_err();
        assert!(e.contains("dxgi.dll"), "{e}");
        assert_eq!(fs::read(k.join("winmm.dll")).unwrap(), b"MZ OptiScaler dll");
        assert_eq!(fs::read(k.join("dxgi.dll")).unwrap(), b"MZ menyoo");
        // OptiScaler iki kez (winmm.dll ve dxgi.dll): sil demesi yeter, dosyaya dokunulmaz
        fs::write(k.join("dxgi.dll"), b"MZ OptiScaler dxgi").unwrap();
        let e = kur(&k, &zp, "v1").unwrap_err();
        assert!(e.contains("iki kez") || e.contains("twice"), "{e}");
        assert_eq!(fs::read(k.join("winmm.dll")).unwrap(), b"MZ OptiScaler dll");
        let _ = fs::remove_dir_all(&k);
    }

    #[test]
    fn elle_kurulmus_yama_optiscaler_sanilmaz() {
        // OptiScaler.ini duruyor (Modlar'dan OptiScaler, dxgi.dll kapalı) ve winmm.dll elle konmuş Türkçe yama:
        // eskiden "OptiScaler'ın, adını dxgi.dll yap" deniyordu → yama dxgi.dll olunca hiç yüklenmiyordu
        let k = gecici("elle-yama");
        fs::write(k.join("winmm.dll"), b"MZ [gta6-tr-yama] active").unwrap();
        fs::create_dir_all(k.join("tr_yama")).unwrap();
        fs::write(k.join("OptiScaler.ini"), b"").unwrap();
        fs::write(k.join("dxgi.dll.kapali"), b"MZ OptiScaler").unwrap();
        let d = durum(&k);
        assert!(d.kurulu && !d.yabanci_winmm, "yamanın kendi dosyası yabancı sayılmaz");
        assert!(!crate::modlar::optiscaler_aktif(&k), "kapalı OptiScaler devrede sayılmaz");
        // Rampa'dan kurma elle konmuş yamanın üstüne normal kurar
        let zp = k.join("y.zip");
        zip_yap(&zp, &[("winmm.dll", b"MZ [gta6-tr-yama] v2"), ("tr_yama/a.tsv", b"")]);
        assert_eq!(kur(&k, &zp, "v2").unwrap(), None);
        assert_eq!(fs::read(k.join("winmm.dll")).unwrap(), b"MZ [gta6-tr-yama] v2");
        // elle güncellenmiş yama (özet işaretle tutmuyor) de yama sayılır, kaldırınca silinir
        fs::write(k.join("winmm.dll"), b"MZ [gta6-tr-yama] v3").unwrap();
        assert!(durum(&k).kurulu);
        assert_eq!(kaldir(&k).unwrap(), None);
        assert!(!k.join("winmm.dll").exists());
        let _ = fs::remove_dir_all(&k);
    }

    #[test]
    fn yabanci_winmm_ezilmez() {
        let k = gecici("yabanci");
        fs::write(k.join("winmm.dll"), b"baska mod").unwrap();
        let zp = k.join("y.zip");
        zip_yap(&zp, &[("winmm.dll", b"dll"), ("tr_yama/a.tsv", b"")]);
        assert!(kur(&k, &zp, "v1").is_err());
        assert_eq!(fs::read(k.join("winmm.dll")).unwrap(), b"baska mod");
        let _ = fs::remove_dir_all(&k);
    }

    #[test]
    fn log_durumlari() {
        let k = gecici("log");
        let l = k.join("l.log");
        fs::write(&l, "[gta6-tr-yama] active | x\n[gta6-tr-yama] hook installed | base=0x1\n").unwrap();
        assert_eq!(log_oku(&l), Calisma::Kuruldu);
        fs::write(&l, "[gta6-tr-yama] active\n[gta6-tr-yama] hook installed\n[gta6-tr-yama] first Turkish translation served (hash=1)\n[gta6-tr-yama] active\n[gta6-tr-yama] skipped large module base=0x1 size=0x2 (bytes differ)\n").unwrap();
        assert_eq!(log_oku(&l), Calisma::SurumUyusmadi, "son oturum sayılır");
        assert_eq!(log_oku(&k.join("yok.log")), Calisma::Bilinmiyor);
        let _ = fs::remove_dir_all(&k);
    }

    #[test]
    fn mods_klasorune_kurulur_eski_kurulum_tasinir_ve_kaldirilir() {
        let k = gecici("mods-tr");
        let bin = k.join("bin");
        fs::create_dir_all(&bin).unwrap();
        // OptiScaler bin\winmm.dll'de dursa bile mods'a kurulum ona dokunmaz
        fs::write(bin.join("winmm.dll"), b"MZ OptiScaler v0.9.5").unwrap();
        let zp = k.join("y.zip");
        zip_yap(&zp, &[
            ("GTA6-TR-Yama/winmm.dll", b"MZ [gta6-tr-yama] v1"),
            ("GTA6-TR-Yama/tr_yama/tr_yama.ini", b"[tr_yama]\r\nenabled = 1\r\nsafe_font = 1\r\n"),
            ("GTA6-TR-Yama/tr_yama/01.tsv", b"AA\tMerhaba\n"),
        ]);
        kur_yer(&bin, &zp, "v1.2.0", true).unwrap();
        assert!(bin.join("mods").join(MOD_DLL).is_file());
        assert!(bin.join("mods").join("tr_yama").join("01.tsv").is_file());
        assert_eq!(fs::read(bin.join("winmm.dll")).unwrap(), b"MZ OptiScaler v0.9.5", "OptiScaler korunur");
        let d = durum(&bin);
        assert!(d.kurulu && !d.yabanci_winmm && mods_kurulu(&bin));
        assert_eq!(aktif_tr_yama_dir(&bin), bin.join("mods").join("tr_yama"));
        // yeni pakete taşınır
        let yeni = k.join("yeni_bin");
        fs::create_dir_all(&yeni).unwrap();
        assert!(pakete_tasi(&bin, &yeni));
        assert!(yeni.join("mods").join(MOD_DLL).is_file());
        // kaldırılır (OptiScaler'a yine dokunmaz)
        kaldir(&bin).unwrap();
        assert!(!mods_kurulu(&bin));
        assert_eq!(fs::read(bin.join("winmm.dll")).unwrap(), b"MZ OptiScaler v0.9.5");

        // Eski bin\winmm.dll (TR yama) -> mods_a_tasi ile otomatik taşınır
        let eski = k.join("eski_bin");
        fs::create_dir_all(&eski).unwrap();
        kur(&eski, &zp, "v1.1.0").unwrap();
        assert!(!mods_kurulu(&eski));
        assert!(mods_a_tasi(&eski));
        assert!(mods_kurulu(&eski) && !eski.join("winmm.dll").exists() && !eski.join("tr_yama").exists());
        assert!(durum(&eski).kurulu);
        let _ = fs::remove_dir_all(&k);
    }
}

#[cfg(test)]
#[test]
#[ignore]
fn gercek_yama_durum() {
    for v in ["RAMPA_TEST_BIN", "RAMPA_TEST_BIN2"] {
        let Some(b) = std::env::var_os(v).map(std::path::PathBuf::from) else { continue };
        let d = durum(&b);
        println!("{}: kurulu={} yabanci={} mods={}", b.display(), d.kurulu, d.yabanci_winmm, mods_kurulu(&b));
    }
}
