"""Rampa çevirileri. Kaynak dil Türkçe; İngilizce Slint için dil/en/LC_MESSAGES/rampa.po'da, Rust için
t!("türkçe", "english", ..) çağrısının kendisinde. Diğer diller dil/<kod>/LC_MESSAGES/rampa.po (msgid = Türkçe):
Slint @tr metinlerini oradan okur, dil_makro da t! metinlerini derlemede oradan gömer.

Çevrilmemiş girdinin msgstr'si İngilizce yazılır ve "#. ceviri: yok" ile işaretlenir: Slint boş/bulanık msgstr'de
Türkçe kaynağı gösterirdi, böylece çevrilmemiş metin o dilde İngilizce görünür.

  python araclar/ceviri.py cikar              # kaynaklardan po dosyalarını güncelle (çeviriler korunur)
  python araclar/ceviri.py denetle            # dil başına eksik sayısı + yer tutucu uyuşmazlığı (varsa çıkış 1)
  python araclar/ceviri.py disa <kod> <txt>   # eksikleri "N|English" satırları olarak yaz (+ <txt>.idx.json)
  python araclar/ceviri.py ice <kod> <txt>    # "N|çeviri" satırlarını po'ya işle (disa'nın idx dosyasıyla)
"""
import json
import pathlib
import re
import sys

KOK = pathlib.Path(__file__).resolve().parent.parent
DILLER = ["es", "pt_BR", "de", "fr", "it", "pl", "ru"]
ADLAR = {"es": "Español", "pt_BR": "Português (Brasil)", "de": "Deutsch", "fr": "Français",
         "it": "Italiano", "pl": "Polski", "ru": "Русский"}
YOK = "#. ceviri: yok"


def rust_coz(s: str) -> str:
    """Rust dize literali içeriği → metin."""
    o, i = [], 0
    while i < len(s):
        c = s[i]
        if c != "\\":
            o.append(c)
            i += 1
            continue
        n = s[i + 1] if i + 1 < len(s) else ""
        if n == "n":
            o.append("\n")
        elif n == "t":
            o.append("\t")
        elif n == "r":
            o.append("\r")
        elif n == "0":
            o.append("\0")
        elif n in "\"'\\":
            o.append(n)
        elif n == "u":
            j = s.index("}", i)
            o.append(chr(int(s[i + 3:j], 16)))
            i = j + 1
            continue
        elif n == "\n":  # satır sonu kaçışı: sonraki boşlukları atla
            i += 2
            while i < len(s) and s[i] in " \t\r\n":
                i += 1
            continue
        i += 2
    return "".join(o)


def po_coz(s: str) -> str:
    o, i = [], 0
    while i < len(s):
        c = s[i]
        if c == "\\" and i + 1 < len(s):
            n = s[i + 1]
            o.append({"n": "\n", "t": "\t", "r": "\r"}.get(n, n))
            i += 2
        else:
            o.append(c)
            i += 1
    return "".join(o)


def po_kac(s: str) -> str:
    return s.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n").replace("\t", "\\t").replace("\r", "\\r")


def po_oku(yol: pathlib.Path):
    """[(yorumlar, msgid, msgstr)] (başlık hariç, eski girdiler hariç)."""
    if not yol.exists():
        return []
    girdiler, yorum, alan, idp, stp = [], [], None, [], []

    def bitir():
        nonlocal yorum, alan, idp, stp
        if alan is not None:
            i, s = "".join(idp), "".join(stp)
            if i:
                girdiler.append((yorum, i, s))
        yorum, alan, idp, stp = [], None, [], []

    for satir in yol.read_text(encoding="utf-8-sig").splitlines():
        l = satir.strip()
        if not l:
            bitir()
            continue
        if (l.startswith("#") or l.startswith("msgid ")) and alan == "str":
            bitir()
        if l.startswith("#~"):
            continue
        if l.startswith("#"):
            yorum.append(l)
        elif l.startswith("msgid "):
            alan, idp = "id", [po_coz(l[6:].strip()[1:-1])]
        elif l.startswith("msgstr "):
            alan, stp = "str", [po_coz(l[7:].strip()[1:-1])]
        elif l.startswith('"'):
            (idp if alan == "id" else stp).append(po_coz(l[1:-1]))
    bitir()
    return girdiler


T_RE = re.compile(r'(?<![A-Za-z0-9_])t!\(\s*"((?:[^"\\]|\\.)*)"\s*,\s*"((?:[^"\\]|\\.)*)"', re.S)
TR_RE = re.compile(r'@tr\(\s*"((?:[^"\\]|\\.)*)"', re.S)


def kaynaklar():
    """msgid (Türkçe) → (İngilizce, tür). Çakışmalar uyarı olarak döner."""
    en_po = {i: s for _, i, s in po_oku(KOK / "dil/en/LC_MESSAGES/rampa.po")}
    girdiler, uyarilar = {}, []
    for f in sorted((KOK / "ui").glob("*.slint")):
        for m in TR_RE.finditer(f.read_text(encoding="utf-8")):
            tr = po_coz(m.group(1))  # Slint kaçışları po'ya benzer (\n, \", \\)
            en = en_po.get(tr)
            if en is None:
                uyarilar.append(f"{f.name}: İngilizcesi yok: {tr!r}")
                en = tr
            girdiler.setdefault(tr, (en, "ui"))
    for f in sorted((KOK / "src").glob("*.rs")):
        for m in T_RE.finditer(f.read_text(encoding="utf-8")):
            tr, en = rust_coz(m.group(1)), rust_coz(m.group(2))
            if tr in girdiler and girdiler[tr][0] != en:
                # aynı Türkçe, farklı İngilizce: ilk kazanır (çeviri tek)
                continue
            girdiler.setdefault(tr, (en, "rs"))
    return girdiler, uyarilar


def yer_tutucular(s: str):
    """Biçim dizesinin argüman kümesi (dil_makro::ayristir ile aynı kural)."""
    out, sira, i = set(), 0, 0
    while i < len(s):
        if s.startswith("{{", i) or s.startswith("}}", i):
            i += 2
            continue
        if s[i] == "{":
            j = s.find("}", i)
            if j < 0:
                return None
            ic = s[i + 1:j]
            arg, _, spec = ic.partition(":")
            arg = arg.strip()
            if not arg and ".*" in spec:
                out.add((f"#{sira}", "$"))
                sira += 1
            if not arg:
                ref = f"#{sira}"
                sira += 1
            elif arg.isdigit():
                ref = f"#{int(arg)}"
            else:
                ref = arg
            for d in re.findall(r"([A-Za-z0-9_]+)\$", spec):
                out.add((f"#{int(d)}" if d.isdigit() else d, "$"))
            out.add((ref, spec))
            i = j + 1
        elif s[i] == "}":
            return None
        else:
            i += 1
    return out


def po_yaz(kod, girdiler, eski):
    yol = KOK / "dil" / kod / "LC_MESSAGES" / "rampa.po"
    yol.parent.mkdir(parents=True, exist_ok=True)
    y = [f"# Rampa — {ADLAR[kod]}. msgid = Türkçe kaynak; '#. EN:' İngilizcesi. Araç: araclar/ceviri.py",
         'msgid ""', 'msgstr ""', '"Content-Type: text/plain; charset=UTF-8\\n"', f'"Language: {kod}\\n"', ""]
    for tr in sorted(girdiler):
        en, tur = girdiler[tr]
        ceviri = eski.get(tr)
        y.append(f"#. EN: {po_kac(en)}")
        if ceviri is None:
            y.append(YOK)
            ceviri = en
        y.append(f'msgid "{po_kac(tr)}"')
        y.append(f'msgstr "{po_kac(ceviri)}"')
        y.append("")
    yol.write_text("\n".join(y), encoding="utf-8", newline="\n")


def mevcut(kod):
    """msgid → çeviri (yalnız gerçekten çevrilmiş olanlar)."""
    sonuc = {}
    for yorum, i, s in po_oku(KOK / "dil" / kod / "LC_MESSAGES" / "rampa.po"):
        if YOK in yorum or not s:
            continue
        sonuc[i] = s
    return sonuc


def cikar():
    girdiler, uyarilar = kaynaklar()
    for u in uyarilar:
        print("uyarı:", u)
    for kod in DILLER:
        eski = {i: s for i, s in mevcut(kod).items() if i in girdiler}
        po_yaz(kod, girdiler, eski)
        print(f"{kod}: {len(girdiler)} girdi, {len(eski)} çevrili")


def denetle():
    girdiler, _ = kaynaklar()
    hata = 0
    for kod in DILLER:
        c = mevcut(kod)
        bozuk = []
        for tr, s in c.items():
            if tr not in girdiler:
                continue
            en = girdiler[tr][0]
            if yer_tutucular(s) != yer_tutucular(en):
                bozuk.append((tr, s))
        eksik = sum(1 for tr in girdiler if tr not in c)
        print(f"{kod}: {len(girdiler) - eksik}/{len(girdiler)} çevrili, {eksik} eksik, {len(bozuk)} yer tutucu hatası")
        for tr, s in bozuk[:20]:
            print(f"   ! {girdiler[tr][0]!r} → {s!r}")
        hata += len(bozuk)
    return 1 if hata else 0


def disa(kod, cikti):
    girdiler, _ = kaynaklar()
    c = mevcut(kod)
    eksik = [tr for tr in sorted(girdiler) if tr not in c]
    cikti = pathlib.Path(cikti)
    cikti.write_text("\n".join(f"{n}|{po_kac(girdiler[tr][0])}" for n, tr in enumerate(eksik)) + "\n",
                     encoding="utf-8", newline="\n")
    pathlib.Path(str(cikti) + ".idx.json").write_text(json.dumps(eksik, ensure_ascii=False), encoding="utf-8")
    print(f"{kod}: {len(eksik)} eksik → {cikti}")


def ice(kod, girdi):
    eksik = json.loads(pathlib.Path(str(girdi) + ".idx.json").read_text(encoding="utf-8"))
    girdiler, _ = kaynaklar()
    c = mevcut(kod)
    eklenen, bozuk = 0, 0
    for satir in pathlib.Path(girdi).read_text(encoding="utf-8-sig").splitlines():
        if "|" not in satir:
            continue
        n, _, s = satir.partition("|")
        if not n.strip().isdigit():
            continue
        tr = eksik[int(n)]
        s = po_coz(s)
        if tr not in girdiler or not s.strip():
            continue
        if yer_tutucular(s) != yer_tutucular(girdiler[tr][0]):
            bozuk += 1
            print(f"   ! yer tutucu: {girdiler[tr][0]!r} → {s!r}")
            continue
        c[tr] = s
        eklenen += 1
    po_yaz(kod, girdiler, {i: s for i, s in c.items() if i in girdiler})
    print(f"{kod}: {eklenen} çeviri işlendi, {bozuk} atlandı")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")  # Windows konsolu cp1254: "→" ve çeviriler yazdırılabilsin
    a = sys.argv[1:]
    if a[:1] == ["cikar"]:
        cikar()
    elif a[:1] == ["denetle"]:
        sys.exit(denetle())
    elif a[:1] == ["disa"] and len(a) == 3:
        disa(a[1], a[2])
    elif a[:1] == ["ice"] and len(a) == 3:
        ice(a[1], a[2])
    else:
        print(__doc__)
        sys.exit(2)
