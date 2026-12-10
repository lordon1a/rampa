//! Anonim canlı kullanıcı sayacı (10.12 Yiğit: "sadece realtime toplu kullanıcı").
//!
//! Gönderilen tek şey: her açılışta bellekte üretilen rastgele bir oturum numarası (diske yazılmaz, Rampa kapanınca
//! kaybolur). Ad, IP, sürüm, bilgisayar ya da oyun bilgisi gönderilmez. Sunucu (`araclar/nabiz.sql`) numarayı ve son
//! sinyal zamanını tutar, 10 dakikada siler; dışarıya yalnız son 2,5 dakikadaki oturum sayısını verir.
//! Adres ve herkese açık anahtar kaynak koda girmez: derlemede `.nabiz` dosyasından (git'e girmez) gömülür; yoksa
//! (GitHub'dan derlenen kopya) sayaç kapalıdır. Ayarlar > Arka planda > "Anonim kullanıcı sayımı" ile kapanır.
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const URL: Option<&str> = option_env!("RAMPA_NABIZ_URL");
const ANAHTAR: Option<&str> = option_env!("RAMPA_NABIZ_ANAHTAR");
const ARALIK: Duration = Duration::from_secs(60);

static ACIK: AtomicBool = AtomicBool::new(true);
static BASLADI: AtomicBool = AtomicBool::new(false);

/// Sayaç bu derlemede var mı (adres ve anahtar gömülü mü).
pub fn var() -> bool {
    URL.is_some_and(|u| u.starts_with("https://")) && ANAHTAR.is_some_and(|a| !a.is_empty())
}

pub fn ayarla(acik: bool) {
    ACIK.store(acik, Ordering::Relaxed);
}

/// Rastgele v4 UUID (yalnız bellekte).
fn oturum() -> Option<String> {
    let mut b = [0u8; 16];
    getrandom::getrandom(&mut b).ok()?;
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let h: String = b.iter().map(|x| format!("{x:02x}")).collect();
    Some(format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32]))
}

/// Testlerde ve gizli ekran denemelerinde sayılmasın.
fn deneme() -> bool {
    std::env::vars_os().any(|(k, _)| k.to_string_lossy().starts_with("RAMPA_TEST") || k == "RAMPA_AYAR_DIR")
}

/// Arka planda dakikada bir sinyal verir; `sayi` her cevapta o anki toplam canlı kullanıcıyla çağrılır
/// (kapalıyken ya da ulaşılamazken -1).
pub fn baslat(sayi: impl Fn(i64) + Send + 'static) {
    if !var() || deneme() || BASLADI.swap(true, Ordering::Relaxed) {
        return;
    }
    let (Some(url), Some(anahtar), Some(o)) = (URL, ANAHTAR, oturum()) else { return };
    let adres = format!("{}/rest/v1/rpc/rampa_nabiz", url.trim_end_matches('/'));
    std::thread::spawn(move || {
        let ajan = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(10))
            .timeout_read(Duration::from_secs(15))
            .user_agent("Rampa")
            .build();
        loop {
            let n = if ACIK.load(Ordering::Relaxed) {
                ajan.post(&adres)
                    .set("apikey", anahtar)
                    .set("Authorization", &format!("Bearer {anahtar}"))
                    .send_json(serde_json::json!({ "o": o }))
                    .ok()
                    .and_then(|y| y.into_string().ok())
                    .and_then(|m| m.trim().parse::<i64>().ok())
                    .unwrap_or(-1)
            } else {
                -1
            };
            sayi(n);
            std::thread::sleep(ARALIK);
        }
    });
}

#[cfg(test)]
mod test {
    #[test]
    fn oturum_v4_uuid() {
        let a = super::oturum().unwrap();
        assert_eq!(a.len(), 36);
        assert_eq!(&a[14..15], "4");
        assert_ne!(a, super::oturum().unwrap());
    }
}
