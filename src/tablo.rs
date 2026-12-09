//! larp settings.ini'deki tüm grafik ayarları: bölüm, anahtar, geçerli değerler (larp v1.1.6'nın kendi
//! "Values:" listelerinden), Türkçe ad, sade Türkçe açıklama, grup. Dosyada "Values:" yorumu varsa o
//! önce gelir (larp yeni değer eklerse); dosya yoksa ya da yorumsuzsa buradaki liste kullanılır.
//! İngilizce ad ve açıklama dosyanın kendi yorumlarından okunur.

pub struct Tanim {
    pub bolum: &'static str,
    pub anahtar: &'static str,
    pub en: &'static str,
    pub degerler: &'static str,
    pub ad: &'static str,
    pub aciklama: &'static str,
    pub grup: u8,
}

/// (Türkçe, İngilizce)
pub const GRUPLAR: &[(&str, &str)] = &[
    ("Görüntü ve hız", "Picture and speed"),
    ("Dokular", "Textures"),
    ("Gölgeler", "Shadows"),
    ("Işık, yansıma, hava", "Light, reflections, atmosphere"),
    ("Mesafe ve ayrıntı", "Distance and detail"),
    ("Su", "Water"),
    ("İnsanlar, araçlar, doğa", "People, vehicles, nature"),
    ("Gelişmiş", "Advanced"),
    // Rampa'nın tablosunda olmayan, portun exe'sindeki katalogdan gelen ayarlar (katalog.rs); son grup kalmalı
    ("Portun diğer ayarları", "More settings from your port"),
];

const KALITE: &str = "default, low, medium, high, ultra";
const ACIK: &str = "default, off, on";
const MESAFE: &str = "default, 0.25, 0.5, 0.75, 1, 1.5, 2, 4";

macro_rules! a {
    ($b:literal, $k:literal, $en:literal, $d:expr, $ad:literal, $ac:literal, $g:literal) => {
        Tanim { bolum: $b, anahtar: $k, en: $en, degerler: $d, ad: $ad, aciklama: $ac, grup: $g }
    };
}

pub const TUM: &[Tanim] = &[
    // 0 görüntü ve hız
    a!("picture", "upscaler", "Upscaler", "default, off, dlss, fsr, dittosr", "Ölçekleyici", "Küçük çizip net büyütür, fps artar. RTX'te DLSS, diğerlerinde FSR.", 0),
    a!("picture", "upscaler_mode", "Upscaler mode", "default, native, ultra quality, quality, balanced, performance, ultra performance", "Ölçekleme modu", "Performans daha akıcı, Kalite daha net.", 0),
    a!("picture", "upscaler_sharpening", "Upscaler sharpening", "default, off, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1", "Keskinlik", "Büyütülmüş görüntüyü keskinleştirir. 0,5 iyi başlangıç.", 0),
    a!("picture", "frame_generation", "Frame generation", "default, off, 2x, 3x, 4x, 5x, 6x", "Kare üretimi", "Kareler arasına kare ekler. Ölçekleyici açık olmalı.", 0),
    a!("picture", "frame_generator", "Frame generator", "default, dlss, fsr, mvfg, ditto", "Kare üretici", "DLSS'inki yalnız RTX 40/50'de. Diğerlerinde FSR ya da MVFG.", 0),
    a!("picture", "reflex", "NVIDIA Reflex", "default, off, on, boost", "NVIDIA Reflex", "Tuşa daha çabuk tepki. NVIDIA'da açık kalsın.", 0),
    a!("picture", "antilag2", "AMD Anti-Lag 2", ACIK, "AMD Anti-Lag 2", "AMD kartlarda giriş gecikmesini düşürür. Kare üretimi açıkken kendiliğinden kapanır.", 0),
    a!("picture", "scaling_mode", "Render scale (title's)", "default, 1/1, 1/2, 2/3, 3/4, 4/5, 5/6, 7/8, 9/10, 11/12, 14/15, 29/30", "Çizim boyutu (oyunun)", "Ölçekleyici kapalıyken ne kadar küçük çizilsin.", 0),
    a!("picture", "taa", "Temporal anti-aliasing", "default, 0, 1, 2", "Kenar yumuşatma (TAA)", "0 kapalı. Kapatınca kenarlar tırtıklı olur.", 0),
    a!("picture", "motion_blur", "Motion blur", ACIK, "Hareket bulanıklığı", "Hızlı dönüşte bulanıklık. Başın dönüyorsa kapat.", 0),
    a!("picture", "motion_blur_limit", "Motion blur limit", "default, 4, 8, 12, 16, 24, 32", "Bulanıklık uzunluğu", "En uzun bulanıklık izi. Oyunun kendi değeri 16.", 0),
    a!("picture", "motion_blur_scale", "Motion blur scale", "default, 0.25, 0.5, 0.75, 1, 1.5, 2", "Bulanıklık gücü", "Bulanıklığın şiddeti. Oyunun kendi değeri 1.", 0),
    a!("picture", "gamma", "Gamma", "default, 0 to 30", "Parlaklık (gamma)", "Çok karanlıksa artır. Oyunun kendi değeri 15.", 0),
    a!("picture", "sync_interval", "Sync interval", "default, 1, 2, 3, 4", "Dikey eşitleme aralığı", "Yalnız kare sınırı 0 iken işe yarar. Dokunmana gerek yok.", 0),
    a!("picture", "first_person", "First-person view", "off, on", "Birinci şahıs kamera", "Oyunda F7 ile de açılıp kapanır.", 0),
    a!("untested", "desired_fps", "Desired frame rate", "default, 30, 40, 60", "İstenen fps (iç)", "Oyunun içinde tuttuğu ikinci bir fps değeri.", 7),
    // 1 dokular
    a!("picture", "texture_detail", "Texture detail", "default, full, 1 level down, 2 levels down", "Doku ayrıntısı", "Kart belleği dolarsa takılır. 8 GB ve altında düşür.", 1),
    a!("untested", "texture_quality", "Texture quality", KALITE, "Doku kalitesi", "Dokuların genel kalitesi.", 1),
    a!("untested", "texture_streaming_quality", "Texture streaming quality", KALITE, "Doku yükleme kalitesi", "Uzaktan yaklaşırken dokuların ne kadar iyi yüklendiği.", 1),
    a!("untested", "max_tex_upgrades_per_frame", "Texture upgrades a frame", "default, 1, 2, 5, 10, 20, 40", "Kare başına doku yükseltme", "Az: daha akıcı ama dokular geç netleşir.", 1),
    a!("untested", "decal_quality", "Decal quality", KALITE, "Çıkartma kalitesi", "Kan, kurşun izi, yazı gibi yüzey izleri.", 1),
    a!("untested", "decoration_resolution_shift", "Decoration texture shift", "default, 0, 1, 2, 3", "Süs dokusu küçültme", "Yüksek değer = süs dokuları daha düşük çözünürlük.", 1),
    a!("untested", "pom_quality", "Parallax occlusion quality", KALITE, "Derinlik efekti", "Taş ve tuğlaya sahte derinlik verir.", 1),
    a!("untested", "manual_mip_bias", "Texture level bias", "default, -2, -1, -0.5, 0, 0.5, 1", "Doku keskinlik ayarı", "Eksi: daha keskin, artı: daha bulanık ama hafif.", 1),
    a!("untested", "tex_lod_scale_global", "Texture distance, all", MESAFE, "Doku mesafesi (hepsi)", "Net dokuların ne kadar uzağa kadar görüneceği.", 1),
    a!("untested", "tex_lod_scale_mat_high", "Texture distance, high mat.", "default, 0.0625, 0.125, 0.1875, 0.25, 0.375, 0.5, 1", "Doku mesafesi (yüksek)", "Ayrıntılı malzemelerin net görünme mesafesi.", 1),
    a!("untested", "tex_lod_scale_mat_med", "Texture distance, medium mat.", "default, 0.125, 0.25, 0.375, 0.5, 0.75, 1, 2", "Doku mesafesi (orta)", "Orta malzemelerin net görünme mesafesi.", 1),
    a!("untested", "tex_lod_scale_mat_low", "Texture distance, low mat.", MESAFE, "Doku mesafesi (düşük)", "Basit malzemelerin net görünme mesafesi.", 1),
    a!("untested", "tex_lod_scale_buildings", "Texture distance, buildings", MESAFE, "Doku mesafesi (binalar)", "Binaların net görünme mesafesi.", 1),
    a!("untested", "tex_lod_scale_objects", "Texture distance, objects", MESAFE, "Doku mesafesi (nesneler)", "Eşyaların net görünme mesafesi.", 1),
    a!("untested", "tex_lod_scale_hd", "Texture distance, HD models", MESAFE, "Doku mesafesi (HD)", "Yüksek ayrıntılı modellerin mesafesi.", 1),
    a!("untested", "tex_lod_scale_orphan_hd", "Texture distance, lone HD", MESAFE, "Doku mesafesi (tek HD)", "Tek başına duran HD modellerin mesafesi.", 1),
    a!("untested", "tex_lod_scale_lod", "Texture distance, distant", "default, 0.5, 1, 1.5, 2, 3, 4, 8", "Doku mesafesi (uzak)", "Uzak modellerin doku mesafesi.", 1),
    a!("untested", "tex_lod_scale_slod1", "Texture distance, far 1", "default, 1, 2, 3, 4, 6, 8, 16", "Doku mesafesi (çok uzak 1)", "En uzak katman 1.", 1),
    a!("untested", "tex_lod_scale_slod2", "Texture distance, far 2", "default, 2, 4, 6, 8, 12, 16, 32", "Doku mesafesi (çok uzak 2)", "En uzak katman 2.", 1),
    a!("untested", "tex_lod_scale_slod3", "Texture distance, far 3", "default, 4, 8, 12, 16, 24, 32, 64", "Doku mesafesi (çok uzak 3)", "En uzak katman 3.", 1),
    a!("untested", "tex_lod_scale_slod4", "Texture distance, far 4", "default, 8, 16, 24, 32, 48, 64, 128", "Doku mesafesi (çok uzak 4)", "En uzak katman 4.", 1),
    // 2 gölgeler
    a!("untested", "directional_shadow_quality", "Sun shadow quality", KALITE, "Güneş gölgeleri", "Gölgelerin netliği. FPS'i en çok etkileyenlerden.", 2),
    a!("untested", "local_shadow_quality", "Local shadow quality", KALITE, "Lamba gölgeleri", "Sokak lambası, far gibi ışıkların gölgeleri.", 2),
    a!("untested", "shadow_soft_shadows", "Soft shadows", KALITE, "Yumuşak gölgeler", "Gölge kenarlarının yumuşaklığı.", 2),
    a!("untested", "shadow_long_shadows", "Long shadows", ACIK, "Uzun gölgeler", "Akşamüstü uzayan gölgeler.", 2),
    a!("untested", "shadow_grass_shadows", "Grass shadows", KALITE, "Çim gölgeleri", "Çimlerin gölgesi. Kapatmak fps kazandırır.", 2),
    a!("untested", "shadow_particle_shadows", "Particle shadows", ACIK, "Parçacık gölgeleri", "Duman, toz gibi efektlerin gölgesi.", 2),
    a!("untested", "shadow_alpha_shadow_quality", "See-through shadow quality", KALITE, "Saydam gölgeler", "Çit, yaprak gibi delikli şeylerin gölgesi.", 2),
    a!("untested", "shadow_alpha_tinted_shadows", "Tinted see-through shadows", ACIK, "Renkli saydam gölgeler", "Renkli camların gölgesi.", 2),
    a!("untested", "directional_screen_space_shadow_quality", "Sun screen-space shadows", "default, 0, 1, 2, 3", "Ekran gölgeleri", "Küçük ayrıntıların ince gölgeleri.", 2),
    a!("untested", "world_height_shadow_quality", "Height-map shadow quality", "default, 0, 1, 2, 3", "Arazi gölgeleri", "Tepe ve dağların gölgesi.", 2),
    a!("untested", "rt_directional_shadows", "Ray-traced sun shadows", KALITE, "Işın izlemeli güneş gölgesi", "Çok gerçekçi ama çok ağır.", 2),
    a!("untested", "rt_local_shadows", "Ray-traced local shadows", KALITE, "Işın izlemeli lamba gölgesi", "Çok gerçekçi ama çok ağır.", 2),
    a!("untested", "rt_lod_light_shadows", "Ray-traced distant lights", ACIK, "Işın izlemeli uzak ışıklar", "Uzak ışıkların gölgesi. Ağır.", 2),
    a!("untested", "rt_dynamic_shadows", "Ray-traced moving shadows", ACIK, "Işın izlemeli hareketli gölge", "Hareket eden şeylerin gölgesi. Ağır.", 2),
    // 3 ışık, yansıma, hava
    a!("untested", "lighting_quality", "Lighting quality", KALITE, "Işık kalitesi", "Genel aydınlatma.", 3),
    a!("untested", "global_illumination_quality", "Global illumination quality", KALITE, "Dolaylı ışık", "Işığın yüzeylerden sekmesi. Ağır.", 3),
    a!("untested", "reflection_quality", "Reflection quality", KALITE, "Yansımalar", "Cam, araba, ıslak zemin yansımaları.", 3),
    a!("untested", "mirror_quality", "Mirror quality", KALITE, "Ayna kalitesi", "Aynalardaki görüntü.", 3),
    a!("untested", "ssro_sample_count", "Screen-space samples", "default, 1, 2, 4, 8", "Ekran yansıma örneği", "Yansıma ve gölgelendirme ayrıntısı. Az = hızlı.", 3),
    a!("untested", "volumetrics_quality", "Volumetrics quality", KALITE, "Sis ve ışık huzmesi", "Sis, toz, ışık huzmeleri.", 3),
    a!("untested", "volumetrics_lighting_quality", "Volumetric lighting quality", KALITE, "Sis aydınlatması", "Sisin içindeki ışık.", 3),
    a!("untested", "volumetrics_raymarch_resolution_unclamped", "Volumetric full resolution", ACIK, "Tam çözünürlüklü sis", "Daha güzel sis, ağır.", 3),
    a!("untested", "particle_quality", "Particle quality", KALITE, "Parçacık efektleri", "Patlama, kıvılcım, duman.", 3),
    a!("untested", "lens_flares_screen_res_div_exponent", "Lens flare resolution shift", "default, 0 to 4", "Mercek parlaması küçültme", "Yüksek değer = daha hafif parlamalar.", 3),
    a!("untested", "timecycle_quality", "Time-of-day quality", KALITE, "Gün döngüsü kalitesi", "Gün doğumu, gün batımı efektleri.", 3),
    a!("untested", "alpha_transmission", "Light through thin surfaces", KALITE, "İnce yüzeyden geçen ışık", "Yaprak ve kumaştan sızan ışık.", 3),
    a!("untested", "subsurface_scatter_quality", "Subsurface scattering", KALITE, "Cilt ışığı", "Ten ve cildin gerçekçi görünmesi.", 3),
    a!("untested", "bvh_quality", "Ray-tracing structure quality", KALITE, "Işın izleme yapısı", "Işın izleme kullanan efektlerin temeli.", 3),
    // 4 mesafe ve ayrıntı
    a!("untested", "lod_scale", "Object detail distance", MESAFE, "Nesne ayrıntı mesafesi", "Ayrıntılı modellerin ne kadar uzağa kadar görüneceği.", 4),
    a!("untested", "small_cull_threshold", "Small object cull size", "default, 0, 0.5, 1, 2, 4", "Küçük nesneleri gizleme", "Yüksek = küçük şeyler çizilmez, fps artar.", 4),
    a!("untested", "imposter_quality", "Imposter quality", KALITE, "Uzak nesne kalitesi", "Uzaktaki düz yedek modeller.", 4),
    a!("untested", "tessellation", "Tessellation", KALITE, "Yüzey ayrıntısı (tesselasyon)", "Yüzeylere ek geometri ekler.", 4),
    a!("untested", "deepsurface_quality", "Deep surface quality", KALITE, "Çamur, kum, kar izleri", "Ayak ve teker izleri.", 4),
    a!("untested", "damage_models_enabled", "Damage models", ACIK, "Hasar modelleri", "Araba ve eşyaların hasar görmesi.", 4),
    a!("untested", "graphics_quality_preset", "Graphics quality preset", "default, 0, 1, 2, 3", "Oyunun kendi ön ayarı", "Oyunun iç değeri. Dokunmana gerek yok.", 7),
    // 5 su
    a!("untested", "water_quality", "Water quality", KALITE, "Su kalitesi", "Denizin ve suyun genel görünümü.", 5),
    a!("untested", "water_lighting_quality", "Water lighting quality", KALITE, "Su aydınlatması", "Suyun üstündeki ışık.", 5),
    a!("untested", "water_simulation_quality", "Water simulation quality", KALITE, "Su hareketi", "Dalga ve akıntı hesabı.", 5),
    a!("untested", "water_surface_wave_sim_quality", "Water wave simulation", KALITE, "Dalga ayrıntısı", "Su yüzeyindeki küçük dalgalar.", 5),
    a!("untested", "water_tessellation_quality", "Water tessellation", KALITE, "Su yüzeyi ayrıntısı", "Dalgaların şekli.", 5),
    a!("untested", "water_reflection_res_x", "Water reflection width", "default, 256, 512, 1024, 2048", "Su yansıması genişliği", "Yansımanın çözünürlüğü (yatay).", 5),
    a!("untested", "water_reflection_res_y", "Water reflection height", "default, 128, 256, 512, 1024", "Su yansıması yüksekliği", "Yansımanın çözünürlüğü (dikey).", 5),
    a!("untested", "water_reflection_ssr", "Water screen-space reflection", ACIK, "Suda ekran yansıması", "Sudaki ek yansımalar.", 5),
    // 6 insanlar, araçlar, doğa
    a!("untested", "ped_max_texture_quality", "People texture limit", KALITE, "İnsan dokuları", "Karakterlerin doku sınırı.", 6),
    a!("untested", "ped_prop_max_texture_quality", "People props texture limit", KALITE, "İnsan eşyaları dokusu", "Şapka, gözlük, çanta dokuları.", 6),
    a!("untested", "hair_simulation_quality", "Hair simulation quality", KALITE, "Saç hareketi", "Saçın rüzgarda hareketi.", 6),
    a!("untested", "hair_gpu_memory_budget", "Hair memory budget", KALITE, "Saç belleği", "Saçlara ayrılan kart belleği.", 6),
    a!("untested", "fur_display_quality", "Fur display quality", KALITE, "Hayvan tüyü", "Hayvanların tüyleri.", 6),
    a!("untested", "vehicle_max_texture_quality", "Vehicle texture limit", KALITE, "Araç dokuları", "Arabaların doku sınırı.", 6),
    a!("untested", "vehicle_hd_count", "High-detail vehicles", "default, 0, 1, 2, 3, 4, 6, 8", "Ayrıntılı araç sayısı", "Aynı anda kaç araç tam ayrıntılı.", 6),
    a!("untested", "vehicle_lod_bias", "Vehicle detail bias", "default, -1, -0.5, 0, 0.5, 1", "Araç ayrıntı eğilimi", "Eksi = araçlar daha erken sadeleşir.", 6),
    a!("untested", "weapon_max_texture_quality", "Weapon texture limit", KALITE, "Silah dokuları", "Silahların doku sınırı.", 6),
    a!("untested", "tree_quality", "Tree quality", KALITE, "Ağaç kalitesi", "Ağaç ve bitkiler.", 6),
    a!("untested", "tree_tessellation_enabled", "Tree tessellation", ACIK, "Ağaç ayrıntısı", "Ağaçlara ek geometri.", 6),
    a!("untested", "grass_lod", "Grass detail distance", MESAFE, "Çim mesafesi", "Çimlerin ne kadar uzağa kadar çizileceği.", 6),
    // 7 gelişmiş
    a!("untested", "async_compute_enabled", "Asynchronous compute", ACIK, "Eşzamansız hesaplama", "Kartın iki işi aynı anda yapması. Sorun yoksa dokunma.", 7),
    a!("untested", "transfer_queues_enabled", "Transfer queues", ACIK, "Aktarım kuyrukları", "Veri aktarımı için ayrı kuyruk. Dokunma.", 7),
    a!("untested", "vrs_enabled", "Variable-rate shading", ACIK, "Değişken gölgelendirme", "Önemsiz yerleri daha kaba çizer, fps artar.", 7),
    a!("untested", "map_msaa", "Map multisampling", ACIK, "Harita kenar yumuşatma", "Haritadaki çizgilerin pürüzsüzlüğü.", 7),
    a!("untested", "sharpen_intensity", "Sharpening strength (adv.)", "default, 0, 0.25, 0.5, 0.75, 1, 1.25, 1.5, 2", "Ek keskinlik", "Oyunun ikinci keskinlik değeri.", 7),
];

/// Gimzzy V4'e özel settings.ini anahtarları (yalnız settings.ini'de varsa Grafik → Tüm ayarlar'da görünür).
pub const GIMZZY_TUM: &[Tanim] = &[
    a!("picture", "dlss_model", "DLSS model", "default, M, K, J, L", "DLSS modeli", "Hangi DLSS modeli çalışsın (M, K, J, L). İnce tellerde parlama varsa değiştir.", 0),
    a!("picture", "dlss_mfg_unlock", "DLSS multi frame generation", ACIK, "RTX 40 çoklu kare üretimi", "RTX 40 kartta dış modsuz 3x–6x DLSS kare üretimi açar (sonraki açılışta).", 0),
    a!("picture", "even_pacing", "Even frame pacing", ACIK, "Dengeli kare zamanlaması", "Kare üretimiyle titreşimi azaltır (sonraki açılışta).", 0),
    a!("picture", "reflex_limit", "Reflex frame limit", ACIK, "Reflex kare sınırı", "Kare hızı sınırını NVIDIA Reflex tutar (kare üretimiyle önerilir).", 0),
    a!("picture", "speckle_filter", "Speckle filter", ACIK, "Benek temizleyici", "Karanlık odalarda ve camlarda tekil beyaz/siyah noktaları temizler.", 0),
    a!("picture", "luma_sharpen", "Extra sharpening", "default, off, low, medium, high", "Ek keskinleştirme", "Arayüzün altından görüntüyü keskinleştirir (sonraki açılışta).", 0),
    a!("picture", "vibrance", "Colour boost", "default, off, low, medium, high", "Renk canlılığı", "Soluk renkleri canlandırır (sonraki açılışta).", 0),
    a!("picture", "lens_flare", "Lens flare", ACIK, "Mercek parlaması", "Kapalı: güneş/far parlamasını kapatır (sonraki açılışta).", 0),
    a!("picture", "aim_vignette", "Aiming vignette", ACIK, "Nişan kenar karartması", "Kapalı: nişan alırken veya hızlı giderken kenar karartmasını kaldırır.", 0),
    a!("picture", "no_vignette", "Remove vignette", ACIK, "Kenar karartmasını kaldır", "Ekran köşelerindeki karartmayı kaldırır (sonraki açılışta).", 0),
    a!("picture", "skip_game_taa", "Skip the game's TAA", ACIK, "Oyun TAA'sını atla", "DLSS/FSR açıkken oyunun kendi TAA'sını kapatır; ince telleri netleştirebilir.", 0),
    a!("picture", "texture_cache", "Texture cache cap", "default, no cap, 2gb, 3gb, 4gb, 6gb", "Doku önbellek sınırı", "Ekranda olmayan dokular için en çok ne kadar VRAM tutulsun.", 1),
    a!("picture", "memory_saver", "Memory Saver", "default, auto, off, on", "RAM koruyucu", "Kullanılmayan sistem belleğini daha erken bırakır (32 GB ve altında yararlı).", 7),
    a!("picture", "weather_fix", "Weather fix", ACIK, "Hava durumu düzeltmesi", "Görev sonrası takılan havayı açar ve mevsimleri hikâyeyle uyumlu tutar.", 7),
    a!("picture", "vehicle_camera", "Driving camera", "default, on, auto, off", "Araç kamerası", "auto: fareyi bırakınca 1,5 sn sonra ortalar; off: hiç ortalamaz.", 7),
    a!("picture", "rt_fast_trace", "RT structures built for tracing", ACIK, "Hızlı ışın izleme yapısı", "Kurulumu biraz yavaş, çizimi daha hızlı ışın izleme (sonraki açılışta).", 2),
    a!("picture", "rt_struct_cache", "Reuse ray-tracing structures", ACIK, "Işın izleme yapısını yeniden kullan", "Tekrar yüklenen ışın izleme yapılarını önbellekten kullanır.", 2),
    // VODKA (skuza-oss/vodka): deneysel ekran efekti anahtarları; shader'lar bir kez yeniden çevrilir (sonraki açılışta)
    a!("picture", "depth_of_field", "Depth of field", ACIK, "Alan derinliği", "Kapalı: alan derinliği bulanıklığı yok, her şey net (deneysel, sonraki açılışta).", 0),
    a!("picture", "vignette", "Vignette", ACIK, "Kenar karartması", "Kapalı: görüntünün köşeleri karartılmaz (deneysel, sonraki açılışta).", 0),
    a!("picture", "dark_edges", "Dark screen edges", ACIK, "Ekran kenarı karartması", "Kapalı: üst, alt ve yan kenarlar karartılmaz. Kare kare bloklar görürsen geri aç (deneysel).", 0),
    a!("picture", "heat_haze", "Heat haze", ACIK, "Sıcak hava titremesi", "Kapalı: sıcak hava dalgalanması olmaz, gökyüzü ve atmosfer aynı kalır (deneysel, sonraki açılışta).", 0),
];

pub fn bul(anahtar: &str) -> Option<&'static Tanim> {
    TUM.iter().chain(GIMZZY_TUM.iter()).find(|t| t.anahtar == anahtar)
}

/// "default, 0 to 30" → ["default", "0", …, "30"]
pub fn degerler(t: &Tanim) -> Vec<String> {
    let mut v = Vec::new();
    for p in t.degerler.split(", ") {
        if let Some((a, b)) = p.split_once(" to ") {
            if let (Ok(a), Ok(b)) = (a.parse::<i32>(), b.parse::<i32>()) {
                v.extend((a..=b).map(|n| n.to_string()));
                continue;
            }
        }
        v.push(p.to_string());
    }
    v
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn tablo_tutarli() {
        let mut gor = std::collections::HashSet::new();
        for t in TUM {
            assert!(gor.insert(t.anahtar), "tekrar: {}", t.anahtar);
            assert!((t.grup as usize) < GRUPLAR.len());
            assert!(degerler(t).len() >= 2, "{}", t.anahtar);
        }
        assert_eq!(degerler(bul("gamma").unwrap()).len(), 32);
        // hazır ayarların yazdığı her anahtar tabloda var ve değeri geçerli
        for kart in [crate::grafik::Kart::Rtx, crate::grafik::Kart::RtxYeni, crate::grafik::Kart::Diger] {
            for i in 0..crate::grafik::ONAYAR.len() {
                for (_, k, v) in crate::grafik::onayar_degerleri(i, kart, 8.0) {
                    let t = bul(k).unwrap_or_else(|| panic!("tabloda yok: {k}"));
                    assert!(degerler(t).contains(&v), "{k} = {v} geçersiz");
                }
            }
        }
    }
}
