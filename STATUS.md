# Rampa — STATUS

## 12.12 — TrueKeys/VODKA + AMD eziogg (v0.6.85) + larp-dilih düzeltmesi (yayın bekliyor)
- **TrueKeys + VODKA:** TrueKeys 0.4.1 VODKA'yı bilmiyor; VODKA için en az 0.4.2 gerekir. Rampa artık VODKA
  seçiliyken kurucuya `--vodka`, diğer portlarda `--no-vodka` geçiriyor; kurulum öncesi sürüm kapısı var.
  Kapatma/kaldırmada VODKA'nın `bindings.ini` `Enabled` satırı geri geliyor (yoksa TrueKeys kapanınca klavye/fare
  tamamen gidiyordu). Port değişiminde (`larp → VODKA`) `truekeys_vodka_ayarla` ayarı tazeliyor. Hata paketi artık
  `truekeys.log`, son üç `truekeys-run*.log`, `truekeys.ini` ve `bindings.ini` dosyalarını da topluyor. Kart metni
  VODKA uyarısı + en az v0.4.2 içeriyor.
- **AMD eziogg XeFG:** VODKA 0.6.3, `LARP_XESS_FG` boşsa `settings.ini` `frame_generator = xess`e düşüyor; Rampa
  eziogg açıkken bu değişkeni siliyordu, iki XeSS FG birlikte çalışıp ~2 dakikada çöküyordu. Artık larp/dilih/VODKA
  eziogg ortamında `LARP_XESS_FG=0` açıkça veriliyor (`baslat::eziogg_xess_fg_kapat`). Eziogg yine NVIDIA odaklı;
  AMD'de standart OptiScaler/HelixSR önerisi kartta duruyor.
- **TrueKeys + larp-dilih (v0.6.85 sonrası, yayınlanmadı):** dilih `LARP_MNK_BINDINGS` yalnız `launcher.ini`de bir
  bindings dosyası seçiliyse veriliyordu; çoğu kurulumda boş olduğu için TrueKeys ham fareyi (WM_INPUT) alamıyordu.
  TrueKeys aktifken launcher'da seçim yoksa paketin `bin\bindings.ini`si `LARP_MNK_BINDINGS` olarak veriliyor;
  `LARP_NATIVE_INPUT` yine kaldırılıyor. Test: `dilih_truekeys_mnk_bindings_ve_native_input`.
- Test: `cargo test` 226 geçti (TrueKeys VODKA + dilih + eziogg XeSS FG testleri dahil).
- v0.6.85 yayınlandı (Share Profile + TrueKeys/VODKA + eziogg; SHA-256 `ab99a82e...`). Dilih düzeltmesi bu sürümde
  yok; sonraki derleme için testler geçti. AMD eziogg testi bekleniyor; çökme sürerse AMD'de XeFG 2x güvenli profili
  eklenecek.

## 11.12 — v0.6.77 hazır (imzalı yayın yayinla.ps1 ile Yiğit'in makinesinde)
- Discord çökmeleri (VODKA 0.5.5): (1) dstorage zlib isteği hr=0x8007000d → oyun larp-image+0x32cd692'de "write 0x18"
  çöküyordu; Rampa genel 0xC0000005 (VRAM/mod) diyordu. Artık "oyun verisi açılamadı: dosyaları yeniden çıkar / larp dene".
  (2) eziogg OptiScaler+XeFG ile RTSSHooks64 d3d11.dll'de çöktü: çökme metni RivaTuner'ı söyler, ayrıca Oyna'da kare üretimi
  (mod ya da oyun içi) açıksa RTSS/Afterburner zorlamadan kapatılır, kapanmazsa oyun açılmaz ve söylenir (baslat::katman_kapatilmali).
  (3) 0x887A0005 (Kathrin): mevcut "GPU zaman aşımı" metni doğru, Rampa kaynaklı iz yok; play.log beklenir.
- Testler (Linux, hizli): 196 geçti, 9 hata bu değişiklikten önce de aynı (Windows yolu/izinlerine bağlı testler).

## 10.12 20:25 — v0.6.55 YAYINDA (canlı güncelleme 0.6.54 -> 0.6.55 görünmez masaüstünde geldi, yayından ~2 dk sonra)
- Paylaşılan mod dosyası hatası (Yiğit, VODKA: Menyoo açık görünüyor, dxgi.dll OptiScaler): iki mod aynı `.kapali` adını
  kullanıyor, ikinci kapatma birincinin kopyasını siliyordu. Artık paylaşılan dosya `<dosya>.<mod id>.kapali`'ya kapanır,
  kaldırma başka modun dosyasına/kopyasına dokunmaz, dosyası kayıp/başkasınınki olan kart "kurulu değil" görünür,
  `paylasim_onar` (Modlar listelenirken, oyun kapalıyken) kapalı kartın yerinde kalan dxgi'sini kendi kopyasına taşır.
  Testler: paylasilan_dxgi_kopyalari_karismaz, eski_hatanin_biraktigi_dxgi_onarilir.
- Derleme: denemeler `--profile hizli`, release yalnız yayinla.ps1'de (yayın 21 dk sürdü: test + release).

## 10.12 19:20 — v0.6.55 hazırlığı
- vise-skate (xdyujx): Rampa zip'i %LOCALAPPDATA%\Rampa veri\vise-skate\surum-* klasörüne açar, modun setup-gui.ps1 sihirbazını
  VISE_SKATE_LarpBin=<seçili portun bin>, GameDir, GeneratedDir/SkateDataDir (sürümler/portlar arası ortak) ile başlatır.
  Kurulu = bin\plugins\vise-skate.asi. Kaldır: asi, ini, plugins\skate, mods\stream\vise_skate. Oto güncellenmez (sihirbaz açar).
  Skate 3 ISO + kol gerekir; ilk kurulum 15-25 dk. Kanıtlanmadı: sihirbazın oyunda çalışması (Yiğit dener).
- VI-Stance (embrayage): VISE eklentisi, yalnız ön sürüm yayınlıyor -> indir::son_surum 404'te listeden en yeniyi alır.
  Kurunca vise.ini [vise] enable_overlay/enable_luau_watch = true (diğer satırlar korunur). F6.
- After-Hours-Save-Lab EKLENMEDİ: NotHGM/save-garage'ın (429 yıldız, GPL, imzalı SHA256SUMS) yeniden adlandırılmış kopyası,
  11 günlük tek repolu hesap, exe kaynağa eşlenemiyor; anahtar/relay sunucularına bağlanıyor. Öneri: orijinal Save Garage.
- Gimzzy: paket seçicide "ZIP SEÇ VE KUR" yazısı kaldırıldı (zaten Gitea'dan otomatik iniyordu, v0.6.53).
- Oto güncelleme artık her portta (Gimzzy, dilih, SAS da); ayar adı "Portu kendiliğinden güncelle".

## 10.12 öğleden sonra (v0.6.52 adayı, YAYINLANMADI)
- **Oyna paket kartı (mor tema, taslak E onaylı):** Port + Kayıtlar tek şerit (ekran x 40→834, ortadaki ayraç kartların arasında),
  "larp paketi" → "Kurulum" (Oyun / Port / Önbellek; boşsa sarı "ilk açılışta derlenir" + Aktar). Sade tema DEĞİŞMEDİ (Yiğit: "sadedeki
  tasarımı seviyorum"). Derlendi; iki temada ekran görüntüsü ALINMADI (Yiğit oyun oynuyordu, ekranına pencere açılmaz; sorup alınacak).
- **PortWatch sıralaması:** eskiden oturumda bir kez çekiliyordu (uygulama açık kaldıkça donuyordu). Şimdi sekme açılınca 10 dk'dan
  eskiyse + 10 dk'da bir arka planda yenilenir. Not: 10.12 13:36 UTC'de canlı community.json (12:22 UTC) Rampa ile birebir aynıydı;
  VODKA 5. (86,3). Sitede "VODKA birinci" nerede görüldü, bilinmiyor (Yiğit'ten ekran görüntüsü).
- **PortWatch'tan 6 mod (data/mods.json):** ViceMon, ViceCam, Flying Cars, QuicksilverVI (VISE eklentileri), Başarımlar, LarpFPV
  (mods klasörü). Kapaklar ui/img/mod_{vicemon,vicecam,ucan,quicksilver,basarim,fpv}.png. Elenenler: hdr-larp (ReShade ister),
  ViceNET/AI NPCs (exe + whisper), vise-skate/gamesub/kontrolcü simgeleri (kurucu exe/betik), VImenu/larp-trainer (Menyoo/Kerosene var),
  vicki-mod (yalnız Darner), Meritline/Manual-6 (sürüm yok).

## Park
- **Rampa web sitesi (10.12 Yiğit: "three js ile aşırı iyi, aklında olsun"):** sonra; önce taslak görseller.


## Arayüz yenilemesi (08.12, Yiğit: "yabancı kullanıcıya hazır, çok dil, ayarlar tuşu, slop görüntüyü at, kaymaları düzelt")
Hepsini Claude yapar (Yiğit: "codex'e verme"). Sıra: v0.6.30 (sığdırma + kesin hatalar + çok dil altyapısı) → Ayarlar
sayfası (dişli, TR/EN hapının yerine) → yeni görünüm için 2-3 tasarım örneği, Yiğit onayı → çeviriler → yeni tasarım sayfa sayfa.
- **Denetim (08.12, target/ekran/denetim/*.png, 8 sayfa TR+EN):** (1) pencere sabit 1280x800 mantıksal; %150 ölçekli 1080p
  dizüstünde 1920x1200 fiziksel → ekrandan taşıyor, sağ/alt kesik (SLINT_SCALE_FACTOR=1.5 ile görüldü) = "menüler kaymış"ın
  ana adayı. (2) Her şey mutlak konumlu (x/y px); uzun metin elide (Grafik açıklamaları, ayar değerleri "…" ile kesik).
  (3) EN'de çevrilmemiş: Modlar "Tümünü güncelle", "Oto güncelle". (4) Tuşlar: larp-dilih bindings "A | HELD" ham yazıyor,
  atanmamış "| HELD" satırları birbiriyle sahte çakışma (kırmızı) gösteriyor. (5) Yabancıya Türkçe sekmesi/"No Turkish patch".
  (6) Görsel: synthwave güneş/palmiye sahnesi + krom başlık PNG'si + her yerde harf aralıklı büyük başlık + pembe parıltı
  = "slop"; kartlar sahnenin üstünde yüzüyor. Yazılım çizici + Segoe UI/Bahnschrift.
- **v0.6.30 (08.12):** `src/pencere.rs`: açılışta imlecin olduğu ekranın çalışma alanı + DPI okunur, 1280x800 sığmıyorsa
  SLINT_SCALE_FACTOR küçültülür (1080p %150 → 1.29) ve pencere ortalanır; deneme `RAMPA_TEST_EKRAN=1920x1032@1.5`
  (görüldü: 1652x1032, tamamı ekranda). Tuş gösterimi `tus::gorunen` "C, MOUSE3 | HELD" → "C / Middle click", boş → "—";
  `bos_mu` ile boş atamalar çakışma sayılmaz (görüldü). Türkçe sekmesi, "Türkçe yama yok" ve Yardım'daki Türkçe sorusu
  yalnız Türkçe arayüzde. 6 eksik EN çeviri. **Çok dil altyapısı:** `dil_makro/` proc-macro `t!`: Tr/En çağrı yerinde,
  es/pt_BR/de/fr/it/pl/ru `dil/<kod>/LC_MESSAGES/rampa.po`'dan (msgid Türkçe, Slint ile aynı dosya) derlemede; yer tutucu
  uymazsa İngilizce; örtük `{ad}` yakalamaları açık `ad = ad` olur. `dil::Dil` (9 dil), `sistem_dili()` Windows UI dilinden
  (uk/be → ru, bilinmeyen → en), rampa.ini `dil = <kod>`, `dil_degistir(ui, Option<Dil>)`. `araclar/ceviri.py cikar|denetle|disa|ice`;
  çevrilmemiş girdi msgstr=İngilizce + `#. ceviri: yok` (Slint boş/fuzzy'de Türkçe kaynağı gösterir, rspolib translated()).
  1004 girdi/dil, şu an 0 çeviri. 137 test + dil_makro 2 test. Yayında (sha256 57EB619D…E819, "Latest").
- **Yön kararı (08.12, Yiğit):** 3 yeni görünüm örneği (Otoyol/Gösterge/Sade) beğenilmedi: "bizimkini seviyorum, geliştirilmesi
  lazım". Mevcut synthwave görünüm kalır; yalnız hatalar/sığma/okunurluk düzeltilir. **Yayın kuralı:** yayından önce yeni
  derlemeyi Yiğit'in ekranında aç, onay verirse yayınla.
- **Sonraki sürüm (yayınlanmadı, Yiğit onayı bekliyor; target\hizli\rampa.exe açıldı):** Ayarlar sayfası (sağ üst dişli, TR/EN
  hapının yerine; `ui/ayarlar.slint`, sayfa 8): dil listesi (Otomatik = Windows dili + 9 dil, kendi adlarıyla), arayüz boyutu
  (Otomatik/80-150%, `ayar.olcek`, açılışta uygulanır, "Şimdi yeniden başlat"), hareketli arka plan (`ayar.hareket`, Rust saati de
  durur), tema, larp/mod oto güncelleme, Discord, oyun açılınca küçül (`ayar.kucul` ilk kez arayüzde), Hakkında + Loglar/Ayar
  dosyası. Sistem bakım kartındaki Discord/Oto larp/Tema düğmeleri → tek "Ayarlar" düğmesi. Okunurluk: `AyarSatir` açıklaması 2
  satıra kayar (56 px; Grafik listesi 58 px aralık, Tuşlar anahtarları 52 px tek satır); Grafik gerekçe satırları ve hazır ayar
  özetleri 2 satır; Grafik listesi alt yazıya binmez; Secici uzun değeri küçültür; Oyna "Kaç FPS" çipleri 3x2 (FpsCip), "fps"
  sayının yanında, açıklama 2 satır; Modlar kart adı altındaki geçiş koyulaştı (kapak üstte şerit). TR "{1} donmadan {0} tanesi"
  (eski "2 donmanın 3'ü" ters). 138 test. Görüldü: target/ekran/denetim/v3_tr_{0,1,6,8}.png, v2_en_{2,3,8}.png.
- **Kalan:** 7 dilin çevirisi (ceviri.py disa/ice; her dil ~49k karakter EN), Tuşlar sol sütun sıkışık, Satir değer kesilmesi
  (güç planı adı), commit (v0.6.30 + bu iş birlikte, yayından sonra).
- **İki görünüm (09.12 01:00, Yiğit taslakları onayladı; KODLANDI, derleniyor, YAYINLANMADI):** Ayarlar → Görünüm:
  Gün batımı / Sade (`ayar.gorunum`, `T.sade`, test için `RAMPA_TEST_GORUNUM=sade`). Sade = 232 px yan menü + sağda meta,
  düz gri kartlar, port kutusu ve Oyna sol altta. Port değiştirme görünür: Gün batımı'nda larp paketi ilk satırı "Değiştir" +
  port menüsünde "Port değiştir…"; Sade'de yan menü port kutusu. 9 sayfa iki görünümde ekran görüntüsüyle bakıldı
  (`target\ss\`); düzeltilen: sağ kartlar pencere tuşlarının altına giriyordu (Sade'de y 58), Modlar üst satırı, Tuşlar
  alt butonu, Ayarlar Hakkında taşması, Son haberler'de Türkçe yama satırı (sürüm açılışta sorulur). EN çeviri tamam (108);
  7 dil henüz yok. Kanıtlanmadı: ilk çekimde Sade sayfa 0'ın Modlar açması (bir daha görülmedi).
- **09.12 01:30 (hesap değişince devam):** `tuslar\src\worker.rs` yardımcı alt komutlara `nvprofile`, `precompile`, `pads`
  eklendi (dilih precompile sürecine mod DLL'i yüklenmez). EN "{} mods have a new version" → "Mod updates available: {}" (tüm po).
  Derleme + `cargo test --profile hizli` 146/146. 36 ekran (9 sayfa × 2 görünüm × TR/EN) `target\ss\` bakıldı, hata yok
  (ekran.ps1 bazen ilk kareyi boş/siyah yakalıyor; yeniden çekince düzgün, Rampa hatası değil).
- **09.12 öğlen, YAYINLANMADI (Yiğit deniyor) — KURAL: Rampa aracıdır, portun build'ine dokunmaz.** Yeni klasöre onarım pipeline listesini, XeMFG/OptiScaler'ı ve bin\mfg'yi taşımamıştı → ~80k pipeline oyunda derlendi (log: listed=0, 35/200 pencerede 772'ye kadar çizim düştü = karelenme), Insert çalışmadı. Düzeltmeler: dilih_onbellek_devral (kurulumda + Oyna'da önbelleği boşsa), pakete_tasi bin'deki bütün kart modları, eklenti_tasi dilih bin\mfg, dilih'e LARP_TRAINER/LARP_PROMPTS ve Rampa xinput1_4.dll verilmez, hazırlık penceresi sürüklenir + geçen süre, port listesi kayar + shader rozeti, RAM penceresi taşmaz. Yiğit'in klasörü elle düzeltildi (scratchpad dilih_kurtar.py). 154 test.
- **v0.6.50 YAYINDA (10.12 akşamüstü):** tur 1-3'ün tamamı (aşağıdaki üç madde). Commit face11a, etiket v0.6.50, sürüm notu duyuru/notes_v0.6.50.md. Kanıt: 188 test; canlı güncelleme: v0.6.49 kopyası (RAMPA_TEST_GUNCELLE=rampa, ayrı RAMPA_AYAR_DIR) birkaç saniyede kendini imzalı v0.6.50 ile değiştirdi (özet target\yayin\rampa.exe ile aynı); releases/latest yönlendirmesi v0.6.50.
- **10.12 öğleden sonra, tur 3 (YAYINLANMADI):** (1) Hazır kayıtlar GitHub API 403'te boş kalıyordu (Discord Creedella) → jsDelivr yedeği (`data.jsdelivr.com` flat liste, SHA-256 ile doğrulama, dosya cdn.jsdelivr.net'ten; 10.12'de 11/11 kayıt GitHub'la aynı boyutta). (2) World Smith 404 (Discord DeepWound): yazarın GitHub hesabı ve deposu silinmiş (gh ile 404). API 403'teyken Rampa eski önbellekten sürüm gösteriyordu. `son_surum` 404'te önbelleği siler, `depo_yok`; indirme 404'ünde `depo_web_yok` (github.com sayfası, API sınırı yok) → "kaldırılmış" mesajı, değilse önbellek silinip "tekrar Kur'a bas". Mesajda "(GitHub 404)" kalır (guncelle/denetle 404'e bakıyor). (3) Rapor Sade: sağ kart pencere tuşlarının altına giriyordu → +36 px; "Neden takıldı?" maddeleri 1 satır uzadı (açıklama kesiliyordu). Ekran taraması target\ss\tur10 (48 + 7 ekran, iki görünüm, TR/EN) bakıldı. 188 test. Kalan bilinen: Sade EN kart başlığı "TrueKeys (Native Keyboard/…" kesik; Gün batımı Sistem'de "Yaptıkları" 3 satır Performans kartına çok yakın.
- **10.12 öğleden sonra, tur 2 (YAYINLANMADI):** (1) Performans grafiği taşması: `gw` kartın genişliğinden hesaplanıyordu (`parent` = kart) → `self.width`. (2) crashes.log: `baslat::cokme_oku/cokme_aciklama`, son 120 sn içindeki kayıt; çöken modül (dxgi/winmm/xinput/asi, nvngx/sl, NVIDIA/AMD/Intel sürücüsü, D3D12) ya da kart belleği >=%100 → kesin neden + "Çöken yer: modul+0x". Adaylar: paket data_dir (profil) + varsayılan; Başka port'ta exe yanı ve %LOCALAPPDATA%\larp\data. (3) Oyna öncesi `kurulum_eksigi`: resmi/amd/dilih/Gimzzy'de bin\shader-replace + bin\D3D12\D3D12Core.dll (diskteki 7 paketle doğrulandı; SAS-CNF düzeni doğrulanmadı → atlanır, VODKA runtime'ı Rampa kurar), her portta appdata0.rpf. (4) aim_vignette zaten vardı (tablo.rs, settings.ini'de varsa). (5) VISE (Discord Egee: kaldırınca geri geliyor): Rampa izi olmayan VISE (Install-VISE.cmd: kendi xinput1_4.dll yükleyicisi + vise_core.dll + plugins\vise-*.asi) artık "elle kurulmuş" görünür, aç/kapat ve Kaldır bunları da kapsar; oto güncellenmez. Egee'nin tam durumu (hangi port, klasörde ne var) doğrulanmadı. (6) Spotify Radio EPERM (Discord, oyun Masaüstü'nde): kurucu açılmadan larp kökü + oyun klasörüne yazma denenir, engelliyse Denetimli klasör erişimi açıklaması. Kurucunun kendisi yazamıyorsa Rampa'nın hatası değil. (7) Kesilen yazılar: kurulum penceresi bilgi kutusu 4 satıra kadar uzar, alt bildirim şeridi 2 satır (sağdaki not bildirim varken çekilir), mod kartında hata mesajı kapak üstünde tam okunur. (8) Rapor > Portları karşılaştır: filtreler sekmelere biniyordu (4 sekme, sabit 720 px eşiği) → eşik sekmelerin gerçek genişliği. 187 test.
- **Sonraki sürüm (10.12 öğleden sonra, YAYINLANMADI, Yiğit denesin; target\hizli\rampa.exe):** (1) Eski paket "Sil" arka planda, satırda "Siliniyor…" + üç nokta göstergesi (`Yukleniyor`, ortak.slint); eski paket taramasında ve Port değiştir aramasında da gösterge. (2) Son haberler: katalog modlarının son 3 gündeki sürümleri (releases.atom, API istemez, 15 dk önbellek), en yeni üstte, en çok 6 satır, tıklayınca Modlar. Otomatik yenileme zaten vardı (oyun kapalıyken 15 dk). (3) Başka port seçiliyken exe tanınan bir port klasöründeyse (`<port>\bin\larp.exe`, VODKA kökü) Grafik o portun settings.ini'sini kullanır (`ozel_exe_paketi`, ayar.larp değişmez); Başka port'ta oto larp güncellemesi kapalı (port klasörüne resmi larp yazılmasın). Discord Egee. (4) Rampa'ya geri dönünce Grafik açıksa settings.ini yeniden okunur (F10'da değişen ayar görünür). (5) Sistem: Game Bar arka plan kaydı / Oyun Modu satırı + tek tık optimize adımı, DS4Windows/reWASD/RTSS vb. açıksa uyarı + Kapat, eksik oyun dosyası kontrolü, Performans kartı (son 14 ölçüm çubuk grafik). Kanıt: 185 test geçti. Arayüzde ekran görüntüsüyle bakılmadı; "hazır ayar seçince sağ liste değişmiyor" iddiası kodda bulunamadı (onayar_uygula yazdıktan sonra grafik_yaz çağırıyor), büyük olasılıkla (3)'teki yanlış dosyaydı.
- **v0.6.49 (10.12 öğle):** İzcinin ilk koşusu yakaladı: GitHub istek sınırında (403) `surumler` yedeğe hiç düşmüyor, önceden yazılmış boş liste önbelleğini Ok(boş) dönüyordu → larp listesi boş. Hata yolunda da `surumler_yedek`, boş liste önbelleğe yazılmaz. Kanıt: anonim API 0/60 iken `--denetle` 6 portu buldu (dilih rc4 dahil). larp "taşındı mı": gtahub larpcity aynı dakikada aynalanan kopya, GitHub deposu canlı; doğrulama GitHub SHA256SUMS'ta kalır.
- **v0.6.48 (10.12 öğle):** (1) Spotify Radio modu (`src/spotify.rs`; modun kendi kurucusu açılır, DLL özeti vendor zip'ten doğrulanır; ViceHook yoksa "önce Kerosene"). Kurucunun GUI kurulumu oyunda denenmedi. (2) GitHub larpcity/larp sürüm listesi boş dönüyor (API, anonim ve yetkili) → `surumler_yedek`: /latest + atom + gitea etiketleri, her etiketin SHA256SUMS'u; indirme GitHub'da başlamazsa git.gtahub.st/gamingwithhomie69/larpcity aynası (SHA256SUMS GitHub'la aynı, 3 sürümde karşılaştırıldı). (3) Gimzzy Gitea takibi (`gitea_surumler`, `gimzzy_sec`, `gimzzy_paket_indir`); V4.5.1 0 dosya, derleme gelince V4.5 düzeni (play.cmd, bin\launch.ps1 var mı) denetçiyle görülecek. (4) `rampa.exe --denetle <rapor.json>` (`src/denetle.rs`): 6 port + 17 mod + 5 araç kaynağı, yeni port sürümünde paketi indirip düzenini sınar; ilk koşu 0 sorun. `araclar/izci.ps1` + `izci-gorev.md`: zamanlanmış görev, sorun görünce Discord (oyun) + başsız Claude düzeltme oturumu. (5) Modlar uyumluluk gruplarına ayrıldı (`mod_gruplari`). Intel Arc kanalı (`-windows-arc-`) hâlâ desteklenmiyor. Kanıt: 185 test, canlı denetim raporu, Modlar kart/liste ekran görüntüleri.
- **v0.6.47 (10.12 gece, Discord hataları + genel tarama):** (1) larp test derlemesi (v1.3.1-rc.3-test1) yalnız larp.exe + TEST-BUILD.txt getiriyor; `Paket::surum` yalnız BUILD.txt okuduğu için kurulumdan sonra rc.2 görüp aynı güncellemeyi sonsuz öneriyordu → ikisinden yenisi; `guncelle_ac` test olmayan zip'te eski TEST-BUILD.txt'i siler; `surum_oncelik` testN'i kendi sürümünden küçük sayar (rc.3 > rc.3-test2 > rc.3-test1 > rc.2). (2) Aynı sınıf, tarama: SAS-CNF sürümü "SAS-CNF v1.6" önekiyle karşılaştırılıyordu → sürüm 0 → en sonda da hep "güncelleme var", hazır SAS paketi tanınmıyordu; ortak `larp::surum_etiketi` (VODKA/larp-dilih/SAS-CNF/Gimzzy öneki). (3) VODKA'ya geçişte otomatik sabitleme VODKA'yı eski larp sanıp oto güncellemeyi kapatıyordu → VODKA hariç. (4) Başka port penceresi: exe seçilince kaydediliyordu ama söylenmiyordu (Discord Egee) → durum satırı + Tamam. (5) İndirme başlatma 60 sn + 2 tekrar (Discord yeko: MFG-Unlocker timed out). (6) EN'de port hapı "othe…" kesiliyordu. Taramada ayrıca: 110 UI callback'in hepsi bağlı, iş bayrakları tüm yollarda sıfırlanıyor, mod/yama/MFG/Helix sürümü kurulumda etiketle yazıldığından döngü yok. Alt ajan yok: Neon kotası 103 sa dolu, codex gpt-6.2-sol ChatGPT hesabında reddediliyor. Kanıt: 180 test; port penceresi TR/EN ekran görüntüsü (RAMPA_AYAR_DIR kopyasıyla).
- **v0.6.42 (09.12 akşam):** eziogg README'sinin zorunlu oyun içi ayarları paket açıkken hep yazılır: `frame_generation=off`, `upscaler=dlss` (OptiScaler girdileri DLSS çağrısından alır), `reflex=boost`; önceki değerler `.rampa-eziogg-fg`'de anahtar=değer, kapanınca oyuncu değiştirmediyse geri (eski tek satırlık not okunur). Discord AdamEvde: "DLSS kalite, FG kapalı, Reflex boost yapınca yağ gibi". Kart adları İngilizce (TrueKeys / DLSS 5). Kanıt: 171 test. **Açık:** Gürtan resmi larp 1.3.1 + eziogg larp'ın kendi .cmd'siyle de 0xC0000005 (açılmadan); eziogg issue #1: suçlu MFG Unlocker winmm.dll 1.7.3, bildiren OptiScaler-NR 0.10.6'ya (ShyVortex/OptiScaler-NR-PreSR-MFG, winmm gerekmez) geçip çözmüş. Gürtan'ın play.log'u ve kartı bekleniyor. Yiğit'in 3070 Ti'sinde 1.3.1 + eziogg giriş ekranında 10+ dk çökmedi.
- **v0.6.41 (09.12 akşam):** (1) **VODKA'da Rampa'nın akış bütçesi yok sayılıyordu** (Discord: "VRAM olayı çözülmüştü, çık gir yaptım gene aynı"): `vodka::argumanlar` yalnız VODKA başlatıcısının `streamBudget`'ını veriyordu; artık Rampa'da seçilen `stream_budget` (paketin options.ini'si) `--stream-budget` olarak verilir, başlatıcınınkinin yerine geçer (`baslat::vodka_butce_uygula`). Resmi larp, larp-dilih, SAS-CNF ve Gimzzy zaten `larp_argumanlar` ile alıyordu (üç exe de `--stream-budget` tanır, metin taraması). Özel exe portlarına (Darner/VIctory) Rampa argüman eklemez, değişmedi. (2) DelusionFix repo adı `DelusionalWizard/Delusion` oldu (GitHub yönlendiriyor). Kart `releases/latest` çeker: Delusion 2.0.0-experimental.1 ön sürüm, gelmez, v1.7.2'de kalır (yazarın önerisi). 2.0'ın `Delusion.zip`'i ayrı başlatıcılı paket, kartın arşiv seçicisine uymaz (yanlış kurulmaz). Kanıt: 171 test geçti (yeni vodka_rampa_akis_butcesi_uygulanir).
- **v0.6.40 (09.12 akşam, acil, Yiğit: "tüm modlar tüm portlarda çakışmasın, Türkçe yama ve eziogg her portta çalışsın"):** (1) **dxgi.dll yuvası:** larp/dilih/VODKA exe'leri yalnız dxgi.dll, winmm.dll, d3d12.dll yükler (PE import ölçümü); Menyoo/OptiScaler/eziogg/DLSS 5 aynı anda tek. Artık aynı yuvadaki açık Rampa kartı engel değil: kurarken/açarken Rampa onu `.kapali` yapar (`modlar::yuva_rakibi`/`yuvayi_bosalt`), mesajda "X kapatıldı" yazar; XeSS MFG de OptiScaler/eziogg/DLSS 5 kurulunca kapanır. Rampa'nın kurmadığı dxgi.dll için sahibi (elle OptiScaler/Menyoo/ReShade/bilinmeyen) ve tam yol söylenir (`dxgi_sahibi`); eziogg varken OptiScaler kartı "eziogg zaten OptiScaler içerir". (2) **Resmi larp + OptiScaler:** larp v1.3.1 FRAME-GENERATION.md kare üretimini `bin\streamline` + `LARP_FG_BACKEND=streamline` ile ister, resmi paket Streamline getirmez ve Rampa NGX'e zorluyordu. OptiScaler/DLSS 5 kurulunca (ve açılışta, önceden kurmuş oyuncuda) NVIDIA kartta Streamline kartı kendiliğinden kurulur; `larp_ortam` OptiScaler açıkken Streamline arka ucu + yanında MFG Unlocker winmm.dll varsa `LARP_MFG_UNLOCKER=1`. (3) **Gimzzy + eziogg + Türkçe yama:** Gimzzy'de yama bin\winmm.dll; eziogg kurulumu onu `.rampa-yedek`'e kaldırıp sessizce kapatıyordu. eziogg kurulurken/açılırken yama bin\mods'a taşınır (`yama::mods_a_tasi`), Gimzzy'de winmm başka modunsa yama doğrudan bin\mods'a kurulur, xinput yükleyicisi bin\mods'u da sayar. (4) **Tek MFG Unlocker:** VODKA (exe kendi klasöründeki winmm.dll'i yükler + başlatıcının mfg\MFGUnlocker.dll'i) ve Gimzzy'de (paketin bin\mfg unlocker'ı) eziogg açıkken unlocker yolu paketin winmm.dll'i; VODKA'da da oyun içi FG kapalı tutulur. Kanıt: `cargo test --profile hizli` 170 geçti (yeni: gimzzy_eziogg_turkce_yamayi_mods_a_tasir_ve_dxgi_sahibi_soylenir; iki eski test yeni davranışa güncellendi). Oyun içinde denenmedi (resmi larp 1.3.1, RTX 40/50, Gimzzy+eziogg, VODKA+eziogg). Türkçe yama dilih'te eziogg ile birlikte çalışıyor (tr_yama.log 15:40).
- **v0.6.39 (09.12 akşam):** **eziogg engeli geri alındı, çökme sebebi düzeltildi** (Yiğit: "dilihte eziogg'un crashini çözeceksiniz", v0.6.38'in resmi larp v1.2.5+ engeli yanlıştı). Paket README'si iki şart koyuyor ve Rampa ikisini de sağlamıyordu: (1) oyun içi `frame_generation = off` (RTX 40/50'de larp'ın kendi FG'si açık gelir; Yiğit'in RTX 3070 Ti dilih'inde `off` olduğu için çalışıyordu, çöken Birlo RTX 5070), (2) tek MFG Unlocker (dilih 1.2.4.2 play.log: dilih'in `bin\mfg\winmm.dll`'i + paketin `bin\winmm.dll`'i birlikte yüklendi). Değişen: `baslat::eziogg_kare_uretimi` paket açıkken her açılışta settings.ini'ye `off` yazar, önceki değeri `settings.ini.rampa-eziogg-fg`'de saklar, paket kapanınca geri yazar; dilih ortamında `LARP_MFG_UNLOCKER=1` + `LARP_MFG_UNLOCKER_DLL=bin\winmm.dll` (tek kopya, launcher satırı kapalıyken de), resmi larp'ta `LARP_MFG_UNLOCKER=1` (README). Engel yalnız Rampa'nın XeMFG kartında dilih'te kaldı. Kanıt: `cargo test --profile hizli` 169 geçti; Yiğit'in PC'sinde dilih 1.2.4.3 + eziogg + launcher mfg_unlocker=on + FG 4x (RTX 40/50 kullanıcısı gibi) test Rampa'sıyla açıldı: log "frame generation off at the start", tek unlocker `bin\winmm.dll`, dünyaya girdi (6.800 çizim/kare, XeMFG flip metering aktif), 4+ dk çökme yok (`target\ss\eziogg_dilih_dunya.png`). RTX 40/50 ve resmi larp v1.3.1'de denenmedi (donanım/kurulum yok).
- **v0.6.38 (09.12 akşam):** (1) **eziogg "XeMFG + OptiScaler" kartı resmi larp v1.3.1'de oyunu hiç açtırmıyor** (Discord, RTX 5070). Kök neden (kısmen kanıtlı): paketin `winmm.dll`'i MFG Unlocker 1.7.3; larp `bin\winmm.dll`'i her açılışta ilk iş yükler (larp-src v1.3.1-rc.1 `5d4fcd99` `apps/larp/src/mods.rs` `load_winmm`, LARP_MFG_UNLOCKER olsun olmasın). Aynı dosya güncel larp tabanlı derlemelerde (larp-amd 4.6/4.6.1, DelusionFix 1.7.2) açılıştan ~14 sn sonra `0xc0000005 d3d11.dll+0x49fde` ile çöküyor, OptiScaler tek başına sağlam (eziogg/XeMFG-on-larp #1, 08.12, elemeyle; düzeltme yok, paket 07.12'den beri değişmedi). larp tarafında tetikleyen değişiklik bulunamadı (v1.3.0→v1.3.1 farkında yükleyici aynı); oyun çalıştırılmadı. Değişen: kart resmi larp v1.2.5+'a (rc/AMD dahil; paketin denendiği son sürüm v1.2.4) kurulmaz, kuruluysa Rampa Oyna'da kapatır (`modlar::uyumsuz_mfg_kapat`, dilih kuralıyla ortak; .kapali, silinmez, larp dosyasına dokunulmaz). v1.2.4 ve öncesi, Gimzzy, Rampa'nın kendi XeSS MFG kartı etkilenmez. (2) **Oyuncu profilleri** (Discord isteği: aynı PC'de iki kişi): `src/profil.rs`, profil = başka LARP_DATA_DIR (`%APPDATA%\Rampa\profiller\<ad>\<paket>-<fnv8>\data`), varsayılan profil paketin kendi data'sı; önbellek/log ortak. Profile geçerken ve Oyna'dan önce varsayılanın settings.ini'leri (kayıt değil) bir kez kopyalanır. Kaldığın kayıt profil başına (`son_kayit.<ad>`). Oyun açıkken geçiş yok; silmek yalnız listeden çıkarır. Arayüz: Gün batımı Oyna yanında "Profil" çipi, Sade'de "Oyuncu: … ▾", "Kim oynuyor?" penceresi; VODKA'da da LARP_DATA_DIR profilinki. Başka port (özel exe) profil kullanmaz. Kanıt: `cargo test --profile hizli` 168 geçti, 0 hata, 6 ignored (yeni: eziogg_yeni_resmi_larpta_kurulmaz_kuruluysa_kapanir, profil ad/data_dir/ayar_tasi, ayar son_kayit), ekran görüntüleri `target\ss\*_0_profil*.png` (iki görünüm, TR+EN) bakıldı. Oyun içinde denenmedi. (3) Dosya indirmeleri (mod, larp, hazır kayıt) `indir::baslat`: 60 sn okuma süresi, ağ hatasında 2 ve 5 sn arayla iki tekrar, 404/403'te tekrar yok (GitHub 'timed out reading response'; bu oturumda paralel yapılan değişiklik, derlenip testten geçti, sürüme dahil).
- **v0.6.37 (09.12 öğleden sonra):** (1) larp-dilih + XeSS MFG oyundan atıyor (Discord `Rokulza`): XeMFG ve eziogg kartı dilih'e kurulmaz, kuruluysa Rampa oyunu açarken kapatır (.kapali, kart anahtarıyla geri açılır). (2) Ayar kodu yapıştırma (Discord `BAXE`): kodun alfabesindeki `_` Discord'da italik işareti, ters tırnaksız paylaşılınca düşüyordu → yeni kodlarda `.`, eski kodlar da okunur; satırlara bölünmüş/küçük harfli önek okunur; Kopyala kodu ters tırnak içinde verir. (3) VODKA portu (`skuza-oss/vodka`): kurulum/port penceresinde 6. kart, tek tık indirme (GitHub SHA-256) + VODKA'nın kendi runtime indiricisi (D3D12/DLSS/Streamline/MFG/FSR/SDL3, SHA + imza); başlatma VODKA başlatıcısının `prepare_command`'ı (launcher-config.json, %APPDATA%pp.skuza.vodka); güncelleme VODKA deposundan, resmi larp asla; Grafik'te depth_of_field/vignette/dark_edges/heat_haze (settings.ini'de varsa). Rampa'nın xinput yükleyicisi VODKA'ya yalnız mod kurulduysa. Paket::bin() (60 yol). get-runtimes.ps1 iki hatası Rampa tarafında aşıldı: `-File` ile virgüllü -Components reddediliyor (verilmiyor, varsayılan aynı), PATH'te iki curl.exe varsa çöküyor (PATH'ten fazlası çıkarılır). Kanıt: Rampa kodundan runtime kurulumu 17 sn, 6 bileşen doğrulandı; `vodka.exe run` (--execute'suz) Rampa ortamıyla oyunu bağladı, 0 missing, shader-replace 111 usable, Series S. Oyunun içine girilmedi (Yiğit dener). 164 test. VODKA deneme klasörü: ~\Downloads\VODKA-v0.4.6.
- **v0.6.36 (09.12 öğle):** DLSS 5 "Kaldır" hep "Erişim engellendi (os error 5)" veriyordu (Yiğit, oyun kapalı): kurucu bin'den çalışınca Windows bin\dxgi.dll'i (OptiScaler) ona yüklüyor, kurucu kendi açtığı dosyayı silemiyor. Elle doğrulandı: bin'den çalıştırınca hata, boş klasörden çalıştırınca 17 dosya temiz silindi (Yiğit'in Gimzzy V4'ünden kaldırıldı). Artık geçici boş klasörden çalışır; kurucu portun bin'ine değil %APPDATA%\Ramparaclar'a saklanır. Rapor > "Portları karşılaştır": port başına açık dünya ortalaması + düşük fps (dünya dilimlerinin en kötü %5'i; larp kare kare süre yazmaz, gerçek %1 low hesaplanamaz), İkisi/Series S/Series X, Son 5/Son oturum; düşük fps yeni oturumlarda ölçülür (oturumlar.tsv 11. sütun). Katalog +4: x3GPS (mods), Custom Radio Station, Open All Interiors, Modmee Character Editor (VISE eklentisi: VISE yoksa "önce VISE'i kur"); zip düzenleri gerçek zip'lerle test edildi, oyunda kurulup denenmedi. Kaynak kod artık her yayında lordon1a/rampa'ya gönderilir + etiketlenir, sürüme kaynak zip'i eklenir (yayinla.ps1 commit edilmemiş değişiklikte durur).
- **v0.6.35 (09.12):** Series X her portta gerçekten X: Rampa X'te `--console` vermiyordu; resmi larp 1.1.10/1.2.4-amd/1.2.6/1.3.0 ve dilih 1.2.4.2 o zaman F10 menüsünde son seçilen konsolu kullanır (larp-src run.rs `chosen_console`, `larp.exe run --help`: "Without it, the one chosen in the settings menu, else Series X") → oyuncu F10'da S seçtiyse Rampa'daki X etkisizdi. Gimzzy V4, KeyboardFix, dilih 1.2.4.3'te varsayılan zaten X. Artık her zaman `--console series-x|series-s` (dilih başlatıcısı da hep verir). 8 exe'nin yardımında iki değer de var. 155 test. Oyunda X ile denenmedi (bu PC'deki bütün loglar Series S).
- **v0.6.34 (09.12 öğle):** Modlar: başlık iki temada tek düzen (solda kategoriler, sağda kısa hedef klasör = tıkla aç, oto güncelle, liste/kart); yeni kart ızgarası (Steam kitaplığı mantığı, kendi görünümümüz: 4 sütun, kapak + üstüne gelince açıklama, durum satırı, tek düğme; rampa.ini `mod_kart`, test RAMPA_TEST_MOD_KART=1). Ayarlar 2×2 eşit kart (Görünüm|Arka planda, Dil 3 sütun|Hakkında). Rapor sağ kartı 36 px aşağıda başlıyordu (iç `ust` özelliği sayfanınkini gölgeliyordu) → hizalı, alt kenarlar eşit. Sistem sol kartı sağ sütunla aynı alt kenara. Sade yan menüye Discord düğmesi; Gün batımı Discord hapı yazılı ve parlak.
  dilih karelenmesi (zeminde 16×16 siyah kare): dilih'in kendi #180 notu, lamba/yumuşak gölge Low üstünde. Bizden de vardı: Rampa'nın Dengeli/Kalite/Ultra hazır ayarları shadow_soft_shadows/rt_local_shadows'u medium+ yazıyordu (Yiğit'in klasik-oncesi yedeğinde soft=medium). Artık dilih'te hazır ayar bunları Low'da, güneşi Medium'da tutar; Grafik'te uyarı + Düzelt (yalnız basınca yazar). Yiğit'in şu anki rt_local_shadows=medium'u F10/dilih başlatıcısında seçilmiş (Custom), oyun açıkken dosyayı geri yazdı.
  FG gölgelenmesi: Grafik'e "FG: dilated / jittered motion" (LARP_SLFG_DILATED/JITTERED; Gimzzy V3+, dilih, larp 1.2.6 exe'si okur, 1.3.0'da yok → yalnız exe'de iz varsa görünür). Varsayılan: değişken verilmez.
- **v0.6.33 (09.12 sabah, yayınlandı 10:15):** dilih ön derlemesi artık dilih başlatıcısının PrepareForm'u gibi ayrı pencerede (`ui/hazirlik.slint` HazirlikPencere: aşama, sayı, %, çubuk, kalan, İptal et ve oyna, ✕ = iptal; ~3 sn'de dönen kontrolde görünmez: 1,5 sn sonra ya da list dışı ilk ilerlemede açılır; Rampa'nın ortasında, sürüklenir). Oyna'daki panel yalnız oyun içi ilk derleme için. Test: RAMPA_TEST_HAZIRLIK=1.
  **v0.6.33 (09.12 sabah):** Yiğit "dilih'te shader beklemesi yapmıyor": sebep klasörün resmi larp exe'siyle ezilmiş olması (precompile yok → Rampa adımı atlıyordu) ve onarımın "oyun kapanınca"ya kalması (08:53 Oyna bozuk exe ile açıldı). Düzeltme: bozuk dilih'te Oyna önce onarır, oyunu açmaz; precompile tanıma dilih'in println metnini de kabul eder. Resmi larp ve Gimzzy exe'lerinde precompile komutu yok (Gimzzy oyun içinde menüde bekletir, LARP_WARM).
- **v0.6.32 (09.12 gece) — yayınlandı, sha256 doğrulandı:**
  - **dilih senkronu** (Opus denetimi `DILIH_DESTEK.md` sonrası; her bulgu kodda doğrulandı):
    - Klasik/optimize/ayar kodu dilih başlatıcısının settings.ini anahtarlarını (`grafik::DILIH_BASLATICI`, 29 anahtar)
      silmez (`grafik::Taban`); önceden siliyordu, dilih Play'de geri yazıyordu (gidip gelme).
    - HelixSR kuruluysa `LARP_MFG_UNLOCKER=0` (dilih'in `bin\mfg\winmm.dll`'i ile birlikte yüklenmez).
    - MFG kartı dilih'in kendi `bin\mfg\winmm.dll`'ini (v1.7.3) "paketin" sayar: ikinci kopya kurdurmaz, silmez.
    - launcher.ini `priority` (above/high) oyuna uygulanır (`baslat::oncelik_bayragi`); ön derleme Normal'de kalır.
    - Ekran modu Rampa'da seçilmediyse dilih varsayılanı `LARP_DISPLAY_MODE=borderless` (launcher `window=window` değilse).
    - `tuslar` DLL: `RAMPA_TUSLAR` yoksa (dilih kendi başlatıcısı) tuş simgesi kancası açılmaz; `precompile`, `nvprofile`,
      `pads` yardımcı komut.
    - Genel mod kurulumu paketin aynı adlı dosyasını ezmeden önce `<ad>.rampa-yedek` yapar, kaldırınca geri koyar.
  - **Ön derleme takılması** (Discord 09.12: "25.985 / 25.985"te bekliyor): stderr her durumda okunur (log açılamazsa
    boru dolup kilitlenirdi); bekçi 90 sn hiç satır yoksa ya da 180 sn sayı ilerlemezse süreci durdurur ve oyunu açar
    (larp ~0,5 sn'de bir satır basar; Yiğit'te shader ~70 sn, pipeline 83.799 adet ~25 dk). %100'de "bir dakikadan az
    kaldı" yerine "son shader'lar bitiyor, sonra pipeline'lar". Kanıtsız: oyuncudaki takılmanın kök sebebi (logu yok).
  - **Görünüm herkesin önünde:** Gün batımı üst şeridinde "Görünüm" düğmesi (güncelleme hapı varken yalnız simge),
    Sade yan menüsünde "Görünüm · değiştir". İlk açılışta / güncellemeden sonra bir kez "Rampa'yı nasıl görmek istersin?"
    penceresi (iki önizleme, `ui/img/onizleme_*.png`), seçim `rampa.ini gorunum_secildi = 1`. Test: `RAMPA_TEST_GORUNUM_SOR=1`.
    Pencere açıkken Sade Oyna gölgesi kapalı (yazılım çizici karartmanın üstünde beyaz çerçeve bırakıyordu).
  - **KRİTİK (09.12 02:00, Yiğit'in makinesinde görüldü):** v0.6.31 ve öncesi oto larp güncellemesi dilih'e resmi larp
    v1.3.0-rc.1 UPDATE'ini açtı (`larp-dilih-v1.2.4.2\bin\larp.exe` 01:46'da resmi exe, BUILD.txt "LarpCity v1.3.0-rc.1").
    Kök: `indir::surum_sayi("larp-dilih v1.2.4.2")` = 0 → her resmi sürüm "yeni". Düzeltme: dilih yalnız
    `RicerBoy/DropItLikeItsHot`'tan güncellenir (`gunc_denetle` dilih_l), `larp_guncelle` dilih'te `dilih_paket_indir`'e
    gider (yeni klasör, ayar/kayıt/mod taşınır), oto resmi güncelleme dilih'te yok; `Paket::dilih_bozuk` (BUILD.txt resmi)
    → Rampa kendisi onarır (bildirimle). `dilih_hazir_aday` da aynı sürüm ayrıştırma hatasıyla hiç eşleşmiyordu: düzeldi,
    bozuk klasör hazır sayılmaz. `larp_ata` dilih'i resmi sürüme sabitlemez.
  - **Streamline kartı** (Discord, Gimzzy son paket): paketin kendi `bin\streamline`'ı (rampa.txt yok) "PAKETLE GELDİ":
    güncelle/kaldır/aç-kapa yok, oto mod güncellemesi dokunmaz (`ModDurum::paketin`).
  - **larp v1.3.0-rc.1 uyumu** (Opus denetimi, exe metinleri + mods.rs diff): mod yükleme, alt komutlar, LARP_*, settings.ini
    anahtarları değişmedi; Rampa'nın modları ve Türkçe yama (bin\mods) çalışır. Yeni: ViceHook .asi'leri kendisi yükler.
  - **Rapor verisi:** present/fps satırları kaymadan eşlenir (larp önce present basar, ≤1 karede present yok); kayda ve
    karta yalnız açık dünya donması (çizim ≥1500, bu ve önceki pencerede derleme yok, sondaki <5 fps kapanış penceresi
    hariç; gerçek logda 3 donma → 0, en uzun 536 ms); menüde kalınan oturumda fps "—"; FG çarpanı logdaki gerçek değer
    ("so 2x"). dilih başlatıcısıyla oynanan oturumlar Rapor'a girmez (bilinçli, açık).
  - **Akış bütçesi:** değer MB gösterilir ("3500 MB · 8 GB kart"), seçilen konsolun kendi bütçesinin (S 3977 / X 6236 MB)
    üstü döngüde yok, eski değer "bu konsolda etkisiz" der; açıklama düzeltildi (yalnız düşürür, düşürmek bulanıklaştırır).
  - **dilih + XeSS:** XeMFG kartı dilih'te çalışır (dilih'in MFG Unlocker v1.7.3'ü `xemfgStandalone` tanıyor; kart
    MFGUnlocker.dll + RTXMFG-XeSS libs kurar, Rampa DLL yolunu verir); menü tuşu dilih'te Backspace, AMD'de de çalışır.
  - **İkinci tur (Opus bağımsız inceleme, hepsi doğrulanıp düzeltildi):** dilih'in kendi MFG kopyası HelixSR kurulumunu
    engelliyordu ve RTX 20/30'da DLSS 3x+ FG'yi "destekli" gösteriyordu → `mfg::dilih_kopyasi` / `mfg::etkin`
    (launcher.ini mfg_unlocker=on ise etkin); onarım hazır klasöre geçince "güncelle" hapı temizlenir; bozuk dilih'te
    yanıltıcı "sabit/oto kapalı" durumu yok; onarım oturumda bir kez (başarısızsa döngü yok), yarım açılan klasör
    silinir; ön derleme bekçisi öldürmeden 10 sn sonra boru kapanmasa da bitişi kendisi çağırır (Oyna kilitlenmez),
    eşikler 180 sn sessiz / 300 sn ilerlemesiz; önerilen mod +18 ve FG'yi önermez. Açık (küçük): kapatılan modun
    `.rampa-yedek`'i geri gelmez. dilih ekran modu yalnız borderless/window (launcher kaynağıyla doğrulandı).
  - **Bilinen:** Yiğit'in dilih klasörü bozuk; v0.6.32 açılınca onarım başlar. dilih'te `nvprofile` doğrulanamadı (exe
    ezildi; launcher kaynağı `nvprofile` diyor).
  - 152 test. Canlı dilih oyunuyla denenmedi (ön derleme 25 dk sürebilir).
- **v0.6.31 YAYINDA (09.12, Yiğit "Yayınla"):** yukarıdaki iki görünüm + Ayarlar + dilih ön derleme işi + TrueKeys düzeltmesi
  (Discord: "keeping the game's FidelityFX loader: Erişim engellendi (os error 5)"): kurulumdan önce
  amd_fidelityfx_loader_xbox(.dll/_original.dll/.pasif) + input_icons_truekeys.gfx salt okunur bayrağı kalkar; yine os error 5
  ise kilitleyen program adı (Restart Manager) ya da "Program Files/XboxGames'ten taşı, yönetici, antivirüs istisnası".
  Kanıtsız: oyuncuda sebebin salt okunur olduğu. 147/147 test. sha256 c55a0800…37e8, indirilenle aynı, Latest. Commit yok.
  Not: yayinla.ps1 `powershell -File ... -Taslak:$false` ile bool hatası verir, `2>&1` ile cargo stderr'i hata sayılır →
  PowerShell aracında `& araclar\yayinla.ps1 -Taslak:$false` yönlendirmesiz çalıştır.
- **Yeni Oyna tasarımı (09.12, taslak; yukarıdaki iş bunu kodladı):** Oyna'dan Sistem kontrolü kalkar →
  yerine "Son haberler" (hero'da "2 öneri · Sistem'de düzelt" hapı); larp paketi simetrik (etiket | değer | aynı genişlikte
  eylem; "Paket değiştir" üst şeritte zaten var, Önbelleği temizle Önbellek satırına); Son oturum küçük; "Önerilen mod" kutusu;
  alt sıra üç eşit kutu. Yeni kutu: köşeler 22/6/22/6, üst kenarda pembe→turuncu çizgi, başlık harf aralıksız cümle düzeni,
  Segoe UI Variable Display (SegUIVar.ttf kurulu; Slint'te adla yüklenip yüklenmediği denenmedi). İkinci tema "larp-dilih
  mantığı": yan menü + sağda meta değerler (Cascadia Mono), düz gri kartlar, segmentli seçiciler, Oyna sol altta, renk/logo
  bizim. Taslaklar: scratchpad `mockup\v3_synth.png`, `mockup\v4_sade.png`.
- **Alt ajan (09.12, Opus 5.5 medium, Yiğit istedi):** larp-dilih tam destek: Rampa'dan dilih açılınca dilih'in shader ön
  derlemesi (Preparing shaders) HER SEFER çalışsın, atlanmasın; Türkçe yama + modlar dilih düzeninde. Yalnız `src/*.rs` + po;
  arayüz bende. Rapor `DILIH_DESTEK.md`. BİTTİ (diff'e baktım): her Oyna'da `larp.exe precompile --progress [--if-needed]`
  (dilih'in kendi adımı), ilerleme Oyna'daki shader panelinde, "İptal et ve oyna" tek çıkış; dilih launcher.ini ortamı,
  `nvprofile` adı, controls.ini bölümlü yazım, DelusionFix dilih'e kurulmaz. Canlı oyunla denenmedi. Açık: Rampa'nın
  xinput1_4.dll yükleyicisi precompile sürecine de mod DLL'i yüklüyor (`tuslar\src\worker.rs`), dilih öncelik ayarı.

## Optimizasyon listesi — tek tek karar (08.12, Yiğit; kodlanmadı, kararlar bitince tek sürüm)
- **M1 Shader heap (güncel, 08.12 kontrolü):** Rampa kendiliğinden yazmaz (bugün de yazmıyor: yalnız "Ayarla" / "Tek tıkla optimize" tıklanınca). Düğme opsiyonel kalır.
  - Gerçek: resmi larp bu ayarı hiç yapmaz; sürücü 512 MB'ta kalır, larp açılışta "en az 1024" diye uyarır (`larp-src/apps/larp/src/advisor.rs`) ve belgesi 512 MB'ı yükleme sonrası `0x887A0005` çökmesiyle bağlar (README, docs/faq.md). Yani larp'ta "dokunma" = çökmeye açık. Gimzzy ise ilk açılışta sorup 1 GB yapar (`bin\nvidia-profile.ps1`, profil `cnf`).
  - Yapılacak: resmi larp'ta düğme larp'ın kendi önerisini sunar: 8 GB ve altı kart → 1024, üstü → 2048 (`larp.exe nv-profile --mb N`); kullanıcı ikisinden birini seçebilir. Gimzzy'de Gimzzy'nin kendi betiği (1 GB) çalışır, değiştirilmez.
  - Küçük hata: `optimize` heap'te herhangi bir değer görünce "zaten 1024 MB" diyor (2048'de yanlış metin); gerçek değeri yazacak.
- **M2 ReBAR:** Sistem Kontrolü'ne bilgi/uyarı satırı (nvidia-smi BAR1 ≤256 MiB = kapalı, "BIOS'tan açılabilir"). MUX/dGPU uyarı metnine "HDMI veya laptop MUX Switch (dGPU)" notu. Yiğit'te ikisi açık (BAR1 8192 MiB).
- **GENEL İLKE (Yiğit):** larp ve Gimzzy'nin kendi ayarlarına müdahale yok; ikisinde de tam stabil. Bizim eklediklerimiz opsiyonel, varsayılan kapalı, tek tıkla geri alınır.
- **M3 NVIDIA sürücü profili (güncel, 08.12 kontrolü):** opsiyonel düğme, yalnız **Güç yönetimi = Maksimum performans** (larp.exe'nin profiline; oyuna özel, küçük ama gerçek).
  - **CUDA P2 off çıkarıldı:** yalnız CUDA programlarını etkiler; larp D3D12, büyük ihtimalle oyunda hiçbir şey değiştirmez.
  - **Shader cache sınırsız beklemede:** NVIDIA'da genel (tüm oyunlar) ayar olabilir; öyleyse oyun profiline yazmak etkisiz, genele yazmak diğer oyunlara müdahale. Yiğit'in makinesinde DRS'den okunup doğrulanmadan eklenmez.
  - Profil: larp.exe hangi profildeyse ona yazılır (Gimzzy `cnf`, resmi larp `Larp (shader heap)`); yeni profil açılmaz, shader heap değerine dokunulmaz/silinmez. "Varsayılana döndür" yalnız kendi yazdığını eski değerine döndürür (eski değer yedeklenir).
  - Kazanç sayısı söylenmez; Yiğit'te ölçülmedi.
- **M4 Arka plan kaydı:** Sistem Kontrolü'nde "Arka plan kaydı: Açık" satırı + opsiyonel Kapat/geri aç (HKCU, yönetici gerekmez). Game Bar paneline ve Oyun Modu'na dokunulmaz (Oyun Modu açık kalmalı).
- **M5 NVIDIA Overlay:** yalnız bilgi satırı, düğme yok ("NVIDIA overlay açık · Anında Tekrar açıksa NVIDIA App'ten kapat"); NVIDIA Overlay.exe çalışıyorsa görünür.
- **M6 Bellek bütünlüğü (VBS/HVCI):** yalnız bilgi satırı ("Açık · kapatmak biraz CPU kazandırabilir, güvenliği azaltır") + Windows Güvenliği çekirdek yalıtımı sayfasını açan düğme. Rampa kendisi kapatmaz.
- Liste bitti (M1–M6, M1 ve M3 08.12'de koda karşı kontrol edilip güncellendi). Kodlamaya geçmek için Yiğit'in "başla"sı bekleniyor. Sürüm numarası **v0.6.20** olacak (v0.6.15–v0.6.16 Klasik düzeltmesine, v0.6.17 Türkçe yama/OptiScaler düzeltmesine, v0.6.18 XeMFG menü tuşu + TR yama/OptiScaler taşımasına, v0.6.19 ayar dosyası izin hatasına gitti). Rampa'yı aynı anda tek oturum kodlar.

## v0.6.29 (08.12) — DLSS 5 kaldırma hatayı gizlemez + OptiScaler kalıntısını söyler (Discord `Türkmenn`: "dlss5 modunu kaldırdım, fps 20→3, düzelmedi")
- Belirti: DLSS 5 modu kurulunca 20 fps → 3 fps; kaldırdıktan sonra düzelmedi; OptiScaler'ın Insert/numpad paneli (v0.9.x) hâlâ açılıyor, yani OptiScaler oyuna hâlâ yükleniyor.
- Bulgu (`src/modlar.rs` `kaldir`, dlss5 bloğu): `dlss5oneclick.exe --remove-all` sonucu yok sayılıyordu (`let _ = cmd.output()`), sonra kurucu ve iz siliniyor, "kaldırıldı" deniyordu. DLSS5oneclick README'sine göre oyun dosyayı açık tutuyorsa Remove hata verip kendi kaydını saklar ve tekrar çalıştırınca temizler; Rampa kurucuyu silince tekrar denemek de imkânsızdı. `--remove-all` bayrağı gerçek (DLSS5oneclick `src/main.rs`).
- Düzeltme: kurucunun çıkış kodu/hata satırı okunur; başarısızsa Err döner, kurucu ve iz KORUNUR ("oyunu kapatıp tekrar Kaldır'a bas; mod yerinde"). Kaldırma bittikten sonra bin'de hâlâ OptiScaler DLL'i varsa (başka adla bile) "DLSS 5 kaldırıldı ama OptiScaler hâlâ yüklü… OptiScaler kartından Kaldır" der. `OptiScaler.ini` tek başına kalıntı sayılmaz (DLSS5oneclick onu bilerek bırakır; DLL yoksa zararsız).
- Doğrulama: `cargo test --profile hizli` → 132/132 (yeni: `dlss5_kaldirma_hatayi_gizlemez_ve_optiscaler_kalintisini_soyler`).
- **Kanıtsız**: Türkmenn'in makinesinde sebebin bu olduğu (en tutarlı açıklama; onun `bin` klasör listesi ve Rampa'nın yeni mesajı kesinleştirir). 3 fps'in sebebi: DLSS5oneclick README'sine göre DLSS 5 çatalı RTX 50'yi hedefler; RTX 30/40'ta "denenmemiş". Oyunda denenmedi.

## v0.6.28 (08.12) — larp-dilih tek tık kurulum + NVIDIA Streamline SDK (FG Fix) + Kayıtlar içi uyarı + eziogg AMD uyarısı
- **`larp-dilih` (`RicerBoy/DropItLikeItsHot`) tek tık kurulum (`src/larp.rs`, `src/larp_indir.rs`, `src/bul.rs`, `src/main.rs`, `ui/app.slint`)**: Kurulum ve Paket değiştir pencerelerine 5. fork kartı olarak eklendi; SHA-256 doğrulamalı indirir, tek kök klasörü soyarak açar, oyun/ayar/eklenti taşır ve `larp-dilih vX.Y.Z` olarak tanır.
- **`NVIDIA Streamline SDK (FG Fix)` tek tık mod kartı (`src/modlar.rs`, `src/baslat.rs`)**: `larp`'ta DLSS Frame Generation açılınca görüntünün saf FPS'te kalmasını çözmek için `NVIDIA-RTX/Streamline` resmi sürümünden 5 DLL'i `bin\streamline\` içine tek tıkla kurar, aç/kapa/kaldır destekler ve kuruluysa `LARP_FG_BACKEND=streamline` geçirir.
- **`XeMFG + OptiScaler (eziogg)` kart uyarısı**: AMD kartlarda shader sonrası çökme yaşanabildiği için NVIDIA RTX 20/30/40/50 uyarısı eklendi (AMD için standart OptiScaler / HelixSR FG yönlendirmesi).
- **Kayıtlar penceresi içi durum satırı (`ui/app.slint`, `src/main.rs`)**: Oyun açıkken `Şimdi yedekle` tıklandığında arka planda gizli kalan uyarı artık doğrudan Kayıtlar penceresinin içinde görünür.
- **Doğrulama**: `cargo test` → 131/131 geçti.

## v0.6.27 (08.12) — "Sanal bellek → Ayarla" UAC düzeltmesi + DLSS 5 "%96 takılma" bilgilendirmesi
- **`src/main.rs` (`id == "sanal"`)**: `SystemPropertiesPerformance.exe` yönetici manifesti istediği için düz `Command::new(...).spawn()` Windows'ta `740 (ERROR_ELEVATION_REQUIRED)` ile sessizce düşüyordu. Artık gizli PowerShell üzerinden `Start-Process 'SystemPropertiesPerformance.exe' -Verb RunAs` ile UAC penceresi açılıp Performans Seçenekleri başlatılır.
- **DLSS 5 kurulum aşaması (`src/main.rs`, `src/modlar.rs`)**: `dlss5oneclick.exe` (17 MB) indikten sonra arka planda ~200 MB DLSS 5 modeli + OptiScaler indirirken çubuk `%96`'da donmuş gibi görünüyordu; artık `Stdio::null()` ile başsız çalışır ve `"DLSS 5 modeli (~200 MB) ve OptiScaler indiriliyor (1–3 dk sürebilir, Rampa'yı kapatma)…"` mesajını gösterir.
- **Doğrulama**: `cargo test --profile hizli` → 129/129 geçti.

## v0.6.26 (08.12) — DLSS 5 Neural Rendering tam tek tık (`faisalkindi/DLSS5oneclick` CLI)
- **Modlar Merkezi (`src/modlar.rs`)**: `dlss5` kartı `faisalkindi/DLSS5oneclick` (`dlss5oneclick.exe`, açık kaynak Rust) üzerine geçirildi.
  - Kurulumda başsız CLI (`dlss5oneclick.exe <bin\larp.exe> --engine=opti --api=dx12`) ile OptiScaler + `nvngx_dlssnr.dll` modelini kullanıcıya elle dosya aratmadan tek tıkta kendisi indirip kurar; kaldırmada `--remove-all` ile tertemiz söker.
- **Doğrulama**: `cargo test --profile hizli` → 129/129 geçti (`dlss5_oneclick_varlik_ve_cakisma` dahil).

## v0.6.25 (08.12) — `DLSS 5 Neural Rendering (OptiScaler F5)` deneysel mod kartı
- **Modlar Merkezi → Kare Üretimi (`src/modlar.rs`, `src/main.rs`)**:
  - `janblade/OptiScaler-F5-DLSSNR-Multipass` (`v0.1.42-Optiscaler-F5.zip`, SHA-256 doğrulamalı) deneysel kart olarak eklendi (`dxgi.dll`, `nvngx.dll_dlssnr.dll`, `f5low.dll`, `OptiScaler/nr_kernels/`, `OptiScaler.ini` güvenli `larp` yamasıyla; `D3D12_OptiScaler/` atlanır).
  - Telif gereği `nvngx_dlssnr.dll` dahil değildir (kullanıcı kendi dosyasını `bin\`'e koyar); 12–16 GB+ VRAM uyarısı ve `dxgi.dll` çakışma koruması eklendi.
- **Doğrulama**: `cargo test --profile hizli` → 129/129 geçti (`dlss5_optiscaler_f5_varlik_kur_ve_kaldir` dahil).

## v0.6.24 (08.12) — `XeMFG + OptiScaler (eziogg)` ayrı mod kartı (120 FPS hazır ayarlı XeFG)
- **Modlar Merkezi → Kare Üretimi (`src/modlar.rs`, `src/main.rs`)**:
  - `eziogg/XeMFG-on-larp` (`bin.7z`, SHA-256 doğrulamalı) ayrı tek tık mod olarak eklendi (`Insert` OptiScaler, `F8` MFG Unlocker; `FGInput=Upscaler`, `FGOutput=XeFG`, `InterpolationCount=5`, `reflexFrameLimitFps=120`).
  - `v0.6.21` ile Türkçe yama `bin\mods\gta6-tr-yama.dll` altında olduğu için `eziogg`'un `bin\winmm.dll`'i Türkçe yamayla çakışmaz; OptiScaler / XeSS MFG Unlocker / Menyoo DX12 / HelixSR FG ile çakışma koruması var.
- **Doğrulama**: `cargo test --profile hizli` → 128/128 geçti (`eziogg_xemfg_kur_ac_kapa_cakisma_ve_kaldir` dahil).

## v0.6.23 (08.12) — Otomatik mod güncelleme (`oto_mod_gunc`) + "Tümünü güncelle" düğmesi
- **Otomatik mod güncelleme (`src/ayar.rs`, `src/modlar.rs`, `src/main.rs`, `ui/modlar.slint`, `ui/app.slint`)**:
  - `rampa.ini` içine `oto_mod_gunc = 1|0` (varsayılan açık) ve Modlar Merkezi üst çubuğuna **`Oto güncelle: Açık / Kapalı`** anahtarı ile **`Tümünü güncelle (N)`** düğmesi eklendi.
  - Rampa açılışta (oyun kapalıyken) kurulu ve aktif topluluk modlarının GitHub son sürümlerini denetler; `modlar::oto_guncellenir_mi` ile yalnızca daha yeni sürümü olan, çakışmasız ve pasif olmayan modları SHA-256 doğrulamalı + atomik geçici klasörle otomatik günceller (kullanıcı `.ini` ayarları korunur, bozuk/uyumsuz zip mevcut kuruluma dokunmaz; `larp.exe` değiştiren `DelusionFix` yalnız kullanıcı isteğiyle güncellenir).
  - Tüm 12 modun güncel sürümleri (`Kerosene v0.9.2-alpha`, `Protagonist Swap alpha-2.0`, `Menyoo DX12 v3.3.5`, `VISE v0.3.1`, `OptiScaler v0.9.5`, `DelusionFix v1.7.2`, `WorldSmith v2026.12.06`, `TrueKeys v0.1.6`, `MFG-Unlocker v1.7.3` + `XeSS v3.0.2`, `Türkçe Yama v1.0.1`, `HelixSR v3.4.1`) doğrulandı.
- **Doğrulama**: `cargo test --profile hizli` → 127/127 geçti (`oto_mod_guncelleme_kurallari` dahil).

## v0.6.22 (08.12) — Klasik tüm ayarları (ek başlatma seçenekleri dahil) sıfırlar + Düzelt tek tıkta tüm uyumsuzlukları çözer
- **`klasik_uygula` (`src/main.rs`)**: Klasik artık yalnızca `settings.ini` ve Gimzzy `options.ini`'yi değil, Rampa'nın ek başlatma seçeneklerini (`dd.ayar.ek`: çözünürlük, ekran modu, HDR, akış bütçesi, shader bekleme vb.) de temizleyip kaydeder ve iki ayar bölümünü birden tazeler.
- **`grafik::tutarlilik_fg` & `grafik_duzelt` (`src/grafik.rs`, `src/main.rs`)**: Çoklu kare üretimi kontrolündeki erken `return v;` kaldırıldı (ör. AMD'de hem `frame_generator` hem `upscaler = dlss` tek tıkta birlikte düzeltilir); oyun açıkken uyarı verir ve yazma hatası olursa sessizce yutmaz.
- **Doğrulama**: `cargo test --profile hizli` → 126/126 geçti (çoklu uyumsuzluk tek tık testi dahil).

## v0.6.21 (08.12) — Türkçe Yama + XeMFG / RTX 40-50 / OptiScaler sıfır çakışma (`bin\mods\gta6-tr-yama.dll`)
- **Türkçe Yama artık resmi `larp` / `larp-amd` / `SAS-CNF`'de `bin\mods\gta6-tr-yama.dll` + `bin\mods\tr_yama\` olarak kurulur (`src/yama.rs`, `src/main.rs`, `src/modlar.rs`)**:
  - `emretascii/gta6-tr-yama` kaynağı (`src/lib.rs`, `src/hook.rs`) doğrulandı: `DllMain` ad olarak `winmm.dll` istemez, `LdrRegisterDllNotification` ile bağlanır ve `tr_yama\`'yı kendi DLL klasöründe (`GetModuleFileNameW`) arar.
  - Resmi `larp` (`apps/larp/src/mods.rs` `load_mods`) `bin\mods\*.dll` dosyalarını XeMFG açıkken de yükler; `bin\winmm.dll` hiç kullanılmadığı için XeMFG, RTX 40/50 yerleşik açıcı ve OptiScaler ile sıfır çakışma olur (ekstra port/fork seçimi gerekmez).
  - Mevcut kullanıcıların `bin\winmm.dll` + `bin\tr_yama\` kurulumu `yama::mods_a_tasi` ile oyun açılışında / Türkçe sekmesinde otomatik taşınır (ayarlar korunur; Gimzzy `bin\winmm.dll` düzenini korur).
- **Doğrulama**: `cargo test --profile hizli` → 126/126 geçti (`mods_klasorune_kurulur_eski_kurulum_tasinir_ve_kaldirilir` dahil).

## v0.6.20 (08.12) — AMD/GTX için HelixSR FG + TrueKeys v0.1.6 zip kurulumu
- **AMD / Intel / GTX için HelixSR FG (`src/helix.rs`, `src/grafik.rs`, `src/main.rs`, `ui/modlar.slint`)**:
  - `helix_uygun` artık yalnız RTX 40/50'yi ayırır; AMD Radeon (RX 9070 XT vb.), Intel ve GTX kartlarda kurulum açıldı.
  - AMD/RTX dışı kartta `OptiScaler.ini`'ye `Spoofing/Dxgi=true` ve `fakenvapi/UseFakenvapi=true` yazılır; `helix_ac` ölçekleyiciyi `fsr`, kare üretimini `dlss` 3x yapar.
  - `grafik::tutarlilik_fg` AMD + HelixSR FG kuruluysa `upscaler=fsr` + `frame_generator=dlss` (2x-6x) kombinasyonunu uyumlu sayar (MVFG/FSR'a geri çekmez).
- **TrueKeys v0.1.6 zip kurulumu (`src/modlar.rs`)**:
  - `v0.1.6` sürümünde `truekeys-installer.exe` artık `truekeys.dll`'i gömmüyor, ikisi `truekeys-0.1.6-windows.zip` içinde geliyor.
  - `varlik` önce `truekeys-*-windows.zip` seçer (eski sürümlerde `.exe` yedeği korunur); `kur` zip'i geçici klasöre açıp kurucuyu `truekeys.dll` yanından çalıştırır ve geçici klasörü temizler.
- **Doğrulama**: `cargo test --profile hizli` → 125/125 geçti (AMD HelixSR `OptiScaler.ini` + `tutarlilik_fg` + `truekeys_v016_zip_secilir_ve_acilir` dahil).

## v0.6.19 (08.12) — Ayar yazarken "Erişim engellendi (os error 5)" (Discord ekran görüntüsü, Gimzzy ayar sayfası)
- Belirti: Gimzzy ayar sayfasında Ölçekleyici/Kare üretimi değişince üstte "Yazılamadı: Erişim engellendi. (os error 5)".
- Sebep (olası, kanıtsız): `settings.ini` / `options.ini` salt okunur geliyor (torrent/zip; v0.6.12'de `packs.rpf` ile aynı sınıf). Rampa düz `fs::write` yapıyordu. Oyuncunun dosya özelliklerine bakılmadı; klasör korumalı (Kontrollü klasör erişimi) ya da başka kullanıcıya ait olabilir.
- Düzeltme (`src/grafik.rs` `guvenli_yaz`, `src/baslat.rs` `secenek_yaz`): izin hatasında salt okunur bayrağı kaldırır, 4×250 ms yeniden dener; yine olmazsa gerçek nedeni söyler (dosya kullanımda → oyunu kapat; izin yok → Kontrollü klasör erişimi / yönetici). `grafik::yaz`, yedek (`.rampa-yedek`, `.klasik-oncesi`) ve Gimzzy `options.ini` yazımı bunu kullanır.
- Doğrulama: `cargo test --profile hizli` → 124/124 (yeni: `salt_okunur_ayar_dosyasi_yazilir`). Oyuncunun makinesinde denenmedi.

## v0.6.18 (08.12) — XeMFG menü tuşu End + OptiScaler çakışması + Türkçe yama OptiScaler'ı kendisi taşır (Discord `tt`, `TheShadyBabyTR`)
- **XeMFG menüsü açılmıyordu (`src/modlar.rs`, `src/baslat.rs`, `src/main.rs`)**:
  - Kök sebep 1: Rampa `RTX40MFG-UI.ini`'ye `ToggleKey=118` (F7) yazıyordu; F7 larp'ın birinci şahıs tuşu (larp-src `gameinput.rs:385`). MFG Unlocker'ın kendi tuşu Backspace (release notu, `docs/menu.md`), Rampa'nın yazdığı F7 onu eziyordu.
  - Kök sebep 2 (asıl): OptiScaler süreçteyse XeMFG standalone kapanır ve menüsü açılmaz (MFG-Unlocker `d3d12_host.cpp`, `optiscaler_host.h`, `docs/optiscaler.md`); kare üretimi OptiScaler'ın Insert menüsüne geçer.
  - Düzeltme: resmi larp'ta yeni kurulum ve açılışta eski F7 → **End** (`XEMFG_MENU_TUSU = 35`; oyuncunun seçtiği başka tuş korunur). Gimzzy'de Gimzzy'nin kendi seçimi F7 kalır (kural: Gimzzy ayarına müdahale yok). XeMFG ↔ OptiScaler: biri devredeyken öbürü kurulamaz, ikisi kuruluysa kartta kırmızı uyarı. Kart metni ve tuş etiketi gerçeğe göre yeniden yazıldı; v0.6.14'ün "Türkçe Yama ile uyumlu" iddiası yanlıştı (aşağıda).
- **Türkçe yama + OptiScaler (`src/yama.rs`)**:
  - Bulgu: Rampa winmm.dll'in sahibini içerikten değil `OptiScaler.ini`'nin durmasından anlıyordu; elle konmuş/güncellenmiş yamanın kendi winmm.dll'i "OptiScaler'ın" sanılıp "adını dxgi.dll yap" deniyordu (yamanın DLL'i dxgi.dll adıyla hiç yüklenmez).
  - Artık dosya içerikten tanınır (`tr_yama_dll_mi`, `optiscaler_dll_mi`); winmm.dll OptiScaler ve dxgi.dll boşsa Rampa zip'i doğruladıktan sonra OptiScaler'ı kendisi `dxgi.dll` adına taşıyıp yamayı kurar ve bunu söyler (zip bozuksa OptiScaler'a dokunulmaz); dxgi.dll başka bir modunsa hiçbir dosyaya dokunmadan ne yapılacağını söyler. Kaldır elle güncellenmiş yamayı da siler.
  - larp'ta XeMFG açıkken larp `bin\winmm.dll`'i hiç yüklemez (larp-src `mods.rs` `load_winmm`: `if mfg::external_loaded() { return; }`); Türkçe sayfası bu durumda "yama devreye girmez, MFG Unlocker'ı kapat" uyarısı gösterir.
- **Doğrulama**: `cargo test --profile hizli` → 123/123 (yeni: `xemfg_menu_tusu_end_ve_optiscaler_cakismasi`, `elle_optiscaler_winmm_dxgi_yapilip_yama_kurulur`, `optiscaler_tasinamazsa_dokunulmaz`, `elle_kurulmus_yama_optiscaler_sanilmaz`). Oyunda denenmedi.
- **Kanıtsız**: TheShadyBabyTR'nin tam adım sırası (en tutarlı açıklama yukarıdaki; kesinleştirmek için `tr_yama.log` + larp penceresindeki `winmm.dll:` satırı); End'in larp içinde MFG menüsünü gerçekten açtığı oyunda denenmedi; OptiScaler dxgi.dll iken yamanın yüklendiği oyunda doğrulanmadı.
- **Bilinen, düzeltilmedi**: Gimzzy'de MFG menüsü de F7 (birinci şahıs çakışması), karar Yiğit'te. RTX 40/50'de Rampa'nın yerleşik açıcı dalı çalışırken TR yama kuruluysa larp `winmm.dll`'i dış MFG sanıp kendi RTX 40/50 kilit açıcısını kapatır.

## v0.6.17 (08.12) — Türkçe yama: başka modun winmm.dll'i (OptiScaler) korunur (Discord `TheShadyBabyTR`)
- Sorun: OptiScaler elle `bin\winmm.dll` olarak kurulunca yamanın dosyasını eziyor. Rampa işarete bakıp yamayı hâlâ "kurulu" sanıyordu; yeniden kur OptiScaler'ın üstüne yazıyordu, kaldır "winmm.dll değişmiş" deyip hiçbir şey yapmıyordu.
- Artık: işaretteki SHA-256 ile winmm.dll uyuşmazsa dosya yabancı sayılır. Yama "kurulu değil" görünür, kurma OptiScaler'ı ezmez ve ne yapılacağını söyler (OptiScaler'ı Modlar'dan kur — dxgi.dll olarak girer — ya da winmm.dll'in adını dxgi.dll yap). Kaldır `tr_yama\`'yı siler, OptiScaler'ın winmm.dll'ine dokunmaz; bu durumda da "Yamayı kaldır" düğmesi görünür.
- İşarette 64 haneli özet yoksa karşılaştırma yapılmaz (eski/elle işaret yabancı sayılmaz).
- 119/119 test (yeni: `optiscaler_winmm_ustune_yazarsa_ezilmez_silinmez`).

## v0.6.16 (08.12) — Klasik = paket kutudan çıktığı gibi (Gimzzy ve larp)
- **Yiğit'in kuralı (08.12):** Klasik'e basınca paketin asıl geldiği hali; hiçbir ayara dokunulmuş olmayacak (Rampa'nın hazır ayarları ayrı). v0.6.15'in anahtar listesi yaklaşımı yetmedi: V4 öncesinden taşınan dosyada Gimzzy'nin görüntü seçimleri ve kişisel ayarlar eski kalıyordu.
- **`grafik::klasik_yaz(dosya, gimzzy_v4)`**: dosyadaki HER anahtar paketin taze değerine: resmi larp'ta hepsi `default` (larp-src `settings/file.rs`: `{} = default`), Gimzzy V4'te Gimzzy'nin `GIMZZY` listesi (15 anahtar, V4.0.4 birebir: FG 2x, reflex on, RT full, fullscreen on, motion blur off, key_icons playstation …) + gerisi `default`. Yorumlar/sıra kalır; önceki dosya her basışta `settings.ini.klasik-oncesi`. Dosya yoksa dokunulmaz (oyun tazeyi kendi yazar).
- **`klasik_mi`**: her satır taze değerinde mi; yalnız Rampa'nın açılışta kendisi yazdığı `key_icons`/`keyboard_prompts` (TrueKeys) sayılmaz.
- **Gimzzy options.ini** Klasik'te stok değerlerine: frame_rate 60, stream_budget/recording_threads default, shader_wait full, ray_tracing full, graphics default, detailed_log off (keyboard giriş ayarına bağlı, dokunulmaz).
- Sistemi hazırla ve ayar kodu tabanı da aynı sıfırlamayı kullanır (Sistemi hazırla ardından eskisi gibi çakışan ayar düzeltmesini uygular).
- **Kanıt**: Yiğit'in gerçek settings.ini'sine Klasik → Gimzzy'nin taze dosyasıyla ortak 100+ anahtarda 0 fark (tazedeki fazla anahtarlar V4'ün yeni, hepsi default). Taze Gimzzy dosyası Klasik sayılıyor. `cargo test --profile hizli` → 118/118.

## v0.6.15 (08.12) — Gimzzy V4'te Klasik = Gimzzy'nin kendi ayarları
- **Klasik, Gimzzy V4 paketinde FG'yi ve Reflex'i kapatıyordu (`src/grafik.rs`, `src/main.rs`)**:
  - Kök sebep: Gimzzy V4 yeni `settings.ini`'yi kendi F10 seçimleriyle başlatır (Gimzzy kaynağı `crates/larp-hle/src/settings/file.rs` `GIMZZY`: `frame_generation = 2x`, `reflex = on`, `rt_dynamic_shadows = off` …). Rampa Klasik bu üç anahtarı `default` yapıyordu → Gimzzy'de kare üretimi ve Reflex kapanıyor, RT hareketli gölgeler açılıyordu; "oyunun kendi ayarı" değildi (08.12 Yiğit: Rampa'dan açılan oyun, bench'teki Gimzzy taze ayarıyla aynı değildi).
  - Düzeltme: `klasik_degerleri(gimzzy_v4)` / `klasik_mi(dosya, gimzzy_v4)`; Gimzzy V4 paketinde bu üç anahtar Gimzzy'nin değerine yazılır, resmi larp'ta eskisi gibi `default`. Taze Gimzzy dosyası Klasik sayılır. Paylaşım kodunun temiz tabanı da aynı (`ayar_kodu_uygula(.., gimzzy_v4)`).
- **Doğrulama**: `cargo test --profile hizli` → 117/117 (`gimzzy_klasik_gimzzynin_kendi_secimleri` dahil).

## v0.6.14 (08.12) — XeSS MFG Unlocker (2x–6x) tek tık kurulum (AMD + NVIDIA + Intel)
- **XeSS MFG Unlocker (2x–6x) Modlar Merkezi'ne eklendi (`src/modlar.rs`, `src/baslat.rs`, `src/main.rs`, `ui/modlar.slint`, `ui/img/mod_xemfg.png`)**:
  - Resmi `dashdogy/MFG-Unlocker` (`v1.7.3`) + resmi Intel `intel/xess` (`v3.0.2`, `XeSS_SDK_3.0.2.zip`) sürümlerinden SHA-256 doğrulamalı olarak `MFGUnlocker.dll` ile `libxess_fg.dll` + `libxell.dll` dosyalarını `RTXMFG-XeSS\` (`bin\mfg\RTXMFG-XeSS` ve `bin\RTXMFG-XeSS`) içine tek tıkla kurar.
  - `dxgi.dll` kullanmaz (Menyoo DX12, SAS-CNF, Türkçe Yama ve TrueKeys ile çakışmaz; HelixSR FG ile çakışma denetimi var). Gimzzy gibi kendi `MFGUnlocker.dll`'ini taşıyan paketlerde yabancı DLL korunur ve kaldırınca silinmez.
  - **AMD / Intel / NVIDIA tam uyumu (`src/baslat.rs`)**: `modlar::xemfg_aktif(&bin)` aktifken `LARP_MFG_UNLOCKER=1`, `LARP_MFG_UNLOCKER_DLL` ve `LARP_FG_BACKEND` (`streamline` veya Streamline yoksa `ngx`) geçilir — böylece `larp`/`larp-amd` Streamline yokken de DLL'i reddetmeden yükler ve RTX 40/50 oto-temizliği XeMFG'ye dokunmaz.
- **Doğrulama & Yayın**: `cargo test --profile hizli` → 116/116 geçti (`xemfg_kur_ac_kapa_kaldir_ve_gimzzy_koruma` ve `xemfg_ortam_amd_ve_nvidia` dahil); yayında `lordon1a/rampa-surumler` `v0.6.14`, imzalı, sha256 `6de1b5a4…` indirilenle birebir aynı.

## v0.6.13 (08.12) — Streamline eksikliğinde `menu_style.ini` DLSS FG kilitlenme hotfix'i
- **DLSS Frame Generation sessiz kapanma düzeltmesi (`src/baslat.rs`, `src/main.rs`)**:
  - Kök sebep (`Streamline: no sl.interposer.dll found`): yeni resmi `larp` (1.2.x) F10'dan seçilen `fg_backend = streamline` ayarını `settings.ini` yerine `data\7952987A\menu_style.ini`'ye yazıyor; Rampa'nın eski koruması yalnız `settings.ini`'yi temizlediği için `menu_style.ini`'de kalan `streamline` satırı `sl.interposer.dll` yokken DLSS FG'yi her açılışta kapatıyordu.
  - Düzeltme: Streamline DLL'leri kurulu değilse `baslat::streamline_eksik_temizle()` hem `settings.ini` hem `menu_style.ini`'deki `fg_backend = streamline` satırını `ngx`/varsayılana döndürür, `baslat::larp_ortam()` da resmi `larp`'ta `LARP_FG_BACKEND=ngx` geçerek FG'nin asla sessizce kapanmamasını garantiler.
- **Doğrulama & Yayın**: `cargo test --profile hizli` → 114/114 geçti (`streamline_eksik_menu_style_korumasi` dahil); yayında `lordon1a/rampa-surumler` `v0.6.13`, imzalı, sha256 `3163e9c0…` indirilenle birebir aynı.

## v0.6.12 (08.12) — +18 yamaları (`packs.rpf`) salt okunur & kilit düzeltmesi (Discord `ALFA` bildirimi)
- **`packs.rpf` yanlış "kullanımda" hatası düzeltildi (`src/yetiskin.rs`, `src/main.rs`)**:
  - Kök sebep: `yaz_ac()` hem `PermissionDenied` (`os 5` — salt okunur dosya/izin) hem de `os 32` (dosya kilidi) hatalarının tümünü `"packs.rpf kullanımda: oyunu kapatıp tekrar dene."` diye gösteriyordu. Torrent / Xbox dump'larından çıkan `packs.rpf` sık sık **salt okunur (`Read-Only`)** geldiği için oyun kapalı olsa bile Mandy/Lucia kurulumu sürekli bu hatada takılıyordu.
  - Düzeltme:
    1. `yaz_ac()` yazmadan önce `packs.rpf` üzerindeki salt okunur bayrağını otomatik kaldırır.
    2. Geçici antivirüs/dizinleyici kilitleri için kısa yeniden deneme (4×250 ms) yapar.
    3. Dosyayı gerçekten başka bir uygulama kilitliyorsa (`os 32`/`33`), Windows Restart Manager (`rstrtmgr.dll`) ile kilitleyen programın adını (ör. `qBittorrent`, `larp.exe`) doğrudan bildirir; gerçek yazma izni hatasında (`os 5`) yönetici/klasör izni uyarısı verir.
    4. `yetiskin_isle` aynı anda hem Mandy hem Lucia'nın `packs.rpf`'e paralel yazmaya çalışmasını engeller.
- **Doğrulama & Yayın**: `cargo test --profile hizli` → 113/113 geçti (`yaz_ac_salt_okunur_ve_kilit_tani` dahil); yayında `lordon1a/rampa-surumler` `v0.6.12`, imzalı, sha256 `64efa77a…` indirilenle birebir aynı.

## v0.6.11 (08.12) — İşlemci/RAM/GPU donanım puanlama düzeltmesi (Discord `Birlo` bildirimi)
- **Doğru işlemci puanlaması (`src/tahmin.rs`)**:
  - Kök sebep: eski `islemci_carpani` yalnızca iş parçacığı sayısına bakıyordu (`(n/20)^0.45 * 1.15`). BIOS'ta X3D Turbo / SMT kapalı bir `Ryzen 7 7800X3D` (8T) `ORTA` çıkıyordu; 16T'de bile `7800X3D`/`9800X3D` yalnız `İYİ` olup 2018 model `Ryzen 7 2700X` ile aynı puanı alıyordu; 3 haneli Intel `Core Ultra` (`285K`, `155H`) modelleri hiç tanınmıyordu.
  - Düzeltme: nesil/mimari IPC (Zen 1–5, Ryzen AI 300, Intel 6.–14. nesil, Core Ultra 1xx/2xx) + **3D V-Cache (`X3D`)** bonusu + form faktörü (`HX`/`H`/`HS`/`P`/`V`/`U`/masaüstü) + SMT kapalıyken adındaki fiziksel çekirdek (`8-Core`) koruması eklendi. Artık `7800X3D` 16T'de `CANAVAR` (SMT kapalı 8T'de bile `GÜÇLÜ`, her zaman `7500F`'nin üstünde), `9800X3D`/`7950X3D`/`Ultra 9 285K`/`14700K` `CANAVAR`, `7500F`/`5800X3D`/`13600K` `GÜÇLÜ`, `5600X`/`12400F`/`12700H` `İYİ`.
- **AM5 iGPU RAM rezervi & kart listesi (`src/tahmin.rs`, `ui/grafik.slint`)**:
  - AM5 dahili grafik rezervi yüzünden `15.2 GB` / `31.2 GB` dönen standart kitler artık `16 GB` / `32 GB` olarak temiz görünür ve alt eşiğe (`14.8 GB < 15.0` → `ZAYIF`) düşmez.
  - Eksik popüler kartlar (`RTX 5050`, `GTX 1650 SUPER`, `GTX 1050 Ti/1050`, `RX 9060`, `RX 5700 XT/5700/5600 XT/580/570`) `KARTLAR` tablosuna eklendi.
  - Grafik gerekçe kartında işlemci adı (`Ryzen 7 7800X3D · 16T`) ve RAM açıklaması sütun taşmadan (`...` kesilmeden) tam okunur.
- **Doğrulama & Yayın**: `cargo test --profile hizli` → 112/112 geçti (`islemci_nesil_x3d_ve_ram_yuvarlama` dahil); yayında `lordon1a/rampa-surumler` `v0.6.11`, imzalı, sha256 `7214a964…` indirilenle birebir aynı.

## v0.6.10 (08.12) — TrueKeys tam uyumluluk paketi (larp / larp-amd / SAS-CNF / Gimzzy)
- **Otomatik `truekeys.ini` düzeltmeleri (`src/modlar.rs`, `src/baslat.rs`)**:
  - Hem TrueKeys kurulumu/güncellemesi sonrası hem de her oyun başlatmadan önce (önceden kurulmuş TrueKeys dahil, idempotent ve kullanıcı özelleştirmelerini koruyarak) otomatik uygulanır:
  - **Yaya `G` (`PUSH` / bağlam etkileşimi) ve `H`**: Stok `truekeys.ini`'de `G` yalnızca `[aim : -]` içinde `tap:` ile tanımlı olduğu için yaya `[G] PUSH` gibi etkileşimler hiç çalışmıyordu. `[foot]` altına `G = INTERACT_POS INTERACT_LOCKON_POS CONTEXT_SECONDARY CONTEXT_A CONTEXT_ACTION` ve `H = INTERACT_NEG INTERACT_LOCKON_NEG` eklenir; `[aim : -]` içindeki `G` satırından `tap:` kaldırılarak basılı tutma açılır.
  - **Motor & bisiklet ön kaldırma (`LCtrl` / `LShift`)**: Stok `truekeys.ini` eğilmeyi yalnız `Num8`/`Num5`'e atadığı için TKL/dizüstü klavyelerde ve klasik GTA düzeninde ön kaldırılamıyordu. `[motorbike : vehicle]` ve `[bicycle : vehicle]` altına radyo/radar ok tuşlarına dokunmadan `LCtrl = pad:LS_DOWN` (ön kaldırma) ve `LShift = pad:LS_UP` (öne eğilme) eklenir.
- **Gimzzy `keyboard = off` fare kamerası koruması (`src/baslat.rs`)**:
  - Gimzzy kullanıcısı `options.ini`'de `keyboard = off` yapmış olsa bile TrueKeys aktifken `LARP_MNK_BINDINGS` gönderilmeye devam eder (Gimzzy `WM_INPUT` fare yakalamayı yalnız bu açıkken veriyor; TrueKeys'in `host_pad = ignore` ayarı sahte kol girişini zaten yok sayıyor).
  - Resmi `larp` / `larp-amd` / `SAS-CNF` tarafında TrueKeys `camera.rs::make_bypass()` ile host kamera kancasını otomatik atladığı ve Rampa `LARP_PROMPTS=xbox` verdiği doğrulandı.
- **Doğrulama & Yayın**: `cargo test --profile hizli` → 111/111 geçti (`truekeys_ini_yama_ve_idempotent` ve `truekeys_cift_simge_korumasi` dahil); yayında `lordon1a/rampa-surumler` `v0.6.10`, imzalı, sha256 `38b66c63…` indirilenle birebir aynı.

## v0.6.9 (08.12) — TrueKeys + Gimzzy fare kamerası (`WM_INPUT`) hotfix
- **TrueKeys + Gimzzy fare yakalama düzeltmesi (`src/baslat.rs`)**:
  - Kök sebep (`truekeys-run1.log`: `no WM_INPUT has reached the mod's window hook in 15 s`): v0.6.8 Gimzzy'de TrueKeys aktifken `LARP_MNK_BINDINGS` göndermeyi kapatmıştı; Gimzzy bu değişken olmadan fare yakalamayı (`WM_INPUT` + imleç kilidi) kapatıyor, bu yüzden klavye ve sol/sağ tık çalışırken kamera hiç dönmüyordu.
  - Düzeltme: Gimzzy'de TrueKeys aktifken `LARP_KEY_ICONS=off` / `key_icons=off` korunur ama `LARP_MNK_BINDINGS` açık bırakılır (TrueKeys zaten varsayılan `host_pad = ignore` ile host'un sahte pad girişini yok sayar; `WM_INPUT` artık doğrudan TrueKeys'e akar).
- **Doğrulama & Yayın**: `cargo test --profile hizli` → 110/110 geçti; yayında `lordon1a/rampa-surumler` `v0.6.9`, imzalı, sha256 `2449d247…` indirilenle birebir aynı.

## v0.6.8 (08.12) — TrueKeys + SAS-CNF + Oto-güncelleme + Titreşmesiz Presetler + `stream_budget = 3800` + Gimzzy V4 720p F10 uyarısı
- **Titreşmesiz yeni Grafik presetleri (`src/grafik.rs`, `src/secenek.rs`)**:
  - Kök sebep: eski `Patates`/`Performans` presetleri 38 `[untested]` anahtarının tamamını `low` yapıyordu (`rt_directional_shadows = low` bloklu/titreyen gölge ve Gimzzy V4 hatası; `bvh_quality`/`global_illumination_quality`/`alpha_transmission` = `low` shader & gömlek titremesi; `texture_streaming_quality`/`ped_max_texture_quality` = `low` yol & gömlek bulanıklığı; Gimzzy `ray_tracing = off` RT titremesi).
  - Artık `KALITE_GUVENLI` (21 güvenli FPS anahtarı: sis, su, gölge yumuşaklığı, parçacık, ağaç, kürk/saç) düşürülür; `KALITE_HASSAS` (17 RT/GI/BVH/kumaş/doku akışı anahtarı) `Patates`/`Performans`/`Dengeli`'de oyunun titremesiz varsayılanında (`default`) kalır (önceden `low` yazılmışları da otomatik onarır). Gimzzy `Patates` artık `ray_tracing = reduced` kullanır.
- **`Akış bütçesi (stream_budget = 3800)` Grafik sayfasında (`src/baslat.rs`, `src/main.rs`)**:
  - Mevcut `rampa_vram` satırı açıkça **`Akış bütçesi (stream_budget)`** olarak adlandırıldı ve seçeneklere **`3800 MB (gömlek/yol)`** eklendi (`options.ini` içinde satır yoksa otomatik oluşturur).
- **Sahte "Shader hazırlığı bitti" bildirim spami düzeltildi (`src/main.rs`)**:
  - Kök sebep: `play.log.err`'in son 64 KB'ı başka loglarla (XMA/presents) dolunca `derleme_durumu()` `None` dönüyordu; `onceki_tepe >= 50 && tepe == 0` koşulu shader derlemesi bitmeden tekrar tekrar sahte masaüstü balonu patlatıyordu. Artık yalnız logda gerçekten `kalan == 0` görüldüğünde, gerçek açılış derlemesiyse (`>= 500`) ve oturum başına en fazla 1 kez gönderilir.
- **Gimzzy V4 720p F10 menüsü teşhisi ve uyarısı (`src/main.rs`)**:
  - `larp` `overlay.rs::scale()` panel yüksekliği çıktı çözünürlüğünden büyükse `0` dönüp F10 menüsünü sessizce çizmiyor; Gimzzy V4'te yeni satırlarla F10 paneli `720px`'i geçtiğinden `1280×720`'de F10 hiç görünmüyor. Grafik sayfasında Gimzzy V4 + `< 900p` seçiliyken net uyarı gösterilir (`1600×900` veya `1920×1080` + DLSS/FSR Performans önerisi).
- **Otomatik güncelleme sabitleme düzeltmesi + `Oto larp` anahtarı (`src/ayar.rs`, `src/main.rs`, `ui/sistem.slint`, `ui/app.slint`)**:
  - Discord bildirimi (`mehmett`): `Paket değiştir` listesinden bilgisayardaki daha eski bir resmi `larp` klasörüne geçildiğinde Rampa artık o sürümü otomatik olarak `larp_sabit` ile sabitler; arka plandaki otomatik güncelleme eski sürümü tekrar en yeniyle ezmez.
  - `rampa.ini` içine `oto_larp_gunc = 1|0` (varsayılan açık) ve Sistem → Güncellemeler ve Bakım kartına **`Oto larp: Açık / Kapalı`** düğmesi eklendi. Kapalıyken otomatik indirme yapılmaz; kullanıcı istediğinde `Güncelle` ile elle geçebilir.
- **TrueKeys (`FiveNine/truekeys`, eski `Night6767/native-truekeys`) Modlar Merkezi'nde (`src/modlar.rs`, `src/baslat.rs`, `ui/modlar.slint`, `ui/img/mod_truekeys.png`, `src/main.rs`)**:
  - Tek tıkla `truekeys-installer.exe --install <oyun_dir>` ile doğrudan oyun klasörüne SHA-256 doğrulamalı kurulum, geçici Aç/Kapa (`amd_fidelityfx_loader_xbox.dll` ↔ `.kapali` + orijinal DLL takası), `truekeys.ini` ayar düğmesi ve orijinal Xbox DLL'ini geri yükleyen temiz kaldırma. Elle kurulmuş TrueKeys de otomatik tanınır.
  - **Otomatik çift simge & ham fare koruması (`src/baslat.rs`)**: TrueKeys aktifken klavye modunda resmi `larp`/`SAS-CNF`'de `LARP_PROMPTS=xbox` verilir (`LARP_CONTROLS=pad` gönderilmez, `WM_INPUT` doğrudan TrueKeys'e gider), Gimzzy'de `LARP_KEY_ICONS`/`key_icons=off` ve `LARP_MNK_BINDINGS` kapatılır, `rampa-tuslar` (`RAMPA_TUSLAR=0`) devre dışı bırakılır.
- **SAS-CNF (`SASKOMANDO/SAS-CNF-LARP-LAUNCHER`) 4. tek tık fork kartı (`src/larp.rs`, `src/larp_indir.rs`, `src/bul.rs`, `src/sistem.rs`, `src/baslat.rs`, `src/main.rs`, `ui/app.slint`)**:
  - Kurulum ve `Paket değiştir` pencereleri 2×2 ızgarada 4 fork kartına çıkarıldı (`larp NVIDIA`, `larp-amd AMD`, `Gimzzy NVIDIA`, `SAS-CNF AMD/NV · Telefon YT/TikTok`).
  - Tek tıkla GitHub'dan SHA-256 doğrulamalı `SAS-CNF-LARP-LAUNCHER-*.zip` indirir, `İndirilenler\SAS-CNF-<tag>` klasörüne açar, oyun yolunu/ayarları/kayıtları/modları/Türkçe yamayı taşır; `options.ini` `phone_apps = off` ise `SAS_PHONE_APPS=0` geçirir (varsayılan açık: telefon YouTube, TikTok, DuckDuckGo + yerleşik hava durumu yaması).
  - `Paket::sas_cnf()` tanıma (`sas-launcher.exe`) + `SAS-CNF v1.4.2` rozeti + kendi GitHub sürüm denetimi (resmi `larp` otomatik güncellemesi SAS-CNF'i asla ezmez; AMD/NVIDIA yanlış-paket uyarısı vermez).
- **Doğrulama & Yayın**: `cargo test --profile hizli` → 110/110 geçti (0 hata; titreşmesiz presetler, TrueKeys kur/aç-kapa/kaldır + çift simge koruması, SAS-CNF seç/aç/tanı, `oto_larp_gunc` ayar testleri dahil); 1280×800 görsel doğrulama (Sistem 4'lü bakım çubuğu, Modlar TrueKeys kartı, Kurulum 2×2 fork ızgarası). Yayında: `lordon1a/rampa-surumler` `v0.6.8`, imzalı, sha256 `be65e1ba…` indirilenle birebir aynı.

## v0.6.7 (08.12) — Gimzzy V4 (4.0.4) uyumu + Oyna kartına Klasik + DelusionFix v1.7.1
- **DelusionFix v1.7.1 uyumu (`src/modlar.rs`, `src/main.rs`)**: `DelusionFix8GB.zip` (v1.7.1: AMD RX 6000+ yükleme sonrası `0x887A0006` donma/çökme düzeltmesi, v1.7.0 hava durumu + CPU + otomatik Skodar) gerçek zip yapısıyla (`bin\larp.exe`, `bin\shader-replace\heap-2097152\*`, ters eğik çizgi yolları) doğrulandı; kart açıklaması ve kurulum bildirimi (ilk açılışta tek seferlik shader yeniden derleme uyarısı) güncellendi.
- **Gimzzy V4 (`GimzzyLarpV4.0.4`) tam uyumu (`src/larp.rs`, `src/tus.rs`, `src/baslat.rs`, `src/grafik.rs`, `src/tablo.rs`, `src/secenek.rs`, `src/sistem.rs`, `src/main.rs`)**:
  - **`bin\bindings.ini` (Darner düzeni, `A = Shift, Enter`, `DpadRight = Right`, `SprintMode` yok)**: v0.6.6 `DpadRight`'ta virgül görmeyince V4 dosyasını üzerine yazıp `A = Shift` (Enter'ı silerek) ve ölü `Sprint = Shift` yapıyordu. Artık `gimzzy_eksik_baglar_var` stok V4 dosyasına dokunmaz, `oku`/`yaz` `A = Shift, Enter` ve `DpadRight = Right`'ı korur; v0.6.6'nın bozduğu V4 dosyasını (`A = Shift`, `SprintMode` yok) otomatik onarır.
  - **Yerel klavye + PlayStation simgeleri (`key_icons` / `LARP_KEY_ICONS`)**: Gimzzy V4 `key_icons = on` değerini reddedip uyarı basıyordu (`default, keyboard, playstation, off`). Rampa artık V4'te `keyboard` / `playstation` / `off` yazar (eski `key_icons = on` satırını otomatik onarır) ve V4 kendi simgesini çizdiğinden `rampa-tuslar` ile çift kanca kurmaz (`RAMPA_TUSLAR=0`, mod yükleyici hâlâ aktif).
  - **F10 kare sınırı kilidi kalktı (30–144 fps)**: Gimzzy V4 `launch.ps1` artık `LARP_FRAME_RATE` vermiyor, `settings.ini` kullanıyor. Rampa V4'te `LARP_FRAME_RATE` göndermez; Rampa Grafik'te 30/40/60/90/120/144 desteklenir ve F10 kilidi açılır.
  - **V4 başlatma & ortam eşitlemesi**: `LARP_PRELOAD_THREADS` → `LARP_PIPELINE_THREADS` (V4 gerçek değişkeni), `shader_wait = skip` → `LARP_PIPELINE_STARTUP_WAIT=0`, Intel Core Ultra işlemcide `LARP_SUBRENDER_WORKERS=5` (launch.ps1 donma düzeltmesi), `detailed_log = on` → `LARP_LOG` + `LARP_CARD_TIMES=1`, kullanılmayan `LARP_PROMPTS`/`LARP_PIPELINE_WAIT_MS` V4'te gönderilmez.
  - **F10 → Misc → Restart now (çıkış kodu `199`)**: hata yerine logu `play-before-restart.log`'a kopyalayıp 1,5 sn sonra oyunu kendiliğinden yeniden başlatır.
  - **V4 yeni ayar ve çözünürlükleri**: `dlss-rr` (DLSS Ray Reconstruction) ve `skodar` (ikinci DLSS Streamline FG) tutarlılık ve adlandırma desteği; V4'e özel `settings.ini` anahtarları (`dlss_model`, `dlss_mfg_unlock`, `texture_cache`, `memory_saver`, `speckle_filter`, `weather_fix`, `even_pacing`, `reflex_limit`, `luma_sharpen`, `vibrance`, `lens_flare`, `aim_vignette`, `no_vignette`, `skip_game_taa`, `rt_fast_trace`, `rt_struct_cache`, `vehicle_camera`) dosyada varsa Grafik → Tüm ayarlar'da Türkçe görünür; `1664×936`, `2880×1800`, `3840×2400`, `5120×2160` çözünürlükleri eklendi; AMD kartta Gimzzy V4 için "desteklemez" yerine "deneysel · sorun çıkarsa larp-amd önerilir" uyarısı.
- **Oyna sayfası "KAÇ FPS ALIRSIN?" kartına Klasik eklendi (`ui/app.slint`, `src/tahmin.rs`, `src/main.rs`)**:
  - İlk çip **Klasik** (yeşil çerçeveyle önerilen, seçiliyken pembe; üst sağ rozet `Klasik`, tahmini/ölçülen FPS gösterilir). Klasik oturumlar artık `"Özel"` yerine `"Klasik"` olarak kaydedilir ve ölçülür.
- **Doğrulama & Yayın**: `cargo test --profile hizli` → 106/106 geçti (0 hata; 5 yeni Gimzzy V4 & Klasik testi + DelusionFix v1.7.1 testi dahil); görsel doğrulama sahte profille `target/ekran/klasik_oyna.png` (1280×800, 6 çip taşmasız, `Gimzzy V4` rozetli). Yayında: `lordon1a/rampa-surumler` `v0.6.7`, imzalı, sha256 `843c5647…` indirilenle birebir aynı.
- **Kanıtlanmamış**: yeni `rampa.exe` ile canlı oyunda Gimzzy V4 açılıp F10 `Restart now` (kod 199) ve yerel PlayStation/klavye simgelerinin oyun içi görülmesi.

## v0.6.6 (07.12 gece, Yiğit yatarken; "AmericasLauncher'dan kalanları ekle, eksiksiz bırakma")
- **Eski larp sürümü** (Paket değiştir → "Eski larp sürümü…"): NVIDIA/AMD sekmeli, en yeni 8 sürüm (larp 50'lik liste
  `larp_indir::tum_surumler`, önbellek `list50`), ikinci tıkla onay. Seçilen sürüm `Larp-<etiket>` klasörüne iner, ayar/
  kayıt/tuş/mod/yama taşınır. En yeni dışındaki sürüm `rampa.ini larp_sabit = <etiket>` ile sabitlenir: o sürüm seçiliyken
  otomatik larp güncellemesi atlanır (Sistem'de "larp vX sabit"); Güncelle'ye elle basınca ya da larp kartıyla en yeniye
  geçince sabit kalkar. Test anahtarları `RAMPA_TEST_KAYIT=eski`, `RAMPA_TEST_ESKI_SURUM=N`.
- **World Smith Trainer** mod kartı (worldsmithh/WorldSmithTrainerVI, F8, mods'a yalnız worldsmith.dll; yeni sürümde zip,
  eskide çıplak DLL kabul edilir). Kapak `ui/img/mod_worldsmith.png` (deponun menu-main.png başlığından). `RAMPA_TEST_MOD_KUR=<id>`.
  larp'ın kendi mods yükleyicisi (`<kök>\mods`, `bin\mods`, `%LOCALAPPDATA%\larp\mods`) yükler; CNF yükleyici betiği gerekmez.
- **Klavye ile sürüş**: larp kaynağına göre v1.2.4'ten beri Classic PC düzeninde satır yoksa AÇIK (v1.2.0-1.2.3 Modern
  varsayılan, kapalı). `tus::surus_varsayilan` sürüm+profile bakar; Rampa yalnız farklıysa yazar. Yardım'a "Klavyeyle araba
  nasıl sürülür?" (Gimzzy: fare tuşlarıyla + resmi larp'a geç; larp: Aç düğmesi `surus_ac`). Tuşlar'da Gimzzy satırı açıklandı.
- **Paket değişince controls.ini (tuşlar) da taşınır**; indirme sonrası `dd.tus` yeni paketten okunur.
- Yayında: sha256 ad0a5ae4 indirilenle aynı. 102/102 test. Kanıt (sahte profil): eski sürüm sahte beslemeyle kuruldu+sabitlendi, otomatik güncelleme atlandı
  (target/ekran/eski_surum.png, eski_sabit.png); World Smith gerçek GitHub'dan kuruldu (worldsmith_kart.png); Yardım (yardim_surus.png).
- Kanıtlanmamış: World Smith'in larp 1.2.4'te oyun içinde açılması (oyun açılmadı); 134 MB gerçek eski larp indirmesi (yol aynı, sahte zip ile denendi).

## v0.6.5 (07.12 22:15) — mod/yama taşıma (Discord: "mod klasörünü yanlış buluyor", Protagonist Swap/Türkçe yama gitti)
- Kök sebep: v0.6.3'ün tek tık indirmesi yeni klasöre geçiyordu, `ayar_tasi` yalnız settings.ini + saves taşıyordu.
- `larp::eklenti_tasi` (modlar::pakete_tasi + yama::pakete_tasi): mods\ (elle konanlar dahil), Menyoo/VISE (izden), Türkçe
  yama; OptiScaler/DelusionFix taşınmaz (larp.exe'ye özel). Açılışta bir kerelik kurtarma (`eklenti-tasima-0.6.4` işareti):
  diğer paketlerden yalnız Rampa'nın kurdukları. sha256 ef0b6f67 indirilenle aynı.

## v0.6.4 (07.12 21:58) — hazır kayıtlar yayında, sha256 758b8c65 indirilenle aynı

## Hazır kayıtlar (v0.6.4) — Yiğit: AmericasLauncher'dan özellik al
- Kayıtlar penceresi sağ üst "Hazır kayıtlar": topluluk kayıtları (AmericasLauncher deposu `saves/`, 11 zip: Hikâye
  %20/50/70/100, 1-3. bölüm başları/görevleri, modlu başlangıç) iki sütunda, Türkçe adlarla. Tıkla → (kayıt varsa
  ikinci tıkla onay) → indir → kur. `src/hazir_kayit.rs` (liste 15 dk önbellek, boyut + git blob SHA-1 doğrulama,
  inmiş dosya yeniden inmez), `kayit::hazirdan_al` (mevcut kayıt önce yedeklenir; oyuncunun
  `SettingsProfileSettings~…` profili korunur). Yeni bağımlılık `sha1 0.10`. EN çeviriler `dil/en/.../rampa.po`.
- Test anahtarları: `RAMPA_TEST_KAYIT=hazir`, `RAMPA_TEST_HAZIR_AL=N`, liste beslemesi `RAMPA_HAZIR_BESLEME`. 98/98 test.
- Kanıt (sahte USERPROFILE/APPDATA, gerçek kurulum dokunulmadı): gerçek GitHub'dan "Hikâye %20" (712693 B, özet tuttu)
  indi ve kuruldu; kendi ayar profili yerinde, önceki kayıt `aktarma-oncesi` yedeğinde; bildirim doğru
  (target/ekran/hazir_gercek.png, hazir_liste.png, hazir_liste_en.png, hazir_normal_en.png).
- Yakalanan hata: GitHub `download_url`'yi kodlamadan veriyor ("%20 Story.zip" → 404); dosya adı artık baştan kodlanıyor.
- Kanıtlanmamış: kayıtların gerçek oyunda açılması (zip düzeni larp'ınkiyle birebir aynı: `0009000000000001\…\SARC…`).
- Sıradaki: World Smith Trainer VI mod kartı; larp kurulumunda data/mods'a dokunulmadığını sınayan test.

## v0.6.3 yayında (07.12 21:20, sha256 38d159ea… indirilenle aynı, 93/93 test) — Yiğit: "paket penceresinde tıklayınca insin direkt"
- `paket_fork_indir` (src/main.rs): klasör penceresi kalktı. Önce `larp_indir::hazir_aday`: aynı tür (AMD/NVIDIA) ve en yeni
  etiketten eski olmayan açılmış paket ya da zip varsa indirmeden ona geçer (zaten seçiliyse "zaten kurulu ve seçili").
  Yoksa `İndirilenler\Larp-<etiket>` (ör. Larp-v1.2.4, Larp-v1.2.4-amd) klasörüne iner; yazılamazsa %LOCALAPPDATA%\Rampa\paketler.
  Kart alt yazıları "Tek tık · son sürüm iner" / "Tek tık · AMD Radeon". Gimzzy'nin indirme kaynağı yok: zip seçimi kaldı.
- Test anahtarı `RAMPA_TEST_FORK=0|1` (paket penceresi + kart tıkı). 93/93 test (`hazir_aday_indirmeden_secilir`).
- Kanıt (sahte USERPROFILE/APPDATA, gerçek kurulum dokunulmadı): AMD kartı → sahte v1.2.4-amd zip'i indirmeden açıldı
  (target/ekran/fork_zip*.png); NVIDIA kartı → yerel sahte besleme (RAMPA_LARP_BESLEME) ile Downloads\Larp-v1.2.4'e sorusuz
  indi ve paket oldu (fork_indir.png). Gerçek GitHub'dan 134 MB indirme denenmedi (kod yolu aynı, yalnız hedef klasör değişti).

## v0.6.2 yayında (07.12 20:53) — sha256 41df6256… indirilenle aynı, 92/92 test, imzalı
- Not: yayinla.ps1 `-Taslak:$false` ile `powershell -File` altında çalışmaz (metin geçer); `& .\araclar\yayinla.ps1 -Taslak $false`
  kullan, çıktıyı `2>&1` ile yönlendirme (ErrorActionPreference Stop cargo'nun stderr'ini hata sayar).

## larp v1.2.4 uyumu (07.12 20:45, Claude — Antigravity'den devir)
- larp v1.2.4 (NVIDIA kararlı) + v1.2.4-amd / v1.2.4-linux [Test] 07.12 17:31 UTC çıktı. Zip adları aynı biçim.
- Kaynakla doğrulandı (gh api, v1.2.3↔v1.2.4): settings.ini anahtarları ve ayar ortam değişkenleri değişmedi; larp'ın
  `RENAMED_KEYS` (21 çift) Rampa'nın `grafik::YENIDEN_ADLANDIRILAN`'ıyla birebir aynı. Rampa fps'i pencere başlığından değil
  `larp_gpu::host` log satırından okur → "LarpCity" ad değişikliği etkilemez. controls.ini virgüllü tuş (`move_up = W, NUM8`)
  Rampa'da olduğu gibi okunup geri yazılır.
- Düzeltme (`src/larp_indir.rs` `sec`): etiketten "-amd" silinmiyor. Önceden `v1.2.4-amd` → "v1.2.4" olup kurulu paket
  "v1.2.4-amd" yazarsa Rampa her açılışta yeniden kuracaktı. Test `larp_124_amd_guncellenir_ve_dongu_yapmaz`.
- Kanıtlanmamış: AMD 1.2.4 paketinin BUILD.txt ilk satırı (zip indirilmedi); test iki biçimi de kapsıyor.

## v0.6.1 (07.12) — Yiğit: 3'lü Fork Seçici (`larp` · `larp-amd` · `Gimzzy`), Son `larp-amd` Desteği, Gerçekçi Shader Süresi & Düzeltmeler
- **3'lü Fork Seçici & İndirici (`ui/app.slint`, `src/main.rs`, `src/larp_indir.rs`)**: Kurulum sihirbazında ve `Paket değiştir` penceresinde **`larp (NVIDIA)`**, **`larp-amd (AMD Radeon)`** ve **`Gimzzy (.zip)`** kartları eklendi; resmi `larp` / `larp-amd` tek tıkla SHA-256 doğrulamalı ayrı klasöre (`Larp` / `Larp-AMD`) iner, mevcut oyun yolu ve kayıtlar otomatik taşınır.
- **Tam `larp-amd` desteği (`src/sistem.rs`, `src/main.rs`, `src/larp_indir.rs`, `src/secenek.rs`, `src/baslat.rs`)**:
  - AMD kartta yanlışlıkla NVIDIA `larp` veya **Gimzzy** (AMD desteklemez) kuruluysa Sistem Kontrolü uyarır + tek tık **`AMD'ye geç` / `larp-amd indir`** düğmesi (aynı şekilde NVIDIA kartta `larp-amd` kuruluysa **`NVIDIA'ya geç`** uyarısı).
  - `larpcity/larp` depo adı, taslak atlama ve ön-sürüm sıralaması (`v1.2.3 > v1.2.3-amd.2 > v1.2.3-amd.1 > v1.2.3-amd`) düzeltildi.
  - Grafik'te **AMD Anti-Lag 2** (`antilag2`), **FSR FG sürümü** (`3.1` / `LARP_FSR_FG_VERSION` + `options.ini` `fsr_fg_version`), **DittoSR**, **MVFG**, `5x`/`6x`, `native` / `ultra quality` ve yaklaşan `v1.2.4` için 21 yeniden adlandırılan `settings.ini` anahtarı eklendi.
- **Gerçekçi shader bekleme süresi (`src/baslat.rs`, `src/main.rs`)**: İlk ~3.000 ağır shader aşamasındaki "900 dk kaldı" sapması düzeltildi — ortalama ~50/sn taban tempo ve 35 dk tavanıyla gerçekçi ~20–30 dk tahmini gösterilir.
- **Çökme kodu & sürücü uyarıları (`src/baslat.rs`, `src/sistem.rs`, `src/modlar.rs`)**: `0xC0000142` (`STATUS_DLL_INIT_FAILED` / OptiScaler `dxgi.dll`) açıklaması eklendi; RX 6000 `32.0.21045.29003` uyarısı açıkça "eski kararlı sürüme dön: 25.9.1" (`Sürümler`) şeklinde netleştirildi; OptiScaler kartında RTX 40/50 yerleşik DLSS + FG notu eklendi.
- **Tam oyun kolu & konsol simgesi (Xbox / PlayStation) düzeltmesi (`src/baslat.rs`, `ui/tuslar.slint`, `src/main.rs`)**: `Tuşlar → Oyunda görünen tuşlar` seçicisi artık Oyun kolu modunda da aktif (`Klavye / Xbox / PlayStation / Otomatik`); seçilen simge doğrudan `LARP_PROMPTS` ile oyuna verilir, Oyun kolu modunda `LARP_CONTROLS=pad` + `LARP_KEYBOARD_DRIVING=0` açılır ve Gimzzy'de klavye simgeleri (`LARP_KEY_ICONS=off`, `key_icons = off`) ile `bindings.ini` kapatılır.
- **UI hizalama düzeltmeleri (`ui/ortak.slint`, `ui/app.slint`)**: Uyarı kutularındaki `Düzelt` düğmesi dikeyde tam ortalandı; alt durum çubuğunda uzun bildirim metni sağdaki açıklama metninin üstüne binmez (`overflow: elide`).

## v0.6.0 (07.12) — Yiğit: Ayar Paylaşım Kodu (RAMPA1), Otomatik/İsimli Kayıt Yedeği, Shader Bildirimi, Tema Seçici
- **Ayar Paylaşım Kodu (`src/grafik.rs`, `src/bakim.rs`, `ui/grafik.slint`)**: Grafik sayfasındaki `Kodu kopyala` tüm grafik + ekran/çözünürlük + konsol ayarlarını sıkıştırılmış `RAMPA1:...` kodu olarak panoya yazar; `Yapıştır` panodan okuyup izin listesiyle doğrulayarak tek tıkla uygular (Discord kod bloklarını temizler, donanıma özel monitör/GPU ayarlarını karıştırmaz).
- **Otomatik Oturum Sonu Kayıt Yedeği + İsimli Yedek (`src/kayit.rs`, `ui/app.slint`, `src/main.rs`)**: Oyun kapandığında kayıt değiştiyse arka planda otomatik `oturum-sonu` yedeği alınır; Kayıtlar penceresinde isteğe bağlı notla (`Not (ör. Görev)`) tek tık `Şimdi yedekle` eklendi (15 yedek / 4 GB sınırı korunur).
- **Shader Hazırlığı Bitti Bildirimi (`src/bakim.rs`, `src/main.rs`)**: ≥50 pipeline derlemesi tamamlandığında hafif Windows sistem sesi + masaüstü balonu (*"Shader hazırlığı bitti, oyuna dönebilirsin"*).
- **Tema Seçici (`ui/sistem.slint`, `src/main.rs`)**: Sistem → Güncellemeler ve Bakım başlığında `Tema: Otomatik / Yılbaşı / Klasik` geçiş düğmesi (`rampa.ini` `tema` ile senkron).

## v0.5.15 (07.12) — Yiğit: Vertex v2 incelemesinden 5 geliştirme (sürücü, runtime, çökme kodu, monitör, çakışma)
- **Bilinen sorunlu ekran kartı sürücüsü uyarısı (`src/sistem.rs`)**: AMD RX 9000 (`32.0.32029.2010` shader çökmesi), AMD RX 6000 (`32.0.21045.29003` GPU kaybı) ve eski NVIDIA (`< 560`) sürücüleri Sistem Kontrolü'nde uyarılır + tek tık `İndir` düğmesi.
- **Runtime / DLL sağlık kontrolü (`src/sistem.rs`)**: eksik `D3D12\D3D12Core.dll`, `vcruntime140.dll` (Visual C++) ve DLSS/FSR dosyaları yakalanıp onarım/indirme yönlendirmesi sunulur.
- **Akıllı Windows çökme kodu çözücü (`src/baslat.rs`)**: `0xC0000135` (eksik DLL), `0x80000003` (breakpoint / DLSS-FSR / 8 GB VRAM), `0xC0000005` (bellek erişim / mod / shader heap), `0xC0000409` (hızlı kapanış), `0xC000001D` (AVX2) ve DXGI TDR (`0x887A0005/6`) sade dille açıklanır.
- **Monitör seçimi + 16:10 çözünürlükler (`src/secenek.rs`, `src/baslat.rs`)**: Grafik → Ana ayarlar'da `Monitör` (`Otomatik`, `1./2./3. Monitör` — Win32 `EnumDisplayMonitors` ile tüm portlarda çalışır) ve `1280×800`, `1920×1200`, `2560×1600` (16:10).
- **Tuşlar'da "Çakışmaları düzelt" (`src/tus.rs`, `ui/tuslar.slint`)**: çakışan tuşlar tek tıkla sıfır çakışmaya otomatik çözülür.

## v0.5.14 (07.12) — Yiğit: GTA VI Discord Rich Presence
- Saf-Rust yerel Discord IPC (`src/discord_rpc.rs`, `\\.\pipe\discord-ipc-0..9`, sıfır harici crate): oyun açıkken Discord profilinde resmi `Grand Theft Auto VI` (`1445160676522856458`) başlığı, resmi kapak görseli ve canlı geçen süre (`🎮 SS:DD`) gösterilir; oyun kapanınca ya da Rampa çıkınca durum temizlenir.
- Varsayılan açık (`rampa.ini` `discord_rpc = 1`), Sistem → Güncellemeler ve Bakım kartında `Discord: Açık / Kapalı` açma-kapama düğmesi.

## v0.5.13 (07.12) — KLASİK TEMEL AYAR (Yiğit kararı: herkes için en kararlı)
- İlk açılışta hazır ayar yazılmaz (oyunun kendi ayarları); "Sistemi hazırla" Klasik uygular (+ tutarlılık düzeltmesi). Grafik'te ÖNERİLEN rozeti Klasik'te; hazır ayar kartlarında yok. Gerekçe paneli "HAZIR AYAR İSTERSEN {} UYGUN". Takılma uyarısındaki "Önerilene geç" (hafif hazır ayar) değişmedi.
- larp sürümleri: kararlı son v1.2.3 (07.12 04:27); sonrası yalnız AMD/Linux pre-release.

## v0.5.12 (07.12) — kayıt yedekleri toplam 4 GB
- Kullanıcı (itsallgone): kayit-yedek 40 GB (büyük kayıt × 15 yedek). kayit::budama: en çok 15 ve toplam 4 GB, en yeni hep kalır. Test: buyuk_yedekler_boyut_sinirinda_budanir.

## v0.5.11 (07.12) — Gimzzy yeniden derlemesi (KeyboardFix) tuşlarını alır
- Kök: COPYRIGHT-GIMZZY.txt'siz Gimzzy exe'sine Rampa resmi larp ortamı veriyordu → LARP_MNK_BINDINGS yok → fare dönmüyor, Tab harita, tuşlar ham. Yeni Paket::gimzzy_tabani() (CHANGES.txt "GIMZZY") ortamı gimzzy_ortam'dan verir; kayıt/önbellek yeri değişmez. Test: gimzzy_yeniden_derlemesi_tuslarini_alir.

## v0.5.10 yayında (07.12 ~16:20) — sha256 2ca53acf… indirilenle aynı
- Kanıtlı kök: eski Rampa 15:19'da KeyboardFix'e resmi larp v1.2.3 kurdu (larp.exe 17,4 MB resmi hash, shader-replace ~150 dosya). Yeni exe ayrı blob klasörü kullandığından 83 bin pipeline baştan derlendi.
- Yiğit'in paketi zip'ten geri yüklendi (160 dosya, larp.exe d3503674… Gimzzy); eskiler *.resmi-1519 yedeğinde. data/cache/logs/controls/options/bindings/RTX40MFG-UI dokunulmadı.
- Kanıtlanmamış: geri yüklenen exe eski `blobs` önbelleğini kullanıp derlemeyi atlıyor mu — sonraki açılışta play.log.err "being made" sayısına bak.

## v0.5.10 (07.12) — Yiğit: "Gimzzy açınca larp v1.2.3 gözüküyor"
- KeyboardFix+Stability (Gimzzy 3.0.0 yeniden derlemesi) COPYRIGHT-GIMZZY.txt taşımıyor; BUILD.txt tabanın sürümünü
  ("LARP v1.2.3") söylüyor. `Paket::surum` artık CHANGES.txt ilk satırı "GIMZZY …" ise "Gimzzy 3.0.0" der
  (src/larp.rs); üst çip "larp Gimzzy…" yazmaz. Bu pakete resmi larp güncellemesi önerilmez/kurulmaz
  (main.rs larp_yeni süzgeci) — önceden 1.2.4 çıkınca Gimzzy'nin larp.exe'sinin üstüne yazılabilirdi.
- MFG teşhisi (oyunda, 3070 Ti, KeyboardFix): MFG Unlocker 1.7.3 RTX 30'da DLSS-G'yi açıyor (larp: "DLSS FG 6x'e
  kadar var"); önceki oturumda settings.ini `frame_generator = fsr` → oyun FSR FG kullandı, MFG `gameFG=0` boşta.
  DLSS 3x ile açılış: oyun menü/yüklemedeydi, dünyada üretim henüz görülmedi (kanıtlanmadı).

## v0.5.9 (07.12) — Discord (emrebroz): "Araçta kamera ortalansın / Klavye ile sürüş Gimzzy'de çalışmıyor"
- Gimzzy 3.0 (ve COPYRIGHT-GIMZZY.txt'siz KeyboardFix+Stability yeniden derlemesi) klavyeyi Darner'dan alır
  (`binindings.ini`, CHANGES.txt); larp'ın controls.ini araç ayarları orada yok. Tuşlar sayfasında
  `binindings.ini` olan pakette bu iki satır kapalı ve "Gimzzy'de yok" açıklamalı (`paket-bindings`,
  `ui/tuslar.slint`). Ekran görüntüsüyle doğrulandı (target/ekran/tuslar_gimzzy.png).
- Not: KeyboardFix'te COPYRIGHT-GIMZZY.txt yok → Rampa onu resmi larp sanıyor (CREDITS.txt "GIMZZY" diyor).
  `gimzzy()` tanımını genişletmek veri klasörünü (%APPDATA%\GimzzyLarp) değiştirir: kayıt taşıma riski, ayrı iş.

## v0.5.8 (07.12) — WASD yürümüyor (larp)
- Kök: larp Otomatik kontrol modunda son 300 ms'de herhangi bir XInput kol (sanal/hayalet: ViGEm, Steam) kıpırdadıysa
  klavyeyi oyuna vermez (`PadActivity::maps_keys`); WASD ölü, fare kamerası (ayrı kanca) çalışır.
- Düzeltme: klavye seçen larp oyuncusu için başlatırken `data/7952987A/menu_style.ini`'ye `controls = mnk` (`tus::kontrol_modu_yaz`).
  `larp run` bunu `LARP_CONTROLS=mnk` yapar (run.rs `menu_choices`); kol yine çalışır, F10'da değiştirilebilir kalır.
  Kol seçene Rampa'nın yazdığı `mnk` kalkar; kullanıcının F10'da seçtiği başka değere dokunulmaz. Gimzzy'de yok.
- Kanıtlanmadı: oyun içinde hayalet kolla WASD denemesi (Yiğit'in makinesinde oyun açılınca).

## v0.5.7 (07.12) — görsel denetim düzeltmesi
- Oyna'daki hazır ayar çiplerinde uzun ad ("Performance") kesilmiyor (9 harften uzunsa 9,5 px).
- `RAMPA_TEST_YAS=1`: +18 yaş onayı penceresi açık başlar (ekran görüntüsü için). Pencere TR'de denetlendi.

## v0.5.6 (07.12) — Yiğit: Modlar öne + renkli, YENİ rozetleri, yılbaşı teması, controls.ini, +18 sekmesi
- **Modlar sekmesi** Oyna'nın hemen yanında, pembe-turuncu kapsül + ışıldayan yıldız (`ui/app.slint` `Nav renkli`).
- **YENİ rozetleri (`src/yenilik.rs`)**: görülmemiş sekme ve mod kartlarında "YENİ"; rampa.ini `gorulen`. Katalogdaki
  her yeni mod kendiliğinden YENİ olur; Modlar açılınca görülmüş sayılır (rozet o açılışta durur). İlk kurulumda hiçbir
  şey YENİ değil; eski kullanıcıda yalnız Modlar sekmesi + OptiScaler + DelusionFix.
- **Yılbaşı teması**: 1 Aralık–10 Ocak kendiliğinden (rampa.ini `tema = oto|yilbasi|normal`). Kış sahnesi
  `ui/img/sahne_yilbasi.png` (`araclar/sahne_yilbasi.py`: palmiye/çatı/dağ karı, ışık dizileri, neon çam, kuzey ışığı)
  + Slint'te yağan kar. İlk deneme (ampul dizisi + Noel şapkası) Yiğit'e "kötü" geldi, kaldırıldı.
- **controls.ini (`src/tus.rs`)**: yalnız larp varsayılanından farklı tuşlar yazılır, varsayılana eşit satırlar ve
  Gimzzy'ye özgü look_* (resmi larp'ta anlamsız) silinir, `profile` satırına dokunulmaz → F10 profili Modern kalır.
  Tuşlar sayfasına **Klavye ile sürüş** (`keyboard_driving`).
- **+18 sekmesi (`src/yetiskin.rs`)**: Modlar'da kilitli "+18" hapı, yaş onayı rampa.ini `yetiskin = 1`; "Tümü"de görünmez.
  Mandy Nude Mod + Lucia Nude Mod 2.0 (MIT; Python betikleri 07.12 okunup incelendi: ağ yok) Rust'a taşındı: Python/7-Zip
  gerekmez. Manifestler `veri/yetiskin/` (yalnız konum + SHA-256). Yedek yazarların klasörüne, yazarların biçiminde
  (`.MandyMod\`, `.LuciaBikiniBare\`). Kanıt: gerçek packs.rpf'te salt okunur kuru çalıştırma (Lucia 37/37, Mandy sığdı)
  + seyrek kopyada kur → ikinci kur → kaldır → stok (ikisi de). Mandy kapağı Yiğit'in verdiği görselden (`mod_mandy.png`).
- Kanıtlanmamış: gerçek oyunda yamaların görüntüsü (oyunda denenmedi); Lucia baytları yazarınkiyle aynı değil
  (miniz ≠ zlib), içerik doğrulandı, yazarın Status.bat'i "unknown" der ama Uninstall.bat'i geri alır.
- WASD: Yiğit "sonra ben diyince" dedi, park.

## v0.5.4 (07.12) — Discord (Birlo): "F10'dan grafik ayarı değişmiyor"
- **Kök sebep (larp 1.2.3 kaynağı, `crates/larp-hle/src/settings.rs` `env()`)**: ortam değişkeniyle verilen ayarı
  larp F10'da kilitler ("fixed by the environment"). Rampa her açılışta `LARP_FRAME_RATE` veriyordu → kare sınırı
  F10'da değişmiyordu. Rampa'da seçildiyse `LARP_RESOLUTION` da aynı şekilde kilitler (ek çözünürlükler larp listesinde
  olmadığı için ortamla kalıyor; "Otomatik" seçilirse F10 serbest).
- **Düzeltme (`src/baslat.rs`, `src/main.rs`)**: resmi larp'ta `LARP_FRAME_RATE` verilmez; Rampa'nın kare sınırı
  larp'ın `settings.ini` `[picture] frame_rate` satırına yazılır ve oradan okunur (`kare_hizi`/`kare_yaz`). Eski değer
  Oyna'da dosyada yoksa bir kez taşınır (kimsenin fps'i değişmez). Gimzzy'de ortam değişkeni kalır. Test güncellendi.

## v0.5.3 (07.12) — Yiğit: Resmi OptiScaler (`v0.9.5`) + DelusionFix (`v1.6.0` 8 GB VRAM & CPU) + ekstra çözünürlükler
- **DelusionFix (`DelusionalWizard/DelusionFix`) Modlar Merkezi'nde (`src/modlar.rs`, `ui/modlar.slint`)**:
  - Resmi `DelusionFix8GB.zip` (UMFIX 8 GB düşük VRAM modu, AVX2 doku çözme, CPU/takılma optimizasyonu) tek tıkla
    resmi `larp` paketine kurulur; `options.ini`, kayıtlar ve önbelleğe dokunmaz.
  - İlk kurulumda orijinal `bin\larp.exe` ve `bin\shader-replace` otomatik yedeklenir; tek tık **Aç/Kapa (toggle)**
    veya **Kaldır** orijinal `larp`'ı kayıpsız geri yükler. Gimzzy ve özel portlara kurulum güvenlik için engellenir.
  - Özel kapak görseli (`ui/img/mod_delusionfix.png`) ile Modlar Merkezi tam 3×2 dengeli ızgara oldu.
- **Resmi OptiScaler (`optiscaler/OptiScaler`) Modlar Merkezi'nde (`src/modlar.rs`, `ui/modlar.slint`, `Cargo.toml`)**:
  - Saf-Rust `.7z` desteği (`sevenz-rust2`) eklendi; resmi `Optiscaler_0.9.5-*.7z` paketi dış program gerektirmeden
    SHA-256 doğrulamalı indirilip açılır.
  - `OptiScaler.dll` → `bin\dxgi.dll` + DX12 FSR 3.1/4, XeSS 2, Nukem `dlssg_to_fsr3` ve `fakenvapi` dosyaları
    kurulur (`D3D12_Optiscaler/D3D12Core.dll` ve Vulkan DLL'leri güvenli olarak atlanır).
  - `OptiScaler.ini` larp uyumlu ayarlarla (`FsrAgilitySDKUpgrade=false`, `Dxgi=false`, `EnableHotSwapping=true`,
    `OverlayMenu=true`) hazırlanır; tek tık Aç/Kapa (toggle), Ayar (`OptiScaler.ini`) ve HelixSR FG / Menyoo DX12
    `dxgi.dll` çakışma korumasıyla çalışır.
  - Özel kapak görseli (`ui/img/mod_optiscaler.png`) eklendi; "Tümü" ve "Kare Üretimi" filtrelerinde görünür.
- **Ekstra ara çözünürlükler (`src/secenek.rs`, `src/grafik.rs`)**: `Grafik → Ana ayarlar → Çözünürlük` listesine
  `960×540`, `1024×576`, `1366×768` ve `1600×900` eklendi; VRAM tahmin modeli alt çözünürlükleri de hesaplar.

## v0.5.2 (07.12) — Yiğit: Gerçek larp/Gimzzy shader & VICBLOB1 önbellek aktarımı
- **Önbellek aktarımı yükseltmesi (`src/bakim.rs`)**:
  - `larp` ve Gimzzy'nin asıl derlenmiş shader (`cache\shaders\00..ff\<62hex>`) ve `VICBLOB1` pipeline
    (`cache\pipelines\blobs*\00..ff\<30hex>`) dosyaları uzantısız hex-hash olduğu için önceki sürüm bunları
    atlıyordu. Artık hem uzantısız hex-hash dosyaları hem `drawn-pipelines.txt` / `quad-pipelines.txt`
    aktarılıyor, `dstorage` / `images` gibi geçici klasörler atlanıyor.
  - Gimzzy (`blobs\`) ↔ resmi larp (`blobs-windows-v1-*\`) blob klasörü otomatik eşlenir; hedefte aynı
    boyutta mevcut hex-hash dosyaları tekrar kopyalanmadan atlanır.

## v0.5.1 (07.12) — Kapsamlı QA hata avı ve düzeltmeleri (yayın öncesi sıfır-hata doğrulaması)
- **Türkçe pano kopyalama düzeltmesi (`src/bakim.rs`)**: `clip.exe` yerine doğrudan Win32 `CF_UNICODETEXT`
  (UTF-16LE + CRLF) kullanımına geçildi; "Gizli özet kopyala" düğmesi artık `ş, ğ, ü, ö, ç, İ, ı` karakterlerini
  bozmadan (mojibake olmadan) panoya yazar.
- **VRAM tahmin modeli düzeltmesi (`src/grafik.rs`, `ui/grafik.slint`)**: `texture_detail` ve gerçek `rt_*` gölge
  anahtarları kullanılacak şekilde düzeltildi; `vram-uyari` ve `mesaj` kutularının yüksekliği dinamik yapılarak
  uzun uyarılarda ilk ayar satırının üstüne binme ihtimali sıfırlandı.
- **Eski kurulum temizleyici ve pencere cilası (`src/bakim.rs`, `ui/app.slint`, `src/main.rs`)**:
  - Açıldıktan sonra İndirilenler/Masaüstünde kalan eski larp/Gimzzy `.zip` kurulum dosyaları da güvenle
    listeleniyor (aktif paket ve oyun dosyaları kesin korumalı); tarama açılışta başlar.
  - Eski kurulumlar penceresindeki "Göster"/"Sil" ("Show"/"Delete") düğmeleri sağa yaslı dinamik yerleşime
    alındı, hata mesajı kırmızı renkle ayrıldı ve tüm açık pencerelere `Esc` ile kapatma eklendi.
- **Güncelleme elle yenileme önbellek atlama (`src/indir.rs`, `src/main.rs`)**: 15 dk GitHub API önbelleği
  korunurken kullanıcı yenile düğmesine bastığında taze sürüm sorgulanır (403/429 gelirse yine önbelleğe düşer).
- **UI & çeviri düzeltmeleri (`ui/app.slint`, `ui/tuslar.slint`, `ui/turkce.slint`, `dil/en/LC_MESSAGES/rampa.po`)**:
  - `Oyna` sayfasındaki `SİSTEM KONTROLÜ` tam 6 satıra oturtuldu (altta yarım kesik satır kalmaz); önbellek
    yüklenirken baştaki tek `·` yerine `"hesaplanıyor…"` gösterilir.
  - `turkce.slint` sabit `"bakılıyor…"` metni `@tr` yapıldı, eksik EN çeviriler tamamlandı (0 eksik çeviri).
  - Özel port exe seçildiğinde `modlar_yaz` anında güncellenir; 3 yeni birim testi eklendi (69 geçti, 0 hata).

## v0.5.0 (07.12) — Yiğit: Vertex seviyesi sistem/bakım/mod özellikleri + tam UI cilası + Gimzzy Tek Tık Optimize düzeltmesi
- **Tek Tık Optimize & Gimzzy Shader Heap düzeltmesi (`src/larp.rs`, `src/main.rs`)**:
  - Kök neden: Gimzzy `larp.exe`'de `nv-profile` alt komutu yok; paket `bin\nvidia-profile.ps1` kullanıyor. Rampa
    `larp.exe nv-profile` çağırdığı için Gimzzy'de hep `ayarsız` ve `"Windows izni verilmedi"` diyordu.
  - Düzeltme: `Paket::shader_heap()` ve `Paket::shader_heap_ayarla()` artık `bin\nvidia-profile.ps1` varsa onu
    (`-Status` ve yönetici olarak uygulama), resmi larp'ta `larp.exe nv-profile` kullanır. `optimize()` artık
    Gimzzy ışın izleme/grafik seçeneklerini ve çakışan grafik ayarlarını da düzeltir.
- **GitHub API 15 dk önbelleği (`src/indir.rs`)**: Sürüm sorguları 15 dk önbelleklenir ve rate-limit (403/429)
  gelirse eski önbelleğe düşer → `"GitHub şu an çok istek aldı"` hatası engellendi.
- **Vertex Launcher eşdeğeri yeni özellikler (`src/sistem.rs`, `src/grafik.rs`, `src/modlar.rs`, `src/bakim.rs`)**:
  - **Derin sistem kontrolü**: Windows **HAGS** (DLSS FG için şart, tek tık Windows Grafik Ayarları), **Sanal Bellek
    (Page File)** boyutu kontrolü (tek tık Performans Seçenekleri), **AVX2** işlemci kontrolü, **GPU sürücü sürümü**.
  - **VRAM bütçe taşma uyarısı** (`ui/grafik.slint`): seçili ayarların tahmini VRAM'i kartın %90'ını aşarsa uyarı.
  - **Modlar Merkezi — Aç/Kapa (Toggle) & Ayar düğmesi** (`src/modlar.rs`, `ui/modlar.slint`): kurulu modu
    kaldırmadan geçici kapatma (`.dll`/`.asi` ↔ `.kapali`) ve modun `.ini`/`.json` ayarını tek tık açma.
  - **Shader / Pipeline Önbelleği Aktarma** (`src/bakim.rs`): eski larp / Gimzzy / Vertex klasöründen önbellek taşıma.
  - **Eski Kurulum Temizleyici** (`ui/app.slint`, `src/bakim.rs`): aktif paket dışındaki eski larp/Gimzzy klasör ve
    zip'lerini güvenle listeleyip silme (aktif paketi ve oyun dosyalarını korur).
  - **Gizlilik maskelemeli teşhis özeti** (`ui/rapor.slint`, `src/bakim.rs`): kullanıcı adı ve yolları `<KULLANICI>`
    / `<OYUN>` olarak maskeleyip Discord için tek tık panoya kopyalama.
- **UI cilası (`ui/app.slint`, `ui/ortak.slint`, `ui/sistem.slint`)**:
  - Üst çubuktaki `port-cip` açılır oku (`▾`) artık kapsülün dışına taşmıyor, içinde hizalı ve keskin.
  - `Tus` bileşeni ve `Kart.rozet-x` hizalamaları düzeltildi; `Oyna` ve `Sistem` sayfalarındaki `KALKIŞ KONTROLÜ`
    kaydırılabilir yapıldı (alt karta asla binmez); `Sistem` sol sütun metni sağ karta değmiyor; son Slint derleme
    uyarısı (`ui/app.slint:575`) giderildi → 0 Slint uyarısı.

## v0.4.2 (07.12) — Yiğit: Tuş düzeni Gimzzy `bin\bindings.ini` eşitlemesi, Sağ ok ve Sağ çubuk (R: I/J/K/L) düzeltmesi
- Kök neden:
  1. Rampa'nın Tuşlar sayfası yalnız resmi larp'ın `controls.ini` dosyasını okuyup yazıyordu; Gimzzy ise
     `controls.ini` yerine `bin\bindings.ini` (`LARP_MNK_BINDINGS`) okuyor ve stok dosyada `DpadRight = E`
     satırında `Right` (Sağ ok) tuşu hiç tanımlı değil.
  2. Gimzzy'nin stok `bin\bindings.ini` dosyasında sağ analog çubuk (`LookUp`/`LookDown`/`LookLeft`/`LookRight`)
     hiç bağlı değildi; `NativeAim = 1` açıkken minigame'lerde (çekici, kilit açma vb.) `[◀ R]` sağ çubuk
     hareketi klavye/fare ile yapılamıyordu ve oyun içinde Xbox `[◀ R]` ikonu kalıyordu.
  3. Oyun açıkken yapılan tuş değişikliği "oyun kapanınca yazılır" demesine rağmen `oyun_bitti` tarafından
     diske yazılmıyordu; `Sağ Shift`, `Sağ Ctrl`, `AltGr`, `Delete`, `Insert`, `End` ve `F1–F12` tuşları da
     `tus_adi` tarafından reddediliyordu.
- Düzeltme (`src/tus.rs`, `src/main.rs`, `ui/tuslar.slint`, `ui/app.slint`):
  - `TUSLAR` listesine **Sağ çubuk yukarı / aşağı / sol / sağ (`I / K / J / L`)** eklendi (çakışmasız;
    `bin\bindings.ini` içine `LookUp/LookDown/LookLeft/LookRight` olarak yazılır → hem minigame'de çalışır hem
    `rampa-tuslar` DLL oyun içinde `[J]` gibi klavye simgesini çizer).
  - `tus::oku` / `tus::yaz` artık `bin\bindings.ini` varsa onu da (fare tıkları `Mouse1`/`Mouse2`/`Mouse3`,
    tekerlek `WheelUp`/`WheelDown`, `G` ve `C` ikincil bağları korunarak, `DpadRight = E, Right` ve çift `B`
    satırını tek satırda birleştirerek, `Sensitivity` ve `InvertY` / `NativeAim` ile) okuyup yazıyor (ilk yazışta
    `bin\bindings.ini.rampa-yedek` alır; `oyunu_baslat` eksik bağ varsa bir kez otomatik tamamlar).
  - `tus_bekliyor` bayrağı eklendi; `tus_adi` + `gorunen` genişletildi; Esc iptalinde bilgi mesajı temizlenir.
  - Yeni test: `tus::test::gimzzy_bindings_oku_yaz_ve_sag_ok_koruma`.

## v0.4.1 (07.12) — Yiğit: Modlar Merkezi kartlarına önizleme görselleri
- Modlar Merkezi (`ui/modlar.slint`, `ui/img/mod_*.png`): her mod kartının üstüne tam genişlikte kapak görseli eklendi
  (`Kerosene`, `Protagonist Swap`, `Menyoo DX12` ve `VISE` için resmi mod ekran görüntüleri/banner'ları; `MFG Unlocker`
  ve `HelixSR FG` için koyu/neon temalı özel kapaklar). Durum rozetleri, kısayol tuşu ve GitHub düğmesi görsel üstünde
  koyu cam kapsüllerle okunaklı yerleştirildi; alt gövdeye yumuşak degrade geçiş eklendi.

## v0.4.0 (07.12) — Modlar Merkezi (Kerosene, Protagonist Swap, Menyoo DX12, VISE) + Evrensel Çakışmasız Mod/Tuş Yükleyici
- Yeni veri-güdümlü Modlar Merkezi (`src/modlar.rs`, `ui/modlar.slint` baştan yenilendi): kaydırılabilir 2 sütunlu
  kart ızgarası, kategori filtreleri (Tümü / Oynanış & Menü / Kare Üretimi / Kurulu), hedef port/klasör rozeti,
  Mods klasörü kısayolu, GitHub linki, SHA-256 doğrulamalı tek tık Kur/Güncelle/Kaldır, JSON iz dosyaları (kaldırınca
  sıfır artık, güncellemede kullanıcı ayarları korunur).
- İlk topluluk modu seti: **Kerosene** (`ACDevkit/Kerosene`, F5/F6/F7), **Protagonist Swap** (`Sweet-Victory/protagonist-swap-mod`,
  F5, `mods\protagonist-swap.dll` olarak kurulur → Türkçe Yama `winmm.dll` ile sıfır çakışma!), **Menyoo DX12**
  (`joeplenty/menyoo-dx12`, F7, `dxgi.dll` çakışma korumalı), **VISE** (`letilav0/VISE`, F8/Insert) + mevcut
  **MFG Unlocker** ve **HelixSR FG**.
- `rampa-tuslar` v2 (`tuslar/`): tek ortak `bin\xinput1_4.dll` yükleyicisi hem `bin\vise_core.dll` (`vise_core_bootstrap`)
  hem `mods\*.dll` (önce `ViceHook.dll`, sonra diğerleri: `protagonist-swap.dll` vb.) yükler → Türkçe Yama + Kerosene
  + Protagonist Swap + VISE + Klavye Tuş Simgeleri aynı anda çakışmasız çalışır.
- Yeni Gimzzy/larp sürümlerine ve diğer portlara dayanıklılık: `RAMPA_TUSLAR=1|0` ile yeni sürümler kendi simgesini
  çizerse çift kanca olmaz; komut satırında `run <exe>` yoksa bile (Darner, VIctory, Vertex, özel port) bellekte
  PE başlığı + `string_assign` (+`0xebba60`) kod imzasıyla oyun görüntüsü bulunur; hem `bindings.ini` hem `controls.ini`
  okunur; `Port::Ozel` için Darner/VIctory/özel port `mods\` hedefleri ve `xinput1_4.dll` desteği eklendi.

## v0.3.16 (07.12) — Yiğit: üst çubuğa Discord ikonu
- Üst sağ çubukta `port-cip` (`larp …`) rozetinin hemen soluna tıklanınca `https://discord.gg/ssYqQsQ3gp` adresini
  açan Discord ikonu düğmesi eklendi (`ui/app.slint` `discord-tus`, `src/main.rs` `on_discord_ac`). Yeni sürüm
  rozeti (`rampa-yeni`) çakışmayacak şekilde onun soluna yaslandı.

## v0.3.15 (07.12) — Gimzzy klavye tuş simgeleri (`rampa-tuslar` xinput1_4 proxy DLL)
- Kök: Gimzzy 3.0.0 larp.exe bu oyun build'ini tanımadığı ("build unknown") için larp'ın kendi prompts kancası hiç
  kurulmuyordu; klavye kullanıcısı Xbox simgeleri (Y/A) görüyordu.
- Yeni crate `tuslar/` (`rampa-tuslar`, bağımsız workspace, `panic = "unwind"`, GPL-3.0-or-later): `larp-src`
  commit `0890fd3` (`larp-core`, `larp-formats`, `larp-game/src/prompts/font.rs`) üstünden `KeyCaps` çizici +
  System32 `xinput1_4.dll` tam proxy'si (7 isimli + 7 ordinal-only export). `DllMain` yalnız worker thread başlatır;
  disk exe BLAKE3 (`b99f876b…`) + PE başlık doğrulaması, `VirtualQuery` + `ReadProcessMemory` ile eşlenmiş görüntü
  bulma, `base+0x62f3388` slot'una tek 8-bayt atomik (`compare_exchange`) `movie_address` kancası (`string_assign =
  +0xebba60`), tüm FFI gövdesi `catch_unwind` korumalı. Tuşlar `LARP_MNK_BINDINGS` / `bin\bindings.ini`'den okunur.
  Log: `%LOCALAPPDATA%\Rampa\tuslar.log`.
- Rampa (`build.rs`, `src/baslat.rs`): `rampa_tuslar.dll` gömülü (`include_bytes!`). Klavyeyle oynayan kullanıcıda ve
  `bin\larp.exe`'de `"Keyboard key caps"` yoksa `bin\xinput1_4.dll` yazılır (aynıysa yazılmaz); koşul yoksa ve dosya
  bizimkiyse (`"rampa-tuslar"` imzası) silinir; yabancı `xinput1_4.dll`'e dokunulmaz.
- Kanıtlı: `tuslar` 5/5 (0 uyarı, 361.5 KB), Rampa 60/60 test (yeni `tus_simgesi_dll_kosul_ve_koruma` dahil); resmi
  larp 1.2.2 (`sahte_larp\bin\larp.exe`) ile Rampa DLL koymadı; canlı Gimzzy 3.0.0 başlık ekranında `HESAP SEÇİCİ [F]`
  ve `PLAYER [↵]` simgeleri görüldü (`bin\winmm.dll` ve `bin\mfg\` korundu).
- KANITLANMADI: fiziksel XInput oyun koluyla canlı oynanış (kol bağlı değildi; proxy `XInputGetState(0)` System32'ye
  ulaşıp `1167` döndü).

## v0.3.14 (07.12) — Yiğit: "larp'ın framegenini kökten değiştirme, presetleri adamların kendi ayarlarıyla yap"
- Kanıt: Redoxicate (larp AMD) Rampa'dan açınca kare üretimi yanıp söndü, elle normal; Grafik → Klasik'le düzeldi
  → sebep Rampa'nın settings.ini'ye yazdıkları.
- Hazır ayar artık yalnız upscaler_mode, texture_detail ve oyunun kendi low/medium/high/ultra kalite basamakları.
  upscaler / frame_generation / frame_generator / reflex yazılmaz. Eski elle sayılar (grafik::ESKI_ELLE: lod 0.25,
  su yansıması 256, gölge 0, MSAA/RT aç-kapa …) hazır ayar seçilince "default"a döner. Klasik ayrıca ölçekleyici
  ve kare üretimini de varsayılana alır (KLASIK_EK).
- Oyna ve kurulum sihirbazı kare üretimi / üretici / ölçekleyiciyi kendiliğinden "düzeltmez": yalnız bildirim;
  düzeltme Grafik → Düzelt ile (kullanıcı basarsa). MFG/HelixSR kaldırınca yapılan uyum düzeltmesi kaldı
  (kullanıcının kendi işlemi).
- Gimzzy simge kök nedeni (larp kaynağı, crates/larp-game/src/lib.rs KNOWN_BUILDS): larp bu oyun build'ini
  (blake3 b99f876b…) "Xbox Series master" diye tanır ve prompts kancasını yalnız tanınan build'de kurar
  (apps/larp/src/run.rs `if let Some(b) = build`). Gimzzy 3.0.0 aynı build için "build unknown" yazıyor (exe'de
  build etiketi yok) → kanca hiç kurulmuyor. Düzeltme Gimzzy'nin build tablosunda; Rampa ayarla açamaz.
- KANITLANMADI: AMD'de yeni hazır ayarla yanıp sönmenin bittiği (Redoxicate'in Patates'i yeniden denemesi lazım).

## v0.3.13 (07.12) — Yiğit: kayıt dışa aktarma / zip'ten alma
- Kayıtlar penceresi: "Dışa aktar (zip)" (kayit::zip_yaz: saves\… → zip, geçici dosya, dosya sayısı zip'ten geri
  okunup doğrulanır; varsayılan yer Masaüstü, larp-kayit-<tarih>.zip, Gezgin'de seçili açılır) ve "Zip'ten al…"
  (kayit::zipten_al: %TEMP%'e açar, zip-slip ve 20.000 dosya / 4 GB sınırı, en yeni kaydı aktar ile alır; mevcut
  kayıt önce yedeklenir). Test: zipe_aktarilir_zipten_alinir (gidiş-dönüş, yedek, ../ girdisi, boş paket).
- Gimzzy klavye simgeleri: 07.12 07:05 oturumunda da larp'ın prompts kancası hiç log yazmadı (Rampa key_icons=on
  veriyor). Gimzzy CHANGES: "Fullscreen was played and works. NOTHING ELSE ... HAS BEEN MEASURED". Sorun Gimzzy
  larp.exe'de; Rampa'dan düzeltilemez. Tuşlar bindings.ini'den çalışır (Y=F, A=Enter, X=Space).

## v0.3.12 (07.12) — Yiğit: Rapor'da 60 fps'li yerler sayılmasın (build başına fps testi), MFG "0x87", simgeler
- Rapor/tahmin yalnız açık dünya: rapor::DUNYA_CIZIM = 1500 çizim/kare (eski 500). Ölçüm (3070 Ti Laptop, Gimzzy
  ve v1.1.10 logları): < 500 menü 60+ fps, 500-1500 iç mekân/geçiş ~27, ≥ 1500 açık dünya 16-25. gecmis::olcum_mu
  (cizim ≥ 1500) Rapor satırlarını, özetini, grafiğini ve tahmini süzer; eski menü kayıtları (60/60/47/56) gizlendi.
  Rapor'a BUILD sütunu (Kayit.larp), başlık "DÜNYA FPS". Son oturum kartı dunya_fps gösterir.
- v0.3.11'in YANLIŞI geri alındı: larp host fps'i oyunun kendi kareleri, kare üretimi sayılmaz (2x açıkken dünya
  15-35 göründü). ort_fps artık bölünmez; fg sütunu yalnız bilgi. 06.12'nin 56'sı FG değil 582 çizimlik iç mekândı.
- Gimzzy MFG Unlocker menü tuşu F24 (135) → F7 (118): mod adı olmayan tuşu "0x87 tuşuna basın" diye gösteriyordu;
  larp'ın kendisi de "F7 opens its menu" der. settings.ini'de kalan eski `keyboard_prompts` satırı silinir.
- KANITLANMADI: Gimzzy 3 klavye simgeleri. Rampa key_icons=on ve LARP_KEY_ICONS=on veriyor (play.log "fixed by the
  environment: key_icons=on"), ama 07.12 06:26 oturumunda larp'ın prompts kancası hiç log yazmadı ("prompts: ..."
  satırı yok), başlık ekranı Xbox simgeli. Kanca larp'ın içinde; dünyaya girince log tekrar bakılacak.

## v0.3.11 (07.12) — Yiğit: hazır ayar önerisi yanlış, Gimzzy'de Xbox tuşları, fps 15-20
- Öneri tavanı (tahmin::tavan): kart belleği <5.5 GB → Patates, <9.5 → Performans, <11.5 → Dengeli, <15.5 → Kalite;
  RAM <13 → Patates, <30 → Performans. Kök: öneri yalnız fps'e bakıyordu, 3x kare üretimiyle ölçülen 56 fps'i
  ölçekleyip 8 GB / 16 GB bilgisayara Kalite öneriyordu. Hazır ayar açıklamaları ve gerekçe satırları aynı eşiklerde.
  Tavan üstündeki ayarda uyarı + %15 düşük tahmin.
- (YANLIŞTI, v0.3.12'de geri alındı) fps'i kare üretimi çarpanına bölme. oturumlar.tsv'ye 10. sütun "fg" kaldı.
  Dayanak 24 → 17.5 (Yiğit: bizim bilgisayar Patates'te 15-20).
- Gimzzy 3 tuş simgeleri: ayar adı `key_icons` / LARP_KEY_ICONS (log: "unknown key `keyboard_prompts`"). Rampa
  larp.exe'de LARP_KEY_ICONS varsa yeni adları verir, yoksa Gimzzy 2'nin eskilerini.
- KANITLANMADI: oyunda klavye simgeleri (Gimzzy 3, yeniden başlatınca yüklenir).

## v0.3.10 (07.12) — kayıt aktarma (Discord Redoxicate), larp 1.2.x, Gimzzy 3.0.0, Modlar metinleri
- Kayıtlar (kayit.rs): larp kaydı `<data>\7952987A\saves`. Paket kartında "Kayıtlar" satırı + düğmesi → pencere:
  bu paketin kaydı, bilgisayardaki diğer kayıtlar (Rampa'nın bulduğu larp paketleri + bilinen başlatıcı evleri:
  %LOCALAPPDATA%\CNF-Larp-AMD, CNF-Larp, larp, Darner, Vertex; %APPDATA%\GimzzyLarp…) ve Rampa yedekleri.
  "Bunu al" mevcut kaydı yedekleyip seçileni koyar (dolu pakette iki tık onay); "Klasör seç…" ile herhangi bir
  klasörden. Kopya tam değilse hiçbir şey değişmez (saves.rampa-yeni → yer değiştirme).
- Otomatik yedek: her Oyna'da (değişmediyse alınmaz), son 15, %APPDATA%\Rampa\kayit-yedek\<unix>-<neden>\saves.
- Kaldığın kayıt (Yiğit: "gimzzy build'iyle girdim eski save'den başladı"): rampa.ini `son_kayit` = en son Oyna'nın
  kayıt klasörü. Oyna'da ve paket değişiminde o kayıt şimdikinden (>60 sn) yeniyse getirilir, şimdiki yedeklenir.
- larp 1.2.0/1.2.1: NVIDIA zip adı "-windows-FULL/UPDATE.zip" oldu ("nvidia" yok) → Rampa NVIDIA'yı 1.1.12'de
  bırakıyordu; sec() iki adı da alır. UPDATE zip bin\shader-replace'in tamamını taşır: güncellemede eski klasör
  kenara alınır (1.1.12'den kalan 4 yama silinir), hata olursa geri konur. BUILD.txt "Shader Cache Impact/Compatibility"
  NONE değilse bildirimde "ilk açılış birkaç dakika" uyarısı. Gerçek zip'lerle denetlendi: FULL ile UPDATE farkı
  yalnız dlss/fsr/D3D12/vcruntime (1.1.10 ile birebir aynı), options.ini aynı.
- Gimzzy 3.0.0: launch.ps1 bin\extra-env.txt'i okuyor (LARP_OWNED = Ultimate/Vice City kimlikleri) ve MFG DLL'ini
  LARP_MFG_UNLOCKER_DLL'e veriyor; Rampa ikisini de paketin launch.ps1'ine bakarak aynı yapar (Gimzzy 2 eski adla).
- Modlar adımları paket/karta göre: larp RTX 40/50 (yerleşik, F10), larp RTX 20/30 (Backspace menüsü), Gimzzy
  (menü kapalı, F10 → MFG unlocker). HelixSR Gimzzy'de kapalı (denenmedi).
- KANITLANMADI: gerçek oyunda kayıt aktarıldıktan sonra yükleme (kayıt biçimi aynı klasör adıyla; dosyalar birebir).
- Açık: Redoxicate "Rampa'dan açınca FG patlıyor" — ortam launch.ps1 ile aynı, log istenmeli.

## v0.3.9 (06.12 21:20) — Discord mehmett: RTX 40'ta "MFG kullanılamıyor"; larp 1.1.12 BUILD.txt
- MFG, RTX 40/50: Rampa artık dış MFG Unlocker indirmez; "Tek tıkla aç" yalnız larp'ın yerleşik açıcısını açar
  (iz bin
ampa-mfg-yerlesik.txt → LARP_MFG_UNLOCKER=1) + DLSS 3x. Kök: larp bin\mfg'de DLL görünce yerleşik yolu
  bırakıp dış modu yüklüyor (mods.rs should_use_builtin_unlocker); Rampa RTX 40'ta da DLL kuruyordu. Oyun açılırken
  Rampa'nın eski DLL'i kaldırılıp yerleşiğe geçilir (bildirimle). Gimzzy'ye dokunulmaz. Test rtx40_yerlesik_eski_dllyi_kaldirir,
  ekran RAMPA_TEST_KART="NVIDIA GeForce RTX 4070" (ekran_mfg40.png).
- larp 1.1.12 BUILD.txt "Larp Community Enhanced Fork v1.1.12 (…)": Rampa sürümü "Community" okuyordu (rozet yanlış,
  güncelleme denetimi bozulurdu). build_surumu ilk v+rakam parçasını alır (paket + zip). Ekranda v1.1.12, yeniden indirme yok.
- Yan kanıt: sahte pakette otomatik larp güncellemesi 1.1.11 → 1.1.12'yi kurdu, bin\shader-replace
vidia-od dahil.
- Shader belleği: Rampa larp'ın kendi "larp.exe nv-profile --mb 1024" komutunu yönetici izniyle çalıştırır (larp belgesi
  2048 genel, 1024 8 GB için der). Değişmedi.

## v0.3.8 (06.12 21:10) — larp v1.1.12 uyumu
- larp 1.1.12 F10 → Controls'a profil (Modern/Classic/Custom), walk/horn/radio_wheel/headlights ve başka ayarlar
  ekledi; Rampa Tuşlar'da bir şey değişince controls.ini'yi baştan yazıp bunları siliyordu. Artık yalnız kendi
  anahtarlarını yerinde günceller, gerisi kalır (test yaz_oku_ve_f10_dosyasi). Profil larp'ta tuşlardan çıkarılır.
- Kontrol edildi (larp v1.1.12 kaynağı, salt okuma): Rampa'nın verdiği ortam değişkenleri hâlâ okunuyor
  (Gimzzy'ye özel 4'ü hariç, onlar Gimzzy'nin eski larp'ında); UPDATE zip'teki yeni bin\shader-replace
vidia-od  alt klasörü Rampa'nın açıcısıyla çıkar; shader önbelleği uyumlu (yeniden derleme yok).
- Açık: Rampa LARP_PROMPTS'u hep veriyor, larp F10'daki "prompts" seçimini ezer (eskiden beri).

## v0.3.7 (06.12 20:45) — Yiğit: "helix sr fg ekle" (Discord semiadam: 3070 Ti'de 4x'e kadar)
- Modlar: sağdaki "Bakımda" kartı yerine "HelixSR FG (deneysel)": tek tık kur/kaldır/güncelle. Kaynak lonewolf0622/HelixSR
  son sürüm zip'i (v3.4.1, 295 MB), GitHub SHA-256 ile doğrulanır; içinden yalnız helixsr-scaler/ alınır:
  OptiScaler.dll → bin\dxgi.dll, OptiScaler.ini (semiadam ayarları: FGInput=nvngxfg, HelixSR-FG, Dxgi=false,
  FsrAgilitySDKUpgrade=false …), OptiScaler\ klasörü; iz bin
ampa-helixsr.txt. larp'ın D3D12Core'una dokunmaz.
- Kurunca larp ayarı: upscaler dlss, frame_generation 3x, frame_generator dlss. Başlatırken LARP_FG_BACKEND=ngx.
  Kuruluyken kart RtxYeni sayılır (MVFG/FSR kuralı ezmesin); kaldırınca tutarlılık kartına göre düzeltir.
- MFG Unlocker ile karşılıklı dışlama; başka modun dxgi.dll'i varsa kurmaz. Kart: yalnız RTX 20/30 (40/50'ye gerek yok).
- Kanıt: 54 test (sahte zip + gerçek zip --ignored: kur/ini/kaldır, bin boş kalır); uygulama içi uçtan uca (sahte larp
  klasörü, RAMPA_TEST_HELIX=1): indirdi, doğruladı, kurdu, settings.ini dlss 3x (ekran_helix2.png).
- KANITLANMADI: oyunda gerçek kare üretimi (Yiğit oyundaydı); Yiğit/Discord deneyecek.

## v0.3.6 (06.12 20:05) — Yiğit: "klasik ayarı koy", "hepsini yayınla, yatıyorum"
- Grafik: "Klasik" satırı (Ultra'nın altında): Rampa'nın yönettiği bütün anahtarlar default; Gimzzy'de ray_tracing full,
  graphics default. Seçiliyse rozet "Klasik". Ekranda görüldü (ekran_036.png), test klasik_her_seyi_varsayilana_alir.
- Grafik: "Sürüşte shader bekleme" → LARP_PIPELINE_WAIT_MS (Varsayılan / 4 / 8 ms; larp'ın resmi opt-in'i, Discord önerisi).
- Takılma teşhisi: oyunun diski SSD ise "Diskten yükleme" yerine "Akış takılması" (VRAM sınırı/doku önerisi);
  disk türü Get-Partition → Get-PhysicalDisk MediaType (bu PC: SSD).
- MFG ekranı: RTX 40/50'de Backspace yerine F10 → Kare üretimi.
Sıradaki: kayıt yedekle/geri yükle/içe aktar (Yiğit "save olayı"), Streamline ayrı kur düğmesi, Vertex incelemesi.

## v0.3.5 (06.12 19:40) — Discord: FG bozuk (4060), RX 7700 XT "?", tahmin yanlış
- Tahmin: oturum ölçümü yalnız dünyada (≥500 çizim/kare, ≥10 fps, derleme yok) pencerelerden; eski kayıtlarda cizim<500 sayılmaz.
  Ekranda görüldü: Patates ~24 önerilen (önce menüdeki derleme oturumu 60 fps "ölçüm" → Ultra öneriyordu).
- FG: hazır ayarlar frame_generator=default yazar (adı verilen üretici başarısız olursa larp FG'yi kapalı bırakır);
  RTX 40/50'de MFG kurulu olsa da yalnız LARP_MFG_UNLOCKER=1 (1.1.10+ yerleşik; dış DLL + Streamline yerleşiği eziyordu);
  F10 fg_backend=streamline ama sl.interposer.dll yok → açılıştan önce default'a alınır.
  4060'ta gerçek FG DENENMEDİ (kartım 3070 Ti); Yiğit'in v1.1.11 açılışında FSR FG "on, 2x".
- AMD: kayıt defteri boşsa Win32_VideoController; RX belleği adından (7700 XT 12 GB). Gerçek AMD'de DENENMEDİ.
- Güncelleme denetimi 15 dk'da bir.
Sıradaki: "Klasik" (oyunun kendi ayarı) hazır ayarı, ayrı "Streamline kur" düğmesi, Vertex incelemesi.

## v0.3.4 (06.12 19:20) — Yiğit: "ayarlar kayıtlı kalsın yeni buildlere geçince", "fg çalışmıyor mu"
- Yeni larp klasörüne geçince (seçici / Paket değiştir / klasör seç): settings.ini (aynı tür) ve saves eskisinden kopyalanır,
  yenisinde varsa dokunulmaz, eskisi silinmez (test yeni_pakete_ayar_ve_kayit_tasinir).
- Rampa'nın kendi larp güncellemesi zaten yerinde: v1.1.11 UPDATE zip'i 254 dosya, hepsi Larp/bin + INSTALL-UPDATE.txt;
  data/, options.ini, controls.ini, cache/ YOK → ayar/kayıt/shader korunur (zip listesiyle kanıt).
- FG: Yiğit'in kendi açılışında "FSR frame generation: on, 2x" (log). Discord ekranı: 6x + üretici varsayılan, RTX 30 → FSR en çok 2x.
  Kural: 3x–6x + (varsayılan/fsr/dlss) + RTX 40/50 değil (MFG yok) → oyun öncesi frame_generator = mvfg (larp: "fsr, mvfg or ditto").
  MVFG'nin oyunda görüntüsü/kalitesi DENENMEDİ.

## v0.3.3 (06.12 19:00) — Yiğit: "otomatik olarak bu 12 olmalı"
- Shader derleme "Otomatik" artık Rampa seçer: RAM ≤ 32 GB → işlemcinin 3/4'ü, 4..12 (Yiğit: 20 iş parçacığı → 12).
  > 32 GB'da larp'a bırakılır; Gimzzy'de otomatikte dokunulmaz (kendi 15'i). "Yavaş (4, larp'ın)" seçeneği eklendi.

## v0.3.2 (06.12 18:45) — larp 1.1.10/1.1.11 uyumu
- larp 1.1.10 16 GB RAM'de shader işçisini 15→4 düşürdü (make.rs memory_cap) → Yiğit'te 60k pipeline saatler sürüyordu.
  Grafik'e "Shader derleme hızı" satırı: Otomatik / 8 / 12 / hepsi → LARP_PRELOAD_THREADS. Varsayılan Otomatik (larp'ın kararı).
- 1:1 fare kapalıyken LARP_MOUSE_CAMERA=stick (1.1.10'da direct varsayılan oldu).
- 1.1.11: drawn-pipelines.txt (önbellekte, Rampa'ya dokunmuyor), çakışma yok. Shader önbelleği 1.1.7+ ile uyumlu.

## v0.3.1 (06.12 18:05) — Discord şikâyetleri, Yiğit: "bi an önce hallet ve update i at"
- Paket seçici: 2+ larp/zip bulunursa sorar (CFN mi Gimzzy mi); her pakette "X GB shader hazır" yazar, larp kartında
  "Paket değiştir". Ekranda görüldü (gerçek PC: Gimzzy-Larp1 4.0 GB + 4 zip). Sebep: Rampa kendi kurduğu/seçtiği
  klasörü açınca oyuncunun CFN klasöründeki derlenmiş shader'lar kullanılmıyordu → baştan derleme.
- Otomatik güncelleme: açılışta + saatte bir bakar; Rampa yenisini indirir, imza doğru ise yeniden açılır; resmi larp
  (Gimzzy değilse) kendiliğinden kurulur. Oyun açıkken / indirme sürerken HİÇBİR ŞEY yapmaz, oyun kapanınca yapar.
  (Gerçek akış henüz bu sürümle uçtan uca denenmedi: v0.3.1 → sonraki sürümde görülecek.)
- İlk açılışta (settings.ini yok) önerilen hazır ayar kendiliğinden yazılır; Gimzzy'de options.ini ışın izleme/grafik de.
  v0.3.0'da Gimzzy ayarı paket\data'ya yazılıyordu, Gimzzy %APPDATA%\GimzzyLarp okuyor → Patates uygulanmamış görünüyordu.
- Gimzzy klavye simgeleri (LARP_KEY_PROMPTS + settings keyboard_prompts), güç modu katmanı, Gimzzy'de larp güncelleme önerisi yok,
  shader kartı ilk açılış. Testler 48/48.
- KALAN (sıradaki sürüm): Gimzzy Tuşlar sekmesi binindings.ini düzenleme (şu an controls.ini = resmi larp), Türkçe yama oyunda testi.

## v0.3.0 (06.12 17:00) — Yiğit: "bir yerde dur, hazır hale getirelim; diğerlerini güncellemeyle atarız"
Kanıtlı: testler 47/47; Series S/X düğmesi → sahte larp'a giden komut (X: --console yok, S: --console series-s);
shader kartı, Sistem kararı, Grafik ek satırları (kaydırmalı), Gimzzy Grafik + "Gimzzy 2.0.0" ekran görüntüleri;
larp-v116\bin eski MFG artıkları Rampa'nın kaldır akışıyla silindi, settings.ini aynı (SHA).
Güncelleme kaynağı: kod reposu ÖZEL olduğu için kullanıcı GitHub API'den sürüm göremez → REPO = lordon1a/rampa-surumler
(herkese açık, yalnız imzalı exe + README). Yiğit "yayınla" dedi → v0.3.0 YAYINDA:
https://github.com/lordon1a/rampa-surumler/releases/latest (taslak değil; oturumsuz API'de görünüyor, rampa.exe özeti
1bbb8220… imzalanan dosyayla aynı). Gerçek güncelleme kanıtı: 0.2.9 kopyası gerçek GitHub'dan 4 sn'de v0.3.0'a güncellendi,
özet yayındakiyle aynı, 0.3.0 olarak yeniden açıldı, rampa.old.exe silindi.
Yayın: araclar\yayinla.ps1 -Taslak $false (PowerShell -Command ile; -File ile bool geçmiyor).
Sonraki güncellemeye kalanlar: aşağıdaki "Sırada" 2-5 (HUD, tuş haritası, kayıtlar/save ekleme, kısayol çipleri).

## Hedef + sıradaki (06.12 16:40, Yiğit'in Vertex/Discord istekleri — HİÇBİRİ UNUTULMAZ)
Yapıldı (kodda, testli, ekranda henüz görülmedi ✓/görüldü 👁):
- ✓ Gimzzy paketi: tanıma (COPYRIGHT-GIMZZY.txt), %APPDATA%\GimzzyLarp data/logs, cache-dir.txt, eski data kopyası,
  options.ini 5 fazladan seçenek → ortam (SUBRENDER_WORKERS, MNK_BINDINGS, PIPELINE_WAIT, RAY_TRACING, GRAPHICS),
  MFG tam yol + RTX40MFG-UI.ini ToggleKey=135, hata paketi logları, hazır ayar → ışın izleme/grafik düzeyi.
- ✓ Grafik ek satırları (secenek.rs): ekran kartı (UserGpuPreferences), ekran modu, çözünürlük/ultrawide, HDR, Gimzzy 5 satır.
- ✓👁 Kendiliğinden kurulum (bul.rs): larp klasörü / İndirilenler-Masaüstü zip'i (açar) / oyun (yanında common.rpf şartı).
  Sanal kullanıcıyla: Gimzzy zip 5 sn'de açıldı, larp bağlandı.
- ✓ "Oynanır mı" kararı (tahmin::karar): Sistem sayfası başlığı + ayrıntı (ayar, fps, FG ile fps, RAM, VRAM).
- ✓ Shader ilerlemesi ayrıştırıcı (baslat::derleme_durumu): toplam/kalan/işçi/hız/ETA.
Sırada:
1. Shader hazırlık kartı (Oyna, oyun açıkken): çubuk + sayılar + ilerledikçe yanan ağ grafiği (Vertex "compiling").
2. HUD bölümü: açılışta performans paneli (perf_overlay), radar boyutu (hud_scale), radar yeri (hud_placement), parlaklık.
3. Tuşlar: klavye + fare haritası, kategoriler, klavyeyle sürüş; Gimzzy bindings.ini.
4. Kayıtlar: kayıt içe aktar (hapishane sonrası save), otomatik yedek her Oyna'da, geri yükle.
5. Oyna: F9/F10/F7 kısayol çipleri; Series S/X seçiminin gerçekten argümana geçtiğini doğrula (ekranda + komut).
6. Çeviriler (eksik.py), eski MFG artıkları (larp-v116\bin), ekran görüntüleri, STATUS, commit/push, receipt.

## Kanıtlı (06.12 v0.2.0)
- `cargo test --release` 36/36. Derleme uyarısız değil ama hatasız (ölü alan uyarıları).
- Ekran görüntüleri TR + EN, gerçek larp 1.1.6 paketiyle: Oyna, Sistem, Grafik (hazır ayarlar + gerekçe + ana/tüm
  ayarlar 105), Tuşlar, Rapor, Modlar (Bakımda). Taşma düzeltildi: sayfa başlığı dikey ortaya kayıyordu (y: 0).
- Uçtan uca (sahte larp.exe + ayrı RAMPA_AYAR_DIR): Rampa'nın kendi başlatıcısı launch.ps1 ile aynı argümanları
  verdi (`run <oyun> --execute --console series-s -- -skipToIIS`), LARP_PROMPTS=keys, LARP_MOUSE_CAMERA=direct,
  LARP_FRAME_RATE=60, cache/data/dlss/fsr yolları. controls.ini yoksa Rampa düzeni yazıldı (hassasiyet 3).
  Oyun kapanınca oturum kaydedildi (7 dk, 31 fps, 5 donma) ve "Neden takıldı?" teşhisi çıktı.
- AMD kartta hazır ayar ölçekleyiciyi FSR yazar (test düzeltildi).
- Yeni: 6 seviyeli donanım notu (Patates…Canavar) + gerekçe, 5 hazır ayar (Patates dahil) fps tahminiyle,
  tüm ayarları uygulamadan değiştirme (bağlı ayarlar otomatik: kare üretimi ↔ ölçekleyici), Tuşlar sayfası,
  takılma teşhisi + RAM yiyenler + Oyna öncesi RAM sorusu, tek tık optimize, önbellek silme (onaylı),
  başka port seçimi, larp kur/güncelle (resmi GitHub, SHA-256), imzalı Rampa güncellemesi, Yardım (9 soru).

- Canlı larp güncellemesi (kopya paket): v1.1.6 → resmi v1.1.8, larp.exe SHA-256 BUILD.txt ile aynı; options.ini,
  controls.ini, game-dir.txt, settings.ini birebir aynı kaldı.
- Rampa kendini güncelleme (yerel sahte sürüm, gerçek anahtarla imzalı): indirildi, yerine kondu, yeni sürüm açıldı,
  rampa.old.exe silindi (silme artık 10 sn yeniden deniyor). İmzası bozuk exe reddedildi, kurulu exe değişmedi.

- Gerçek larp 1.1.6 ile Rampa'dan Oyna: launch.ps1 ile aynı komut, oyun açıkken "OYUN AÇIK", kapanınca oturum kaydı ve
  kapanış açıklaması. Bulunan hata düzeldi: sistem kontrolündeki `larp nv-profile` "oyun açık" sayılıyordu (Rampa'nın kendi
  alt süreçleri artık sayılmaz).
- Simge: exe'ye gömülü (araclar/simge.py, ui/img/simge.ico) ve pencere/görev çubuğu.
- Masaüstü: pil yoksa güç satırında "şarjda" yazmaz; 4060/3060/RX 6600/GTX 1060/4070 Super tahmin testleri.
- Kart belleği sınırı (Grafik): Sınırsız/4/6/8/10/12/16 GB → options.ini stream_budget (1500…7000 MB).
- MFG Unlocker (Modlar): dashdogy/MFG-Unlocker resmi sürümü (SHA-256) → bin\dxgi.dll + rampa-mfg.txt izi; başka dxgi.dll
  ezilmez/silinmez; kuruluyken RTX 20/30'da DLSS kare üretimi "uyumsuz" sayılmaz; "DLSS 3x'e geç". Gerçek GitHub'dan
  indir-kur-kaldır akışı sahte pakette denendi. İnceleme: tek DLL, ağ kütüphanesi yok, gömülü adres yok, imzasız.
- Testler 41/41.

## Kanıtlanmamış
- MFG Unlocker larp içinde çalışıyor mu (larp DLSS'i Streamline'sız, doğrudan NGX ile çağırıyor; mod Streamline ister).
  Oyunda denemek Yiğit'in onayını bekliyor (dışarıdan DLL'i oyuna yüklemek).
- Gerçek larp ile Rampa'dan başlatma ve shader sayacı (yalnız sahte larp ile).
- Gerçek larp denemesinde Rampa "Oyun zaten açık" dedi, oysa larp.exe yoktu: incelenmeli (sistem::surec_var).
- fps tahmini yalnız bu PC'nin ölçümüne dayanıyor; başka donanımda sapabilir (ölçüm geldikçe kendini düzeltir).

## Kanıtlı (önceki)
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

- 07.12 22:40 (kanıtlı): GitHub zip `larp-src` yokken derlenmiyordu (`tuslar` ../larp-src istiyor). `build.rs` artık larp-src yoksa uyarı verip DLL'siz derliyor (`cfg(rampa_tuslar)` yok → `TUSLAR_DLL` boş, xinput1_4 yazılmaz). larp-src'siz kopyada derleme geçti; repoda DLL gömülü, 100 test geçti. Commit/push yapılmadı.

## v0.6.43 (09.12, hazır, Yiğit'in onayı bekleniyor — yayınlanmadı)
- Kanıtlı: portun exe'sindeki ayar kataloğu okunuyor (katalog.rs; larp 1.3.0/1.3.1, dilih 1.2.4.3, VODKA 0.4.7, Gimzzy 4.0.4 exe'lerinde liste çıktı). Tabloda olmayan ayarlar Grafik > Tüm ayarlar > "Portun diğer ayarları"nda; SAS-CNF exe'si bu PC'de yok, denenmedi.
- Kanıtlı: Rapor > Port durumu (PortWatch tracker.json, 15 dk önbellek), Rapor > Canlı log (play.log + .err, arama/kopyala), Son haberler'de kartına uygun port satırı, monitör satırı gerçek ekranlar, HDR10 adı. İki temada + İngilizcede ekran görüntüsüyle bakıldı, 174 test geçti.
- Komut satırı yapılmadı: hiçbir port stdin'den komut okumuyor (exe taraması). Ko-fi: Yiğit "şimdilik olmasın".
- Sürüm notu artık İngilizce (yayinla.ps1 + duyuru/notes_<etiket>.md).
- 09.12 ek (Yiğit): Port durumu portwatch-vi.xyz/data/community.json (sitenin ana sıralaması, Lab testleri); Son haberler'de öteki portların son 3 gün sürümleri + PortWatch lider/aşama değişimleri (haber.rs, api-cache/portwatch-onceki.json); Yardım üstte/yan başlıkta ? simgesi; Görünüm düğmesi yalnız Ayarlar'da; Oyna kontrol şeridi kalktı; MiniXS Doctor'dan çökme nedenleri (pagefile, disk, antivirüs, SM 6.6).
- MiniXS-Launcher'da ses düzeltmesi yok; cızırtı düzeltmesi dilih/VODKA/Gimzzy/MiniXS port kodunda. Resmi larp 1.3.1'de ses tamponu ayarı yok.
- Açık: larp v1.3.1-rc.2 / rc.3-test1 çıktı; eziogg çökmesi orada düzelmiş mi bakılmadı.
- 09.12 akşam: port penceresi baştan (iki bölme: sol portlar, sağ ayrıntı + bu PC'deki sürümler + indir); Port değiştir Gün batımı'nda OYNA altında, Sade'de başlık sağında; üst çip, paket kartı ve Sade yan kutusu kalktı. Konsol: S/X eşleşmesi kodda ve play.log'da doğru (series-s); yanlış olan etiketti (Series S altında kartın kendi belleği yazıyordu) → sabit 8–10 GB / 12 GB+ ve ✓ önerilen (≥11,5 GB → X).
- 09.12 20:52 v0.6.43 YAYINDA (Latest). Port şeridi Gün batımı'nda OYNA satırı genişliğinde, Sade'de yan menüde Oyna'nın üstünde. Tuzak: sürüm notunda düz çift tırnak PS 5.1'de gh argümanını bölüyor ("no matches found") → notlarda “ ” kullan.
- 09.12 21:05 v0.6.44 yayında: kendi güncelleme kontrolü API sınırında (IP başına 60/saat, CGNAT) eski önbelleğe düşüp güncellemeyi göstermiyordu → github.com/<repo>/releases/latest yönlendirmesinden etiket + imzalı indirme (indir_imza_dogrulanacak). Canlı test: bulur, indirir, imza tutar.

## 10.12 — v0.6.51 YAYINDA
- Tuşlar: TrueKeys kuruluysa sağ kart TrueKeys tuşlarını gösterir (src/truekeys.rs): Yürürken / Araçta / Uçak & helikopter, 40 satır; satıra tıkla, tuşa ya da fare düğmesine bas. Yalnız satırın tuşu değişir, yorum/eylem korunur, ilk yazımda truekeys.ini.rampa-yedek. [native] satırları oyun açıkken kilitli. Uçak sekmesinde "nasıl yükselirim" açıklaması.
- Kanıt: 192 test geçti; gerçek truekeys.ini ile 40 satırın hepsi okunup değiştirilebildi (yazmadan). Ekran: iki tema, TR/EN, üç sekme.
- Kanıtlanmadı: tuşa basıp yazdırma akışı elle denenmedi (gerçek dosyaya yazılmadı).
- Kayıtlar: Gün batımında Port değiştir yanında hap, Sade yan menüde kart, paket kartında pembe düğme. Port hapı Oyna darken sürümü kesmiyor.
- Yayın: 193 test, release imzalı; canlı güncelleme testi: v0.6.50 kopyası 15 sn içinde v0.6.51 oldu (hash eşleşti). Not: istemciler güncellemeyi 15 dk önbellek yüzünden en geç 15 dk içinde görür.

## 10.12 20:55 — v0.6.56 (VODKA 0.5.0 uyumu, Menyoo/Başarımlar)
- Kanıtlı: Menyoo DX12'nin dxgi.dll'i "OptiScaler" sözcüğünü 1 kez içeriyor (79 kez menyoo) → OptiScaler sanılıyordu, kart "kurulu değil" + eziogg "elle kurulmuş OptiScaler" uyarısı. Düzeldi; gerçek 0.5.0 klasöründe menyoo kurulu=true.
- Kanıtlı: VODKA güncellemesi Türkçe yama + modları taşımıyordu (eklenti_tasi çağrılmıyordu). Eklendi + açılışta aynı portun önceki klasöründen bir kerelik devral (ayni_port_devral). Gerçek klasörde yama taşındı.
- Kanıtlı: 0.5.0 runtime indirici XeSS ekledi; bende 22 sn. Rampa artık önceki VODKA'nın runtime'larını kopyalar (devral sonrası 2 sn, inen yok), adım+süre gösterir, 20 dk sınırı, D3D12 varsa diğer hata kurulumu durdurmaz.
- Başarımlar: "oyun açık" kontrolü artık yalnız o portta açık oyunda engeller, kapanınca kendisi kurar (sandbox'ta VODKA açıkken kuruldu).
- Kurulumda aynı içerikli dosya için sahte .rampa-yedek açılmaz; paylaşılan yuvada başka modun dosyası onun kapalı kopyasına gider.
- VODKA 0.5.0 kendi MFG Unlocker + XeSS FG getiriyor: XeMFG kartları açıksa uyarı.
- Kanıtlanmamış: kullanıcıdaki takılmanın kesin sebebi (yavaş/kopan bağlantıda sessiz curl tahmini).

## 10.12 21:20 — v0.6.57 (VODKA 0.5.1 kontrolü)
- Kanıtlı: 0.5.1 zip'inde yalnız vodka.exe, vodka-launcher.exe, CHANGELOG değişti; get-runtimes.ps1 ve shader-replace aynı. Exe değişkenlerinden Rampa'nın kullandığı hiçbiri kalkmadı.
- Kanıtlı: Rampa'nın VODKA ortamında eksikler vardı (process.rs v0.5.1 ile karşılaştırma): LARP_XESS_PATH, LARP_XESS_FG (oyun içi frame_generator=xess + 2x-4x → MFG yerine), LARP_NO_TEARING, LARP_ULTRAWIDE, LARP_DS_* (0.4.14'ten beri), subrender 5-8 sıkıştırma. Eklendi, testli.
- VODKA başlatıcısı (Runtimes + PC Setup, v0.5.1 kaynağı) ile denklik: 9 runtime tablosu (DLSS RR NVIDIA'da, INT8 RTX 20/30'da), Sistem'de "VODKA runtime'ları x/y · Eksikleri kur", açılışta eksikleri sessiz tamamlama, VODKA kurulumunda isteğe bağlılar. Sanal bellek kayıt defterinden (yönetimli/elle/kapalı, 36 GB commit kuralı, C: 20 GB) + tek tık "Sistem yönetimli yap" (UAC). RAM <15 GB uyarısı, önbellek diski VODKA'da 20 GB, NVIDIA sürücü eşiği 572.16, 0.5 çökme açıklamaları (1455/llvm OOM, 30 sn bekçi, D3D12 XDXR).
- Kanıtlı: gerçek indirme sandbox'ta (devral 2 sn, DLSSRR tek bileşen 72 sn); Sistem sayfası gizli ekranda 7/9 + Eksikleri kur.
- Kanıtlanmamış: "Sistem yönetimli yap" UAC akışı elle denenmedi (sistem ayarını değiştirir).

## 10.12 22:05 — v0.6.58 (VODKA kayıt klasörü)
- Kanıtlı: Downloads'ta başıboş game_scarlett_master.exe (06.12, gerçeğiyle aynı hash) var. VODKA başlatıcısı ilk açılışta gameDir'i Downloads sandı → "appdata0.rpf missing" çökmesi; launcher-config.json'ı (21:50) dataDir=AppData\app.skuza.vodka\data (boş) ile yazdı. Rampa bunu okuyup 21:53'te oyunu boş kayıt klasörüyle açtı. Gerçek kayıt/ayar gta\cikti\gta\data'da sağlam.
- Düzeltme: data_dir başlatıcının gameDir'i geçersizse ya da onun kayıt klasörü boşken oyunda kayıt varsa oyunun data\'sını kullanır; Oyna'da başlatıcı kapalıysa launcher-config.json'daki gameDir/dataDir onarılır (yedek .json.rampa-yedek, öteki alanlar aynen). Gerçek kurulumda data=gta\data doğrulandı (salt okunur).
- Pipeline: 0.5.1 önbelleği geçersiz kılmıyor; log "earlier runs are queued listed=83598" → derleme ekranı olmadan girmesi normal.

## 10.12 22:35 — v0.6.59
- Eski VODKA/dilih sürümü seçilince sabitlenir (0.6.55'te oto güncelleme tüm portlara açılınca seçilen eski sürüm hemen eziliyordu; Discord "5.0 seçiyorum 5.1 indiriyor"). Kurulu eski VODKA/dilih/SAS/Gimzzy klasörüne geçiş de sabitler (aynı türden daha yeni paket varsa).
- Defender Trojan:Win32/Bearfoos.B!ml (davranış, ML): 0.6.55-0.6.57 exe'leri MpCmdRun'da temiz. Şüpheli: 0.6.57'nin güncelleme sonrası açılışta gizli PowerShell (-ExecutionPolicy Bypass) ile runtime indirmesi → kaldırıldı (yalnız "Eksikleri kur" ve VODKA kurulumunda). "Sistem yönetimli yap" gizli yönetici PowerShell yerine ShellExecuteEx runas reg.exe. Kanıtlanmamış: tetikleyicinin bu olduğu (yeniden üretilemedi).
- eziogg VODKA'da doğrudan: "VODKA kendi MFG'sini getiriyor" uyarısı kaldırıldı (Yiğit: "bahsini geçirme"); eziogg açıkken LARP_MFG_UNLOCKER = paketin winmm.dll'i, LARP_XESS_FG verilmez.

## 10.12 23:15 — v0.6.60
- TrueKeys araç kamera takibi: Rampa anahtarı controls.ini'ye yazıyordu, TrueKeys onu okumuyor. Artık TrueKeys kuruluysa anahtar truekeys.ini `vehicle_auto_center` (auto/off) yazar, oyun açıkken de açılıp kapanır (TrueKeys 1 sn içinde okur). VODKA/Gimzzy'de kilitli değil artık. Test: truekeys::arac_test.
- eziogg 0.5.1'de OptiScaler FG "None": 0.5.0→0.5.1 taşımada OptiScaler.ini (XeFG) ve RTXMFG-Universal.json gelmemiş, OptiScaler varsayılan ini yazmış. iz_tasi kapalı modun ayar dosyalarını da taşır; iz_ayar_tamamla iki klasörde kurulu modun eksik ayarlarını ve XeFG'siz varsayılan OptiScaler.ini'yi eskisinden geri getirir (yenisi .ini.rampa-yedek). Açılışta devralinan-v2 ile her klasöre bir kez, oyun kapalıyken. Test: modlar::tasima_test.
- Kanıtlanmadı: Yiğit'in 0.5.1 klasöründe onarım (oyun açık; Rampa sonraki açılışta yapar).

## 10.12 23:45 — v0.6.61
- VODKA v0.5.2 Rampa'da görünmüyordu: GitHub API IP sınırında (403), surumler() eski önbelleği döndürüyordu. Artık hata + eski önbellekte atom akışındaki yeni etiketler SHA256SUMS.txt ile (API'siz, özetli) başa eklenir. Gerçek ağ testi: atom_vodka → v0.5.2 sha256:659a12… (indir::atom_test, ignored).
- 0.5.2 başlatıcı denkliği: launch.vsync → LARP_VSYNC=1, launch.weatherFix → LARP_WEATHER_FIX=1, rt "off" → hardware, XeSS FG 3x/4x Intel olmayan kartta 2x. Runtimes/get-runtimes değişmedi.

## 11.12 00:15 — v0.6.62
- eziogg 0.5.2'de kapanmıştı: Menyoo 3.7.0 oto-güncellemesi kapalı Menyoo'yu açıp eziogg'u kapattı. modlar::kur artık kapalı modu güncelleyip kapalı bırakır, yuvadaki açık modu açık tutar (test pasif_guncelleme_test). Yiğit'in 0.5.2 klasöründe eziogg geri açıldı (gercek_eziogg_ac), Menyoo kapalı.
- VODKA ilk Oyna: önbellekte shaders/ boşsa `vodka.exe prepare-shaders <oyun> --pipelines` (VODKA başlatıcısının Prepare Shaders'ı) dilih hazırlık penceresiyle; doluysa beklemeden açılır. Gerçek deneme: PROGRESS satırları geliyor, ~1 dk sonra ilk ilerleme, 25985 shader (boş önbellekte uzun sürer).
- Canlı sayaç kodu (nabiz) içeride ama .nabiz yok: kapalı, ayar satırı gizli. Bekleyen: Yiğit SQL'i çalıştırıp .nabiz'e url+anon anahtar yazacak.

## 11.12 00:40 — v0.6.63: bekçi + açılış doktoru
- Bekçi: araclar/bekci.py + .github/workflows/bekci.yml (saatte bir, GitHub Actions, yapay zekâsız). İzlenen depolar Rampa kaynağından (KATALOG repo + *REPO + Gimzzy Gitea, 33 depo), yayın kolu başına (windows/amd/test; linux atlanır). Rapor: kaybolan/adı değişen sürüm dosyası, özet yok, zip içi eklenen/kalkan (sürüm numaraları normalize), kalkan exe, başlatıcının yeni verdiği LARP_* (Rampa'da yoksa ⚠️). Doğrulandı: VODKA 0.5.1→0.5.2 bugünkü Rampa'da "sorun yok", dünkü Rampa'da tam LARP_VSYNC/LARP_WEATHER_FIX uyarısı; Menyoo 3.6.1→3.7.0 sorun yok; larp rc.3→rc.4; iki çalıştırmalık durum benzetimi (taban + rapor) ve Gitea.
- Bekleyen: Yiğit Discord webhook'unu depo sırrı yapacak (gh secret set BEKCI_WEBHOOK -R lordon1a/rampa); yoksa rapor yalnız Actions çıktısında. İlk Actions çalıştırması henüz görülmedi.
- Açılış doktoru: modlar::doktor her açılışta (oyun kapalıyken): paylasim_onar + "açık" kayıtlı ama tüm DLL'leri kapalı kopyada olan modun kaydını kapalı yapar; dosya taşımaz. doktor.log + bildirim. Test doktor_test.
- 11.12 01:00 kanıt: 0.6.62→0.6.63 canlı güncelleme hash 60720f86 ile doğrulandı. Bekçinin ilk Actions turu başarılı (run 48656629853): 40 depo/kol taban alındı, durum önbelleğe kaydedildi; tek hata WorldSmith 404 (yazar depoyu sildi, beklenen). Webhook sırrı henüz yok.

## 11.12 01:15 — v0.6.64: VCRUNTIME140
- Discord: VC++ Redistributable olmayan bilgisayarda "VCRUNTIME140.dll bulunamadı", Rampa hiç açılmıyor. Sebep: Rust MSVC varsayılanı dinamik CRT. .cargo/config.toml → +crt-static (rampa.exe ve tuslar DLL'i). dumpbin -dependents: yeni exe ve DLL'de VCRUNTIME/api-ms-win-crt yok (0.6.63'te vardı). Gizli açılış ve 201 test tamam.
- 0.6.64 kanıt: yayındaki rampa.exe dumpbin'de VCRUNTIME/api-ms-win-crt yok; 0.6.63→0.6.64 canlı güncelleme hash 90d2085b.

## 11.12 01:40 — v0.6.65
- Visual C++ kontrolü VODKA dahil her portta, 3 dosya (vcruntime140, vcruntime140_1, msvcp140; vodka.exe ve larp.exe üçünü de yükler). Oyna'dan önce eksikse açık mesaj (Sistem → İndir: aka.ms vc_redist).
- Türkçe yama harfleri: ilk kurulumda safe_font=0; eski kurulumlarda bir kez 0 (tr-harf işareti, oyuncunun sonraki seçimine dokunulmaz). Yamacının issue #3 cevabı: safe_font=0 ile menü/altyazı/HUD ğşıİ gösterir, yalnız büyük başlık fontunda yok. Oyunda görülmedi.
- Sirius Çeviri yaması (Discord zip): kapalı kaynak, şifreli .bin, anti-debug, süreç listesi "victory.exe,…,darner.exe,larp*" — vodka.exe yok, VODKA'da bu yüzden çalışmıyor. Ağ API'si yok; ffmpeg yalnız isteğe bağlı radyo. Rampa'ya alınmadı; Sirius'tan vodka.exe eklemesi istenmeli.
- 0.6.65 kanıt: 0.6.64→0.6.65 canlı güncelleme hash b8738c8a.

## 11.12 02:20 — v0.6.66 (VODKA birebir: Discord "Rampa'dan 15 fps, VODKA başlatıcısında 80-90")
- Kaynak: skuza-oss/vodka launcher/src-tauri/src/process.rs okundu. Play = ensure_nvprofile + settings save + run; shader hazırlığı ayrı "Prepare Shaders" (prepare_command, oyunla AYNI tam ortam + `prepare-shaders <oyun> --pipelines`).
- Fark 1: nvprofile Oyna'dan önce yoktu. Ölçüm: profil vodka.exe TAM YOLUNA bağlı ("set for ...\VODKA-v0.5.2\vodka.exe"), her yeni klasörde yok. Artık her VODKA Oyna'sında bakılır (~0,8 sn), ayarsızsa UAC.
- Fark 2: Rampa hazırlığa yalnız 5 temel değişken veriyordu; artık oyunla aynı ortam (baslat::vodka_ortam).
- Fark 3: hazırlık yalnız önbellek BOŞKEN yapılıyordu. Ölçüm: 0.5.1'le dolu 2,1 GB önbellekte 0.5.2 26 bin shader'ı baştan çeviriyor (10 dk'da 10.880). Artık her vodka.exe sürümünde bir kez (veri_dir/vodka/hazir-* işareti).
- dilih/larp: son ≤8 (binde 2) pipeline 45 sn kıpırdamazsa beklenmez; sayı tamamken 90 sn.
- Oyunda fps ölçülmedi (kendi oyununda shader çevirisi yarım: 10.880/25.985, kalanını ilk Oyna'da Rampa yapar).

## Park (11.12) — Sirius Çeviri yaması
- Yiğit istiyor, sonra yapılacak. sirius.rs hazır: C:\CLLL\.calisma\sirius-repo\sirius.rs (repo dışında; geri alınca main.rs`e `mod sirius;`). README: C:\CLLL\.calisma\sirius-repo\README.md.
- Kalan: baslat::vodka bağlama (larp-vodka.exe + nvprofile o exe'yle), süreç adı listeleri, Türkçe sayfası kartı, repo + sürüm, oyunda test.
- Engel: otomatik onay katmanı public repo ve DLL entegrasyonunu reddetti; Yiğit izin verince devam.

## 11.12 02:55 — v0.6.67 (Discord eternaldem: AMD kartta eziogg, Rampa her açılışta DLSS'e çeviriyor, çöküyor)
- eziogg_kare_uretimi artık kartı bilir: NVIDIA'da paket talimatı aynen (FG off, DLSS, Reflex Boost); AMD/Intel'de yalnız FG off. Önceki sürümün AMD'de zorladığı DLSS/Boost, oyuncu değiştirmediyse nottaki eski değere (yoksa default) döner. Test: amd_kartta_dlss_reflex_zorlanmaz_eskisi_geri_gelir. 206 test geçti.

## 11.12 03:05 — v0.6.68 (Yiğit: shader penceresi "hiçbir ilerleme olmuyor gibi")
- Ölçüm: VODKA sayacı ilk 1-2 dk 0'da (oyun dosyası taraması), sonra hızla ilerliyor (Yiğit'in makinesi 1:24'te 0, ~3 dk'da 13.248/25.985). Pencere: 0'dayken "başlıyor: ilk bir iki dakika sayı sıfırda durur, normal".
- VODKA kalan süre vermiyordu (kalan_sn 0 → yanlış "bir dakikadan az kaldı"). Artık BILINMIYOR + Rampa hızdan hesaplar (kalan_tahmin, 20 sn sonra). 203 test geçti.
- 0.6.68 kanıt: 0.6.67→0.6.68 canlı güncelleme hash cceb9588.

## 11.12 03:27 — v0.6.69 (VODKA 0.5.3)
- Bekçi 0.5.2→0.5.3: başlatıcı yeni LARP_ASYNC_COMPUTE veriyor. process.rs/config.rs diff'i: tek fark `asyncCompute` (varsayılan true, false → LARP_ASYNC_COMPUTE=0). runtimes/pcsetup/settings değişmedi. Rampa aynısını veriyor (vodka.rs + test).
- Sürüm notu: ilk açılışta ~6.000 pipeline yeniden; Rampa'nın sürüm başı hazırlığı karşılar.
- Darner "sonsuz yükleme" Discord cevabı: Darner docs/troubleshooting (nv-profile --mb 2048, warm-manifest-v1.bin, bozuk .rpf).
- 0.6.69 yayınlandı (11.12 ~04:05).

## 11.12 04:15 — v0.6.70 (acil: TrueKeys + VODKA 0.5.3'te fare kamerası dönmüyor)
- Kanıt: Yiğit'in truekeys-run85.log "no WM_INPUT has reached the mod's window hook in 15 s"; VODKA play.log "dedicated raw-input thread active". `LARP_MOUSE_RAW_THREAD` 0.5.2'de yok, 0.5.3'te var (mouselook.rs, RIDEV_INPUTSINK gizli pencere). TrueKeys fareyi oyun penceresinin WM_INPUT'undan okuyor.
- Düzeltme: TrueKeys aktifken `LARP_MOUSE_RAW_THREAD=0` (VODKA'nın kendi kapatma anahtarı; fare 0.5.2'deki gibi oyun penceresine kaydedilir). baslat.rs `truekeys_fare_ayari` + test. 204 test geçti.
- Kanıtlanmadı: oyunda deneme (Yiğit oynarken çalıştırmadım). Kanıt = güncellemeden sonraki ilk açılışta play.log.err "raw-input thread disabled" + truekeys-run.log'da WM_INPUT sayısı > 0.
- VODKA 0.5.4: bekçi ✅; başlatıcıda yalnız PC Setup sayfa dosyası sürücü kontrolü değişti (Rampa'da o boş alan uyarısı yok). Fare kodu değişmedi. Önbellek %APPDATA%'da ortak, 0.5.4 "önbellek bozulmaz" diyor; Rampa'nın sürüm başı hazırlığı 0.5.4'te yine çalışır ama önbellekten gelir (süresi ölçülmedi).
- 0.6.70 kanıt: 0.6.69→0.6.70 canlı güncelleme hash 649fd9f6.

## 11.12 04:50 — v0.6.71 (Klasik'te oyun ayarına dokunma denetimi; kare sınırı)
- Denetim: Rampa'nın kendiliğinden yazdıkları — kare sınırı (frame_rate 60, her Oyna), Gimzzy tuş simgesi (TrueKeys çift simge), eziogg (kuruluysa + NVIDIA), onarımlar (Streamline DLL'siz fg_backend, eski Rampa düşük görüş değerleri), larp F10 kontrol modu mnk (klavye oyuncusu). Ayar dosyası dışı: NVIDIA heap, Windows GPU tercihi, larp/Gimzzy derleyici iş parçacığı. Uyumsuz grafik ayarında yalnız uyarı.
- Kanıt: larp/dilih/SAS launch.ps1 + options.ini frame_rate=60 → LARP_FRAME_RATE (paketin kendisi 60); Gimzzy V4 launch.ps1 settings.ini "default"u options.ini değerine çevirir. VODKA başlatıcısı (main.ts settingValue, settings.rs save) frame_rate'e dokunmaz → oyunun 30'u.
- Yiğit kararı (11.12): "Oyunun değerine bırak". VODKA'da Rampa artık frame_rate yazmaz; Grafik → Kare sınırı VODKA'da "Oyunun kendi · 30 fps / 30 / 40 / 60"; options.ini'ye yazılmaz. Öteki portlar paketin kendi başlatıcısı gibi (değişmedi). Klasik göstergesi: resmi larp'ta Rampa'nın yazdığı frame_rate sayılmaz (Taban::kare_paketten), VODKA'da sayılır. VODKA Klasik'i Rampa'nın options.ini akış bütçesini de sıfırlar. Mevcut dosyalarındaki 60'a dokunulmadı.
- Kanıt: 205 test; gizli ekran (geçici VODKA data, RAMPA_VODKA_EV): "Oyunun kendi · 30 fps", Klasik SEÇİLİ.
- 0.6.71 kanıt: 0.6.70→0.6.71 canlı güncelleme hash e79de2fe. Sirius repo açma 2. kez denetimde durdu (Create Public Surface); Yiğit'in izin modu/kuralı bekleniyor.

## 11.12 11:45 — v0.6.72 (VODKA 0.5.5)
- Bekçi 0.5.4→0.5.5: başlatıcıya LARP_HIDE_PIPELINE_BANNER (hidePipelineBanner), LARP_GAME_LANGUAGE (gameLanguage, "auto" verilmez; oyun Windows dilini okur, kernel.rs), LARP_KEPT_MIPS_MB (keptMipsMb) geldi. Rampa aynısını verir (vodka.rs + test). autoMinimize başlatıcının penceresi, Rampa'nın kendi küçülmesi var.
- Oyun tarafı: warm-manifest (varsayılan açık), mouselook'ta LARP_MOUSE_RAW_THREAD duruyor (0.6.70 TrueKeys düzeltmesi geçerli), mods.rs 16:10 çözünürlükte ultrawide yamaları kendiliğinden. Hazırlık çıktısı (PROGRESS/prepared) değişmedi.
- Not: ilk açılış ~5-7 dk tek seferlik (%92 önbellek korunur); Rampa'nın sürüm başı hazırlığı bunu oyundan önce yapar.
- 205 test.
- 0.6.72 kanıt: 0.6.71→0.6.72 canlı güncelleme hash 75942486. VODKA 0.5.5 hazırlığı Yiğit'te: 11:39:11 PROGRESS 0, ~1 dk sıfırda, 11:41:45 1664 (VODKA'nın kendi davranışı; başlatıcı process.rs aynı komut/ortam, yalnız PROGRESS/programs/containers satırlarını okur).

## 11.12 12:25 — v0.6.73 (ana ekranda çözünürlük seçici)
- Yiğit isteği: VODKA'daki gibi ana ekranda çözünürlük, iki temada, her port. Grafik → Çözünürlük (ek_cozunurluk, LARP_RESOLUTION) ile aynı ayar; main.rs cozunurluk_yaz (grafik_yaz başında) + on_coz_sec. "Otomatik (3840×2160 · Series X)/(1920×1080 · Series S)" VODKA 0.5.5 etiketi gibi.
- Gün batımı: Profil kutusu iki satır (Profil + Çözünürlük, 248 px, koyu zemin); sade: Oyuncu çipinin solunda "Çözünürlük: …" çipi. Liste: oyna.slint CozunurlukListe (PopupWindow). Başka portta gizli/—.
- Ekran testi: RAMPA_TEST_COZ=1 listeyi açık başlatır. Gizli ekranla iki tema, açık/kapalı görüldü.
- 0.6.73 kanıt: 0.6.72→0.6.73 canlı güncelleme hash d9c8db18.
- Park (11.12): TrueKeys gaz göstergesi (pressure_key = LAlt) Alt+Tab'da fareyle kayıp throttle %84'te kalabiliyor (Yiğit'in truekeys-run86.log 1079 sn). Tuşu Rampa'da değiştirme önerisi: Yiğit "şimdilik kalsın". Aynı log 0.6.70 fare düzeltmesini doğruladı (11.685 WM_INPUT).

## 11.12 13:05 — v0.6.74: VODKA'da Menyoo + eziogg birlikte
- Sorun (Yiğit): Menyoo ve eziogg VODKA'da aynı anda çalışmıyor. Sebep: ikisi de `dxgi.dll` olarak kuruluyordu, Rampa birini açınca ötekini kapatıyordu.
- Çözüm: VODKA'da Menyoo `mods\MenyooDX12.dll` olarak kurulur. VODKA mods\ DLL'lerini oyun başlamadan kendisi yükler (vodka mods.rs); Menyoo v3.3.5'ten beri dxgi.dll dışı adla DXGI'yi kendisi kancalar ve menyooStuff\'u üst klasörde bulur (Menyoo CHANGELOG/INSTALL). dxgi.dll yuvası eziogg/OptiScaler/DLSS 5'e kalır.
- Eski kurulum açılış doktorunda (ve Menyoo aç/kapa/kurulumunda) taşınır; yalnız içeriği "menyoo" olan dosyaya dokunur (Yiğit'in eziogg dxgi.dll'inde "menyoo" 0 kez, Menyoo kopyasında 79 kez).
- Diğer portlar (larp, dilih, Gimzzy, SAS) değişmedi: orada Menyoo hâlâ dxgi.dll.
- Kanıt: test `menyoo_vodkada_mods_klasorunden_eziogg_ile_birlikte` (taşıma, aç/kapa, kapalıyken güncelleme, kaldırma; eziogg'a dokunulmaz), 206/206.
- Kanıtlanmadı: oyunda F7 ile Menyoo + Insert ile OptiScaler birlikte; Yiğit dener (log: menyooStuff\menyoo_proxy.log).
- 0.6.74 kanıt: 0.6.73→0.6.74 canlı güncelleme hash 802a6f0b (yeni test ayarı C:\CLLL\.calisma\launcher\rampa_test_ayar ile).

## 11.12 13:20 — v0.6.75: güncelleme indirmesi her Rampa sürecine ayrı klasör
- Sorun (Yiğit, 0.6.73→0.6.74): "Yeni sürüm yazılamadı: Sistem belirtilen dosyayı bulamıyor (os error 2)".
- Sebep: indirilen güncelleme ortak `%LOCALAPPDATA%\Rampa\indirilen\rampa\rampa.exe`'de "yeniden başlat"ı bekliyordu. Aynı anda açık ikinci Rampa (bu kez benim sürüm sonrası güncelleme testim) aynı dosyayı indirip kendini güncelledi ve dosyayı sildi. Rename geri alındı, Yiğit'in exe'si sağlam kaldı (0.6.73).
- Çözüm: indirme `indirilen\rampa\<pid>\`; kurulunca klasör silinir; açılışta 6 saatten eski artıklar temizlenir; dosya kaybolduysa mevcut exe'ye hiç dokunulmaz, açık mesaj ("kapatıp aç, yeniden iner").
- Kural: canlı güncelleme testinde test sürecine ayrı LOCALAPPDATA verilir (eski sürümler ortak klasörü kullanmaya devam ediyor).
- Kanıt: test `her_surec_kendi_klasorune_indirir_kayip_dosya_acik_mesaj`, 207/207.
- 0.6.75 kanıt: 0.6.74→0.6.75 canlı güncelleme hash d16e7869 (test ayrı LOCALAPPDATA ile, Yiğit'in indirme klasörüne dokunmadı). Not: Menyoo mods modunda eziogg'un MFG paneli görünmüyor (Yiğit doğruladı); version.dll denemesi VODKA klasöründe, görev: ../DEEPSEEK_GOREV_menyoo_version.md

## 11.12 14:00 — v0.6.76: World Smith kaynağı Rampa yedeğine taşındı
- Sorun (Discord batın, Yiğit): World Smith kartında "GitHub şu an çok istek aldı, biraz sonra dene" ve mod kurulamıyor. Kontrol: `worldsmithh/WorldSmithTrainerVI` hem API'de hem web'de 404 — yazarın deposu silinmiş (10.12'de de 404 idi); kart 403 sınırı yüzünden "biraz sonra dene" gösteriyordu.
- Çözüm: Yiğit'in VODKA klasöründeki yüklü kopya (`worldsmith.dll`, v2026.12.09, 13.206.016 bayt) `lordon1a/rampa-modlar` deposuna release asset olarak kondu (public; Rampa token kullanmıyor). Katalog repo'su oraya çevrildi; asset adı ve indirme yolu aynı (`worldsmith.dll`), sürüm v2026.12.09.
- Kanıt: asset indirmesi HTTP 200, 13.206.016 bayt; 207/207 test.
- Kanıtlanmadı: oyunda F8 menüsü; batın'da yeni kaynaktan kurulum (Rampa 0.6.76).
- 0.6.76 kanıt: 0.6.75→0.6.76 canlı güncelleme hash d37b690b (test ayrı LOCALAPPDATA ile).
