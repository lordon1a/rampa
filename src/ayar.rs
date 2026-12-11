//! Rampa'nın kendi ayarı: %APPDATA%\Rampa\rampa.ini (`anahtar = değer` satırları).
//! larp'ın dosyalarına değil, Rampa'nın kendi tercihlerine aittir.

use std::fs;
use std::path::PathBuf;

/// Hangi port: larp (tam destek) ya da kullanıcının seçtiği başka bir port (yalnız başlatma).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Port {
    #[default]
    Larp,
    Ozel,
}

#[derive(Clone, Debug)]
pub struct Ayar {
    pub larp: Option<PathBuf>,
    pub series_x: bool,
    /// None: Windows diline göre (Ayarlar > Dil > Otomatik)
    pub dil: Option<crate::dil::Dil>,
    /// Klavye + fare (varsayılan) ya da oyun kolu
    pub kol: bool,
    /// İkisi birden: klavye + fare ve kol aynı oyunda (larp'ın otomatik kontrol modu, son kullanılan geçerli).
    /// `kol` bununla birlikte hep false.
    pub karma: bool,
    /// Oyunda gösterilen tuş simgeleri: keys (klavye tuşları), auto, xbox, playstation
    pub istem: String,
    /// Fare kamerayı 1:1 çevirsin (LARP_MOUSE_CAMERA=direct)
    pub fare_1e1: bool,
    /// Açılış videosu (launch.ps1 -Intro)
    pub intro: bool,
    pub port: Port,
    pub ozel_exe: Option<PathBuf>,
    pub ozel_arg: String,
    /// Oyun açılınca Rampa simge durumuna küçülsün
    pub kucul: bool,
    /// Rampa'nın indirdiği portların açılacağı üst klasör (None: İndirilenler). 10.12 Discord: "yol seçme olsa güzel olur"
    pub indirme_ust: Option<PathBuf>,
    /// Oyna'ya basınca RAM azsa RAM yiyen programlar: None sor, Some(true) hep kapat, Some(false) hiç sorma
    pub oto_kapat: Option<bool>,
    /// Grafik sayfasının ek satırları (secenek.rs): `ek.<id> = değer`
    pub ek: std::collections::BTreeMap<String, String>,
    /// En son Oyna'da kullanılan kayıt klasörü: paket değişince kaldığın kayıt yenisine gelir
    pub son_kayit: Option<PathBuf>,
    /// Kullanıcının gördüğü yenilikler (`gorulen = sekme.modlar,mod.optiscaler`): görülmeyene "YENİ" rozeti.
    /// None: anahtar dosyada yok (bu özellikten önceki sürüm ya da ilk açılış).
    pub gorulen: Option<std::collections::BTreeSet<String>>,
    /// Görünüm: oto (tarihe göre yılbaşı), yilbasi, normal
    pub tema: String,
    /// Arayüz görünümü: gunbatimi (synthwave) ya da sade
    pub gorunum: String,
    /// Oyuncu görünümü kendisi seçti (ilk açılışta / güncellemeden sonra bir kez sorulur, 09.12)
    pub gorunum_secildi: bool,
    /// +18 sekmesi için yaş onayı verildi
    pub yetiskin: bool,
    /// Discord Rich Presence ("Oynuyor: Grand Theft Auto VI")
    pub discord_rpc: bool,
    /// Anonim canlı kullanıcı sayımı (nabiz.rs): yalnız bellekteki rastgele oturum numarası gider
    pub sayim: bool,
    /// Resmi larp paketini yeni sürüm çıkınca arka planda kendiliğinden güncelle
    pub oto_larp_gunc: bool,
    /// Kurulu topluluk modlarını yeni sürüm çıkınca arka planda kendiliğinden güncelle
    pub oto_mod_gunc: bool,
    /// Modlar sayfası kart ızgarası (Steam kitaplığı gibi kapaklı kartlar); false: geniş liste kartları
    pub mod_kart: bool,
    /// Elle seçilen eski larp sürümü (ör. v1.2.3): bu sürümdeki paket seçiliyken larp otomatik güncellenmez
    pub larp_sabit: Option<String>,
    /// Arayüz boyutu yüzdesi (80..125); 0 = otomatik (Windows ölçeği, ekrana sığdırılır). Açılışta uygulanır.
    pub olcek: u32,
    /// Sürekli hareket (zemin, Oyna halkası, kar). Kapalıyken pencere hiç kıpırdamaz.
    pub hareket: bool,
    /// Seçili oyuncu profili (boş = varsayılan; profil.rs)
    pub profil: String,
    /// Eklenmiş profiller (varsayılan hariç): `profiller = Ali|Veli`
    pub profiller: Vec<String>,
    /// Varsayılan dışındaki profillerin son kayıt klasörü: `son_kayit.<ad> = yol` (varsayılanınki `son_kayit`)
    pub son_kayitlar: std::collections::BTreeMap<String, PathBuf>,
}

/// Ayarlar > Arayüz boyutu seçenekleri (0 = otomatik).
pub const OLCEKLER: [u32; 7] = [0, 80, 90, 100, 110, 125, 150];

impl Default for Ayar {
    fn default() -> Self {
        Ayar {
            larp: None,
            series_x: false,
            dil: None,
            kol: false,
            karma: false,
            istem: "keys".into(),
            fare_1e1: true,
            intro: false,
            port: Port::Larp,
            ozel_exe: None,
            ozel_arg: String::new(),
            kucul: true,
            indirme_ust: None,
            oto_kapat: None,
            ek: Default::default(),
            son_kayit: None,
            gorulen: None,
            tema: "oto".into(),
            gorunum: "gunbatimi".into(),
            gorunum_secildi: false,
            yetiskin: false,
            discord_rpc: true,
            sayim: true,
            oto_larp_gunc: true,
            oto_mod_gunc: true,
            mod_kart: false,
            larp_sabit: None,
            olcek: 0,
            hareket: true,
            profil: String::new(),
            profiller: Vec::new(),
            son_kayitlar: Default::default(),
        }
    }
}

fn yol() -> Option<PathBuf> {
    if let Some(t) = std::env::var_os("RAMPA_AYAR_DIR") {
        return Some(PathBuf::from(t).join("rampa.ini"));
    }
    std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("Rampa").join("rampa.ini"))
}

/// Rampa'nın kendi veri klasörü (%APPDATA%\Rampa): ayar, oturum geçmişi.
pub fn veri_dir() -> Option<PathBuf> {
    yol().and_then(|y| y.parent().map(|p| p.to_path_buf()))
}

fn evet(v: &str) -> bool {
    matches!(v, "1" | "evet" | "yes" | "true" | "on")
}

impl Ayar {
    pub fn oku() -> Ayar {
        let mut a = Ayar::default();
        if let Some(m) = yol().and_then(|y| fs::read_to_string(y).ok()) {
            a.ayristir(&m);
        }
        a
    }

    fn ayristir(&mut self, m: &str) {
        for l in m.lines() {
            let Some((k, v)) = l.split_once('=') else { continue };
            let v = v.trim();
            match k.trim() {
                "larp" if !v.is_empty() => self.larp = Some(PathBuf::from(v)),
                "konsol" => self.series_x = v == "x",
                "dil" => self.dil = crate::dil::Dil::kodtan(v),
                "giris" => {
                    self.kol = v == "kol";
                    self.karma = v == "ikisi";
                }
                "istem" if ["keys", "auto", "xbox", "playstation"].contains(&v) => self.istem = v.into(),
                "fare" => self.fare_1e1 = v != "cubuk",
                "intro" => self.intro = evet(v),
                "port" => self.port = if v == "ozel" { Port::Ozel } else { Port::Larp },
                "ozel_exe" if !v.is_empty() => self.ozel_exe = Some(PathBuf::from(v)),
                "ozel_arg" => self.ozel_arg = v.into(),
                "kucul" => self.kucul = evet(v),
                "indirme_klasoru" if !v.is_empty() => self.indirme_ust = Some(PathBuf::from(v)),
                "gorunum_secildi" => self.gorunum_secildi = evet(v),
                "son_kayit" if !v.is_empty() => self.son_kayit = Some(PathBuf::from(v)),
                "gorulen" => {
                    self.gorulen = Some(v.split(',').map(str::trim).filter(|x| !x.is_empty()).map(String::from).collect())
                }
                "yetiskin" => self.yetiskin = evet(v),
                "discord_rpc" => self.discord_rpc = evet(v),
                "sayim" => self.sayim = evet(v),
                "oto_larp_gunc" => self.oto_larp_gunc = evet(v),
                "oto_mod_gunc" => self.oto_mod_gunc = evet(v),
                "mod_kart" => self.mod_kart = evet(v),
                "larp_sabit" if !v.is_empty() => self.larp_sabit = Some(v.into()),
                "olcek" => self.olcek = v.parse().ok().filter(|o| OLCEKLER.contains(o)).unwrap_or(0),
                "hareket" => self.hareket = evet(v),
                "profil" => self.profil = v.into(),
                "profiller" => self.profiller = v.split('|').map(str::trim).filter(|x| !x.is_empty()).map(String::from).collect(),
                "tema" if ["oto", "yilbasi", "normal"].contains(&v) => self.tema = v.into(),
                "gorunum" if ["gunbatimi", "sade"].contains(&v) => self.gorunum = v.into(),
                "ram_kapat" => self.oto_kapat = match v { "hep" => Some(true), "asla" => Some(false), _ => None },
                k => {
                    if let Some(ad) = k.strip_prefix("son_kayit.") {
                        if !v.is_empty() && !ad.trim().is_empty() {
                            self.son_kayitlar.insert(ad.trim().into(), PathBuf::from(v));
                        }
                    } else if let Some(id) = k.strip_prefix("ek.") {
                        if !v.is_empty() {
                            self.ek.insert(id.into(), v.into());
                        }
                    }
                }
            }
        }
    }

    fn metin(&self) -> String {
        let yolu = |p: &Option<PathBuf>| p.as_ref().map(|p| p.display().to_string()).unwrap_or_default();
        let mut m = String::from("; Rampa ayarları. Rampa içinden değiştirmen yeter; elle düzenlersen Rampa kapalıyken yap.\n");
        m += &format!("larp = {}\n", yolu(&self.larp));
        m += &format!("konsol = {}\n", if self.series_x { "x" } else { "s" });
        if let Some(d) = self.dil {
            m += &format!("dil = {}\n", d.kod());
        }
        m += &format!("giris = {}\n", if self.kol { "kol" } else if self.karma { "ikisi" } else { "klavye" });
        m += &format!("istem = {}\n", self.istem);
        m += &format!("fare = {}\n", if self.fare_1e1 { "1e1" } else { "cubuk" });
        m += &format!("intro = {}\n", if self.intro { "1" } else { "0" });
        m += &format!("port = {}\n", if self.port == Port::Ozel { "ozel" } else { "larp" });
        m += &format!("ozel_exe = {}\n", yolu(&self.ozel_exe));
        m += &format!("ozel_arg = {}\n", self.ozel_arg);
        m += &format!("kucul = {}\n", if self.kucul { "1" } else { "0" });
        m += &format!("indirme_klasoru = {}\n", yolu(&self.indirme_ust));
        m += &format!("ram_kapat = {}\n", match self.oto_kapat { Some(true) => "hep", Some(false) => "asla", None => "sor" });
        m += &format!("son_kayit = {}\n", yolu(&self.son_kayit));
        if let Some(g) = &self.gorulen {
            m += &format!("gorulen = {}\n", g.iter().cloned().collect::<Vec<_>>().join(","));
        }
        m += &format!("tema = {}\n", self.tema);
        m += &format!("gorunum = {}\n", self.gorunum);
        m += &format!("gorunum_secildi = {}\n", if self.gorunum_secildi { "1" } else { "0" });
        if self.yetiskin {
            m += "yetiskin = 1\n";
        }
        m += &format!("discord_rpc = {}\n", if self.discord_rpc { "1" } else { "0" });
        if !self.sayim {
            m += "sayim = 0\n";
        }
        m += &format!("oto_larp_gunc = {}\n", if self.oto_larp_gunc { "1" } else { "0" });
        m += &format!("oto_mod_gunc = {}\n", if self.oto_mod_gunc { "1" } else { "0" });
        m += &format!("mod_kart = {}\n", if self.mod_kart { "1" } else { "0" });
        if let Some(s) = &self.larp_sabit {
            m += &format!("larp_sabit = {s}\n");
        }
        m += &format!("olcek = {}\n", self.olcek);
        m += &format!("hareket = {}\n", if self.hareket { "1" } else { "0" });
        if !self.profil.is_empty() {
            m += &format!("profil = {}\n", self.profil);
        }
        if !self.profiller.is_empty() {
            m += &format!("profiller = {}\n", self.profiller.join("|"));
        }
        for (ad, y) in &self.son_kayitlar {
            m += &format!("son_kayit.{ad} = {}\n", y.display());
        }
        for (k, v) in &self.ek {
            m += &format!("ek.{k} = {v}\n");
        }
        m
    }

    /// Seçili profilin son Oyna'daki kayıt klasörü (varsayılan profilde `son_kayit`).
    pub fn son_kayit_al(&self) -> Option<PathBuf> {
        if self.profil.is_empty() {
            self.son_kayit.clone()
        } else {
            self.son_kayitlar.get(&self.profil).cloned()
        }
    }

    pub fn son_kayit_koy(&mut self, y: PathBuf) {
        if self.profil.is_empty() {
            self.son_kayit = Some(y);
        } else {
            self.son_kayitlar.insert(self.profil.clone(), y);
        }
    }

    pub fn yaz(&self) {
        let Some(y) = yol() else { return };
        if let Some(d) = y.parent() {
            let _ = fs::create_dir_all(d);
        }
        let _ = fs::write(y, self.metin());
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn yaz_oku_ayni() {
        let mut a = Ayar::default();
        a.larp = Some(PathBuf::from(r"C:\oyun\Larp"));
        a.series_x = true;
        a.dil = Some(crate::dil::Dil::PtBr);
        a.kol = true;
        a.istem = "playstation".into();
        a.fare_1e1 = false;
        a.port = Port::Ozel;
        a.ozel_exe = Some(PathBuf::from(r"D:\port\oyun.exe"));
        a.ozel_arg = "--x 1".into();
        a.kucul = false;
        a.discord_rpc = false;
        a.oto_larp_gunc = false;
        a.oto_mod_gunc = false;
        a.oto_kapat = Some(true);
        a.larp_sabit = Some("v1.2.3".into());
        let mut b = Ayar::default();
        b.ayristir(&a.metin());
        assert_eq!(b.larp, a.larp);
        assert!(b.series_x && b.kol && !b.fare_1e1 && !b.kucul && !b.discord_rpc && !b.oto_larp_gunc && !b.oto_mod_gunc);
        assert_eq!(b.dil, Some(crate::dil::Dil::PtBr));
        assert_eq!(b.istem, "playstation");
        assert_eq!(b.port, Port::Ozel);
        assert!(!b.karma);
        // ikisi birden: klavye + fare ve kol (kol false kalır)
        let mut k = Ayar::default();
        k.karma = true;
        let mut c = Ayar::default();
        c.ayristir(&k.metin());
        assert!(c.karma && !c.kol);
        let mut e = Ayar::default();
        e.ayristir("giris = klavye\n");
        assert!(!e.karma && !e.kol, "eski ayar dosyası klavyede kalır");
        assert_eq!(b.ozel_exe, a.ozel_exe);
        assert_eq!(b.ozel_arg, "--x 1");
        assert_eq!(b.oto_kapat, Some(true));
        assert_eq!(b.larp_sabit.as_deref(), Some("v1.2.3"));
    }

    #[test]
    fn profil_ve_profil_basina_son_kayit() {
        let mut a = Ayar::default();
        a.son_kayit = Some(PathBuf::from(r"C:\Larp\data\7952987A\saves"));
        a.profiller = vec!["Ali".into(), "Ayşe Nur".into()];
        a.profil = "Ayşe Nur".into();
        assert_eq!(a.son_kayit_al(), None, "profilin kendi son kaydı yok: varsayılanınki gelmez");
        a.son_kayit_koy(PathBuf::from(r"C:\Rampa\profiller\ayse-nur\Larp-1\data\7952987A\saves"));
        let mut b = Ayar::default();
        b.ayristir(&a.metin());
        assert_eq!(b.profil, "Ayşe Nur");
        assert_eq!(b.profiller, a.profiller);
        assert_eq!(b.son_kayit, a.son_kayit, "varsayılanın son kaydı değişmez");
        assert_eq!(b.son_kayit_al(), a.son_kayit_al());
        b.profil = "Ali".into();
        assert_eq!(b.son_kayit_al(), None);
        b.profil.clear();
        assert_eq!(b.son_kayit_al(), a.son_kayit);
        // profilsiz eski dosya: varsayılan
        let mut c = Ayar::default();
        c.ayristir("son_kayit = C:\\x\n");
        assert!(c.profil.is_empty() && c.profiller.is_empty() && c.son_kayitlar.is_empty());
    }

    #[test]
    fn eski_dosya_varsayilanla_okunur() {
        // ilk sürümün yazdığı dosya: yeni anahtarlar yok → bizim klavye/fare düzenimiz varsayılan
        let mut a = Ayar::default();
        a.ayristir("larp = \nkonsol = s\n");
        assert!(!a.kol && a.fare_1e1 && a.istem == "keys" && a.port == Port::Larp && a.kucul && a.discord_rpc && a.oto_larp_gunc && a.oto_mod_gunc);
    }
}
