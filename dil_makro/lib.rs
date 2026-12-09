//! `t!("Türkçe {x}", "English {x}", args...)`: seçili arayüz diline göre biçimlendirir, `String` döner.
//!
//! Türkçe ve İngilizce çağrı yerindeki literallerden gelir. Diğer diller derlemede
//! `dil/<kod>/LC_MESSAGES/rampa.po`'dan (Slint'in de okuduğu dosya; msgid = Türkçe literal) gömülür.
//! Çevirinin yer tutucuları İngilizceyle aynı değilse o çeviri atlanır, o dilde İngilizce görünür: bozuk
//! çeviri derlemeyi kırmaz. Örtük yakalama (`"{ad} hazır"`, argümansız) makronun ürettiği literalde
//! güvenilir değil; her literalin kullandığı adlar `ad = ad` olarak açıkça eklenir.

use proc_macro::TokenStream;
use proc_macro2::{Ident, Literal, Span, TokenStream as Ts};
use quote::quote;
use std::collections::{BTreeSet, HashMap};
use std::sync::OnceLock;
use syn::parse::{Parse, ParseStream};
use syn::{Expr, LitStr, Token};

/// (po klasörü, `crate::dil::Dil` varyantı). Tr ve En çağrı yerinde yazılı.
const DILLER: &[(&str, &str)] = &[
    ("es", "Es"),
    ("pt_BR", "PtBr"),
    ("de", "De"),
    ("fr", "Fr"),
    ("it", "It"),
    ("pl", "Pl"),
    ("ru", "Ru"),
];

struct Girdi {
    tr: LitStr,
    en: LitStr,
    args: Vec<Expr>,
}

impl Parse for Girdi {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let tr: LitStr = input.parse()?;
        input.parse::<Token![,]>()?;
        let en: LitStr = input.parse()?;
        let mut args = Vec::new();
        while !input.is_empty() {
            input.parse::<Token![,]>()?;
            if input.is_empty() {
                break;
            }
            args.push(input.parse()?);
        }
        Ok(Girdi { tr, en, args })
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
enum Ref {
    Sira(usize),
    Ad(String),
}

/// Biçim dizesinin kullandığı argümanlar (argüman, biçim belirteci). `$` ile verilen genişlik/hassasiyet
/// argümanları biçimi "$" olarak girer.
fn ayristir(s: &str) -> Result<BTreeSet<(Ref, String)>, String> {
    let c: Vec<char> = s.chars().collect();
    let mut i = 0;
    let mut sira = 0usize;
    let mut out = BTreeSet::new();
    while i < c.len() {
        match c[i] {
            '{' if c.get(i + 1) == Some(&'{') => i += 2,
            '}' if c.get(i + 1) == Some(&'}') => i += 2,
            '{' => {
                let j = (i + 1..c.len()).find(|&j| c[j] == '}').ok_or("kapanmayan {")?;
                let ic: String = c[i + 1..j].iter().collect();
                let (arg, spec) = match ic.split_once(':') {
                    Some((a, s)) => (a.trim().to_string(), s.to_string()),
                    None => (ic.trim().to_string(), String::new()),
                };
                // `{:.*}`: önce hassasiyet, sonra değer konumsal argüman alır
                if arg.is_empty() && spec.contains(".*") {
                    out.insert((Ref::Sira(sira), "$".into()));
                    sira += 1;
                }
                let r = if arg.is_empty() {
                    sira += 1;
                    Ref::Sira(sira - 1)
                } else if let Ok(n) = arg.parse::<usize>() {
                    Ref::Sira(n)
                } else if arg.chars().all(|ch| ch == '_' || ch.is_alphanumeric())
                    && !arg.starts_with(|ch: char| ch.is_ascii_digit())
                {
                    Ref::Ad(arg)
                } else {
                    return Err(format!("geçersiz yer tutucu {{{ic}}}"));
                };
                for d in dolar_refleri(&spec) {
                    out.insert((d, "$".into()));
                }
                out.insert((r, spec));
                i = j + 1;
            }
            '}' => return Err("eşi olmayan }".into()),
            _ => i += 1,
        }
    }
    Ok(out)
}

/// Biçim belirtecindeki `ad$` / `1$` başvuruları.
fn dolar_refleri(spec: &str) -> Vec<Ref> {
    let c: Vec<char> = spec.chars().collect();
    let mut v = Vec::new();
    for (k, &ch) in c.iter().enumerate() {
        if ch != '$' {
            continue;
        }
        let mut b = k;
        while b > 0 && (c[b - 1] == '_' || c[b - 1].is_alphanumeric()) {
            b -= 1;
        }
        let ad: String = c[b..k].iter().collect();
        if ad.is_empty() {
            continue;
        }
        v.push(match ad.parse::<usize>() {
            Ok(n) => Ref::Sira(n),
            Err(_) => Ref::Ad(ad),
        });
    }
    v
}

/// po metni → msgid: msgstr (boş, bulanık ve eski girdiler hariç; çoğul girdiler atlanır).
fn po_oku(m: &str) -> HashMap<String, String> {
    fn tirnak(s: &str) -> String {
        let s = s.trim();
        let s = s.strip_prefix('"').unwrap_or(s);
        let s = s.strip_suffix('"').unwrap_or(s);
        let mut o = String::with_capacity(s.len());
        let mut it = s.chars();
        while let Some(ch) = it.next() {
            if ch != '\\' {
                o.push(ch);
                continue;
            }
            match it.next() {
                Some('n') => o.push('\n'),
                Some('t') => o.push('\t'),
                Some('r') => o.push('\r'),
                Some(x) => o.push(x),
                None => {}
            }
        }
        o
    }
    struct Durum {
        id: String,
        st: String,
        alan: u8, // 0 yok, 1 msgid, 2 msgstr, 3 çoğul/diğer
        bulanik: bool,
        cogul: bool,
    }
    fn kaydet(d: &mut Durum, sonuc: &mut HashMap<String, String>) {
        if !d.id.is_empty() && !d.st.is_empty() && !d.bulanik && !d.cogul {
            sonuc.insert(std::mem::take(&mut d.id), std::mem::take(&mut d.st));
        }
        d.id.clear();
        d.st.clear();
        d.alan = 0;
        d.bulanik = false;
        d.cogul = false;
    }
    let mut sonuc = HashMap::new();
    let mut d = Durum { id: String::new(), st: String::new(), alan: 0, bulanik: false, cogul: false };
    for satir in m.trim_start_matches('\u{feff}').lines() {
        let l = satir.trim();
        if l.is_empty() {
            kaydet(&mut d, &mut sonuc);
            continue;
        }
        if (l.starts_with('#') || l.starts_with("msgid ")) && d.alan >= 2 {
            kaydet(&mut d, &mut sonuc);
        }
        if l.starts_with("#,") {
            d.bulanik |= l.contains("fuzzy");
        } else if l.starts_with('#') {
        } else if let Some(r) = l.strip_prefix("msgid ") {
            d.id = tirnak(r);
            d.alan = 1;
        } else if l.starts_with("msgid_plural") || l.starts_with("msgstr[") {
            d.cogul = true;
            d.alan = 3;
        } else if let Some(r) = l.strip_prefix("msgstr ") {
            d.st = tirnak(r);
            d.alan = 2;
        } else if l.starts_with('"') {
            match d.alan {
                1 => d.id.push_str(&tirnak(l)),
                2 => d.st.push_str(&tirnak(l)),
                _ => {}
            }
        }
    }
    kaydet(&mut d, &mut sonuc);
    sonuc
}

fn katalog() -> &'static HashMap<&'static str, HashMap<String, String>> {
    static K: OnceLock<HashMap<&'static str, HashMap<String, String>>> = OnceLock::new();
    K.get_or_init(|| {
        let kok = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
        DILLER
            .iter()
            .map(|(kod, _)| {
                let yol = std::path::Path::new(&kok).join("dil").join(kod).join("LC_MESSAGES").join("rampa.po");
                (*kod, std::fs::read_to_string(yol).map(|m| po_oku(&m)).unwrap_or_default())
            })
            .collect()
    })
}

#[proc_macro]
pub fn t(girdi: TokenStream) -> TokenStream {
    let g = syn::parse_macro_input!(girdi as Girdi);
    match ac(g) {
        Ok(ts) => ts.into(),
        Err(e) => e.to_compile_error().into(),
    }
}

fn ac(g: Girdi) -> syn::Result<Ts> {
    let tr = g.tr.value();
    let en = g.en.value();
    let tr_imza = ayristir(&tr).map_err(|e| syn::Error::new(g.tr.span(), e))?;
    let en_imza = ayristir(&en).map_err(|e| syn::Error::new(g.en.span(), e))?;
    // açıkça verilmiş adlı argümanlar (`ad = ifade`)
    let acik: BTreeSet<String> = g
        .args
        .iter()
        .filter_map(|a| match a {
            Expr::Assign(x) => match &*x.left {
                Expr::Path(p) => p.path.get_ident().map(|i| i.to_string()),
                _ => None,
            },
            _ => None,
        })
        .collect();
    let args = &g.args;
    let kol = |metin: &str, imza: &BTreeSet<(Ref, String)>, span: Span| -> Ts {
        let mut lit = Literal::string(metin);
        lit.set_span(span);
        let adlar: BTreeSet<&str> = imza
            .iter()
            .filter_map(|(r, _)| match r {
                Ref::Ad(a) if !acik.contains(a) => Some(a.as_str()),
                _ => None,
            })
            .collect();
        let ekler = adlar.iter().map(|a| {
            let id = Ident::new(a, Span::call_site());
            quote!(, #id = #id)
        });
        quote!(::std::format!(#lit #(, #args)* #(#ekler)*))
    };
    let tr_kol = kol(&tr, &tr_imza, g.tr.span());
    let en_kol = kol(&en, &en_imza, g.en.span());
    let mut kollar = Vec::new();
    for (kod, varyant) in DILLER {
        let Some(c) = katalog().get(kod).and_then(|k| k.get(&tr)) else { continue };
        if *c == en {
            continue; // çevrilmemiş (İngilizce dolgu): varsayılan kola düşsün
        }
        match ayristir(c) {
            Ok(imza) if imza == en_imza => {
                let v = Ident::new(varyant, Span::call_site());
                let govde = kol(c, &imza, g.en.span());
                kollar.push(quote!(crate::dil::Dil::#v => #govde,));
            }
            _ => {} // yer tutucuları uymuyor: bu dilde İngilizce
        }
    }
    Ok(quote! {
        match crate::dil::aktif() {
            crate::dil::Dil::Tr => #tr_kol,
            #(#kollar)*
            _ => #en_kol,
        }
    })
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn yer_tutucular() {
        let a = ayristir("{} · {ad} {:.1} %{{x}}").unwrap();
        assert!(a.contains(&(Ref::Sira(0), String::new())));
        assert!(a.contains(&(Ref::Ad("ad".into()), String::new())));
        assert!(a.contains(&(Ref::Sira(1), ".1".into())));
        assert_eq!(a.len(), 3);
        // sıra değişimi açık dizinle aynı imza
        assert_eq!(ayristir("{} sonra {}").unwrap(), ayristir("{1} önce {0}").unwrap());
        assert_ne!(ayristir("{:.1}").unwrap(), ayristir("{}").unwrap());
        assert!(ayristir("{ x").is_err());
        assert!(ayristir("x }").is_err());
        assert!(ayristir("{:>w$}").unwrap().contains(&(Ref::Ad("w".into()), "$".into())));
    }

    #[test]
    fn po() {
        let m = "msgid \"\"\nmsgstr \"\"\n\"Language: de\\n\"\n\n#. EN: Hi\nmsgid \"Merhaba \\\"{}\\\"\"\nmsgstr \"Hallo \"\n\"\\\"{}\\\"\"\n\n#, fuzzy\nmsgid \"a\"\nmsgstr \"b\"\n\nmsgid \"c\"\nmsgstr \"\"\n";
        let k = po_oku(m);
        assert_eq!(k.get("Merhaba \"{}\"").map(String::as_str), Some("Hallo \"{}\""));
        assert!(!k.contains_key("a") && !k.contains_key("c") && !k.contains_key(""));
    }
}
