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
            bin_dir: p.bin(),
            mods_dir: p.dir.join("mods"),
            oyun_dir: p.oyun_dir(),
            port_ad: if p.gimzzy() {
                "Gimzzy".into()
            } else if p.sas_cnf() {
                "SAS-CNF".into()
            } else if p.vodka() {
                "VODKA".into()
            } else if p.dilih() {
                // ayrı ad: DelusionFix gibi larp.exe'yi değiştiren modlar dilih'in kendi larp.exe'sinin
                // (ön derleme, dilih düzeltmeleri) üstüne yazmasın
                "larp-dilih".into()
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
        uyari_tr: "F7 ile açılır. Tüm larp portlarında bin\\version.dll olarak kurulur (VODKA'da mods klasöründen): OptiScaler, eziogg, DLSS 5 ve HelixSR FG ile birlikte çalışır. Oyun güncellenince Menyoo'yu yeniden kur.",
        uyari_en: "Opens with F7. Installs as bin\\version.dll on every larp port (from the mods folder on VODKA): runs alongside OptiScaler, eziogg, DLSS 5 and HelixSR FG. Reinstall Menyoo after a game update.",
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
        id: "vise_skate",
        ad: "vise-skate (Kaykay)",
        yazar: "xdyujx",
        repo: "xdyujx/vise-skate",
        besleme_env: "RAMPA_MOD_SKATE_BESLEME",
        lisans: "MIT",
        tus: "LB",
        kategori: 1,
        renk_hex: "#3ee0a0",
        yer: Yer::BinDir,
        aciklama_tr: "Skate 3'ün kaykay fiziği GTA VI hikâye modunda: rampalar, rayda kayma, düşüşler ve Skate 3 sesleri. Oyunda kolda LB'ye basılı tut, kaykay kartı açılır.",
        aciklama_en: "Skate 3 skateboarding in GTA VI story mode: ramps, grinds, bails and Skate 3 sounds. Hold LB on a controller in game for the skate card.",
        uyari_tr: "Kendi Skate 3 (Xbox 360) ISO'n ve oyun kolu gerekir; dosyaları senin oyunlarından bilgisayarında üretir. Kur, modun kurulum sihirbazını açar: ISO'yu seç, Install'a bas (ilk sefer 15-25 dk, ~5 GB). Hangi portu seçtiysen ona kurulur; önce VISE.",
        uyari_en: "Needs your own Skate 3 (Xbox 360) ISO and a controller; it builds its files from your games on your PC. Install opens the mod's setup wizard: pick the ISO, press Install (15-25 min the first time, ~5 GB). It goes into the port you selected; VISE first.",
    },
    ModTanim {
        id: "vi_stance",
        ad: "VI-Stance",
        yazar: "embrayage",
        repo: "embrayage/VI-Stance",
        besleme_env: "RAMPA_MOD_STANCE_BESLEME",
        lisans: "MIT",
        tus: "F6",
        kategori: 1,
        renk_hex: "#ff6fb5",
        yer: Yer::BinDir,
        aciklama_tr: "Arabanın ön ve arka yüksekliğini, iz genişliğini ve kamberini ayrı ayrı ayarla (stance). Ayar plaka ve modele göre kaydedilir, arabadan inince de kalır.",
        aciklama_en: "Set front and rear ride height, track width and camber separately (stance). Profiles are saved per model and plate and stay after you get out.",
        uyari_tr: "VISE eklentisi, deneme sürümü (alpha). Oyunda F6 ile açılır; panel açıkken oyun girişi kilitlenir. Rampa, vise.ini'de gereken enable_overlay ve enable_luau_watch'ı açar.",
        uyari_en: "VISE plugin, alpha build. Opens with F6 in game; gameplay input is locked while the panel is open. Rampa turns on enable_overlay and enable_luau_watch in vise.ini.",
    },
    ModTanim {
        id: "x3gps",
        ad: "x3GPS",
        yazar: "Alexr03",
        repo: "Alexr03/x3GPS",
        besleme_env: "RAMPA_MOD_X3GPS_BESLEME",
        lisans: "MIT",
        tus: "Home",
        kategori: 1,
        renk_hex: "#2f8cff",
        yer: Yer::ModsDir,
        aciklama_tr: "Oyunun GPS'i yalnız kurallı yolları ve işaretine en yakın şeridi seçer. x3GPS ters yöne girebilen, işaretin doğru tarafına giden, en kısa rotayı çizer; yaya ve araç için minimap yakınlığını ayrı ayarlarsın.",
        aciklama_en: "The game's GPS plans only legal routes and aims at the lane nearest your pin. x3GPS draws shortcuts through wrong-way roads to the right side of the pin, and lets you set the minimap zoom on foot and driving.",
        uyari_tr: "Tek DLL, VISE ya da başka bir şey istemez. Menüsü Home tuşunda; ayarların x3gps.ini'de kalır, güncellemede korunur.",
        uyari_en: "One DLL, needs no VISE or anything else. Menu on Home; your settings stay in x3gps.ini and survive updates.",
    },
    ModTanim {
        id: "custom_radio",
        ad: "Custom Radio Station",
        yazar: "kunaiss",
        repo: "kunaiss/GTA-6-Custom-Radio-Station",
        besleme_env: "RAMPA_MOD_RADYO_BESLEME",
        lisans: "GTA6-FM portu",
        tus: "Radyo",
        kategori: 1,
        renk_hex: "#ff5fa2",
        yer: Yer::BinDir,
        aciklama_tr: "Radyo çarkına ayrı bir \"Custom\" istasyonu ekler: kendi müziğin (MP3, FLAC, WAV, OGG), YouTube listeleri ya da Spotify araba sürerken çalar. Oyunun kendi istasyonlarına dokunmaz.",
        aciklama_en: "Adds a separate \"Custom\" station to the radio wheel: your own music (MP3, FLAC, WAV, OGG), YouTube playlists or Spotify plays while you drive. The game's own stations stay as they are.",
        uyari_tr: "VISE eklentisidir: önce VISE'i kur. Müziklerini bin\\plugins\\gta6-custom-radio\\music içine koy; radio.ini ve müzik klasörün güncellemede korunur.",
        uyari_en: "A VISE plugin: install VISE first. Put your music in bin\\plugins\\gta6-custom-radio\\music; radio.ini and your music folder survive updates.",
    },
    ModTanim {
        id: "open_interiors",
        ad: "Open All Interiors",
        yazar: "AvixWinner",
        repo: "AvixWinner/open-all-interiors",
        besleme_env: "RAMPA_MOD_ICMEKAN_BESLEME",
        lisans: "GPL-3.0",
        tus: "F4",
        kategori: 1,
        renk_hex: "#ffb547",
        yer: Yer::BinDir,
        aciklama_tr: "Kilitli iç mekânların kapılarını açar ve adlı iç mekânlara ışınlanma menüsü ekler. VISE menüsünde Extensions > Open Access altında.",
        aciklama_en: "Opens the doors of locked interiors and adds a teleport menu to named interiors. In the VISE menu under Extensions > Open Access.",
        uyari_tr: "VISE eklentisidir (Luau script): önce VISE'i kur. \"Hikâye yerlerini aç\" anahtarı hikâyede tuhaflık yaparsa menüden kapat.",
        uyari_en: "A VISE plugin (Luau script): install VISE first. If \"Unlock all story places\" makes the story act strange, turn it off in the menu.",
    },
    ModTanim {
        id: "modmee",
        ad: "Modmee Character Editor",
        yazar: "Modmee",
        repo: "Modmee/modmee-character-editor",
        besleme_env: "RAMPA_MOD_MODMEE_BESLEME",
        lisans: "Açık kaynak",
        tus: "F5",
        kategori: 1,
        renk_hex: "#5ff2c8",
        yer: Yer::BinDir,
        aciklama_tr: "Oynadığın karakteri F5 panelinden yeniden şekillendirir: oyunun kendi adlarıyla vücut ayarları, boy, kıyafet oturuşu ya da oyundaki başka bir yetişkinin tüm görünüşü. Oyun dosyasına dokunmaz.",
        aciklama_en: "Reshapes the character you play from the F5 panel: body sliders with the game's own names, size, clothes fit, or the whole look of another adult of the game. Changes no game file.",
        uyari_tr: "VISE eklentisidir: önce VISE'i kur. F5'i Kerosene ve Protagonist Swap da kullanır, birlikte kurarsan tuşu birinde değiştir. Kıyafet çıkarma anahtarı içerir.",
        uyari_en: "A VISE plugin: install VISE first. Kerosene and Protagonist Swap also use F5; if you install them together, rebind one. Includes a clothes-off switch.",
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
        uyari_tr: "Insert ile açılır. RTX 40/50 kartlarda larp zaten yerleşik DLSS + FG sunar (OptiScaler gerekmez). bin\\dxgi.dll kullandığı için HelixSR FG ile aynı anda kurulmaz; Menyoo DX12 artık version.dll ile birlikte çalışır.",
        uyari_en: "Opens with Insert. RTX 40/50 cards already have native DLSS + FG in larp (OptiScaler is not needed). Uses bin\\dxgi.dll so it cannot be installed alongside HelixSR FG; it now runs alongside Menyoo DX12 (version.dll).",
    },
    ModTanim {
        id: "delusionfix",
        ad: "DelusionFix (VRAM & CPU)",
        yazar: "DelusionalWizard",
        repo: "DelusionalWizard/Delusion",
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
        // 11.12: yazar deposunu sildi (worldsmithh/WorldSmithTrainerVI 404). Son sürüm (v2026.12.09) Yiğit'in
        // yüklü kopyasından bu depoya kondu; Rampa artık buradan indirir.
        repo: "lordon1a/rampa-modlar",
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
        ad: "TrueKeys (Native Keyboard/Mouse)",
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
        uyari_tr: "Oyun klasörüne kurulur (resmi larp'ta Shift+F10, Gimzzy V4'te Rampa anahtarıyla aç/kapa). VODKA'da VODKA'nın kendi klavye/fare modunu kapatır; ikisi aynı anda açık olamaz, kapatınca VODKA'nın modu geri açılır. En az v0.4.2 gerekir. Rampa çift simge koruması, Gimzzy fare kamerası, yaya G (PUSH) ve motor ön kaldırma (Sol Ctrl / Sol Shift) düzeltmelerini otomatik uygular.",
        uyari_en: "Installs into the game folder (Shift+F10 on official larp, Rampa toggle on Gimzzy V4). On VODKA it turns VODKA's own keyboard/mouse mode off; the two cannot be on together, and disabling TrueKeys puts VODKA's mode back. Needs v0.4.2 or newer. Rampa auto-applies double-prompt guard, Gimzzy mouse camera, on-foot G (PUSH) and motorbike wheelie (LCtrl / LShift) fixes.",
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
        uyari_tr: "Menüsü End ile açılır (Gimzzy'de F7, larp-dilih'te dilih'in MFG Unlocker tuşu Backspace). Oyunda FSR 3.1/XeSS/DLSS upscaling açık, oyunun kendi FG'si kapalıyken menü → XeMFG standalone → 2x–6x. AMD kartlarda da çalışır. Türkçe Yama ile uyumludur; OptiScaler veya HelixSR FG ile aynı anda çalışmaz.",
        uyari_en: "Its menu opens with End (F7 on Gimzzy, Backspace on larp-dilih, dilih's MFG Unlocker key). Enable FSR 3.1/XeSS/DLSS upscaling with in-game FG off, then menu → XeMFG standalone → 2x–6x. Works on AMD cards too. Compatible with the Turkish Patch; does not work alongside OptiScaler or HelixSR FG.",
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
        uyari_tr: "NVIDIA RTX 20/30/40/50 kartlar içindir (AMD kartlarda çökme yapabilir; AMD için standart OptiScaler veya HelixSR FG kullan). Paket açıkken Rampa oyunun kendi kare üretimini kapatır; NVIDIA kartta paketin istediği DLSS ve Reflex Boost'u da ayarlar (AMD/Intel'de ölçekleyici seçimine dokunmaz). Paketi kapatınca eski ayarlarını geri yazar. 8–10 GB kartta akış bütçesini 2500 yap. Türkçe Yama ile uyumludur.",
        uyari_en: "For NVIDIA RTX 20/30/40/50 GPUs (may crash on AMD; use standard OptiScaler or HelixSR FG on AMD). While the bundle is on, Rampa turns the game's own frame generation off; on NVIDIA it also sets the DLSS upscaler and Reflex Boost the bundle needs (on AMD/Intel your upscaler choice is left alone). Turning the bundle off puts yours back. On 8–10 GB cards set the stream budget to 2500. Compatible with the Turkish Patch.",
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
        ad: "DLSS 5 Neural Rendering (One Click)",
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
        uyari_tr: "nvngx_dlssnr.dll modelini kendisi indirip kurar (elle dosya aramak gerekmez). RTX 20–50, 12–16 GB+ VRAM önerilir. OptiScaler / HelixSR / eziogg ile aynı anda kurulmaz; Menyoo DX12 (version.dll) ile birlikte çalışır.",
        uyari_en: "Downloads and installs nvngx_dlssnr.dll automatically (no manual file hunt). RTX 20–50 with 12–16 GB+ VRAM recommended. Cannot run alongside OptiScaler / HelixSR / eziogg; runs alongside Menyoo DX12 (version.dll).",
    },
    ModTanim {
        id: "spotify_radio",
        ad: "Spotify Radio",
        yazar: "alexguale0508",
        repo: "alexguale0508/LARP-SpotifyRadio",
        besleme_env: "RAMPA_MOD_SPOTIFY_BESLEME",
        lisans: "GPL-3.0",
        tus: "Radyo: WKTT",
        kategori: 1,
        renk_hex: "#1ed760",
        yer: Yer::ModsDir,
        aciklama_tr: "Spotify masaüstünde çalan şarkı arabanın radyosunda çalar: istasyon listesinde Spotify Radio, şarkı adı ve sanatçı görünür. Kabinde stereo, dışarıda araçtan gelen yönlü ses. Spotify API anahtarı gerekmez.",
        aciklama_en: "Spotify desktop plays through the car radio: Spotify Radio appears in the station wheel with the track and artist. Stereo in the cabin, directional sound from the car outside. No Spotify API key needed.",
        uyari_tr: "Modun kendi kurucusu açılır: Install'a bas, sonra Set up audio ile Spotify'ı duyulmayan ayrı bir ses çıkışına ver. ViceHook gerekir (Kerosene ile gelir). WKTT istasyonunun yerine geçer; data.rpf ve ttdb_ui.ttpf'i yedekleyip yamalar (~1,3 GB boş alan). Kaldırırken aslı geri konur.",
        uyari_en: "Opens the mod's own setup: press Install, then Set up audio to route Spotify to a separate silent output. Needs ViceHook (comes with Kerosene). Takes the WKTT station slot; backs up and patches data.rpf and ttdb_ui.ttpf (~1.3 GB free space). Uninstall restores the originals.",
    },
    ModTanim {
        id: "vicemon",
        ad: "ViceMon",
        yazar: "PEVsufferer",
        repo: "PEVsufferer/ViceMon",
        besleme_env: "RAMPA_MOD_VICEMON_BESLEME",
        lisans: "GPL-3.0",
        tus: "HUD",
        kategori: 2,
        renk_hex: "#00f5d4",
        yer: Yer::BinDir,
        aciklama_tr: "Oyunun içinde sol üstte küçük performans göstergesi: fps, kare süresi, takılmalar ve VRAM. İstersen FrameView biçiminde CSV kıyas kaydı tutar; ayarları karşılaştırmak için birebir.",
        aciklama_en: "A small performance HUD in the top-left of the game: fps, frame time, stutters and VRAM. Can record FrameView-style CSV benchmarks to compare settings.",
        uyari_tr: "VISE eklentisidir: önce VISE'i kur. Yalnız kare zamanlarını ve VRAM sayaçlarını okur, oyuna dokunmaz.",
        uyari_en: "A VISE plugin: install VISE first. Reads only frame timings and VRAM counters; changes nothing in the game.",
    },
    ModTanim {
        id: "vicecam",
        ad: "ViceCam",
        yazar: "PEVsufferer",
        repo: "PEVsufferer/ViceCam",
        besleme_env: "RAMPA_MOD_VICECAM_BESLEME",
        lisans: "GPL-3.0",
        tus: "F3",
        kategori: 1,
        renk_hex: "#ff2e93",
        yer: Yer::BinDir,
        aciklama_tr: "Serbest kamera: haritada uç, fotoğraf çek, oyuncuyu kameranın olduğu yere ışınla. Kayıtlı noktalar arasında otomatik tur atar, aynı rotayla kıyas yapmak için birebir. Klavye ve kol aynı anda çalışır.",
        aciklama_en: "Free camera: fly over the map, take shots, teleport the player to the camera. Auto-tours saved waypoints, handy for same-route benchmarks. Keyboard and controller work together.",
        uyari_tr: "VISE eklentisidir: önce VISE'i kur. Menü F3; tuşlar ViceCam.ini'den değişir.",
        uyari_en: "A VISE plugin: install VISE first. Menu on F3; rebind keys in ViceCam.ini.",
    },
    ModTanim {
        id: "flyingcars",
        ad: "Flying Cars",
        yazar: "iMex6K",
        repo: "iMex6K/FlyingCarsGTAVI",
        besleme_env: "RAMPA_MOD_UCAN_BESLEME",
        lisans: "MIT",
        tus: "Ctrl+Shift+U",
        kategori: 1,
        renk_hex: "#ffb347",
        yer: Yer::BinDir,
        aciklama_tr: "San Andreas'ın uçan araba hilesi: arabayla havalan, hıza göre kalkış, yatış ve kayma. Telefonda CJ'yi ara ya da Ctrl+Shift+U; kolda yön tuşu kombinasyonu.",
        aciklama_en: "The San Andreas flying cars cheat: take off in any car, with speed-based lift, banking and sliding. Call CJ on the phone or press Ctrl+Shift+U; D-pad combo on controller.",
        uyari_tr: "VISE eklentisidir (Luau script + eklenti): önce VISE'i kur. Oyun sürümü 1.0.2.1 olmalı; başka sürümde yalnız uçuş çalışır.",
        uyari_en: "A VISE plugin (Luau script + plugin): install VISE first. Needs game build 1.0.2.1; on others only the flying works.",
    },
    ModTanim {
        id: "quicksilver",
        ad: "QuicksilverVI",
        yazar: "ApolloVulpez",
        repo: "ApolloVulpez/QuicksilverVI",
        besleme_env: "RAMPA_MOD_QUICKSILVER_BESLEME",
        lisans: "MIT",
        tus: "E",
        kategori: 1,
        renk_hex: "#7cc8ff",
        yer: Yer::BinDir,
        aciklama_tr: "Quicksilver gücü: zamanı 0,05x'e yavaşlatır, Jason ve Lucia gerçek hızda koşar. İsteğe bağlı iz, ağır kütle, dokununca savurma ve duvarı yarıp geçme.",
        aciklama_en: "Quicksilver powers: slows time to 0.05x while Jason and Lucia keep real-time speed. Optional trail, heavy mass, touch ragdoll and smash-through.",
        uyari_tr: "VISE eklentisidir: önce VISE'i kur. Yavaş çekim E; tuş oyunda başka işe yarıyorsa quicksilver.ini'den değiştir. Oyun sürümü 1.0.2.1.",
        uyari_en: "A VISE plugin: install VISE first. Slow motion on E; if the game uses that key, change it in quicksilver.ini. Game build 1.0.2.1.",
    },
    ModTanim {
        id: "achievements",
        ad: "Başarımlar",
        yazar: "Sumo1433",
        repo: "Sumo1433/larp-achievements",
        besleme_env: "RAMPA_MOD_BASARIM_BESLEME",
        lisans: "MIT",
        tus: "F11",
        kategori: 1,
        renk_hex: "#7dffb0",
        yer: Yer::ModsDir,
        aciklama_tr: "Xbox'taki gibi başarımlar: oyun bir başarımı saydığında altta sesli bildirim çıkar. F11 listesi neyi ne zaman aldığını ve başkalarının yüzde kaçının aldığını gösterir.",
        aciklama_en: "Xbox-style achievements: a toast with sound when the game counts one. The F11 list shows what you got and when, and how many others have it.",
        uyari_tr: "Tek DLL, başka mod istemez. Simgeler modla gelmez (Rockstar'ın çizimi); yerlerinde modun amblemi görünür.",
        uyari_en: "One DLL, needs no other mod. Icons don't ship with it (Rockstar art); the mod's emblem shows in their place.",
    },
    ModTanim {
        id: "larpfpv",
        ad: "LarpFPV",
        yazar: "Printathan",
        repo: "Printathan/LarpFPV",
        besleme_env: "RAMPA_MOD_FPV_BESLEME",
        lisans: "GPL-3.0",
        tus: "F4",
        kategori: 1,
        renk_hex: "#ffd23f",
        yer: Yer::ModsDir,
        aciklama_tr: "FPV drone: gerçek Betaflight uçuş kontrolcüsüyle simüle edilmiş dört pervaneli drone'u kolla ya da EdgeTX kumandayla uçur. Analog/dijital görüntü, Betaflight OSD, pervane ve motor sesi.",
        aciklama_en: "FPV drone: fly a simulated quad with a real Betaflight flight controller, on a gamepad or an EdgeTX radio. Analog/digital video, Betaflight OSD, prop and motor sound.",
        uyari_tr: "Tek başına çalışır (mods klasöründen yüklenir). Ayarlar oyunda F4; F4'ü Open All Interiors da kullanır.",
        uyari_en: "Runs on its own (loads from the mods folder). Settings in game on F4; Open All Interiors also uses F4.",
    },
    ModTanim {
        id: "dispatch_life",
        ad: "Dispatch Life",
        yazar: "HUKZSH",
        repo: "HUKZSH/Dispatch-Life",
        besleme_env: "RAMPA_MOD_DISPATCH_BESLEME",
        lisans: "Kişisel",
        tus: "F4",
        kategori: 1,
        renk_hex: "#ffcf5c",
        yer: Yer::BinDir,
        aciklama_tr: "Taksi, pizza, posta, kamyon ve araç teslimi: 5 iş, haritada işaretli 3 galeri ve aldığın araçlar için garaj. Tek dosya, menü F4.",
        aciklama_en: "Taxi, pizza, mail, truck and car delivery: 5 jobs, 3 showrooms marked on the map and a garage for the cars you buy. One file, menu on F4.",
        uyari_tr: "F4 ile açılır. Tüm larp portlarında bin\\hid.dll olarak kurulur; Menyoo DX12 ile birlikte çalışır. Oyun sürümüne bağlıdır: oyun güncellenince mod kendini kapatır ve güncelleme bekler. Yalnız NVIDIA'da test edildi. Kayıt ve log bin\\DispatchLife altında; kayıtlarını yedekle.",
        uyari_en: "Opens with F4. Installs as bin\\hid.dll on every larp port; runs alongside Menyoo DX12. Tied to one game build: after a game update it turns itself off until updated. Tested on NVIDIA only. Save and log live in bin\\DispatchLife; back up your saves.",
    },
];

pub const XESS_REPO: &str = "intel/xess";
pub const XESS_BESLEME_ENV: &str = "RAMPA_MOD_XESS_BESLEME";

/// Rampa'nın XeSS MFG kartı larp-dilih'te: oyuncuyu oyundan atıyor (Discord 09.12 `Rokulza`: "xemfg indirdikten sonra
/// oyundan atmaya başladı", larp-dilih). Kök neden bulunana kadar dilih'e kurulmaz; kuruluysa Rampa oyunu açmadan kapatır
/// (dosyalar .kapali olarak kalır, kart açma anahtarıyla geri açılabilir). eziogg paketi bunun dışında: onun çökmesi
/// paketin şartları sağlanmadığında oluyordu (oyun içi kare üretimi açık, iki MFG Unlocker), Rampa açılışta sağlar
/// (`baslat::eziogg_hazirla`).
fn dilih_xemfg(t: &ModTanim, h: &ModHedef) -> bool {
    t.id == "xemfg" && h.port_ad == "larp-dilih"
}

fn dilih_xemfg_uyarisi() -> String {
    t!(
        "larp-dilih'te XeSS MFG kartı oyundan atıyor: şimdilik kurulmaz, kuruluysa Rampa oyunu açarken kapatır. dilih'te kare üretimi için eziogg paketini (XeMFG + OptiScaler) kullan.",
        "The XeSS MFG card kicks you out of the game on larp-dilih: it won't install for now, and if installed Rampa turns it off at launch. On dilih use the eziogg bundle (XeMFG + OptiScaler) for frame generation."
    )
}

/// eziogg paketi devrede mi: Rampa'nın kaydı açık ve paketin MFG Unlocker'ı (`bin\winmm.dll`) yerinde.
pub fn eziogg_aktif(bin: &Path) -> bool {
    let Ok(m) = fs::read_to_string(bin.join(".rampa-mod-eziogg_xemfg.json")) else {
        return false;
    };
    let Ok(iz) = serde_json::from_str::<Iz>(&m) else {
        return false;
    };
    !iz.pasif && bin.join("winmm.dll").is_file()
}

/// Bu portta oyunu düşürdüğü bilinen MFG modunun nedeni (yoksa `None`).
fn mfg_engeli(t: &ModTanim, h: &ModHedef) -> Option<String> {
    dilih_xemfg(t, h).then(dilih_xemfg_uyarisi)
}

/// Bu portta oyunu düşürdüğü bilinen, açık MFG modlarını kapatır (oyun açılmadan; dosyalar silinmez, `.kapali`
/// olur, kart anahtarıyla geri açılabilir). Döner: kapatılanların adları.
pub fn uyumsuz_mfg_kapat(h: &ModHedef) -> Vec<&'static str> {
    let mut v = Vec::new();
    for id in ["xemfg", "eziogg_xemfg"] {
        let Some(t) = bul(id) else { continue };
        if mfg_engeli(t, h).is_none() {
            continue;
        }
        let d = durum(t, h);
        if d.kurulu && !d.pasif && ac_kapa(t, h, false).is_ok() {
            v.push(t.ad);
        }
    }
    v
}

/// VISE'in bin\plugins ya da bin\scripts klasöründen yüklediği modlar (VISE kurulu değilse kurulmaz).
pub fn vise_eklentisi(id: &str) -> bool {
    matches!(id, "custom_radio" | "open_interiors" | "modmee" | "vicemon" | "vicecam" | "flyingcars" | "quicksilver" | "vise_skate" | "vi_stance")
}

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

/// VISE'in Rampa dışında (kendi Install-VISE.cmd'siyle ya da elle) bin'e koyduğu dosyalar. VISE'in kendi
/// `xinput1_4.dll` yükleyicisi oyunun her açılışında VISE'i yükler; Rampa'nın izi olmadığı için eskiden kart "kurulu
/// değil" görünüyor, Kaldır da hiçbir şey silmiyordu (10.12 Discord Egee: "kaldırıyorum, oyunu açınca kendisi
/// yükleniyor"). Kapalı (`.kapali`) kopyalar da sayılır.
pub fn vise_elle_dosyalari(bin: &Path) -> Vec<PathBuf> {
    let mut v = Vec::new();
    let ekle = |v: &mut Vec<PathBuf>, p: PathBuf| {
        for y in [p.clone(), pasif_yol(&p)] {
            if y.is_file() {
                v.push(y);
            }
        }
    };
    ekle(&mut v, bin.join("vise_core.dll"));
    let xi = bin.join("xinput1_4.dll");
    for y in [xi.clone(), pasif_yol(&xi)] {
        if y.is_file() && vise_yukleyicisi_mi(&y) {
            v.push(y);
        }
    }
    if let Ok(rd) = fs::read_dir(bin.join("plugins")) {
        for e in rd.flatten() {
            let ad = e.file_name().to_string_lossy().to_ascii_lowercase();
            if ad.starts_with("vise-") && (ad.ends_with(".asi") || ad.ends_with(".asi.kapali")) {
                v.push(e.path());
            }
        }
    }
    v
}

/// `xinput1_4.dll` VISE'in kendi yükleyicisi mi: Rampa'nınki değil ve içinde vise_core.dll adı geçiyor (ASCII ya da
/// UTF-16). Başka bir modun yükleyicisine dokunulmaz.
fn vise_yukleyicisi_mi(yol: &Path) -> bool {
    if crate::baslat::bizim_xinput_mi(yol) {
        return false;
    }
    let Ok(b) = fs::read(yol) else { return false };
    let ascii: &[u8] = b"vise_core";
    let genis: Vec<u8> = ascii.iter().flat_map(|c| [*c, 0]).collect();
    let kucuk: Vec<u8> = b.iter().map(|c| c.to_ascii_lowercase()).collect();
    kucuk.windows(ascii.len()).any(|w| w == ascii) || kucuk.windows(genis.len()).any(|w| w == genis.as_slice())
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
    /// Paket kendisi getirdi (Gimzzy/dilih bin\streamline gibi): Rampa güncellemez, kaldırmaz, kapatmaz
    pub paketin: bool,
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
        // Menyoo DX12'nin dxgi.dll'i de bir kez "OptiScaler" geçiriyor (uyumluluk notu): Menyoo OptiScaler sayılmaz
        let menyoo = b.windows(6).any(|w| w.eq_ignore_ascii_case(b"menyoo"));
        !ara(b"gta6-tr-yama") && !menyoo && (ara(b"OptiScaler") || ara(&genis))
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

/// `bin\dxgi.dll`'in sahibi. dxgi.dll, larp / larp-dilih / VODKA exe'lerinin yüklediği tek boş proxy yuvası
/// (09.12 PE import ölçümü: üçü de yalnız dxgi.dll, winmm.dll ve d3d12.dll; winmm MFG Unlocker'ın, d3d12 oyunun):
/// Menyoo DX12, OptiScaler, eziogg, DLSS 5 ve HelixSR FG'den aynı anda yalnız biri olabilir.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DxgiSahibi {
    Yok,
    /// Rampa'nın kurduğu, açık bir kart (id)
    Kart(&'static str),
    Helix,
    ElleOptiScaler,
    Menyoo,
    ReShade,
    Bilinmeyen,
}

pub fn dxgi_sahibi(bin: &Path) -> DxgiSahibi {
    let yol = bin.join("dxgi.dll");
    if !yol.is_file() {
        return DxgiSahibi::Yok;
    }
    for t in KATALOG.iter().filter(|t| t.yer == Yer::BinDir) {
        let Ok(m) = fs::read_to_string(bin.join(format!(".rampa-mod-{}.json", t.id))) else { continue };
        let Ok(iz) = serde_json::from_str::<Iz>(&m) else { continue };
        if !iz.pasif && iz.dosyalar.iter().any(|d| d.eq_ignore_ascii_case("dxgi.dll")) {
            return DxgiSahibi::Kart(t.id);
        }
    }
    if crate::helix::durum(bin).kurulu {
        return DxgiSahibi::Helix;
    }
    if optiscaler_dll_mi(&yol) {
        return DxgiSahibi::ElleOptiScaler;
    }
    let b = fs::read(&yol).unwrap_or_default();
    let ara = |i: &[u8]| b.windows(i.len()).any(|w| w.eq_ignore_ascii_case(i));
    if ara(b"menyoo") {
        DxgiSahibi::Menyoo
    } else if ara(b"reshade") {
        DxgiSahibi::ReShade
    } else {
        DxgiSahibi::Bilinmeyen
    }
}

/// dxgi.dll yuvasını kullanan kartlar.
fn dxgi_karti(id: &str) -> bool {
    matches!(id, "menyoo" | "optiscaler" | "eziogg_xemfg" | "dlss5")
}

/// VODKA'da Menyoo DX12 dxgi.dll yuvasına girmez, `mods\MenyooDX12.dll` olur (11.12 Yiğit: "menyoo ve eziogg neden
/// aynı anda çalışmıyo"): VODKA `mods\`'taki DLL'leri oyun başlamadan kendisi yükler; Menyoo (v3.3.5'ten beri)
/// dxgi.dll'den başka bir adla yüklenince DXGI'yi kendisi kancalar ve `menyooStuff\`'u bir üst klasörde (exe'nin
/// yanında) bulur. dxgi.dll yuvası OptiScaler / eziogg / DLSS 5'e kalır, ikisi birlikte çalışır.
const MENYOO_MODS: &str = "mods/MenyooDX12.dll";

fn menyoo_mods_modu(h: &ModHedef) -> bool {
    h.port_ad == "VODKA" && h.mods_dir.parent() == Some(h.bin_dir.as_path())
}

/// Menyoo DX12 resmi larp portlarında `bin\version.dll` olur: aynı ikili 17 version.dll API'sini
/// dışa aktarır ve `mode=version-proxy` ile çalışır; böylece `dxgi.dll` yuvası OptiScaler / eziogg /
/// DLSS 5 / HelixSR'a kalır (Menyoo README: "version.dll Coexistence Mode, recommended alongside
/// OptiScaler"). VODKA'da mods klasörü, özel portlarda eski dxgi davranışı korunur.
fn menyoo_version_modu(h: &ModHedef) -> bool {
    !menyoo_mods_modu(h) && matches!(h.port_ad.as_str(), "larp" | "Gimzzy" | "larp-dilih")
}

/// `t` bu hedefte dxgi.dll yuvasını kullanıyor mu (VODKA'daki Menyoo mods'a, larp portlarındaki
/// Menyoo version.dll'e gider: ikisi de yuvayı kullanmaz).
fn dxgi_yuvasinda(t: &ModTanim, h: &ModHedef) -> bool {
    if t.id == "menyoo" {
        return !(menyoo_mods_modu(h) || menyoo_version_modu(h));
    }
    dxgi_karti(t.id)
}

/// Kurulumda zip girdisinin hedef yolu: VODKA'da Menyoo'nun dxgi.dll'i `mods\MenyooDX12.dll`,
/// larp portlarında `bin\version.dll` olur.
fn kur_hedefi(t: &ModTanim, h: &ModHedef, raw: &str) -> Option<String> {
    let rel = zip_hedef(t, raw)?;
    if t.id == "menyoo" && rel.eq_ignore_ascii_case("dxgi.dll") {
        if menyoo_mods_modu(h) {
            return Some(MENYOO_MODS.into());
        }
        if menyoo_version_modu(h) {
            return Some("version.dll".into());
        }
    }
    Some(rel)
}

/// VODKA'daki eski Menyoo kurulumunu (`dxgi.dll`) `mods\MenyooDX12.dll`'e taşır, açık/kapalı durumu korunur. Yalnız
/// içeriği Menyoo olan dosyaya dokunur: yuvadaki eziogg / OptiScaler yerinde kalır. Döner: taşındı mı.
pub fn menyoo_modsa_tasi(h: &ModHedef) -> bool {
    if !menyoo_mods_modu(h) {
        return false;
    }
    let Some(t) = bul("menyoo") else { return false };
    let iz_p = iz_yolu(t, h);
    let Some(mut iz) = fs::read_to_string(&iz_p).ok().and_then(|m| serde_json::from_str::<Iz>(&m).ok()) else { return false };
    let Some(i) = iz.dosyalar.iter().position(|d| d.eq_ignore_ascii_case("dxgi.dll")) else { return false };
    let menyoo_mu = |p: &Path| fs::read(p).is_ok_and(|b| b.windows(6).any(|w| w.eq_ignore_ascii_case(b"menyoo")));
    let eski = h.bin_dir.join("dxgi.dll");
    let kaynak = if eski.is_file() && menyoo_mu(&eski) {
        Some(eski.clone())
    } else {
        kapali_kopya(t, "dxgi.dll", &eski).filter(|k| menyoo_mu(k))
    };
    let Some(kaynak) = kaynak else { return false };
    let yeni = h.bin_dir.join(MENYOO_MODS);
    let hedef = if iz.pasif { pasif_yol(&yeni) } else { yeni.clone() };
    if yeni.parent().is_some_and(|u| fs::create_dir_all(u).is_err()) {
        return false;
    }
    let _ = fs::remove_file(&hedef);
    if fs::rename(&kaynak, &hedef).is_err() {
        return false;
    }
    iz.dosyalar[i] = MENYOO_MODS.into();
    fs::write(&iz_p, serde_json::to_string_pretty(&iz).unwrap_or_default()).is_ok()
}

/// Eski Menyoo kurulumunu (`bin\dxgi.dll`) `bin\version.dll`'e taşır (larp portları): dxgi yuvası
/// OptiScaler / eziogg / DLSS 5 / HelixSR'a kalır. Yalnız içeriği Menyoo olan dosyaya dokunur;
/// açık/kapalı durumu korunur. Döner: taşındı mı.
pub fn menyoo_versiona_tasi(h: &ModHedef) -> bool {
    if !menyoo_version_modu(h) {
        return false;
    }
    let Some(t) = bul("menyoo") else { return false };
    let iz_p = iz_yolu(t, h);
    let Some(mut iz) = fs::read_to_string(&iz_p).ok().and_then(|m| serde_json::from_str::<Iz>(&m).ok()) else { return false };
    let Some(i) = iz.dosyalar.iter().position(|d| d.eq_ignore_ascii_case("dxgi.dll")) else { return false };
    let menyoo_mu = |p: &Path| fs::read(p).is_ok_and(|b| b.windows(6).any(|w| w.eq_ignore_ascii_case(b"menyoo")));
    let eski = h.bin_dir.join("dxgi.dll");
    let yeni = h.bin_dir.join("version.dll");
    if yeni.is_file() && menyoo_mu(&yeni) {
        // zaten taşınmış: eski kopyaları temizle, kaydı düzelt
        let _ = fs::remove_file(&eski);
        if let Some(k) = kapali_kopya(t, "dxgi.dll", &eski) {
            let _ = fs::remove_file(k);
        }
    } else {
        let kaynak = if eski.is_file() && menyoo_mu(&eski) {
            Some(eski.clone())
        } else {
            kapali_kopya(t, "dxgi.dll", &eski).filter(|k| menyoo_mu(k))
        };
        let Some(kaynak) = kaynak else { return false };
        if yeni.exists() {
            return false; // başkasının version.dll'i: üstüne yazma
        }
        let hedef = if iz.pasif { pasif_yol(&yeni) } else { yeni.clone() };
        let _ = fs::remove_file(&hedef);
        if fs::rename(&kaynak, &hedef).is_err() {
            return false;
        }
    }
    iz.dosyalar[i] = "version.dll".into();
    fs::write(&iz_p, serde_json::to_string_pretty(&iz).unwrap_or_default()).is_ok()
}

/// `t` kurulurken ya da açılırken Rampa'nın kendiliğinden kapatacağı, aynı yuvadaki açık Rampa kartı
/// (dxgi.dll'i tutan kart ya da OptiScaler'la birlikte çalışmayan XeSS MFG Unlocker). Dosyaları silinmez, `.kapali`
/// olur; kartın anahtarıyla geri açılır. eziogg zaten OptiScaler içerir: OptiScaler kartı onu kapatmaz (mesaj verir).
pub fn yuva_rakibi(t: &ModTanim, h: &ModHedef) -> Option<&'static ModTanim> {
    if !dxgi_yuvasinda(t, h) {
        return None;
    }
    if t.id != "menyoo" && xemfg_aktif(&h.bin_dir) {
        return bul("xemfg");
    }
    match dxgi_sahibi(&h.bin_dir) {
        DxgiSahibi::Kart(id) if id != t.id && !(t.id == "optiscaler" && id == "eziogg_xemfg") => bul(id),
        _ => None,
    }
}

/// Rakip kartı kapatır; kapatılanın adını döner.
pub fn yuvayi_bosalt(t: &ModTanim, h: &ModHedef) -> Result<Option<&'static str>, String> {
    let Some(r) = yuva_rakibi(t, h) else { return Ok(None) };
    ac_kapa(r, h, false)?;
    Ok(Some(r.ad))
}

/// dxgi.dll yuvası Rampa'nın kapatamayacağı bir şeyle doluysa nedenini (dosyanın tam yoluyla) söyler.
fn dxgi_yuva_mesaji(t: &ModTanim, h: &ModHedef) -> Option<String> {
    if yuva_rakibi(t, h).is_some() {
        return None;
    }
    let yol = h.bin_dir.join("dxgi.dll");
    let y = yol.display();
    let kimin = match dxgi_sahibi(&h.bin_dir) {
        DxgiSahibi::Yok => return None,
        DxgiSahibi::Kart("eziogg_xemfg") if t.id == "optiscaler" => {
            return Some(t!(
                "eziogg paketi zaten OptiScaler içerir (oyunda Insert ile açılır); ayrıca kurmana gerek yok.",
                "The eziogg bundle already includes OptiScaler (Insert in game); no need to install it separately."
            ))
        }
        DxgiSahibi::Kart(_) => return None,
        DxgiSahibi::Helix => {
            return Some(t!(
                "HelixSR FG kurulu (aynı dxgi.dll yuvasını kullanır). Önce HelixSR FG'yi kaldır.",
                "HelixSR FG is installed (uses the same dxgi.dll slot). Remove HelixSR FG first."
            ))
        }
        DxgiSahibi::ElleOptiScaler if t.id == "optiscaler" => {
            return Some(t!(
                "OptiScaler bu klasöre elle kurulmuş ({}): Rampa ona dokunmaz, olduğu gibi çalışır. Rampa'nın kurmasını istersen önce o dosyayı sil.",
                "OptiScaler was installed here by hand ({}): Rampa leaves it alone and it works as is. To let Rampa install it, delete that file first.",
                y
            ))
        }
        DxgiSahibi::ElleOptiScaler => t!("elle kurulmuş OptiScaler", "a hand-installed OptiScaler"),
        DxgiSahibi::Menyoo => t!("elle kurulmuş Menyoo", "a hand-installed Menyoo"),
        DxgiSahibi::ReShade => "ReShade".to_string(),
        DxgiSahibi::Bilinmeyen => t!("Rampa'nın tanımadığı bir mod", "a mod Rampa doesn't recognise"),
    };
    Some(t!(
        "{} şu an {} ve Rampa onu kurmamış. {} aynı dxgi.dll yuvasını kullanır, oyun yalnız birini yükler: önce o dosyayı sil ya da adını değiştir.",
        "{} is currently {} that Rampa didn't install. {} uses the same dxgi.dll slot and the game loads only one: delete or rename that file first.",
        y,
        kimin,
        t.ad
    ))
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

/// Mod kurulumunun ezdiği paket dosyasının yedeği: `<ad>.rampa-yedek`.
fn rampa_yedek_yol(yol: &Path) -> PathBuf {
    let mut ad = yol.as_os_str().to_os_string();
    ad.push(".rampa-yedek");
    PathBuf::from(ad)
}

/// Dosya varsa ve salt okunursa bayrağı kaldırır (yoksa ya da yazılamıyorsa sessizce geçer).
fn salt_okunuru_kaldir(yol: &Path) {
    if let Ok(md) = fs::metadata(yol) {
        let mut p = md.permissions();
        if p.readonly() {
            #[allow(clippy::permissions_set_readonly_false)]
            p.set_readonly(false);
            let _ = fs::set_permissions(yol, p);
        }
    }
}

/// Kurucu çıktısı Windows "Erişim engellendi" (os error 5) hatası mı.
fn erisim_engeli_mi(metin: &str) -> bool {
    let m = metin.to_lowercase();
    m.contains("os error 5)") || m.contains("access is denied") || m.contains("erişim engellendi")
}

fn pasif_yol(yol: &Path) -> PathBuf {
    let mut s = yol.as_os_str().to_os_string();
    s.push(".kapali");
    PathBuf::from(s)
}

/// Bir modun kendi adını taşıyan kapalı kopyası (`dxgi.dll.menyoo.kapali`). Aynı dosyayı paylaşan iki mod (Menyoo,
/// OptiScaler, eziogg ve DLSS 5 hep `bin\dxgi.dll`) eskiden aynı `dxgi.dll.kapali`'yı kullanıyordu: biri kapanırken
/// ötekinin kapalı kopyasını silip üstüne yazıyordu (10.12 Yiğit, VODKA: Menyoo açık görünüyor, oyunda OptiScaler yükleniyor).
fn pasif_yol_mod(yol: &Path, id: &str) -> PathBuf {
    let mut s = yol.as_os_str().to_os_string();
    s.push(format!(".{id}.kapali"));
    PathBuf::from(s)
}

/// Kökteki yüklenebilir dosyayı başka bir Rampa modunun izi de listeliyor mu (paylaşılan yuva: dxgi, winmm, libxess…).
fn paylasilan(t: &ModTanim, h: &ModHedef, rel: &str) -> bool {
    let kok = hedef_kok(t, h);
    KATALOG.iter().filter(|o| o.id != t.id && hedef_kok(o, h) == kok).any(|o| {
        fs::read_to_string(iz_yolu(o, h))
            .ok()
            .and_then(|m| serde_json::from_str::<Iz>(&m).ok())
            .is_some_and(|iz| iz.dosyalar.iter().any(|d| d.eq_ignore_ascii_case(rel)))
    })
}

/// dxgi.dll içeriği bu karta ait olabilir mi: Menyoo'nunki Menyoo, OptiScaler ailesininki (OptiScaler, eziogg, DLSS 5)
/// OptiScaler. Başka dosyalar ve tanınmayan içerik için true (karar verilemez, eski davranış).
fn dxgi_bu_kartin_mi(id: &str, rel: &str, yol: &Path) -> bool {
    if !rel.eq_ignore_ascii_case("dxgi.dll") || !yol.is_file() {
        return true;
    }
    // yalnız içerik kesin tanınınca karar verilir: OptiScaler ya da Menyoo değilse (bilinmeyen) engel olmaz
    let menyoo = fs::read(yol).is_ok_and(|b| b.windows(6).any(|w| w.eq_ignore_ascii_case(b"menyoo")));
    let opti = !menyoo && optiscaler_dll_mi(yol);
    match id {
        "menyoo" => !opti || menyoo,
        "optiscaler" | "eziogg_xemfg" | "dlss5" => !menyoo,
        _ => true,
    }
}

/// Modun bu dosyasının kapalı kopyası: önce kendi adlısı, sonra (eski kurulumlar) ortak `.kapali` — o da içerik bu
/// karta uyuyorsa.
fn kapali_kopya(t: &ModTanim, rel: &str, aktif: &Path) -> Option<PathBuf> {
    let kendi = pasif_yol_mod(aktif, t.id);
    if kendi.is_file() {
        return Some(kendi);
    }
    let ortak = pasif_yol(aktif);
    (ortak.is_file() && dxgi_bu_kartin_mi(t.id, rel, &ortak)).then_some(ortak)
}

/// Paylaşılan kök dosyalardan biri kayıp ya da yerinde başka modun dosyası varsa true: kart "kurulu değil" görünür,
/// tek tıkla yeniden kurulur. Yalnız paylaşılan yuvalara bakılır (isteğe bağlı dosyaları yanlışlıkla bozuk saymasın).
fn paylasim_bozuk(t: &ModTanim, h: &ModHedef, iz: &Iz) -> bool {
    let kok = hedef_kok(t, h);
    iz.dosyalar.iter().filter(|r| !r.contains('/') && !r.contains('\\') && yuklenebilir_mi(r)).filter(|r| paylasilan(t, h, r)).any(|rel| {
        let aktif = kok.join(rel);
        if iz.pasif {
            kapali_kopya(t, rel, &aktif).is_none()
        } else {
            !aktif.is_file() || !dxgi_bu_kartin_mi(t.id, rel, &aktif)
        }
    })
}

/// Eski hatanın bıraktığı durumu düzeltir: `bin\dxgi.dll` kapalı görünen bir kartın dosyasıysa (açık kart başka içerik
/// bekliyor) kendi adlı kapalı kopyasına taşınır; yuva boşalır, açık kart "yeniden kur" der. Döner: düzeltildi mi.
pub fn paylasim_onar(h: &ModHedef) -> bool {
    // larp portlarında eski Menyoo dxgi.dll'i version.dll'e taşı (dxgi yuvası OptiScaler'a kalsın)
    let _ = menyoo_versiona_tasi(h);
    let yol = h.bin_dir.join("dxgi.dll");
    if !yol.is_file() {
        return false;
    }
    let izler: Vec<(&'static ModTanim, Iz)> = KATALOG
        .iter()
        .filter(|t| dxgi_karti(t.id))
        .filter_map(|t| {
            let iz = fs::read_to_string(iz_yolu(t, h)).ok().and_then(|m| serde_json::from_str::<Iz>(&m).ok())?;
            iz.dosyalar.iter().any(|d| d.eq_ignore_ascii_case("dxgi.dll")).then_some((t, iz))
        })
        .collect();
    // dosya açık bir karta uyuyorsa sorun yok
    if izler.iter().any(|(t, iz)| !iz.pasif && dxgi_bu_kartin_mi(t.id, "dxgi.dll", &yol)) {
        return false;
    }
    // uyan, kapalı ve kapalı kopyası olmayan kart: dosya onundur
    let Some((sahip, _)) = izler.iter().find(|(t, iz)| {
        iz.pasif && dxgi_bu_kartin_mi(t.id, "dxgi.dll", &yol) && kapali_kopya(t, "dxgi.dll", &yol).is_none()
    }) else {
        return false;
    };
    fs::rename(&yol, pasif_yol_mod(&yol, sahip.id)).is_ok()
}

/// Açılış doktoru (10.12 Yiğit: "Rampa kendi kendini döndürebilsin"): oyun kapalıyken her açılışta mod kayıtlarını
/// dosyaların gerçek durumuyla karşılaştırır. Dar ve güvenli: dosya taşımaz (dxgi onarımı hariç, o da mevcut
/// `paylasim_onar`), yalnız çelişen açık/kapalı kaydını düzeltir. Döner: yapılan düzeltmeler (oyuncuya ve loga).
///   1. dxgi.dll yuvasında kapalı kartın dosyası yerindeyse kendi kapalı kopyasına alınır (`paylasim_onar`).
///   2. Kaydı "açık" diyen ama yüklenebilir dosyalarının hiçbiri yerinde olmayan, hepsinin kapalı kopyası duran mod
///      gerçekte kapalıdır: kaydı kapalı yapılır (kart doğru anahtarı gösterir, Rampa yanlış "açık" sanmaz).
pub fn doktor(h: &ModHedef) -> Vec<String> {
    let mut v = Vec::new();
    if menyoo_modsa_tasi(h) {
        v.push(t!(
            "Menyoo DX12 mods klasörüne taşındı: artık eziogg / OptiScaler ile birlikte çalışır",
            "moved Menyoo DX12 to the mods folder: it now runs alongside eziogg / OptiScaler"
        ));
    }
    if menyoo_versiona_tasi(h) {
        v.push(t!(
            "Menyoo DX12 version.dll'e taşındı: dxgi yuvası OptiScaler / eziogg / DLSS 5 için boşaldı",
            "moved Menyoo DX12 to version.dll: the dxgi slot is free for OptiScaler / eziogg / DLSS 5"
        ));
    }
    if paylasim_onar(h) {
        v.push(t!("dxgi.dll yuvası düzeltildi (kapalı modun dosyası yerinde kalmıştı)", "fixed the dxgi.dll slot (a disabled mod's file was still in place)"));
    }
    for t in KATALOG.iter() {
        let yol = iz_yolu(t, h);
        let Some(mut iz) = fs::read_to_string(&yol).ok().and_then(|m| serde_json::from_str::<Iz>(&m).ok()) else { continue };
        if iz.pasif {
            continue;
        }
        let kok = hedef_kok(t, h);
        let dll: Vec<&String> = iz.dosyalar.iter().filter(|r| yuklenebilir_mi(r)).collect();
        if dll.is_empty() {
            continue;
        }
        let hepsi_kapali = dll.iter().all(|rel| {
            let a = kok.join(rel.as_str());
            let a_bu = a.is_file() && dxgi_bu_kartin_mi(t.id, rel, &a);
            !a_bu && kapali_kopya(t, rel, &a).is_some()
        });
        if hepsi_kapali {
            iz.pasif = true;
            if fs::write(&yol, serde_json::to_string_pretty(&iz).unwrap_or_default()).is_ok() {
                v.push(t!("{} kapalıydı ama açık görünüyordu: kaydı düzeltildi", "{} was off but showed as on: fixed its record", t.ad));
            }
        }
    }
    v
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
        "x3gps" => &["x3gps.ini"],
        "custom_radio" => &["plugins/gta6-custom-radio/radio.ini"],
        "vicecam" => &["plugins/ViceCam.ini", "ViceCam.ini"],
        "vicemon" => &["plugins/ViceMon.ini", "ViceMon.ini"],
        "flyingcars" => &["plugins/FlyingCars/FlyingCars.ini"],
        "quicksilver" => &["quicksilver.ini"],
        "achievements" => &["achievements/config.ini", "config.ini"],
        "larpfpv" => &["LarpFPV/mods/larp_fpv.toml"],
        "vise_skate" => &["plugins/vise-skate.ini"],
        "vi_stance" => &["vise.ini"],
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
    if t.id == crate::spotify::ID {
        return spotify_durum(t, h);
    }
    if t.id == SKATE_ID {
        return skate_durum(t, h);
    }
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
                paketin: false,
            };
        };
        let iz = iz_yolu(t, h);
        if let Ok(m) = fs::read_to_string(&iz) {
            if let Ok(k) = serde_json::from_str::<Iz>(&m) {
                let cakisma = if h.port_ad == "VODKA" && !truekeys_vodka_kurulu_destek(h, &k.surum) {
                    t!(
                        "VODKA'da TrueKeys için en az v0.4.2 gerekir (kurulu: {}). Modlar'da Güncelle'ye bas.",
                        "TrueKeys needs v0.4.2 or newer for VODKA (installed: {}). Press Update in Mods.",
                        k.surum
                    )
                } else {
                    String::new()
                };
                return ModDurum {
                    kurulu: true,
                    pasif: k.pasif,
                    surum: k.surum,
                    cakisma,
                    ayar_dosyasi: ayar_dosyasi(t, h),
                    paketin: false,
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
                paketin: false,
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
                        paketin: false,
                    };
                }
            }
        }
        if crate::mfg::streamline_var(&h.bin_dir) {
            // Rampa'nın izi yok: paket kendisi getirdi (Gimzzy'nin son paketi, larp-dilih). Discord 09.12: kart
            // "Güncelle" gösteriyor, basınca "Rampa koymamış; dokunmuyorum" diyordu
            let rampa_koydu = h.bin_dir.join("streamline").join(crate::mfg::SL_IZ).is_file();
            return ModDurum {
                kurulu: true,
                pasif: false,
                surum: if rampa_koydu { t!("kurulu", "installed") } else { t!("paketle geldi", "bundled") },
                cakisma: String::new(),
                ayar_dosyasi: None,
                paketin: !rampa_koydu,
            };
        }
        return ModDurum::default();
    }
    let iz = iz_yolu(t, h);
    if let Ok(m) = fs::read_to_string(&iz) {
        if let Ok(k) = serde_json::from_str::<Iz>(&m) {
            // paylaşılan dosyası kayıp ya da başka modunki: kurulu sayılmaz, tek tıkla yeniden kurulur
            if paylasim_bozuk(t, h, &k) {
                return ModDurum::default();
            }
            // Kurulu kartta uyarı (düğmeyi kilitlemez): XeMFG ile OptiScaler birlikte devredeyse XeMFG çalışmaz
            let cakisma = if let Some(e) = mfg_engeli(t, h) {
                e
            } else if !k.pasif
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
                paketin: false,
            };
        }
    }
    if t.id == "vise" {
        let elle = vise_elle_dosyalari(&h.bin_dir);
        if !elle.is_empty() {
            return ModDurum {
                kurulu: true,
                pasif: !elle.iter().any(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("dll") || x.eq_ignore_ascii_case("asi"))),
                surum: elle_surum(),
                cakisma: String::new(),
                ayar_dosyasi: ayar_dosyasi(t, h),
                paketin: false,
            };
        }
    }
    let mut cakisma = String::new();
    if let Some(e) = mfg_engeli(t, h) {
        cakisma = e;
    } else if vise_eklentisi(t.id) && !h.bin_dir.join("vise_core.dll").is_file() {
        cakisma = t!(
            "Bu bir VISE eklentisi: önce Modlar'dan VISE'i kur (ya da kapalıysa aç).",
            "This is a VISE plugin: install VISE from Mods first (or turn it on if it is off)."
        );
    } else if t.id == "delusionfix" && h.port_ad != "larp" {
        cakisma = if h.port_ad == "larp-dilih" {
            t!(
                "DelusionFix kendi larp.exe'sini kurar; larp-dilih'in larp.exe'sinin yerine geçer ve dilih'in düzeltmeleri ile shader hazırlığı gider. larp-dilih'e kurulmaz.",
                "DelusionFix installs its own larp.exe; it would replace larp-dilih's larp.exe and drop dilih's fixes and shader preparation. It won't install on larp-dilih."
            )
        } else {
            t!(
                "DelusionFix yalnız resmi larp paketi içindir; Gimzzy veya özel portun üstüne kurulmaz.",
                "DelusionFix is for the official larp package only; it will not overwrite Gimzzy or custom ports."
            )
        };
    } else if t.id == "xemfg" && crate::helix::durum(&h.bin_dir).kurulu {
        cakisma = t!(
            "HelixSR FG kurulu: XeSS MFG Unlocker ile aynı anda çalışmaz. Önce HelixSR FG'yi kaldır.",
            "HelixSR FG is installed: it cannot run alongside XeSS MFG Unlocker. Remove HelixSR FG first."
        );
    } else if t.id == "xemfg" && optiscaler_aktif(&h.bin_dir) {
        cakisma = xemfg_optiscaler_uyarisi();
    } else if dxgi_yuvasinda(t, h) {
        // Aynı yuvadaki Rampa kartı (Menyoo/OptiScaler/eziogg/DLSS 5/XeSS MFG) engel değil: kurarken Rampa onu kapatır
        // (`yuvayi_bosalt`). Engel yalnız Rampa'nın kurmadığı, kapatamayacağı dosya.
        if crate::helix::durum(&h.bin_dir).kurulu {
            cakisma = t!(
                "HelixSR FG kurulu (aynı dxgi.dll slotunu kullanır). Önce HelixSR FG'yi kaldır.",
                "HelixSR FG is installed (uses the same dxgi.dll slot). Remove HelixSR FG first."
            );
        } else if h.bin_dir.join("dxgi.dll").exists() && yuva_rakibi(t, h).is_none() {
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
                dxgi_yuva_mesaji(t, h).unwrap_or_default()
            };
        }
    }
    ModDurum {
        kurulu: false,
        pasif: false,
        surum: String::new(),
        cakisma,
        ayar_dosyasi: None,
        paketin: false,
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
    if t.id == "menyoo" {
        menyoo_modsa_tasi(h);
        menyoo_versiona_tasi(h);
    }
    let iz_p = iz_yolu(t, h);
    if t.id == "vise" && !iz_p.is_file() {
        // elle kurulmuş VISE: çekirdeği, kendi yükleyicisi ve menü eklentileri birlikte .kapali olur / geri açılır
        for y in vise_elle_dosyalari(&h.bin_dir) {
            let kapali_mi = y.extension().is_some_and(|x| x.eq_ignore_ascii_case("kapali"));
            let hedef = if acik && kapali_mi {
                y.with_extension("")
            } else if !acik && !kapali_mi {
                pasif_yol(&y)
            } else {
                continue;
            };
            if hedef.exists() {
                continue;
            }
            fs::rename(&y, &hedef).map_err(|e| t!("Değiştirilemedi (oyun açık olabilir): {e}", "Could not change it (game may be running): {e}"))?;
        }
        return Ok(());
    }
    if t.id == crate::spotify::ID {
        // yalnız eklenti DLL'i: yardımcı exe'leri o başlatır; kurucunun dosyalarına ve oyun kaynaklarına dokunulmaz
        let kok = crate::spotify::larp_koku(&h.bin_dir).ok_or_else(|| t!("larp klasörü bulunamadı.", "larp folder not found."))?;
        let mods = crate::spotify::mods_dir(&kok);
        let (dll, kapali) = (mods.join(crate::spotify::DLL), pasif_yol(&mods.join(crate::spotify::DLL)));
        if acik {
            crate::spotify::dll_ac(&mods)?;
        } else if dll.is_file() {
            let _ = fs::remove_file(&kapali);
            fs::rename(&dll, &kapali)
                .map_err(|e| t!("Kapatılamadı (oyun açık olabilir): {e}", "Could not disable (game may be running): {e}"))?;
        }
        if let Some(mut iz) = fs::read_to_string(&iz_p).ok().and_then(|m| serde_json::from_str::<Iz>(&m).ok()) {
            iz.pasif = !acik;
            let _ = fs::write(&iz_p, serde_json::to_string_pretty(&iz).unwrap_or_default());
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
        let mut iz = fs::read_to_string(&iz_p)
            .ok()
            .and_then(|m| serde_json::from_str::<Iz>(&m).ok())
            .unwrap_or_else(|| Iz {
                surum: t!("elle", "manual"),
                dosyalar: vec!["amd_fidelityfx_loader_xbox.dll".into(), "input_icons_truekeys.gfx".into()],
                pasif: kapali.is_file(),
            });
        let vodka_destek = truekeys_vodka_kurulu_destek(h, &iz.surum);
        if acik && h.port_ad == "VODKA" && !vodka_destek {
            return Err(t!(
                "VODKA'da TrueKeys için en az v0.4.2 gerekir (kurulu: {}). Modlar'da Güncelle'ye bas.",
                "TrueKeys needs v0.4.2 or newer for VODKA (installed: {}). Press Update in Mods.",
                iz.surum
            ));
        }
        // Kapatırken VODKA'nın kendi klavye/fare modunu geri aç: yoksa ikisi de kapalı kalır.
        if !acik {
            truekeys_vodka_geri_al(h);
        }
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
        if acik && h.port_ad == "VODKA" && vodka_destek {
            truekeys_vodka_hazirla(h)?;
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
    if acik && t.id == "eziogg_xemfg" {
        crate::yama::mods_a_tasi(&h.bin_dir);
    }
    if acik && iz.pasif && paylasim_bozuk(t, h, &iz) {
        return Err(t!(
            "{} dosyası kayıp (başka bir mod yerini almış). Kartı kaldırıp yeniden kur.",
            "{}'s file is missing (another mod took its place). Remove the card and install it again.",
            t.ad
        ));
    }
    if acik && dxgi_yuvasinda(t, h) && iz.pasif {
        // Aynı yuvadaki açık Rampa kartı kendiliğinden kapanır; kalan engel Rampa'nın kurmadığı dosya
        yuvayi_bosalt(t, h)?;
        if crate::helix::durum(&h.bin_dir).kurulu || h.bin_dir.join("dxgi.dll").exists() {
            return Err(dxgi_yuva_mesaji(t, h).unwrap_or_else(|| {
                t!(
                    "bin klasöründe başka bir dxgi.dll var ({}). Önce onu kaldır.",
                    "Another dxgi.dll is in bin ({}). Remove it first.",
                    h.bin_dir.join("dxgi.dll").display()
                )
            }));
        }
    }
    for rel in &iz.dosyalar {
        if !yuklenebilir_mi(rel) || rel.contains("..") {
            continue;
        }
        let aktif_p = kok.join(rel);
        let ortak = paylasilan(t, h, rel);
        if acik {
            if let Some(kapali_p) = kapali_kopya(t, rel, &aktif_p) {
                if !aktif_p.exists() {
                    fs::rename(&kapali_p, &aktif_p)
                        .map_err(|e| t!("Etkinleştirilemedi: {e}", "Could not enable: {e}"))?;
                }
            }
        } else if aktif_p.is_file() && (!ortak || dxgi_bu_kartin_mi(t.id, rel, &aktif_p)) {
            // paylaşılan dosyanın kapalı kopyası modun kendi adını taşır: başka modun kopyası asla silinmez
            let kapali_p = if ortak { pasif_yol_mod(&aktif_p, t.id) } else { pasif_yol(&aktif_p) };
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
    // Spotify Radio'nun kurulum günlüğü LARP kökünde (mods'ta değil): kaldırıcı oyun kaynaklarını onunla geri koyar
    let (eg, yg) = (eski.dir.join(crate::spotify::GUNLUK), yeni.dir.join(crate::spotify::GUNLUK));
    if eg.is_file() && !yg.exists() && crate::spotify::kurulu_dll(&ym).is_some() {
        let _ = fs::copy(&eg, &yg);
    }
    let (eb, yb) = (eski.bin(), yeni.bin());
    // bin'e kurulan bütün kart modları izleriyle (09.12: XeMFG/OptiScaler taşınmamıştı, dilih'te Insert çalışmadı).
    // Yenisinde dosyalarından biri varsa (paketle geldi) dokunulmaz
    for t in KATALOG.iter().filter(|t| t.yer == Yer::BinDir) {
        if iz_tasi(t.id, &eb, &yb) {
            v.push(t.ad.to_string());
        } else if iz_ayar_tamamla(t.id, &eb, &yb) > 0 && !v.contains(&t.ad.to_string()) {
            v.push(t.ad.to_string());
        }
    }
    v
}

/// Mod iki klasörde de kuruluysa, yenisinde eksik kalan ayar dosyalarını (DLL/ASI olmayanlar) eskisinden kopyalar;
/// var olana dokunmaz. 0.6.56-0.6.59'un taşıması kapalı modun ayarlarını almıyordu. Döner: kopyalanan sayısı.
pub fn iz_ayar_tamamla(id: &str, ek: &Path, yk: &Path) -> usize {
    if ek == yk {
        return 0;
    }
    let oku = |d: &Path| fs::read_to_string(d.join(format!(".rampa-mod-{id}.json"))).ok().and_then(|m| serde_json::from_str::<Iz>(&m).ok());
    let (Some(e), Some(y)) = (oku(ek), oku(yk)) else { return 0 };
    let mut n = 0;
    for rel in y.dosyalar.iter().filter(|r| e.dosyalar.contains(r)) {
        let Some(rel) = guvenli_yol(rel) else { continue };
        let rel_s = rel.replace('\\', "/");
        if yuklenebilir_mi(&rel_s) {
            continue;
        }
        let (k, h) = (ek.join(&rel), yk.join(&rel));
        // OptiScaler kendi varsayılan ini'sini yazmışsa (kare üretimi yok) eskisindeki XeFG ayarı geri gelir; yenisi yedeklenir
        let fg = |p: &Path| fs::read_to_string(p).is_ok_and(|m| m.lines().any(|l| {
            let l = l.replace(' ', "").to_ascii_lowercase();
            l == "fgoutput=xefg"
        }));
        let ayarsiz_opti = rel_s.eq_ignore_ascii_case("OptiScaler.ini") && h.is_file() && fg(&k) && !fg(&h);
        if ayarsiz_opti {
            let _ = fs::copy(&h, h.with_extension("ini.rampa-yedek"));
            let _ = fs::remove_file(&h);
        }
        if k.is_file() && !h.exists() && h.parent().is_some_and(|u| fs::create_dir_all(u).is_ok()) && fs::copy(&k, &h).is_ok() {
            n += 1;
        }
    }
    n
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
        // modun kendi dosyası: açıksa yerindeki, kapalıysa kendi adlı ya da ortak kapalı kopyası; paylaşılan dxgi'de
        // içerik bu karta uymalı (eski hatada Menyoo'nun izi OptiScaler'ı gösteriyordu, yeni porta yanlış dosya gidiyordu)
        let rel_s = rel.replace('\\', "/");
        // kapalı modda yalnız yüklenebilir DLL/ASI'lerin adı değişir; ayar dosyaları (OptiScaler.ini, RTXMFG-Universal.json…)
        // yerinde durur (10.12: kapalı eziogg 0.5.1'e ayarsız taşındı, OptiScaler'da kare üretimi "None" çıktı)
        let ayar_gibi = !yuklenebilir_mi(&rel_s) || rel_s.contains('/');
        let adaylar = if iz.pasif {
            let mut v = vec![pasif_yol_mod(&a, id), pasif_yol(&a)];
            if ayar_gibi {
                v.push(a.clone());
            }
            v
        } else {
            vec![a.clone(), pasif_yol(&a)]
        };
        if let Some(k) = adaylar.into_iter().find(|p| p.is_file() && dxgi_bu_kartin_mi(id, &rel_s, p)) {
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

/// Rampa dışında kurulmuş modun sürüm yazısı (sürümü bilinmez; kendiliğinden güncellenmez).
fn elle_surum() -> String {
    t!("elle kurulmuş", "installed manually")
}

/// Bir mod arka planda kendiliğinden güncellenebilir mi:
/// kurulu + aktif (pasif değil) + çakışmasız + gerçekten daha yeni sürüm var + `delusionfix` değil
/// (`delusionfix` larp.exe değiştirip shader yeniden derlettiği için kullanıcı isteğiyle güncellenir).
pub fn oto_guncellenir_mi(t: &ModTanim, d: &ModDurum, son_tag: &str) -> bool {
    if !d.kurulu || d.pasif || d.paketin || !d.cakisma.is_empty() || d.surum.is_empty() || son_tag.is_empty() {
        return false;
    }
    // Spotify Radio'nun güncellemesi kurucuda kullanıcının tıklamasını ister: kendiliğinden açılmaz
    if t.id == "delusionfix" || t.id == crate::spotify::ID || t.id == SKATE_ID || d.surum == elle_surum() {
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
        "dispatch_life" => s
            .assets
            .iter()
            .find(|v| {
                let n = v.name.to_ascii_lowercase();
                n.ends_with(".zip") && n.starts_with("dispatchlife")
            })
            .or_else(|| {
                s.assets.iter().find(|v| {
                    let n = v.name.to_ascii_lowercase();
                    n.ends_with(".zip") && n.contains("dispatch")
                })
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

/// VISE eklenti zip'inden yalnız `kok` (plugins/ ya da scripts/) altındaki dosyalar: zip kökünde ya da tek üst
/// klasörün içinde olabilir ("GTA6-Custom-Radio/plugins/...").
fn vise_agaci(norm: &str, kok: &str) -> Option<String> {
    let r = if norm.starts_with(kok) { norm } else { kok_soy(norm) };
    let r = guvenli_yol(r)?;
    r.starts_with(kok).then_some(r)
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
        "x3gps" => {
            let lc = norm.to_ascii_lowercase();
            let ad = lc.rsplit('/').next().unwrap_or("");
            match ad {
                "x3gps.dll" => Some("x3GPS.dll".into()),
                "x3gps.ini" => Some("x3gps.ini".into()),
                _ => None,
            }
        }
        "dispatch_life" => {
            // zip'te hid.dll + README/LICENSE: bin'e yalnız hid.dll kurulur
            let r = guvenli_yol(&norm)?;
            r.rsplit('/')
                .next()?
                .eq_ignore_ascii_case("hid.dll")
                .then(|| "hid.dll".into())
        }
        // VISE eklentileri: zip'in (varsa ilk klasörü atılarak) plugins/ ya da scripts/ ağacı; kaynak, görsel, belge atlanır
        "custom_radio" | "modmee" => vise_agaci(&norm, "plugins/"),
        "open_interiors" => vise_agaci(&norm, "scripts/"),
        // ViceMon / ViceCam: zip kökünde tek .asi → bin\plugins
        "vicemon" | "vicecam" => {
            let r = guvenli_yol(&norm)?;
            let ad = r.rsplit('/').next()?;
            ad.to_ascii_lowercase().ends_with(".asi").then(|| format!("plugins/{ad}"))
        }
        // VI-Stance: plugins/vi-stance.asi + plugins/vi-stance/ (ui şablonu, belgeler)
        "vi_stance" => vise_agaci(&norm, "plugins/"),
        // Flying Cars: bin/plugins/* + bin/scripts/FlyingCars.luau
        "flyingcars" => vise_agaci(&norm, "plugins/").or_else(|| vise_agaci(&norm, "scripts/")),
        // QuicksilverVI: plugins/quicksilver.asi + kökte quicksilver.ini (bin\quicksilver.ini)
        "quicksilver" => {
            if norm.eq_ignore_ascii_case("quicksilver.ini") || norm.to_ascii_lowercase().ends_with("/quicksilver.ini") {
                Some("quicksilver.ini".into())
            } else {
                vise_agaci(&norm, "plugins/")
            }
        }
        // Başarımlar: mods/Achievements.dll + mods/achievements/*; simge indiren .bat atlanır
        "achievements" => {
            let rel = norm.strip_prefix("mods/")?;
            let r = guvenli_yol(rel)?;
            (!r.to_ascii_lowercase().ends_with(".bat")).then_some(r)
        }
        // LarpFPV: Larp/mods/LarpFPV.dll + Larp/mods/LarpFPV/* (lisanslar, README atlanır)
        "larpfpv" => {
            let lc = norm.to_ascii_lowercase();
            let pos = lc.find("mods/")?;
            guvenli_yol(&norm[pos + 5..])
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
        || lc == "x3gps.ini"
        || lc.ends_with("gta6-custom-radio/radio.ini")
        || lc.ends_with("gta6-custom-radio/youtube.txt")
        || lc == "plugins/vicecam.ini"
        || lc == "plugins/vicecamwaypoints.ini"
        || lc == "plugins/vicemon.ini"
        || lc == "plugins/flyingcars/flyingcars.ini"
        || lc == "quicksilver.ini"
        || lc == "achievements/config.ini"
        || lc == "larpfpv/mods/larp_fpv.toml"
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

// ---- TrueKeys + VODKA ------------------------------------------------------
//
// TrueKeys, VODKA portunun yerleşik klavye/fare moduyla aynı oyun girdisini yazar; ikisi aynı anda
// açık olamaz. TrueKeys 0.4.2+ kurucusu `--vodka` ile VODKA'nın `bindings.ini` dosyasına
// `Enabled = 0  # truekeys; before: ...` yazar ve `truekeys.ini`ye `vodka = on` koyar. 0.4.1 ve
// öncesi VODKA'yı bilmez. Rampa bu yüzden: VODKA seçiliyse `--vodka`, değilse `--no-vodka` geçer;
// kapatma/kaldırmada VODKA'nın satırını geri koyar. Aşağıdaki satır biçimi TrueKeys'in kendi
// `installer/src/vodka.rs` ve `crates/controls/src/vodka.rs` dosyalarıyla birebir aynıdır.

const TK_VODKA_NOTE: &str = "# truekeys; before: ";
const TK_VODKA_UNSET: &str = "not set";

/// TrueKeys sürümü VODKA seçeneğini biliyor mu? (v0.4.2+)
pub fn truekeys_vodka_destekler(surum: &str) -> bool {
    let s = surum.trim().trim_start_matches(['v', 'V']);
    let mut it = s.split(|c: char| !c.is_ascii_digit());
    let a = it.next().and_then(|x| x.parse::<u32>().ok());
    let b = it.next().and_then(|x| x.parse::<u32>().ok());
    let c = it.next().and_then(|x| x.parse::<u32>().ok()).unwrap_or(0);
    match (a, b) {
        (Some(a), Some(b)) => (a, b, c) >= (0, 4, 2),
        _ => false,
    }
}

fn tk_flag(deger: &str) -> Option<bool> {
    match deger.trim().to_ascii_lowercase().as_str() {
        "1" | "on" | "true" | "yes" => Some(true),
        "0" | "off" | "false" | "no" => Some(false),
        _ => None,
    }
}

/// VODKA `bindings.ini` içindeki son `Enabled` satırı (VODKA sonuncuyu okur).
fn tk_enabled_satiri(satirlar: &[&str]) -> Option<(usize, String)> {
    satirlar.iter().enumerate().rev().find_map(|(i, l)| {
        let kod = l.split('#').next().unwrap_or("").trim();
        let (k, v) = kod.split_once('=')?;
        k.trim().eq_ignore_ascii_case("Enabled").then(|| (i, v.trim().to_string()))
    })
}

/// VODKA'nın kendi klavye/fare modu açık mı (satır yoksa varsayılan açık).
fn tk_vodka_modu_acik(metin: &str) -> bool {
    let satirlar: Vec<&str> = metin.trim_start_matches('\u{FEFF}').lines().collect();
    tk_enabled_satiri(&satirlar).is_none_or(|(_, v)| tk_flag(&v) != Some(false))
}

fn tk_split(metin: &str) -> (&str, &str, &str) {
    let bom = if metin.starts_with('\u{FEFF}') { "\u{FEFF}" } else { "" };
    let eol = if metin.contains("\r\n") { "\r\n" } else { "\n" };
    (bom, eol, &metin[bom.len()..])
}

/// `bindings.ini` metninde VODKA'nın modunu kapatır; zaten kapalıysa `None`.
fn tk_vodka_kapat(metin: &str) -> Option<String> {
    if !tk_vodka_modu_acik(metin) {
        return None;
    }
    let (bom, eol, govde) = tk_split(metin);
    let mut satirlar: Vec<String> = govde.lines().map(String::from).collect();
    let refs: Vec<&str> = satirlar.iter().map(String::as_str).collect();
    match tk_enabled_satiri(&refs) {
        Some((i, _)) => satirlar[i] = format!("Enabled = 0  {TK_VODKA_NOTE}{}", satirlar[i].trim_end()),
        None => satirlar.insert(0, format!("Enabled = 0  {TK_VODKA_NOTE}{TK_VODKA_UNSET}")),
    }
    let mut out = bom.to_string();
    for l in satirlar {
        out.push_str(&l);
        out.push_str(eol);
    }
    Some(out)
}

/// TrueKeys'in yazdığı `Enabled` satırını geri koyar; dosyada izi yoksa `None`.
fn tk_vodka_geri_al(metin: &str) -> Option<String> {
    if !metin.contains(TK_VODKA_NOTE) {
        return None;
    }
    let (bom, eol, govde) = tk_split(metin);
    let mut out = bom.to_string();
    for l in govde.lines() {
        match l.split_once(TK_VODKA_NOTE) {
            Some((_, before)) if before.trim() == TK_VODKA_UNSET => {}
            Some((_, before)) => {
                out.push_str(before);
                out.push_str(eol);
            }
            None => {
                out.push_str(l);
                out.push_str(eol);
            }
        }
    }
    Some(out)
}

/// `truekeys.ini [options]` içinde `vodka` satırı var mı (0.4.2+ göstergesi).
fn truekeys_vodka_ini_var(metin: &str) -> bool {
    let mut options = false;
    for l in metin.lines() {
        let kod = l.split('#').next().unwrap_or("").trim();
        if kod.starts_with('[') {
            options = kod
                .trim_start_matches('[')
                .trim_end_matches(']')
                .split(':')
                .next()
                .unwrap_or("")
                .trim()
                .eq_ignore_ascii_case("options");
        } else if options && kod.split_once('=').is_some_and(|(k, _)| k.trim() == "vodka") {
            return true;
        }
    }
    false
}

/// `truekeys.ini [options]` içine `vodka = on/off` yazar (satır varsa değiştirir, yoksa ekler).
fn truekeys_vodka_ini_yaz(metin: &str, acik: bool) -> String {
    let istenen = format!("vodka = {}", if acik { "on" } else { "off" });
    let (bom, eol, govde) = tk_split(metin);
    let mut satirlar: Vec<String> = govde.lines().map(String::from).collect();
    let mut options = false;
    let mut header = None;
    let mut at = None;
    for (i, l) in satirlar.iter().enumerate() {
        let kod = l.split('#').next().unwrap_or("").trim();
        if kod.starts_with('[') {
            options = kod
                .trim_start_matches('[')
                .trim_end_matches(']')
                .split(':')
                .next()
                .unwrap_or("")
                .trim()
                .eq_ignore_ascii_case("options");
            if options && header.is_none() {
                header = Some(i);
            }
        } else if options && kod.split_once('=').is_some_and(|(k, _)| k.trim() == "vodka") {
            at = Some(i);
        }
    }
    match (at, header) {
        (Some(i), _) => satirlar[i] = istenen,
        (None, Some(h)) => satirlar.insert(h + 1, istenen),
        (None, None) => {
            satirlar.insert(0, istenen);
            satirlar.insert(0, "[options]".into());
        }
    }
    let mut out = bom.to_string();
    for l in satirlar {
        out.push_str(&l);
        out.push_str(eol);
    }
    out
}

/// TrueKeys'in VODKA için dokunduğu `bindings.ini` adayları.
fn truekeys_vodka_bindings_yollari(h: &ModHedef) -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(o) = &h.oyun_dir {
        v.push(o.join("bindings.ini"));
    }
    if h.port_ad == "VODKA" {
        v.push(h.bin_dir.join("bindings.ini"));
        if let Some(b) = crate::vodka::bindings_yolu(&h.bin_dir) {
            v.push(b);
        }
    }
    v.sort();
    v.dedup();
    v
}

/// Kurulu TrueKeys VODKA'yı destekliyor mu: sürüm 0.4.2+ ya da `truekeys.ini`de `vodka` satırı.
fn truekeys_vodka_kurulu_destek(h: &ModHedef, surum: &str) -> bool {
    truekeys_vodka_destekler(surum)
        || h.oyun_dir
            .as_ref()
            .and_then(|o| fs::read_to_string(o.join("truekeys.ini")).ok())
            .is_some_and(|m| truekeys_vodka_ini_var(&m))
}

/// VODKA seçiliyken TrueKeys'i VODKA'nın kendi klavye/fare modunu kapatacak şekilde ayarlar.
pub fn truekeys_vodka_hazirla(h: &ModHedef) -> Result<(), String> {
    if h.port_ad != "VODKA" {
        return Ok(());
    }
    let Some(oyun) = h.oyun_dir.as_ref() else { return Ok(()) };
    let ini = oyun.join("truekeys.ini");
    if let Ok(mevcut) = fs::read_to_string(&ini) {
        let yeni = truekeys_vodka_ini_yaz(&mevcut, true);
        if yeni != mevcut {
            fs::write(&ini, yeni).map_err(|e| {
                t!("truekeys.ini yazılamadı: {e}", "Could not write truekeys.ini: {e}")
            })?;
        }
    }
    let yol = crate::vodka::bindings_yolu(&h.bin_dir).unwrap_or_else(|| oyun.join("bindings.ini"));
    let mevcut = fs::read_to_string(&yol).unwrap_or_default();
    if let Some(yeni) = tk_vodka_kapat(&mevcut) {
        if let Some(ust) = yol.parent() {
            let _ = fs::create_dir_all(ust);
        }
        fs::write(&yol, yeni).map_err(|e| {
            t!(
                "VODKA'nın bindings.ini dosyası yazılamadı: {e}",
                "Could not write VODKA's bindings.ini: {e}"
            )
        })?;
    }
    Ok(())
}

/// TrueKeys kapatılırken/kaldırılırken VODKA'nın kendi klavye/fare modunu geri açar.
pub fn truekeys_vodka_geri_al(h: &ModHedef) {
    if let Some(oyun) = &h.oyun_dir {
        let ini = oyun.join("truekeys.ini");
        if let Ok(mevcut) = fs::read_to_string(&ini) {
            // 0.4.1 ve öncesinde `vodka` satırı yok: dosyaya yeni anahtar ekleme.
            if truekeys_vodka_ini_var(&mevcut) {
                let yeni = truekeys_vodka_ini_yaz(&mevcut, false);
                if yeni != mevcut {
                    let _ = fs::write(&ini, yeni);
                }
            }
        }
    }
    for yol in truekeys_vodka_bindings_yollari(h) {
        let Ok(mevcut) = fs::read_to_string(&yol) else { continue };
        if let Some(yeni) = tk_vodka_geri_al(&mevcut) {
            if yeni.trim_start_matches('\u{FEFF}').trim().is_empty() {
                let _ = fs::remove_file(&yol);
            } else {
                let _ = fs::write(&yol, yeni);
            }
        }
    }
}

/// VODKA portu seçiliyken, kurulu TrueKeys VODKA'yı destekliyorsa ayarı tazeler (port değişiminde).
pub fn truekeys_vodka_ayarla(h: &ModHedef) {
    if h.port_ad != "VODKA" {
        return;
    }
    let Some(t) = KATALOG.iter().find(|t| t.id == "truekeys") else { return };
    let surum = fs::read_to_string(iz_yolu(t, h))
        .ok()
        .and_then(|m| serde_json::from_str::<Iz>(&m).ok())
        .map(|i| i.surum)
        .unwrap_or_default();
    if truekeys_vodka_kurulu_destek(h, &surum) {
        let _ = truekeys_vodka_hazirla(h);
    }
}

/// TrueKeys kurucusunun argümanları: VODKA'da `--vodka`, diğer portlarda `--no-vodka`.
fn truekeys_kur_argumanlari(port_ad: &str, oyun_dir: &Path, surum: &str) -> Vec<std::ffi::OsString> {
    let mut v: Vec<std::ffi::OsString> = vec!["--install".into(), oyun_dir.as_os_str().to_owned()];
    if truekeys_vodka_destekler(surum) {
        v.push(if port_ad == "VODKA" { "--vodka" } else { "--no-vodka" }.into());
    }
    v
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
/// v0.6.36 öncesi DLSS5oneclick kurucusunun portun bin'indeki kopyası.
const DLSS5_ESKI_KURUCU: &str = ".rampa-dlss5-kurucu.exe";

/// DLSS5oneclick kurucusunun saklandığı yer (kaldırmak için): %APPDATA%\Ramparaclar.
fn dlss5_kurucu_yeri() -> Option<PathBuf> {
    crate::ayar::veri_dir().map(|d| d.join("araclar").join("dlss5oneclick.exe"))
}

/// Kurucuyu yanında hiçbir DLL olmayan geçici bir klasöre kopyalar; döner: kopyanın yolu.
fn dlss5_gecici_kopya(kurucu: &Path) -> std::io::Result<PathBuf> {
    let d = std::env::temp_dir().join(format!("rampa-dlss5-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d)?;
    let k = d.join("dlss5oneclick.exe");
    fs::copy(kurucu, &k)?;
    Ok(k)
}

pub fn kur(t: &ModTanim, arsiv_yol: &Path, h: &ModHedef, surum: &str) -> Result<(), String> {
    if t.id == "menyoo" {
        // eski VODKA kurulumu önce taşınır: güncellemenin eski dosya temizliği yuvadaki dxgi.dll'e dokunmasın
        menyoo_modsa_tasi(h);
        menyoo_versiona_tasi(h);
    }
    let d = durum(t, h);
    if !(d.kurulu && d.pasif) {
        return kur_ic(t, arsiv_yol, h, surum);
    }
    // Kapalı modun güncellemesi onu açıp yuvadaki açık modu kapatıyordu (10.12: Menyoo 3.7.0 kendiliğinden güncellenince
    // VODKA'da açık eziogg kapandı). Kapalı mod güncellenir ve kapalı kalır; yuvadaki açık mod açık kalır.
    let rakip = yuva_rakibi(t, h);
    if let Some(r) = rakip {
        ac_kapa(r, h, false)?;
    }
    let sonuc = ac_kapa(t, h, true).and_then(|_| kur_ic(t, arsiv_yol, h, surum)).and_then(|_| ac_kapa(t, h, false));
    if let Some(r) = rakip {
        let geri = ac_kapa(r, h, true);
        if sonuc.is_ok() {
            geri?;
        }
    }
    sonuc
}

fn kur_ic(t: &ModTanim, arsiv_yol: &Path, h: &ModHedef, surum: &str) -> Result<(), String> {
    yuvayi_bosalt(t, h)?;
    if t.id == "eziogg_xemfg" {
        // Gimzzy'de Türkçe yama bin\winmm.dll'dir; eziogg'un MFG Unlocker'ı da bu adı ister. Yama önce bin\mods'a
        // taşınır (Rampa'nın yükleyicisi oradan yükler), yoksa kurulum onu yedeğe kaldırıp sessizce kapatıyordu.
        crate::yama::mods_a_tasi(&h.bin_dir);
    }
    let d = durum(t, h);
    if !d.kurulu && !d.cakisma.is_empty() {
        return Err(d.cakisma);
    }

    if t.id == crate::spotify::ID {
        return spotify_kur(t, arsiv_yol, h, surum);
    }
    if t.id == SKATE_ID {
        return skate_kur(t, arsiv_yol, h, surum);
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
        let larp_exe = ["larp.exe", crate::vodka::EXE].iter().map(|a| bin.join(a)).find(|e| e.is_file());
        let hedef_arg = larp_exe.unwrap_or_else(|| bin.clone());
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
        // Kaldırırken lazım: kurucu Rampa'nın veri klasöründe saklanır, portun bin'ine Rampa dosyası konmaz
        if let Some(k) = dlss5_kurucu_yeri() {
            if let Some(d) = k.parent() {
                let _ = fs::create_dir_all(d);
            }
            let _ = fs::copy(arsiv_yol, &k);
        }
        let _ = fs::remove_file(bin.join(DLSS5_ESKI_KURUCU));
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
        // Torrent / Xbox dump oyun dosyaları sık sık salt okunur gelir; kurucu DLL'i yeniden adlandırıp
        // üzerine yazarken bu "Erişim engellendi (os error 5)" verir (Discord 09.12).
        for ad in [
            "amd_fidelityfx_loader_xbox.dll",
            "amd_fidelityfx_loader_xbox_original.dll",
            "input_icons_truekeys.gfx",
        ] {
            salt_okunuru_kaldir(&oyun_dir.join(ad));
        }
        salt_okunuru_kaldir(&kapali);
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
        let vodka = h.port_ad == "VODKA";
        if vodka && !truekeys_vodka_destekler(surum) {
            return Err(t!(
                "VODKA'da TrueKeys için en az v0.4.2 gerekir (kurulacak sürüm: {surum}). Modlar'da TrueKeys'i güncelle, sonra tekrar dene.",
                "TrueKeys needs v0.4.2 or newer for VODKA (installing: {surum}). Update TrueKeys in Mods and try again."
            ));
        }
        cmd.args(truekeys_kur_argumanlari(&h.port_ad, oyun_dir, surum));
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
            if erisim_engeli_mi(&detay) {
                let tutan = crate::yetiskin::kilitleyen_programlar(&dll);
                let neden = if !tutan.is_empty() {
                    let liste = tutan.join(", ");
                    t!(
                        "Oyunun DLL dosyasını şu program tutuyor: {liste}. Onu kapatıp tekrar Kur'a bas.",
                        "This program is holding the game's DLL: {liste}. Close it and press Install again."
                    )
                } else {
                    t!(
                        "Windows oyun klasörüne yazmaya izin vermedi. Oyun klasörü Program Files ya da XboxGames içindeyse başka bir yere (ör. C:\\Oyunlar) taşı ya da Rampa'yı yönetici olarak aç; antivirüs engelliyorsa klasörü istisnalara ekle.",
                        "Windows did not allow writing to the game folder. If the game is inside Program Files or XboxGames, move it elsewhere (e.g. C:\\Games) or run Rampa as administrator; if your antivirus blocks it, add the folder to its exclusions."
                    )
                };
                return Err(t!("TrueKeys kurulamadı: {neden}", "TrueKeys installation failed: {neden}"));
            }
            return Err(t!("TrueKeys kurulamadı: {detay}", "TrueKeys installation failed: {detay}"));
        }
        if !oyun_dir.join("amd_fidelityfx_loader_xbox_original.dll").is_file() || !dll.is_file() {
            return Err(t!(
                "TrueKeys kurucusu beklenen DLL dosyalarını oluşturmadı.",
                "TrueKeys installer did not create the expected DLL files."
            ));
        }
        truekeys_ini_hazirla(oyun_dir);
        if truekeys_vodka_destekler(surum) {
            if vodka {
                truekeys_vodka_hazirla(h)?;
            } else {
                truekeys_vodka_geri_al(h);
            }
        }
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
        let Some(rel) = kur_hedefi(t, h, &ad) else {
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
            let Some(rel) = kur_hedefi(t, h, girdi.name()) else {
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
            let Some(rel) = kur_hedefi(t, h, g.name()) else {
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
        // aynı dosya zaten yerinde (taşınmış ya da yarım kalmış kurulum): yedek açılmaz, kaldırınca eski kopya geri gelmesin
        if dst.is_file() && fs::read(&dst).ok() == fs::read(&src).ok() {
            let _ = fs::remove_file(&dst);
        }
        // paylaşılan yuvada başka Rampa modunun dosyası: paket dosyası sanılıp yedeklenmez, o modun kendi kapalı kopyasına gider
        if dst.is_file() && !rel.contains('/') && yuklenebilir_mi(rel) {
            let sahip = KATALOG.iter().filter(|o| o.id != t.id).find(|o| {
                fs::read_to_string(iz_yolu(o, h)).ok().and_then(|m| serde_json::from_str::<Iz>(&m).ok()).is_some_and(|z| {
                    z.dosyalar.iter().any(|d| d.eq_ignore_ascii_case(rel)) && dxgi_bu_kartin_mi(o.id, rel, &dst)
                })
            });
            if let Some(o) = sahip {
                let k = pasif_yol_mod(&dst, o.id);
                if !k.exists() {
                    let _ = fs::rename(&dst, &k);
                }
            }
        }
        if dst.exists() {
            // Paketin kendi dosyası (ör. dilih'in bin\ dosyaları): ezilmeden önce yedeklenir, kaldırınca geri gelir.
            // Önceki kurulumun dosyaları eski_dosyalari_sil ile zaten gitti; burada kalan başkasınındır.
            let yedek = rampa_yedek_yol(&dst);
            if t.id != "delusionfix" && !yedek.exists() && fs::rename(&dst, &yedek).is_ok() {
                // yedeklendi
            } else {
                let _ = fs::remove_file(&dst);
            }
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
    if t.id == "vi_stance" {
        // VI-Stance'ın paneli VISE'in resmi Luau arayüzüyle çizilir: overlay ve betik izleme açık olmalı
        let ini = h.bin_dir.join("vise.ini");
        let eski = fs::read_to_string(&ini).unwrap_or_default();
        let yeni = vise_ini_ac(&eski, &["enable_overlay", "enable_luau_watch"]);
        if yeni != eski {
            fs::write(&ini, yeni).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// vise.ini'nin [vise] bölümünde verilen anahtarları `true` yapar; diğer satırlara (kullanıcının ayarlarına) dokunmaz.
pub fn vise_ini_ac(metin: &str, anahtarlar: &[&str]) -> String {
    let nl = if metin.contains("\r\n") { "\r\n" } else { "\n" };
    let mut satirlar: Vec<String> = metin.lines().map(String::from).collect();
    let bolum = satirlar.iter().position(|l| l.trim().eq_ignore_ascii_case("[vise]"));
    let bolum = match bolum {
        Some(i) => i,
        None => {
            satirlar.insert(0, "[vise]".into());
            0
        }
    };
    let son = satirlar.iter().enumerate().skip(bolum + 1).find(|(_, l)| l.trim_start().starts_with('[')).map_or(satirlar.len(), |(i, _)| i);
    let mut ekle = Vec::new();
    for a in anahtarlar {
        let bul = (bolum + 1..son).find(|&i| {
            let l = satirlar[i].trim_start();
            !l.starts_with(';') && !l.starts_with('#') && l.split('=').next().is_some_and(|k| k.trim().eq_ignore_ascii_case(a))
        });
        match bul {
            Some(i) => satirlar[i] = format!("{a} = true"),
            None => ekle.push(format!("{a} = true")),
        }
    }
    let mut yer = son;
    while yer > bolum + 1 && satirlar[yer - 1].trim().is_empty() {
        yer -= 1;
    }
    for (k, s) in ekle.into_iter().enumerate() {
        satirlar.insert(yer + k, s);
    }
    let mut out = satirlar.join(nl);
    out.push_str(nl);
    out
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
        let ortak = !rel.contains('/') && yuklenebilir_mi(rel) && paylasilan(t, h, rel);
        let mut silinecek = vec![pasif_yol_mod(&yol, t.id)];
        if !ortak {
            silinecek.push(yol.clone());
            silinecek.push(pasif_yol(&yol));
        } else {
            // paylaşılan yuva: yerindeki dosya ve ortak kopya yalnız bu modunsa silinir
            let baska_acik = KATALOG.iter().filter(|o| o.id != t.id).any(|o| {
                fs::read_to_string(iz_yolu(o, h)).ok().and_then(|m| serde_json::from_str::<Iz>(&m).ok()).is_some_and(|z| {
                    !z.pasif && z.dosyalar.iter().any(|d| d.eq_ignore_ascii_case(rel)) && dxgi_bu_kartin_mi(o.id, rel, &yol)
                })
            });
            if !baska_acik && dxgi_bu_kartin_mi(t.id, rel, &yol) {
                silinecek.push(yol.clone());
            }
            let ortak_kopya = pasif_yol(&yol);
            if dxgi_bu_kartin_mi(t.id, rel, &ortak_kopya) && rel.eq_ignore_ascii_case("dxgi.dll") {
                silinecek.push(ortak_kopya);
            }
        }
        // eski hatada modun kendi dosyası "paketin dosyası" diye yedeklenmişti: kaldırınca mod geri gelmesin
        let yedek_ayni = {
            let yedek = rampa_yedek_yol(&yol);
            yedek.is_file() && yol.is_file() && fs::read(&yedek).ok() == fs::read(&yol).ok()
        };
        if yedek_ayni {
            let _ = fs::remove_file(rampa_yedek_yol(&yol));
        }
        for hedef in &silinecek {
            if let Err(e) = fs::remove_file(hedef) {
                if e.kind() != std::io::ErrorKind::NotFound {
                    return Err(t!(
                        "Silinemedi (oyun açık olabilir): {e}",
                        "Could not delete (the game may be running): {e}"
                    ));
                }
            }
        }
        // kurulumda ezilen paket dosyası geri gelir
        let yedek = rampa_yedek_yol(&yol);
        if yedek.is_file() && !yol.exists() {
            let _ = fs::rename(&yedek, &yol);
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
// ---- vise-skate (10.12 Yiğit: "tüm portlara uyumlu launchera getir") ----
// Mod hazır dosya değil, kurulum sihirbazıdır: oyuncunun kendi Skate 3 ISO'sundan verileri üretip (15-25 dk) VISE
// eklentisi olarak `LarpBin`'e kurar. Rampa zip'i kendi veri klasörüne açar ve sihirbazı seçili portun bin klasörü ve
// oyun klasörüyle başlatır (VISE_SKATE_* ortam değişkenleri setup.config.ps1'i ezer). Üretilen veri sürümler ve
// portlar arasında ortak kalır: başka porta kurmak ya da güncellemek yalnız kopyalama adımını tekrarlar.
pub const SKATE_ID: &str = "vise_skate";
const SKATE_ASI: &str = "plugins/vise-skate.asi";

fn skate_veri() -> Option<PathBuf> {
    crate::ayar::veri_dir().map(|d| d.join("vise-skate"))
}

/// Sihirbazın ortam değişkenleri: kurulacak bin, oyun klasörü ve sürümler arası ortak üretim klasörleri.
pub fn skate_ortam(h: &ModHedef, veri: &Path) -> Vec<(String, String)> {
    let mut v = vec![
        ("VISE_SKATE_LarpBin".to_string(), h.bin_dir.display().to_string()),
        ("VISE_SKATE_GeneratedDir".to_string(), veri.join("generated").display().to_string()),
        ("VISE_SKATE_BackupDir".to_string(), veri.join("yedek").display().to_string()),
        ("VISE_SKATE_SkateDataDir".to_string(), veri.join("skate-data").display().to_string()),
    ];
    if let Some(o) = h.oyun_dir.as_ref().filter(|o| o.join("game_scarlett_master.exe").is_file()) {
        v.push(("VISE_SKATE_GameDir".to_string(), o.display().to_string()));
    }
    v
}

fn skate_durum(t: &ModTanim, h: &ModHedef) -> ModDurum {
    let asi = h.bin_dir.join(SKATE_ASI);
    let pasif = !asi.is_file() && pasif_yol(&asi).is_file();
    let iz: Option<Iz> = fs::read_to_string(iz_yolu(t, h)).ok().and_then(|m| serde_json::from_str(&m).ok());
    if asi.is_file() || pasif {
        return ModDurum {
            kurulu: true,
            pasif,
            surum: iz.map(|k| k.surum).unwrap_or_else(elle_surum),
            cakisma: String::new(),
            ayar_dosyasi: ayar_dosyasi(t, h),
            paketin: false,
        };
    }
    let cakisma = if !h.bin_dir.join("vise_core.dll").is_file() {
        t!(
            "Bu bir VISE eklentisi: önce Modlar'dan VISE'i kur (ya da kapalıysa aç).",
            "This is a VISE plugin: install VISE from Mods first (or turn it on if it is off)."
        )
    } else {
        String::new()
    };
    ModDurum { cakisma, ..Default::default() }
}

/// Zip'i Rampa'nın veri klasörüne açar (port bin'ine Rampa dosyası girmez), sihirbazı başlatır. Sihirbaz bitene dek
/// kart "kurulu değil" kalır; bitince `plugins\vise-skate.asi` görünür.
fn skate_kur(t: &ModTanim, arsiv_yol: &Path, h: &ModHedef, surum: &str) -> Result<(), String> {
    let veri = skate_veri().ok_or_else(|| t!("Rampa'nın veri klasörü bulunamadı.", "Rampa's data folder was not found."))?;
    let ad: String = surum.chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' }).collect();
    let dir = veri.join(format!("surum-{ad}"));
    let gecici = veri.join(format!("surum-{ad}.acilis"));
    let _ = fs::remove_dir_all(&gecici);
    fs::create_dir_all(&gecici).map_err(|e| e.to_string())?;
    let f = fs::File::open(arsiv_yol).map_err(|e| e.to_string())?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| t!("Zip açılamadı: {e}", "Could not open the zip: {e}"))?;
    for i in 0..z.len() {
        let mut g = z.by_index(i).map_err(|e| e.to_string())?;
        if g.is_dir() {
            continue;
        }
        let Some(rel) = guvenli_yol(g.name()) else { continue };
        let hedef = gecici.join(&rel);
        if let Some(p) = hedef.parent() {
            fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        let mut o = fs::File::create(&hedef).map_err(|e| e.to_string())?;
        std::io::copy(&mut g, &mut o).map_err(|e| e.to_string())?;
    }
    let gui = gecici.join("files").join("setup-gui.ps1");
    if !gui.is_file() {
        let _ = fs::remove_dir_all(&gecici);
        return Err(t!("vise-skate zip'inde files\\setup-gui.ps1 yok; sürüm düzeni değişmiş olabilir.",
                      "No files\\setup-gui.ps1 in the vise-skate zip; the release layout may have changed."));
    }
    let _ = fs::remove_dir_all(&dir);
    fs::rename(&gecici, &dir).map_err(|e| e.to_string())?;
    // eski sürüm klasörleri (üretilen veri ayrı klasörde, korunur)
    if let Ok(o) = fs::read_dir(&veri) {
        for e in o.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.starts_with("surum-") && e.path() != dir {
                let _ = fs::remove_dir_all(e.path());
            }
        }
    }
    let _ = fs::create_dir_all(veri.join("generated"));
    let mut cmd = std::process::Command::new("powershell.exe");
    cmd.args(["-NoProfile", "-STA", "-ExecutionPolicy", "Bypass", "-WindowStyle", "Hidden", "-File"])
        .arg(dir.join("files").join("setup-gui.ps1"))
        .args(["-Mode", "Player"])
        .current_dir(dir.join("files"))
        .stdin(std::process::Stdio::null());
    for (k, v) in skate_ortam(h, &veri) {
        cmd.env(k, v);
    }
    #[cfg(windows)]
    cmd.creation_flags(crate::larp::CREATE_NO_WINDOW);
    cmd.spawn().map_err(|e| t!("Kurulum sihirbazı açılamadı: {e}", "Could not open the setup wizard: {e}"))?;
    let iz = Iz { surum: surum.to_string(), dosyalar: vec![SKATE_ASI.to_string()], pasif: false };
    let _ = fs::write(iz_yolu(t, h), serde_json::to_string_pretty(&iz).unwrap_or_default());
    Ok(())
}

/// install.ps1'in koyduğu her şey: eklenti, ini, plugins\skate, mods\stream\vise_skate. Üretilen veri Rampa'da kalır.
fn skate_kaldir(t: &ModTanim, h: &ModHedef) -> Result<(), String> {
    let b = &h.bin_dir;
    let asi = b.join(SKATE_ASI);
    for p in [asi.clone(), pasif_yol(&asi), b.join("plugins/vise-skate.ini")] {
        if p.is_file() {
            fs::remove_file(&p).map_err(|e| t!("Silinemedi (oyun açık olabilir): {e}", "Could not delete (game may be running): {e}"))?;
        }
    }
    for d in [b.join("plugins/skate"), b.join("mods/stream/vise_skate")] {
        if d.is_dir() {
            fs::remove_dir_all(&d).map_err(|e| t!("Silinemedi (oyun açık olabilir): {e}", "Could not delete (game may be running): {e}"))?;
        }
    }
    let _ = fs::remove_file(iz_yolu(t, h));
    Ok(())
}

fn spotify_durum(t: &ModTanim, h: &ModHedef) -> ModDurum {
    let Some(kok) = crate::spotify::larp_koku(&h.bin_dir) else {
        return ModDurum {
            cakisma: t!(
                "Spotify Radio yalnız larp, larp-dilih, SAS-CNF ve Gimzzy ile çalışır (bin\\larp.exe gerekir).",
                "Spotify Radio works only with larp, larp-dilih, SAS-CNF and Gimzzy (needs bin\\larp.exe)."
            ),
            ..ModDurum::default()
        };
    };
    let mods = crate::spotify::mods_dir(&kok);
    if let Some(dll) = crate::spotify::kurulu_dll(&mods) {
        let iz = fs::read_to_string(iz_yolu(t, h)).ok().and_then(|m| serde_json::from_str::<Iz>(&m).ok());
        let ini = mods.join("SpotifyRadio.ini");
        return ModDurum {
            kurulu: true,
            pasif: dll.extension().is_some_and(|e| e.eq_ignore_ascii_case("kapali")),
            surum: iz.map(|i| i.surum).unwrap_or_else(|| t!("elle", "manual")),
            cakisma: String::new(),
            ayar_dosyasi: ini.is_file().then_some(ini),
            paketin: false,
        };
    }
    let cakisma = if !crate::spotify::vicehook_var(&kok) {
        t!(
            "ViceHook gerekli: önce Kerosene'yi kur (ViceHook onunla gelir), sonra Spotify Radio'yu kur.",
            "Needs ViceHook: install Kerosene first (ViceHook comes with it), then Spotify Radio."
        )
    } else {
        String::new()
    };
    ModDurum { cakisma, ..ModDurum::default() }
}

/// Kurucunun yazacağı iki klasör (larp kökü, oyun klasörü) Windows'ça engelli mi: kurucu açılmadan söylenir.
fn spotify_yazma_denetle(kok: &Path, h: &ModHedef) -> Result<(), String> {
    crate::spotify::yazilabilir(kok)?;
    if let Some(o) = h.oyun_dir.as_ref().filter(|o| o.is_dir()) {
        crate::spotify::yazilabilir(o)?;
    }
    Ok(())
}

fn spotify_kur(t: &ModTanim, arsiv_yol: &Path, h: &ModHedef, surum: &str) -> Result<(), String> {
    let kok = crate::spotify::larp_koku(&h.bin_dir).ok_or_else(|| t!("larp klasörü bulunamadı.", "larp folder not found."))?;
    let (kurucu, beklenen) = crate::spotify::hazirla(arsiv_yol, surum)?;
    // güncellemede kurucu eski DLL'in özetini doğrular: kapalıysa önce aç
    spotify_yazma_denetle(&kok, h)?;
    crate::spotify::dll_ac(&crate::spotify::mods_dir(&kok))?;
    crate::spotify::kurucuyu_ac(&kurucu, &kok)?;
    let mods = crate::spotify::mods_dir(&kok);
    if crate::spotify::kurulum_tamam(&mods, &beklenen) {
        let iz = Iz { surum: surum.to_string(), dosyalar: crate::spotify::DOSYALAR.iter().map(|d| d.to_string()).collect(), pasif: false };
        let _ = fs::write(iz_yolu(t, h), serde_json::to_string_pretty(&iz).unwrap_or_default());
        return Ok(());
    }
    if crate::spotify::kurulu_dll(&mods).is_some() {
        Err(t!(
            "Kurucu kapandı ama Spotify Radio {} sürümüne geçmedi. Tekrar Kur'a bas, kurucuda Update'e bas ve bitmesini bekle.",
            "The setup closed but Spotify Radio is not on {} yet. Press Install again, then Update in the setup and wait for it to finish.",
            surum
        ))
    } else {
        Err(t!(
            "Kurulum yapılmadı. Tekrar Kur'a bas; açılan kurucuda Install'a bas ve \"Installed\" yazısını bekle. Kurucu \"EPERM: operation not permitted\" yazdıysa Windows oyun klasörüne yazmayı engelliyor: oyunu Masaüstü/Belgeler/OneDrive dışına (ör. C:\\Games) taşı ya da Windows Güvenliği > Fidye yazılımı koruması'ndan SpotifyRadioSetup'a izin ver. Başka bir hata verirse kurucunun yazdığını Discord'a at.",
            "Nothing was installed. Press Install again; in the setup press Install and wait for \"Installed\". If the setup says \"EPERM: operation not permitted\", Windows is blocking writes to the game folder: move the game out of Desktop/Documents/OneDrive (e.g. C:\\Games) or allow SpotifyRadioSetup under Windows Security > Ransomware protection. For any other error, post the setup's message on Discord."
        ))
    }
}

fn spotify_kaldir(t: &ModTanim, h: &ModHedef) -> Result<(), String> {
    let kok = crate::spotify::larp_koku(&h.bin_dir).ok_or_else(|| t!("larp klasörü bulunamadı.", "larp folder not found."))?;
    let mods = crate::spotify::mods_dir(&kok);
    if crate::spotify::kurulu_dll(&mods).is_none() {
        let _ = fs::remove_file(iz_yolu(t, h));
        return Ok(());
    }
    // dosyaları Rampa silmez: oyun kaynakları yamalı kalırdı. Kaldırma modun kurucusuyla (aslını o geri koyar)
    let kurucu = crate::spotify::son_kurucu().ok_or_else(|| {
        t!(
            "Spotify Radio'yu Rampa kurmamış. Kendi SpotifyRadioSetup-experimental.exe'sini açıp Uninstall'a bas.",
            "Spotify Radio wasn't installed by Rampa. Open its own SpotifyRadioSetup-experimental.exe and press Uninstall."
        )
    })?;
    spotify_yazma_denetle(&kok, h)?;
    crate::spotify::dll_ac(&mods)?;
    crate::spotify::kurucuyu_ac(&kurucu, &kok)?;
    if crate::spotify::kurulu_dll(&mods).is_some() {
        return Err(t!(
            "Kaldırılmadı: açılan kurucuda Uninstall'a bas, oyun dosyalarının aslı geri konunca kurucuyu kapat.",
            "Not removed: press Uninstall in the setup and close it once the original game files are restored."
        ));
    }
    let _ = fs::remove_file(iz_yolu(t, h));
    Ok(())
}

pub fn kaldir(t: &ModTanim, h: &ModHedef) -> Result<(), String> {
    if t.id == crate::spotify::ID {
        return spotify_kaldir(t, h);
    }
    if t.id == SKATE_ID {
        return skate_kaldir(t, h);
    }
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
        // eski sürümler kurucuyu bin'e koyuyordu; yenisi Rampa'nın veri klasöründe
        let eski = bin.join(DLSS5_ESKI_KURUCU);
        let kurucu = if eski.is_file() { Some(eski.clone()) } else { dlss5_kurucu_yeri().filter(|k| k.is_file()) };
        if let Some(kurucu) = kurucu {
            let larp_exe = ["larp.exe", crate::vodka::EXE].iter().map(|a| bin.join(a)).find(|e| e.is_file());
            let hedef_arg = larp_exe.unwrap_or_else(|| bin.clone());
            // Kurucu bin'den çalışırsa Windows, exe'nin kendi klasöründeki dxgi.dll'i (OptiScaler) ona yükler; kurucu
            // kendi açtığı dosyayı silemez: "Erişim engellendi (os error 5)" (09.12 Yiğit, oyun kapalıyken). Geçici
            // boş bir klasörden çalıştırılır.
            let calisma = dlss5_gecici_kopya(&kurucu)
                .map_err(|e| t!("DLSS 5 kaldırıcısı hazırlanamadı: {e}", "Could not prepare the DLSS 5 remover: {e}"))?;
            let mut cmd = std::process::Command::new(&calisma);
            if let Some(d) = calisma.parent() {
                cmd.current_dir(d);
            }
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
            if let Some(d) = calisma.parent() {
                let _ = fs::remove_dir_all(d);
            }
            dlss5_kaldirma_sonucu(basarili, &cikti, &hata)?;
            let _ = fs::remove_file(&eski);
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
        // Kaldırmadan önce VODKA'nın kendi klavye/fare modunu geri aç.
        truekeys_vodka_geri_al(h);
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
    if t.id == "vise" {
        // Rampa'nın izinde olmayan VISE dosyaları (elle kurulum, VISE'in kendi xinput1_4.dll yükleyicisi): kalırsa oyun
        // VISE'i her açılışta yüklemeye devam eder
        for y in vise_elle_dosyalari(&h.bin_dir) {
            fs::remove_file(&y).map_err(|e| t!("Silinemedi (oyun açık olabilir): {e}", "Could not delete (the game may be running): {e}"))?;
        }
    }
    // Kaldırılınca boş kalan mods klasörüne dokunmayız; yalnız modun log dosyaları temizlenir
    if t.id == "protagonist_swap" {
        let _ = fs::remove_file(h.mods_dir.join("protagonist-swap.log"));
    }
    if t.id == "vi_stance" {
        // eklentinin açılışta ürettiği arayüz betiği kalırsa VISE onu arka uçsuz yükler; profiller (plugins\vi-stance\profiles) kalır
        let _ = fs::remove_file(h.bin_dir.join("scripts/vi_stance.luau"));
        let _ = fs::remove_file(h.bin_dir.join("scripts/.data/vi_stance.json"));
    }
    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;
    use std::io::Write;

    pub(super) fn sahte_zip(yol: &Path, girdiler: &[(&str, &[u8])]) {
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
    fn elle_kurulan_vise_taninir_kapanir_ve_kaldirilir() {
        let d = std::env::temp_dir().join(format!("rampa-vise-elle-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let h = ModHedef { bin_dir: d.join("bin"), mods_dir: d.join("mods"), oyun_dir: None, port_ad: "Gimzzy".into(), rampa_yukleyici: true };
        fs::create_dir_all(h.bin_dir.join("plugins")).unwrap();
        // Install-VISE.cmd düzeni: kendi xinput1_4.dll yükleyicisi (UTF-16 "vise_core.dll"), çekirdek, menü
        let genis: Vec<u8> = "MZ..vise_core.dll".encode_utf16().flat_map(|c| c.to_le_bytes()).collect();
        fs::write(h.bin_dir.join("xinput1_4.dll"), &genis).unwrap();
        fs::write(h.bin_dir.join("vise_core.dll"), b"MZ_CORE").unwrap();
        fs::write(h.bin_dir.join("vise.ini"), b"enabled=1").unwrap();
        fs::write(h.bin_dir.join("plugins").join("vise-menu.asi"), b"MZ_MENU").unwrap();
        fs::write(h.bin_dir.join("plugins").join("baska.asi"), b"MZ_BASKA").unwrap();
        let t = bul("vise").unwrap();
        let md = durum(t, &h);
        assert!(md.kurulu && !md.pasif && md.surum == elle_surum(), "elle VISE kurulu görünür");
        assert!(!oto_guncellenir_mi(t, &md, "v9.9.9"), "elle kurulum kendiliğinden güncellenmez");
        ac_kapa(t, &h, false).unwrap();
        assert!(h.bin_dir.join("xinput1_4.dll.kapali").is_file() && h.bin_dir.join("vise_core.dll.kapali").is_file());
        assert!(durum(t, &h).pasif);
        ac_kapa(t, &h, true).unwrap();
        assert!(h.bin_dir.join("xinput1_4.dll").is_file() && !durum(t, &h).pasif);
        kaldir(t, &h).unwrap();
        assert!(!h.bin_dir.join("xinput1_4.dll").exists() && !h.bin_dir.join("vise_core.dll").exists());
        assert!(!h.bin_dir.join("plugins").join("vise-menu.asi").exists());
        assert!(h.bin_dir.join("plugins").join("baska.asi").is_file(), "VISE'in olmayan eklentiye dokunulmaz");
        assert!(!durum(t, &h).kurulu);
        // başka bir modun yükleyicisi (vise_core geçmiyor) VISE sayılmaz
        fs::write(h.bin_dir.join("xinput1_4.dll"), b"MZ_KEROSENE_LOADER").unwrap();
        assert!(vise_elle_dosyalari(&h.bin_dir).is_empty());
        let _ = fs::remove_dir_all(&d);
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
    fn ezilen_paket_dosyasi_yedeklenir_ve_geri_gelir() {
        let d = std::env::temp_dir().join(format!("rampa-yedek-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let h = ModHedef { bin_dir: d.join("bin"), mods_dir: d.join("mods"), oyun_dir: None, port_ad: "larp-dilih".into(), rampa_yukleyici: true };
        fs::create_dir_all(&h.mods_dir).unwrap();
        fs::create_dir_all(&h.bin_dir).unwrap();
        // paketle gelmiş aynı adlı dosya
        fs::write(h.mods_dir.join("worldsmith.dll"), b"MZ_PAKET").unwrap();
        let t = bul("worldsmith").unwrap();
        let z = d.join("worldsmith-2026-12-07.zip");
        sahte_zip(&z, &[("worldsmith/worldsmith.dll", b"MZ_WS_YENI")]);
        kur(t, &z, &h, "v2026.12.06").unwrap();
        assert_eq!(fs::read(h.mods_dir.join("worldsmith.dll")).unwrap(), b"MZ_WS_YENI");
        assert_eq!(fs::read(h.mods_dir.join("worldsmith.dll.rampa-yedek")).unwrap(), b"MZ_PAKET");
        // güncelleme yedeği bozmaz
        kur(t, &z, &h, "v2026.12.07").unwrap();
        assert_eq!(fs::read(h.mods_dir.join("worldsmith.dll.rampa-yedek")).unwrap(), b"MZ_PAKET");
        kaldir(t, &h).unwrap();
        assert_eq!(fs::read(h.mods_dir.join("worldsmith.dll")).unwrap(), b"MZ_PAKET");
        assert!(!h.mods_dir.join("worldsmith.dll.rampa-yedek").exists());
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

        // 4. Menyoo: larp portunda version.dll olarak kurulur; dxgi yuvası (OptiScaler) korunur
        let mz = d.join("m.zip");
        sahte_zip(
            &mz,
            &[
                ("Menyoo-v3/dxgi.dll", b"MZ_MENYOO"),
                ("Menyoo-v3/menyooStuff/menyooConfig.ini", b"key=F7"),
            ],
        );
        let mt = bul("menyoo").unwrap();
        fs::write(h.bin_dir.join("dxgi.dll"), b"MZ_OPTISCALER").unwrap();
        kur(mt, &mz, &h, "v3.1.8").unwrap();
        assert_eq!(fs::read(h.bin_dir.join("version.dll")).unwrap(), b"MZ_MENYOO");
        assert_eq!(fs::read(h.bin_dir.join("dxgi.dll")).unwrap(), b"MZ_OPTISCALER", "dxgi yuvası korunur");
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
        // testin koyduğu yabancı dxgi dosyası
        let _ = fs::remove_file(h.bin_dir.join("dxgi.dll"));
        assert!(!h.bin_dir.join("version.dll").exists());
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
    fn dilih_paketi_mod_hedefi_ve_delusionfix_engeli() {
        // larp-dilih paket düzeni: kökte mods\ (larp'ın kendi yükleyicisi de <kök>\mods ve bin\mods'u okur:
        // dilih'in logunda "Mod worldsmith loaded (...\larp-dilih-v1.2.4.2\mods\worldsmith.dll)")
        let d = std::env::temp_dir().join(format!("rampa-modlar-dilih-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("bin")).unwrap();
        fs::write(d.join("bin").join("larp.exe"), b"MZ").unwrap();
        fs::write(d.join("bin").join("launch.ps1"), b"").unwrap();
        fs::write(d.join("larp-launcher.exe"), b"MZ").unwrap();
        let p = Paket::ac(&d).unwrap();
        let h = hedef_bul(Some(&p), &Ayar::default()).unwrap();
        assert_eq!(h.port_ad, "larp-dilih");
        assert_eq!((h.bin_dir.clone(), h.mods_dir.clone()), (d.join("bin"), d.join("mods")));
        assert_eq!(hedef_kok(bul("worldsmith").unwrap(), &h), d.join("mods"));
        assert_eq!(hedef_kok(bul("menyoo").unwrap(), &h), d.join("bin"));
        // DelusionFix dilih'in larp.exe'sinin üstüne yazmaz
        let df = durum(bul("delusionfix").unwrap(), &h);
        assert!(!df.kurulu && df.cakisma.contains("dilih"), "{}", df.cakisma);
        let _ = fs::remove_dir_all(&d);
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
        // Menyoo aynı dxgi.dll yuvası: kart engellenmez, Menyoo kurulurken Rampa OptiScaler'ı kapatır
        let mt = bul("menyoo").unwrap();
        assert!(durum(mt, &h).cakisma.is_empty());
        assert!(yuva_rakibi(mt, &h).is_none(), "Menyoo artık dxgi yuvasını kullanmaz");
        assert_eq!(dxgi_sahibi(&h.bin_dir), DxgiSahibi::Kart("optiscaler"));
        // Menyoo version.dll olarak kurulur; OptiScaler'ın dxgi.dll'i yerinde kalır
        let mz = d.join("menyoo-4.1.0.zip");
        sahte_zip(&mz, &[("dxgi.dll", b"MZ_MENYOO"), ("menyooStuff/menyooConfig.ini", b"key=F7")]);
        kur(mt, &mz, &h, "v4.1.0").unwrap();
        assert_eq!(fs::read(h.bin_dir.join("version.dll")).unwrap(), b"MZ_MENYOO");
        assert_eq!(dxgi_sahibi(&h.bin_dir), DxgiSahibi::Kart("optiscaler"));
        assert!(durum(mt, &h).kurulu && durum(ot, &h).kurulu);
        kaldir(mt, &h).unwrap();
        assert!(!h.bin_dir.join("version.dll").exists());
        assert!(h.bin_dir.join("dxgi.dll").is_file());
        // Toggle ve kaldır
        ac_kapa(ot, &h, false).unwrap();
        assert_eq!(dxgi_sahibi(&h.bin_dir), DxgiSahibi::Yok);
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
    fn truekeys_salt_okunur_ve_erisim_engeli() {
        let dir = std::env::temp_dir().join(format!("rampa-tk-ro-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let dll = dir.join("amd_fidelityfx_loader_xbox.dll");
        fs::write(&dll, b"x").unwrap();
        let mut p = fs::metadata(&dll).unwrap().permissions();
        p.set_readonly(true);
        fs::set_permissions(&dll, p).unwrap();
        salt_okunuru_kaldir(&dll);
        assert!(!fs::metadata(&dll).unwrap().permissions().readonly());
        fs::rename(&dll, dir.join("amd_fidelityfx_loader_xbox_original.dll")).unwrap();
        salt_okunuru_kaldir(&dir.join("yok.dll"));
        let _ = fs::remove_dir_all(&dir);

        assert!(erisim_engeli_mi(
            "error: keeping the game's FidelityFX loader: Erişim engellendi. (os error 5)"
        ));
        assert!(erisim_engeli_mi("error: Access is denied. (os error 5)"));
        assert!(!erisim_engeli_mi("error: something (os error 50)"));
        assert!(!erisim_engeli_mi("error: file not found (os error 2)"));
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
            paketin: false,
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
        // XeMFG kurulu ve açıkken OptiScaler engellenmez: kurulurken Rampa XeMFG'yi kapatır
        fs::remove_file(h.bin_dir.join("winmm.dll")).unwrap();
        assert!(durum(ot, &h).cakisma.is_empty());
        assert_eq!(yuva_rakibi(ot, &h).map(|r| r.id), Some("xemfg"));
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
    fn paketin_streamline_klasorune_dokunulmaz() {
        // Discord 09.12 (Gimzzy son paket): bin\streamline paketle geliyor, kart "Güncelle" gösterip reddediyordu
        let d = std::env::temp_dir().join(format!("rampa-slpaket-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let h = ModHedef { bin_dir: d.join("bin"), mods_dir: d.join("mods"), oyun_dir: None, port_ad: "Gimzzy".into(), rampa_yukleyici: false };
        fs::create_dir_all(h.bin_dir.join("streamline")).unwrap();
        for f in crate::mfg::SL_DOSYALAR {
            fs::write(h.bin_dir.join("streamline").join(f), b"MZ").unwrap();
        }
        let st = bul("streamline").unwrap();
        let du = durum(st, &h);
        assert!(du.kurulu && du.paketin && !du.pasif);
        assert!(!oto_guncellenir_mi(st, &du, "v2.14.16"), "paketin klasörü kendiliğinden güncellenmez");
        // Rampa koyduysa (rampa.txt) yine Rampa'nın
        fs::write(h.bin_dir.join("streamline").join(crate::mfg::SL_IZ), "Rampa koydu").unwrap();
        assert!(!durum(st, &h).paketin);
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

    #[test]
    fn dlss5_kaldirici_bin_disindan_calisir() {
        let kok = std::env::temp_dir().join(format!("rampa-test-dlss5-{}", std::process::id()));
        let bin = kok.join("bin");
        fs::create_dir_all(&bin).unwrap();
        fs::write(bin.join("dxgi.dll"), b"MZ").unwrap();
        fs::write(bin.join(DLSS5_ESKI_KURUCU), b"MZ_KURUCU").unwrap();
        let k = dlss5_gecici_kopya(&bin.join(DLSS5_ESKI_KURUCU)).unwrap();
        let d = k.parent().unwrap();
        assert_ne!(d, bin.as_path());
        assert!(!d.join("dxgi.dll").exists(), "kopyanın yanında port DLL'i olmamalı");
        assert_eq!(fs::read(&k).unwrap(), b"MZ_KURUCU");
        let _ = fs::remove_dir_all(d);
        let _ = fs::remove_dir_all(&kok);
    }

    #[test]
    fn dispatch_life_zip_ve_varlik() {
        let dl = bul("dispatch_life").unwrap();
        let surum = Surum {
            tag_name: "v4.0.3".into(),
            published_at: None,
            prerelease: false,
            draft: false,
            assets: vec![
                Varlik { name: "DispatchLife-4.0.3.zip".into(), browser_download_url: "https://x/d".into(), size: 361046, digest: None },
                Varlik { name: "source.tar.gz".into(), browser_download_url: "https://x/s".into(), size: 1, digest: None },
            ],
        };
        assert_eq!(varlik(dl, &surum).unwrap().name, "DispatchLife-4.0.3.zip");
        assert_eq!(zip_hedef(dl, "hid.dll").as_deref(), Some("hid.dll"));
        assert_eq!(zip_hedef(dl, "README.txt"), None);
        assert_eq!(zip_hedef(dl, "LICENSE.txt"), None);
        assert_eq!(zip_hedef(dl, "DispatchLife-4.0.3/hid.dll").as_deref(), Some("hid.dll"));
    }

    #[test]
    fn dispatch_life_hid_dll_kurulur() {
        let d = std::env::temp_dir().join(format!("rampa-dispatch-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let h = ModHedef { bin_dir: d.join("bin"), mods_dir: d.join("mods"), oyun_dir: None, port_ad: "larp".into(), rampa_yukleyici: true };
        fs::create_dir_all(&h.bin_dir).unwrap();
        let t = bul("dispatch_life").unwrap();
        let z = d.join("DispatchLife-4.0.3.zip");
        sahte_zip(&z, &[("hid.dll", b"MZ_DISPATCH"), ("README.txt", b"readme"), ("LICENSE.txt", b"license")]);
        kur(t, &z, &h, "v4.0.3").unwrap();
        assert_eq!(fs::read(h.bin_dir.join("hid.dll")).unwrap(), b"MZ_DISPATCH");
        assert!(!h.bin_dir.join("README.txt").exists());
        assert!(!h.bin_dir.join("LICENSE.txt").exists());
        let md = durum(t, &h);
        assert!(md.kurulu && md.surum == "v4.0.3");
        kaldir(t, &h).unwrap();
        assert!(!h.bin_dir.join("hid.dll").exists() && !durum(t, &h).kurulu);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn yeni_modlarin_zip_duzeni() {
        let x = bul("x3gps").unwrap();
        assert_eq!(zip_hedef(x, "x3GPS.dll").as_deref(), Some("x3GPS.dll"));
        assert_eq!(zip_hedef(x, "x3gps.ini").as_deref(), Some("x3gps.ini"));
        assert_eq!(zip_hedef(x, "x3GPS-LICENSE.txt"), None);
        let r = bul("custom_radio").unwrap();
        assert_eq!(zip_hedef(r, "GTA6-Custom-Radio/plugins/gta6-custom-radio.asi").as_deref(), Some("plugins/gta6-custom-radio.asi"));
        assert_eq!(zip_hedef(r, "GTA6-Custom-Radio/plugins/gta6-custom-radio/radio.ini").as_deref(), Some("plugins/gta6-custom-radio/radio.ini"));
        assert_eq!(zip_hedef(r, "GTA6-Custom-Radio/README.txt"), None);
        assert!(kullanici_ayari_mi("plugins/gta6-custom-radio/radio.ini"));
        let o = bul("open_interiors").unwrap();
        assert_eq!(zip_hedef(o, "open-all-interiors-v1/scripts/open_access.luau").as_deref(), Some("scripts/open_access.luau"));
        assert_eq!(zip_hedef(o, "open-all-interiors-v1/scripts/lib/open_access_places.luau").as_deref(), Some("scripts/lib/open_access_places.luau"));
        assert_eq!(zip_hedef(o, "open-all-interiors-v1/README.md"), None);
        assert_eq!(zip_hedef(o, "open-all-interiors-v1/scripts/"), None);
        let m = bul("modmee").unwrap();
        assert_eq!(zip_hedef(m, "plugins/modmee.asi").as_deref(), Some("plugins/modmee.asi"));
        assert_eq!(zip_hedef(m, "plugins/modmee_core/modmee_core.dll").as_deref(), Some("plugins/modmee_core/modmee_core.dll"));
        assert_eq!(zip_hedef(m, "source/src/plugin.cpp"), None);
        assert_eq!(zip_hedef(m, "assets/banner.png"), None);
        // 10.12 PortWatch modları: gerçek zip içerikleriyle
        let b = |id: &str| bul(id).unwrap();
        assert_eq!(zip_hedef(b("vicemon"), "ViceMon.asi").as_deref(), Some("plugins/ViceMon.asi"));
        assert_eq!(zip_hedef(b("vicemon"), "LICENSE"), None);
        assert_eq!(zip_hedef(b("vicecam"), "ViceCam.asi").as_deref(), Some("plugins/ViceCam.asi"));
        assert_eq!(zip_hedef(b("vicecam"), "THIRD_PARTY_NOTICES.md"), None);
        let f = b("flyingcars");
        assert_eq!(zip_hedef(f, "bin/plugins/FlyingCars.asi").as_deref(), Some("plugins/FlyingCars.asi"));
        assert_eq!(zip_hedef(f, "bin/plugins/FlyingCars/FlyingCars.ini").as_deref(), Some("plugins/FlyingCars/FlyingCars.ini"));
        assert_eq!(zip_hedef(f, "bin/scripts/FlyingCars.luau").as_deref(), Some("scripts/FlyingCars.luau"));
        assert_eq!(zip_hedef(f, "README.de.md"), None);
        let q = b("quicksilver");
        assert_eq!(zip_hedef(q, "plugins/quicksilver.asi").as_deref(), Some("plugins/quicksilver.asi"));
        assert_eq!(zip_hedef(q, "quicksilver.ini").as_deref(), Some("quicksilver.ini"));
        let a = b("achievements");
        assert_eq!(zip_hedef(a, "mods/Achievements.dll").as_deref(), Some("Achievements.dll"));
        assert_eq!(zip_hedef(a, "mods/achievements/list.tsv").as_deref(), Some("achievements/list.tsv"));
        assert_eq!(zip_hedef(a, "mods/get-icons.bat"), None);
        assert_eq!(zip_hedef(a, "README.md"), None);
        let v = b("larpfpv");
        assert_eq!(zip_hedef(v, "Larp/mods/LarpFPV.dll").as_deref(), Some("LarpFPV.dll"));
        assert_eq!(zip_hedef(v, "Larp/mods/LarpFPV/mods/larp_fpv.toml").as_deref(), Some("LarpFPV/mods/larp_fpv.toml"));
        assert_eq!(zip_hedef(v, "licenses/GPL-3.0.txt"), None);
        assert!(kullanici_ayari_mi("LarpFPV/mods/larp_fpv.toml") && kullanici_ayari_mi("quicksilver.ini"));
        assert!(vise_eklentisi("vicemon") && !vise_eklentisi("achievements"));
        assert!(vise_eklentisi("vise_skate") && vise_eklentisi("vi_stance"));
        paylasilan_dxgi_kopyalari_karismaz();
        eski_hatanin_biraktigi_dxgi_onarilir();
        // VI-Stance: vise.ini anahtarları açılır, kullanıcının diğer ayarları ve başka bölüm korunur
        let ini = "[vise]\r\ntick_hz = 60\r\nenable_luau_watch = false\r\n\r\n[other]\r\nx = 1\r\n";
        let y = vise_ini_ac(ini, &["enable_overlay", "enable_luau_watch"]);
        assert_eq!(y, "[vise]\r\ntick_hz = 60\r\nenable_luau_watch = true\r\nenable_overlay = true\r\n\r\n[other]\r\nx = 1\r\n");
        assert_eq!(vise_ini_ac("", &["enable_overlay"]), "[vise]\nenable_overlay = true\n");
        let st = bul("vi_stance").unwrap();
        assert_eq!(zip_hedef(st, "plugins/vi-stance.asi").as_deref(), Some("plugins/vi-stance.asi"));
        assert_eq!(zip_hedef(st, "plugins/vi-stance/ui/vi_stance.luau").as_deref(), Some("plugins/vi-stance/ui/vi_stance.luau"));
        // vise-skate: sihirbaza seçili portun bin'i ve ortak üretim klasörü verilir
        let h = ModHedef { bin_dir: PathBuf::from(r"D:\\P\\bin"), mods_dir: PathBuf::from(r"D:\\P\\mods"), oyun_dir: None, port_ad: "VODKA".into(), rampa_yukleyici: true };
        let o = skate_ortam(&h, Path::new(r"C:\\R\\vise-skate"));
        assert!(o.iter().any(|(k, v)| k == "VISE_SKATE_LarpBin" && v == r"D:\\P\\bin"));
        assert!(o.iter().any(|(k, v)| k == "VISE_SKATE_GeneratedDir" && v.ends_with("generated")));
        assert!(!o.iter().any(|(k, _)| k == "VISE_SKATE_GameDir"));
        // VISE yoksa VISE eklentisi kurulmaz, x3GPS kurulur
        let kok = std::env::temp_dir().join(format!("rampa-test-vise-sart-{}", std::process::id()));
        let h = ModHedef { bin_dir: kok.join("bin"), mods_dir: kok.join("mods"), oyun_dir: None, port_ad: "larp".into(), rampa_yukleyici: true };
        fs::create_dir_all(&h.bin_dir).unwrap();
        assert!(!durum(r, &h).cakisma.is_empty());
        assert!(durum(x, &h).cakisma.is_empty());
        fs::write(h.bin_dir.join("vise_core.dll"), b"MZ").unwrap();
        assert!(durum(m, &h).cakisma.is_empty());
        let _ = fs::remove_dir_all(&kok);
    }

    #[test]
    fn dilihte_xemfg_kurulmaz() {
        let kok = std::env::temp_dir().join(format!("rampa-test-dilih-xemfg-{}", std::process::id()));
        let mut h = ModHedef { bin_dir: kok.join("bin"), mods_dir: kok.join("mods"), oyun_dir: None, port_ad: "larp-dilih".into(), rampa_yukleyici: true };
        fs::create_dir_all(&h.bin_dir).unwrap();
        assert!(!durum(bul("xemfg").unwrap(), &h).cakisma.is_empty(), "XeMFG kartı dilih'e kurulmamalı");
        assert!(durum(bul("eziogg_xemfg").unwrap(), &h).cakisma.is_empty(), "eziogg dilih'te serbest");
        assert!(uyumsuz_mfg_kapat(&h).is_empty(), "kurulu değilse kapatacak bir şey yok");
        h.port_ad = "larp".into();
        assert!(durum(bul("xemfg").unwrap(), &h).cakisma.is_empty(), "resmi larp'ta engel yok");
        let _ = fs::remove_dir_all(&kok);
    }

    #[test]
    fn eziogg_her_larpta_kurulur_ve_acik_kalir() {
        // 09.12 Yiğit: eziogg resmi larp ve dilih'te çalışmalı; engel değil, şartları Rampa sağlar (baslat::eziogg_hazirla)
        let kok = std::env::temp_dir().join(format!("rampa-test-eziogg-her-{}", std::process::id()));
        let _ = fs::remove_dir_all(&kok);
        let mut h = ModHedef { bin_dir: kok.join("bin"), mods_dir: kok.join("mods"), oyun_dir: None, port_ad: "larp".into(), rampa_yukleyici: true };
        fs::create_dir_all(&h.bin_dir).unwrap();
        fs::write(kok.join("BUILD.txt"), "LarpCity v1.3.1-rc.1 (Windows NVIDIA)\r\n").unwrap();
        let et = bul("eziogg_xemfg").unwrap();
        for port in ["larp", "larp-dilih", "Gimzzy"] {
            h.port_ad = port.into();
            assert!(durum(et, &h).cakisma.is_empty(), "{port}: engel yok");
        }
        assert!(!eziogg_aktif(&h.bin_dir));
        let zp = kok.join("bin.zip");
        sahte_zip(&zp, &[("bin/dxgi.dll", b"MZ_OPTI"), ("bin/winmm.dll", b"MZ_MFG"), ("bin/OptiScaler.ini", b"[FrameGen]\r\n")]);
        fs::write(h.bin_dir.join("larp.exe"), b"MZ_LARP").unwrap();
        h.port_ad = "larp-dilih".into();
        kur(et, &zp, &h, "XeMFG").unwrap();
        assert!(eziogg_aktif(&h.bin_dir));
        assert!(uyumsuz_mfg_kapat(&h).is_empty(), "dilih'te açık kalır");
        h.port_ad = "larp".into();
        assert!(uyumsuz_mfg_kapat(&h).is_empty(), "resmi larp v1.3.1'de açık kalır");
        ac_kapa(et, &h, false).unwrap();
        assert!(!eziogg_aktif(&h.bin_dir), "kapalı paket devrede sayılmaz");
        let _ = fs::remove_dir_all(&kok);
    }

    #[test]
    fn gimzzy_eziogg_turkce_yamayi_mods_a_tasir_ve_dxgi_sahibi_soylenir() {
        // 09.12 Discord: eziogg kurulunca Gimzzy'nin Türkçe yaması (bin\winmm.dll) yedeğe kaldırılıp kapanıyordu;
        // Menyoo "bin'de dxgi var" diyor ama kimin olduğunu söylemiyordu
        let kok = std::env::temp_dir().join(format!("rampa-test-gimzzy-yama-{}", std::process::id()));
        let _ = fs::remove_dir_all(&kok);
        let h = ModHedef { bin_dir: kok.join("bin"), mods_dir: kok.join("mods"), oyun_dir: None, port_ad: "Gimzzy".into(), rampa_yukleyici: true };
        fs::create_dir_all(h.bin_dir.join("tr_yama")).unwrap();
        fs::write(h.bin_dir.join("winmm.dll"), b"MZ [gta6-tr-yama]").unwrap();
        fs::write(h.bin_dir.join("tr_yama").join("tr_yama.ini"), b"enabled=1
").unwrap();
        let et = bul("eziogg_xemfg").unwrap();
        let zp = kok.join("bin.zip");
        sahte_zip(&zp, &[("bin/dxgi.dll", b"MZ OptiScaler"), ("bin/winmm.dll", b"MZ_MFG Unlocker"), ("bin/OptiScaler.ini", b"[FrameGen]
")]);
        kur(et, &zp, &h, "XeMFG").unwrap();
        assert!(eziogg_aktif(&h.bin_dir));
        assert_eq!(fs::read(h.bin_dir.join("winmm.dll")).unwrap(), b"MZ_MFG Unlocker");
        assert!(h.bin_dir.join("mods").join(crate::yama::MOD_DLL).is_file(), "yama mods klasörüne taşındı");
        assert!(crate::yama::durum(&h.bin_dir).kurulu, "yama kurulu kalır");
        assert!(crate::modlar::xinput_yukleyici_gerekli(&h.bin_dir, &h.bin_dir.join("mods")), "yükleyici konur");
        // OptiScaler kartı: eziogg zaten içerir
        let ot = bul("optiscaler").unwrap();
        assert_eq!(dxgi_sahibi(&h.bin_dir), DxgiSahibi::Kart("eziogg_xemfg"));
        assert!(yuva_rakibi(ot, &h).is_none());
        assert!(durum(ot, &h).cakisma.contains("eziogg"), "{}", durum(ot, &h).cakisma);
        // Menyoo: version.dll, eziogg'un dxgi yuvasına dokunmaz
        let mt = bul("menyoo").unwrap();
        assert!(durum(mt, &h).cakisma.is_empty());
        assert!(yuva_rakibi(mt, &h).is_none());
        assert!(eziogg_aktif(&h.bin_dir), "eziogg açık kalır");
        let mz = kok.join("menyoo.zip");
        sahte_zip(&mz, &[("dxgi.dll", b"MZ_MENYOO"), ("menyooStuff/menyooConfig.ini", b"key=F7")]);
        kur(mt, &mz, &h, "v4.1.0").unwrap();
        assert!(h.bin_dir.join("version.dll").is_file());
        assert_eq!(fs::read(h.bin_dir.join("dxgi.dll")).unwrap(), b"MZ OptiScaler");
        assert!(eziogg_aktif(&h.bin_dir));
        let _ = fs::remove_dir_all(&kok);
    }
}

#[cfg(test)]
fn test_bin(ad: &str) -> (PathBuf, ModHedef) {
    let d = std::env::temp_dir().join(format!("rampa-paylasim-{ad}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(d.join("mods")).unwrap();
    // paylaşılan dxgi.dll yuvası testleri: özel port (larp portlarında Menyoo artık version.dll, VODKA'da mods\:
    // `menyoo_vodkada_mods_klasorunden_eziogg_ile_birlikte`, `menyoo_eski_dxgi_versiona_tasinir`)
    let h = ModHedef { bin_dir: d.clone(), mods_dir: d.join("mods"), oyun_dir: None, port_ad: "OzelTest".into(), rampa_yukleyici: true };
    (d, h)
}

#[cfg(test)]
fn iz_yaz_test(t: &ModTanim, h: &ModHedef, dosyalar: &[&str], pasif: bool) {
    let iz = Iz { surum: "v1".into(), dosyalar: dosyalar.iter().map(|s| s.to_string()).collect(), pasif };
    fs::write(iz_yolu(t, h), serde_json::to_string(&iz).unwrap()).unwrap();
}

/// 10.12 VODKA: Menyoo kurulu, sonra eziogg (OptiScaler dxgi) kuruldu, sonra Menyoo yeniden açıldı. Eskiden ikinci
/// kapatma Menyoo'nun `dxgi.dll.kapali`'sını silip yerine OptiScaler'ı koyuyordu; Menyoo "açık" görünüp OptiScaler yükleniyordu.
#[cfg(test)]
fn paylasilan_dxgi_kopyalari_karismaz() {
    let (d, h) = test_bin("sira");
    let (me, ez) = (bul("menyoo").unwrap(), bul("eziogg_xemfg").unwrap());
    // gerçek Menyoo dxgi'si gibi: "OptiScaler" sözcüğü de geçer (10.12: kart bu yüzden "kurulu değil" görünüyordu)
    fs::write(d.join("dxgi.dll"), b"MZ menyoo dx12 overlay").unwrap();
    fs::write(d.join("menyoo_gercek.dll"), b"MZ menyoo hooks; works with OptiScaler; menyooStuff").unwrap();
    assert!(!optiscaler_dll_mi(&d.join("menyoo_gercek.dll")));
    assert!(dxgi_bu_kartin_mi("menyoo", "dxgi.dll", &d.join("menyoo_gercek.dll")));
    assert!(!dxgi_bu_kartin_mi("eziogg_xemfg", "dxgi.dll", &d.join("menyoo_gercek.dll")));
    iz_yaz_test(me, &h, &["dxgi.dll"], false);
    // eziogg kurulurken yuva boşaltılır (eziogg'un izi henüz yok)
    ac_kapa(me, &h, false).unwrap();
    fs::write(d.join("dxgi.dll"), b"MZ OptiScaler 0.9.5 proxy dll").unwrap();
    fs::write(d.join("winmm.dll"), b"MZ mfg").unwrap();
    iz_yaz_test(ez, &h, &["dxgi.dll", "winmm.dll"], false);
    assert!(durum(ez, &h).kurulu && durum(me, &h).pasif);
    // Menyoo'yu aç: eziogg kapanır, Menyoo'nun kendi dosyası geri gelir
    ac_kapa(me, &h, true).unwrap();
    assert_eq!(fs::read(d.join("dxgi.dll")).unwrap(), b"MZ menyoo dx12 overlay");
    assert_eq!(fs::read(pasif_yol_mod(&d.join("dxgi.dll"), "eziogg_xemfg")).unwrap(), b"MZ OptiScaler 0.9.5 proxy dll");
    assert!(durum(me, &h).kurulu && !durum(me, &h).pasif && durum(ez, &h).pasif);
    // geri: eziogg'u aç, Menyoo kendi adlı kopyaya geçer, OptiScaler geri gelir
    ac_kapa(ez, &h, true).unwrap();
    assert_eq!(fs::read(d.join("dxgi.dll")).unwrap(), b"MZ OptiScaler 0.9.5 proxy dll");
    assert_eq!(fs::read(pasif_yol_mod(&d.join("dxgi.dll"), "menyoo")).unwrap(), b"MZ menyoo dx12 overlay");
    // Menyoo'yu kaldırmak eziogg'un dosyasına dokunmaz; Menyoo'nun aynı içerikli eski yedeği geri gelmez
    ac_kapa(me, &h, true).unwrap();
    fs::write(rampa_yedek_yol(&d.join("dxgi.dll")), b"MZ menyoo dx12 overlay").unwrap();
    kaldir(me, &h).unwrap();
    assert!(!rampa_yedek_yol(&d.join("dxgi.dll")).exists());
    assert!(!d.join("dxgi.dll").exists(), "Menyoo'nun dosyası gitti, yedeği geri gelmedi");
    assert_eq!(fs::read(pasif_yol_mod(&d.join("dxgi.dll"), "eziogg_xemfg")).unwrap(), b"MZ OptiScaler 0.9.5 proxy dll", "eziogg'un kapalı kopyası sağlam");
    assert!(durum(ez, &h).kurulu && durum(ez, &h).pasif);
    assert!(!pasif_yol_mod(&d.join("dxgi.dll"), "menyoo").exists());
    let _ = fs::remove_dir_all(&d);
}

/// Yiğit'in bilgisayarındaki durum: Menyoo izi açık ama dxgi.dll OptiScaler, eziogg kapalı ve kopyası yok.
#[cfg(test)]
fn eski_hatanin_biraktigi_dxgi_onarilir() {
    let (d, h) = test_bin("onar");
    let (me, ez) = (bul("menyoo").unwrap(), bul("eziogg_xemfg").unwrap());
    fs::write(d.join("dxgi.dll"), b"MZ OptiScaler 0.9.5 proxy dll x").unwrap();
    iz_yaz_test(me, &h, &["dxgi.dll"], false);
    iz_yaz_test(ez, &h, &["dxgi.dll", "winmm.dll"], true);
    // Menyoo "kurulu" görünmez: dosyası başkasınınki
    assert!(!durum(me, &h).kurulu);
    assert!(paylasim_onar(&h));
    assert!(!d.join("dxgi.dll").exists());
    assert!(pasif_yol_mod(&d.join("dxgi.dll"), "eziogg_xemfg").is_file());
    assert!(!durum(me, &h).kurulu, "Menyoo yeniden kurulmalı");
    assert!(durum(ez, &h).kurulu && durum(ez, &h).pasif, "eziogg kapalı ve sağlam");
    assert!(!paylasim_onar(&h), "ikinci kez bir şey yapmaz");
    let _ = fs::remove_dir_all(&d);
}

/// Elle: gerçek bir port klasöründe kartların durumu (salt okunur). `RAMPA_TEST_BIN=<bin> cargo test -- --ignored gercek_bin_durum --nocapture`
#[cfg(test)]
#[test]
#[ignore]
fn gercek_bin_durum() {
    let Some(bin) = std::env::var_os("RAMPA_TEST_BIN").map(PathBuf::from) else { return };
    let h = ModHedef { mods_dir: bin.join("mods"), bin_dir: bin, oyun_dir: None, port_ad: "VODKA".into(), rampa_yukleyici: true };
    for id in ["menyoo", "eziogg_xemfg", "optiscaler", "dlss5"] {
        let t = bul(id).unwrap();
        let d = durum(t, &h);
        println!("{id}: kurulu={} pasif={} cakisma={:?}", d.kurulu, d.pasif, d.cakisma);
    }
    println!("dxgi opti={} sahibi={:?}", optiscaler_dll_mi(&h.bin_dir.join("dxgi.dll")), matches!(dxgi_sahibi(&h.bin_dir), DxgiSahibi::Kart("menyoo")));
}

#[cfg(test)]
mod tasima_test {
    use super::*;
    #[test]
    fn kapali_modun_ayarlari_tasinir_ve_eksikler_tamamlanir() {
        let kok = std::env::temp_dir().join(format!("rampa-test-iz-ayar-{}", std::process::id()));
        let (e, y) = (kok.join("eski"), kok.join("yeni"));
        let _ = fs::remove_dir_all(&kok);
        fs::create_dir_all(&e).unwrap();
        fs::create_dir_all(&y).unwrap();
        let iz = |pasif: bool| format!(r#"{{"surum":"XeMFG","dosyalar":["OptiScaler.ini","RTXMFG-Universal.json","dxgi.dll","winmm.dll"],"pasif":{pasif}}}"#);
        // eski klasörde kapalı eziogg: DLL'ler .kapali, ayarlar yerinde
        fs::write(e.join(".rampa-mod-eziogg_xemfg.json"), iz(true)).unwrap();
        fs::write(e.join("OptiScaler.ini"), "[FrameGen]\r\nEnabled = true\r\nFGOutput = XeFG\r\n").unwrap();
        fs::write(e.join("RTXMFG-Universal.json"), "{}").unwrap();
        fs::write(e.join("dxgi.dll.kapali"), b"MZ OptiScaler").unwrap();
        fs::write(e.join("winmm.dll.kapali"), b"MZ MFG").unwrap();
        assert!(iz_tasi("eziogg_xemfg", &e, &y));
        assert!(y.join("OptiScaler.ini").is_file() && y.join("RTXMFG-Universal.json").is_file(), "kapalı modun ayarları da gelir");
        assert!(y.join("dxgi.dll.kapali").is_file() && !y.join("dxgi.dll").exists());
        // önceki sürümün eksik bıraktığı hal: yenide iz var, json yok, OptiScaler kendi varsayılanını yazmış
        fs::remove_file(y.join("RTXMFG-Universal.json")).unwrap();
        fs::write(y.join("OptiScaler.ini"), "[FrameGen]\r\nFGInput = Upscaler\r\nFGOutput = auto\r\n").unwrap();
        fs::write(y.join(".rampa-mod-eziogg_xemfg.json"), iz(false)).unwrap();
        assert_eq!(iz_ayar_tamamla("eziogg_xemfg", &e, &y), 2);
        assert!(fs::read_to_string(y.join("OptiScaler.ini")).unwrap().contains("FGOutput = XeFG"));
        assert!(y.join("OptiScaler.ini.rampa-yedek").is_file() && y.join("RTXMFG-Universal.json").is_file());
        // oyuncunun kendi XeFG ayarlı ini'sine dokunulmaz
        fs::write(y.join("OptiScaler.ini"), "FGOutput=XeFG\r\nX=1\r\n").unwrap();
        assert_eq!(iz_ayar_tamamla("eziogg_xemfg", &e, &y), 0);
        assert!(fs::read_to_string(y.join("OptiScaler.ini")).unwrap().contains("X=1"));
        let _ = fs::remove_dir_all(&kok);
    }
}

#[cfg(test)]
mod pasif_guncelleme_test {
    use super::*;
    /// 10.12 VODKA 0.5.2: eziogg açık, Menyoo kapalıyken Menyoo kendiliğinden güncellendi; Menyoo açıldı, eziogg kapandı.
    #[test]
    fn kapali_mod_guncellenince_kapali_kalir_acik_mod_acik_kalir() {
        let (d, h) = test_bin("pasif-gunc");
        let (me, ez) = (bul("menyoo").unwrap(), bul("eziogg_xemfg").unwrap());
        fs::write(d.join("dxgi.dll"), b"MZ menyoo dx12 overlay v1").unwrap();
        iz_yaz_test(me, &h, &["dxgi.dll"], false);
        ac_kapa(me, &h, false).unwrap();
        fs::write(d.join("dxgi.dll"), b"MZ OptiScaler 0.9.5 proxy dll").unwrap();
        fs::write(d.join("winmm.dll"), b"MZ mfg").unwrap();
        iz_yaz_test(ez, &h, &["dxgi.dll", "winmm.dll"], false);
        assert!(durum(me, &h).pasif && !durum(ez, &h).pasif);
        let zp = d.join("menyoo.zip");
        super::test::sahte_zip(&zp, &[("dxgi.dll", b"MZ menyoo dx12 overlay v2")]);
        kur(me, &zp, &h, "v3.7.0").unwrap();
        assert!(durum(me, &h).kurulu && durum(me, &h).pasif, "Menyoo güncellendi ama kapalı kaldı");
        assert_eq!(durum(me, &h).surum, "v3.7.0");
        assert!(durum(ez, &h).kurulu && !durum(ez, &h).pasif, "eziogg açık kaldı");
        assert_eq!(fs::read(d.join("dxgi.dll")).unwrap(), b"MZ OptiScaler 0.9.5 proxy dll");
        assert_eq!(fs::read(pasif_yol_mod(&d.join("dxgi.dll"), "menyoo")).unwrap(), b"MZ menyoo dx12 overlay v2");
        let _ = fs::remove_dir_all(&d);
    }
}

#[cfg(test)]
mod gercek_eziogg {
    /// Gerçek klasörde eziogg'u açar (Menyoo kendiliğinden kapanır): RAMPA_TEST_BIN=<VODKA klasörü>
    #[test]
    #[ignore]
    fn gercek_eziogg_ac() {
        let d = std::path::PathBuf::from(std::env::var("RAMPA_TEST_BIN").unwrap());
        let h = super::ModHedef { bin_dir: d.clone(), mods_dir: d.join("mods"), oyun_dir: None, port_ad: "VODKA".into(), rampa_yukleyici: true };
        let ez = super::bul("eziogg_xemfg").unwrap();
        super::ac_kapa(ez, &h, true).unwrap();
        let me = super::bul("menyoo").unwrap();
        println!("eziogg pasif={} menyoo pasif={}", super::durum(ez, &h).pasif, super::durum(me, &h).pasif);
    }
}

#[cfg(test)]
mod doktor_test {
    use super::*;
    #[test]
    fn acik_gorunen_kapali_mod_duzelir_digerine_dokunulmaz() {
        let (d, h) = test_bin("doktor");
        let (me, ez) = (bul("menyoo").unwrap(), bul("eziogg_xemfg").unwrap());
        // eziogg açık ve dosyası yerinde; Menyoo'nun kaydı "açık" ama dosyası kapalı kopyada
        fs::write(d.join("dxgi.dll"), b"MZ OptiScaler 0.9.5 proxy dll").unwrap();
        fs::write(d.join("winmm.dll"), b"MZ mfg").unwrap();
        iz_yaz_test(ez, &h, &["dxgi.dll", "winmm.dll"], false);
        fs::write(pasif_yol_mod(&d.join("dxgi.dll"), "menyoo"), b"MZ menyoo dx12 overlay").unwrap();
        iz_yaz_test(me, &h, &["dxgi.dll"], false);
        let v = doktor(&h);
        assert_eq!(v.len(), 1, "{v:?}");
        assert!(durum(me, &h).pasif, "Menyoo kaydı kapalı oldu");
        assert!(!durum(ez, &h).pasif, "eziogg açık kaldı");
        assert_eq!(fs::read(d.join("dxgi.dll")).unwrap(), b"MZ OptiScaler 0.9.5 proxy dll", "dosyalara dokunulmadı");
        assert!(doktor(&h).is_empty(), "ikinci kez bir şey yapmaz");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn menyoo_vodkada_mods_klasorunden_eziogg_ile_birlikte() {
        let d = std::env::temp_dir().join(format!("rampa-menyoo-vodka-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let h = ModHedef { bin_dir: d.clone(), mods_dir: d.join("mods"), oyun_dir: None, port_ad: "VODKA".into(), rampa_yukleyici: true };
        fs::create_dir_all(&d).unwrap();
        let opti = b"MZ OptiScaler 0.9.5 proxy dll".to_vec();
        fs::write(d.join("dxgi.dll"), &opti).unwrap();
        fs::write(d.join(".rampa-mod-eziogg_xemfg.json"), r#"{"surum":"v1","dosyalar":["dxgi.dll","OptiScaler.ini"],"pasif":false}"#).unwrap();
        // eski kurulum: Menyoo dxgi.dll'di, eziogg açılınca kendi adlı kapalı kopyasına gitmişti (Yiğit'in VODKA'sı, 11.12)
        fs::write(d.join("dxgi.dll.menyoo.kapali"), b"MZ menyoo dx12 v4.0.0").unwrap();
        fs::write(d.join(".rampa-mod-menyoo.json"), r#"{"surum":"v4.0.0","dosyalar":["dxgi.dll","menyooStuff/menyooConfig.ini"],"pasif":true}"#).unwrap();
        let m = bul("menyoo").unwrap();
        let e = bul("eziogg_xemfg").unwrap();

        let v = doktor(&h);
        assert!(v.iter().any(|s| s.contains("Menyoo")), "{v:?}");
        assert!(d.join("mods/MenyooDX12.dll.kapali").is_file());
        assert!(!d.join("dxgi.dll.menyoo.kapali").exists());
        assert_eq!(fs::read(d.join("dxgi.dll")).unwrap(), opti, "eziogg'un dxgi.dll'i yerinde");
        assert!(durum(m, &h).pasif);
        assert!(durum(m, &h).cakisma.is_empty());
        assert!(doktor(&h).is_empty(), "ikinci kez bir şey yapmaz");

        // Menyoo açılınca eziogg kapanmaz, eziogg açılırken de Menyoo
        assert!(yuva_rakibi(m, &h).is_none());
        ac_kapa(m, &h, true).unwrap();
        assert!(d.join("mods/MenyooDX12.dll").is_file());
        assert!(!durum(e, &h).pasif, "eziogg açık kalır");
        assert_eq!(fs::read(d.join("dxgi.dll")).unwrap(), opti);
        assert!(yuva_rakibi(e, &h).is_none());
        assert!(xinput_yukleyici_gerekli(&h.bin_dir, &h.mods_dir));

        // kapalıyken güncelleme: yeni sürüm mods\'a gelir, kapalı kalır, eziogg'a dokunulmaz
        ac_kapa(m, &h, false).unwrap();
        assert!(d.join("mods/MenyooDX12.dll.kapali").is_file());
        let z = d.join("menyoo401.zip");
        super::test::sahte_zip(&z, &[
            ("Menyoo-DX12-v4.0.1-Windows-x64/dxgi.dll", b"MZ menyoo dx12 v4.0.1"),
            ("Menyoo-DX12-v4.0.1-Windows-x64/menyooStuff/version.txt", b"v4.0.1"),
        ]);
        kur(m, &z, &h, "v4.0.1").unwrap();
        assert_eq!(fs::read(d.join("mods/MenyooDX12.dll.kapali")).unwrap(), b"MZ menyoo dx12 v4.0.1");
        assert!(!d.join("mods/MenyooDX12.dll").exists(), "kapalı mod kapalı kalır");
        assert!(durum(m, &h).pasif);
        assert_eq!(fs::read(d.join("dxgi.dll")).unwrap(), opti);
        assert!(!durum(e, &h).pasif);

        // başka portta Menyoo version.dll (dxgi yuvası OptiScaler'a kalır)
        assert_eq!(kur_hedefi(m, &h, "Menyoo-DX12-v4.0.1-Windows-x64/dxgi.dll").as_deref(), Some("mods/MenyooDX12.dll"));
        let larp = ModHedef { port_ad: "larp".into(), bin_dir: d.join("bin"), ..h.clone() };
        assert_eq!(kur_hedefi(m, &larp, "Menyoo-DX12-v4.0.1-Windows-x64/dxgi.dll").as_deref(), Some("version.dll"));
        assert!(!dxgi_yuvasinda(m, &larp));

        kaldir(m, &h).unwrap();
        assert!(!d.join("mods/MenyooDX12.dll.kapali").exists());
        assert_eq!(fs::read(d.join("dxgi.dll")).unwrap(), opti, "kaldırmak eziogg'a dokunmaz");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn menyoo_eski_dxgi_versiona_tasinir() {
        let d = std::env::temp_dir().join(format!("rampa-menyoo-version-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let h = ModHedef { bin_dir: d.join("bin"), mods_dir: d.join("mods"), oyun_dir: None, port_ad: "larp".into(), rampa_yukleyici: true };
        fs::create_dir_all(h.bin_dir.join("menyooStuff")).unwrap();
        let m = bul("menyoo").unwrap();
        // eski Rampa kurulumu: dxgi.dll + kayıt
        fs::write(h.bin_dir.join("dxgi.dll"), b"MZ menyoo dx12 v3").unwrap();
        fs::write(h.bin_dir.join("menyooStuff").join("menyooConfig.ini"), b"key=F7").unwrap();
        fs::write(iz_yolu(m, &h), r#"{"surum":"v3.1.8","dosyalar":["dxgi.dll","menyooStuff/menyooConfig.ini"],"pasif":false}"#).unwrap();
        assert!(durum(m, &h).kurulu && durum(m, &h).surum == "v3.1.8");
        assert!(menyoo_versiona_tasi(&h));
        assert!(!h.bin_dir.join("dxgi.dll").exists());
        assert_eq!(fs::read(h.bin_dir.join("version.dll")).unwrap(), b"MZ menyoo dx12 v3");
        assert!(durum(m, &h).kurulu);
        let iz: Iz = serde_json::from_str(&fs::read_to_string(iz_yolu(m, &h)).unwrap()).unwrap();
        assert!(iz.dosyalar.iter().any(|d| d.eq_ignore_ascii_case("version.dll")));
        assert!(!iz.dosyalar.iter().any(|d| d.eq_ignore_ascii_case("dxgi.dll")));
        assert!(!menyoo_versiona_tasi(&h), "ikinci kez dokunmaz");
        let _ = fs::remove_dir_all(&d);
    }
}

#[cfg(test)]
mod truekeys_vodka_test {
    use super::*;

    #[test]
    fn surum_kapisi() {
        assert!(!truekeys_vodka_destekler("v0.4.1"));
        assert!(truekeys_vodka_destekler("v0.4.2"));
        assert!(truekeys_vodka_destekler("0.4.3"));
        assert!(!truekeys_vodka_destekler("elle"));
    }

    #[test]
    fn bindings_kapat_geri_al() {
        let on = "Sensitivity = 0.135\r\nEnabled = 1 # mine\r\nMoveUp = W\r\n";
        let off = tk_vodka_kapat(on).unwrap();
        assert!(off.contains("Enabled = 0  # truekeys; before: Enabled = 1 # mine\r\n"));
        assert!(!tk_vodka_modu_acik(&off));
        assert_eq!(tk_vodka_geri_al(&off).unwrap(), on);
        // Satır yoksa VODKA'nın varsayılanı açık: en üste eklenir.
        let off = tk_vodka_kapat("MoveUp = W\n").unwrap();
        assert!(off.starts_with("Enabled = 0  # truekeys; before: not set\n"));
        assert!(tk_vodka_geri_al("MoveUp = W\n").is_none());
        assert!(tk_vodka_kapat("").unwrap().starts_with("Enabled = 0  # truekeys; before: not set"));
    }

    #[test]
    fn ini_vodka_satiri() {
        let ini = "[options]\naim_key = Mouse2\n\n[foot]\nW = MOVE_UD*-1\n";
        let on = truekeys_vodka_ini_yaz(ini, true);
        assert!(on.contains("[options]\nvodka = on\n"));
        assert!(truekeys_vodka_ini_var(&on));
        let off = truekeys_vodka_ini_yaz(&on, false);
        assert!(off.contains("vodka = off"));
        assert!(truekeys_vodka_ini_var(&off));
        let yok = truekeys_vodka_ini_yaz("[foot]\nW = MOVE_UD*-1\n", true);
        assert!(yok.starts_with("[options]\nvodka = on\n"));
    }

    #[test]
    fn kurulum_argumanlari() {
        let d = Path::new("C:/game");
        let a = truekeys_kur_argumanlari("VODKA", d, "v0.4.3");
        assert_eq!(a.last().unwrap().to_string_lossy(), "--vodka");
        let b = truekeys_kur_argumanlari("larp", d, "v0.4.3");
        assert_eq!(b.last().unwrap().to_string_lossy(), "--no-vodka");
        let c = truekeys_kur_argumanlari("VODKA", d, "v0.4.1");
        assert_eq!(c.len(), 2, "0.4.1 bayrağı bilmez");
    }
}
