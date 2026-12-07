//! Oyun kayıtları. larp (ve onu kullanan her başlatıcı) kaydı `<data>\<TITLE>\saves` altında tutar:
//! `saves\<kullanıcı>\<scid>\<Kap~id>\v<N>\{0,1,manifest}` (SARC00xx = kayıt yuvaları). Her başlatıcının
//! kendi data klasörü olduğu için başlatıcı ya da paket değişince kayıt "kaybolmuş" görünür; buradan
//! bulunur, aktarılır, yedeklenir. Aktarmadan ve geri yüklemeden önce mevcut kayıt her zaman yedeklenir.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Yedeklerin en çok kaçı tutulur (eskisi silinir).
const YEDEK_SAYISI: usize = 15;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ozet {
    /// Kayıt yuvası sayısı (SARC… kapları; bulunamazsa 0).
    pub yuva: usize,
    pub dosya: usize,
    pub boyut: u64,
    /// En yeni dosyanın değişme zamanı (Unix sn).
    pub son: u64,
}

impl Ozet {
    pub fn bos(&self) -> bool {
        self.dosya == 0
    }
}

fn zaman(m: &fs::Metadata) -> u64 {
    m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs())
}

/// Bir kayıt klasörünün özeti.
pub fn ozet(saves: &Path) -> Ozet {
    let mut o = Ozet::default();
    fn gez(d: &Path, derin: usize, o: &mut Ozet) {
        if derin > 8 {
            return;
        }
        for e in fs::read_dir(d).into_iter().flatten().flatten() {
            let Ok(t) = e.file_type() else { continue };
            if t.is_dir() {
                if e.file_name().to_string_lossy().to_ascii_uppercase().starts_with("SARC") {
                    o.yuva += 1;
                }
                gez(&e.path(), derin + 1, o);
            } else if let Ok(m) = e.metadata() {
                o.dosya += 1;
                o.boyut += m.len();
                o.son = o.son.max(zaman(&m));
            }
        }
    }
    gez(saves, 0, &mut o);
    o
}

/// İçinde gerçekten larp biçiminde kayıt var mı (bir yerde "manifest" dosyası).
pub fn gecerli(saves: &Path) -> bool {
    fn ara(d: &Path, derin: usize) -> bool {
        derin <= 7
            && fs::read_dir(d).into_iter().flatten().flatten().any(|e| match e.file_type() {
                Ok(t) if t.is_dir() => ara(&e.path(), derin + 1),
                Ok(_) => e.file_name().eq_ignore_ascii_case("manifest"),
                _ => false,
            })
    }
    saves.is_dir() && ara(saves, 0)
}

/// Bir klasörün içindeki kayıt klasörleri: seçilen klasör bir larp paketi, bir başlatıcının klasörü,
/// bir data klasörü ya da doğrudan "saves" olabilir. Geçersiz/boş olanlar dönmez.
pub fn bul(kok: &Path) -> Vec<PathBuf> {
    let mut v = Vec::new();
    if kok.file_name().map_or(false, |a| a.eq_ignore_ascii_case("saves")) && gecerli(kok) {
        v.push(kok.to_path_buf());
        return v;
    }
    // genişlik öncelikli, en çok 5 alt seviye / 3000 klasör (yanlışlıkla bir disk seçilse de kısa sürer)
    let mut kuyruk = vec![(kok.to_path_buf(), 0usize)];
    let mut sayac = 0;
    while let Some((d, derin)) = (!kuyruk.is_empty()).then(|| kuyruk.remove(0)) {
        for e in fs::read_dir(&d).into_iter().flatten().flatten() {
            if !e.file_type().map_or(false, |t| t.is_dir()) {
                continue;
            }
            sayac += 1;
            if sayac > 3000 {
                return v;
            }
            let ad = e.file_name().to_string_lossy().to_ascii_lowercase();
            let p = e.path();
            if ad == "saves" {
                if gecerli(&p) {
                    v.push(p);
                }
                continue;
            }
            let atla = ad.starts_with('.') || ["cache", "shader-replace", "bin", "logs", "node_modules", "windows", "$recycle.bin"].contains(&ad.as_str());
            if !atla && derin < 5 {
                kuyruk.push((p, derin + 1));
            }
        }
    }
    v
}

/// Başka başlatıcıların bilinen ev klasörleri (kendi data\<TITLE>\saves'leri burada olur).
pub fn bilinen_yerler() -> Vec<(String, PathBuf)> {
    let mut v = Vec::new();
    let ortam = |a: &str| std::env::var_os(a).map(PathBuf::from);
    if let Some(l) = ortam("LOCALAPPDATA") {
        for ad in ["CNF-Larp-AMD", "CNF-Larp", "CNF", "Larp-AMD", "larp", "Darner", "Vertex", "VIctory", "Victory"] {
            v.push((ad.to_string(), l.join(ad)));
        }
    }
    if let Some(a) = ortam("APPDATA") {
        for ad in ["GimzzyLarp", "CNF-Larp-AMD", "CNF-Larp", "larp", "Darner", "Vertex", "VIctory"] {
            v.push((ad.to_string(), a.join(ad)));
        }
    }
    v.retain(|(_, p)| p.is_dir());
    v
}

/// Aktarılabilecek bir kayıt.
#[derive(Clone, Debug)]
pub struct Aday {
    /// "CNF-Larp-AMD", "larp v1.2.0 · Downloads\larp-amd-fix-4.2" gibi.
    pub ad: String,
    pub saves: PathBuf,
    pub ozet: Ozet,
}

/// Bilgisayardaki diğer kayıtlar (şu anki paketinki hariç), en yenisi önce. `paketler`: bul::adaylar'ın
/// açılmış larp paketleri (ad, klasör, data klasörü).
pub fn adaylar(simdiki: &Path, paketler: &[(String, PathBuf)]) -> Vec<Aday> {
    adaylar_in(simdiki, paketler, bilinen_yerler())
}

fn adaylar_in(simdiki: &Path, paketler: &[(String, PathBuf)], bilinen: Vec<(String, PathBuf)>) -> Vec<Aday> {
    let ayni = |a: &Path, b: &Path| match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    };
    let mut v: Vec<Aday> = Vec::new();
    let mut ekle = |ad: String, saves: PathBuf| {
        if ayni(&saves, simdiki) || v.iter().any(|a| ayni(&a.saves, &saves)) {
            return;
        }
        let ozet = ozet(&saves);
        if !ozet.bos() {
            v.push(Aday { ad, saves, ozet });
        }
    };
    for (ad, data) in paketler {
        for s in bul(data) {
            ekle(ad.clone(), s);
        }
    }
    for (ad, ev) in bilinen {
        for s in bul(&ev) {
            ekle(ad.clone(), s);
        }
    }
    v.sort_by(|a, b| b.ozet.son.cmp(&a.ozet.son));
    v
}

fn kopyala(kaynak: &Path, hedef: &Path) -> std::io::Result<()> {
    fs::create_dir_all(hedef)?;
    for e in fs::read_dir(kaynak)? {
        let e = e?;
        let h = hedef.join(e.file_name());
        if e.file_type()?.is_dir() {
            kopyala(&e.path(), &h)?;
        } else {
            fs::copy(e.path(), h)?;
        }
    }
    Ok(())
}

fn yedek_kok() -> Option<PathBuf> {
    crate::ayar::veri_dir().map(|d| d.join("kayit-yedek"))
}

/// Yedekler, en yenisi önce: (klasör, Unix zamanı, neden).
pub fn yedekler() -> Vec<(PathBuf, u64, String)> {
    yedekler_in(yedek_kok().as_deref())
}

fn yedekler_in(kok: Option<&Path>) -> Vec<(PathBuf, u64, String)> {
    let Some(kok) = kok else { return vec![] };
    let mut v: Vec<(PathBuf, u64, String)> = fs::read_dir(kok)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let ad = e.file_name().to_string_lossy().into_owned();
            let (z, neden) = ad.split_once('-')?;
            let z: u64 = z.parse().ok()?;
            let saves = e.path().join("saves");
            saves.is_dir().then(|| (saves, z, neden.to_string()))
        })
        .collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    v
}

/// `saves`in yedeğini alır (boşsa ya da en son yedekle aynıysa almaz). Döner: alınan yedeğin klasörü.
pub fn yedekle(saves: &Path, neden: &str) -> Result<Option<PathBuf>, String> {
    yedekle_in(saves, neden, yedek_kok().as_deref())
}

fn yedekle_in(saves: &Path, neden: &str, kok: Option<&Path>) -> Result<Option<PathBuf>, String> {
    let Some(kok) = kok else { return Err(t!("Rampa'nın veri klasörü bulunamadı.", "Rampa's data folder was not found.")) };
    let o = ozet(saves);
    if o.bos() {
        return Ok(None);
    }
    let onceki = yedekler_in(Some(kok));
    if onceki.first().map_or(false, |(s, _, _)| ozet(s) == o) {
        return Ok(None);
    }
    let mut z = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    // aynı saniyede iki yedek (aktarma öncesi + Oyna): adı çakışmasın
    while onceki.iter().any(|(_, t, _)| *t == z) {
        z += 1;
    }
    let hedef = kok.join(format!("{z}-{neden}")).join("saves");
    if let Err(e) = kopyala(saves, &hedef) {
        let _ = fs::remove_dir_all(hedef.parent().unwrap_or(&hedef));
        return Err(t!("Kayıt yedeklenemedi: {e}", "Could not back up the saves: {e}"));
    }
    if ozet(&hedef).dosya != o.dosya {
        let _ = fs::remove_dir_all(hedef.parent().unwrap_or(&hedef));
        return Err(t!("Kayıt yedeği eksik çıktı, alınmadı.", "The save backup came out incomplete and was dropped."));
    }
    for (s, _, _) in yedekler_in(Some(kok)).into_iter().skip(YEDEK_SAYISI) {
        if let Some(p) = s.parent() {
            let _ = fs::remove_dir_all(p);
        }
    }
    Ok(Some(hedef))
}

/// `kaynak` kayıtlarını `hedef` (şu anki paketin saves klasörü) yerine koyar. Önce hedefteki kayıt yedeklenir;
/// kopya tam değilse hiçbir şey değişmez. Döner: aktarılan kaydın özeti ve (varsa) alınan yedek.
pub fn aktar(kaynak: &Path, hedef: &Path) -> Result<(Ozet, Option<PathBuf>), String> {
    aktar_in(kaynak, hedef, yedek_kok().as_deref())
}

fn aktar_in(kaynak: &Path, hedef: &Path, kok: Option<&Path>) -> Result<(Ozet, Option<PathBuf>), String> {
    let ko = ozet(kaynak);
    if ko.bos() || !gecerli(kaynak) {
        return Err(t!("Seçilen yerde larp kaydı yok.", "There is no larp save in the chosen place."));
    }
    if let (Ok(a), Ok(b)) = (fs::canonicalize(kaynak), fs::canonicalize(hedef)) {
        if a == b {
            return Err(t!("Bu zaten şu anki paketin kaydı.", "That is already the current package's save."));
        }
        if b.starts_with(&a) || a.starts_with(&b) {
            return Err(t!("Kaynak ve hedef iç içe: aktarılamaz.", "Source and target are nested: can't copy."));
        }
    }
    let yedek = if ozet(hedef).bos() { None } else { yedekle_in(hedef, "aktarma-oncesi", kok)? };
    // en son yedek zaten aynıysa yedekle_in yeni yedek almaz; o durumda da elde bir kopya var demektir
    let ust = hedef.parent().ok_or_else(|| t!("Hedef klasör geçersiz.", "The target folder is invalid."))?;
    fs::create_dir_all(ust).map_err(|e| t!("Klasör açılamadı: {e}", "Could not create the folder: {e}"))?;
    let yeni = ust.join("saves.rampa-yeni");
    let eski = ust.join("saves.rampa-eski");
    let _ = fs::remove_dir_all(&yeni);
    let _ = fs::remove_dir_all(&eski);
    if let Err(e) = kopyala(kaynak, &yeni) {
        let _ = fs::remove_dir_all(&yeni);
        return Err(t!("Kayıt kopyalanamadı: {e}", "Could not copy the save: {e}"));
    }
    if ozet(&yeni).dosya != ko.dosya {
        let _ = fs::remove_dir_all(&yeni);
        return Err(t!("Kayıt kopyası eksik çıktı; hiçbir şey değişmedi.", "The save copy came out incomplete; nothing was changed."));
    }
    if hedef.exists() {
        fs::rename(hedef, &eski).map_err(|e| {
            let _ = fs::remove_dir_all(&yeni);
            t!("Mevcut kayıt kenara alınamadı (oyun açık olabilir): {e}", "Could not move the current save aside (the game may be running): {e}")
        })?;
    }
    if let Err(e) = fs::rename(&yeni, hedef) {
        let _ = fs::rename(&eski, hedef);
        let _ = fs::remove_dir_all(&yeni);
        return Err(t!("Kayıt yerine konamadı: {e}", "Could not put the save in place: {e}"));
    }
    let _ = fs::remove_dir_all(&eski);
    Ok((ko, yedek))
}

/// Paket ya da başlatıcı değişince: `onceki` (en son oynanan kayıt) şu anki paketinkinden (`simdi`) yeniyse
/// onu getirir (şu anki önce yedeklenir). Döner: getirildiyse özeti; aynı klasör, eski ya da boşsa None.
pub fn son_oynanani_getir(onceki: &Path, simdi: &Path) -> Result<Option<Ozet>, String> {
    son_oynanani_getir_in(onceki, simdi, yedek_kok().as_deref())
}

fn son_oynanani_getir_in(onceki: &Path, simdi: &Path, kok: Option<&Path>) -> Result<Option<Ozet>, String> {
    let ayni = match (fs::canonicalize(onceki), fs::canonicalize(simdi)) {
        (Ok(a), Ok(b)) => a == b,
        _ => onceki == simdi,
    };
    if ayni || !gecerli(onceki) {
        return Ok(None);
    }
    let (o, s) = (ozet(onceki), ozet(simdi));
    // bir dakikadan az fark: aynı kayıt sayılır (kopyalama saati oynatabilir)
    if o.bos() || o.son <= s.son + 60 {
        return Ok(None);
    }
    aktar_in(onceki, simdi, kok).map(|(o, _)| Some(o))
}

#[cfg(test)]
mod test {
    use super::*;

    fn kayit_yaz(saves: &Path, yuva: &str, veri: &str) {
        let d = saves.join("0009000000000001").join("00000000-0000-0000-0000-00007952987a").join(yuva).join("v1");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("0"), veri).unwrap();
        fs::write(d.join("manifest"), "m").unwrap();
    }

    #[test]
    fn bulunur_aktarilir_yedeklenir_geri_alinir() {
        let k = std::env::temp_dir().join(format!("rampa-kayit-{}", std::process::id()));
        let _ = fs::remove_dir_all(&k);
        let yk = k.join("yedek");
        // başka başlatıcı: %LOCALAPPDATA%\CNF-Larp-AMD\data\7952987A\saves
        let baska = k.join("CNF-Larp-AMD").join("data").join("7952987A").join("saves");
        kayit_yaz(&baska, "SARC0000~a", "baska");
        kayit_yaz(&baska, "SARC0015~b", "baska2");
        // şu anki paket: kendi kaydı var
        let paket = k.join("Larp");
        let hedef = paket.join("data").join("7952987A").join("saves");
        kayit_yaz(&hedef, "SARC0000~a", "benim");
        fs::create_dir_all(paket.join("cache").join("saves")).unwrap(); // önbellekteki "saves" sayılmaz

        assert_eq!(bul(&k.join("CNF-Larp-AMD")), vec![baska.clone()]);
        assert_eq!(bul(&baska), vec![baska.clone()]);
        assert_eq!(bul(&paket), vec![hedef.clone()]);
        let o = ozet(&baska);
        assert_eq!((o.yuva, o.dosya), (2, 4));

        let (ao, yedek) = aktar_in(&baska, &hedef, Some(&yk)).unwrap();
        assert_eq!(ao.yuva, 2);
        let kayit0 = |s: &Path, y: &str| fs::read_to_string(s.join("0009000000000001").join("00000000-0000-0000-0000-00007952987a").join(y).join("v1").join("0")).unwrap();
        assert_eq!(kayit0(&hedef, "SARC0000~a"), "baska");
        assert_eq!(kayit0(&hedef, "SARC0015~b"), "baska2");
        // eski kayıt yedekte; kaynak yerinde duruyor
        let yedek = yedek.expect("aktarmadan önce yedek alınır");
        assert_eq!(kayit0(&yedek, "SARC0000~a"), "benim");
        assert_eq!(kayit0(&baska, "SARC0000~a"), "baska");
        assert!(!hedef.with_file_name("saves.rampa-yeni").exists() && !hedef.with_file_name("saves.rampa-eski").exists());

        // aynı kayıt tekrar yedeklenmez; yedekten geri yüklenir
        assert_eq!(yedekle_in(&hedef, "oyna", Some(&yk)).unwrap().map(|_| ()), Some(()));
        assert!(yedekle_in(&hedef, "oyna", Some(&yk)).unwrap().is_none(), "değişmeyen kayıt ikinci kez yedeklenmez");
        aktar_in(&yedek, &hedef, Some(&yk)).unwrap();
        assert_eq!(kayit0(&hedef, "SARC0000~a"), "benim");
        assert!(ozet(&hedef).dosya == 2);

        // kendine aktarma ve kayıtsız yer reddedilir, hedef değişmez
        assert!(aktar_in(&hedef, &hedef, Some(&yk)).is_err());
        assert!(aktar_in(&paket.join("cache"), &hedef, Some(&yk)).is_err());
        assert_eq!(kayit0(&hedef, "SARC0000~a"), "benim");

        // boş pakete aktarma: yedek gerekmez
        let bos = k.join("Bos").join("data").join("7952987A").join("saves");
        let (_, y) = aktar_in(&baska, &bos, Some(&yk)).unwrap();
        assert!(y.is_none());
        assert_eq!(ozet(&bos).dosya, 4);

        // adaylar: şu anki hariç, paketlerdekiler + bilinenler
        let a = adaylar_in(&hedef, &[("larp v1.2.0".into(), k.join("CNF-Larp-AMD").join("data")), ("Bos".into(), k.join("Bos").join("data"))], vec![("CNF-Larp-AMD".into(), k.join("CNF-Larp-AMD"))]);
        assert_eq!(a.len(), 2);
        assert!(a.iter().all(|x| x.saves != hedef));

        // yedek sınırı
        for i in 0..(YEDEK_SAYISI + 3) {
            kayit_yaz(&hedef, "SARC0000~a", &"x".repeat(i + 10));
            yedekle_in(&hedef, "oyna", Some(&yk)).unwrap();
        }
        assert_eq!(yedekler_in(Some(&yk)).len(), YEDEK_SAYISI);
        let _ = fs::remove_dir_all(k);
    }

    #[test]
    fn son_oynanan_kayit_yeni_pakete_gelir() {
        let k = std::env::temp_dir().join(format!("rampa-kayit-son-{}", std::process::id()));
        let _ = fs::remove_dir_all(&k);
        let yk = k.join("yedek");
        let eski_paket = k.join("larp").join("data").join("7952987A").join("saves");
        let gimzzy = k.join("GimzzyLarp").join("data").join("7952987A").join("saves");
        kayit_yaz(&gimzzy, "SARC0000~a", "dunku");
        kayit_yaz(&eski_paket, "SARC0000~a", "bugun");
        let saat = |p: &Path, t: u64| {
            for e in fs::read_dir(p.join("0009000000000001").join("00000000-0000-0000-0000-00007952987a").join("SARC0000~a").join("v1")).unwrap() {
                let f = fs::File::options().write(true).open(e.unwrap().path()).unwrap();
                f.set_modified(UNIX_EPOCH + std::time::Duration::from_secs(t)).unwrap();
            }
        };
        saat(&gimzzy, 1_800_000_000);
        saat(&eski_paket, 1_800_003_600);
        // son oynanan (larp) Gimzzy'dekinden yeni: getirilir, Gimzzy'nin eskisi yedeklenir
        let o = son_oynanani_getir_in(&eski_paket, &gimzzy, Some(&yk)).unwrap();
        assert!(o.is_some());
        let oku = |s: &Path| fs::read_to_string(s.join("0009000000000001").join("00000000-0000-0000-0000-00007952987a").join("SARC0000~a").join("v1").join("0")).unwrap();
        assert_eq!(oku(&gimzzy), "bugun");
        assert_eq!(oku(&yedekler_in(Some(&yk))[0].0), "dunku");
        // tersine (şu anki daha yeni) ya da aynı klasör: dokunulmaz
        saat(&gimzzy, 1_800_009_000);
        assert!(son_oynanani_getir_in(&eski_paket, &gimzzy, Some(&yk)).unwrap().is_none());
        assert!(son_oynanani_getir_in(&gimzzy, &gimzzy, Some(&yk)).unwrap().is_none());
        assert!(son_oynanani_getir_in(&k.join("yok"), &gimzzy, Some(&yk)).unwrap().is_none());
        let _ = fs::remove_dir_all(k);
    }
}
