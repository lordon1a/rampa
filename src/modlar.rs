//! Topluluk modları kataloğu ve çakışmasız kurulum/kaldırma motoru.
//!
//! Her mod resmi GitHub Releases üzerinden SHA-256 doğrulamalı indirilir (src/indir.rs).
//! larp / Gimzzy / özel portlarda `mods\` klasöründeki DLL'ler (ViceHook.dll, protagonist-swap.dll)
//! ve `bin\vise_core.dll` Rampa'nın tek ortak `bin\xinput1_4.dll` yükleyicisi tarafından açılır;
//! böylece Türkçe Yama (`winmm.dll`), Kerosene, Protagonist Swap, VISE ve klavye tuş simgeleri
//! aynı anda çakışmadan çalışır.

use crate::ayar::{Ayar, Port};
use crate::indir::{Surum, Varlik};
use crate::larp::Paket;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Modların kurulacağı hedef klasörler (larp, Gimzzy, Darner, VIctory veya özel port).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModHedef {
    pub bin_dir: PathBuf,
    pub mods_dir: PathBuf,
    pub port_ad: String,
    /// true: Rampa'nın `bin\xinput1_4.dll` yükleyicisi kullanılır; false: port kendi `mods\` klasörünü okur.
    pub rampa_yukleyici: bool,
}

pub fn hedef_bul(paket: Option<&Paket>, ayar: &Ayar) -> Option<ModHedef> {
    if ayar.port == Port::Larp {
        let p = paket?;
        return Some(ModHedef {
            bin_dir: p.dir.join("bin"),
            mods_dir: p.dir.join("mods"),
            port_ad: if p.gimzzy() { "Gimzzy".into() } else { "larp".into() },
            rampa_yukleyici: true,
        });
    }
    let exe = ayar.ozel_exe.as_ref()?;
    let bin_dir = exe.parent()?.to_path_buf();
    let yol_lc = exe.to_string_lossy().to_ascii_lowercase();
    let local = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| bin_dir.clone());
    if yol_lc.contains("darner") {
        Some(ModHedef {
            bin_dir,
            mods_dir: local.join("darner").join("mods"),
            port_ad: "Darner".into(),
            rampa_yukleyici: false,
        })
    } else if yol_lc.contains("victory") || yol_lc.contains("foxhound") || yol_lc.contains("ocean") {
        Some(ModHedef {
            bin_dir,
            mods_dir: local.join("victory").join("mods"),
            port_ad: "VIctory".into(),
            rampa_yukleyici: false,
        })
    } else {
        Some(ModHedef {
            mods_dir: bin_dir.join("mods"),
            bin_dir,
            port_ad: exe
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Port")
                .to_string(),
            rampa_yukleyici: true,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Yer {
    ModsDir,
    BinDir,
}

pub struct ModTanim {
    pub id: &'static str,
    pub ad: &'static str,
    pub yazar: &'static str,
    pub repo: &'static str,
    pub besleme_env: &'static str,
    pub lisans: &'static str,
    pub tus: &'static str,
    /// 1: Oynanış & Menü, 2: Altyapı & Script
    pub kategori: i32,
    pub renk_hex: &'static str,
    pub yer: Yer,
    pub aciklama_tr: &'static str,
    pub aciklama_en: &'static str,
    pub uyari_tr: &'static str,
    pub uyari_en: &'static str,
}

pub const KATALOG: &[ModTanim] = &[
    ModTanim {
        id: "kerosene",
        ad: "Kerosene",
        yazar: "ACDevkit",
        repo: "ACDevkit/Kerosene",
        besleme_env: "RAMPA_MOD_KEROSENE_BESLEME",
        lisans: "MIT",
        tus: "F5",
        kategori: 1,
        renk_hex: "#ff8a3d",
        yer: Yer::ModsDir,
        aciklama_tr: "300+ araç, 2.300+ karakter, birinci şahıs, serbest kamera, noclip, korumalar ve temalar içeren açık kaynak mod menü.",
        aciklama_en: "Open-source mod menu with 300+ vehicles, 2,300+ peds, First Person, freecam, noclip, bodyguards and themes.",
        uyari_tr: "larp/Gimzzy'de F5 (Darner F6, VIctory F7) ile açılır. Türkçe Yama ve Protagonist Swap ile çakışmaz.",
        uyari_en: "Opens with F5 on larp/Gimzzy (F6 Darner, F7 VIctory). Compatible with Turkish Patch and Protagonist Swap.",
    },
    ModTanim {
        id: "protagonist_swap",
        ad: "Protagonist Swap",
        yazar: "Sweet-Victory",
        repo: "Sweet-Victory/protagonist-swap-mod",
        besleme_env: "RAMPA_MOD_SWAP_BESLEME",
        lisans: "GPL-3.0",
        tus: "F5",
        kategori: 1,
        renk_hex: "#ff4d8d",
        yer: Yer::ModsDir,
        aciklama_tr: "Lucia veya Jason yerine 9 yan karakterle oyna (Vicki, Mandy, Raul, Cal, Boobie Ike…). Gerçek yüz, vücut ve kıyafetleriyle.",
        aciklama_en: "Play as 9 side characters in place of Lucia or Jason (Vicki, Mandy, Raul, Cal, Boobie Ike…) with their own face, body and outfits.",
        uyari_tr: "F5 ile açılır. mods klasöründen yüklendiği için Türkçe Yama (winmm.dll) ile çakışmaz. Kerosene de F5 kullanır (birinin tuşunu menüden değiştirebilirsin).",
        uyari_en: "Opens with F5. Loaded from the mods folder so it never conflicts with the Turkish Patch (winmm.dll). Kerosene also defaults to F5.",
    },
    ModTanim {
        id: "menyoo",
        ad: "Menyoo DX12",
        yazar: "joeplenty",
        repo: "joeplenty/menyoo-dx12",
        besleme_env: "RAMPA_MOD_MENYOO_BESLEME",
        lisans: "MIT",
        tus: "F7",
        kategori: 1,
        renk_hex: "#45d4ff",
        yer: Yer::BinDir,
        aciklama_tr: "Klasik GTA Menyoo'nun saf Rust DX12 sürümü: 3D Object Spooner, 18 eğlence silahı, Post-FX stüdyosu ve araç/karakter menüsü.",
        aciklama_en: "Pure-Rust DirectX 12 Menyoo overlay: 3D Object Spooner, 18 Fun Guns, Post-FX studio and vehicle/ped menu.",
        uyari_tr: "F7 ile açılır. bin\\dxgi.dll kullandığı için HelixSR FG ile aynı anda kurulmaz.",
        uyari_en: "Opens with F7. Uses bin\\dxgi.dll so it cannot be installed alongside HelixSR FG.",
    },
    ModTanim {
        id: "vise",
        ad: "VISE (Script Extender)",
        yazar: "letilav0",
        repo: "letilav0/VISE",
        besleme_env: "RAMPA_MOD_VISE_BESLEME",
        lisans: "MIT",
        tus: "F8 / Insert",
        kategori: 2,
        renk_hex: "#a47dff",
        yer: Yer::BinDir,
        aciklama_tr: "Açık kaynak script altyapısı: Luau ve C++ (.asi) mod yükleyici, yerleşik trainer menüsü (vise-menu.asi) ve çalışma zamanı VFS dosya yaması.",
        aciklama_en: "Open-source scripting framework: hot-reloadable Luau + C++ (.asi) loader, built-in trainer menu and runtime VFS.",
        uyari_tr: "Rampa'nın ortak xinput1_4.dll yükleyicisiyle başlar; Türkçe Yama, Kerosene ve klavye tuş simgeleriyle çakışmaz.",
        uyari_en: "Bootstrapped through Rampa's shared xinput1_4.dll loader; works alongside Turkish Patch, Kerosene and keyboard prompts.",
    },
];

pub fn bul(id: &str) -> Option<&'static ModTanim> {
    KATALOG.iter().find(|m| m.id == id)
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
struct Iz {
    surum: String,
    dosyalar: Vec<String>,
    #[serde(default)]
    pasif: bool,
}

fn iz_yolu(t: &ModTanim, h: &ModHedef) -> PathBuf {
    let kok = match t.yer {
        Yer::ModsDir => &h.mods_dir,
        Yer::BinDir => &h.bin_dir,
    };
    kok.join(format!(".rampa-mod-{}.json", t.id))
}

#[derive(Clone, Debug, Default)]
pub struct ModDurum {
    pub kurulu: bool,
    pub pasif: bool,
    pub surum: String,
    pub cakisma: String,
    pub ayar_dosyasi: Option<PathBuf>,
}

fn hedef_kok(t: &ModTanim, h: &ModHedef) -> PathBuf {
    match t.yer {
        Yer::ModsDir => h.mods_dir.clone(),
        Yer::BinDir => h.bin_dir.clone(),
    }
}

fn pasif_yol(yol: &Path) -> PathBuf {
    let mut s = yol.as_os_str().to_os_string();
    s.push(".kapali");
    PathBuf::from(s)
}

fn yuklenebilir_mi(rel: &str) -> bool {
    let lc = rel.to_ascii_lowercase();
    lc.ends_with(".dll") || lc.ends_with(".asi")
}

/// Kurulu modun düzenlenebilir ayar dosyasını (`.ini`/`.json`/`.toml`) bulur.
pub fn ayar_dosyasi(t: &ModTanim, h: &ModHedef) -> Option<PathBuf> {
    let kok = hedef_kok(t, h);
    let adaylar: &[&str] = match t.id {
        "menyoo" => &["menyooStuff/menyooConfig.ini"],
        "vise" => &["vise.ini"],
        "protagonist_swap" => &["protagonist-swap.ini"],
        "kerosene" => &["Kerosene/config.json", "Kerosene/settings.ini", "Kerosene/kerosene.ini"],
        _ => &[],
    };
    for rel in adaylar {
        let p = kok.join(rel);
        if p.is_file() {
            return Some(p);
        }
    }
    // Kerosene gibi klasör içi dinamik ayar dosyaları: ilk .ini/.json/.toml
    if let Ok(m) = fs::read_to_string(iz_yolu(t, h)) {
        if let Ok(iz) = serde_json::from_str::<Iz>(&m) {
            for rel in iz.dosyalar {
                let lc = rel.to_ascii_lowercase();
                if lc.ends_with(".ini") || lc.ends_with(".toml") || lc.ends_with(".json") {
                    let p = kok.join(&rel);
                    if p.is_file() {
                        return Some(p);
                    }
                }
            }
        }
    }
    None
}

pub fn durum(t: &ModTanim, h: &ModHedef) -> ModDurum {
    let iz = iz_yolu(t, h);
    if let Ok(m) = fs::read_to_string(&iz) {
        if let Ok(k) = serde_json::from_str::<Iz>(&m) {
            return ModDurum {
                kurulu: true,
                pasif: k.pasif,
                surum: k.surum,
                cakisma: String::new(),
                ayar_dosyasi: ayar_dosyasi(t, h),
            };
        }
    }
    let mut cakisma = String::new();
    if t.id == "menyoo" {
        if crate::helix::durum(&h.bin_dir).kurulu {
            cakisma = t!(
                "HelixSR FG kurulu (aynı dxgi.dll slotunu kullanır). Önce HelixSR FG'yi kaldır.",
                "HelixSR FG is installed (uses the same dxgi.dll slot). Remove HelixSR FG first."
            );
        } else if h.bin_dir.join("dxgi.dll").exists() {
            cakisma = t!(
                "bin klasöründe başka bir modun dxgi.dll'i var. Önce onu kaldır.",
                "Another mod's dxgi.dll is in bin. Remove it first."
            );
        }
    }
    ModDurum {
        kurulu: false,
        pasif: false,
        surum: String::new(),
        cakisma,
        ayar_dosyasi: None,
    }
}

/// Kurulu modu kaldırmadan geçici kapatıp açar (`.dll`/`.asi` ↔ `.kapali`).
pub fn ac_kapa(t: &ModTanim, h: &ModHedef, acik: bool) -> Result<(), String> {
    let iz_p = iz_yolu(t, h);
    let m = fs::read_to_string(&iz_p)
        .map_err(|_| t!("Mod kurulu görünmüyor.", "Mod does not appear to be installed."))?;
    let mut iz: Iz = serde_json::from_str(&m).map_err(|e| e.to_string())?;
    let kok = hedef_kok(t, h);
    if acik && t.id == "menyoo" && (crate::helix::durum(&h.bin_dir).kurulu || h.bin_dir.join("dxgi.dll").exists()) && iz.pasif {
        return Err(t!(
            "bin klasöründe başka bir dxgi.dll (ör. HelixSR FG) var. Önce onu kaldır.",
            "Another dxgi.dll (e.g. HelixSR FG) is in bin. Remove it first."
        ));
    }
    for rel in &iz.dosyalar {
        if !yuklenebilir_mi(rel) || rel.contains("..") {
            continue;
        }
        let aktif_p = kok.join(rel);
        let kapali_p = pasif_yol(&aktif_p);
        if acik {
            if kapali_p.is_file() && !aktif_p.exists() {
                fs::rename(&kapali_p, &aktif_p)
                    .map_err(|e| t!("Etkinleştirilemedi: {e}", "Could not enable: {e}"))?;
            }
        } else if aktif_p.is_file() {
            let _ = fs::remove_file(&kapali_p);
            fs::rename(&aktif_p, &kapali_p)
                .map_err(|e| t!("Kapatılamadı (oyun açık olabilir): {e}", "Could not disable (game may be running): {e}"))?;
        }
    }
    iz.pasif = !acik;
    let json = serde_json::to_string_pretty(&iz).map_err(|e| e.to_string())?;
    fs::write(&iz_p, json).map_err(|e| e.to_string())?;
    Ok(())
}

/// Rampa'nın ortak `bin\xinput1_4.dll` yükleyicisine ihtiyaç duyan herhangi bir mod kurulu mu?
pub fn xinput_yukleyici_gerekli(bin_dir: &Path, mods_dir: &Path) -> bool {
    if bin_dir.join("vise_core.dll").is_file() {
        return true;
    }
    let Ok(rd) = fs::read_dir(mods_dir) else {
        return false;
    };
    rd.flatten().any(|e| {
        let p = e.path();
        if !p.is_file() {
            return false;
        }
        let ext_ok = p
            .extension()
            .and_then(|x| x.to_str())
            .is_some_and(|x| x.eq_ignore_ascii_case("dll"));
        if !ext_ok {
            return false;
        }
        let name = p
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        !matches!(name.as_str(), "xinput1_4.dll" | "winmm.dll" | "dxgi.dll" | "vise_core.dll")
    })
}

/// GitHub sürümünden doğru zip varlığını seçer.
pub fn varlik<'a>(t: &ModTanim, s: &'a Surum) -> Option<&'a Varlik> {
    match t.id {
        "kerosene" => s
            .assets
            .iter()
            .find(|v| {
                let n = v.name.to_ascii_lowercase();
                n.ends_with(".zip") && n.contains("victory-darner")
            })
            .or_else(|| {
                s.assets.iter().find(|v| {
                    let n = v.name.to_ascii_lowercase();
                    n.ends_with(".zip") && n.contains("larp")
                })
            }),
        "protagonist_swap" => s.assets.iter().find(|v| {
            let n = v.name.to_ascii_lowercase();
            n.ends_with(".zip") && n.contains("protagonistswap")
        }),
        "menyoo" => s.assets.iter().find(|v| {
            let n = v.name.to_ascii_lowercase();
            n.ends_with(".zip") && n.contains("windows-x64")
        }),
        "vise" => s.assets.iter().find(|v| {
            let n = v.name.to_ascii_lowercase();
            n.ends_with(".zip") && n.contains("runner-bundle") && n.contains("windows-x64")
        }),
        _ => s.assets.iter().find(|v| v.name.to_ascii_lowercase().ends_with(".zip")),
    }
}

fn guvenli_yol(rel: &str) -> Option<String> {
    let norm = rel.replace('\\', "/");
    let trimmed = norm.trim_start_matches('/');
    if trimmed.is_empty()
        || trimmed.ends_with('/')
        || trimmed.contains("..")
        || trimmed.contains(':')
    {
        return None;
    }
    Some(trimmed.to_string())
}

/// İlk klasör önekini soyar (ör. `Menyoo-DX12-v3.1.8-Windows-x64/dxgi.dll` → `dxgi.dll`).
fn kok_soy(ad: &str) -> &str {
    let ad = ad.trim_start_matches('/');
    if let Some((_, rest)) = ad.split_once('/') {
        rest
    } else {
        ad
    }
}

/// Zip girdisinin hedef kök klasöre göre çıkarılacak göreli yolu (`None`: atlanır).
fn zip_hedef(t: &ModTanim, raw: &str) -> Option<String> {
    let norm = raw.replace('\\', "/");
    match t.id {
        "kerosene" => {
            // `mods/ViceHook.dll`, `mods/Kerosene.asi`, `mods/Kerosene/...` (zip'teki bin/xinput1_4.dll atlanır!)
            let rel = norm.strip_prefix("mods/")?;
            guvenli_yol(rel)
        }
        "protagonist_swap" => {
            // Yalnız for-Darner/protagonist-swap.dll (winmm.dll'e dokunmaz!)
            if norm.eq_ignore_ascii_case("for-Darner/protagonist-swap.dll")
                || norm.to_ascii_lowercase().ends_with("/protagonist-swap.dll")
            {
                Some("protagonist-swap.dll".into())
            } else {
                None
            }
        }
        "menyoo" => {
            let r = kok_soy(&norm);
            let r = guvenli_yol(r)?;
            if r.eq_ignore_ascii_case("dxgi.dll") || r.starts_with("menyooStuff/") {
                Some(r)
            } else {
                None
            }
        }
        "vise" => {
            let r = kok_soy(&norm);
            let r = guvenli_yol(r)?;
            // zip'teki xinput1_4.dll atlanır — Rampa ortak yükleyicisi vise_core.dll + vise_core_bootstrap çağırır!
            if r.eq_ignore_ascii_case("vise_core.dll")
                || r.eq_ignore_ascii_case("vise.ini")
                || r.starts_with("plugins/")
                || r.starts_with("profiles/")
                || r.starts_with("scripts/")
                || r.starts_with("mods/")
            {
                Some(r)
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Güncelleme sırasında kullanıcının kendi ayar dosyası korunur.
fn kullanici_ayari_mi(rel: &str) -> bool {
    let lc = rel.to_ascii_lowercase();
    lc.ends_with("menyooConfig.ini".to_ascii_lowercase().as_str())
        || lc == "vise.ini"
        || lc == "protagonist-swap.ini"
}

/// Doğrulanmış zip'ten modu hedef klasöre kurar (veya günceller).
pub fn kur(t: &ModTanim, zip_yol: &Path, h: &ModHedef, surum: &str) -> Result<(), String> {
    let d = durum(t, h);
    if !d.kurulu && !d.cakisma.is_empty() {
        return Err(d.cakisma);
    }

    let hedef_kok = match t.yer {
        Yer::ModsDir => &h.mods_dir,
        Yer::BinDir => &h.bin_dir,
    };
    fs::create_dir_all(hedef_kok)
        .map_err(|e| t!("Klasör oluşturulamadı: {e}", "Could not create folder: {e}"))?;

    let f = fs::File::open(zip_yol)
        .map_err(|e| t!("Zip açılamadı: {e}", "Could not open the zip: {e}"))?;
    let mut z = zip::ZipArchive::new(f)
        .map_err(|e| t!("Zip bozuk: {e}", "The zip is broken: {e}"))?;

    // Önce geçici klasöre aç (yarım kurulum bırakmamak için)
    let gecici = hedef_kok.join(format!(".rampa-mod-{}.yeni", t.id));
    let _ = fs::remove_dir_all(&gecici);
    let mut dosyalar: Vec<String> = Vec::new();
    let mut mz_goruldu = false;

    for i in 0..z.len() {
        let mut g = z
            .by_index(i)
            .map_err(|e| t!("Zip okunamadı: {e}", "Could not read the zip: {e}"))?;
        let Some(rel) = zip_hedef(t, g.name()) else {
            continue;
        };
        let dst = gecici.join(&rel);
        if let Some(u) = dst.parent() {
            fs::create_dir_all(u)
                .map_err(|e| t!("Yazılamadı: {e}", "Could not write: {e}"))?;
        }
        let mut b = Vec::new();
        g.read_to_end(&mut b)
            .map_err(|e| t!("Zip okunamadı: {e}", "Could not read the zip: {e}"))?;
        let lc = rel.to_ascii_lowercase();
        if (lc.ends_with(".dll") || lc.ends_with(".asi")) && (b.len() < 2 || &b[..2] != b"MZ") {
            let _ = fs::remove_dir_all(&gecici);
            return Err(t!(
                "{} geçerli bir Windows DLL/ASI dosyası değil.",
                "{} is not a valid Windows DLL/ASI file.",
                rel
            ));
        }
        if lc.ends_with(".dll") || lc.ends_with(".asi") {
            mz_goruldu = true;
        }
        fs::write(&dst, &b).map_err(|e| t!("Yazılamadı: {e}", "Could not write: {e}"))?;
        dosyalar.push(rel);
    }

    if dosyalar.is_empty() || !mz_goruldu {
        let _ = fs::remove_dir_all(&gecici);
        return Err(t!(
            "{} zip paketinde beklenen mod dosyaları bulunamadı.",
            "Expected mod files were not found in the {} zip.",
            t.ad
        ));
    }

    // Güncellemede eski sürümün artık dosyalarını temizle (kullanıcı ayarları hariç)
    if d.kurulu {
        let _ = eski_dosyalari_sil(t, h, true);
    }

    // Geçiciden asıl yere taşı/kopyala
    for rel in &dosyalar {
        let src = gecici.join(rel);
        let dst = hedef_kok.join(rel);
        if dst.exists() && kullanici_ayari_mi(rel) {
            continue;
        }
        if let Some(u) = dst.parent() {
            fs::create_dir_all(u)
                .map_err(|e| t!("Klasör açılamadı: {e}", "Could not create folder: {e}"))?;
        }
        if dst.exists() {
            let _ = fs::remove_file(&dst);
        }
        fs::rename(&src, &dst).or_else(|_| fs::copy(&src, &dst).map(|_| ())).map_err(|e| {
            t!(
                "Dosya yazılamadı (oyun açık olabilir): {e}",
                "Could not write file (the game may be running): {e}"
            )
        })?;
    }
    let _ = fs::remove_dir_all(&gecici);

    let iz = Iz {
        surum: surum.to_string(),
        dosyalar,
        pasif: false,
    };
    let json = serde_json::to_string_pretty(&iz).map_err(|e| e.to_string())?;
    fs::write(iz_yolu(t, h), json).map_err(|e| e.to_string())?;
    Ok(())
}

fn eski_dosyalari_sil(t: &ModTanim, h: &ModHedef, ayarlari_koru: bool) -> Result<(), String> {
    let iz_p = iz_yolu(t, h);
    let Ok(m) = fs::read_to_string(&iz_p) else {
        return Ok(());
    };
    let Ok(iz) = serde_json::from_str::<Iz>(&m) else {
        let _ = fs::remove_file(&iz_p);
        return Ok(());
    };
    let hedef_kok = match t.yer {
        Yer::ModsDir => &h.mods_dir,
        Yer::BinDir => &h.bin_dir,
    };
    let mut klasorler: Vec<PathBuf> = Vec::new();
    for rel in &iz.dosyalar {
        if rel.contains("..") || (ayarlari_koru && kullanici_ayari_mi(rel)) {
            continue;
        }
        let yol = hedef_kok.join(rel);
        let kapali = pasif_yol(&yol);
        for hedef in [&yol, &kapali] {
            if let Err(e) = fs::remove_file(hedef) {
                if e.kind() != std::io::ErrorKind::NotFound {
                    return Err(t!(
                        "Silinemedi (oyun açık olabilir): {e}",
                        "Could not delete (the game may be running): {e}"
                    ));
                }
            }
        }
        let mut p = yol.parent();
        while let Some(d) = p {
            if d == hedef_kok {
                break;
            }
            if !klasorler.iter().any(|x| x == d) {
                klasorler.push(d.to_path_buf());
            }
            p = d.parent();
        }
    }
    // En derin klasörden yukarı boş klasörleri temizle
    klasorler.sort_by(|a, b| b.components().count().cmp(&a.components().count()));
    for k in klasorler {
        let _ = fs::remove_dir(&k);
    }
    if !ayarlari_koru {
        let _ = fs::remove_file(&iz_p);
    }
    Ok(())
}

/// Rampa'nın kurduğu modu iz dosyasından tek tek temizleyip kaldırır.
pub fn kaldir(t: &ModTanim, h: &ModHedef) -> Result<(), String> {
    eski_dosyalari_sil(t, h, false)?;
    // Kaldırılınca boş kalan mods klasörüne dokunmayız; yalnız modun log dosyaları temizlenir
    if t.id == "protagonist_swap" {
        let _ = fs::remove_file(h.mods_dir.join("protagonist-swap.log"));
    }
    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;
    use std::io::Write;

    fn sahte_zip(yol: &Path, girdiler: &[(&str, &[u8])]) {
        let f = fs::File::create(yol).unwrap();
        let mut w = zip::ZipWriter::new(f);
        let opt = zip::write::SimpleFileOptions::default();
        for (ad, veri) in girdiler {
            w.start_file(*ad, opt).unwrap();
            w.write_all(veri).unwrap();
        }
        w.finish().unwrap();
    }

    #[test]
    fn kerosene_protagonist_vise_ve_menyoo_kur_kaldir() {
        let d = std::env::temp_dir().join(format!("rampa-modlar-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let h = ModHedef {
            bin_dir: d.join("bin"),
            mods_dir: d.join("mods"),
            port_ad: "larp".into(),
            rampa_yukleyici: true,
        };
        fs::create_dir_all(&h.bin_dir).unwrap();
        assert!(!xinput_yukleyici_gerekli(&h.bin_dir, &h.mods_dir));

        // 1. Kerosene: zip'teki bin/xinput1_4.dll atlanır, mods/ alınır
        let kz = d.join("k.zip");
        sahte_zip(
            &kz,
            &[
                ("bin/xinput1_4.dll", b"MZ_KEROSENE_LOADER"),
                ("mods/ViceHook.dll", b"MZ_VICEHOOK"),
                ("mods/Kerosene.asi", b"MZ_KEROSENE"),
                ("mods/Kerosene/themes/a.ini", b"k=v"),
            ],
        );
        let kt = bul("kerosene").unwrap();
        kur(kt, &kz, &h, "v0.9.1").unwrap();
        assert!(!h.bin_dir.join("xinput1_4.dll").exists(), "Kerosene zip'indeki xinput1_4 alınmaz");
        assert!(h.mods_dir.join("ViceHook.dll").is_file());
        assert!(h.mods_dir.join("Kerosene.asi").is_file());
        assert!(xinput_yukleyici_gerekli(&h.bin_dir, &h.mods_dir));
        assert!(durum(kt, &h).kurulu);

        // 2. Protagonist Swap: winmm.dll'e dokunmaz, yalnız protagonist-swap.dll alır
        let pz = d.join("p.zip");
        sahte_zip(
            &pz,
            &[
                ("for-CNF/winmm.dll", b"MZ_WINMM"),
                ("for-Darner/protagonist-swap.dll", b"MZ_SWAP"),
            ],
        );
        let pt = bul("protagonist_swap").unwrap();
        kur(pt, &pz, &h, "alpha-1.4").unwrap();
        assert!(!h.bin_dir.join("winmm.dll").exists(), "winmm.dll'e dokunulmaz (Türkçe yamayla uyumlu)");
        assert!(h.mods_dir.join("protagonist-swap.dll").is_file());

        // 3. VISE: xinput1_4.dll atlanır, vise_core.dll + plugins alınır
        let vz = d.join("v.zip");
        sahte_zip(
            &vz,
            &[
                ("VISE-Runner/xinput1_4.dll", b"MZ_VISE_LOADER"),
                ("VISE-Runner/vise_core.dll", b"MZ_VISE_CORE"),
                ("VISE-Runner/vise.ini", b"enabled=1"),
                ("VISE-Runner/plugins/vise-menu.asi", b"MZ_MENU"),
            ],
        );
        let vt = bul("vise").unwrap();
        kur(vt, &vz, &h, "v0.3.0").unwrap();
        assert!(!h.bin_dir.join("xinput1_4.dll").exists());
        assert!(h.bin_dir.join("vise_core.dll").is_file());
        assert!(h.bin_dir.join("plugins").join("vise-menu.asi").is_file());

        // 4. Menyoo: yabancı dxgi.dll varsa reddeder; yoksa kurar ve kaldırınca siler
        let mz = d.join("m.zip");
        sahte_zip(
            &mz,
            &[
                ("Menyoo-v3/dxgi.dll", b"MZ_MENYOO"),
                ("Menyoo-v3/menyooStuff/menyooConfig.ini", b"key=F7"),
            ],
        );
        let mt = bul("menyoo").unwrap();
        fs::write(h.bin_dir.join("dxgi.dll"), b"MZ_YABANCI").unwrap();
        assert!(kur(mt, &mz, &h, "v3.1.8").is_err(), "yabancı dxgi.dll ezilmez");
        fs::remove_file(h.bin_dir.join("dxgi.dll")).unwrap();
        kur(mt, &mz, &h, "v3.1.8").unwrap();
        assert!(h.bin_dir.join("dxgi.dll").is_file());
        // güncellemede kullanıcı ayarı korunur
        fs::write(h.bin_dir.join("menyooStuff").join("menyooConfig.ini"), b"key=F9").unwrap();
        kur(mt, &mz, &h, "v3.1.9").unwrap();
        assert_eq!(
            fs::read_to_string(h.bin_dir.join("menyooStuff").join("menyooConfig.ini")).unwrap(),
            "key=F9"
        );

        // Hepsini kaldır → sıfır artık
        for t in [kt, pt, vt, mt] {
            kaldir(t, &h).unwrap();
            assert!(!durum(t, &h).kurulu);
        }
        assert!(!xinput_yukleyici_gerekli(&h.bin_dir, &h.mods_dir));
        assert!(!h.bin_dir.join("dxgi.dll").exists());
        assert!(!h.bin_dir.join("vise_core.dll").exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn port_hedefleri_taninir() {
        let mut a = Ayar::default();
        a.port = Port::Ozel;
        a.ozel_exe = Some(PathBuf::from(r"C:\Portlar\Darner\darner.exe"));
        let hd = hedef_bul(None, &a).unwrap();
        assert_eq!(hd.port_ad, "Darner");
        assert!(!hd.rampa_yukleyici);
        assert!(hd.mods_dir.ends_with(Path::new("darner").join("mods")));

        a.ozel_exe = Some(PathBuf::from(r"C:\Portlar\VIctory\victory.exe"));
        let hv = hedef_bul(None, &a).unwrap();
        assert_eq!(hv.port_ad, "VIctory");
        assert!(!hv.rampa_yukleyici);
        assert!(hv.mods_dir.ends_with(Path::new("victory").join("mods")));
    }

    #[test]
    fn mod_ac_kapa_ve_ayar_dosyasi() {
        let d = std::env::temp_dir().join(format!("rampa-modlar-toggle-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let h = ModHedef {
            bin_dir: d.join("bin"),
            mods_dir: d.join("mods"),
            port_ad: "Gimzzy".into(),
            rampa_yukleyici: true,
        };
        fs::create_dir_all(&h.bin_dir).unwrap();
        let vz = d.join("v.zip");
        sahte_zip(
            &vz,
            &[
                ("VISE/vise_core.dll", b"MZ_CORE"),
                ("VISE/vise.ini", b"enabled=1"),
                ("VISE/plugins/menu.asi", b"MZ_ASI"),
            ],
        );
        let vt = bul("vise").unwrap();
        kur(vt, &vz, &h, "v0.3.1").unwrap();
        assert!(xinput_yukleyici_gerekli(&h.bin_dir, &h.mods_dir));
        assert!(durum(vt, &h).ayar_dosyasi.is_some());
        assert!(!durum(vt, &h).pasif);

        // Geçici kapat -> .kapali olur, ortak yükleyici artık gerekmez
        ac_kapa(vt, &h, false).unwrap();
        assert!(durum(vt, &h).pasif);
        assert!(!h.bin_dir.join("vise_core.dll").exists());
        assert!(h.bin_dir.join("vise_core.dll.kapali").is_file());
        assert!(!xinput_yukleyici_gerekli(&h.bin_dir, &h.mods_dir));

        // Tekrar aç -> geri gelir
        ac_kapa(vt, &h, true).unwrap();
        assert!(!durum(vt, &h).pasif);
        assert!(h.bin_dir.join("vise_core.dll").is_file());
        assert!(xinput_yukleyici_gerekli(&h.bin_dir, &h.mods_dir));

        // Kapalıyken kaldır -> .kapali dosyaları da temizler
        ac_kapa(vt, &h, false).unwrap();
        kaldir(vt, &h).unwrap();
        assert!(!durum(vt, &h).kurulu);
        assert!(!h.bin_dir.join("vise_core.dll.kapali").exists());
        let _ = fs::remove_dir_all(&d);
    }
}
