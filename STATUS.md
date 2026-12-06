# Rampa — STATUS

## Hedef + sıradaki
larp için Türkçe başlatıcı (PLAN.md). Yayın yok; önce tüm özellikler hazır olacak.
1. F0'ı ekran görüntüsüyle doğrula (oyun başlatılmadan).
2. F1: kendi başlatıcımız (launch.ps1 ile birebir aynı çağrı), derleme ilerlemesi, çökme yakalama.
3. F2: kurulum sihirbazı + larp indir/güncelle.

## Kanıtlı
- 06.12 tasarım: mockup a4 "Gece" (Yiğit: "bunun üstünden"). Notu: kartlarda yazılar oturmuyordu → Slint'te
  sabit sütun + elide.
- 06.12 F0 derlendi (Rust 1.100, Slint 1.19 software, uyarısız).
- larp 1.1.6 gerçekleri: `larp.exe nv-profile` (çıktı `profile "larp", shader heap 1024 MiB`), `zip-logs`,
  `--lang tr`; launch.ps1 LARP_* değişkenlerini silip kendisininkini koyar; fps satırları 5 sn'de bir
  play.log.err'de, oyun kapanınca play.log'a eklenir.

- 06.12 F0 ölçüm (1280x800, yazılım çizici): özel bellek 12-13 MB. İşlemci: oyun açıkken %0,0
  (sürekli hareket + oturum güncellemesi durur, saat zamanlayıcısı kapanır); pencere önde ve oyun kapalıyken
  tek çekirdeğin %23'ü (zemin 24 fps). İlk deneme animation-tick() ile %78'di → saat Rust'tan.
- Açılış animasyonu kare kare görüldü (0,25-1,8 sn): başlık, kartlar sırayla, iskelet → satırlar,
  sayaçlar, şerit. Pencere çerçevesiz, kendi tuşları, Windows 11 yuvarlak köşe.

- 06.12 Oyna akışı: eksik larp/oyun varsa kurulum penceresi (adım 1 larp, adım 2 oyun, "Hepsi tamam" → OYNA).
  Üst klasör seçilse de arar (larp 3, oyun 4 seviye, en çok 4000 klasör). game-dir.txt BOM'lu da okunur.
  Birim testleri: 3/3 geçti (cargo test --release). Pencere görüntüleri: adım 1 ve 3.

- 06.12 Türkçe sayfası: topluluk yaması (emretascii/gta6-tr-yama v1.0.1, MIT) kur/güncelle/kaldır, enabled ve
  safe_font anahtarları, yamanın kendi tr_yama.log'undan "çalıştı mı". Yer larpin (larp.exe winmm.dll'yi
  gecikmeli içe aktarıyor, import tablosundan okundu; larp oyunu LoadLibraryExW ile eşliyor → yamanın
  LdrRegisterDllNotification kancası tetiklenebilir). İndirme yalnız GitHub SHA-256 özetiyle; zip'ten yalnız
  winmm.dll + tr_yama/, zip-slip reddi, başka modun winmm.dll'si ezilmez, güncellemede ayarlar korunur.
  Testler 7/7 (yerel sahte sunucuyla indirme dahil). Gerçek GitHub sürüm bilgisi sayfada göründü (12,0 MB).
- larp.exe MZ başlığı yoksa paket kabul edilmez; SetErrorMode ile Windows hata pencereleri bastırılır
  (sahte larp.exe testinde "16 bit uygulama" penceresi çıkmıştı).

- 06.12 İngilizce: sağ üstte TR/EN düğmesi. Slint metinleri `@tr` + dil/en/LC_MESSAGES/rampa.po (exe'ye gömülü),
  Rust metinleri `t!("tr","en")`, başlık görselleri _en. İlk açılış Windows diline göre, seçim rampa.ini'de
  (`dil = en|tr`). Sayı/tarih biçimi dile göre (6,775 · 5.4 GB · 2026-11-29). Canlı geçiş (TR→EN, EN→TR) ve
  kalıcılık test kancasıyla (RAMPA_TEST_DIL_SEC) denendi; Oyna, Türkçe ve kurulum penceresi İngilizce görüldü,
  taşma yok. Testler 7/7.

## Kanıtsız
- Yamanın larp altında gerçekten çevirdiği (oyun açılmadı; kurunca ilk oyunda tr_yama.log söyleyecek).
- Gerçek yama zip'inin indirilip kurulması (yalnız sahte sunucuyla denendi; Yiğit'in larp'ına kurulmadı).
- Oyna tuşunun `cmd /c start "larp" series-s.cmd` ile açtığı (bilerek denenmedi: oyun başlatılmıyor).
- Başlık çubuğundan sürükleme ve küçült/kapat tuşları elle denenmedi (ekran görüntüsünde görünüyorlar).
- Kurulumda Windows klasör seçme penceresi elle denenmedi (arama ve yazma testli, tıklama zinciri değil).

## Park
