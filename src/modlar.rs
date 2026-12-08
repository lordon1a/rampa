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
#[cfg(windows)]
use std::os::windows::process::CommandExt;

/// Modların kurulacağı hedef klasörler (larp, Gimzzy, Darner, VIctory veya özel port).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModHedef {
    pub bin_dir: PathBuf,
    pub mods_dir: PathBuf,
    /// Oyun klasörü (`game_scarlett_master.exe` klasörü — TrueKeys gibi doğrudan oyun klasörüne kurulan modlar için).
    pub oyun_dir: Option<PathBuf>,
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
            oyun_dir: p.oyun_dir(),
            port_ad: if p.gimzzy() {
                "Gimzzy".into()
            } else if p.sas_cnf() {
                "SAS-CNF".into()
            } else {
                "larp".into()
            },
            rampa_yukleyici: true,
        });
    }
    let exe = ayar.ozel_exe.as_ref()?;
    let bin_dir = exe.parent()?.to_path_buf();
    let oyun_dir = paket.and_then(|p| p.oyun_dir());
    let yol_lc = exe.to_string_lossy().to_ascii_lowercase();
    let local = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| bin_dir.clone());
    if yol_lc.contains("darner") {
        Some(ModHedef {
            bin_dir,
            mods_dir: local.join("darner").join("mods"),
            oyun_dir,
            port_ad: "Darner".into(),
            rampa_yukleyici: false,
        })
    } else if yol_lc.contains("victory") || yol_lc.contains("foxhound") || yol_lc.contains("ocean") {
        Some(ModHedef {
            bin_dir,
            mods_dir: local.join("victory").join("mods"),
            oyun_dir,
            port_ad: "VIctory".into(),
            rampa_yukleyici: false,
        })
    } else {
        Some(ModHedef {
            mods_dir: bin_dir.join("mods"),
            bin_dir,
            oyun_dir,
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
    OyunDir,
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
    ModTanim {
        id: "optiscaler",
        ad: "OptiScaler",
        yazar: "cdozdil / OptiScaler",
        repo: "optiscaler/OptiScaler",
        besleme_env: "RAMPA_MOD_OPTISCALER_BESLEME",
        lisans: "MIT",
        tus: "Insert",
        kategori: 3,
        renk_hex: "#4dffb8",
        yer: Yer::BinDir,
        aciklama_tr: "AMD, Intel ve NVIDIA kartlarda FSR 3.1/4, XeSS 2 ve DLSS arasında canlı geçiş + OptiFG ve Nukem kare üretimi (resmi OptiScaler).",
        aciklama_en: "Swap between FSR 3.1/4, XeSS 2 and DLSS live on AMD, Intel and NVIDIA + OptiFG & Nukem frame generation (official OptiScaler).",
        uyari_tr: "Insert ile açılır. RTX 40/50 kartlarda larp zaten yerleşik DLSS + FG sunar (OptiScaler gerekmez). bin\\dxgi.dll kullandığı için HelixSR FG ve Menyoo DX12 ile aynı anda kurulmaz.",
        uyari_en: "Opens with Insert. RTX 40/50 cards already have native DLSS + FG in larp (OptiScaler is not needed). Uses bin\\dxgi.dll so it cannot be installed alongside HelixSR FG or Menyoo DX12.",
    },
    ModTanim {
        id: "delusionfix",
        ad: "DelusionFix (VRAM & CPU)",
        yazar: "DelusionalWizard",
        repo: "DelusionalWizard/DelusionFix",
        besleme_env: "RAMPA_MOD_DELUSIONFIX_BESLEME",
        lisans: "GPL-3.0",
        tus: "8 GB+",
        kategori: 3,
        renk_hex: "#ffaa3b",
        yer: Yer::BinDir,
        aciklama_tr: "8 GB VRAM & CPU/takılma yaması, AMD RX 6000+ yükleme sonrası çökme (0x887A0006) ve hava durumu düzeltmesi, RTX 40/50 otomatik Skodar. Orijinal larp.exe otomatik yedeklenir.",
        aciklama_en: "8 GB VRAM & CPU/stutter fixes, AMD RX 6000+ post-load crash (0x887A0006) & weather fix, auto Skodar on RTX 40/50. Original larp.exe is backed up automatically.",
        uyari_tr: "Yalnız resmi larp / larp-amd paketi içindir (Gimzzy'ye dokunmaz). Kurulum/güncelleme sonrası ilk açılışta shader'lar bir kez yeniden derlenir; kaldırınca orijinal larp.exe geri gelir.",
        uyari_en: "Official larp / larp-amd package only (never touches Gimzzy). Shaders rebuild once on first launch after install/update; removing restores the original larp.exe.",
    },
    ModTanim {
        id: "worldsmith",
        ad: "World Smith Trainer",
        yazar: "worldsmithh",
        repo: "worldsmithh/WorldSmithTrainerVI",
        besleme_env: "RAMPA_MOD_WORLDSMITH_BESLEME",
        lisans: "GPL-3.0",
        tus: "F8",
        kategori: 1,
        renk_hex: "#3dd6a5",
        yer: Yer::ModsDir,
        aciklama_tr: "Oyun içi trainer: F8 ile açılan, o an ne yaptığına göre seçenek sunan menü (araç, hava, saat, para, ışınlanma…). Oyunun kendi komutlarını kullanır.",
        aciklama_en: "In-game trainer: an F8 menu that offers what fits the moment (vehicles, weather, time, money, teleport…). Built on the game's own commands.",
        uyari_tr: "F8 ile açılır (kolda RB + D-pad sol). mods klasöründen yüklenir; Türkçe Yama ve diğer modlarla çakışmaz. Ayarların ve kayıtlı yerlerin bütün başlatıcılarda ortak.",
        uyari_en: "Opens with F8 (pad: RB + D-pad left). Loaded from the mods folder; no conflict with the Turkish Patch or other mods. Your settings and saved places are shared by every launcher.",
    },
    ModTanim {
        id: "truekeys",
        ad: "TrueKeys (Doğal Klavye/Fare)",
        yazar: "FiveNine / Night6767",
        repo: "FiveNine/truekeys",
        besleme_env: "RAMPA_MOD_TRUEKEYS_BESLEME",
        lisans: "MIT",
        tus: "Shift+F10",
        kategori: 1,
        renk_hex: "#45e6ff",
        yer: Yer::OyunDir,
        aciklama_tr: "Sahte kol öykünmesi olmadan gerçek doğal klavye ve fare: 1:1 fare kamerası, araç/uçak, harita, silah çarkı, mini oyunlar ve tuş ataması.",
        aciklama_en: "Native keyboard and mouse straight into the game's controls (no fake controller): mouse camera, driving, planes, map, weapon wheel, minigames and key rebinding.",
        uyari_tr: "Oyun klasörüne kurulur (resmi larp'ta Shift+F10, Gimzzy V4'te Rampa anahtarıyla aç/kapa). Rampa çift simge koruması, Gimzzy fare kamerası, yaya G (PUSH) ve motor ön kaldırma (Sol Ctrl / Sol Shift) düzeltmelerini otomatik uygular.",
        uyari_en: "Installs into the game folder (Shift+F10 on official larp, Rampa toggle on Gimzzy V4). Rampa auto-applies double-prompt guard, Gimzzy mouse camera, on-foot G (PUSH) and motorbike wheelie (LCtrl / LShift) fixes.",
    },
    ModTanim {
        id: "xemfg",
        ad: "XeSS MFG Unlocker (2x–6x)",
        yazar: "dashdogy + Intel XeSS 3.0.2",
        repo: "dashdogy/MFG-Unlocker",
        besleme_env: "RAMPA_MOD_XEMFG_BESLEME",
        lisans: "MIT / Intel",
        tus: "End (Gimzzy: F7)",
        kategori: 3,
        renk_hex: "#00c8ff",
        yer: Yer::BinDir,
        aciklama_tr: "Intel XeSS 3.0.2 çoklu kare üretimini (2x–6x ve Dynamic) AMD, NVIDIA ve Intel kartlarda açar. FSR/DLSS titremesi olmadan daha akıcı 3x–6x kare üretimi.",
        aciklama_en: "Unlocks Intel XeSS 3.0.2 Multi-Frame Generation (2x–6x & Dynamic) on AMD, NVIDIA and Intel GPUs. Smooth 3x–6x frame generation without FSR/DLSS artifacts.",
        uyari_tr: "Menüsü End ile açılır (Gimzzy paketinde Gimzzy'nin seçtiği F7). Oyunda FSR 3.1/XeSS/DLSS upscaling açık, oyunun kendi FG'si kapalıyken End → XeMFG standalone → 2x–6x. Türkçe Yama ile uyumludur; OptiScaler veya HelixSR FG ile aynı anda çalışmaz.",
        uyari_en: "Its menu opens with End (F7 on Gimzzy, Gimzzy's own pick). Enable FSR 3.1/XeSS/DLSS upscaling with in-game FG off, then End → XeMFG standalone → 2x–6x. Compatible with the Turkish Patch; does not work alongside OptiScaler or HelixSR FG.",
    },
    ModTanim {
        id: "eziogg_xemfg",
        ad: "XeMFG + OptiScaler (eziogg)",
        yazar: "eziogg (OptiScaler + XeSS 3)",
        repo: "eziogg/XeMFG-on-larp",
        besleme_env: "RAMPA_MOD_EZIOGG_BESLEME",
        lisans: "Topluluk",
        tus: "Insert / F8",
        kategori: 3,
        renk_hex: "#7c5cff",
        yer: Yer::BinDir,
        aciklama_tr: "OptiScaler + XeSS 3 çoklu kare üretimi (2x–6x, 120 FPS odaklı) tek pakette hazır ayarlı. Insert OptiScaler, F8 MFG Unlocker menüsünü açar.",
        aciklama_en: "Pre-tuned OptiScaler + XeSS 3 multi-frame generation (2x–6x, 120 FPS tuned) bundle. Insert opens OptiScaler, F8 opens MFG Unlocker.",
        uyari_tr: "NVIDIA RTX 20/30/40/50 kartlar içindir (AMD kartlarda çökme yapabilir; AMD için standart OptiScaler veya HelixSR FG kullan). Oyunda kendi FG'ni kapat, Reflex Boost aç. Türkçe Yama ile uyumludur.",
        uyari_en: "For NVIDIA RTX 20/30/40/50 GPUs (may crash on AMD; use standard OptiScaler or HelixSR FG on AMD). Turn in-game FG off and Reflex Boost on. Compatible with the Turkish Patch.",
    },
    ModTanim {
        id: "streamline",
        ad: "NVIDIA Streamline SDK (FG Fix)",
        yazar: "NVIDIA",
        repo: "NVIDIA-RTX/Streamline",
        besleme_env: "RAMPA_SL_BESLEME",
        lisans: "MIT",
        tus: "Otomatik",
        kategori: 3,
        renk_hex: "#76b900",
        yer: Yer::BinDir,
        aciklama_tr: "larp'ta DLSS Frame Generation açıkken görüntü saf FPS'te kalıyorsa gerekli NVIDIA Streamline DLL'lerini (5 dosya) bin\\streamline\\ içine tek tıkla kurar.",
        aciklama_en: "Installs the 5 official NVIDIA Streamline DLLs into bin\\streamline\\ in one click — fixes DLSS Frame Generation staying stuck at base FPS in larp.",
        uyari_tr: "NVIDIA RTX 20/30/40/50 içindir (yaklaşık 270 MB indirir, içinden 5 resmi DLL alır). Türkçe Yama, TrueKeys ve MFG Unlocker ile uyumludur.",
        uyari_en: "For NVIDIA RTX 20/30/40/50 (~270 MB download, extracts 5 official DLLs). Compatible with the Turkish Patch, TrueKeys and MFG Unlocker.",
    },
    ModTanim {
        id: "dlss5",
        ad: "DLSS 5 Neural Rendering (Tek Tık)",
        yazar: "faisalkindi / DLSS5oneclick",
        repo: "faisalkindi/DLSS5oneclick",
        besleme_env: "RAMPA_MOD_DLSS5_BESLEME",
        lisans: "MIT",
        tus: "Insert",
        kategori: 3,
        renk_hex: "#a855f7",
        yer: Yer::BinDir,
        aciklama_tr: "Deneysel DLSS 5 Neural Rendering (OptiScaler + nvngx_dlssnr.dll) tek tıkla tam kurulum. Ölçekleyici üstüne nöral detay ve ışık katmanı ekler; Insert ile açılır.",
        aciklama_en: "Experimental DLSS 5 Neural Rendering (OptiScaler + nvngx_dlssnr.dll) full one-click setup. Adds a neural detail/lighting pass on top of the upscaler; opens with Insert.",
        uyari_tr: "nvngx_dlssnr.dll modelini kendisi indirip kurar (elle dosya aramak gerekmez). RTX 20–50, 12–16 GB+ VRAM önerilir. OptiScaler / HelixSR / eziogg / Menyoo DX12 ile aynı anda kurulmaz.",
        uyari_en: "Downloads and installs nvngx_dlssnr.dll automatically (no manual file hunt). RTX 20–50 with 12–16 GB+ VRAM recommended. Cannot run alongside OptiScaler / HelixSR / eziogg / Menyoo DX12.",
    },
];

pub const XESS_REPO: &str = "intel/xess";
pub const XESS_BESLEME_ENV: &str = "RAMPA_MOD_XESS_BESLEME";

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
    hedef_kok(t, h).join(format!(".rampa-mod-{}.json", t.id))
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
        Yer::OyunDir => h.oyun_dir.clone().unwrap_or_else(|| h.bin_dir.clone()),
    }
}

/// `bin` klasöründe Rampa'nın kurduğu XeSS MFG Unlocker kurulu ve aktif mi (`baslat.rs` okur).
pub fn xemfg_aktif(bin: &Path) -> bool {
    let iz_p = bin.join(".rampa-mod-xemfg.json");
    let Ok(m) = fs::read_to_string(&iz_p) else {
        return false;
    };
    let Ok(iz) = serde_json::from_str::<Iz>(&m) else {
        return false;
    };
    !iz.pasif
        && bin.join("mfg").join("MFGUnlocker.dll").is_file()
        && bin.join("mfg").join("RTXMFG-XeSS").join("libxess_fg.dll").is_file()
}

/// XeSS MFG Unlocker'ın menü tuşu, resmi larp / larp-amd paketinde: End (sanal tuş 35).
/// - MFG Unlocker'ın kendi varsayılanı Backspace (v1.7.3 `docs/menu.md`): larp'ın klavye düzeninde "cancel"
///   (larp-src `gameinput/mouse.rs` CLASSIC_PRESET).
/// - F7 larp'ın birinci şahıs tuşu (larp-src `modules/gameinput.rs` KEYS: `0x76 → menu::FIRST_PERSON`); F5 Kerosene /
///   Protagonist Swap, F6 ve F8 larp, F9 larp'ın performans paneli, F10 larp menüsü, Insert OptiScaler.
/// Gimzzy V4 menüyü kendisi F7'ye ayarlar (Gimzzy `larp-gpu/src/mfg_unlocker.rs` MENU_KEY); onun seçimine dokunulmaz.
pub const XEMFG_MENU_TUSU: u32 = 35;
/// Rampa v0.6.14–v0.6.17'nin XeMFG kurarken yazdığı tuş (F7): larp'ta birinci şahıs kamerasıyla çakışıyordu.
const XEMFG_ESKI_TUS: u32 = 118;

/// `RTX40MFG-UI.ini` metninde `ToggleKey`'i `tus` yapar; `[Overlay]` yoksa ekler. Diğer satırlar kalır.
fn mfg_ui_tus_yaz(metin: &str, tus: u32) -> String {
    let mut satir: Vec<String> = metin
        .lines()
        .filter(|l| !l.trim_start().split('=').next().unwrap_or("").trim().eq_ignore_ascii_case("ToggleKey"))
        .map(str::to_string)
        .collect();
    let overlay = match satir.iter().position(|l| l.trim().eq_ignore_ascii_case("[Overlay]")) {
        Some(i) => i,
        None => {
            satir.push("[Overlay]".into());
            satir.len() - 1
        }
    };
    satir.insert(overlay + 1, format!("ToggleKey={tus}"));
    let mut out = satir.join("\r\n");
    out.push_str("\r\n");
    out
}

/// `RTX40MFG-UI.ini`'deki `ToggleKey` (yoksa `None`).
fn mfg_ui_tus(metin: &str) -> Option<u32> {
    metin.lines().find_map(|l| {
        let (k, v) = l.split_once('=')?;
        k.trim().eq_ignore_ascii_case("ToggleKey").then(|| v.trim().parse().ok()).flatten()
    })
}

/// Resmi larp'ta Rampa'nın XeMFG'si: menü tuşu eski Rampa'nın yazdığı F7 ise (ya da hiç yoksa) End yapılır.
/// Oyuncunun menüden seçtiği başka bir tuş kalır. Gimzzy paketinde çağrılmaz (`baslat::larp`).
pub fn xemfg_menu_tusu_duzelt(bin: &Path) {
    if !xemfg_aktif(bin) {
        return;
    }
    let ini = bin.join("RTX40MFG-UI.ini");
    let metin = fs::read_to_string(&ini).unwrap_or_default();
    match mfg_ui_tus(&metin) {
        Some(t) if t != XEMFG_ESKI_TUS => {}
        _ => {
            let mut yeni = mfg_ui_tus_yaz(&metin, XEMFG_MENU_TUSU);
            if !yeni.to_ascii_lowercase().contains("firstlaunchmenushown") {
                yeni = yeni.replacen("[Overlay]\r\n", "[Overlay]\r\nFirstLaunchMenuShown=1\r\n", 1);
            }
            let _ = fs::write(&ini, yeni);
        }
    }
}

/// Dosya OptiScaler'ın DLL'i mi (sürüm bilgisindeki / metinlerindeki "OptiScaler" adı). Türkçe yamanın winmm.dll'i
/// sayılmaz. Büyük dosyayı her yenilemede okumamak için boyut + değişme zamanına göre önbelleklenir.
pub fn optiscaler_dll_mi(yol: &Path) -> bool {
    use std::collections::HashMap;
    use std::sync::Mutex;
    static ONBELLEK: Mutex<Option<HashMap<PathBuf, (u64, Option<std::time::SystemTime>, bool)>>> = Mutex::new(None);
    let Ok(md) = fs::metadata(yol) else { return false };
    if !md.is_file() {
        return false;
    }
    let anahtar = (md.len(), md.modified().ok());
    if let Ok(k) = ONBELLEK.lock() {
        if let Some(&(b, z, v)) = k.as_ref().and_then(|m| m.get(yol)) {
            if (b, z) == anahtar {
                return v;
            }
        }
    }
    let v = fs::read(yol).is_ok_and(|b| {
        let ara = |igne: &[u8]| b.windows(igne.len()).any(|w| w == igne);
        let genis: Vec<u8> = "OptiScaler".encode_utf16().flat_map(u16::to_le_bytes).collect();
        !ara(b"gta6-tr-yama") && (ara(b"OptiScaler") || ara(&genis))
    });
    if let Ok(mut k) = ONBELLEK.lock() {
        k.get_or_insert_with(HashMap::new).insert(yol.to_path_buf(), (anahtar.0, anahtar.1, v));
    }
    v
}

/// `bin`'de devrede bir OptiScaler var mı: Rampa'nın kurduğu (dxgi.dll, kapatılınca `.kapali` olur) ya da elle
/// kurulmuş (OptiScaler'ın girebildiği proxy adlarından birinde OptiScaler'ın kendi DLL'i).
pub fn optiscaler_aktif(bin: &Path) -> bool {
    if !bin.join("OptiScaler.ini").is_file() && !bin.join(".rampa-mod-optiscaler.json").is_file() {
        return false;
    }
    ["dxgi.dll", "winmm.dll", "version.dll", "dbghelp.dll", "winhttp.dll", "wininet.dll", "d3d12.dll"]
        .iter()
        .any(|ad| optiscaler_dll_mi(&bin.join(ad)))
}

/// MFG Unlocker v1.7.3: OptiScaler süreçteyken XeMFG standalone kapalı kalır (kaynak `xess/d3d12_host.cpp`
/// `optiscaler_host::Detected()` → "optiscaler"; `patcher.cpp` ConfigureXemfg) ve kendi menüsü OptiScaler'a bırakılır
/// (yalnız DLSS SR/DLAA/RR çalışırken görünür, kare üretimi OptiScaler'ın menüsünde: `optiscaler_host.h`, `docs/optiscaler.md`).
fn xemfg_optiscaler_uyarisi() -> String {
    t!(
        "OptiScaler kurulu: OptiScaler varken XeSS MFG Unlocker'ın XeMFG standalone'u çalışmaz ve kendi menüsü açılmaz (kare üretimi OptiScaler'ın Insert menüsüne geçer). XeMFG için OptiScaler'ı Modlar'dan kapat ya da kaldır.",
        "OptiScaler is installed: with OptiScaler present, XeSS MFG Unlocker's XeMFG standalone does not run and its own menu does not open (frame generation moves to OptiScaler's Insert menu). For XeMFG, turn OptiScaler off or remove it on the Mods page."
    )
    .into()
}

/// Oyun klasöründe TrueKeys kurulu ve aktif mi (çift simge koruması için `baslat.rs` okur).
pub fn truekeys_aktif(oyun_dir: &Path) -> bool {
    let orig = oyun_dir.join("amd_fidelityfx_loader_xbox_original.dll");
    let dll = oyun_dir.join("amd_fidelityfx_loader_xbox.dll");
    let kapali = pasif_yol(&dll);
    if !orig.is_file() || !dll.is_file() || kapali.is_file() {
        return false;
    }
    let iz_p = oyun_dir.join(".rampa-mod-truekeys.json");
    if let Ok(m) = fs::read_to_string(&iz_p) {
        if let Ok(iz) = serde_json::from_str::<Iz>(&m) {
            return !iz.pasif;
        }
    }
    oyun_dir.join("input_icons_truekeys.gfx").is_file() || oyun_dir.join("truekeys.ini").is_file()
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
        "optiscaler" => &["OptiScaler.ini", "fakenvapi.ini"],
        "truekeys" => &["truekeys.ini"],
        "xemfg" => &["RTXMFG-Universal.json", "RTX40MFG-UI.ini"],
        "eziogg_xemfg" => &["OptiScaler.ini", "RTXMFG-Universal.json", "RTX40MFG-UI.ini"],
        "dlss5" => &["OptiScaler.ini", "fakenvapi.ini"],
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
    if t.id == "truekeys" {
        let Some(oyun_dir) = h.oyun_dir.as_ref().filter(|d| d.join("game_scarlett_master.exe").is_file()) else {
            return ModDurum {
                kurulu: false,
                pasif: false,
                surum: String::new(),
                cakisma: t!(
                    "Oyun klasörü seçilmemiş: Oyna sayfasından game_scarlett_master.exe klasörünü seç.",
                    "Game folder is not set: pick the game_scarlett_master.exe folder on the Play page."
                ),
                ayar_dosyasi: None,
            };
        };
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
        // Rampa dışında elle kurulmuş TrueKeys de tanınır
        if oyun_dir.join("amd_fidelityfx_loader_xbox_original.dll").is_file()
            && (oyun_dir.join("input_icons_truekeys.gfx").is_file() || oyun_dir.join("truekeys.ini").is_file())
        {
            let pasif = pasif_yol(&oyun_dir.join("amd_fidelityfx_loader_xbox.dll")).is_file();
            return ModDurum {
                kurulu: true,
                pasif,
                surum: t!("elle", "manual"),
                cakisma: String::new(),
                ayar_dosyasi: ayar_dosyasi(t, h),
            };
        }
        return ModDurum::default();
    }
    if t.id == "streamline" {
        let iz = iz_yolu(t, h);
        let kapali_dir = h.bin_dir.join("streamline.kapali");
        if let Ok(m) = fs::read_to_string(&iz) {
            if let Ok(k) = serde_json::from_str::<Iz>(&m) {
                let kurulu = crate::mfg::streamline_var(&h.bin_dir) || kapali_dir.is_dir();
                if kurulu {
                    return ModDurum {
                        kurulu: true,
                        pasif: k.pasif || (!crate::mfg::streamline_var(&h.bin_dir) && kapali_dir.is_dir()),
                        surum: k.surum,
                        cakisma: String::new(),
                        ayar_dosyasi: None,
                    };
                }
            }
        }
        if crate::mfg::streamline_var(&h.bin_dir) {
            return ModDurum {
                kurulu: true,
                pasif: false,
                surum: t!("kurulu", "installed"),
                cakisma: String::new(),
                ayar_dosyasi: None,
            };
        }
        return ModDurum::default();
    }
    let iz = iz_yolu(t, h);
    if let Ok(m) = fs::read_to_string(&iz) {
        if let Ok(k) = serde_json::from_str::<Iz>(&m) {
            // Kurulu kartta uyarı (düğmeyi kilitlemez): XeMFG ile OptiScaler birlikte devredeyse XeMFG çalışmaz
            let cakisma = if !k.pasif
                && ((t.id == "xemfg" && optiscaler_aktif(&h.bin_dir)) || (t.id == "optiscaler" && xemfg_aktif(&h.bin_dir)))
            {
                xemfg_optiscaler_uyarisi()
            } else {
                String::new()
            };
            return ModDurum {
                kurulu: true,
                pasif: k.pasif,
                surum: k.surum,
                cakisma,
                ayar_dosyasi: ayar_dosyasi(t, h),
            };
        }
    }
    let mut cakisma = String::new();
    if t.id == "delusionfix" && h.port_ad != "larp" {
        cakisma = t!(
            "DelusionFix yalnız resmi larp paketi içindir; Gimzzy veya özel portun üstüne kurulmaz.",
            "DelusionFix is for the official larp package only; it will not overwrite Gimzzy or custom ports."
        );
    } else if t.id == "xemfg" && crate::helix::durum(&h.bin_dir).kurulu {
        cakisma = t!(
            "HelixSR FG kurulu: XeSS MFG Unlocker ile aynı anda çalışmaz. Önce HelixSR FG'yi kaldır.",
            "HelixSR FG is installed: it cannot run alongside XeSS MFG Unlocker. Remove HelixSR FG first."
        );
    } else if t.id == "xemfg" && optiscaler_aktif(&h.bin_dir) {
        cakisma = xemfg_optiscaler_uyarisi();
    } else if matches!(t.id, "optiscaler" | "eziogg_xemfg" | "dlss5") && xemfg_aktif(&h.bin_dir) {
        cakisma = t!(
            "XeSS MFG Unlocker kurulu: ikisi aynı anda çalışmaz. Önce XeSS MFG Unlocker'ı kapat ya da kaldır.",
            "XeSS MFG Unlocker is installed: the two cannot run together. Turn XeSS MFG Unlocker off or remove it first."
        );
    } else if matches!(t.id, "menyoo" | "optiscaler" | "eziogg_xemfg" | "dlss5") {
        if crate::helix::durum(&h.bin_dir).kurulu {
            cakisma = t!(
                "HelixSR FG kurulu (aynı dxgi.dll slotunu kullanır). Önce HelixSR FG'yi kaldır.",
                "HelixSR FG is installed (uses the same dxgi.dll slot). Remove HelixSR FG first."
            );
        } else if h.bin_dir.join("dxgi.dll").exists() {
            cakisma = if h.port_ad == "SAS-CNF" && h.bin_dir.join("menyooStuff").is_dir() {
                if t.id == "menyoo" {
                    t!(
                        "SAS-CNF paketi Menyoo DX12 (bin\\dxgi.dll) ile yerleşik gelir; ayrıca kurmana gerek yok.",
                        "SAS-CNF already includes Menyoo DX12 (bin\\dxgi.dll); no need to install it again."
                    )
                } else {
                    t!(
                        "SAS-CNF yerleşik Menyoo DX12 (bin\\dxgi.dll) içerir. OptiScaler için önce SAS-CNF'ten Menyoo'yu kapat.",
                        "SAS-CNF bundles Menyoo DX12 (bin\\dxgi.dll). Disable Menyoo in SAS-CNF before installing OptiScaler."
                    )
                }
            } else {
                t!(
                    "bin klasöründe başka bir modun dxgi.dll'i var (Menyoo / OptiScaler / ReShade). Önce onu kaldır.",
                    "Another mod's dxgi.dll is in bin (Menyoo / OptiScaler / ReShade). Remove it first."
                )
            };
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

fn klasor_kopyala(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for e in fs::read_dir(src)? {
        let e = e?;
        let sp = e.path();
        let dp = dst.join(e.file_name());
        if sp.is_dir() {
            klasor_kopyala(&sp, &dp)?;
        } else {
            fs::copy(&sp, &dp)?;
        }
    }
    Ok(())
}

fn delusionfix_yedek_dir(bin: &Path) -> PathBuf {
    bin.join(".rampa-delusionfix-yedek")
}

fn delusionfix_pasif_dir(bin: &Path) -> PathBuf {
    bin.join(".rampa-delusionfix-pasif")
}

/// Kurulu modu kaldırmadan geçici kapatıp açar (`.dll`/`.asi` ↔ `.kapali`, DelusionFix'te `larp.exe` yedek/pasif takası).
pub fn ac_kapa(t: &ModTanim, h: &ModHedef, acik: bool) -> Result<(), String> {
    let iz_p = iz_yolu(t, h);
    if t.id == "truekeys" {
        let Some(oyun_dir) = h.oyun_dir.as_ref() else {
            return Err(t!("Oyun klasörü seçilmemiş.", "Game folder is not set."));
        };
        let dll = oyun_dir.join("amd_fidelityfx_loader_xbox.dll");
        let orig = oyun_dir.join("amd_fidelityfx_loader_xbox_original.dll");
        let kapali = pasif_yol(&dll);
        let mut iz = fs::read_to_string(&iz_p)
            .ok()
            .and_then(|m| serde_json::from_str::<Iz>(&m).ok())
            .unwrap_or_else(|| Iz {
                surum: t!("elle", "manual"),
                dosyalar: vec!["amd_fidelityfx_loader_xbox.dll".into(), "input_icons_truekeys.gfx".into()],
                pasif: kapali.is_file(),
            });
        if acik && (iz.pasif || kapali.is_file()) {
            if !kapali.is_file() {
                return Err(t!("TrueKeys pasif kopyası bulunamadı; kaldırıp yeniden kur.", "Disabled TrueKeys copy missing; remove and reinstall."));
            }
            let _ = fs::remove_file(&dll);
            fs::rename(&kapali, &dll)
                .map_err(|e| t!("Etkinleştirilemedi (oyun açık olabilir): {e}", "Could not enable (game may be running): {e}"))?;
        } else if !acik && !iz.pasif {
            if !orig.is_file() {
                return Err(t!("Orijinal amd_fidelityfx_loader_xbox_original.dll bulunamadı.", "Original amd_fidelityfx_loader_xbox_original.dll not found."));
            }
            let _ = fs::remove_file(&kapali);
            fs::rename(&dll, &kapali)
                .map_err(|e| t!("Kapatılamadı (oyun açık olabilir): {e}", "Could not disable (game may be running): {e}"))?;
            fs::copy(&orig, &dll)
                .map_err(|e| t!("Orijinal DLL geri yazılamadı: {e}", "Could not restore original DLL: {e}"))?;
        }
        iz.pasif = !acik;
        let json = serde_json::to_string_pretty(&iz).map_err(|e| e.to_string())?;
        fs::write(&iz_p, json).map_err(|e| e.to_string())?;
        return Ok(());
    }
    let m = fs::read_to_string(&iz_p)
        .map_err(|_| t!("Mod kurulu görünmüyor.", "Mod does not appear to be installed."))?;
    let mut iz: Iz = serde_json::from_str(&m).map_err(|e| e.to_string())?;
    let kok = hedef_kok(t, h);
    if t.id == "streamline" {
        let sl = h.bin_dir.join("streamline");
        let kapali = h.bin_dir.join("streamline.kapali");
        if acik && !sl.exists() && kapali.is_dir() {
            fs::rename(&kapali, &sl).map_err(|e| t!("Etkinleştirilemedi (oyun açık olabilir): {e}", "Could not enable (game may be running): {e}"))?;
        } else if !acik && sl.is_dir() {
            let _ = fs::remove_dir_all(&kapali);
            fs::rename(&sl, &kapali).map_err(|e| t!("Kapatılamadı (oyun açık olabilir): {e}", "Could not disable (game may be running): {e}"))?;
        }
        iz.pasif = !acik;
        let _ = fs::write(&iz_p, serde_json::to_string_pretty(&iz).unwrap_or_default());
        return Ok(());
    }
    if t.id == "delusionfix" {
        let yedek = delusionfix_yedek_dir(&kok);
        let pasif = delusionfix_pasif_dir(&kok);
        if acik && iz.pasif {
            let p_exe = pasif.join("larp.exe");
            if !p_exe.is_file() {
                return Err(t!("DelusionFix pasif kopyası bulunamadı; kaldırıp yeniden kur.", "Disabled DelusionFix copy missing; remove and reinstall."));
            }
            let _ = fs::remove_file(kok.join("larp.exe"));
            fs::rename(&p_exe, kok.join("larp.exe"))
                .or_else(|_| fs::copy(&p_exe, kok.join("larp.exe")).map(|_| ()))
                .map_err(|e| t!("Etkinleştirilemedi (oyun açık olabilir): {e}", "Could not enable (game may be running): {e}"))?;
            let p_sr = pasif.join("shader-replace");
            if p_sr.is_dir() {
                let _ = fs::remove_dir_all(kok.join("shader-replace"));
                klasor_kopyala(&p_sr, &kok.join("shader-replace"))
                    .map_err(|e| t!("shader-replace geri alınamadı: {e}", "Could not restore shader-replace: {e}"))?;
            }
            let _ = fs::remove_dir_all(&pasif);
        } else if !acik && !iz.pasif {
            let y_exe = yedek.join("larp.exe");
            if !y_exe.is_file() {
                return Err(t!("Orijinal larp.exe yedeği bulunamadı.", "Original larp.exe backup not found."));
            }
            let _ = fs::remove_dir_all(&pasif);
            fs::create_dir_all(&pasif).map_err(|e| e.to_string())?;
            fs::rename(kok.join("larp.exe"), pasif.join("larp.exe"))
                .map_err(|e| t!("Kapatılamadı (oyun açık olabilir): {e}", "Could not disable (game may be running): {e}"))?;
            if kok.join("shader-replace").is_dir() {
                let _ = klasor_kopyala(&kok.join("shader-replace"), &pasif.join("shader-replace"));
                let _ = fs::remove_dir_all(kok.join("shader-replace"));
            }
            fs::copy(&y_exe, kok.join("larp.exe"))
                .map_err(|e| t!("Orijinal larp.exe geri yazılamadı: {e}", "Could not restore original larp.exe: {e}"))?;
            if yedek.join("shader-replace").is_dir() {
                let _ = klasor_kopyala(&yedek.join("shader-replace"), &kok.join("shader-replace"));
            }
        }
        iz.pasif = !acik;
        let json = serde_json::to_string_pretty(&iz).map_err(|e| e.to_string())?;
        fs::write(&iz_p, json).map_err(|e| e.to_string())?;
        return Ok(());
    }
    if acik && matches!(t.id, "menyoo" | "optiscaler" | "eziogg_xemfg" | "dlss5") && (crate::helix::durum(&h.bin_dir).kurulu || h.bin_dir.join("dxgi.dll").exists()) && iz.pasif {
        return Err(t!(
            "bin klasöründe başka bir dxgi.dll (ör. HelixSR FG, Menyoo veya OptiScaler) var. Önce onu kaldır.",
            "Another dxgi.dll (e.g. HelixSR FG, Menyoo or OptiScaler) is in bin. Remove it first."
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

/// Yeni larp paketine geçerken (tek tık indirme, Paket değiştir) modlar eskisinde kalmasın. `hepsi`: `mods\`'taki
/// her şey (Rampa'nın kurduğu modlar ve kullanıcının elle koyduğu DLL'ler, izleriyle) kopyalanır; değilse yalnız
/// Rampa'nın kurduğu modlar (izlerindeki dosyalar). `bin\`'e kurulan Menyoo/VISE iki durumda da izden gelir.
/// Yenisinde aynı adla duran dosyaya dokunulmaz; eskisi yerinde kalır. larp.exe'yi değiştiren OptiScaler ve
/// DelusionFix taşınmaz (o larp sürümüne özel). Döner: taşınanların adları.
pub fn pakete_tasi(eski: &Paket, yeni: &Paket, hepsi: bool) -> Vec<String> {
    let mut v = Vec::new();
    if eski.dir == yeni.dir {
        return v;
    }
    let (em, ym) = (eski.dir.join("mods"), yeni.dir.join("mods"));
    if hepsi {
        if em.is_dir() && eksikleri_kopyala(&em, &ym).unwrap_or(0) > 0 {
            let adlar: Vec<String> = KATALOG
                .iter()
                .filter(|t| t.yer == Yer::ModsDir && em.join(format!(".rampa-mod-{}.json", t.id)).is_file())
                .map(|t| t.ad.to_string())
                .collect();
            if adlar.is_empty() {
                v.push(t!("mods klasörü", "mods folder"));
            } else {
                v.extend(adlar);
            }
        }
    } else {
        for t in KATALOG.iter().filter(|t| t.yer == Yer::ModsDir) {
            if iz_tasi(t.id, &em, &ym) {
                v.push(t.ad.to_string());
            }
        }
    }
    let (eb, yb) = (eski.dir.join("bin"), yeni.dir.join("bin"));
    for t in KATALOG.iter().filter(|t| matches!(t.id, "menyoo" | "vise")) {
        if iz_tasi(t.id, &eb, &yb) {
            v.push(t.ad.to_string());
        }
    }
    v
}

/// Bir modu izindeki dosyalarla `ek` kökünden `yk` köküne kopyalar (kapalıysa `.kapali` adıyla). Yenisinde
/// iz ya da dosyalardan biri zaten varsa hiç dokunmaz (yarım kurulum olmasın). Döner: taşındıysa true.
fn iz_tasi(id: &str, ek: &Path, yk: &Path) -> bool {
    let (ei, yi) = (ek.join(format!(".rampa-mod-{id}.json")), yk.join(format!(".rampa-mod-{id}.json")));
    let Some(iz) = fs::read_to_string(&ei).ok().and_then(|m| serde_json::from_str::<Iz>(&m).ok()) else { return false };
    if yi.exists() || ek == yk {
        return false;
    }
    let mut cift: Vec<(PathBuf, PathBuf)> = Vec::new();
    for rel in &iz.dosyalar {
        let Some(rel) = guvenli_yol(rel) else { continue };
        let a = ek.join(&rel);
        if let Some(k) = [a.clone(), pasif_yol(&a)].into_iter().find(|p| p.is_file()) {
            let ad = k.strip_prefix(ek).map(Path::to_path_buf).unwrap_or_else(|_| PathBuf::from(&rel));
            cift.push((k, yk.join(ad)));
        }
    }
    if cift.is_empty() || cift.iter().any(|(_, h)| h.exists()) {
        return false;
    }
    let tamam = cift.iter().all(|(k, h)| h.parent().is_some_and(|u| fs::create_dir_all(u).is_ok()) && fs::copy(k, h).is_ok());
    if tamam && fs::copy(&ei, &yi).is_ok() {
        return true;
    }
    for (_, h) in &cift {
        let _ = fs::remove_file(h);
    }
    false
}

/// `kaynak` ağacındaki dosyaları `hedef`'te yoksa kopyalar. Döner: kopyalanan dosya sayısı.
fn eksikleri_kopyala(kaynak: &Path, hedef: &Path) -> std::io::Result<usize> {
    let mut n = 0;
    fs::create_dir_all(hedef)?;
    for e in fs::read_dir(kaynak)?.flatten() {
        let h = hedef.join(e.file_name());
        let t = e.file_type()?;
        if t.is_dir() {
            n += eksikleri_kopyala(&e.path(), &h)?;
        } else if t.is_file() && !h.exists() {
            fs::copy(e.path(), &h)?;
            n += 1;
        }
    }
    Ok(n)
}

/// Bir mod arka planda kendiliğinden güncellenebilir mi:
/// kurulu + aktif (pasif değil) + çakışmasız + gerçekten daha yeni sürüm var + `delusionfix` değil
/// (`delusionfix` larp.exe değiştirip shader yeniden derlettiği için kullanıcı isteğiyle güncellenir).
pub fn oto_guncellenir_mi(t: &ModTanim, d: &ModDurum, son_tag: &str) -> bool {
    if !d.kurulu || d.pasif || !d.cakisma.is_empty() || d.surum.is_empty() || son_tag.is_empty() {
        return false;
    }
    if t.id == "delusionfix" {
        return false;
    }
    crate::indir::yeni_mi(son_tag, &d.surum)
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
        // yeni sürümlerde worldsmith-<tarih>.zip; eskilerde yalnız worldsmith.dll
        "worldsmith" => s
            .assets
            .iter()
            .find(|v| {
                let n = v.name.to_ascii_lowercase();
                n.ends_with(".zip") && n.starts_with("worldsmith")
            })
            .or_else(|| s.assets.iter().find(|v| v.name.eq_ignore_ascii_case("worldsmith.dll"))),
        "menyoo" => s.assets.iter().find(|v| {
            let n = v.name.to_ascii_lowercase();
            n.ends_with(".zip") && n.contains("windows-x64")
        }),
        "vise" => s.assets.iter().find(|v| {
            let n = v.name.to_ascii_lowercase();
            n.ends_with(".zip") && n.contains("runner-bundle") && n.contains("windows-x64")
        }),
        "optiscaler" => s.assets.iter().find(|v| {
            let n = v.name.to_ascii_lowercase();
            (n.ends_with(".7z") || n.ends_with(".zip")) && n.contains("optiscaler")
        }),
        "delusionfix" => s
            .assets
            .iter()
            .find(|v| v.name.eq_ignore_ascii_case("DelusionFix8GB.zip"))
            .or_else(|| s.assets.iter().find(|v| v.name.eq_ignore_ascii_case("DelusionFix.zip")))
            .or_else(|| {
                s.assets.iter().find(|v| {
                    let n = v.name.to_ascii_lowercase();
                    n.ends_with(".zip") && n.contains("delusionfix")
                })
            }),
        "truekeys" => s
            .assets
            .iter()
            .find(|v| {
                let n = v.name.to_ascii_lowercase();
                n.ends_with(".zip") && n.contains("truekeys") && n.contains("windows")
            })
            .or_else(|| {
                s.assets.iter().find(|v| {
                    let n = v.name.to_ascii_lowercase();
                    n.ends_with(".zip") && n.contains("truekeys")
                })
            })
            .or_else(|| {
                s.assets.iter().find(|v| {
                    let n = v.name.to_ascii_lowercase();
                    n.ends_with(".exe") && n.contains("truekeys")
                })
            }),
        "xemfg" => s.assets.iter().find(|v| {
            let n = v.name.to_ascii_lowercase();
            n.starts_with("mfgunlocker") && n.ends_with(".zip")
        }),
        "eziogg_xemfg" => s.assets.iter().find(|v| {
            let n = v.name.to_ascii_lowercase();
            n.ends_with(".7z") || n.ends_with(".zip")
        }),
        "dlss5" => s.assets.iter().find(|v| {
            let n = v.name.to_ascii_lowercase();
            n.ends_with(".exe") && n.contains("dlss5oneclick")
        }),
        "streamline" => crate::mfg::sl_varlik(s),
        _ => s.assets.iter().find(|v| v.name.to_ascii_lowercase().ends_with(".zip")),
    }
}

/// Intel XeSS SDK GitHub sürümünden (`intel/xess`) `XeSS_SDK_*.zip` varlığını seçer.
pub fn xess_varlik<'a>(s: &'a Surum) -> Option<&'a Varlik> {
    s.assets.iter().find(|v| {
        let n = v.name.to_ascii_lowercase();
        n.ends_with(".zip") && n.contains("xess")
    })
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
        "worldsmith" => {
            // zip'te worldsmith/worldsmith.dll + Install.cmd ve CNF yükleyicisi: yalnız DLL (larp mods'tan yükler)
            let lc = norm.to_ascii_lowercase();
            (lc == "worldsmith.dll" || lc.ends_with("/worldsmith.dll")).then(|| "worldsmith.dll".to_string())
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
        "optiscaler" => {
            let r = guvenli_yol(&norm)?;
            // Yalnız kök seviyedeki DX12 OptiScaler DLL ve ini dosyaları (D3D12_Optiscaler/ ve *_vk.dll atlanır)
            if r.contains('/') {
                return None;
            }
            let lc = r.to_ascii_lowercase();
            if lc == "optiscaler.dll" {
                Some("dxgi.dll".into())
            } else if matches!(
                lc.as_str(),
                "optiscaler.ini"
                    | "fakenvapi.ini"
                    | "amd_fidelityfx_dx12.dll"
                    | "amd_fidelityfx_framegeneration_dx12.dll"
                    | "amd_fidelityfx_upscaler_dx12.dll"
                    | "dlssg_to_fsr3_amd_is_better.dll"
                    | "fakenvapi.dll"
                    | "libxell.dll"
                    | "libxess.dll"
                    | "libxess_fg.dll"
            ) {
                Some(r)
            } else {
                None
            }
        }
        "delusionfix" => {
            // Yalnız bin/larp.exe ve bin/shader-replace/* (options.ini, bindings.ini, SDL3, D3D12, saves, cache korunur)
            let rel = norm.strip_prefix("bin/")?;
            let r = guvenli_yol(rel)?;
            if r.eq_ignore_ascii_case("larp.exe") || r.starts_with("shader-replace/") {
                Some(r)
            } else {
                None
            }
        }
        "eziogg_xemfg" => {
            let rel = norm.strip_prefix("bin/")?;
            guvenli_yol(rel)
        }
        "dlss5" => {
            let r = guvenli_yol(&norm)?;
            let lc = r.to_ascii_lowercase();
            // D3D12_OptiScaler/ ve Vulkan DLL'lerini atla (larp'ın D3D12Core'una dokunmaz)
            if lc.contains("d3d12_optiscaler/") || lc.ends_with("_vk.dll") || lc.ends_with(".bat") || lc.ends_with(".sh") || lc.ends_with(".md") {
                return None;
            }
            if let Some(pos) = lc.find("optiscaler/") {
                let alt = &r[pos..];
                return guvenli_yol(alt);
            }
            let dosya = r.rsplit('/').next().unwrap_or(&r);
            let dlc = dosya.to_ascii_lowercase();
            if dlc == "optiscaler.dll" {
                Some("dxgi.dll".into())
            } else if matches!(
                dlc.as_str(),
                "optiscaler.ini"
                    | "fakenvapi.ini"
                    | "fakenvapi.dll"
                    | "nvngx.dll_dlssnr.dll"
                    | "f5low.dll"
                    | "amd_fidelityfx_dx12.dll"
                    | "amd_fidelityfx_framegeneration_dx12.dll"
                    | "amd_fidelityfx_upscaler_dx12.dll"
                    | "dlssg_to_fsr3_amd_is_better.dll"
                    | "libxell.dll"
                    | "libxess.dll"
                    | "libxess_fg.dll"
            ) {
                Some(dosya.to_string())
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
    lc.ends_with("menyooconfig.ini")
        || lc == "vise.ini"
        || lc == "protagonist-swap.ini"
        || lc == "optiscaler.ini"
        || lc == "fakenvapi.ini"
        || lc == "rtx40mfg-ui.ini"
        || lc == "rtxmfg-universal.json"
}

/// OptiScaler.ini'de larp uyumlu güvenli ön-ayarlar (Agility SDK'ya dokunmaz, Insert menüsü açık).
const OPTISCALER_INI: &[(&str, &str, &str)] = &[
    ("Inputs", "EnableFfxInputs", "true"),
    ("Inputs", "EnableHotSwapping", "true"),
    ("FSR", "FsrAgilitySDKUpgrade", "false"),
    ("Spoofing", "Dxgi", "false"),
    ("Menu", "OverlayMenu", "true"),
];

/// TrueKeys `truekeys.ini` uyumluluk düzeltmeleri (resmi larp, larp-amd, SAS-CNF, Gimzzy ortak):
/// 1) `[foot]`: stok dosyada `G` yalnızca `[aim : -]` içinde `tap:` ile bağlı olduğu için yaya `[G] PUSH` /
///    bağlam etkileşimleri çalışmaz → `[foot]` altına `G` (ve `H`) eklenir, `[aim : -]` içindeki `tap:` kaldırılır.
/// 2) `[motorbike : vehicle]` ve `[bicycle : vehicle]`: stok dosyada eğilme yalnız Numpad 8/5'tedir; TKL/dizüstü
///    ve klasik GTA klavye düzeni için ok tuşlarına (radyo/radar) dokunmadan `LCtrl = pad:LS_DOWN` (ön kaldırma) ve
///    `LShift = pad:LS_UP` (öne eğilme) eklenir. Kullanıcının kendi tanımladığı satırlar korunur; idempotenttir.
pub fn truekeys_ini_duzenle(metin: &str) -> String {
    let nl = if metin.contains("\r\n") { "\r\n" } else { "\n" };
    let mut satir: Vec<String> = metin.lines().map(str::to_string).collect();
    let mut degisti = false;

    fn bolum_aralik(satir: &[String], baslik: &str) -> Option<(usize, usize)> {
        let bas = satir.iter().position(|s| s.trim().eq_ignore_ascii_case(baslik))?;
        let son = satir
            .iter()
            .enumerate()
            .skip(bas + 1)
            .find(|(_, s)| s.trim_start().starts_with('['))
            .map_or(satir.len(), |(i, _)| i);
        Some((bas, son))
    }

    fn tus_satiri(satir: &[String], bas: usize, son: usize, tus: &str) -> Option<usize> {
        (bas + 1..son).find(|&i| {
            let t = satir[i].trim_start();
            !t.starts_with('#')
                && !t.starts_with(';')
                && t.split_once('=')
                    .is_some_and(|(k, _)| k.trim().eq_ignore_ascii_case(tus))
        })
    }

    fn ekle_konum(satir: &[String], bas: usize, son: usize) -> usize {
        let mut p = son;
        while p > bas + 1 && satir[p - 1].trim().is_empty() {
            p -= 1;
        }
        p
    }

    // 1. [foot]: yaya G (PUSH / etkileşim) ve H (olumsuz etkileşim)
    if let Some((bas, mut son)) = bolum_aralik(&satir, "[foot]") {
        let mut p = ekle_konum(&satir, bas, son);
        if tus_satiri(&satir, bas, son, "G").is_none() {
            satir.insert(
                p,
                "G = INTERACT_POS INTERACT_LOCKON_POS CONTEXT_SECONDARY CONTEXT_A CONTEXT_ACTION".into(),
            );
            p += 1;
            son += 1;
            degisti = true;
        }
        if tus_satiri(&satir, bas, son, "H").is_none() {
            satir.insert(p, "H = INTERACT_NEG INTERACT_LOCKON_NEG".into());
            degisti = true;
        }
    }

    // 2. [aim : -]: stok `tap:` kaldırılır ki nişan alırken de G basılı tutulabilsin
    if let Some((bas, son)) = bolum_aralik(&satir, "[aim : -]") {
        if let Some(i) = tus_satiri(&satir, bas, son, "G") {
            let kod = satir[i].split('#').next().unwrap_or("");
            if let Some((_, v)) = kod.split_once('=') {
                if v.trim().starts_with("tap:INTERACT_LOCKON_POS") {
                    satir[i] =
                        "G = INTERACT_LOCKON_POS INTERACT_POS CONTEXT_SECONDARY CONTEXT_A      # greet / positive reply & hold interact"
                            .into();
                    degisti = true;
                }
            }
        }
    }

    // 3. [motorbike : vehicle] ve [bicycle : vehicle]: LCtrl (ön kaldırma) ve LShift (öne eğilme)
    for bolum in ["[motorbike : vehicle]", "[bicycle : vehicle]"] {
        if let Some((bas, mut son)) = bolum_aralik(&satir, bolum) {
            let mut p = ekle_konum(&satir, bas, son);
            if tus_satiri(&satir, bas, son, "LCtrl").is_none() {
                satir.insert(p, "LCtrl = pad:LS_DOWN".into());
                p += 1;
                son += 1;
                degisti = true;
            }
            if tus_satiri(&satir, bas, son, "LShift").is_none() {
                satir.insert(p, "LShift = pad:LS_UP".into());
                degisti = true;
            }
        }
    }

    if !degisti {
        return metin.to_string();
    }
    let mut out = satir.join(nl);
    if metin.ends_with('\n') {
        out.push_str(nl);
    }
    out
}

/// Oyun klasöründeki `truekeys.ini` dosyasına Rampa uyumluluk düzeltmelerini uygular (yalnız gerekliyse yazar).
pub fn truekeys_ini_hazirla(oyun_dir: &Path) {
    let yol = oyun_dir.join("truekeys.ini");
    let Ok(mevcut) = fs::read_to_string(&yol) else { return };
    let yeni = truekeys_ini_duzenle(&mevcut);
    if yeni != mevcut {
        let _ = fs::write(&yol, yeni);
    }
}

fn optiscaler_ini_duzenle(metin: &str) -> String {
    let nl = if metin.contains("\r\n") { "\r\n" } else { "\n" };
    let mut satir: Vec<String> = metin.lines().map(str::to_string).collect();
    for (bolum, k, v) in OPTISCALER_INI {
        let bas = satir
            .iter()
            .position(|s| s.trim().eq_ignore_ascii_case(&format!("[{bolum}]")));
        let Some(bas) = bas else {
            satir.push(format!("[{bolum}]"));
            satir.push(format!("{k}={v}"));
            continue;
        };
        let son = satir
            .iter()
            .enumerate()
            .skip(bas + 1)
            .find(|(_, s)| s.trim_start().starts_with('['))
            .map_or(satir.len(), |(i, _)| i);
        let var = (bas + 1..son).find(|&i| {
            let t = satir[i].trim();
            !t.starts_with(';')
                && t.split_once('=')
                    .is_some_and(|(a, _)| a.trim().eq_ignore_ascii_case(k))
        });
        match var {
            Some(i) => satir[i] = format!("{k}={v}"),
            None => satir.insert(son, format!("{k}={v}")),
        }
    }
    let mut out = satir.join(nl);
    out.push_str(nl);
    out
}

fn dosya_geciciye_yaz(
    t: &ModTanim,
    gecici: &Path,
    rel: String,
    b: Vec<u8>,
    dosyalar: &mut Vec<String>,
    mz_goruldu: &mut bool,
) -> Result<(), String> {
    let dst = gecici.join(&rel);
    if let Some(u) = dst.parent() {
        fs::create_dir_all(u)
            .map_err(|e| t!("Yazılamadı: {e}", "Could not write: {e}"))?;
    }
    let lc = rel.to_ascii_lowercase();
    let pe = lc.ends_with(".dll") || lc.ends_with(".asi") || lc.ends_with(".exe");
    if pe && (b.len() < 2 || &b[..2] != b"MZ") {
        return Err(t!(
            "{} geçerli bir Windows çalıştırılabilir/DLL dosyası değil.",
            "{} is not a valid Windows executable/DLL file.",
            rel
        ));
    }
    if pe {
        *mz_goruldu = true;
    }
    if matches!(t.id, "optiscaler" | "dlss5") && lc == "optiscaler.ini" {
        let s = String::from_utf8_lossy(&b);
        let duzenli = optiscaler_ini_duzenle(&s);
        fs::write(&dst, duzenli).map_err(|e| t!("Yazılamadı: {e}", "Could not write: {e}"))?;
    } else {
        fs::write(&dst, &b).map_err(|e| t!("Yazılamadı: {e}", "Could not write: {e}"))?;
    }
    dosyalar.push(rel);
    Ok(())
}

/// XeSS MFG Unlocker (2x–6x): `MFGUnlocker.dll` + resmi Intel XeSS SDK (`libxess_fg.dll` & `libxell.dll`)
/// kurar. Mevcut yabancı `bin\mfg\MFGUnlocker.dll` (ör. Gimzzy'nin kendi DLL'i) korunur; `RTXMFG-XeSS`
/// klasörü hem `bin\mfg\RTXMFG-XeSS` hem `bin\RTXMFG-XeSS` içine yerleştirilir ki MFG Unlocker her yoldan bulsun.
pub fn xemfg_kur(mfg_zip: &Path, xess_zip: &Path, h: &ModHedef, surum: &str) -> Result<(), String> {
    let t = bul("xemfg").expect("xemfg tanimi");
    let d = durum(t, h);
    if !d.kurulu && !d.cakisma.is_empty() {
        return Err(d.cakisma);
    }

    fn zip_dll_oku(zip_yol: &Path, hedef_ad: &str) -> Result<Vec<u8>, String> {
        let f = fs::File::open(zip_yol)
            .map_err(|e| t!("Zip açılamadı: {e}", "Could not open the zip: {e}"))?;
        let mut z = zip::ZipArchive::new(f)
            .map_err(|e| t!("Zip bozuk: {e}", "The zip is broken: {e}"))?;
        for i in 0..z.len() {
            let mut g = z
                .by_index(i)
                .map_err(|e| t!("Zip okunamadı: {e}", "Could not read the zip: {e}"))?;
            let ad = g.name().rsplit(['/', '\\']).next().unwrap_or("");
            if ad.eq_ignore_ascii_case(hedef_ad) {
                let mut b = Vec::new();
                g.read_to_end(&mut b)
                    .map_err(|e| t!("Zip okunamadı: {e}", "Could not read the zip: {e}"))?;
                if b.len() < 2 || &b[..2] != b"MZ" {
                    return Err(t!(
                        "{} geçerli bir Windows DLL dosyası değil.",
                        "{} is not a valid Windows DLL file.",
                        hedef_ad
                    ));
                }
                return Ok(b);
            }
        }
        Err(t!(
            "Arşivde {} bulunamadı.",
            "{} was not found in the archive.",
            hedef_ad
        ))
    }

    let mfg_dll = zip_dll_oku(mfg_zip, "MFGUnlocker.dll")?;
    let xess_fg = zip_dll_oku(xess_zip, "libxess_fg.dll")?;
    let xell = zip_dll_oku(xess_zip, "libxell.dll")?;

    let bin = &h.bin_dir;
    fs::create_dir_all(bin)
        .map_err(|e| t!("Klasör oluşturulamadı: {e}", "Could not create folder: {e}"))?;

    // Güncellemede eski xemfg dosyalarını temizle (kullanıcı ayarları korunur)
    if d.kurulu {
        let _ = eski_dosyalari_sil(t, h, true);
    }

    let mut dosyalar: Vec<String> = Vec::new();
    let mfg_yol = bin.join("mfg").join("MFGUnlocker.dll");
    let mfg_kapali = pasif_yol(&mfg_yol);
    // Paketle gelen yabancı (Gimzzy gibi) MFGUnlocker.dll varsa ezme; yoksa biz yazıp izde tutalım
    let biz_yaz = !mfg_yol.is_file() && !mfg_kapali.is_file();
    if biz_yaz {
        fs::create_dir_all(bin.join("mfg")).map_err(|e| e.to_string())?;
        fs::write(&mfg_yol, &mfg_dll).map_err(|e| {
            t!(
                "MFGUnlocker.dll yazılamadı (oyun açık olabilir): {e}",
                "Could not write MFGUnlocker.dll (game may be running): {e}"
            )
        })?;
        dosyalar.push("mfg/MFGUnlocker.dll".into());
    }

    for (rel, veri) in [
        ("mfg/RTXMFG-XeSS/libxess_fg.dll", &xess_fg),
        ("mfg/RTXMFG-XeSS/libxell.dll", &xell),
        ("RTXMFG-XeSS/libxess_fg.dll", &xess_fg),
        ("RTXMFG-XeSS/libxell.dll", &xell),
    ] {
        let dst = bin.join(rel);
        if let Some(u) = dst.parent() {
            fs::create_dir_all(u).map_err(|e| e.to_string())?;
        }
        let _ = fs::remove_file(pasif_yol(&dst));
        fs::write(&dst, veri).map_err(|e| {
            t!(
                "{rel} yazılamadı (oyun açık olabilir): {e}",
                "Could not write {rel} (game may be running): {e}"
            )
        })?;
        dosyalar.push(rel.into());
    }

    // Menü tuşu + ilk açılışta kendiliğinden açılmasın (mevcut kullanıcı dosyasına dokunulmaz). Resmi larp'ta End:
    // F7 larp'ın birinci şahıs tuşu, Backspace geri tuşu. Gimzzy'de Gimzzy'nin kendi seçimi F7 (`baslat::gimzzy_mfg_menu`).
    let ui_ini = bin.join("RTX40MFG-UI.ini");
    if !ui_ini.is_file() {
        let tus = if h.port_ad == "Gimzzy" { XEMFG_ESKI_TUS } else { XEMFG_MENU_TUSU };
        let _ = fs::write(&ui_ini, format!("[Overlay]\r\nToggleKey={tus}\r\nFirstLaunchMenuShown=1\r\n"));
        dosyalar.push("RTX40MFG-UI.ini".into());
    }

    let iz = Iz {
        surum: surum.to_string(),
        dosyalar,
        pasif: false,
    };
    let json = serde_json::to_string_pretty(&iz).map_err(|e| e.to_string())?;
    fs::write(iz_yolu(t, h), json).map_err(|e| e.to_string())?;
    Ok(())
}

/// TrueKeys v0.1.6+ sürüm zip'ini (`truekeys-0.1.6-windows.zip`) geçici klasöre açar
/// ve içindeki `truekeys-installer.exe` yolunu (`truekeys.dll` yanında olacak şekilde) döndürür.
fn truekeys_zip_ac(zip_yol: &Path, hedef_dir: &Path) -> Result<PathBuf, String> {
    let _ = fs::remove_dir_all(hedef_dir);
    fs::create_dir_all(hedef_dir)
        .map_err(|e| t!("Geçici klasör oluşturulamadı: {e}", "Could not create temp folder: {e}"))?;
    let f = fs::File::open(zip_yol)
        .map_err(|e| t!("TrueKeys zip'i açılamadı: {e}", "Could not open TrueKeys zip: {e}"))?;
    let mut z = zip::ZipArchive::new(f)
        .map_err(|e| t!("TrueKeys zip'i bozuk: {e}", "TrueKeys zip is broken: {e}"))?;
    let mut kurucu: Option<PathBuf> = None;
    for i in 0..z.len() {
        let mut g = z
            .by_index(i)
            .map_err(|e| t!("TrueKeys zip'i okunamadı: {e}", "Could not read TrueKeys zip: {e}"))?;
        if g.is_dir() {
            continue;
        }
        let Some(rel) = guvenli_yol(g.name()) else { continue };
        let yol = hedef_dir.join(&rel);
        if let Some(ust) = yol.parent() {
            fs::create_dir_all(ust)
                .map_err(|e| t!("Yazılamadı: {e}", "Could not write: {e}"))?;
        }
        let mut b = Vec::new();
        g.read_to_end(&mut b)
            .map_err(|e| t!("TrueKeys zip'i okunamadı: {e}", "Could not read TrueKeys zip: {e}"))?;
        fs::write(&yol, &b)
            .map_err(|e| t!("Yazılamadı: {e}", "Could not write: {e}"))?;
        let ad = yol
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if ad.ends_with(".exe") && ad.contains("truekeys") {
            kurucu = Some(yol);
        }
    }
    match kurucu {
        Some(p) => Ok(p),
        None => {
            let _ = fs::remove_dir_all(hedef_dir);
            Err(t!(
                "TrueKeys zip'inde kurucu (.exe) bulunamadı.",
                "Installer (.exe) not found inside the TrueKeys zip."
            ))
        }
    }
}

/// Doğrulanmış zip veya .7z arşivinden modu hedef klasöre kurar (veya günceller).
pub fn kur(t: &ModTanim, arsiv_yol: &Path, h: &ModHedef, surum: &str) -> Result<(), String> {
    let d = durum(t, h);
    if !d.kurulu && !d.cakisma.is_empty() {
        return Err(d.cakisma);
    }

    if t.id == "streamline" {
        let _ = fs::remove_dir_all(h.bin_dir.join("streamline.kapali"));
        crate::mfg::sl_kur(arsiv_yol, &h.bin_dir, surum)?;
        let iz = Iz {
            surum: surum.to_string(),
            dosyalar: crate::mfg::SL_DOSYALAR.iter().map(|d| format!("streamline/{d}")).collect(),
            pasif: false,
        };
        let _ = fs::write(iz_yolu(t, h), serde_json::to_string_pretty(&iz).unwrap_or_default());
        return Ok(());
    }

    if t.id == "dlss5" {
        let bin = &h.bin_dir;
        let larp_exe = bin.join("larp.exe");
        let hedef_arg = if larp_exe.is_file() { larp_exe } else { bin.clone() };
        for ad in ["dxgi.dll", "nvngx_dlssnr.dll"] {
            let p = bin.join(ad);
            let k = pasif_yol(&p);
            if k.is_file() {
                let _ = fs::remove_file(&p);
                let _ = fs::rename(&k, &p);
            }
        }
        let mut cmd = std::process::Command::new(arsiv_yol);
        cmd.arg(&hedef_arg)
            .arg("--engine=opti")
            .arg("--api=dx12")
            .stdin(std::process::Stdio::null());
        #[cfg(windows)]
        cmd.creation_flags(crate::larp::CREATE_NO_WINDOW);
        let out = cmd.output().map_err(|e| {
            t!("DLSS5oneclick çalıştırılamadı: {e}", "Could not run DLSS5oneclick: {e}")
        })?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let detay = if !stderr.is_empty() { stderr } else { stdout };
            return Err(t!("DLSS 5 kurulamadı: {detay}", "DLSS 5 installation failed: {detay}"));
        }
        let _ = fs::copy(arsiv_yol, bin.join(".rampa-dlss5-kurucu.exe"));
        let iz = Iz {
            surum: surum.to_string(),
            dosyalar: vec!["dxgi.dll".into(), "nvngx_dlssnr.dll".into()],
            pasif: false,
        };
        let json = serde_json::to_string_pretty(&iz).map_err(|e| e.to_string())?;
        fs::write(iz_yolu(t, h), json).map_err(|e| e.to_string())?;
        return Ok(());
    }

    if t.id == "truekeys" {
        let Some(oyun_dir) = h.oyun_dir.as_ref().filter(|p| p.join("game_scarlett_master.exe").is_file()) else {
            return Err(t!(
                "Oyun klasörü seçilmemiş: Oyna sayfasından game_scarlett_master.exe klasörünü seç.",
                "Game folder is not set: pick the game_scarlett_master.exe folder on the Play page."
            ));
        };
        let dll = oyun_dir.join("amd_fidelityfx_loader_xbox.dll");
        let kapali = pasif_yol(&dll);
        if kapali.is_file() {
            let _ = fs::remove_file(&dll);
            let _ = fs::rename(&kapali, &dll);
        }
        let zip_mi = arsiv_yol
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("zip"));
        let gecici_dir = zip_mi.then(|| {
            std::env::temp_dir().join(format!("rampa-truekeys-kur-{}", std::process::id()))
        });
        let kurucu_exe = if let Some(ref gdir) = gecici_dir {
            truekeys_zip_ac(arsiv_yol, gdir)?
        } else {
            arsiv_yol.to_path_buf()
        };
        let mut cmd = std::process::Command::new(&kurucu_exe);
        if let Some(ust) = kurucu_exe.parent() {
            cmd.current_dir(ust);
        }
        cmd.arg("--install").arg(oyun_dir);
        #[cfg(windows)]
        cmd.creation_flags(crate::larp::CREATE_NO_WINDOW);
        let out = cmd.output();
        if let Some(ref gdir) = gecici_dir {
            let _ = fs::remove_dir_all(gdir);
        }
        let out = out.map_err(|e| {
            t!("TrueKeys kurucusu çalıştırılamadı: {e}", "Could not run TrueKeys installer: {e}")
        })?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let detay = if !stderr.is_empty() { stderr } else { stdout };
            return Err(t!("TrueKeys kurulamadı: {detay}", "TrueKeys installation failed: {detay}"));
        }
        if !oyun_dir.join("amd_fidelityfx_loader_xbox_original.dll").is_file() || !dll.is_file() {
            return Err(t!(
                "TrueKeys kurucusu beklenen DLL dosyalarını oluşturmadı.",
                "TrueKeys installer did not create the expected DLL files."
            ));
        }
        truekeys_ini_hazirla(oyun_dir);
        let iz = Iz {
            surum: surum.to_string(),
            dosyalar: vec!["amd_fidelityfx_loader_xbox.dll".into(), "input_icons_truekeys.gfx".into()],
            pasif: false,
        };
        let json = serde_json::to_string_pretty(&iz).map_err(|e| e.to_string())?;
        fs::write(iz_yolu(t, h), json).map_err(|e| e.to_string())?;
        return Ok(());
    }

    let hedef_kok = hedef_kok(t, h);
    let hedef_kok = &hedef_kok;
    fs::create_dir_all(hedef_kok)
        .map_err(|e| t!("Klasör oluşturulamadı: {e}", "Could not create folder: {e}"))?;

    // Önce geçici klasöre aç (yarım kurulum bırakmamak için)
    let gecici = hedef_kok.join(format!(".rampa-mod-{}.yeni", t.id));
    let _ = fs::remove_dir_all(&gecici);
    let mut dosyalar: Vec<String> = Vec::new();
    let mut mz_goruldu = false;

    let yedi_z = arsiv_yol
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("7z"));

    let tek_dll = arsiv_yol
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("dll"));

    if tek_dll {
        // sürüm dosyası arşiv değil, DLL'in kendisi (World Smith'in eski sürümleri)
        let ad = arsiv_yol.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let Some(rel) = zip_hedef(t, &ad) else {
            return Err(t!("{} için beklenmeyen dosya: {ad}", "Unexpected file for {}: {ad}", t.ad));
        };
        let b = fs::read(arsiv_yol).map_err(|e| t!("Dosya okunamadı: {e}", "Could not read the file: {e}"))?;
        if let Err(e) = dosya_geciciye_yaz(t, &gecici, rel, b, &mut dosyalar, &mut mz_goruldu) {
            let _ = fs::remove_dir_all(&gecici);
            return Err(e);
        }
    } else if yedi_z {
        let mut r = sevenz_rust2::ArchiveReader::open(arsiv_yol, sevenz_rust2::Password::empty())
            .map_err(|e| t!("7z arşivi açılamadı: {e}", "Could not open 7z archive: {e}"))?;
        let mut hata: Option<String> = None;
        let res = r.for_each_entries(|girdi, okuyucu| {
            if girdi.is_directory() {
                return Ok(true);
            }
            let Some(rel) = zip_hedef(t, girdi.name()) else {
                // Atlanan girdiyi tüket (solid 7z blokları için şart)
                let _ = std::io::copy(okuyucu, &mut std::io::sink());
                return Ok(true);
            };
            let mut b = Vec::new();
            okuyucu.read_to_end(&mut b)?;
            if let Err(e) = dosya_geciciye_yaz(t, &gecici, rel, b, &mut dosyalar, &mut mz_goruldu) {
                hata = Some(e);
                return Ok(false);
            }
            Ok(true)
        });
        if let Some(e) = hata {
            let _ = fs::remove_dir_all(&gecici);
            return Err(e);
        }
        if let Err(e) = res {
            let _ = fs::remove_dir_all(&gecici);
            return Err(t!("7z arşivi okunamadı: {e}", "Could not read 7z archive: {e}"));
        }
    } else {
        let f = fs::File::open(arsiv_yol)
            .map_err(|e| t!("Zip açılamadı: {e}", "Could not open the zip: {e}"))?;
        let mut z = zip::ZipArchive::new(f)
            .map_err(|e| t!("Zip bozuk: {e}", "The zip is broken: {e}"))?;

        for i in 0..z.len() {
            let mut g = z
                .by_index(i)
                .map_err(|e| t!("Zip okunamadı: {e}", "Could not read the zip: {e}"))?;
            let Some(rel) = zip_hedef(t, g.name()) else {
                continue;
            };
            let mut b = Vec::new();
            g.read_to_end(&mut b)
                .map_err(|e| t!("Zip okunamadı: {e}", "Could not read the zip: {e}"))?;
            if let Err(e) = dosya_geciciye_yaz(t, &gecici, rel, b, &mut dosyalar, &mut mz_goruldu) {
                let _ = fs::remove_dir_all(&gecici);
                return Err(e);
            }
        }
    }

    if dosyalar.is_empty() || !mz_goruldu {
        let _ = fs::remove_dir_all(&gecici);
        return Err(t!(
            "{} arşivinde beklenen mod dosyaları bulunamadı.",
            "Expected mod files were not found in the {} archive.",
            t.ad
        ));
    }

    // DelusionFix: ilk kurulumda orijinal bin\larp.exe ve bin\shader-replace yedeklenir (kaldırınca geri gelir)
    if t.id == "delusionfix" {
        let yedek = delusionfix_yedek_dir(hedef_kok);
        if !yedek.join("larp.exe").is_file() {
            if !hedef_kok.join("larp.exe").is_file() {
                let _ = fs::remove_dir_all(&gecici);
                return Err(t!("bin\\larp.exe bulunamadı.", "bin\\larp.exe not found."));
            }
            fs::create_dir_all(&yedek).map_err(|e| e.to_string())?;
            fs::copy(hedef_kok.join("larp.exe"), yedek.join("larp.exe"))
                .map_err(|e| t!("Orijinal larp.exe yedeklenemedi: {e}", "Could not back up original larp.exe: {e}"))?;
            if hedef_kok.join("shader-replace").is_dir() {
                let _ = klasor_kopyala(&hedef_kok.join("shader-replace"), &yedek.join("shader-replace"));
            }
        }
        let _ = fs::remove_dir_all(delusionfix_pasif_dir(hedef_kok));
        let _ = fs::remove_dir_all(hedef_kok.join("shader-replace"));
    }

    // Güncellemede eski sürümün artık dosyalarını temizle (kullanıcı ayarları hariç)
    if d.kurulu && t.id != "delusionfix" {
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
    let hedef_kok = hedef_kok(t, h);
    let hedef_kok = &hedef_kok;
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

/// DLSS5oneclick `--remove-all` sonucunu kullanıcıya anlatır. Başarısızsa Err döner ve çağıran kurucuyu/izi silmez.
fn dlss5_kaldirma_sonucu(basarili: bool, cikti: &str, hata: &str) -> Result<(), String> {
    if basarili {
        return Ok(());
    }
    let son = |m: &str| m.lines().rev().map(str::trim).find(|l| !l.is_empty()).unwrap_or("").chars().take(240).collect::<String>();
    let detay = [son(hata), son(cikti)].into_iter().find(|s| !s.is_empty()).unwrap_or_default();
    Err(t!(
        "DLSS 5 kaldırılamadı (oyun ya da başka bir program dosyayı açık tutuyor olabilir). Oyunu kapatıp tekrar Kaldır'a bas; mod yerinde duruyor. Ayrıntı: {detay}",
        "Could not remove DLSS 5 (the game or another program may be holding a file open). Close the game and press Remove again; the mod is still installed. Detail: {detay}"
    ))
}

/// Rampa'nın kurduğu modu iz dosyasından tek tek temizleyip kaldırır.
pub fn kaldir(t: &ModTanim, h: &ModHedef) -> Result<(), String> {
    if t.id == "streamline" {
        let sl = h.bin_dir.join("streamline");
        let kapali = h.bin_dir.join("streamline.kapali");
        if sl.is_dir() && sl.join("rampa.txt").is_file() {
            fs::remove_dir_all(&sl).map_err(|e| t!("Silinemedi (oyun açık olabilir): {e}", "Could not delete (game may be running): {e}"))?;
        }
        if kapali.is_dir() {
            let _ = fs::remove_dir_all(&kapali);
        }
        let _ = fs::remove_file(iz_yolu(t, h));
        return Ok(());
    }

    if t.id == "dlss5" {
        let bin = &h.bin_dir;
        for ad in ["dxgi.dll", "nvngx_dlssnr.dll"] {
            let p = bin.join(ad);
            let k = pasif_yol(&p);
            if k.is_file() {
                let _ = fs::remove_file(&p);
                let _ = fs::rename(&k, &p);
            }
        }
        let kurucu = bin.join(".rampa-dlss5-kurucu.exe");
        if kurucu.is_file() {
            let larp_exe = bin.join("larp.exe");
            let hedef_arg = if larp_exe.is_file() { larp_exe } else { bin.clone() };
            let mut cmd = std::process::Command::new(&kurucu);
            cmd.arg(&hedef_arg).arg("--remove-all");
            #[cfg(windows)]
            cmd.creation_flags(crate::larp::CREATE_NO_WINDOW);
            // Sonuca bak: oyun dosyayı açık tutuyorsa DLSS5oneclick hata verip kendi kaydını saklar (README "Remove").
            // Eskiden çıktı yok sayılıp "kaldırıldı" deniyor, kurucu ve iz siliniyordu: mod yerinde kalıyor, tekrar
            // denemek de imkânsız oluyordu. Hata varsa kurucu ve iz korunur, oyuncu oyunu kapatıp yeniden dener.
            let (basarili, cikti, hata) = match cmd.output() {
                Ok(o) => (
                    o.status.success(),
                    String::from_utf8_lossy(&o.stdout).into_owned(),
                    String::from_utf8_lossy(&o.stderr).into_owned(),
                ),
                Err(e) => (false, String::new(), e.to_string()),
            };
            dlss5_kaldirma_sonucu(basarili, &cikti, &hata)?;
            let _ = fs::remove_file(&kurucu);
        } else {
            let _ = fs::remove_file(bin.join("dxgi.dll"));
            let _ = fs::remove_file(bin.join("nvngx_dlssnr.dll"));
        }
        let _ = fs::remove_file(iz_yolu(t, h));
        // DLSS 5 gitti ama OptiScaler'ın DLL'i hâlâ bin'de duruyorsa (Modlar'daki OptiScaler kartı ya da elle kurulum)
        // oyun onu yüklemeye devam eder: Insert paneli açılır, kare süresi yüksek kalır. Sessizce "kaldırıldı" deme.
        if optiscaler_aktif(bin) {
            return Err(t!(
                "DLSS 5 kaldırıldı ama bin klasöründe OptiScaler hâlâ yüklü, oyun onu yüklemeye devam eder (Insert paneli açılıyorsa budur). Kaldırmak için Modlar'daki OptiScaler kartından Kaldır'a bas.",
                "DLSS 5 was removed but OptiScaler is still in the bin folder and the game keeps loading it (if the Insert panel opens, this is why). To remove it, press Remove on the OptiScaler card in Mods."
            ));
        }
        return Ok(());
    }

    if t.id == "truekeys" {
        let Some(oyun_dir) = h.oyun_dir.as_ref() else {
            return Err(t!("Oyun klasörü seçilmemiş.", "Game folder is not set."));
        };
        let dll = oyun_dir.join("amd_fidelityfx_loader_xbox.dll");
        let orig = oyun_dir.join("amd_fidelityfx_loader_xbox_original.dll");
        let kapali = pasif_yol(&dll);
        if orig.is_file() {
            let _ = fs::remove_file(&dll);
            fs::rename(&orig, &dll)
                .or_else(|_| fs::copy(&orig, &dll).map(|_| ()).and_then(|_| fs::remove_file(&orig)))
                .map_err(|e| t!("Orijinal DLL geri yüklenemedi (oyun açık olabilir): {e}", "Could not restore original DLL (game may be running): {e}"))?;
        }
        let _ = fs::remove_file(&kapali);
        let _ = fs::remove_file(oyun_dir.join("input_icons_truekeys.gfx"));
        let _ = fs::remove_file(iz_yolu(t, h));
        return Ok(());
    }
    if t.id == "delusionfix" {
        let kok = &h.bin_dir;
        let yedek = delusionfix_yedek_dir(kok);
        let pasif = delusionfix_pasif_dir(kok);
        if yedek.join("larp.exe").is_file() {
            let _ = fs::remove_file(kok.join("larp.exe"));
            fs::copy(yedek.join("larp.exe"), kok.join("larp.exe"))
                .map_err(|e| t!("Orijinal larp.exe geri yüklenemedi (oyun açık olabilir): {e}", "Could not restore original larp.exe (game may be running): {e}"))?;
            let _ = fs::remove_dir_all(kok.join("shader-replace"));
            if yedek.join("shader-replace").is_dir() {
                let _ = klasor_kopyala(&yedek.join("shader-replace"), &kok.join("shader-replace"));
            }
            let _ = fs::remove_dir_all(&yedek);
        }
        let _ = fs::remove_dir_all(&pasif);
        let _ = fs::remove_file(iz_yolu(t, h));
        return Ok(());
    }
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
    fn worldsmith_zipten_ve_tek_dllden_kurulur() {
        let d = std::env::temp_dir().join(format!("rampa-worldsmith-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let h = ModHedef { bin_dir: d.join("bin"), mods_dir: d.join("mods"), oyun_dir: None, port_ad: "larp".into(), rampa_yukleyici: true };
        fs::create_dir_all(&h.bin_dir).unwrap();
        let t = bul("worldsmith").unwrap();
        // yeni sürüm: zip'ten yalnız DLL alınır (Install.cmd ve CNF yükleyicisi mods'a gitmez)
        let z = d.join("worldsmith-2026-12-07.zip");
        sahte_zip(&z, &[("worldsmith/worldsmith.dll", b"MZ_WS_YENI"), ("worldsmith/Install.cmd", b"x"), ("worldsmith/cnf-larp-inject.ps1", b"x")]);
        kur(t, &z, &h, "v2026.12.06").unwrap();
        let mut ad: Vec<String> = fs::read_dir(&h.mods_dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        ad.sort();
        assert_eq!(ad, [".rampa-mod-worldsmith.json", "worldsmith.dll"]);
        assert!(durum(t, &h).kurulu);
        assert!(xinput_yukleyici_gerekli(&h.bin_dir, &h.mods_dir));
        // eski sürüm: sürüm dosyası DLL'in kendisi; güncelleme üstüne yazar
        let dll = d.join("worldsmith.dll");
        fs::write(&dll, b"MZ_WS_ESKI").unwrap();
        kur(t, &dll, &h, "v2026.12.05").unwrap();
        assert_eq!(fs::read(h.mods_dir.join("worldsmith.dll")).unwrap(), b"MZ_WS_ESKI");
        assert_eq!(durum(t, &h).surum, "v2026.12.05");
        // DLL olmayan dosya reddedilir
        fs::write(&dll, b"metin").unwrap();
        assert!(kur(t, &dll, &h, "v0").is_err());
        kaldir(t, &h).unwrap();
        assert!(!h.mods_dir.join("worldsmith.dll").exists() && !durum(t, &h).kurulu);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn kerosene_protagonist_vise_ve_menyoo_kur_kaldir() {
        let d = std::env::temp_dir().join(format!("rampa-modlar-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let h = ModHedef {
            bin_dir: d.join("bin"),
            mods_dir: d.join("mods"),
            oyun_dir: None,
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
            oyun_dir: None,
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

    #[test]
    fn optiscaler_kur_ini_yama_cakisma_ve_kaldir() {
        let d = std::env::temp_dir().join(format!("rampa-opti-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let h = ModHedef {
            bin_dir: d.join("bin"),
            mods_dir: d.join("mods"),
            oyun_dir: None,
            port_ad: "larp".into(),
            rampa_yukleyici: true,
        };
        fs::create_dir_all(&h.bin_dir).unwrap();
        let oz = d.join("Optiscaler_0.9.5.zip");
        sahte_zip(
            &oz,
            &[
                ("OptiScaler.dll", b"MZ_OPTI"),
                (
                    "OptiScaler.ini",
                    b"[Inputs]\r\nEnableFfxInputs=auto\r\nEnableHotSwapping=auto\r\n[FSR]\r\nFsrAgilitySDKUpgrade=auto\r\n[Spoofing]\r\nDxgi=auto\r\n[Menu]\r\nOverlayMenu=auto\r\n",
                ),
                ("amd_fidelityfx_dx12.dll", b"MZ_FFX"),
                ("amd_fidelityfx_vk.dll", b"MZ_VK"),
                ("D3D12_Optiscaler/D3D12Core.dll", b"MZ_D3D"),
            ],
        );
        let ot = bul("optiscaler").unwrap();
        kur(ot, &oz, &h, "v0.9.5").unwrap();
        assert!(h.bin_dir.join("dxgi.dll").is_file(), "OptiScaler.dll -> dxgi.dll");
        assert!(h.bin_dir.join("amd_fidelityfx_dx12.dll").is_file());
        assert!(!h.bin_dir.join("amd_fidelityfx_vk.dll").exists(), "Vulkan DLL atlanır");
        assert!(!h.bin_dir.join("D3D12_Optiscaler").exists(), "D3D12Core atlanır");
        let ini = fs::read_to_string(h.bin_dir.join("OptiScaler.ini")).unwrap();
        assert!(ini.contains("FsrAgilitySDKUpgrade=false"));
        assert!(ini.contains("Dxgi=false"));
        assert!(ini.contains("EnableHotSwapping=true"));
        assert!(ini.contains("OverlayMenu=true"));
        // Menyoo ile dxgi.dll çakışması korunur
        assert!(!durum(bul("menyoo").unwrap(), &h).cakisma.is_empty());
        // Toggle ve kaldır
        ac_kapa(ot, &h, false).unwrap();
        assert!(!h.bin_dir.join("dxgi.dll").exists());
        assert!(h.bin_dir.join("dxgi.dll.kapali").is_file());
        kaldir(ot, &h).unwrap();
        assert!(!durum(ot, &h).kurulu);
        assert!(!h.bin_dir.join("dxgi.dll.kapali").exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    #[ignore]
    fn gercek_optiscaler_7z() {
        let Ok(yol) = std::env::var("RAMPA_TEST_OPTI_7Z") else { return };
        let d = std::env::temp_dir().join(format!("rampa-opti-real-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let h = ModHedef {
            bin_dir: d.join("bin"),
            mods_dir: d.join("mods"),
            oyun_dir: None,
            port_ad: "larp".into(),
            rampa_yukleyici: true,
        };
        fs::create_dir_all(&h.bin_dir).unwrap();
        let ot = bul("optiscaler").unwrap();
        kur(ot, Path::new(&yol), &h, "v0.9.5").unwrap();
        assert!(h.bin_dir.join("dxgi.dll").is_file());
        assert!(h.bin_dir.join("OptiScaler.ini").is_file());
        assert!(h.bin_dir.join("amd_fidelityfx_dx12.dll").is_file());
        assert!(h.bin_dir.join("libxess.dll").is_file());
        assert!(h.bin_dir.join("dlssg_to_fsr3_amd_is_better.dll").is_file());
        assert!(!h.bin_dir.join("D3D12_Optiscaler").exists());
        assert!(!h.bin_dir.join("amd_fidelityfx_vk.dll").exists());
        let ini = fs::read_to_string(h.bin_dir.join("OptiScaler.ini")).unwrap();
        assert!(ini.contains("FsrAgilitySDKUpgrade=false"));
        assert!(ini.contains("Dxgi=false"));
        kaldir(ot, &h).unwrap();
        assert!(!h.bin_dir.join("dxgi.dll").exists());
        assert!(!h.bin_dir.join("libxess.dll").exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn delusionfix_yedek_kur_ac_kapa_kaldir() {
        let d = std::env::temp_dir().join(format!("rampa-dfix-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let h = ModHedef {
            bin_dir: d.join("bin"),
            mods_dir: d.join("mods"),
            oyun_dir: None,
            port_ad: "larp".into(),
            rampa_yukleyici: true,
        };
        fs::create_dir_all(h.bin_dir.join("shader-replace")).unwrap();
        fs::write(h.bin_dir.join("larp.exe"), b"MZ_ORIG_LARP").unwrap();
        fs::write(h.bin_dir.join("shader-replace").join("orig.dxil"), b"ORIG_SHDR").unwrap();

        // Gimzzy'de kurulum reddedilir
        let hg = ModHedef { port_ad: "Gimzzy".into(), ..h.clone() };
        let dt = bul("delusionfix").unwrap();
        assert!(!durum(dt, &hg).cakisma.is_empty());

        let dz = d.join("DelusionFix8GB.zip");
        sahte_zip(
            &dz,
            &[
                ("bin\\larp.exe", b"MZ_DELUSION_171"),
                ("bin\\shader-replace\\new.dxil", b"NEW_SHDR"),
                ("bin\\shader-replace\\heap-2097152\\amd.dxil", b"HEAP_SHDR"),
                ("options.ini", b"should_not_touch=1"),
                ("LarpGpuFixer.exe", b"MZ_FIXER"),
            ],
        );
        kur(dt, &dz, &h, "v1.7.1").unwrap();
        assert_eq!(fs::read(h.bin_dir.join("larp.exe")).unwrap(), b"MZ_DELUSION_171");
        assert!(h.bin_dir.join("shader-replace").join("new.dxil").is_file());
        assert!(h.bin_dir.join("shader-replace").join("heap-2097152").join("amd.dxil").is_file());
        assert!(!h.bin_dir.join("options.ini").exists());
        assert!(!h.bin_dir.join("LarpGpuFixer.exe").exists());

        // Toggle kapat -> orijinal larp.exe geri gelir
        ac_kapa(dt, &h, false).unwrap();
        assert!(durum(dt, &h).pasif);
        assert_eq!(fs::read(h.bin_dir.join("larp.exe")).unwrap(), b"MZ_ORIG_LARP");
        assert!(h.bin_dir.join("shader-replace").join("orig.dxil").is_file());
        assert!(!h.bin_dir.join("shader-replace").join("heap-2097152").exists());

        // Toggle aç -> DelusionFix geri gelir
        ac_kapa(dt, &h, true).unwrap();
        assert!(!durum(dt, &h).pasif);
        assert_eq!(fs::read(h.bin_dir.join("larp.exe")).unwrap(), b"MZ_DELUSION_171");
        assert!(h.bin_dir.join("shader-replace").join("heap-2097152").join("amd.dxil").is_file());

        // Kaldır -> orijinal tamamen geri gelir, yedek klasörleri temizlenir
        kaldir(dt, &h).unwrap();
        assert!(!durum(dt, &h).kurulu);
        assert_eq!(fs::read(h.bin_dir.join("larp.exe")).unwrap(), b"MZ_ORIG_LARP");
        assert!(h.bin_dir.join("shader-replace").join("orig.dxil").is_file());
        assert!(!delusionfix_yedek_dir(&h.bin_dir).exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn truekeys_durum_ac_kapa_kaldir() {
        let d = std::env::temp_dir().join(format!("rampa-truekeys-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let oyun = d.join("Game");
        fs::create_dir_all(&oyun).unwrap();
        let tt = bul("truekeys").unwrap();
        let h_bos = ModHedef { bin_dir: d.join("bin"), mods_dir: d.join("mods"), oyun_dir: None, port_ad: "larp".into(), rampa_yukleyici: true };
        assert!(!durum(tt, &h_bos).cakisma.is_empty());

        fs::write(oyun.join("game_scarlett_master.exe"), b"MZ_GAME").unwrap();
        fs::write(oyun.join("amd_fidelityfx_loader_xbox.dll"), b"MZ_TRUEKEYS_PROXY").unwrap();
        fs::write(oyun.join("amd_fidelityfx_loader_xbox_original.dll"), b"MZ_ORIG_XBOX").unwrap();
        fs::write(oyun.join("input_icons_truekeys.gfx"), b"GFX").unwrap();
        fs::write(oyun.join("truekeys.ini"), b"[keys]\nforward=W\n").unwrap();

        let h = ModHedef { bin_dir: d.join("bin"), mods_dir: d.join("mods"), oyun_dir: Some(oyun.clone()), port_ad: "larp".into(), rampa_yukleyici: true };
        assert!(truekeys_aktif(&oyun));
        let md = durum(tt, &h);
        assert!(md.kurulu && !md.pasif && md.ayar_dosyasi.is_some());

        ac_kapa(tt, &h, false).unwrap();
        assert!(!truekeys_aktif(&oyun));
        assert!(durum(tt, &h).pasif);
        assert_eq!(fs::read(oyun.join("amd_fidelityfx_loader_xbox.dll")).unwrap(), b"MZ_ORIG_XBOX");
        assert_eq!(fs::read(oyun.join("amd_fidelityfx_loader_xbox.dll.kapali")).unwrap(), b"MZ_TRUEKEYS_PROXY");

        ac_kapa(tt, &h, true).unwrap();
        assert!(truekeys_aktif(&oyun));
        assert!(!durum(tt, &h).pasif);
        assert_eq!(fs::read(oyun.join("amd_fidelityfx_loader_xbox.dll")).unwrap(), b"MZ_TRUEKEYS_PROXY");

        kaldir(tt, &h).unwrap();
        assert!(!truekeys_aktif(&oyun));
        assert!(!durum(tt, &h).kurulu);
        assert_eq!(fs::read(oyun.join("amd_fidelityfx_loader_xbox.dll")).unwrap(), b"MZ_ORIG_XBOX");
        assert!(!oyun.join("amd_fidelityfx_loader_xbox_original.dll").exists());
        assert!(!oyun.join("input_icons_truekeys.gfx").exists());
        assert!(oyun.join("truekeys.ini").is_file());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn truekeys_v016_zip_secilir_ve_acilir() {
        let tt = bul("truekeys").unwrap();
        let surum = Surum {
            tag_name: "v0.1.6".into(),
            published_at: None,
            prerelease: false,
            draft: false,
            assets: vec![
                Varlik { name: "truekeys-installer.exe".into(), browser_download_url: "https://x/e".into(), size: 1, digest: None },
                Varlik { name: "truekeys-0.1.6-windows.zip".into(), browser_download_url: "https://x/z".into(), size: 2, digest: None },
            ],
        };
        assert_eq!(varlik(tt, &surum).unwrap().name, "truekeys-0.1.6-windows.zip");

        let eski = Surum {
            tag_name: "v0.1.3".into(),
            published_at: None,
            prerelease: false,
            draft: false,
            assets: vec![
                Varlik { name: "truekeys-installer.exe".into(), browser_download_url: "https://x/e".into(), size: 1, digest: None },
            ],
        };
        assert_eq!(varlik(tt, &eski).unwrap().name, "truekeys-installer.exe");

        let kok = std::env::temp_dir().join(format!("rampa-tk-zip-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&kok);
        fs::create_dir_all(&kok).unwrap();
        let zip_yol = kok.join("truekeys-0.1.6-windows.zip");
        {
            let f = fs::File::create(&zip_yol).unwrap();
            let mut z = zip::ZipWriter::new(f);
            let o = zip::write::SimpleFileOptions::default();
            z.start_file("truekeys-0.1.6/truekeys-installer.exe", o).unwrap();
            z.write_all(b"MZ_EXE").unwrap();
            z.start_file("truekeys-0.1.6/truekeys.dll", o).unwrap();
            z.write_all(b"MZ_DLL").unwrap();
            z.finish().unwrap();
        }
        let acilan = kok.join("acilan");
        let exe = truekeys_zip_ac(&zip_yol, &acilan).unwrap();
        assert!(exe.is_file());
        assert!(exe.parent().unwrap().join("truekeys.dll").is_file());
        let _ = fs::remove_dir_all(&kok);
    }

    #[test]
    fn oto_mod_guncelleme_kurallari() {
        let tk = bul("truekeys").unwrap();
        let df = bul("delusionfix").unwrap();
        let baz = ModDurum {
            kurulu: true,
            pasif: false,
            surum: "v0.1.5".into(),
            ayar_dosyasi: None,
            cakisma: String::new(),
        };
        assert!(oto_guncellenir_mi(tk, &baz, "v0.1.6"), "aktif kurulu mod yeni sürümde güncellenir");
        assert!(!oto_guncellenir_mi(tk, &baz, "v0.1.5"), "aynı sürümde güncellenmez");
        assert!(!oto_guncellenir_mi(df, &baz, "v1.7.2"), "delusionfix otomatik güncellenmez");
        let pasif = ModDurum { pasif: true, ..baz.clone() };
        assert!(!oto_guncellenir_mi(tk, &pasif, "v0.1.6"), "pasif mod kendiliğinden açılmaz");
        let cakisan = ModDurum { cakisma: "çakışma".into(), ..baz };
        assert!(!oto_guncellenir_mi(tk, &cakisan, "v0.1.6"), "çakışan mod güncellenmez");
    }

    #[test]
    fn eziogg_xemfg_kur_ac_kapa_cakisma_ve_kaldir() {
        let d = std::env::temp_dir().join(format!("rampa-eziogg-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let h = ModHedef {
            bin_dir: d.join("bin"),
            mods_dir: d.join("mods"),
            oyun_dir: None,
            port_ad: "larp".into(),
            rampa_yukleyici: true,
        };
        fs::create_dir_all(&h.bin_dir).unwrap();
        let et = bul("eziogg_xemfg").unwrap();
        let surum = Surum {
            tag_name: "XeMFG".into(),
            published_at: None,
            prerelease: false,
            draft: false,
            assets: vec![Varlik { name: "bin.7z".into(), browser_download_url: "https://x/bin.7z".into(), size: 100, digest: None }],
        };
        assert_eq!(varlik(et, &surum).unwrap().name, "bin.7z");

        let zp = d.join("bin.zip");
        sahte_zip(
            &zp,
            &[
                ("bin/dxgi.dll", b"MZ_OPTI"),
                ("bin/winmm.dll", b"MZ_MFG"),
                ("bin/OptiScaler.ini", b"[FrameGen]\r\nFGOutput = XeFG\r\n"),
                ("bin/RTXMFG-Universal.json", b"{\"reflexFrameLimitFps\":120}"),
                ("bin/RTXMFG-XeSS/libxess_fg.dll", b"MZ_XESS"),
            ],
        );
        kur(et, &zp, &h, "XeMFG").unwrap();
        assert!(durum(et, &h).kurulu && !durum(et, &h).pasif);
        assert!(h.bin_dir.join("dxgi.dll").is_file() && h.bin_dir.join("winmm.dll").is_file());
        assert!(h.bin_dir.join("RTXMFG-XeSS").join("libxess_fg.dll").is_file());
        ac_kapa(et, &h, false).unwrap();
        assert!(durum(et, &h).pasif && !h.bin_dir.join("dxgi.dll").exists());
        ac_kapa(et, &h, true).unwrap();
        assert!(!durum(et, &h).pasif && h.bin_dir.join("dxgi.dll").is_file());
        kaldir(et, &h).unwrap();
        assert!(!durum(et, &h).kurulu && !h.bin_dir.join("dxgi.dll").exists() && !h.bin_dir.join("winmm.dll").exists());
        // Başka dxgi.dll varsa çakışma verir
        fs::write(h.bin_dir.join("dxgi.dll"), b"MZ_OTHER").unwrap();
        assert!(!durum(et, &h).cakisma.is_empty());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn dlss5_oneclick_varlik_ve_cakisma() {
        let d = std::env::temp_dir().join(format!("rampa-dlss5-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let h = ModHedef {
            bin_dir: d.join("bin"),
            mods_dir: d.join("mods"),
            oyun_dir: None,
            port_ad: "larp".into(),
            rampa_yukleyici: true,
        };
        fs::create_dir_all(&h.bin_dir).unwrap();
        let dt = bul("dlss5").unwrap();
        let surum = Surum {
            tag_name: "v0.14.40".into(),
            published_at: None,
            prerelease: false,
            draft: false,
            assets: vec![
                Varlik { name: "dlss5oneclick.exe".into(), browser_download_url: "https://x/dlss5oneclick.exe".into(), size: 17_000_000, digest: None },
            ],
        };
        assert_eq!(varlik(dt, &surum).unwrap().name, "dlss5oneclick.exe");
        // Başka dxgi.dll varsa çakışma verir
        fs::write(h.bin_dir.join("dxgi.dll"), b"MZ_OTHER").unwrap();
        assert!(!durum(dt, &h).cakisma.is_empty());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn dlss5_kaldirma_hatayi_gizlemez_ve_optiscaler_kalintisini_soyler() {
        // Discord 08.12 (Türkmenn): DLSS 5 "kaldırıldı" ama OptiScaler paneli hâlâ açılıyor, fps düşük kalıyor
        assert!(dlss5_kaldirma_sonucu(true, "removed dxgi.dll\n", "").is_ok());
        let e = dlss5_kaldirma_sonucu(false, "removed x\n", "error: dxgi.dll is in use\n\n").unwrap_err();
        assert!(e.contains("dxgi.dll is in use") && e.contains("tekrar"), "{e}");
        let e = dlss5_kaldirma_sonucu(false, "", "").unwrap_err();
        assert!(e.contains("kaldırılamadı"), "{e}");

        let d = std::env::temp_dir().join(format!("rampa-dlss5-kaldir-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let h = ModHedef {
            bin_dir: d.join("bin"),
            mods_dir: d.join("mods"),
            oyun_dir: None,
            port_ad: "larp".into(),
            rampa_yukleyici: true,
        };
        fs::create_dir_all(&h.bin_dir).unwrap();
        let dt = bul("dlss5").unwrap();
        // OptiScaler başka bir adla (winmm.dll) duruyor: DLSS 5 gitse de oyun onu yükler -> açıkça söylenir
        fs::write(h.bin_dir.join("OptiScaler.ini"), b"[Menu]\r\n").unwrap();
        fs::write(h.bin_dir.join("winmm.dll"), b"MZ OptiScaler").unwrap();
        let e = kaldir(dt, &h).unwrap_err();
        assert!(e.contains("OptiScaler"), "{e}");
        // OptiScaler.ini tek başına (DLL yok) kalıntı sayılmaz
        fs::remove_file(h.bin_dir.join("winmm.dll")).unwrap();
        assert!(kaldir(dt, &h).is_ok());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn truekeys_ini_yama_ve_idempotent() {
        let stok = "\
[foot]\r\n\
W = @LS_UP\r\n\
X = tap:key:Tab\r\n\
\r\n\
[aim : -]\r\n\
G = tap:INTERACT_LOCKON_POS tap:INTERACT_POS      # greet / positive reply (A)\r\n\
H = tap:INTERACT_LOCKON_NEG tap:INTERACT_NEG\r\n\
\r\n\
[motorbike : vehicle]\r\n\
\r\n\
[bicycle : vehicle]\r\n\
Q = VEH_PUSHBIKE_REAR_BRAKE\r\n";

        let bir = truekeys_ini_duzenle(stok);
        assert!(bir.contains("G = INTERACT_POS INTERACT_LOCKON_POS CONTEXT_SECONDARY CONTEXT_A CONTEXT_ACTION\r\n"));
        assert!(bir.contains("H = INTERACT_NEG INTERACT_LOCKON_NEG\r\n"));
        assert!(bir.contains("G = INTERACT_LOCKON_POS INTERACT_POS CONTEXT_SECONDARY CONTEXT_A"));
        assert!(!bir.contains("G = tap:INTERACT_LOCKON_POS"));
        assert_eq!(bir.matches("LCtrl = pad:LS_DOWN").count(), 2, "motorbike ve bicycle");
        assert_eq!(bir.matches("LShift = pad:LS_UP").count(), 2, "motorbike ve bicycle");
        assert!(!bir.contains("Down = pad:LS_DOWN"), "ok tuşlarına dokunulmaz");

        // İdempotent: ikinci kez çalıştırmak birebir aynı metni üretir
        let iki = truekeys_ini_duzenle(&bir);
        assert_eq!(bir, iki);

        // Kullanıcının özelleştirdiği G ve LCtrl korunur
        let ozel = "[foot]\nG = MY_CUSTOM\n[motorbike : vehicle]\nLCtrl = MY_LEAN\n";
        let duz = truekeys_ini_duzenle(ozel);
        assert!(duz.contains("G = MY_CUSTOM"));
        assert!(duz.contains("LCtrl = MY_LEAN"));
        assert!(duz.contains("LShift = pad:LS_UP"));
    }

    #[test]
    fn xemfg_kur_ac_kapa_kaldir_ve_gimzzy_koruma() {
        let d = std::env::temp_dir().join(format!("rampa-xemfg-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let h = ModHedef {
            bin_dir: d.join("bin"),
            mods_dir: d.join("mods"),
            oyun_dir: None,
            port_ad: "larp".into(),
            rampa_yukleyici: true,
        };
        fs::create_dir_all(&h.bin_dir).unwrap();
        let mz = d.join("MFGUnlocker-v1.7.3.zip");
        let xz = d.join("XeSS_SDK_3.0.2.zip");
        sahte_zip(&mz, &[("MFGUnlocker.dll", b"MZ_MFG_173")]);
        sahte_zip(
            &xz,
            &[
                ("XeSS_SDK_3.0.2/bin/libxess_fg.dll", b"MZ_XESS_FG"),
                ("XeSS_SDK_3.0.2/bin/libxell.dll", b"MZ_XELL"),
                ("XeSS_SDK_3.0.2/bin/libxess.dll", b"MZ_XESS_SR"),
            ],
        );

        let xt = bul("xemfg").unwrap();
        xemfg_kur(&mz, &xz, &h, "v1.7.3").unwrap();
        assert!(xemfg_aktif(&h.bin_dir));
        assert!(durum(xt, &h).kurulu && !durum(xt, &h).pasif);
        assert_eq!(fs::read(h.bin_dir.join("mfg").join("MFGUnlocker.dll")).unwrap(), b"MZ_MFG_173");
        assert_eq!(fs::read(h.bin_dir.join("mfg").join("RTXMFG-XeSS").join("libxess_fg.dll")).unwrap(), b"MZ_XESS_FG");
        assert_eq!(fs::read(h.bin_dir.join("RTXMFG-XeSS").join("libxell.dll")).unwrap(), b"MZ_XELL");
        assert!(h.bin_dir.join("RTX40MFG-UI.ini").is_file());

        // Kapat -> pasif olur, DLL'ler .kapali olur
        ac_kapa(xt, &h, false).unwrap();
        assert!(!xemfg_aktif(&h.bin_dir));
        assert!(durum(xt, &h).pasif);
        assert!(!h.bin_dir.join("mfg").join("MFGUnlocker.dll").exists());

        // Aç -> tekrar aktif
        ac_kapa(xt, &h, true).unwrap();
        assert!(xemfg_aktif(&h.bin_dir));

        // Kaldır -> tüm dosyalar temizlenir
        kaldir(xt, &h).unwrap();
        assert!(!xemfg_aktif(&h.bin_dir));
        assert!(!durum(xt, &h).kurulu);
        assert!(!h.bin_dir.join("mfg").join("MFGUnlocker.dll").exists());
        assert!(!h.bin_dir.join("RTXMFG-XeSS").exists());

        // Gimzzy gibi paketin kendi MFGUnlocker.dll'i varsa ezilmez ve kaldırınca silinmez
        fs::create_dir_all(h.bin_dir.join("mfg")).unwrap();
        fs::write(h.bin_dir.join("mfg").join("MFGUnlocker.dll"), b"MZ_GIMZZY_OWN").unwrap();
        xemfg_kur(&mz, &xz, &h, "v1.7.3").unwrap();
        assert!(xemfg_aktif(&h.bin_dir));
        assert_eq!(fs::read(h.bin_dir.join("mfg").join("MFGUnlocker.dll")).unwrap(), b"MZ_GIMZZY_OWN");
        kaldir(xt, &h).unwrap();
        assert_eq!(fs::read(h.bin_dir.join("mfg").join("MFGUnlocker.dll")).unwrap(), b"MZ_GIMZZY_OWN", "yabancı DLL korunur");
        assert!(!h.bin_dir.join("RTXMFG-XeSS").exists());

        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn xemfg_menu_tusu_end_ve_optiscaler_cakismasi() {
        // Discord 08.12 (tt): menü F7/Backspace ile açılmıyordu. F7 larp'ın birinci şahıs tuşu; OptiScaler varken
        // MFG Unlocker XeMFG standalone'u kapatır ve menüsünü OptiScaler'a bırakır.
        let d = std::env::temp_dir().join(format!("rampa-xemfg-tus-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let h = ModHedef {
            bin_dir: d.join("bin"),
            mods_dir: d.join("mods"),
            oyun_dir: None,
            port_ad: "larp".into(),
            rampa_yukleyici: true,
        };
        fs::create_dir_all(&h.bin_dir).unwrap();
        let mz = d.join("MFGUnlocker-v1.7.3.zip");
        let xz = d.join("XeSS_SDK_3.0.2.zip");
        sahte_zip(&mz, &[("MFGUnlocker.dll", b"MZ_MFG_173")]);
        sahte_zip(&xz, &[("bin/libxess_fg.dll", b"MZ_XESS_FG"), ("bin/libxell.dll", b"MZ_XELL")]);
        let ui = h.bin_dir.join("RTX40MFG-UI.ini");

        // resmi larp: yeni kurulum End (35)
        xemfg_kur(&mz, &xz, &h, "v1.7.3").unwrap();
        assert_eq!(mfg_ui_tus(&fs::read_to_string(&ui).unwrap()), Some(XEMFG_MENU_TUSU));
        assert_eq!(XEMFG_MENU_TUSU, 35);

        // eski Rampa'nın F7'si (118) açılışta End olur, diğer satırlar kalır
        fs::write(&ui, "[Overlay]\r\nToggleKey=118\r\nFirstLaunchMenuShown=1\r\nScale=1.25\r\n").unwrap();
        xemfg_menu_tusu_duzelt(&h.bin_dir);
        let m = fs::read_to_string(&ui).unwrap();
        assert_eq!(mfg_ui_tus(&m), Some(35));
        assert!(m.contains("Scale=1.25") && m.contains("FirstLaunchMenuShown=1"), "{m}");
        assert_eq!(m.matches("ToggleKey").count(), 1);
        // oyuncunun menüden seçtiği tuş (Insert = 45) kalır
        fs::write(&ui, "[Overlay]\r\nToggleKey=45\r\n").unwrap();
        xemfg_menu_tusu_duzelt(&h.bin_dir);
        assert_eq!(mfg_ui_tus(&fs::read_to_string(&ui).unwrap()), Some(45));
        // dosya hiç yoksa End ile yazılır
        fs::remove_file(&ui).unwrap();
        xemfg_menu_tusu_duzelt(&h.bin_dir);
        assert_eq!(mfg_ui_tus(&fs::read_to_string(&ui).unwrap()), Some(35));

        // OptiScaler (dxgi.dll) devredeyken kurulu XeMFG kartı uyarır, kurulu değilken XeMFG kurulamaz
        let xt = bul("xemfg").unwrap();
        let ot = bul("optiscaler").unwrap();
        assert!(durum(xt, &h).cakisma.is_empty());
        fs::write(h.bin_dir.join("dxgi.dll"), b"MZ OptiScaler").unwrap();
        fs::write(h.bin_dir.join("OptiScaler.ini"), b"[Menu]\r\n").unwrap();
        assert!(optiscaler_aktif(&h.bin_dir));
        let c = durum(xt, &h).cakisma;
        assert!(c.contains("OptiScaler") && durum(xt, &h).kurulu, "{c}");
        // elle winmm.dll olarak kurulan OptiScaler da sayılır; Türkçe yamanın winmm.dll'i sayılmaz
        fs::remove_file(h.bin_dir.join("dxgi.dll")).unwrap();
        fs::write(h.bin_dir.join("winmm.dll"), b"MZ [gta6-tr-yama]").unwrap();
        assert!(!optiscaler_aktif(&h.bin_dir));
        fs::write(h.bin_dir.join("winmm.dll"), b"MZ OptiScaler as winmm").unwrap();
        assert!(optiscaler_aktif(&h.bin_dir));
        // XeMFG kurulu ve açıkken OptiScaler kurulmaz; XeMFG kapalıysa kurulabilir
        fs::remove_file(h.bin_dir.join("winmm.dll")).unwrap();
        assert!(!durum(ot, &h).cakisma.is_empty());
        ac_kapa(xt, &h, false).unwrap();
        assert!(durum(ot, &h).cakisma.is_empty());
        ac_kapa(xt, &h, true).unwrap();
        kaldir(xt, &h).unwrap();
        // OptiScaler devredeyken XeMFG kurulamaz (kurma düğmesi kilitli)
        fs::write(h.bin_dir.join("dxgi.dll"), b"MZ OptiScaler").unwrap();
        assert!(!durum(xt, &h).kurulu && !durum(xt, &h).cakisma.is_empty());

        // Gimzzy paketinde Gimzzy'nin kendi seçimi F7 kalır
        fs::remove_file(h.bin_dir.join("dxgi.dll")).unwrap();
        let _ = fs::remove_file(&ui);
        let hg = ModHedef { port_ad: "Gimzzy".into(), ..h.clone() };
        xemfg_kur(&mz, &xz, &hg, "v1.7.3").unwrap();
        assert_eq!(mfg_ui_tus(&fs::read_to_string(&ui).unwrap()), Some(118));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn streamline_kur_ac_kapa_ve_kaldir() {
        let d = std::env::temp_dir().join(format!("rampa-slmod-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let h = ModHedef {
            bin_dir: d.join("bin"),
            mods_dir: d.join("mods"),
            oyun_dir: None,
            port_ad: "larp".into(),
            rampa_yukleyici: false,
        };
        fs::create_dir_all(&h.bin_dir).unwrap();
        let st = bul("streamline").unwrap();
        let surum = Surum {
            tag_name: "v2.14.16".into(),
            published_at: None,
            prerelease: false,
            draft: false,
            assets: vec![Varlik { name: "streamline-sdk-v2.14.16.zip".into(), browser_download_url: "https://x/sl.zip".into(), size: 100, digest: None }],
        };
        assert_eq!(varlik(st, &surum).unwrap().name, "streamline-sdk-v2.14.16.zip");
        let zp = d.join("streamline-sdk-v2.14.16.zip");
        sahte_zip(
            &zp,
            &[
                ("bin/x64/sl.interposer.dll", b"MZ_SL"),
                ("bin/x64/sl.common.dll", b"MZ_SL"),
                ("bin/x64/sl.dlss_g.dll", b"MZ_SL"),
                ("bin/x64/sl.reflex.dll", b"MZ_SL"),
                ("bin/x64/sl.pcl.dll", b"MZ_SL"),
            ],
        );
        kur(st, &zp, &h, "v2.14.16").unwrap();
        assert!(crate::mfg::streamline_var(&h.bin_dir));
        let du = durum(st, &h);
        assert!(du.kurulu && !du.pasif && du.surum == "v2.14.16");
        ac_kapa(st, &h, false).unwrap();
        assert!(!crate::mfg::streamline_var(&h.bin_dir));
        assert!(durum(st, &h).pasif);
        ac_kapa(st, &h, true).unwrap();
        assert!(crate::mfg::streamline_var(&h.bin_dir));
        kaldir(st, &h).unwrap();
        assert!(!durum(st, &h).kurulu && !crate::mfg::streamline_var(&h.bin_dir));
        let _ = fs::remove_dir_all(&d);
    }
}
