//! +18 sekmesi: oyunun `packs.rpf` arşivinde küçük, geri alınabilir yamalar (Modlar → +18, yaş onayıyla açılır).
//!
//! Kaynaklar (MIT, oyun verisi içermez; yalnız konum + SHA-256):
//! - Lucia Nude Mod 2.0 — codeberg.org/Doinkerz/Lucia-Nude-Mod-2.0 (commit 0906a2929d0d, 02.12.2026)
//! - Mandy Nude Mod — git.gtahub.st/SloppyBro/mandy-nude-mod (commit 9a7e7bacf1ec, 06.12.2026)
//!
//! İkisinin de Python betiği (07.12'de okunup incelendi: ağ yok, yalnız packs.rpf'in kendi bölgeleri) burada Rust'a
//! taşındı: kullanıcının Python ya da 7-Zip kurması gerekmez. Manifestler `veri/yetiskin/` altında, sabit.
//! Yedekler yazarların klasörlerine, yazarların biçiminde yazılır (`.LuciaBikiniBare\`, `.MandyMod\`): onların
//! Uninstall.bat'i de Rampa'nın kurduğunu geri alabilir.
//!
//! Güvenlik: yalnız manifestin bildiği bölgeler, yalnız beklenen (stok) baytlar varken yazılır; her yeni bölge
//! yazmadan önce açılıp doğrulanır, yazdıktan sonra geri okunur. Oyun açıkken hiçbir şey yazılmaz.

use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use serde::Deserialize;
use sha2::{Digest, Sha256};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Yama {
    Lucia,
    Mandy,
}

pub const HEPSI: [Yama; 2] = [Yama::Mandy, Yama::Lucia];

impl Yama {
    pub fn id(self) -> &'static str {
        match self {
            Yama::Lucia => "yetiskin_lucia",
            Yama::Mandy => "yetiskin_mandy",
        }
    }
    pub fn bul(id: &str) -> Option<Yama> {
        HEPSI.into_iter().find(|y| y.id() == id)
    }
    pub fn sayfa(self) -> &'static str {
        match self {
            Yama::Lucia => "https://codeberg.org/Doinkerz/Lucia-Nude-Mod-2.0",
            Yama::Mandy => "https://git.gtahub.st/SloppyBro/mandy-nude-mod",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hal {
    /// oyunun kendi baytları
    Stok,
    /// bu yama (Rampa ya da yazarın betiği) kurulu
    Kurulu,
    /// Lucia: bölgelerin bir kısmı yamalı
    Kismen,
    /// tanınmayan baytlar (başka build ya da başka bir mod): dokunulmaz
    Bilinmiyor,
}

// ---------------------------------------------------------------- manifestler

#[derive(Deserialize)]
struct LuciaMan {
    targets: Vec<LuciaHedef>,
}
#[derive(Deserialize)]
struct LuciaHedef {
    name: String,
    offset: u64,
    length: usize,
    stock_sha256: String,
    patched_sha256: String,
}
#[derive(Deserialize)]
struct MandyMan {
    region_offset: u64,
    region_length: usize,
    region_stock_sha256: String,
    inflated_length: usize,
    inflated_stock_sha256: String,
    replacements: std::collections::BTreeMap<String, Vec<String>>,
    edits: Vec<MandyDuzen>,
}
#[derive(Deserialize)]
struct MandyDuzen {
    at: usize,
    count: usize,
    group: String,
    replace: String,
}

fn lucia_man() -> LuciaMan {
    serde_json::from_str(include_str!("../veri/yetiskin/lucia.json")).expect("lucia.json")
}
fn mandy_man() -> MandyMan {
    serde_json::from_str(include_str!("../veri/yetiskin/mandy.json")).expect("mandy.json")
}

fn sha(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

// ---------------------------------------------------------------- zlib akışları

/// Bölgedeki zlib akışları, 16. bayttan: (başlangıç, sıkıştırılmış uzunluk, açılmış baytlar). Yazarların
/// `streams`/`parse` işleviyle aynı tarama: 0x78 + geçerli bayrak baytı, akış sonuna kadar açılabilen.
fn akislar(b: &[u8]) -> (Vec<(usize, usize, Vec<u8>)>, usize) {
    let mut out = Vec::new();
    let mut pos = 16;
    while pos + 1 < b.len() {
        let mut p = pos;
        while p + 1 < b.len() && !(b[p] == 0x78 && matches!(b[p + 1], 0x01 | 0x5e | 0x9c | 0xda)) {
            p += 1;
        }
        if p + 1 >= b.len() {
            break;
        }
        let mut d = flate2::Decompress::new(true);
        let mut acik = Vec::with_capacity(64 * 1024);
        let tamam = loop {
            if acik.capacity() - acik.len() < 64 * 1024 {
                acik.reserve(256 * 1024);
            }
            let giris = &b[p + d.total_in() as usize..];
            match d.decompress_vec(giris, &mut acik, flate2::FlushDecompress::None) {
                Ok(flate2::Status::StreamEnd) => break true,
                Ok(_) if giris.is_empty() => break false,
                Ok(_) => {
                    if d.total_in() as usize + p >= b.len() && acik.capacity() > acik.len() {
                        break false;
                    }
                }
                Err(_) => break false,
            }
        };
        if !tamam {
            break;
        }
        let n = d.total_in() as usize;
        out.push((p, n, acik));
        pos = p + n;
    }
    (out, pos)
}

fn zlib_miniz(veri: &[u8]) -> Vec<u8> {
    let mut e = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    e.write_all(veri).expect("bellek");
    e.finish().expect("bellek")
}

/// zopfli: 7-Zip'in en sıkı ayarından da küçük çıkar; Mandy'nin kataloğu ancak böyle eski yerine sığar.
fn zlib_zopfli(veri: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut o = zopfli::Options::default();
    o.iteration_count = std::num::NonZeroU64::new(40).unwrap();
    zopfli::compress(o, zopfli::Format::Zlib, veri, &mut out).expect("bellek");
    out
}

fn ac(z: &[u8]) -> Option<Vec<u8>> {
    let mut v = Vec::new();
    flate2::read::ZlibDecoder::new(z).read_to_end(&mut v).ok()?;
    Some(v)
}

// ---------------------------------------------------------------- Lucia

/// Yazarın `build`'i: ilk sayfadaki tamponların tanımlarını bulur, grafik sayfalarındaki köşe/indeks yükünü
/// sıfırlar (başlıklar kalır), sayfaları yeniden sıkıştırır; düzen (akış başları, sayfa boyları) aynı kalır.
fn lucia_yap(buf: &[u8]) -> Option<Vec<u8>> {
    let (bas, son) = akislar(buf);
    if sayfalar_az(&bas) {
        return None;
    }
    let sysp = &bas[0].2;
    let mut g: Vec<u8> = bas[1..].iter().flat_map(|s| s.2.iter().copied()).collect();
    let gl = g.len() as u64;
    let u64_ = |o: usize| u64::from_le_bytes(sysp[o..o + 8].try_into().unwrap());
    let u32_ = |o: usize| u32::from_le_bytes(sysp[o..o + 4].try_into().unwrap()) as u64;
    let u16_ = |o: usize| u16::from_le_bytes(sysp[o..o + 2].try_into().unwrap()) as u64;
    let mut tanim = Vec::new();
    let mut o = 0;
    while o + 7 < sysp.len() {
        let v = u64_(o);
        if (0x6000_0000..0x6000_0000 + gl).contains(&v) && o >= 0x18 {
            let b = o - 0x18;
            let (c, s) = (u32_(b + 8), u16_(b + 12));
            let bas_ = v - 0x6000_0000;
            if c * s > 0 && c * s <= gl - bas_ {
                tanim.push((bas_ as usize, (c * s) as usize));
            }
        }
        o += 8;
    }
    if tanim.is_empty() {
        return None;
    }
    for (bas_, boy) in tanim {
        let hdr = if g[bas_..bas_ + 4.min(boy)] == [0x42, 0x40, 0x00, 0x00] { 128 } else { 10 };
        let h = hdr.min(boy);
        g[bas_ + h..bas_ + boy].fill(0);
    }
    let mut out = buf[..16].to_vec();
    let mut gp = 0;
    for (i, (st, clen, d)) in bas.iter().enumerate() {
        let parca = if i == 0 {
            buf[*st..st + clen].to_vec()
        } else {
            let yeni = &g[gp..gp + d.len()];
            gp += d.len();
            zlib_miniz(yeni)
        };
        if parca.len() > *clen {
            return None;
        }
        out.extend_from_slice(&parca);
        out.resize(out.len() + clen - parca.len(), 0);
        let sonraki = bas.get(i + 1).map_or(son, |x| x.0);
        out.extend_from_slice(&buf[st + clen..sonraki]);
    }
    out.extend_from_slice(&buf[son..]);
    // düzen ve içerik aynen: akış başları, sayfa boyları, sıfırlanmış grafik
    let (yeni, _) = akislar(&out);
    let ayni = out.len() == buf.len()
        && yeni.len() == bas.len()
        && yeni.iter().zip(&bas).all(|(a, b)| a.0 == b.0 && a.2.len() == b.2.len())
        && yeni[0].2 == bas[0].2
        && yeni[1..].iter().flat_map(|s| s.2.iter().copied()).eq(g.iter().copied());
    ayni.then_some(out)
}

fn sayfalar_az(bas: &[(usize, usize, Vec<u8>)]) -> bool {
    bas.len() < 2
}

fn lucia_yedek(dizin: &Path, ad: &str) -> PathBuf {
    let guvenli: String = ad.chars().map(|c| if matches!(c, ' ' | '/' | '\\') { '_' } else { c }).collect();
    dizin.join(".LuciaBikiniBare").join(format!("{guvenli}.bin"))
}

// ---------------------------------------------------------------- Mandy

const MANDY_YEDEK: &str = ".MandyMod";

fn mandy_yedek(dizin: &Path, m: &MandyMan) -> (PathBuf, PathBuf) {
    let d = dizin.join(MANDY_YEDEK);
    (d.join(format!("catalogue_{:x}.bin", m.region_offset)), d.join("state.json"))
}

#[derive(serde::Serialize, Deserialize)]
struct MandyDurum {
    groups: Vec<String>,
    patched_sha256: String,
}

/// Yazarın `build`'i: Mandy'nin kataloğunu açar, giysi kayıtlarını değiştirir, değişen akışı yeniden
/// sıkıştırıp eski yerine sığdırır.
fn mandy_yap(bolge: &[u8], m: &MandyMan) -> Result<Vec<u8>, String> {
    let (ss, _) = akislar(bolge);
    if ss.is_empty() {
        return Err("katalog bulunamadı".into());
    }
    let mut acik: Vec<u8> = ss.iter().flat_map(|s| s.2.iter().copied()).collect();
    if acik.len() != m.inflated_length || sha(&acik) != m.inflated_stock_sha256 {
        return Err("beklenen katalog değil".into());
    }
    let ceviri = |v: &[String]| -> Result<Vec<u64>, String> {
        v.iter().map(|x| u64::from_str_radix(x, 16).map_err(|e| e.to_string())).collect()
    };
    for e in &m.edits {
        let rep = ceviri(m.replacements.get(&e.replace).ok_or("manifest")?)?;
        if e.count > rep.len() || e.at + e.count * 8 > acik.len() {
            return Err("manifest".into());
        }
        for (k, deger) in rep[..e.count].iter().enumerate() {
            acik[e.at + k * 8..e.at + k * 8 + 8].copy_from_slice(&deger.to_le_bytes());
        }
    }
    let mut out = bolge.to_vec();
    let mut pos = 0;
    for (st, clen, d) in &ss {
        let yeni = &acik[pos..pos + d.len()];
        if yeni != d.as_slice() {
            let z = zlib_zopfli(yeni);
            if ac(&z).as_deref() != Some(yeni) {
                return Err("sıkıştırma doğrulanamadı".into());
            }
            if z.len() > *clen {
                return Err(format!("yamalı katalog sığmadı ({} > {} bayt)", z.len(), clen));
            }
            out[*st..st + clen].fill(0);
            out[*st..st + z.len()].copy_from_slice(&z);
        }
        pos += d.len();
    }
    let (kontrol, _) = akislar(&out);
    let ayni = kontrol.len() == ss.len()
        && kontrol.iter().zip(&ss).all(|(a, b)| a.0 == b.0)
        && kontrol.iter().flat_map(|s| s.2.iter().copied()).eq(acik.iter().copied());
    if !ayni {
        return Err("yamalı katalog doğrulanamadı".into());
    }
    Ok(out)
}

// ---------------------------------------------------------------- dosya

fn oku(f: &mut fs::File, off: u64, n: usize) -> std::io::Result<Vec<u8>> {
    let mut v = vec![0u8; n];
    f.seek(SeekFrom::Start(off))?;
    f.read_exact(&mut v)?;
    Ok(v)
}

fn yaz_dogrula(f: &mut fs::File, off: u64, b: &[u8]) -> Result<(), String> {
    f.seek(SeekFrom::Start(off)).map_err(|e| e.to_string())?;
    f.write_all(b).map_err(|e| e.to_string())?;
    f.sync_all().map_err(|e| e.to_string())?;
    if oku(f, off, b.len()).map_err(|e| e.to_string())? != b {
        return Err("geri okunan baytlar farklı".into());
    }
    Ok(())
}

/// Oyun klasöründe packs.rpf (oyunun kökünde; yoksa bir alt klasörde).
pub fn arsiv(oyun: &Path) -> Option<PathBuf> {
    let p = oyun.join("packs.rpf");
    if p.is_file() {
        return Some(p);
    }
    fs::read_dir(oyun).ok()?.flatten().map(|e| e.path().join("packs.rpf")).find(|p| p.is_file())
}

/// Windows Restart Manager (`rstrtmgr.dll`) ile dosyayı kilitli tutan programların adlarını bulur.
#[cfg(windows)]
pub(crate) fn kilitleyen_programlar(yol: &Path) -> Vec<String> {
    use core::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct RmUniqueProcess {
        pid: u32,
        start_lo: u32,
        start_hi: u32,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct RmProcessInfo {
        process: RmUniqueProcess,
        app_name: [u16; 256],
        service_short_name: [u16; 64],
        app_type: u32,
        app_status: u32,
        ts_session_id: u32,
        restartable: i32,
    }
    impl Default for RmProcessInfo {
        fn default() -> Self {
            Self {
                process: RmUniqueProcess::default(),
                app_name: [0; 256],
                service_short_name: [0; 64],
                app_type: 0,
                app_status: 0,
                ts_session_id: 0,
                restartable: 0,
            }
        }
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryA(ad: *const u8) -> isize;
        fn GetProcAddress(m: isize, ad: *const u8) -> *const c_void;
    }

    type FnStart = extern "system" fn(*mut u32, u32, *mut u16) -> u32;
    type FnReg = extern "system" fn(u32, u32, *const *const u16, u32, *const c_void, u32, *const *const u16) -> u32;
    type FnList = extern "system" fn(u32, *mut u32, *mut u32, *mut RmProcessInfo, *mut u32) -> u32;
    type FnEnd = extern "system" fn(u32) -> u32;

    let (start, reg, list, end) = unsafe {
        let m = LoadLibraryA(b"rstrtmgr.dll\0".as_ptr());
        if m == 0 {
            return Vec::new();
        }
        let s = GetProcAddress(m, b"RmStartSession\0".as_ptr());
        let r = GetProcAddress(m, b"RmRegisterResources\0".as_ptr());
        let l = GetProcAddress(m, b"RmGetList\0".as_ptr());
        let e = GetProcAddress(m, b"RmEndSession\0".as_ptr());
        if s.is_null() || r.is_null() || l.is_null() || e.is_null() {
            return Vec::new();
        }
        (
            std::mem::transmute::<*const c_void, FnStart>(s),
            std::mem::transmute::<*const c_void, FnReg>(r),
            std::mem::transmute::<*const c_void, FnList>(l),
            std::mem::transmute::<*const c_void, FnEnd>(e),
        )
    };

    let mut oturum = 0u32;
    let mut anahtar = [0u16; 33];
    if start(&mut oturum, 0, anahtar.as_mut_ptr()) != 0 {
        return Vec::new();
    }

    let mut sonuc = Vec::new();
    let yol_w: Vec<u16> = yol.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let ptr = yol_w.as_ptr();
    if reg(oturum, 1, &ptr, 0, std::ptr::null(), 0, std::ptr::null()) == 0 {
        let mut gereken = 0u32;
        let mut sayi = 0u32;
        let mut sebep = 0u32;
        let kod = list(oturum, &mut gereken, &mut sayi, std::ptr::null_mut(), &mut sebep);
        if kod == 234 && gereken > 0 {
            let mut bilgi = vec![RmProcessInfo::default(); gereken as usize];
            sayi = gereken;
            if list(oturum, &mut gereken, &mut sayi, bilgi.as_mut_ptr(), &mut sebep) == 0 {
                for b in &bilgi[..sayi as usize] {
                    let len = b.app_name.iter().position(|&c| c == 0).unwrap_or(b.app_name.len());
                    let ad = String::from_utf16_lossy(&b.app_name[..len]).trim().to_string();
                    if !ad.is_empty() && !sonuc.contains(&ad) {
                        sonuc.push(ad);
                    }
                }
            }
        }
    }
    end(oturum);
    sonuc
}

#[cfg(not(windows))]
pub(crate) fn kilitleyen_programlar(_yol: &Path) -> Vec<String> {
    Vec::new()
}

fn yaz_ac(arsiv: &Path) -> Result<fs::File, String> {
    // Torrent / Xbox dump dosyaları sık sık salt okunur (Read-Only) gelir: yazmadan önce temizle.
    if let Ok(md) = fs::metadata(arsiv) {
        let mut p = md.permissions();
        if p.readonly() {
            p.set_readonly(false);
            let _ = fs::set_permissions(arsiv, p);
        }
    }
    // Kısa antivirüs / dizinleyici kilitlerini aşmak için birkaç kez dene
    let mut son_hata = None;
    for deneme in 0..4 {
        match fs::OpenOptions::new().read(true).write(true).open(arsiv) {
            Ok(f) => return Ok(f),
            Err(e) => {
                let kilitli = matches!(e.raw_os_error(), Some(32) | Some(33));
                son_hata = Some(e);
                if kilitli && deneme < 3 {
                    std::thread::sleep(std::time::Duration::from_millis(250));
                    continue;
                }
                break;
            }
        }
    }
    let e = son_hata.expect("en az bir deneme");
    if matches!(e.raw_os_error(), Some(32) | Some(33)) {
        let tutan = kilitleyen_programlar(arsiv);
        if !tutan.is_empty() {
            let liste = tutan.join(", ");
            return Err(t!(
                "packs.rpf şu program tarafından kullanılıyor ({}): kapatıp tekrar dene.",
                "packs.rpf is locked by ({}): close it and try again.",
                liste
            ));
        }
        return Err(t!(
            "packs.rpf başka bir program tarafından kilitli (oyun, torrent istemcisi veya antivirüs). Kapatıp tekrar dene.",
            "packs.rpf is locked by another app (the game, a torrent client, or antivirus). Close it and try again."
        ));
    }
    if e.kind() == std::io::ErrorKind::PermissionDenied || e.raw_os_error() == Some(5) {
        return Err(t!(
            "packs.rpf yazma izni reddedildi: dosya salt okunur ya da klasör yönetici izni istiyor. Rampa'yı yönetici olarak çalıştırıp tekrar dene.",
            "Write permission denied on packs.rpf: the file is read-only or the folder requires Administrator rights. Run Rampa as Administrator and try again."
        ));
    }
    Err(e.to_string())
}

pub fn hal(y: Yama, arsiv: &Path) -> Hal {
    let dizin = arsiv.parent().unwrap_or(Path::new("."));
    let Ok(mut f) = fs::File::open(arsiv) else { return Hal::Bilinmiyor };
    match y {
        Yama::Lucia => {
            let m = lucia_man();
            let (mut stok, mut yamali) = (0, 0);
            for t in &m.targets {
                let Ok(b) = oku(&mut f, t.offset, t.length) else { return Hal::Bilinmiyor };
                let h = sha(&b);
                if h == t.stock_sha256 {
                    stok += 1;
                } else if h == t.patched_sha256 || lucia_yedek(dizin, &t.name).is_file() {
                    yamali += 1;
                } else {
                    return Hal::Bilinmiyor;
                }
            }
            match (stok, yamali) {
                (_, 0) => Hal::Stok,
                (0, _) => Hal::Kurulu,
                _ => Hal::Kismen,
            }
        }
        Yama::Mandy => {
            let m = mandy_man();
            let Ok(b) = oku(&mut f, m.region_offset, m.region_length) else { return Hal::Bilinmiyor };
            let h = sha(&b);
            if h == m.region_stock_sha256 {
                return Hal::Stok;
            }
            let (_, durum) = mandy_yedek(dizin, &m);
            let kayitli = fs::read_to_string(durum).ok().and_then(|s| serde_json::from_str::<MandyDurum>(&s).ok());
            if kayitli.is_some_and(|k| k.patched_sha256 == h) {
                Hal::Kurulu
            } else {
                Hal::Bilinmiyor
            }
        }
    }
}

/// Kurar. Dönen metin: kullanıcıya özet.
pub fn kur(y: Yama, arsiv: &Path) -> Result<String, String> {
    let dizin = arsiv.parent().unwrap_or(Path::new(".")).to_path_buf();
    match y {
        Yama::Lucia => {
            let m = lucia_man();
            // önce hepsini hazırla, sonra yaz: yarıda kalan bir hazırlık hiçbir şeyi değiştirmesin
            let mut f = fs::File::open(arsiv).map_err(|e| e.to_string())?;
            let mut yazilacak = Vec::new();
            for t in &m.targets {
                let b = oku(&mut f, t.offset, t.length).map_err(|e| e.to_string())?;
                let h = sha(&b);
                if h == t.patched_sha256 || (h != t.stock_sha256 && lucia_yedek(&dizin, &t.name).is_file()) {
                    continue;
                }
                if h != t.stock_sha256 {
                    return Err(t!("Arşivde tanımadığım baytlar var (başka build ya da başka bir mod). Dokunmadım.",
                                         "The archive has bytes I don't recognise (another build or another mod). Left it alone."));
                }
                let yeni = lucia_yap(&b).ok_or_else(|| t!("Bir bölge yamalanamadı; dokunmadım.", "A region could not be patched; left it alone."))?;
                yazilacak.push((t, b, yeni));
            }
            drop(f);
            if yazilacak.is_empty() {
                return Ok(t!("Zaten kurulu.", "Already installed."));
            }
            fs::create_dir_all(dizin.join(".LuciaBikiniBare")).map_err(|e| e.to_string())?;
            for (t, eski, _) in &yazilacak {
                fs::write(lucia_yedek(&dizin, &t.name), eski).map_err(|e| e.to_string())?;
            }
            let mut f = yaz_ac(arsiv)?;
            for (t, _, yeni) in &yazilacak {
                yaz_dogrula(&mut f, t.offset, yeni)?;
            }
            Ok(t!("Kuruldu: {} bölge yamalandı, aslı yedeklendi.", "Installed: {} regions patched, originals backed up.", yazilacak.len()))
        }
        Yama::Mandy => {
            let m = mandy_man();
            let mut f = fs::File::open(arsiv).map_err(|e| e.to_string())?;
            let bolge = oku(&mut f, m.region_offset, m.region_length).map_err(|e| e.to_string())?;
            drop(f);
            if sha(&bolge) != m.region_stock_sha256 {
                return match hal(y, arsiv) {
                    Hal::Kurulu => Ok(t!("Zaten kurulu.", "Already installed.")),
                    _ => Err(t!("Arşivde tanımadığım baytlar var (başka build ya da başka bir mod). Dokunmadım.",
                                       "The archive has bytes I don't recognise (another build or another mod). Left it alone.")),
                };
            }
            let yeni = mandy_yap(&bolge, &m)?;
            let (yedek, durum) = mandy_yedek(&dizin, &m);
            fs::create_dir_all(yedek.parent().unwrap()).map_err(|e| e.to_string())?;
            fs::write(&yedek, &bolge).map_err(|e| e.to_string())?;
            let mut f = yaz_ac(arsiv)?;
            yaz_dogrula(&mut f, m.region_offset, &yeni)?;
            let mut gruplar: Vec<String> = m.edits.iter().map(|e| e.group.clone()).collect();
            gruplar.sort();
            gruplar.dedup();
            let d = MandyDurum { groups: gruplar, patched_sha256: sha(&yeni) };
            fs::write(durum, serde_json::to_string(&d).unwrap()).map_err(|e| e.to_string())?;
            Ok(t!("Kuruldu: {} giysi kaydı değişti, aslı yedeklendi.", "Installed: {} garment entries changed, original backed up.", m.edits.len()))
        }
    }
}

/// Yedekten geri alır (yedeğin stok baytlar olduğu doğrulanır).
pub fn kaldir(y: Yama, arsiv: &Path) -> Result<String, String> {
    let dizin = arsiv.parent().unwrap_or(Path::new(".")).to_path_buf();
    match y {
        Yama::Lucia => {
            let m = lucia_man();
            let mut geri = Vec::new();
            for t in &m.targets {
                let yol = lucia_yedek(&dizin, &t.name);
                let Ok(b) = fs::read(&yol) else { continue };
                if sha(&b) != t.stock_sha256 {
                    return Err(t!("Yedek oyunun aslı değil; dokunmadım.", "The backup isn't the original; left it alone."));
                }
                geri.push((t.offset, b));
            }
            if geri.is_empty() {
                return Err(t!("Yedek bulunamadı.", "No backup found."));
            }
            let mut f = yaz_ac(arsiv)?;
            for (off, b) in &geri {
                yaz_dogrula(&mut f, *off, b)?;
            }
            Ok(t!("Kaldırıldı: arşiv oyunun aslına döndü.", "Removed: the archive is back to the original."))
        }
        Yama::Mandy => {
            let m = mandy_man();
            let (yedek, durum) = mandy_yedek(&dizin, &m);
            let b = fs::read(&yedek).map_err(|_| t!("Yedek bulunamadı.", "No backup found."))?;
            if sha(&b) != m.region_stock_sha256 {
                return Err(t!("Yedek oyunun aslı değil; dokunmadım.", "The backup isn't the original; left it alone."));
            }
            let mut f = yaz_ac(arsiv)?;
            yaz_dogrula(&mut f, m.region_offset, &b)?;
            let _ = fs::remove_file(durum);
            Ok(t!("Kaldırıldı: arşiv oyunun aslına döndü.", "Removed: the archive is back to the original."))
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn manifestler_okunur() {
        let l = lucia_man();
        assert_eq!(l.targets.len(), 37);
        let m = mandy_man();
        assert_eq!(m.edits.len(), 133);
        assert!(m.edits.iter().all(|e| m.replacements.contains_key(&e.replace)));
    }

    #[test]
    fn akis_tarama_ve_sifirlama() {
        // sahte bölge: 16 bayt başlık + iki zlib sayfası (ilki tanım, ikincisi grafik)
        let gl = 4096usize;
        let mut sysp = vec![0u8; 64];
        // tanım: b = 0 → c=u32(8), s=u16(12); işaretçi u64 @ 0x18 = 0x6000_0000 + 100
        sysp[8..12].copy_from_slice(&50u32.to_le_bytes());
        sysp[12..14].copy_from_slice(&8u16.to_le_bytes());
        sysp[0x18..0x20].copy_from_slice(&(0x6000_0000u64 + 100).to_le_bytes());
        // gerçek köşe verisi gibi az sıkışan baytlar (sıfırlanınca sıkıştırılmışı küçülür)
        let mut x = 0x1234_5678u32;
        let gfx: Vec<u8> = (0..gl).map(|_| { x = x.wrapping_mul(1_103_515_245).wrapping_add(12_345); (x >> 16) as u8 | 1 }).collect();
        let z1 = zlib_miniz(&sysp);
        let z2 = zlib_miniz(&gfx);
        let mut b = vec![7u8; 16];
        b.extend(&z1);
        b.extend(&z2);
        b.extend([0u8; 32]);
        let yeni = lucia_yap(&b).expect("yamalanır");
        assert_eq!(yeni.len(), b.len());
        let (ss, _) = akislar(&yeni);
        assert_eq!(ss[1].2[100..110], gfx[100..110], "başlık (10 bayt) kalır");
        assert!(ss[1].2[110..500].iter().all(|&x| x == 0), "yük sıfırlanır");
        assert_eq!(ss[1].2[500..], gfx[500..], "geri kalan dokunulmaz");
    }

    /// Gerçek packs.rpf'te (salt okunur): RAMPA_TEST_PACKS=<packs.rpf yolu> cargo test -- --ignored
    #[test]
    #[ignore]
    fn gercek_arsivde_kuru_calistirma() {
        let Ok(yol) = std::env::var("RAMPA_TEST_PACKS") else { return };
        let mut f = fs::File::open(&yol).unwrap();
        let l = lucia_man();
        let mut ayni_hash = 0;
        for t in &l.targets {
            let b = oku(&mut f, t.offset, t.length).unwrap();
            assert_eq!(sha(&b), t.stock_sha256, "{} stok değil", t.name);
            let y = lucia_yap(&b).unwrap_or_else(|| panic!("{} yamalanamadı", t.name));
            if sha(&y) == t.patched_sha256 {
                ayni_hash += 1;
            }
        }
        eprintln!("Lucia: 37/37 yamalandı, yazarınkiyle bayt bayt aynı: {ayni_hash}/37");
        let m = mandy_man();
        let b = oku(&mut f, m.region_offset, m.region_length).unwrap();
        let y = mandy_yap(&b, &m).unwrap();
        eprintln!("Mandy: katalog sığdı ve doğrulandı ({} bayt)", y.len());
    }

    /// Uçtan uca, seyrek bir kopyada (yalnız yamaların bölgeleri dolu): RAMPA_TEST_PACKS + RAMPA_TEST_KOPYA
    #[test]
    #[ignore]
    fn kopyada_kur_kaldir() {
        let (Ok(asil), Ok(kopya)) = (std::env::var("RAMPA_TEST_PACKS"), std::env::var("RAMPA_TEST_KOPYA")) else { return };
        let kopya = PathBuf::from(kopya);
        let mut a = fs::File::open(&asil).unwrap();
        let mut k = fs::OpenOptions::new().write(true).open(&kopya).unwrap();
        let mut bolgeler: Vec<(u64, usize)> = lucia_man().targets.iter().map(|t| (t.offset, t.length)).collect();
        let m = mandy_man();
        bolgeler.push((m.region_offset, m.region_length));
        for (off, n) in bolgeler {
            let b = oku(&mut a, off, n).unwrap();
            k.seek(SeekFrom::Start(off)).unwrap();
            k.write_all(&b).unwrap();
        }
        drop(k);
        for y in HEPSI {
            assert_eq!(hal(y, &kopya), Hal::Stok, "{y:?} başta stok");
            eprintln!("{y:?} kur: {:?}", kur(y, &kopya));
            assert_eq!(hal(y, &kopya), Hal::Kurulu, "{y:?} kuruldu");
            eprintln!("{y:?} ikinci kur: {:?}", kur(y, &kopya));
            eprintln!("{y:?} kaldır: {:?}", kaldir(y, &kopya));
            assert_eq!(hal(y, &kopya), Hal::Stok, "{y:?} aslına döndü");
        }
    }

    #[test]
    fn yaz_ac_salt_okunur_ve_kilit_tani() {
        let d = std::env::temp_dir().join(format!("rampa-yetiskin-lock-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let p = d.join("packs.rpf");
        fs::write(&p, b"TEST_RPF").unwrap();

        // 1. Salt okunur (Read-Only) bayrağı varsa yaz_ac otomatik kaldırıp açar
        let mut perm = fs::metadata(&p).unwrap().permissions();
        perm.set_readonly(true);
        fs::set_permissions(&p, perm).unwrap();
        assert!(fs::OpenOptions::new().read(true).write(true).open(&p).is_err());
        let f = yaz_ac(&p).expect("salt okunur packs.rpf otomatik acilmali");
        drop(f);
        assert!(!fs::metadata(&p).unwrap().permissions().readonly());

        // 2. Gerçek dosya kilidinde (os error 32) anlamlı hata döner
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            let _kilit = fs::OpenOptions::new().read(true).share_mode(0).open(&p).unwrap();
            let err = yaz_ac(&p).expect_err("kilitli dosya reddedilmeli");
            assert!(err.contains("packs.rpf"), "hata mesaji: {err}");
            assert!(!err.contains("yönetici"), "kilit hatasi izin hatasiyla karismaz: {err}");
        }

        let _ = fs::remove_dir_all(&d);
    }
}
