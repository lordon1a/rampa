//! larp paketiyle ilgili her şey: klasör, sürüm, oyun klasörü, başlatma, settings.ini ön ayarları.
//! Rampa oyun ya da larp dosyası taşımaz; kullanıcının indirdiği resmi larp paketini kullanır.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Dosya bir Windows programı mı (MZ başlığı). Bozuk ya da yarım inmiş larp.exe'yi çalıştırmak
/// Windows'un "16 bit uygulama" hata penceresini açtırıyordu.
fn pe_mi(yol: &Path) -> bool {
    use std::io::Read;
    let mut b = [0u8; 2];
    fs::File::open(yol).and_then(|mut f| f.read_exact(&mut b)).is_ok() && &b == b"MZ"
}

pub struct Paket {
    pub dir: PathBuf,
}

/// BUILD.txt ilk satırındaki sürüm: "larp v1.1.6 [Windows NVIDIA / Stable] …" ve 1.1.12'den beri
/// "Larp Community Enhanced Fork v1.1.12 (Windows NVIDIA)" → "v1.1.12" (rakamla başlayan ilk v…).
pub fn build_surumu(ilk: &str) -> Option<String> {
    ilk.split_whitespace()
        .find(|t| (t.starts_with('v') || t.starts_with('V')) && t[1..].starts_with(|c: char| c.is_ascii_digit()))
        .map(|t| format!("v{}", t[1..].trim_end_matches(|c: char| !c.is_ascii_alphanumeric())))
}

/// SAS-CNF klasör/zip adından veya başlık satırından sürüm çıkarır ("SAS-CNF-LARP-LAUNCHER-1.4.2" -> "v1.4.2").
pub fn sas_ad_surum(metin: &str) -> Option<String> {
    for parca in metin.split(|c: char| c.is_whitespace() || c == '-' || c == '_') {
        let p = parca.trim_start_matches(['v', 'V']).trim_end_matches(|c: char| !c.is_ascii_digit());
        if p.contains('.') && p.chars().all(|c| c.is_ascii_digit() || c == '.') {
            return Some(format!("v{p}"));
        }
    }
    None
}

/// `Paket::surum`'ün gösterim önekini ("VODKA v0.4.13", "larp-dilih v1.2.4.3", "SAS-CNF v1.6", "Gimzzy 3.0.0")
/// atar; kalan, deponun etiketiyle `indir::yeni_mi` ile karşılaştırılır. Önek kalırsa sürüm 0 sayılır ve
/// en son sürümde de hep "güncelleme var" görünür (09.12: SAS-CNF'te oluyordu).
pub fn surum_etiketi(surum: &str) -> &str {
    let s = surum.trim();
    for onek in ["VODKA", "larp-dilih", "SAS-CNF", "Gimzzy"] {
        if let Some(k) = s.strip_prefix(onek) {
            return k.trim();
        }
    }
    s
}

/// larp/dilih paket klasörü: bin\larp.exe gerçek bir PE ve yanında/üstünde paket işareti.
/// 1.2.6-rc ve dilih 1.4 launch.ps1 göndermiyor; yalnız exe'ye bakmak da yetmez (boş klasör).
pub fn larp_klasoru_mu(dir: &Path) -> bool {
    let bin = dir.join("bin");
    if !pe_mi(&bin.join("larp.exe")) {
        return false;
    }
    bin.join("launch.ps1").is_file()
        || bin.join("BUILD.txt").is_file()
        || bin.join("shader-replace").is_dir()
        || dir.join("BUILD.txt").is_file()
        || dir.join("configure.cmd").is_file()
        || dir.join("configure.ps1").is_file()
        || dir.join("options.ini").is_file()
        || dir.join("dilih-stable.exe").is_file()
        || dir.join("larp-launcher.exe").is_file()
}

impl Paket {
    /// Klasör larp paketi mi: bin\larp.exe + paket işareti (launch.ps1, BUILD.txt, shader-replace,
    /// configure.cmd/ps1, options.ini ya da dilih-stable.exe). VODKA: kökte vodka.exe + shader-replace\.
    pub fn ac(dir: &Path) -> Option<Paket> {
        (larp_klasoru_mu(dir) || crate::vodka::klasoru(dir)).then(|| Paket { dir: dir.to_path_buf() })
    }

    /// VODKA (`skuza-oss/vodka`): bin\ yok, vodka.exe kökte; ortam ve yollar başlatıcısındaki gibi (bkz. vodka.rs).
    pub fn vodka(&self) -> bool {
        crate::vodka::klasoru(&self.dir)
    }

    /// Port exe'sinin, runtime'larının ve mod yükleyicilerinin klasörü: larp paketlerinde bin\, VODKA'da kök.
    pub fn bin(&self) -> PathBuf {
        if self.vodka() {
            self.dir.clone()
        } else {
            self.dir.join("bin")
        }
    }

    /// BUILD.txt ilk satırı: "larp v1.1.6 [Windows NVIDIA / Stable] - main c048b3a - ..." -> "v1.1.6"
    pub fn surum(&self) -> String {
        if self.vodka() {
            return crate::vodka::surum(&self.dir);
        }
        if self.dilih() {
            if let Ok(m) = fs::read_to_string(self.dir.join(".rampa-dilih-surum")) {
                let s = m.trim_start_matches('\u{feff}').lines().next().unwrap_or("").trim();
                if !s.is_empty() {
                    let v = if s.starts_with('v') || s.starts_with('V') { s.to_string() } else { format!("v{s}") };
                    return format!("larp-dilih {v}");
                }
            }
            // elle indirilen paket (Rampa'nın işareti yok): CHANGELOG.md'nin ilk sürüm başlığı. Klasör adı
            // yeniden adlandırılmış olabilir; BUILD.txt'te yalnız commit var ("larp-dilih tester package larp-dilih-5bce028d6")
            if let Some(v) = fs::read_to_string(self.dir.join("CHANGELOG.md")).ok().and_then(|m| crate::dilih::changelog_surum(&m)) {
                return format!("larp-dilih {v}");
            }
            if let Some(ad) = self.dir.file_name().and_then(|n| n.to_str()) {
                if let Some(v) = sas_ad_surum(ad) {
                    return format!("larp-dilih {v}");
                }
            }
            // dilih 1.4: "dilih-stable 1.4, package dilih-stable-1.4-..." (bin\BUILD.txt)
            if let Ok(b) = fs::read_to_string(self.dir.join("bin").join("BUILD.txt")) {
                if let Some(v) = b.lines().next().and_then(sas_ad_surum) {
                    return format!("larp-dilih {v}");
                }
            }
            if let Ok(b) = fs::read_to_string(self.dir.join("BUILD.txt")) {
                if let Some(v) = build_surumu(b.lines().next().unwrap_or("")) {
                    return format!("larp-dilih {v}");
                }
            }
            return "larp-dilih".into();
        }
        if self.sas_cnf() {
            if let Ok(m) = fs::read_to_string(self.dir.join(".rampa-sas-surum")) {
                let s = m.trim_start_matches('\u{feff}').lines().next().unwrap_or("").trim();
                if !s.is_empty() {
                    let v = if s.starts_with('v') || s.starts_with('V') { s.to_string() } else { format!("v{s}") };
                    return format!("SAS-CNF {v}");
                }
            }
            if let Some(ad) = self.dir.file_name().and_then(|n| n.to_str()) {
                if let Some(v) = sas_ad_surum(ad) {
                    return format!("SAS-CNF {v}");
                }
            }
            if let Ok(r) = fs::read_to_string(self.dir.join("README.txt")) {
                for l in r.lines().take(6) {
                    if let Some(v) = sas_ad_surum(l) {
                        return format!("SAS-CNF {v}");
                    }
                }
            }
            return "SAS-CNF".into();
        }
        // Gimzzy: CHANGES.txt ilk satırı "GIMZZY larp 2.0.0 - CHANGES (…)" -> "Gimzzy 2.0.0". COPYRIGHT-GIMZZY.txt'siz
        // yeniden derlemeler (KeyboardFix+Stability) de bu satırla Gimzzy görünür; BUILD.txt onlarda tabanın
        // ("LARP v1.2.3") sürümünü söyler
        {
            if let Some(s) = fs::read_to_string(self.dir.join("CHANGES.txt")).ok().and_then(|m| {
                let l = m.trim_start_matches('\u{feff}').lines().next()?.to_string();
                if !l.trim_start().to_ascii_uppercase().starts_with("GIMZZY") {
                    return None;
                }
                let i = l.find("larp ")? + 5;
                l[i..].split_whitespace().next().map(|v| format!("Gimzzy {v}"))
            }) {
                return s;
            }
        }
        // Test derlemeleri (ör. v1.3.1-rc.3-test1) yalnız bin\larp.exe + TEST-BUILD.txt getirir, BUILD.txt eski
        // sürümde kalır: ikisinden yenisi geçerli, yoksa kurulan test sürümü hep "güncelleme var" görünür.
        let oku = |ad: &str| {
            fs::read_to_string(self.dir.join(ad))
                .ok()
                .and_then(|s| build_surumu(s.trim_start_matches('\u{feff}').lines().next().unwrap_or("")))
        };
        match (oku("BUILD.txt"), oku("TEST-BUILD.txt")) {
            (Some(b), Some(t)) if crate::indir::yeni_mi(&t, &b) => t,
            (Some(b), _) => b,
            (None, Some(t)) => t,
            (None, None) => "?".into(),
        }
    }

    pub fn oyun_dir(&self) -> Option<PathBuf> {
        if self.vodka() {
            return crate::vodka::oyun_dir(&self.dir);
        }
        let s = fs::read_to_string(self.dir.join("game-dir.txt")).ok()?;
        // configure.ps1 (PowerShell 5.1 Set-Content -Encoding utf8) dosyanın başına BOM koyar
        let s = s.trim_start_matches('\u{feff}').lines().next()?.trim();
        (!s.is_empty()).then(|| PathBuf::from(s))
    }

    /// configure.cmd'nin yaptığını yapar: oyun klasörünü game-dir.txt'ye yazar (BOM'suz; launch.ps1 ikisini de okur).
    pub fn oyun_yaz(&self, oyun: &Path) -> std::io::Result<()> {
        if self.vodka() {
            return crate::vodka::oyun_yaz(&self.dir, oyun);
        }
        fs::write(self.dir.join("game-dir.txt"), format!("{}\r\n", oyun.display()))
    }

    pub fn oyun_var(&self) -> bool {
        self.oyun_dir().map_or(false, |d| d.join("game_scarlett_master.exe").is_file())
    }

    /// Gimzzy'nin larp paketi (Gimzzy-Larp): kayıtlar, ayarlar ve log %APPDATA%\GimzzyLarp'ta, önbelleğin
    /// yeri oradaki cache-dir.txt'de, options.ini'de fazladan seçenekler, tuşlar bin\bindings.ini'de.
    pub fn gimzzy(&self) -> bool {
        self.dir.join("COPYRIGHT-GIMZZY.txt").is_file()
    }

    /// SAS-CNF paketi (`SASKOMANDO/SAS-CNF-LARP-LAUNCHER`, `larp-amd` tabanlı + telefon web uygulamaları).
    pub fn sas_cnf(&self) -> bool {
        self.dir.join("sas-launcher.exe").is_file()
    }

    /// larp-dilih paketi (`RicerBoy/DropItLikeItsHot`, CNF tabanlı + DualSense, DLSS/bellek fix'leri).
    /// larp-dilih klasörüne resmi larp güncellemesi açılmış mı (Rampa v0.6.31 ve öncesi hatası, 09.12): BUILD.txt
    /// resmi larp'ın ("LarpCity …" / "larp v…"), bin\larp.exe artık dilih'in değil. Oyun bu karışık klasörde çökebilir;
    /// Rampa dilih'i yeni klasöre yeniden kurar (ayarlar ve kayıtlar taşınır).
    pub fn dilih_bozuk(&self) -> bool {
        self.dilih() && Self::dilih_bozuk_mu(&self.dir)
    }

    /// Klasördeki BUILD.txt resmi larp'ın paketinden mi (larp-dilih kendisi "larp-dilih tester package …" yazar).
    pub fn dilih_bozuk_mu(dir: &Path) -> bool {
        // dilih 1.4 BUILD.txt'yi bin\ altına taşıdı; eski paketler kökte tutuyor.
        let oku = |p: &Path| {
            fs::read_to_string(p)
                .ok()
                .and_then(|b| b.trim_start_matches('\u{feff}').lines().next().map(|l| l.to_string()))
        };
        let Some(b) = oku(&dir.join("BUILD.txt")).or_else(|| oku(&dir.join("bin").join("BUILD.txt"))) else {
            return false;
        };
        let ilk = b.to_ascii_lowercase();
        !ilk.contains("dilih") && (ilk.starts_with("larpcity") || ilk.starts_with("larp v"))
    }

    pub fn dilih(&self) -> bool {
        dilih_klasoru(&self.dir)
    }

    /// dilih 1.4+: launcher dilih-stable.exe, kullanıcı verisi %LOCALAPPDATA%\dilih-stable altında.
    fn dilih_yeni(&self) -> bool {
        if !self.dilih() {
            return false;
        }
        self.dir.join("dilih-stable.exe").is_file()
            || fs::read_to_string(self.dir.join("bin").join("BUILD.txt"))
                .ok()
                .and_then(|b| {
                    b.trim_start_matches('\u{feff}')
                        .lines()
                        .next()
                        .map(|l| l.to_ascii_lowercase().starts_with("dilih-stable"))
                })
                .unwrap_or(false)
    }

    /// Gimzzy'nin exe'si ve launch.ps1'i: COPYRIGHT-GIMZZY.txt'li paket ya da CHANGES.txt'i "GIMZZY" diye başlayan
    /// yeniden derleme (KeyboardFix+Stability). Bunlar klavye/fareyi yalnız LARP_MNK_BINDINGS ile alır; kayıt ve
    /// önbellek yeri yine gimzzy()'ye göre (yeniden derlemelerde paketin içinde) kalır.
    pub fn gimzzy_tabani(&self) -> bool {
        self.gimzzy() || self.surum().starts_with("Gimzzy ")
    }

    /// Gimzzy V4 ve sonrası (4.0.x): F10 kare sınırı (30-144, settings.ini), çıkış kodu 199 yeniden başlatma,
    /// yerel klavye/PlayStation simgeleri, Darner tuş düzeni (`A = Shift, Enter`), deneysel AMD/Intel desteği.
    pub fn gimzzy_v4(&self) -> bool {
        if !self.gimzzy_tabani() {
            return false;
        }
        let s = self.surum();
        let v = s.strip_prefix("Gimzzy ").unwrap_or("").trim_start_matches(['v', 'V']);
        if v.split('.').next().and_then(|n| n.parse::<u32>().ok()).is_some_and(|n| n >= 4) {
            return true;
        }
        fs::read_to_string(self.bin().join("launch.ps1"))
            .map_or(false, |m| m.contains("ExitCode -eq 199") || m.contains("Core\\(TM\\) Ultra"))
    }

    /// %APPDATA%\GimzzyLarp (testte RAMPA_GIMZZY_EV).
    pub fn gimzzy_ev() -> Option<PathBuf> {
        std::env::var_os("RAMPA_GIMZZY_EV")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("GimzzyLarp")))
    }

    fn ev_alti(&self, ad: &str) -> PathBuf {
        match Self::gimzzy_ev() {
            Some(e) if self.gimzzy() => e.join(ad),
            _ => self.dir.join(ad),
        }
    }

    /// Kayıtlar ve ayarlar (LARP_DATA_DIR): seçili oyuncu profilinin klasörü (`profil::data_dir_icin`); varsayılan
    /// profilde paketin kendi klasörü (`data_dir_varsayilan`).
    pub fn data_dir(&self) -> PathBuf {
        crate::profil::data_dir_icin(&crate::profil::aktif(), &self.data_dir_varsayilan(), &self.dir)
    }

    /// Paketin kendi kayıt/ayar klasörü (varsayılan profil). larp-dilih: başlatıcısında Folders'tan başka klasör
    /// seçildiyse o (`launcher.ini` `data_dir`, bütün dilih sürümlerinde ortak; klasör yoksa paketin data\'sı, dilih gibi).
    pub fn data_dir_varsayilan(&self) -> PathBuf {
        if self.vodka() {
            return crate::vodka::data_dir(&self.dir);
        }
        if self.dilih() {
            if let Some(d) = crate::dilih::klasor(&crate::dilih::baslatici_ayar(), "data_dir") {
                return d;
            }
            // dilih 1.4: kayıtlar/Ayarlar %LOCALAPPDATA%\dilih-stable\data altında (paketin data\'sı yalnızca varsayılan)
            if self.dilih_yeni() {
                if let Some(d) = dilih_kullanici_dir() {
                    return d.join("data");
                }
            }
        }
        self.ev_alti("data")
    }

    /// play.log ve zip-logs çıktısı.
    pub fn log_dir(&self) -> PathBuf {
        if self.vodka() {
            return crate::vodka::log_dir(&self.dir);
        }
        // dilih 1.4: launcher logları %LOCALAPPDATA%\dilih-stable\launcher\logs altında
        if self.dilih_yeni() {
            if let Some(d) = std::env::var_os("LARP_LAUNCHER_DIR") {
                return PathBuf::from(d).join("logs");
            }
            if let Some(d) = crate::dilih::yeni_dir() {
                return d.join("logs");
            }
        }
        self.ev_alti("logs")
    }

    /// Shader önbelleği (LARP_CACHE_DIR). Gimzzy: cache-dir.txt ('default' = paketin cache\'i).
    pub fn cache_dir(&self) -> PathBuf {
        if self.vodka() {
            return crate::vodka::cache_dir(&self.dir);
        }
        let yerel = self.dir.join("cache");
        if self.dilih() {
            // dilih başlatıcısının Folders → cache_dir'i (Rampa'nın ön derlemesi ve oyun aynı önbelleği kullansın)
            if let Some(d) = crate::dilih::klasor(&crate::dilih::baslatici_ayar(), "cache_dir") {
                return d;
            }
            // dilih 1.4 CacheDefault: paket cache'i eski sürümden dosya taşıyorsa o, yoksa kullanıcı klasörü.
            if self.dilih_yeni() {
                let dolu = fs::read_dir(&yerel).map(|mut r| r.next().is_some()).unwrap_or(false);
                if !dolu {
                    if let Some(d) = dilih_kullanici_dir() {
                        return d.join("cache");
                    }
                }
            }
            return yerel;
        }
        if !self.gimzzy() {
            return yerel;
        }
        let Some(s) = Self::gimzzy_ev().and_then(|e| fs::read_to_string(e.join("cache-dir.txt")).ok()) else { return yerel };
        let s = s.trim_start_matches('\u{feff}').lines().next().unwrap_or("").trim().to_string();
        if s.is_empty() || s.eq_ignore_ascii_case("default") {
            return yerel;
        }
        let q = PathBuf::from(&s);
        // launch.ps1 gibi: kayıtlı klasörün sürücüsü yoksa paketin cache\'i
        match q.components().next() {
            Some(std::path::Component::Prefix(p)) if Path::new(&format!("{}\\", p.as_os_str().to_string_lossy())).exists() => q,
            _ => yerel,
        }
    }

    /// Gimzzy: ilk açılışta launch.ps1'in yaptığı hazırlık. cache-dir.txt yoksa 'default' yazar (yoksa
    /// paketin kendi başlatıcısı soru sorar), eski data\ klasörünü %APPDATA%'ya bir kez kopyalar.
    pub fn gimzzy_hazirla(&self) -> std::io::Result<()> {
        let Some(ev) = Self::gimzzy_ev().filter(|_| self.gimzzy()) else { return Ok(()) };
        fs::create_dir_all(&ev)?;
        let secim = ev.join("cache-dir.txt");
        if !secim.exists() {
            fs::write(&secim, "default\r\n")?;
        }
        let yeni = ev.join("data");
        let eski = self.dir.join("data");
        if !yeni.exists() && eski.is_dir() {
            let ara = ev.join("data.copying");
            let _ = fs::remove_dir_all(&ara);
            kopyala(&eski, &ara)?;
            fs::rename(&ara, &yeni)?;
        }
        Ok(())
    }

    pub fn ayar_dosyasi(&self) -> PathBuf {
        self.data_dir().join("7952987A").join("settings.ini")
    }

    pub fn larp_exe(&self) -> PathBuf {
        if self.vodka() {
            self.dir.join(crate::vodka::EXE)
        } else {
            self.bin().join("larp.exe")
        }
    }

    /// NVIDIA shader heap:
    /// - Gimzzy (`bin\nvidia-profile.ps1` varsa): `-Status` 0 dönerse `1 GB` ayarlıdır.
    /// - Resmi larp: `larp.exe nv-profile` -> `profile "larp", shader heap 1024 MiB (0x40000000)`.
    pub fn shader_heap(&self) -> Option<String> {
        // larp-dilih: alt komut `nvprofile` (tiresiz; `nv-profile` dilih'te yok, hata verip "ayarsız" gösteriyordu).
        // Yöneticisiz çalışınca yalnız bakar: 0 = ayarlı, 2 = yazmak için yönetici gerekir (ayarsız), 3 = NVIDIA değil.
        // dilih'in kendi başlatıcısı da önce böyle çalıştırır (MainForm.NvprofileAsking).
        if self.vodka() {
            let mut c = Command::new(self.larp_exe());
            c.arg("nvprofile").current_dir(&self.dir);
            #[cfg(windows)]
            c.creation_flags(CREATE_NO_WINDOW);
            let o = c.output().ok()?;
            return matches!(o.status.code(), Some(0) | Some(3)).then(|| t!("ayarlı", "set"));
        }
        if self.dilih() {
            let mut c = Command::new(self.larp_exe());
            c.arg("nvprofile").current_dir(&self.dir);
            #[cfg(windows)]
            c.creation_flags(CREATE_NO_WINDOW);
            let o = c.output().ok()?;
            if o.status.code() != Some(0) {
                return None;
            }
            let metin = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
            return Some(match crate::dilih::heap_mb(&metin) {
                Some(mb) if mb % 1024 == 0 => format!("{} GB", mb / 1024),
                Some(mb) => format!("{mb} MB"),
                None => t!("ayarlı", "set"),
            });
        }
        let ps1 = self.bin().join("nvidia-profile.ps1");
        if ps1.is_file() {
            let mut c = Command::new("powershell");
            c.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
                .arg(&ps1)
                .arg("-Status");
            #[cfg(windows)]
            c.creation_flags(CREATE_NO_WINDOW);
            let o = c.output().ok()?;
            return o.status.success().then(|| "1 GB".into());
        }
        let mut c = Command::new(self.larp_exe());
        c.arg("nv-profile");
        #[cfg(windows)]
        c.creation_flags(CREATE_NO_WINDOW);
        let o = c.output().ok()?;
        if !o.status.success() {
            return None;
        }
        let s = String::from_utf8_lossy(&o.stdout);
        let i = s.find("shader heap ")? + "shader heap ".len();
        let mb: u32 = s[i..].split_whitespace().next()?.parse().ok()?;
        Some(if mb % 1024 == 0 { format!("{} GB", mb / 1024) } else { format!("{mb} MB") })
    }

    /// NVIDIA shader heap'i 1024 MB yapar (Windows UAC yönetici izni sorar).
    /// Gimzzy'de `bin\nvidia-profile.ps1`, resmi larp'ta `larp.exe nv-profile --mb 1024` çalıştırır.
    pub fn shader_heap_ayarla(&self) {
        let ps1 = self.bin().join("nvidia-profile.ps1");
        let cmd = if self.dilih() || self.vodka() {
            // dilih'in kendisi boyutu seçer (12 GB+ kartta 2048, altında 1024 MiB; elle büyütülmüşse korur)
            let exe = self.larp_exe().display().to_string().replace('\'', "''");
            format!("Start-Process -FilePath '{exe}' -ArgumentList 'nvprofile' -Verb RunAs -Wait -WindowStyle Hidden")
        } else if ps1.is_file() {
            let p = ps1.display().to_string().replace('\'', "''");
            format!("Start-Process -FilePath 'powershell.exe' -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File','\"{p}\"' -Verb RunAs -Wait")
        } else {
            let exe = self.larp_exe().display().to_string().replace('\'', "''");
            format!("Start-Process -FilePath '{exe}' -ArgumentList 'nv-profile','--mb','1024' -Verb RunAs -Wait")
        };
        let mut c = Command::new("powershell");
        c.args(["-NoProfile", "-Command", &cmd]);
        #[cfg(windows)]
        c.creation_flags(CREATE_NO_WINDOW);
        let _ = c.status();
    }
}

/// Yeni pakete geçerken eskisinden taşınanlar (eskiler silinmez):
/// - settings.ini (F10 ayarları: FG, ölçekleyici…) yenisinde yoksa; yalnız aynı türden (resmi→resmi, Gimzzy→Gimzzy)
/// - kayıtlar (saves) yenisinde yoksa ya da boşsa; oyunun kendi kayıt biçimi, her pakette aynı
/// Taşınanların adlarını döndürür.
pub fn ayar_tasi(eski: &Paket, yeni: &Paket) -> Vec<&'static str> {
    let mut v = Vec::new();
    if eski.dir == yeni.dir {
        return v;
    }
    let (ea, ya) = (eski.ayar_dosyasi(), yeni.ayar_dosyasi());
    if eski.gimzzy() == yeni.gimzzy() && ea.is_file() && !ya.exists() {
        if ya.parent().map_or(false, |d| fs::create_dir_all(d).is_ok()) && fs::copy(&ea, &ya).is_ok() {
            v.push("ayarlar");
        }
    }
    let (ek, yk) = (ea.with_file_name("saves"), ya.with_file_name("saves"));
    let bos = |d: &Path| fs::read_dir(d).map_or(true, |mut r| r.next().is_none());
    if !bos(&ek) && bos(&yk) && kopyala(&ek, &yk).is_ok() {
        v.push("kayıtlar");
    }
    // tuşlar (controls.ini: tuş atamaları, fare, klavye ile sürüş); aynı türden ve yenisinde yoksa
    let (ec, yc) = (eski.dir.join("controls.ini"), yeni.dir.join("controls.ini"));
    if eski.gimzzy() == yeni.gimzzy() && ec.is_file() && !yc.exists() && fs::copy(&ec, &yc).is_ok() {
        v.push("tuşlar");
    }
    v
}

/// Yeni pakete geçerken modlar ve Türkçe yama da gelir (yenisinde yoksa; eskisi yerinde kalır).
/// `hepsi`: `mods\`'taki elle konmuş DLL'ler de (kullanıcının kendi eski paketi); değilse yalnız Rampa'nın kurdukları.
/// Döner: taşınanların adları ("Türkçe yama", mod adları).
/// Yeni dilih klasörüne eski dilih klasörünün shader/pipeline önbelleği (09.12 Yiğit: "dilih'le oyuna girmiştim,
/// yine shader yükledi"). Yeni klasörde olmayan önbellek alt klasörleri (`pipelines`: önceki oturumların pipeline
/// listesi ve blob'ları; `shaders`, `images`, `dstorage`) taşınır: aynı diskte anında. Var olanlara dokunulmaz; dilih'in
/// ön derlemesi (`--if-needed`) geçersiz kalanı kendisi yeniden yapar. Döner: taşınan alt klasör sayısı.
pub fn dilih_onbellek_devral(eski: &Paket, yeni: &Paket) -> u32 {
    let (e, y) = (eski.cache_dir(), yeni.cache_dir());
    if !e.is_dir() || crate::bakim::ayni_yol(&e, &y) || crate::bakim::ayni_yol(&eski.dir, &yeni.dir) {
        return 0;
    }
    let _ = fs::create_dir_all(&y);
    let mut n = 0;
    for ad in ["pipelines", "shaders", "images", "dstorage"] {
        let (k, h) = (e.join(ad), y.join(ad));
        if k.is_dir() && !h.exists() && fs::rename(&k, &h).is_ok() {
            n += 1;
        }
    }
    n
}

pub fn eklenti_tasi(eski: &Paket, yeni: &Paket, hepsi: bool) -> Vec<String> {
    let mut v = Vec::new();
    if eski.dir == yeni.dir {
        return v;
    }
    if crate::yama::pakete_tasi(&eski.bin(), &yeni.bin()) {
        v.push(t!("Türkçe yama", "Turkish patch"));
    }
    v.extend(crate::modlar::pakete_tasi(eski, yeni, hepsi));
    // larp-dilih'in MFG Unlocker'ı: dilih başlatıcısının düğmesi bin\mfg\winmm.dll'e indirir, zip'te yok
    let (em, ym) = (eski.bin().join("mfg"), yeni.bin().join("mfg"));
    if eski.dilih() && yeni.dilih() && em.join("winmm.dll").is_file() && !ym.join("winmm.dll").exists() && kopyala(&em, &ym).is_ok() {
        v.push("MFG Unlocker".into());
    }
    v
}

fn kopyala(kaynak: &Path, hedef: &Path) -> std::io::Result<()> {
    fs::create_dir_all(hedef)?;
    for e in fs::read_dir(kaynak)? {
        let e = e?;
        let h = hedef.join(e.file_name());
        if e.file_type()?.is_dir() {
            kopyala(&e.path(), &h)?;
        } else {
            fs::copy(e.path(), h)?;
        }
    }
    Ok(())
}

/// Gezinmeye değmeyen klasörler (oyun ya da larp bunların içinde olmaz, taraması uzun sürer).
fn atla(ad: &str) -> bool {
    let a = ad.to_ascii_lowercase();
    a.starts_with('.')
        || a.starts_with('$')
        || ["windows", "node_modules", "programdata", "appdata", "program files", "program files (x86)", "system volume information", "winsxs", "cache", "logs"]
            .contains(&a.as_str())
}

/// Katman katman (genişlik öncelikli) arar; ilk uyan klasörü döndürür. En çok `derinlik` alt seviye,
/// en çok 4000 klasör: yanlışlıkla C:\ seçilse de kısa sürede biter.
fn ara(kok: &Path, derinlik: usize, uyar: impl Fn(&Path) -> bool) -> Option<PathBuf> {
    ara_sinirli(kok, derinlik, 4000, uyar)
}

/// Uyan bütün klasörler (uyanın içine inilmez). Sınırlar `ara_sinirli` gibi.
pub fn ara_hepsi(kok: &Path, derinlik: usize, sinir: usize, uyar: impl Fn(&Path) -> bool) -> Vec<PathBuf> {
    let mut bulunan = Vec::new();
    let mut katman = vec![kok.to_path_buf()];
    let mut sayac = 0usize;
    for _ in 0..=derinlik {
        let mut sonraki = Vec::new();
        for d in &katman {
            if uyar(d) {
                bulunan.push(d.clone());
                continue;
            }
            sayac += 1;
            if sayac > sinir {
                return bulunan;
            }
            let Ok(rd) = fs::read_dir(d) else { continue };
            for e in rd.flatten() {
                if e.file_type().map(|t| t.is_dir()).unwrap_or(false) && !atla(&e.file_name().to_string_lossy()) {
                    sonraki.push(e.path());
                }
            }
        }
        katman = sonraki;
    }
    bulunan
}

/// `ara`, klasör sınırı verilerek (kendiliğinden kurulumda disk kökleri için).
pub fn ara_sinirli(kok: &Path, derinlik: usize, sinir: usize, uyar: impl Fn(&Path) -> bool) -> Option<PathBuf> {
    let mut katman = vec![kok.to_path_buf()];
    let mut sayac = 0usize;
    for _ in 0..=derinlik {
        let mut sonraki = Vec::new();
        for d in &katman {
            if uyar(d) {
                return Some(d.clone());
            }
            sayac += 1;
            if sayac > sinir {
                return None;
            }
            let Ok(rd) = fs::read_dir(d) else { continue };
            for e in rd.flatten() {
                if e.file_type().map(|t| t.is_dir()).unwrap_or(false) && !atla(&e.file_name().to_string_lossy()) {
                    sonraki.push(e.path());
                }
            }
        }
        katman = sonraki;
    }
    None
}

/// Seçilen klasörde ya da altında larp paketi (bin\larp.exe + paket işareti; bkz. `larp_klasoru_mu`).
pub fn larp_ara(kok: &Path) -> Option<PathBuf> {
    ara(kok, 3, |d| Paket::ac(d).is_some())
}

/// Seçilen klasörde ya da altında oyun (game_scarlett_master.exe).
pub fn oyun_ara(kok: &Path) -> Option<PathBuf> {
    ara(kok, 4, oyun_klasoru_mu)
}

/// Gerçek oyun klasörü: exe'nin yanında oyunun paket dosyaları da var (tek başına indirilmiş bir exe sayılmaz).
pub fn oyun_klasoru_mu(d: &Path) -> bool {
    d.join("game_scarlett_master.exe").is_file() && (d.join("common.rpf").is_file() || d.join("MicrosoftGame.Config").is_file())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn build_surumu_eski_ve_yeni_bicim() {
        assert_eq!(build_surumu("larp v1.1.6 [Windows NVIDIA / Stable] - main c048b3a - x").as_deref(), Some("v1.1.6"));
        assert_eq!(build_surumu("Larp Community Enhanced Fork v1.1.12 (Windows NVIDIA)").as_deref(), Some("v1.1.12"));
        assert_eq!(build_surumu("larp v1.1.11-amd [Windows AMD]").as_deref(), Some("v1.1.11-amd"));
        assert_eq!(build_surumu("Larp vendor build"), None);
        assert!(crate::indir::yeni_mi("v1.1.12", "v1.1.11") && !crate::indir::yeni_mi("v1.1.12", "v1.1.12"));
    }

    #[test]
    fn port_oneki_atilip_etiketle_karsilastirilir() {
        use crate::indir::yeni_mi;
        // en son sürümdeyken "güncelleme var" görünmez (09.12: SAS-CNF önekiyle sürüm 0 sayılıyordu)
        assert!(!yeni_mi("v1.6", surum_etiketi("SAS-CNF v1.6")));
        assert!(yeni_mi("v1.6", surum_etiketi("SAS-CNF v1.4.2")));
        assert!(!yeni_mi("v0.4.13", surum_etiketi("VODKA v0.4.13")));
        assert!(!yeni_mi("v1.2.4.3", surum_etiketi("larp-dilih v1.2.4.3")));
        assert!(yeni_mi("v1.2.4.4", surum_etiketi("larp-dilih v1.2.4.3")));
        assert_eq!(surum_etiketi("v1.3.1-rc.2"), "v1.3.1-rc.2");
        assert_eq!(surum_etiketi("Gimzzy 3.0.0"), "3.0.0");
    }

    #[test]
    fn test_derlemesi_surumu_test_build_txt_den_okunur() {
        let k = gecici("larp-test-build");
        fs::create_dir_all(k.join("bin")).unwrap();
        fs::write(k.join("bin").join("larp.exe"), b"MZ").unwrap();
        fs::write(k.join("bin").join("launch.ps1"), b"").unwrap();
        fs::write(k.join("BUILD.txt"), "LarpCity v1.3.1-rc.2 (Windows NVIDIA)\r\n").unwrap();
        let p = Paket::ac(&k).unwrap();
        assert_eq!(p.surum(), "v1.3.1-rc.2");
        fs::write(k.join("TEST-BUILD.txt"), "LarpCity v1.3.1-rc.3-test1 (Windows NVIDIA) - TEST BUILD, not a release.\r\n").unwrap();
        assert_eq!(p.surum(), "v1.3.1-rc.3-test1");
        // sonra kararlı sürüm kurulursa BUILD.txt yenidir, kalan TEST-BUILD.txt geçmez
        fs::write(k.join("BUILD.txt"), "LarpCity v1.3.1 (Windows NVIDIA)\r\n").unwrap();
        assert_eq!(p.surum(), "v1.3.1");
        let _ = fs::remove_dir_all(&k);
    }

    #[test]
    fn launch_ps1_olmadan_resmi_ve_dilih_paketi_taninir() {
        // 1.2.6-rc: bin\launch.ps1 var; ama yeni paketlerde kalkarsa da BUILD.txt ile tanınmalı
        let k = gecici("larp-buildsiz");
        fs::create_dir_all(k.join("bin")).unwrap();
        fs::write(k.join("bin").join("larp.exe"), b"MZ").unwrap();
        fs::write(k.join("bin").join("BUILD.txt"), "LarpCity v1.2.6-rc.1 - Windows NVIDIA (FULL)\r\n").unwrap();
        fs::write(k.join("BUILD.txt"), "LarpCity v1.2.6-rc.1 - Windows NVIDIA (FULL)\r\n").unwrap();
        let p = Paket::ac(&k).expect("bin/BUILD.txt olan larp paketi tanınmalı");
        assert!(!p.dilih());
        assert_eq!(p.surum(), "v1.2.6-rc.1");
        let _ = fs::remove_dir_all(&k);

        // dilih 1.4: dilih-stable.exe + bin\larp.exe + bin\BUILD.txt, launch.ps1 yok
        let k = gecici("dilih-14");
        fs::create_dir_all(k.join("bin")).unwrap();
        fs::write(k.join("bin").join("larp.exe"), b"MZ").unwrap();
        fs::write(k.join("dilih-stable.exe"), b"MZ").unwrap();
        fs::write(k.join("bin").join("BUILD.txt"), "dilih-stable 1.4, package dilih-stable-1.4-203502f7f\r\n").unwrap();
        fs::write(k.join("CHANGELOG.md"), "# larp-dilih changelog\r\n\r\n## 1.4 (unreleased)\r\n").unwrap();
        let p = Paket::ac(&k).expect("dilih 1.4 tanınmalı");
        assert!(p.dilih());
        assert_eq!(p.surum(), "larp-dilih v1.4");
        if let Some(d) = dilih_kullanici_dir() {
            assert_eq!(p.data_dir_varsayilan(), d.join("data"));
        }
        let _ = fs::remove_dir_all(&k);
    }

    #[test]
    fn gimzzy_v4_surum_ve_algilama() {
        let k = gecici("gimzzy-v4");
        fs::create_dir_all(k.join("bin")).unwrap();
        fs::write(k.join("bin").join("larp.exe"), b"MZ").unwrap();
        fs::write(k.join("bin").join("launch.ps1"), b"").unwrap();
        fs::write(k.join("COPYRIGHT-GIMZZY.txt"), "GIMZZY").unwrap();
        fs::write(k.join("CHANGES.txt"), "GIMZZY larp 3.0.0 - CHANGES (2026-12-06)\r\n").unwrap();
        let p = Paket::ac(&k).unwrap();
        assert_eq!(p.surum(), "Gimzzy 3.0.0");
        assert!(p.gimzzy() && !p.gimzzy_v4());
        fs::write(k.join("CHANGES.txt"), "GIMZZY larp V4 - CHANGES (2026-12-07)\r\n").unwrap();
        assert_eq!(p.surum(), "Gimzzy V4");
        assert!(p.gimzzy() && p.gimzzy_v4());
        let _ = fs::remove_dir_all(&k);
    }

    fn gecici(ad: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rampa-test-{ad}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn dilih_xemfg_ve_mfg_unlocker_yeni_klasore_tasinir() {
        let kok = std::env::temp_dir().join(format!("rampa-dilih-mod-tasi-{}", std::process::id()));
        let _ = fs::remove_dir_all(&kok);
        let (e, y) = (Paket { dir: kok.join("larp-dilih-v1.2.4.2") }, Paket { dir: kok.join("larp-dilih-v1.2.4.3") });
        for d in [&e, &y] {
            fs::create_dir_all(d.bin()).unwrap();
            fs::write(d.dir.join("larp-launcher.exe"), b"MZ").unwrap();
        }
        let eb = e.bin();
        fs::write(eb.join(".rampa-mod-eziogg_xemfg.json"), r#"{"surum":"XeMFG","dosyalar":["OptiScaler.ini","dxgi.dll"],"pasif":false}"#).unwrap();
        fs::write(eb.join("OptiScaler.ini"), b"[Menu]").unwrap();
        fs::write(eb.join("dxgi.dll"), b"MZ_OPTI").unwrap();
        fs::create_dir_all(eb.join("mfg")).unwrap();
        fs::write(eb.join("mfg").join("winmm.dll"), b"MZ_MFG").unwrap();
        fs::write(eb.join("mfg").join("MFGUnlocker-version.txt"), b"v1.7.3").unwrap();
        let tasinan = eklenti_tasi(&e, &y, true);
        let yb = y.bin();
        assert_eq!(fs::read(yb.join("dxgi.dll")).unwrap(), b"MZ_OPTI", "{tasinan:?}");
        assert!(yb.join("OptiScaler.ini").is_file() && yb.join(".rampa-mod-eziogg_xemfg.json").is_file());
        assert_eq!(fs::read(yb.join("mfg").join("winmm.dll")).unwrap(), b"MZ_MFG");
        assert!(tasinan.iter().any(|t| t == "MFG Unlocker"), "{tasinan:?}");
        let _ = fs::remove_dir_all(&kok);
    }

    #[test]
    fn dilih_onbellegi_yeni_klasore_tasinir() {
        let kok = std::env::temp_dir().join(format!("rampa-dilih-onbellek-{}", std::process::id()));
        let _ = fs::remove_dir_all(&kok);
        let (e, y) = (Paket { dir: kok.join("larp-dilih-v1.2.4.2") }, Paket { dir: kok.join("larp-dilih-v1.2.4.3") });
        for d in [&e, &y] {
            fs::create_dir_all(d.bin()).unwrap();
            fs::write(d.dir.join("larp-launcher.exe"), b"MZ").unwrap();
        }
        fs::create_dir_all(e.dir.join("cache").join("pipelines")).unwrap();
        fs::write(e.dir.join("cache").join("pipelines").join("created-pipelines.bin"), b"liste").unwrap();
        fs::create_dir_all(e.dir.join("cache").join("shaders")).unwrap();
        fs::write(e.dir.join("cache").join("shaders").join("eski"), b"e").unwrap();
        // yeni klasörün ön derlemesi shaders'ı başlatmış: ona dokunulmaz, yalnız eksik pipelines gelir
        fs::create_dir_all(y.dir.join("cache").join("shaders")).unwrap();
        fs::write(y.dir.join("cache").join("shaders").join("yeni"), b"y").unwrap();
        assert_eq!(dilih_onbellek_devral(&e, &y), 1);
        assert_eq!(fs::read(y.dir.join("cache").join("pipelines").join("created-pipelines.bin")).unwrap(), b"liste");
        assert!(y.dir.join("cache").join("shaders").join("yeni").is_file() && !y.dir.join("cache").join("shaders").join("eski").exists());
        // aynı klasör ve ikinci çağrı: bir şey yapmaz
        assert_eq!(dilih_onbellek_devral(&y, &y), 0);
        assert_eq!(dilih_onbellek_devral(&e, &y), 0);
        let _ = fs::remove_dir_all(&kok);
    }

    #[test]
    fn yeni_pakete_ayar_ve_kayit_tasinir() {
        let kok = std::env::temp_dir().join(format!("rampa-tasi-{}", std::process::id()));
        let _ = fs::remove_dir_all(&kok);
        let (e, y) = (Paket { dir: kok.join("eski") }, Paket { dir: kok.join("yeni") });
        let ea = e.ayar_dosyasi();
        fs::create_dir_all(ea.parent().unwrap().join("saves")).unwrap();
        fs::write(&ea, "[picture]
frame_generation = 2x
").unwrap();
        fs::write(ea.with_file_name("saves").join("slot0"), "x").unwrap();
        fs::write(e.dir.join("controls.ini"), "keyboard_driving = 1
").unwrap();
        assert_eq!(ayar_tasi(&e, &y), vec!["ayarlar", "kayıtlar", "tuşlar"]);
        assert!(fs::read_to_string(y.dir.join("controls.ini")).unwrap().contains("keyboard_driving = 1"));
        assert!(fs::read_to_string(y.ayar_dosyasi()).unwrap().contains("2x"));
        assert!(y.ayar_dosyasi().with_file_name("saves").join("slot0").is_file());
        assert!(ea.is_file(), "eskisi yerinde");
        // ikinci kez: yenisinde var, üstüne yazılmaz
        fs::write(y.ayar_dosyasi(), "yeni").unwrap();
        assert!(ayar_tasi(&e, &y).is_empty());
        assert_eq!(fs::read_to_string(y.ayar_dosyasi()).unwrap(), "yeni");
        let _ = fs::remove_dir_all(&kok);
    }

    #[test]
    fn yeni_pakete_modlar_ve_turkce_yama_tasinir() {
        let kok = std::env::temp_dir().join(format!("rampa-eklenti-{}", std::process::id()));
        let _ = fs::remove_dir_all(&kok);
        let yaz = |p: PathBuf, v: &str| {
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, v).unwrap();
        };
        let e = Paket { dir: kok.join("eski") };
        // Rampa'nın kurduğu: Protagonist Swap (mods), VISE (bin), Türkçe yama (bin); kullanıcının elle koyduğu: worldsmith
        yaz(e.dir.join("mods").join("protagonist-swap.dll"), "ps");
        yaz(e.dir.join("mods").join(".rampa-mod-protagonist_swap.json"), r#"{"surum":"v1","dosyalar":["protagonist-swap.dll"],"pasif":false}"#);
        yaz(e.dir.join("mods").join("worldsmith.dll"), "ws");
        yaz(e.bin().join("vise_core.dll.kapali"), "vise");
        yaz(e.bin().join(".rampa-mod-vise.json"), r#"{"surum":"v2","dosyalar":["vise_core.dll"],"pasif":true}"#);
        yaz(e.bin().join("winmm.dll"), "tr");
        yaz(e.bin().join("tr_yama").join(".rampa-kurulum"), "v3
abc
");
        yaz(e.bin().join("tr_yama").join("tr_yama.ini"), "enabled=0");
        yaz(e.bin().join("tr_yama").join("tr_yama.log"), "eski log");
        let ps = crate::modlar::bul("protagonist_swap").unwrap().ad.to_string();
        let vise = crate::modlar::bul("vise").unwrap().ad.to_string();

        // kullanıcının kendi eski paketi: her şey gelir
        let y = Paket { dir: kok.join("yeni") };
        fs::create_dir_all(y.bin()).unwrap();
        let t = eklenti_tasi(&e, &y, true);
        assert!(t.iter().any(|x| x == "Türkçe yama" || x == "Turkish patch"), "{t:?}");
        assert!(t.contains(&ps) && t.contains(&vise), "{t:?}");
        assert!(y.dir.join("mods").join("worldsmith.dll").is_file());
        assert!(y.dir.join("mods").join("protagonist-swap.dll").is_file());
        assert!(y.bin().join("vise_core.dll.kapali").is_file(), "kapalı mod kapalı gelir");
        assert_eq!(fs::read_to_string(y.bin().join("tr_yama").join("tr_yama.ini")).unwrap(), "enabled=0");
        assert!(!y.bin().join("tr_yama").join("tr_yama.log").exists(), "eski log taşınmaz");
        assert!(crate::yama::durum(&y.bin()).kurulu);
        assert!(e.bin().join("winmm.dll").is_file(), "eskisi yerinde");
        // ikinci kez: hepsi zaten var, hiçbir şey değişmez
        assert!(eklenti_tasi(&e, &y, true).is_empty());

        // açılıştaki kurtarma: yalnız Rampa'nın kurdukları; başka winmm.dll'in üstüne yazılmaz
        let k = Paket { dir: kok.join("kurtar") };
        yaz(k.bin().join("winmm.dll"), "baskasi");
        let t = eklenti_tasi(&e, &k, false);
        assert!(t.contains(&ps) && t.contains(&vise), "{t:?}");
        assert!(!t.iter().any(|x| x == "Türkçe yama" || x == "Turkish patch"));
        assert_eq!(fs::read_to_string(k.bin().join("winmm.dll")).unwrap(), "baskasi");
        assert!(!k.dir.join("mods").join("worldsmith.dll").exists(), "elle konan DLL kurtarmada taşınmaz");
        let _ = fs::remove_dir_all(&kok);
    }

    #[test]
    fn larp_ust_klasorden_bulunur() {
        let k = gecici("larp");
        let paket = k.join("indirilen").join("Larp");
        fs::create_dir_all(paket.join("bin")).unwrap();
        fs::write(paket.join("bin").join("larp.exe"), b"MZ").unwrap();
        fs::write(paket.join("bin").join("launch.ps1"), b"").unwrap();
        assert_eq!(larp_ara(&k), Some(paket.clone()));
        assert_eq!(larp_ara(&paket), Some(paket.clone()));
        assert_eq!(larp_ara(&paket.join("bin")), None);
        let _ = fs::remove_dir_all(&k);
    }

    #[test]
    fn oyun_bulunur_ve_bomlu_dosya_okunur() {
        let k = gecici("oyun");
        let oyun = k.join("a").join("b").join("oyun");
        fs::create_dir_all(&oyun).unwrap();
        fs::write(oyun.join("game_scarlett_master.exe"), b"").unwrap();
        // tek başına indirilmiş exe oyun sayılmaz
        fs::write(k.join("game_scarlett_master.exe"), b"").unwrap();
        assert_eq!(oyun_ara(&k), None);
        fs::write(oyun.join("common.rpf"), b"").unwrap();
        assert_eq!(oyun_ara(&k), Some(oyun.clone()));
        // configure.ps1'in yazdığı gibi BOM'lu game-dir.txt
        let p = Paket { dir: k.clone() };
        fs::write(k.join("game-dir.txt"), format!("\u{feff}{}\r\n", oyun.display())).unwrap();
        assert_eq!(p.oyun_dir(), Some(oyun.clone()));
        assert!(p.oyun_var());
        // bizim yazdığımız da okunur
        p.oyun_yaz(&oyun).unwrap();
        assert_eq!(p.oyun_dir(), Some(oyun));
        let _ = fs::remove_dir_all(&k);
    }
}

/// Paket klasörü larp-dilih mi (Rampa'nın sürüm izi, dilih başlatıcısı ya da BUILD.txt'in ilk satırı).
/// dilih 1.4'ün kullanıcı klasörü (`%LOCALAPPDATA%\dilih-stable`, `DILIH_STABLE_HOME` ile değişir):
/// data\ ve cache\ burada; launcher\ ayrı.
pub fn dilih_kullanici_dir() -> Option<PathBuf> {
    std::env::var_os("DILIH_STABLE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("LOCALAPPDATA").map(|a| PathBuf::from(a).join("dilih-stable")))
}

pub fn dilih_klasoru(dir: &Path) -> bool {
    let build = |p: &Path| {
        fs::read_to_string(p)
            .ok()
            .and_then(|b| b.trim_start_matches('\u{feff}').lines().next().map(|l| l.to_ascii_lowercase()))
            .is_some_and(|l| l.contains("larp-dilih") || l.starts_with("dilih-stable"))
    };
    dir.join(".rampa-dilih-surum").is_file()
        // 1.4: launcher'ın adı dilih-stable.exe, BUILD.txt bin\ altında
        || dir.join("dilih-stable.exe").is_file()
        || dir.join("larp-launcher.exe").is_file()
        || build(&dir.join("BUILD.txt"))
        || build(&dir.join("bin").join("BUILD.txt"))
}
