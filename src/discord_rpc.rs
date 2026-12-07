//! Discord Rich Presence (yerel IPC borusu: `\\.\pipe\discord-ipc-0..9`).
//!
//! Harici crate gerektirmez: Windows adlandırılmış borusuna doğrudan bağlanır.
//! Resmi Discord `Grand Theft Auto VI` uygulama kimliğini (`1445160676522856458`) kullanır;
//! profilde tam olarak "Oynuyor · Grand Theft Auto VI · 🎮 SS:DD" ve resmi kapak görünür.
//! Oyun açılınca başlar, kapanınca ya da kullanıcı kapatınca durumu temizleyip boruyu kapatır.
//! Discord açık değilse sessizce 10 sn aralıkla yeniden dener; arayüz iş parçacığını asla bekletmez.

use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Discord'un resmi detectable uygulama veritabanındaki Grand Theft Auto VI kimliği.
pub const GTA6_APP_ID: &str = "1445160676522856458";
/// Discord'un kendi CDN'indeki resmi Grand Theft Auto VI kapak görseli (harici sunucu yok).
pub const GTA6_KAPAK_URL: &str =
    "https://cdn.discordapp.com/app-icons/1445160676522856458/0788ab1237f5801d9f72af6d34665327.png?size=512";

const OP_HANDSHAKE: u32 = 0;
const OP_FRAME: u32 = 1;
const OP_CLOSE: u32 = 2;
const OP_PING: u32 = 3;
const OP_PONG: u32 = 4;

/// Çerçeve boyutu üst sınırı (bozuk yanıtla bellek taşmasını önler).
const MAX_CERCEVE: usize = 1024 * 1024;

#[derive(Default)]
struct Durum {
    istenen: bool,
    baslangic: u64,
    kapan: bool,
}

struct Kontrol {
    durum: Mutex<Durum>,
    sinyal: Condvar,
}

static KONTROL: OnceLock<Arc<Kontrol>> = OnceLock::new();

fn simdi_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn kontrol() -> &'static Arc<Kontrol> {
    KONTROL.get_or_init(|| {
        let k = Arc::new(Kontrol {
            durum: Mutex::new(Durum::default()),
            sinyal: Condvar::new(),
        });
        let k_is = Arc::clone(&k);
        let _ = std::thread::Builder::new()
            .name("rampa-discord-rpc".into())
            .spawn(move || isci(k_is));
        k
    })
}

/// Oyun açık/kapalı ve ayar durumunu bildirir. Durum değiştiğinde anında arka plan işini uyandırır.
pub fn guncelle(oyun_acik: bool, etkin: bool) {
    let hedef = oyun_acik && etkin;
    let k = kontrol();
    let mut d = k.durum.lock().unwrap_or_else(|e| e.into_inner());
    let degisti = d.istenen != hedef;
    if hedef && !d.istenen {
        d.baslangic = simdi_unix();
    } else if !hedef {
        d.baslangic = 0;
    }
    d.istenen = hedef;
    if degisti {
        k.sinyal.notify_all();
    }
}

/// Rampa kapanırken Discord durumunu temizleyip boruyu kapatır (en fazla ~200 ms bekler).
pub fn kapat() {
    let Some(k) = KONTROL.get() else { return };
    {
        let mut d = k.durum.lock().unwrap_or_else(|e| e.into_inner());
        d.istenen = false;
        d.kapan = true;
    }
    k.sinyal.notify_all();
    // Kısa süre bekle ki CLEAR çerçevesi Discord'a ulaşsın
    std::thread::sleep(Duration::from_millis(80));
}

pub fn cerceve_kodla(op: u32, json: &str) -> Vec<u8> {
    let b = json.as_bytes();
    let mut out = Vec::with_capacity(8 + b.len());
    out.extend_from_slice(&op.to_le_bytes());
    out.extend_from_slice(&(b.len() as u32).to_le_bytes());
    out.extend_from_slice(b);
    out
}

#[cfg(test)]
pub fn cerceve_coz(veri: &[u8]) -> Option<(u32, String)> {
    if veri.len() < 8 {
        return None;
    }
    let op = u32::from_le_bytes(veri[0..4].try_into().ok()?);
    let len = u32::from_le_bytes(veri[4..8].try_into().ok()?) as usize;
    if len > MAX_CERCEVE || veri.len() < 8 + len {
        return None;
    }
    let metin = String::from_utf8(veri[8..8 + len].to_vec()).ok()?;
    Some((op, metin))
}

pub fn el_sikisma_json() -> String {
    serde_json::json!({
        "v": 1,
        "client_id": GTA6_APP_ID,
    })
    .to_string()
}

pub fn etkinlik_json(pid: u32, baslangic: u64, nonce: u64) -> String {
    serde_json::json!({
        "cmd": "SET_ACTIVITY",
        "args": {
            "pid": pid,
            "activity": {
                "timestamps": { "start": baslangic },
                "assets": {
                    "large_image": GTA6_KAPAK_URL,
                    "large_text": "Grand Theft Auto VI"
                }
            }
        },
        "nonce": format!("rampa-{nonce}")
    })
    .to_string()
}

pub fn temizle_json(pid: u32, nonce: u64) -> String {
    serde_json::json!({
        "cmd": "SET_ACTIVITY",
        "args": { "pid": pid },
        "nonce": format!("rampa-{nonce}")
    })
    .to_string()
}

#[cfg(windows)]
mod boru {
    use super::*;
    use std::fs::{File, OpenOptions};
    use std::io::{Read, Write};

    pub struct Baglanti {
        f: File,
        nonce: u64,
    }

    impl Baglanti {
        pub fn ac() -> Option<Self> {
            for i in 0..10 {
                let yol = format!(r"\\.\pipe\discord-ipc-{i}");
                let Ok(f) = OpenOptions::new().read(true).write(true).open(&yol) else {
                    continue;
                };
                let mut b = Self { f, nonce: 1 };
                if b.gonder(OP_HANDSHAKE, &el_sikisma_json()).is_err() {
                    continue;
                }
                match b.oku() {
                    Ok((OP_FRAME, _)) => return Some(b),
                    _ => continue,
                }
            }
            None
        }

        fn gonder(&mut self, op: u32, json: &str) -> std::io::Result<()> {
            let buf = cerceve_kodla(op, json);
            self.f.write_all(&buf)?;
            self.f.flush()
        }

        fn oku(&mut self) -> std::io::Result<(u32, String)> {
            let mut hdr = [0u8; 8];
            self.f.read_exact(&mut hdr)?;
            let op = u32::from_le_bytes(hdr[0..4].try_into().unwrap());
            let len = u32::from_le_bytes(hdr[4..8].try_into().unwrap()) as usize;
            if len > MAX_CERCEVE {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "discord ipc frame too large",
                ));
            }
            let mut body = vec![0u8; len];
            self.f.read_exact(&mut body)?;
            let metin = String::from_utf8(body).unwrap_or_default();
            Ok((op, metin))
        }

        pub fn etkinlik_ayarla(&mut self, baslangic: u64) -> bool {
            self.nonce += 1;
            let json = etkinlik_json(std::process::id(), baslangic, self.nonce);
            if self.gonder(OP_FRAME, &json).is_err() {
                return false;
            }
            match self.oku() {
                Ok((OP_PING, body)) => {
                    let _ = self.gonder(OP_PONG, &body);
                    true
                }
                Ok((OP_FRAME, _)) => true,
                _ => false,
            }
        }

        pub fn temizle_ve_kapat(mut self) {
            self.nonce += 1;
            let json = temizle_json(std::process::id(), self.nonce);
            if self.gonder(OP_FRAME, &json).is_ok() {
                let _ = self.oku();
            }
            let _ = self.gonder(OP_CLOSE, "{}");
        }
    }
}

#[cfg(not(windows))]
mod boru {
    pub struct Baglanti;
    impl Baglanti {
        pub fn ac() -> Option<Self> { None }
        pub fn etkinlik_ayarla(&mut self, _baslangic: u64) -> bool { false }
        pub fn temizle_ve_kapat(self) {}
    }
}

fn isci(k: Arc<Kontrol>) {
    let mut bag: Option<boru::Baglanti> = None;
    let mut gonderilen_baslangic: u64 = 0;

    loop {
        let (istenen, baslangic, kapan) = {
            let d = k.durum.lock().unwrap_or_else(|e| e.into_inner());
            (d.istenen, d.baslangic, d.kapan)
        };

        if kapan {
            if let Some(b) = bag.take() {
                b.temizle_ve_kapat();
            }
            return;
        }

        if istenen {
            if bag.is_none() {
                bag = boru::Baglanti::ac();
                gonderilen_baslangic = 0;
            }
            if let Some(b) = bag.as_mut() {
                if gonderilen_baslangic != baslangic {
                    if b.etkinlik_ayarla(baslangic) {
                        gonderilen_baslangic = baslangic;
                    } else {
                        bag = None;
                        gonderilen_baslangic = 0;
                    }
                } else {
                    // Periyodik sağlık yenilemesi: Discord yeniden başlatıldıysa bağlantıyı düşür
                    if !b.etkinlik_ayarla(baslangic) {
                        bag = None;
                        gonderilen_baslangic = 0;
                    }
                }
            }
        } else if let Some(b) = bag.take() {
            b.temizle_ve_kapat();
            gonderilen_baslangic = 0;
        }

        let bekle = if istenen && bag.is_none() {
            Duration::from_secs(10)
        } else if istenen {
            Duration::from_secs(30)
        } else {
            Duration::from_secs(3600)
        };

        let d = k.durum.lock().unwrap_or_else(|e| e.into_inner());
        if d.kapan || d.istenen != istenen || d.baslangic != baslangic {
            continue;
        }
        let _ = k.sinyal.wait_timeout(d, bekle);
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn cerceve_kodla_coz() {
        let payload = el_sikisma_json();
        let buf = cerceve_kodla(OP_HANDSHAKE, &payload);
        let (op, metin) = cerceve_coz(&buf).expect("çerçeve çözülmeli");
        assert_eq!(op, OP_HANDSHAKE);
        let v: serde_json::Value = serde_json::from_str(&metin).unwrap();
        assert_eq!(v["v"], 1);
        assert_eq!(v["client_id"], GTA6_APP_ID);
    }

    #[test]
    fn etkinlik_ve_temizle_bicimi() {
        let j = etkinlik_json(4242, 1_796_654_000, 7);
        let v: serde_json::Value = serde_json::from_str(&j).unwrap();
        assert_eq!(v["cmd"], "SET_ACTIVITY");
        assert_eq!(v["args"]["pid"], 4242);
        assert_eq!(v["args"]["activity"]["timestamps"]["start"], 1_796_654_000);
        assert_eq!(v["args"]["activity"]["assets"]["large_image"], GTA6_KAPAK_URL);
        assert_eq!(v["args"]["activity"]["assets"]["large_text"], "Grand Theft Auto VI");
        // Sadece başlık + kapak + süre: ekstra details/state yok
        assert!(v["args"]["activity"].get("details").is_none());
        assert!(v["args"]["activity"].get("state").is_none());

        let t = temizle_json(4242, 8);
        let vt: serde_json::Value = serde_json::from_str(&t).unwrap();
        assert_eq!(vt["cmd"], "SET_ACTIVITY");
        assert_eq!(vt["args"]["pid"], 4242);
        assert!(vt["args"].get("activity").is_none());
    }
}
