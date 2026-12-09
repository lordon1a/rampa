# larp-dilih tam destek (09.12)

İncelenen kurulum: `~\Downloads\larp-dilih-v1.2.4.2` (BUILD: commit 5bce028d6, hotfix/1.2.4.1), oyun `~\Downloads\gta\cikti\gta`.
dilih'in dosyaları yalnız okundu; oyun ve dilih çalıştırılmadı.

## 1. dilih shader ön derlemesini nasıl yapıyor (kanıt)

Kaynak: `larp-launcher.exe` (.NET) `ilspycmd` ile salt okunur açıldı (çıktı scratchpad'de, `MainForm.Play`,
`MainForm.Precompile`, `Prepare`, `PrepareForm`, `Settings.Environment_`, `Settings.Options`), `bin\larp.exe` metinleri,
`%LOCALAPPDATA%\larp-launcher\logs\precompile.log` (Yiğit'in 08.12 20:45 ön derlemesi) ve `launcher.ini`.

- Mekanizma larp.exe'nin kendi alt komutu: `larp.exe precompile --progress [--if-needed] <dosyalar>`.
  Yardım metni (larp.exe içinde): "Make the game's pipelines before play, outside the game: translate the shaders in the
  given files (the game's shaders.rpf, its exe and DLLs) and create every pipeline earlier runs listed, on every processor,
  into the caches the game loads (`LARP_CACHE_DIR`). Run it with the game's `LARP_*` switches; resumable".
- Dosyalar (`MainForm.Precompile`): oyun klasöründe varsa sırayla `shaders.rpf`, oyunun exe'si,
  `XboxBvhBuilder.dll`, `amd_fidelityfx_upscaler_xbox.dll`, her biri tırnaklı tam yol.
- Ortam: oyunla aynı `Settings.Environment_` (LARP_CACHE_DIR, DATA_DIR, DLSS/FSR yolları, launcher.ini satırları), dışarıdan
  gelen LARP_* silinir; çalışma klasörü paket kökü; penceresiz; öncelik Normal.
- İlerleme: stdout satırları `progress <yapılan>/<toplam> <aşama> <kalan sn>` (`Prepare.Progress`: tam 4 parça). Aşama
  `list` → "Checking what changed", `shaders` → "Translating the game's shaders", `pipelines` → "Making pipelines".
  precompile.log'da 3141 satır: 1 list, 121 shaders, 3019 pipelines; son satır `progress 83799/83799 pipelines 0`.
  Pencere yalnız `list` dışındaki bir aşamada ya da 4 sn sonra açılır.
- Ne zaman: `Prepare.Before(mode)`: `auto` → `--if-needed` (değişen yoksa ~3 sn'de "precompile: up to date" ile döner),
  `on` → tam kontrol, `off` → atlar. Değer `launcher.ini precompile` = settings.ini `[picture] prepare_shaders` (F10 ile ortak).
- İptal (`PrepareForm` "Cancel and play"): `Process.Kill()`, sonra oyun açılır. Çıkış kodu 0 değilse de oyun açılır
  ("the game makes what is missing itself"). Başlatıcı kapanınca süreç öldürülür. Kaldığı yerden sürme larp'ın kendisinde
  (önbellek + `precompiled.txt`).
- Neden Rampa'da yoktu: Rampa dilih'i doğrudan `larp.exe run` ile açıyordu; ön derleme larp.exe'nin içinde değil,
  dilih başlatıcısının Play'inde bir ön adım. Oyun açılınca eksik pipeline'ları oynarken yapıyordu (takılma, "shader
  derlemiyor gibi").

## 2. Rampa'da ne değişti

### `src/dilih.rs` (yeni)
- `on_derleme_var(larp_exe)`: exe'de `precompile` ilerleme satırı var mı (dilih 1.2.4+).
- `on_derleme_args(oyun_exe, tam)`: dilih'le aynı argümanlar ve dosya sırası.
- `tam_kontrol(settings.ini)`: `prepare_shaders = on` → tam kontrol; `auto`/yok/`off` → `--if-needed`.
  **`off` Rampa'da atlatmaz** (koordinatör/Yiğit kuralı: ön derleme atlanmaz).
- `ilerleme_ayristir`, `asama_adi`, `kalan_metni` (dilih'in `Prepare.Phase/Count` karşılığı, t! ile TR/EN).
- `on_derleme_baslat(p, ayar, ilerleme, bitti)`: GPU tercihini oyunla aynı yapar (`secenek::kart_uygula`), oyunun
  ortamını (`baslat::larp_ortam`) verir, stdout+stderr'i `logs\precompile.log`'a yazar, her `progress` satırında
  `ilerleme`, bitince `bitti(kod, iptal)`. `OnDerleme::iptal_et()` süreci öldürür.
- `baslatici_ayar()` / `baslatici_ortami()`: `launcher.ini` (`LARP_LAUNCHER_DIR` ya da `%LOCALAPPDATA%\larp-launcher`)
  okunur, dilih'in Env tablosuyla (19 satır + streamline_dir, bindings, owned_addons, extra) LARP_* üretir. Bilinmeyen
  değer varsayılana döner (dilih'in `Opt.Of`'u gibi). Test: Yiğit'in launcher.ini'siyle dilih logundaki ortamın aynısı çıkıyor.
- `changelog_surum`, `larp_version`, `heap_mb`.

### `src/main.rs`
- `oyunu_baslat`: dilih + `precompile` varsa oyun yerine `dilih_hazirla` (bütün Oyna hazırlıkları önce yapılır).
- `dilih_hazirla`, `dilih_ilerleme` (Oyna'daki mevcut shader kartı: `derleme-oran/sayi/alt/ilk/nabiz`),
  `dilih_hazirlik_bitti` (her sonuçta oyunu açar, nedeni bildirimde), `dilih_oyunu_ac`.
- `baslangic_sonucu`: eski `match baslangic` gövdesi ayrı fonksiyona alındı (iki yoldan çağrılıyor), davranış aynı.
- `Durum.on_derleme`: süren ön derleme (state). Ön derleme sürerken: Oyna/Enter "bitince kendiliğinden açılır" der;
  3 sn'lik zamanlayıcı çalışmaz (larp.exe açık göründüğü için oyunu "açık" sanıp eski play.log'dan kart yazıyor ve oto
  güncellemeyi tetikleyebiliyordu). Rampa kapanırken süren ön derleme durdurulur (dilih'teki gibi).
- `on_shader_hazirlik_iptal` callback'i bağlandı (yalnız arayüz çağırırsa; varsayılan akışta iptal yok).

### `src/baslat.rs`
- `larp_ortam`: dilih'te `dilih_ortam`: dilih başlatıcısının ortamı + Rampa'da açıkça seçilenler (tuş simgesi, ek
  seçenekler, kol/sağ çubuk) + Rampa'nın kurduğu modların gerekleri (XeMFG, HelixSR, Rampa MFG kartı).
  **Düzeltilen hatalar:** (a) dilih paketle `bin\streamline\` getirdiği için resmi larp dalı `LARP_FG_BACKEND=streamline`'a
  zorluyordu (dilih varsayılanı Native); (b) dilih'in kendi MFG Unlocker'ı (`bin\mfg\winmm.dll`, launcher `mfg_unlocker=on`)
  Rampa'dan açılınca `LARP_MFG_UNLOCKER` verilmediği için yüklenmiyordu (Yiğit'in 4x kare üretimi); (c) vignette
  (dilih varsayılanı kapalı, `LARP_NO_VIGNETTE=1`), keskinleştirme, luma/vibrance verilmiyordu; (d) `LARP_DS_TRIGGERS=1`
  dilih'in F10 tetik ayarını kilitliyordu; (e) `LARP_MOUSE_CAMERA`/`LARP_KEYBOARD_DRIVING` dilih'te yok (dilih
  `LARP_MOUSE_MODE`); (f) otomatik `LARP_PRELOAD_THREADS` dilih'in "her çekirdek" kararını eziyordu; (g) `LARP_LOG_DIR`,
  `LARP_VERSION` (F10 → About) verilmiyordu. TrueKeys kuruluysa dilih'in yerleşik native-truekeys'i (`LARP_NATIVE_INPUT`) verilmez.

### `src/larp.rs`
- `surum()`: işaret dosyası yoksa `CHANGELOG.md`'nin ilk `## 1.2.4.2` başlığı (BUILD.txt'te yalnız commit var, README eski "1.2.2").
- `data_dir()`/`cache_dir()`: dilih başlatıcısında Folders'tan başka klasör seçildiyse (`launcher.ini data_dir/cache_dir`,
  klasör varsa) o; yoksa paketin `data\`/`cache\`. Ön derleme ile oyun aynı önbelleği kullanır.
- `shader_heap()`/`shader_heap_ayarla()`: **dilih'in alt komutu `nvprofile` (tiresiz)**; Rampa `nv-profile` çalıştırıyordu →
  dilih'te Sistem sayfası heap'i hep "ayarsız" gösteriyor, "Ayarla" hiçbir şey yapmıyordu, çökme açıklamasına yanlış
  "shader belleği ayarlı değil" ekleniyordu. Artık yöneticisiz `nvprofile` (0 ayarlı / 2 yönetici gerekir / 3 NVIDIA değil)
  ve ayarlamada `nvprofile` yönetici izniyle (boyutu dilih seçer: 12 GB+ 2048, altı 1024 MiB).

### `src/tus.rs`
- dilih `controls.ini` bölümlü (`[foot]`, `[vehicle]`…, satır `eylem = tuşlar | nasıl`). Resmi larp'ın düz yazıcısı bu
  dosyada: aynı adlı satırları diğer bölümlerden siliyor (`look_behind` 5 bölümde, `move_left` 2, `dpad_*` 2), `| held`
  kısmını atıyor, eksik 20+ anahtarı son bölüme (`[menu]`) ekliyor, hassasiyeti 3'e çekiyordu (dilih ölçeği 1).
  Bu, Tuşlar'da bir şey değiştirip Oyna'ya basınca oluyordu. Yeni `dilih_controls_yaz`: yalnız değişen tuş, dosyada ilk
  geçtiği satırda, "nasıl" korunarak; dilih'in tanımadığı tuş (Insert, PgUp, Sağ Shift…) yazılmaz; [mouse] hassasiyet / ters Y
  yalnız farklıysa; dosya yoksa yazılmaz. İlk yazışta `controls.ini.rampa-yedek`.
- `oku`: dilih'te her eylemin ilk geçtiği satır (önceden son bölümünkü, ör. `[parachute]`).

### `src/modlar.rs`
- dilih için `port_ad = "larp-dilih"`. **DelusionFix artık dilih'e kurulmaz**: kendi `larp.exe`'sini kopyalıyor, dilih'in
  larp.exe'si (ön derleme, dilih düzeltmeleri) gidiyordu.

### `ui/app.slint` (yalnız tanım, görünüm yok)
```
in-out property <bool> shader-hazirlaniyor;
callback shader-hazirlik-iptal();
```

## 3. Arayüze bağlanacaklar (koordinatör)
- İlerleme zaten var olan Oyna shader kartına gidiyor: `derleme-oran` (0..1, yok −1), `derleme-sayi` ("81.641 / 83.799"),
  `derleme-alt` ("Pipeline'lar hazırlanıyor · bir dakikadan az kaldı · oyun bu bitince açılır"), `derleme-ilk` (false),
  `derleme-nabiz`. Kartın başlığı "SHADER'LAR HAZIRLANIYOR" uyuyor.
- `shader-hazirlaniyor`: ön derleme sürerken true. İstersen Oyna düğmesinde "HAZIRLANIYOR" ve kartta dilih'teki iki satır:
  "Oyun kapalıyken, tüm çekirdeklerde. Oyun bu bitince açılır." / "İptal: oyun hemen açılır, eksikleri kendisi yapar (biraz
  takılabilir). Sonraki Oyna kaldığı yerden sürer." (yeni @tr metinleri + EN po girdisi gerekir).
- `shader-hazirlik-iptal()`: "İptal et ve oyna" düğmesi bağlanırsa. Varsayılan akışta yok (kural).

## 4. Canlı testte kontrol edilecekler (oyun/dilih çalıştırılmadı)
1. Rampa → dilih seçili → Oyna: Görev Yöneticisi'nde `larp.exe precompile …` süreci; Oyna kartında çubuk ve sayılar
   (`logs\precompile.log`'da `progress` satırları). Değişiklik yoksa ~3 sn sonra oyun açılmalı.
2. Bitince oyun kendiliğinden açılıyor mu; bildirim "Shader'lar hazır. larp açılıyor…".
3. dilih başlatıcısından bir ayar değiştirip (ör. Upscaler) Rampa'dan Oyna: ön derleme yeniden çalışıyor mu (Rampa ile dilih
   aynı önbelleği ve ayarları kullanıyor mu: dilih Play sonrası Rampa Oyna'da "up to date" beklenir).
4. Oyun açıkken `logs\play.log` başındaki ortam: MFG Unlocker yüklendi mi ("MFG Unlocker loaded … bin\mfg\winmm.dll"),
   "Streamline: not loaded; DLSS frame generation is larp's own" (Native), vignette yok, F10 → About sürüm 1.2.4.
5. Sistem sayfası: NVIDIA shader heap "1 GB" görünmeli (önceden "ayarsız").
6. Tuşlar: bir tuş değiştir → Oyna → `controls.ini` yalnız o satırda değişti mi, `controls.ini.rampa-yedek` oluştu mu.
7. Türkçe yama kur (bin\mods\gta6-tr-yama.dll) → oyun → Türkçe sayfasında "Türkçe metin geldi".
8. Modlar: World Smith / Kerosene F8/F5 açılıyor mu; DelusionFix kartı "larp-dilih'e kurulmaz" diyor mu.
9. Ön derleme sürerken Rampa'yı kapat: `larp.exe precompile` süreci kapanmalı; sonraki Oyna kaldığı yerden sürmeli.

## 5. Çözülemeyenler / açık kalanlar
- **Rampa'nın `bin\xinput1_4.dll` yükleyicisi ön derleme sürecine de giriyor.** dilih larp.exe xinput1_4.dll'i statik içe
  aktarıyor (import tablosu okundu); Rampa'nın yükleyicisi (`tuslar/src/worker.rs` `is_utility_subcommand`) `precompile`'ı
  yardımcı komut saymadığı için `mods\` DLL'lerini (World Smith, Kerosene, Türkçe yama, VISE) oyunsuz precompile sürecine de
  yükler. Kanıt: `%LOCALAPPDATA%\Rampa\tuslar.log` "mod yüklendi: …\larp-dilih-v1.2.4.2\mods\worldsmith.dll". Bu dilih'in
  kendi başlatıcısının ön derlemesini de etkiliyor. Düzeltme `tuslar/src/worker.rs` listesine `"precompile" | "pads" |
  "nvprofile"` eklemek ve gömülü DLL'i yeniden derlemek; görev sınırı (`src\*.rs`) dışında kaldı. Ön derlemede
  `RAMPA_TUSLAR=0` verildi (tuş kancası aramaz), mod yüklemeyi bu kapatmaz.
- İşlem önceliği: dilih başlatıcısı oyunu `launcher.ini priority` (Yiğit: `above`) ile açar; Rampa uygulamıyor.
- dilih'in `prepare_shaders = off` (Skip) seçimi Rampa'da yok sayılıyor (kural gereği); kullanıcıya söylenmiyor.
- Rampa, dilih'in launcher'da seçilen çözünürlük/ekran modunu (`resolution`, `window`, `display`) kendi ek seçenekleri
  verilmedikçe uygulamaz; bunlar settings.ini'de (F10 ile ortak) olduğu için oyun yine aynı değeri okur. `window`/`display`
  dilih başlatıcısının pencere yerleştirmesi, Rampa'da `ek_monitor`/`ek_ekran` karşılığı.
- `tus::kontrol_modu_yaz` dilih'e de `menu_style.ini controls = mnk` yazıyor; dilih larp.exe'de bu dosya adı yok, etkisiz.
- Doğrulama: `cargo test --profile hizli` ve `cargo build --profile hizli` sonuçları raporda.
