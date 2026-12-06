# Rampa — plan

larp için Türkçe başlatıcı. Windows, Rust + Slint (CPU çizici, hedef < 40 MB RAM; oyun zaten RAM'e aç).
Çalışma adı "Rampa"; ad yayından önce kesinleşir.

## Değişmez kurallar

1. **Oyun ya da larp dosyası yok.** Depoda, sürümde, önbellekte oyuna ait tek bayt olmaz. larp'ı kullanıcı
   resmi GitHub sürümünden indirir (Rampa yalnız tuşa basınca indirir, SHA-256 doğrular), biz aynasını tutmayız.
2. **Marka yok.** Arayüzde, depoda, sürüm notlarında oyunun adı, logosu, görseli yok. "oyun" ve "larp" denir.
   Tek istisna işlevsel dosya adı denetimi (`game_scarlett_master.exe`).
3. **Gerçek veri.** Ekrandaki her sayı bir ölçümden ya da larp'ın kendi dosyasından gelir; uydurma yüzde yok.
4. **Kullanıcının dosyasına saygı.** larp'ın `settings.ini`, `controls.ini`, `options.ini` dosyalarına yalnız oyun
   kapalıyken, yorum ve sırayı koruyarak, önce yedek alarak yazılır. larp'ın kendi betikleri değiştirilmez.
5. **Her adım commit.** `lordon1a/rampa` (private). Kimlik bilgisi, imza anahtarı, `target/`, indirilen paket depoya girmez.
6. **Metin kısa ve Türkçe**, teknik terim gerekiyorsa yanında ne işe yaradığı.

## Mimari

```
src/main.rs        pencere, sayfa geçişi, olay bağlama
src/ayar.rs        %APPDATA%\Rampa\rampa.ini
src/larp.rs        paket: sürüm, klasörler, ön ayar yazma
src/baslat.rs      (F1) oyunu kendimiz başlatma: launch.ps1 ile aynı çağrı + bizim ortam değişkenleri
src/sistem.rs      kalkış öncesi kontrol
src/rapor.rs       play.log çözümleme, oturum geçmişi
src/ini.rs         (F3) larp ini'leri: yorum + "Values:" satırından seçenek listesi, yerinde yazma
src/tuslar.rs      (F4) controls.ini
src/indir.rs       (F2) HTTP (ureq + rustls), ilerleme, SHA-256, zip açma
src/kurulum.rs     (F2) larp indir/güncelle, korunan dosyalar
src/guncelle.rs    (F7) Rampa'nın kendi güncellemesi (imza + yer değiştirme)
ui/app.slint       kabuk + sayfalar (ui/sayfa/*.slint)
ui/img/            sahne ve krom başlık PNG'leri (araclar/varliklar.* üretir)
```

Ağ, dosya ve süreç işleri iş parçacığında; arayüze `slint::invoke_from_event_loop` ile döner. Arayüz hiç donmaz.

## Sayfalar ve özellikler

### 1. Oyna (ana ekran) — F0 yapıldı, F1'de tamamlanır
- Başlık durumun kendisi: "Geceye hazırsın" / "Neredeyse hazır" / "Önce kuralım" (krom PNG).
- OYNA (Enter), Series S / Series X seçimi (VRAM'e göre öneri), oyun açıkken "OYUN AÇIK".
- Sistem kontrolü özeti, hazır ayar, larp paketi, son oturum (fps, donma, çizim/kare, şerit, öneri).
- F1: Oyun yükleniyorken pipeline derleme ilerlemesi log'dan ("N being made") canlı gösterilir.
- F1: "Oyun açılınca Rampa'yı simge durumuna küçült" seçeneği (varsayılan açık). Çift başlatma engeli.
- F1: Oyun kapanınca çıkış kodu okunur; bilinen çökmeler Türkçe açıklanır
  (0x887A0005 Device Lost → shader heap; bellek yetmedi → RAM önerisi), tek tıkla rapor sayfasına.

### 2. Kurulum sihirbazı (ilk açılış) — F2
1. larp: "Bilgisayarımda var, klasörü seç" ya da "Resmi sürümü indir". İndir: `gamingwithhomie/larp`
   sürüm listesi → ekran kartına göre NVIDIA/AMD paketi → boyut gösterilir, kullanıcı onaylar → indirme
   (ilerleme, iptal, devam) → GitHub asset digest ile SHA-256 → seçilen klasöre açılır.
2. Oyun klasörü: `game_scarlett_master.exe` aranır; `game-dir.txt` yazılır (configure.cmd ile aynı).
3. NVIDIA shader heap: `larp.exe nv-profile --mb 1024|2048` (VRAM'e göre), Windows izin penceresi.
4. DLSS / FSR dosyaları: paketin kendi SHA sabitli indiricisi çalıştırılır.
5. Hazır ayar VRAM'e göre seçilir. Bitti ekranı.

### 3. Sistem — F5
Her madde: ne ölçüldü, neden önemli, tek tuşla düzeltme (izin gerekiyorsa söylenir).
- Monitör NVIDIA'da mı (Optimus; `nvidia-smi display_active`), sürücü sürümü.
- Shader heap (oku/ayarla), NVIDIA shader önbellek boyutu (okunamıyorsa adım adım yol tarifi).
- Güç planı (Nihai/Yüksek'e geçir), şarjda mı.
- Boş RAM + RAM yiyen programlar (Kapat = normal kapatma, zorla değil), sayfa dosyası boyutu.
- Önbellek diski boş alan, oyun klasörü SSD mi HDD mi.

### 3b. Tek tık optimize + tahmini fps — F5/F6 (Yiğit 06.12, X'teki istek: "önden sistem taraması,
optimize, ortalama alınacak fps")
- "Optimize et": RAM yiyenleri normal kapat, güç planını yükselt, shader heap'i ayarla, VRAM'e göre ön ayarı
  yaz; her adım ne yaptığını söyler, izin isteyen adım (heap, güç planı) ayrı onaylanır, hepsi geri alınabilir.
- Tahmini fps yalnız ölçümden: önce kendi geçmişin (aynı ön ayar + Series S/X + çözünürlükteki oturumların
  ortalaması, kaç oturumdan geldiği yazılır). Geçmiş yoksa "ilk oturumdan sonra" der, uydurmaz.
- Sonra (karar Yiğit'te, sunucu ister): isteyen kullanıcının anonim özeti (ekran kartı, işlemci, RAM, ön ayar,
  ort. fps) paylaşması → aynı donanımdaki ortalama. Kişisel veri ve kullanıcı adı gitmez.

### 4. Grafik — F3
- Hazır ayarlar: Performans / Dengeli / Kalite / Özel (F10'da kendi yaptığın).
- `settings.ini`'den otomatik form: her seçenek larp'ın kendi yorumundan ("Values:") okunur, bildiğimiz
  anahtarlar Türkçe ad + bir cümle açıklama alır, bilinmeyen anahtar larp'ın İngilizcesiyle görünür.
  Böylece larp yeni ayar eklediğinde Rampa güncellemesiz gösterir.
- "Test edilmemiş" bölüm ayrı ve kapalı başlar; "düşük donanım paketi" (AfnadX düzeni) tek tuş.
- `options.ini`: kare hızı sınırı, stream budget (varsayılan = sınırsız; uyarıyla).

### 5. Tuşlar — F4
- `controls.ini` eylem → tuş listesi, tıkla-bas ile atama, çakışma uyarısı, varsayılana dön.
- Fare: kamera modu (1:1 / çubuk taklidi), hassasiyet. Bunlar ortam değişkeniyse F1'deki kendi başlatıcımızdan verilir.
- CNF klavye düzeni (le0n22/cnf-kbm): lisansına bakılır; izinliyse hazır düzen olarak, değilse bağlantı.

### 6. Türkçe — araştırma, sonra karar
- larp'ın kendi menüleri `--lang tr` destekliyor: Türkçe/İngilizce seçimi.
- Oyun metni yaması: larp metin değiştirmeye izin veriyor mu kaynaktan bakılır. Oyunun metni dağıtılmaz;
  olursa yalnız topluluk düzeltme katmanı ve kaynak bağlantısı. Kanıt olmadan arayüze konmaz.

### 7. Rapor — F6
- Oturum geçmişi (`%APPDATA%\Rampa\oturumlar.json`): tarih, süre, ort. fps, donma, ayar, Series S/X.
- Oturum grafiği; neden tahmini yalnız ölçüme dayanır (VRAM satırı, RAM, çizim/kare).
- "Hata bildirim paketi": `larp.exe zip-logs` (kullanıcı adını siler) → klasörü açar.

### 8. Ayarlar / Hakkında — F7-F8
- Rampa sürümü, güncelleme denetimi aç/kapat, kanal (kararlı/beta), larp güncelleme bildirimi.
- Emeği geçenler: larp (CNF / gamingwithhomie), Marvisak, XCL, Darner. Sorumluluk notu.

## Güncellemeler

### Rampa'nın kendisi — F7 (Foxpit Go updater düzeni)
- Açılışta ve 6 saatte bir GitHub sürümlerine bakar (`RAMPA_UPDATE_FEED` ile test beslemesi).
- Sürüm dosyası `rampa-X.Y.Z-windows-x64.exe` + `.sig`. Doğrulama iki katlı: GitHub asset digest (SHA-256)
  ve exe'ye gömülü açık anahtarla ed25519 imza. İmzasız ya da uyuşmayan dosya asla çalıştırılmaz.
- Yer değiştirme: çalışan `rampa.exe` → `rampa.exe.old`, yenisi yerine; "Yeniden başlat" tuşu.
  Yeni sürüm bir kez sorunsuz açılınca `.old` silinir; açılmazsa bir sonraki başlatma eskiye döner.
- Ayarlar ve oturum geçmişi `%APPDATA%`'da, güncellemeden etkilenmez.
- Depo private: yayında ya depo public olur ya da ayrı public sürüm deposu açılır (Yiğit'in kararı, yayın öncesi).

### larp — F2
- `gamingwithhomie/larp` en son sürüm; "v1.1.7 çıktı" + sürüm notu + boyut. Kullanıcı onaylar.
- Korunan: `data\` (kayıt + ayar), `cache\`, `controls.ini`, `options.ini`, `game-dir.txt`. Eski paket yedeklenir.
- FULL/önbellek etiketi değişmişse "ilk açılış yeniden derler" uyarısı.

## Sürüm hattı — F7
`araclar/surum.ps1`: Cargo.toml sürümü → `cargo build --release` → SHA-256 → ed25519 imza
(anahtar `C:\CLLL\.gizli\` altında, hiçbir zaman okunup yazdırılmaz) → `gh release create`.

## Kalite çıtası
- Her ekran 1280x800 ve %125/%150 ölçekte ekran görüntüsüyle kontrol; hiçbir yazı taşmaz (elide + tam metin ipucu).
- Ayrıştırıcılar için birim testleri (settings.ini, controls.ini, play.log, sürüm karşılaştırma, imza).
- Ağ testleri sahte besleme ile; gerçek oyun testte başlatılmaz.
- Boşta CPU %0, RAM ölçümü her aşamada STATUS.md'ye.

## Aşamalar
| | İş | Bitti kanıtı |
|---|---|---|
| F0 | İskelet + ana ekran, gerçek kontrol/oturum verisi | ekran görüntüsü, RAM ölçümü |
| F1 | Kendi başlatıcımız, oyun durumu, derleme ilerlemesi, çökme yakalama | launch.ps1 ile aynı komut satırı (karşılaştırma) |
| F2 | Kurulum sihirbazı + larp indir/güncelle | sahte beslemeyle uçtan uca, SHA uyuşmazlığı reddi |
| F3 | Grafik sayfası | settings.ini'de yalnız değişen satırlar (diff) |
| F4 | Tuşlar sayfası | controls.ini diff |
| F5 | Sistem sayfası + düzeltmeler | her madde iki durumda ekran görüntüsü |
| F6 | Rapor + geçmiş + hata paketi | zip'te kullanıcı adı yok |
| F7 | Rampa güncelleme + sürüm betiği | eski → yeni sürüme kendi kendine geçiş, bozuk imza reddi |
| F8 | Cila: ikon, DPI, animasyon, README, yayın | Yiğit onayı |

## Roller
- Claude (lead): arayüz, başlatma, mimari, diff incelemesi, son doğrulama.
- Sol (codex, medium): ayrı dosyada ayrıştırıcı + testleri, sürüm betiği; Claude inceler.
- Neon (medium): indirme/güncelleme akışının salt okunur güvenlik incelemesi.
