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

## Kanıtsız
- Oyna tuşunun `cmd /c start "larp" series-s.cmd` ile açtığı (oyun açıkken denenmedi, bilerek).

## Park
- Türkçe oyun metni yaması: larp metin değiştirme destekliyor mu, bakılmadı.
