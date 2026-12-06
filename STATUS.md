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

## Kanıtsız
- Oyna tuşunun `cmd /c start "larp" series-s.cmd` ile açtığı (bilerek denenmedi: oyun başlatılmıyor).
- Başlık çubuğundan sürükleme ve küçült/kapat tuşları elle denenmedi (ekran görüntüsünde görünüyorlar).
- Kurulumda Windows klasör seçme penceresi elle denenmedi (arama ve yazma testli, tıklama zinciri değil).

## Park
- Türkçe oyun metni yaması: Yiğit 06.12 github.com/emretascii/gta6-tr-yama verdi, "bu kalsın" (sonraya).
  Bilinen: MIT, 11★, v1.0.1 (29.11), winmm.dll proxy + 36.032 satır, exe değiştirmiyor, zip 12,6 MB.
  Kod okunmadı, çalıştırılmadı. Sırası gelince: güvenlik incelemesi, larp ile çalışıyor mu, Rampa yalnız
  onların resmi sürümünü kullanıcının onayıyla indirir (biz barındırmayız).
