//! Takılma teşhisi: "Oyun neden takıldı, bilgisayarımda ne yetmiyor?" sorusunun sade cevabı.
//!
//! Kaynaklar (hepsi ölçüm): larp'ın logs\play.log'u (5 sn'lik pencerelerde fps, en uzun kare arası, kare başına
//! çizim, hazırlanan shader sayısı, "no frame begun" takılmaları), oyun açıkken Rampa'nın aldığı örnekler
//! (boş RAM, ekran kartı belleği, o an en çok RAM yiyen programlar) ve donanım (toplam RAM, VRAM, shader
//! belleği ayarı). Her nedenin yanında tek tuşluk çözüm varsa o da verilir.

use crate::rapor::Oturum;
use std::collections::HashMap;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, RefreshKind, System};

/// Oyun sırasında toplanan örnekler.
#[derive(Clone, Debug, Default)]
pub struct Ornekler {
    pub min_bos_ram: Option<u64>,
    pub max_vram_oran: Option<f32>,
    /// boş RAM en düşükken en çok RAM yiyen programlar (görünen ad, bayt)
    pub agir: Vec<(String, u64)>,
}

impl Ornekler {
    pub fn ram(&mut self, bos: u64) -> bool {
        let yeni_dip = self.min_bos_ram.map_or(true, |m| bos < m);
        if yeni_dip {
            self.min_bos_ram = Some(bos);
        }
        yeni_dip
    }
    pub fn vram(&mut self, oran: f32) {
        if self.max_vram_oran.map_or(true, |m| oran > m) {
            self.max_vram_oran = Some(oran);
        }
    }
}

/// Oyunla aynı anda çalışan, RAM'i çok yiyebilen bilinen programlar: (exe, görünen ad). Bunları Rampa
/// "normal kapat" isteğiyle (taskkill /IM, /F yok) kapatabilir: Chrome sekmeleri geri yükler, Discord
/// tepsiye iner. Listede olmayan programlar yalnız gösterilir, Rampa kapatmaz.
pub const KAPATILABILIR: &[(&str, &str)] = &[
    ("chrome.exe", "Chrome"), ("msedge.exe", "Edge"), ("firefox.exe", "Firefox"), ("opera.exe", "Opera"),
    ("opera_gx.exe", "Opera GX"), ("brave.exe", "Brave"), ("discord.exe", "Discord"), ("spotify.exe", "Spotify"),
    ("steamwebhelper.exe", "Steam (tarayıcı)"), ("epicgameslauncher.exe", "Epic Games"), ("ms-teams.exe", "Teams"),
    ("teams.exe", "Teams"), ("slack.exe", "Slack"), ("whatsapp.exe", "WhatsApp"), ("telegram.exe", "Telegram"),
    ("code.exe", "VS Code"), ("claude.exe", "Claude"), ("chatgpt.exe", "ChatGPT"), ("obs64.exe", "OBS"),
    ("battle.net.exe", "Battle.net"), ("eadesktop.exe", "EA app"), ("ubisoftconnect.exe", "Ubisoft Connect"),
    ("riotclientux.exe", "Riot Client"), ("cursor.exe", "Cursor"), ("notion.exe", "Notion"), ("figma.exe", "Figma"),
];

/// Asla listelenmeyen sistem ve oyun süreçleri.
const SISTEM: &[&str] = &[
    "system", "registry", "memory compression", "svchost.exe", "dwm.exe", "csrss.exe", "lsass.exe", "smss.exe",
    "wininit.exe", "services.exe", "winlogon.exe", "explorer.exe", "msmpeng.exe", "audiodg.exe", "fontdrvhost.exe",
    "sihost.exe", "ctfmon.exe", "searchhost.exe", "startmenuexperiencehost.exe", "runtimebroker.exe",
    "shellexperiencehost.exe", "textinputhost.exe", "rampa.exe", "larp.exe", "vodka.exe", "game_scarlett_master.exe",
    "nvcontainer.exe", "nvdisplay.container.exe", "system idle process", "secure system", "vmmem", "vmmemwsl",
];

#[derive(Clone, Debug)]
pub struct RamYiyen {
    pub exe: String,
    pub ad: String,
    pub bayt: u64,
    pub kapatilabilir: bool,
}

/// En çok RAM yiyen kullanıcı programları (ada göre toplanmış), büyükten küçüğe, en çok `n` tane.
pub fn ram_yiyenler(n: usize) -> (Vec<RamYiyen>, u64, u64) {
    let mut s = System::new_with_specifics(RefreshKind::nothing().with_memory(sysinfo::MemoryRefreshKind::nothing().with_ram()));
    s.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing().with_memory());
    let mut top: HashMap<String, u64> = HashMap::new();
    for p in s.processes().values() {
        let ad = p.name().to_string_lossy().to_lowercase();
        if SISTEM.contains(&ad.as_str()) {
            continue;
        }
        *top.entry(ad).or_default() += p.memory();
    }
    let mut v: Vec<RamYiyen> = top
        .into_iter()
        .filter(|(_, b)| *b > 200 * 1024 * 1024)
        .map(|(exe, bayt)| {
            let bilinen = KAPATILABILIR.iter().find(|(e, _)| *e == exe);
            let ad = bilinen.map(|b| b.1.to_string()).unwrap_or_else(|| exe.trim_end_matches(".exe").to_string());
            RamYiyen { exe, ad, bayt, kapatilabilir: bilinen.is_some() }
        })
        .collect();
    v.sort_by(|a, b| b.bayt.cmp(&a.bayt));
    v.truncate(n);
    (v, s.available_memory(), s.total_memory())
}

/// Programı normal kapanmaya çağırır (zorlamaz). Yalnız KAPATILABILIR listesindekiler.
pub fn kapat(exe: &str) -> bool {
    let araclar = crate::sistem::ESLEYICILER.iter().chain(crate::sistem::KATMANLAR);
    if !KAPATILABILIR.iter().chain(araclar).any(|(e, _)| *e == exe) {
        return false;
    }
    let mut c = std::process::Command::new("taskkill");
    c.args(["/IM", exe]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(crate::larp::CREATE_NO_WINDOW);
    }
    c.status().map(|s| s.success()).unwrap_or(false)
}

/// Boş RAM (ucuz: tek Windows çağrısı). Oyun açıkken her 3 sn'de bir.
#[cfg(windows)]
pub fn bos_ram() -> Option<u64> {
    #[repr(C)]
    struct Mse { len: u32, yuk: u32, top: u64, bos: u64, sayfa_top: u64, sayfa_bos: u64, sanal_top: u64, sanal_bos: u64, ek: u64 }
    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalMemoryStatusEx(m: *mut Mse) -> i32;
    }
    let mut m = Mse { len: std::mem::size_of::<Mse>() as u32, yuk: 0, top: 0, bos: 0, sayfa_top: 0, sayfa_bos: 0, sanal_top: 0, sanal_bos: 0, ek: 0 };
    // SAFETY: MEMORYSTATUSEX, dwLength doldurulmuş
    (unsafe { GlobalMemoryStatusEx(&mut m) } != 0).then_some(m.bos)
}

/// Toplam fiziksel RAM (bayt).
#[cfg(windows)]
pub fn toplam_ram() -> Option<u64> {
    #[repr(C)]
    struct Mse { len: u32, yuk: u32, top: u64, bos: u64, sayfa_top: u64, sayfa_bos: u64, sanal_top: u64, sanal_bos: u64, ek: u64 }
    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalMemoryStatusEx(m: *mut Mse) -> i32;
    }
    let mut m = Mse { len: std::mem::size_of::<Mse>() as u32, yuk: 0, top: 0, bos: 0, sayfa_top: 0, sayfa_bos: 0, sanal_top: 0, sanal_bos: 0, ek: 0 };
    // SAFETY: MEMORYSTATUSEX, dwLength doldurulmuş
    (unsafe { GlobalMemoryStatusEx(&mut m) } != 0).then_some(m.top)
}
#[cfg(not(windows))]
pub fn toplam_ram() -> Option<u64> {
    None
}
#[cfg(not(windows))]
pub fn bos_ram() -> Option<u64> {
    None
}

/// NVIDIA ekran kartı belleği doluluk oranı (nvidia-smi; yoksa None).
pub fn vram_oran() -> Option<f32> {
    let mut c = std::process::Command::new("nvidia-smi");
    c.args(["--query-gpu=memory.used,memory.total", "--format=csv,noheader,nounits"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(crate::larp::CREATE_NO_WINDOW);
    }
    let o = c.output().ok()?;
    let s = String::from_utf8_lossy(&o.stdout);
    let p: Vec<f32> = s.lines().next()?.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    (p.len() == 2 && p[1] > 0.0).then(|| p[0] / p[1])
}

pub struct Bilgisayar {
    pub ram_toplam: u64,
    pub nvidia: bool,
    /// None: bilinmiyor
    pub heap_ayarli: Option<bool>,
    pub onbellek: String,
    /// seçili ayar önerilenden ağır mı
    pub agir_ayar: bool,
    /// oyunun diski SSD mi (None: bilinmiyor)
    pub ssd: Option<bool>,
}

/// Bir neden: önem 2 büyük etken, 1 olası etken, 0 bilgi.
#[derive(Clone, Debug)]
pub struct Neden {
    pub onem: u8,
    pub baslik: String,
    pub aciklama: String,
    pub eylem: Option<(String, String)>,
}

fn gb(b: u64) -> String {
    crate::sistem::gb(b)
}

pub fn teshis(o: &Oturum, orn: &Ornekler, b: &Bilgisayar) -> Vec<Neden> {
    let mut v = Vec::new();
    let ram_gb = b.ram_toplam as f64 / 1_073_741_824.0;
    if b.nvidia && b.heap_ayarli == Some(false) {
        v.push(Neden {
            onem: 2,
            baslik: t!("NVIDIA shader belleği ayarlı değil", "NVIDIA shader memory isn't set"),
            aciklama: t!("Bu ayar yoksa oyun shader hazırlarken takılır ve bir süre sonra çökebilir. Topluluğun NVIDIA Profile Inspector ile yaptığı düzeltmenin aynısını larp kendisi yapar; Windows bir kez izin sorar.",
                         "Without it the game stutters while preparing shaders and may crash after a while. larp applies the same fix the community does with NVIDIA Profile Inspector; Windows asks once for permission."),
            eylem: Some((t!("Ayarla", "Set it"), "heap".into())),
        });
    }
    if o.var && o.derleme_donma > 0 {
        v.push(Neden {
            onem: if o.derleme_donma * 2 >= o.donma.max(1) { 2 } else { 1 },
            baslik: t!("Shader hazırlanıyor: {} donma", "Shaders being prepared: {} freezes", o.derleme_donma),
            aciklama: t!("Oyun yeni bir yeri ilk kez çizerken larp onun shader'ını hazırlar; bu sırada 1-2 sn donma olur. Hazırlanan her shader saklanır (önbellek: {}), aynı yerde bir daha donmaz. İlk birkaç saat normal. Önbellek klasörünü silme.",
                         "When the game draws a place for the first time, larp prepares its shaders and it freezes for 1-2 s. Each prepared shader is kept (cache: {}), so the same place won't freeze again. Normal for the first few hours. Don't delete the cache folder.",
                         b.onbellek),
            eylem: None,
        });
    }
    if let Some(m) = orn.min_bos_ram.filter(|m| *m < 2 * 1024 * 1024 * 1024) {
        let kim = orn.agir.iter().take(3).map(|(a, b)| format!("{a} {}", gb(*b))).collect::<Vec<_>>().join(", ");
        v.push(Neden {
            onem: 2,
            baslik: t!("Oyun sırasında RAM bitti ({} boş kaldı)", "RAM ran out while playing ({} left)", gb(m)),
            aciklama: if kim.is_empty() {
                t!("RAM dolunca Windows oyunu diske taşır, bu da saniyelerce donma demek. Oyundan önce arka plandaki programları kapat.",
                   "When RAM fills up Windows moves the game to disk, which means freezes of several seconds. Close background apps before playing.")
            } else {
                t!("RAM dolunca Windows oyunu diske taşır, bu da saniyelerce donma demek. O sırada en çok yiyenler: {}.",
                   "When RAM fills up Windows moves the game to disk, which means freezes of several seconds. The biggest users then: {}.", kim)
            },
            eylem: Some((t!("RAM yiyenleri kapat", "Close RAM hogs"), "ramkapat".into())),
        });
    } else if ram_gb < 30.0 && o.var && o.donma > o.derleme_donma {
        v.push(Neden {
            onem: if ram_gb < 15.0 { 2 } else { 1 },
            baslik: t!("RAM bu oyun için az ({:.0} GB)", "Not much RAM for this game ({:.0} GB)", ram_gb.round()),
            aciklama: t!("Bu port 32 GB RAM'de rahat çalışıyor; 16 GB'ta ara ara 1-2 sn donma olur. Oyundan önce tarayıcı ve Discord gibi programları kapat, Patates ya da Performans ayarını kullan.",
                         "This port runs comfortably with 32 GB; with 16 GB expect occasional 1-2 s freezes. Close browsers and Discord before playing and use the Potato or Performance preset."),
            eylem: Some((t!("RAM yiyenleri kapat", "Close RAM hogs"), "ramkapat".into())),
        });
    }
    if let Some(r) = orn.max_vram_oran.filter(|r| *r > 0.95) {
        v.push(Neden {
            onem: 2,
            baslik: t!("Ekran kartı belleği doldu (%{:.0})", "Graphics memory filled up ({:.0}%)", r * 100.0),
            aciklama: t!("Kartın belleği dolunca dokular yeniden yüklenir ve oyun takılır. Doku ayrıntısını bir seviye düşürmek en çok işe yarar.",
                         "When the card's memory is full, textures reload and the game stutters. Lowering texture detail one level helps most."),
            eylem: Some((t!("Doku ayrıntısını düşür", "Lower texture detail"), "doku".into())),
        });
    }
    if o.var && o.cizim > 6000 && o.ort_fps < 30.0 {
        v.push(Neden {
            onem: 1,
            baslik: t!("İşlemci sınırda", "The CPU is at its limit"),
            aciklama: t!("Kare başına {} çizim: oyunu işlemci yetiştiremiyor. Grafik ayarını düşürmek işlemciye az yardım eder; asıl fark arka plandaki programları kapatmak ve dizüstündeysen şarja takıp güç modunu yükseltmek.",
                         "{} draws per frame: the CPU can't keep up. Lowering graphics helps the CPU only a little; what really helps is closing background apps and, on a laptop, plugging in and raising the power mode.", o.cizim),
            eylem: Some((t!("Tek tıkla optimize et", "One-click optimize"), "optimize".into())),
        });
    }
    if o.takilma > 0 {
        v.push(Neden {
            onem: 1,
            baslik: t!("Oyun {} kez uzun süre takıldı", "The game hung {} times", o.takilma),
            aciklama: t!("Oyun saniyelerce yeni kare başlatmadı. Genelde bir şeyi beklerken olur (diskten yükleme, shader). Sürekli oluyorsa Rapor'dan hata paketi hazırlayıp larp'ın sayfasına gönder.",
                         "The game didn't start a new frame for seconds. Usually it's waiting on something (disk loading, shaders). If it keeps happening, make a bug report on the Report page and send it to larp."),
            eylem: None,
        });
    }
    if b.agir_ayar && o.var && o.ort_fps < 28.0 {
        v.push(Neden {
            onem: 1,
            baslik: t!("Seçili ayar bilgisayarına ağır", "The chosen preset is heavy for your PC"),
            aciklama: t!("Ortalama {:.0} fps aldın. Önerilen ayar daha akıcı olur.", "You averaged {:.0} fps. The recommended preset will be smoother.", o.ort_fps),
            eylem: Some((t!("Önerilene geç", "Use the recommended"), "oneri".into())),
        });
    }
    if o.var && o.donma > 0 && v.iter().all(|n| n.onem < 2) && o.donma > o.derleme_donma + 1 {
        v.push(if b.ssd == Some(true) {
            // SSD'de disk şüphesi yersiz: kalan olağan sebepler akış (VRAM) ve arka plan
            Neden {
                onem: 1,
                baslik: t!("Akış takılması", "Streaming hitch"),
                aciklama: t!("Bazı donmalar ne shader ne RAM kaynaklı; oyun SSD'de. Genelde oyun dünyayı yüklerken ekran kartı belleği dolunca olur: Grafik'te \"Kart belleği sınırı\"nı kartının bir altına çek ya da doku ayrıntısını bir kademe düşür. Arka plandaki tarayıcı ve Discord da etkiler.",
                             "Some freezes are neither shaders nor RAM; the game is on an SSD. Usually the graphics card's memory fills while the world streams in: set \"Graphics memory limit\" one step below your card on the Graphics page, or lower texture detail a step. Browsers and Discord in the background matter too."),
                eylem: None,
            }
        } else {
            Neden {
                onem: 1,
                baslik: t!("Diskten yükleme", "Loading from disk"),
                aciklama: if b.ssd == Some(false) {
                    t!("Bazı donmalar ne shader ne RAM kaynaklı ve oyun HDD'de. Oyunu ve larp'ı SSD'ye taşımak bu yükleme takılmalarını keser.",
                       "Some freezes are neither shaders nor RAM, and the game is on a hard disk. Moving the game and larp to an SSD stops these loading stutters.")
                } else {
                    t!("Bazı donmalar ne shader ne RAM kaynaklı görünüyor. Oyun ve larp HDD'deyse SSD'ye taşımak yükleme takılmalarını keser.",
                       "Some freezes look like neither shaders nor RAM. If the game and larp are on a hard disk, moving them to an SSD stops loading stutters.")
                },
                eylem: None,
            }
        });
    }
    if v.is_empty() {
        v.push(Neden {
            onem: 0,
            baslik: if o.var { t!("Takılma görünmüyor", "No stutter found") } else { t!("Henüz ölçüm yok", "No measurement yet") },
            aciklama: if o.var {
                t!("Son oturumda 1 sn'yi geçen donma yok. Takılma hissediyorsan fps düşüktür: Grafik'ten daha hafif bir ayar seç.",
                   "No freezes over 1 s last session. If it still feels choppy, your fps is low: pick a lighter preset in Graphics.")
            } else {
                t!("Rampa'dan bir kez oyna; oyun kapanınca neyin takıldığını burada sade dille yazarım.",
                   "Play once from Rampa; when the game closes I'll explain here what stuttered and why.")
            },
            eylem: None,
        });
    }
    v.sort_by(|a, b| b.onem.cmp(&a.onem));
    v
}

#[cfg(test)]
mod test {
    use super::*;

    fn pc(ram_gb: u64, heap: Option<bool>) -> Bilgisayar {
        Bilgisayar { ram_toplam: ram_gb << 30, nvidia: true, heap_ayarli: heap, onbellek: "5,4 GB".into(), agir_ayar: false, ssd: None }
    }

    #[test]
    fn shader_donmasi_ve_heap() {
        let o = Oturum { var: true, donma: 6, derleme_donma: 5, ort_fps: 40.0, cizim: 3000, ..Default::default() };
        let n = teshis(&o, &Ornekler::default(), &pc(56, Some(false)));
        assert_eq!(n[0].eylem.as_ref().unwrap().1, "heap", "5080/56 GB tweeti: önce shader belleği");
        assert!(n.iter().any(|n| n.baslik.contains("Shader") || n.baslik.contains("shader")));
        assert!(n.iter().all(|n| !n.baslik.contains("RAM")), "56 GB'ta RAM suçlanmaz");
    }

    #[test]
    fn ram_bitti() {
        let o = Oturum { var: true, donma: 4, derleme_donma: 0, ort_fps: 24.0, cizim: 6800, ..Default::default() };
        let mut orn = Ornekler::default();
        orn.ram(5 << 30);
        assert!(orn.ram(1 << 30));
        assert!(!orn.ram(3 << 30));
        orn.agir = vec![("Chrome".into(), 3 << 30)];
        let n = teshis(&o, &orn, &pc(16, Some(true)));
        assert_eq!(n[0].onem, 2);
        assert!(n[0].aciklama.contains("Chrome"));
        assert_eq!(n[0].eylem.as_ref().unwrap().1, "ramkapat");
        assert!(n.iter().any(|n| n.eylem.as_ref().map_or(false, |e| e.1 == "optimize")), "işlemci sınırda");
    }

    #[test]
    fn temiz_oturum() {
        let o = Oturum { var: true, donma: 0, ort_fps: 50.0, cizim: 3000, ..Default::default() };
        let n = teshis(&o, &Ornekler::default(), &pc(32, Some(true)));
        assert_eq!(n.len(), 1);
        assert_eq!(n[0].onem, 0);
    }

    #[test]
    fn ram_yiyen_listesi_calisir() {
        let (v, bos, top) = ram_yiyenler(5);
        assert!(top > 0 && bos <= top && v.len() <= 5);
        assert!(v.iter().all(|r| !SISTEM.contains(&r.exe.as_str())));
        assert!(!kapat("svchost.exe"), "listede olmayan kapatılmaz");
    }
}
