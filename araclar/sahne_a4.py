"""Rampa A v4 · Gece — Yiğit 06.12: A v2'yi beğendi ("bunun üstünden çok daha iyi yapabiliriz").
v2'ye göre: parlama tek yerde (güneş + Oyna), kartlar düz koyu, derinlik (dağ katmanı, ıslak zemin yansıması),
gerçek palmiye yaprağı, Türkçe yama kartı uydurma yüzde yerine önce/sonra örneği.
python a4.py -> a4.html"""
import os, random, math

KOK = os.path.dirname(os.path.abspath(__file__))
R = random.Random(7)
UF = 500  # ufuk çizgisi

KONTROL = [
    ("ok", "Monitör ekran kartında", "HDMI · RTX 3070 Ti"),
    ("ok", "NVIDIA shader heap", "1 GB"),
    ("ok", "Shader önbelleği", "Sınırsız"),
    ("ok", "Güç modu", "Nihai · şarjda"),
    ("uyari", "Boş RAM az", "Chrome 1,4 GB"),
    ("ok", "Pipeline", "60.621 hazır"),
]
NAV = [("Oyna", '<path d="M8 5v14l11-7z" fill="currentColor"/>'),
       ("Sistem", '<path d="M12 3l8 4v5c0 5-3.5 8-8 9-4.5-1-8-4-8-9V7z"/>'),
       ("Grafik", '<path d="M4 20h16M6 16l4-6 4 3 4-8"/>'),
       ("Tuşlar", '<rect x="3" y="7" width="18" height="11" rx="2"/><path d="M7 11h1m3 0h2m3 0h1M8 14h8"/>'),
       ("Türkçe", '<path d="M4 5h9M8.5 5v2c0 4-2 7-5 8.5M6 10c1.5 2.5 4 4.5 7 5.5M13 20l4-9 4 9M14.5 17h5"/>'),
       ("Rapor", '<path d="M5 4h10l4 4v12H5z M14 4v5h5 M8 13h8 M8 17h5"/>')]

def svg_ik(p, boy=16):
    return (f'<svg viewBox="0 0 24 24" width="{boy}" height="{boy}" fill="none" stroke="currentColor" '
            f'stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{p}</svg>')

TIK = svg_ik('<path d="m5 12 5 5 9-10"/>', 12)
UNLEM = svg_ik('<path d="M12 6v8M12 18v.5"/>', 12)

YILDIZ = ",".join(f"{R.randint(0,1280)}px {int(R.random()**1.6*420)}px 0 {R.choice([0,0,0,0,1])}px rgba(255,235,250,{R.uniform(.2,.85):.2f})"
                  for _ in range(170))

SIL = "#0b0511"

def daglar():
    """İki dağ katmanı: arkada mor, önde koyu; üst kenarda ince pembe çizgi."""
    out = []
    for renk, kenar, taban, tepe, adim, x0, x1 in [("#1e0c2c", "rgba(255,90,160,.35)", UF, 80, 46, 300, 1180),
                                                  ("#140820", "rgba(255,90,160,.22)", UF, 45, 30, 330, 1150)]:
        pts = [(x0, taban)]
        x = x0
        while x < x1:
            orta = 1 - abs(x - 740) / 520
            pts.append((x, taban - R.uniform(.25, 1) * tepe * max(.15, orta)))
            x += R.randint(adim // 2, adim)
        pts.append((x1, taban))
        p = " ".join(f"{a:.0f},{b:.0f}" for a, b in pts)
        out.append(f'<polygon points="{p}" fill="{renk}"/><polyline points="{p}" fill="none" stroke="{kenar}" stroke-width="1"/>')
    return "".join(out)

def sehir():
    out, x = [], 470
    while x < 1010:
        w = R.randint(14, 34)
        uzak = abs(x - 740) / 300
        h = int(R.randint(20, 96) * max(.25, 1.1 - uzak * .7))
        out.append(f'<rect x="{x}" y="{UF-h}" width="{w}" height="{h}" fill="{SIL}"/>')
        for _ in range(R.randint(0, 3)):
            out.append(f'<rect x="{x+R.randint(3,max(4,w-5))}" y="{UF-h+R.randint(5,max(6,h-5))}" width="2" height="2" fill="#ffb37a" opacity=".55"/>')
        if R.random() < .1:
            out.append(f'<rect x="{x+w//2}" y="{UF-h-16}" width="1.5" height="16" fill="{SIL}"/>'
                       f'<circle cx="{x+w//2+.7}" cy="{UF-h-16}" r="1.5" fill="#ff3d6e"/>')
        x += w + R.randint(0, 2)
    return "".join(out)

def yaprak(x0, y0, ang, l, sark):
    """Sivri uçlu, sarkan palmiye yaprağı (dolu şekil)."""
    a = math.radians(ang)
    ex, ey = x0 + math.cos(a) * l, y0 + math.sin(a) * l + sark
    cx, cy = x0 + math.cos(a) * l * .55, y0 + math.sin(a) * l * .55 - sark * .35
    nx, ny = -math.sin(a), math.cos(a)
    g = l * .085
    return (f'<path d="M{x0:.0f} {y0:.0f} Q{cx+nx*g:.0f} {cy+ny*g:.0f} {ex:.0f} {ey:.0f} '
            f'Q{cx-nx*g*.6:.0f} {cy-ny*g*.6:.0f} {x0:.0f} {y0:.0f}Z" fill="{SIL}"/>')

def palmiye(x, boy, egim=1.0):
    tx, ty = x + 22 * egim, UF - boy
    # gövde: tabanı kalın, tepesi ince, hafif kavisli
    gov = (f'<path d="M{x-5} {UF} C{x-2+8*egim} {UF-boy*.4},{x+6*egim} {UF-boy*.75},{tx-2} {ty} '
           f'L{tx+2} {ty} C{x+10*egim} {UF-boy*.75},{x+6+8*egim} {UF-boy*.4},{x+5} {UF}Z" fill="{SIL}"/>')
    yap = "".join(yaprak(tx, ty, ang, l, s) for ang, l, s in
                  [(-175, 78, 30), (-150, 92, 22), (-122, 70, 8), (-95, 48, -4), (-70, 66, 6), (-40, 92, 20),
                   (-10, 84, 32), (20, 62, 30), (160, 60, 30), (195, 52, 30)])
    return gov + yap + f'<circle cx="{tx}" cy="{ty+3}" r="6" fill="{SIL}"/>'

KARE = [48, 44, 51, 47, 43, 46, 62, 49, 45, 41, 44, 48, 52, 47, 1322, 61, 46, 44, 50, 49, 43, 47, 55, 48, 45, 42,
        46, 49, 51, 44, 47, 45, 43, 48, 50, 46, 44, 41, 45, 49, 47, 44, 52, 46, 48]

def serit(gen, yuk):
    n = len(KARE); w = gen / n; out = []
    for i, v in enumerate(KARE):
        h = yuk if v >= 500 else 6 + (v - 38) / 30 * (yuk - 24)
        c = "#ffb347" if v >= 500 else "#8d5bd6"
        out.append(f'<rect x="{i*w+1.5:.1f}" y="{yuk-h:.1f}" width="{w-3:.1f}" height="{h:.1f}" rx="1.5" fill="{c}"/>')
    # 30 fps çizgisi
    return (f'<svg width="{gen}" height="{yuk}" viewBox="0 0 {gen} {yuk}">{"".join(out)}'
            f'<line x1="0" x2="{gen}" y1="{yuk-14}" y2="{yuk-14}" stroke="rgba(255,255,255,.12)" stroke-dasharray="3 4"/></svg>')

GREN = ("data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg' width='200' height='200'>"
        "<filter id='n'><feTurbulence type='fractalNoise' baseFrequency='.9' numOctaves='2' stitchTiles='stitch'/></filter>"
        "<rect width='200' height='200' filter='url(%23n)' opacity='.55'/></svg>")

HTML = r"""<!doctype html><html lang="tr"><meta charset="utf-8"><style>
*{box-sizing:border-box;margin:0;padding:0}
body{width:1280px;height:800px;overflow:hidden;background:#07040c;color:#f4eefc;font-family:"Segoe UI Variable Text","Segoe UI",sans-serif;position:relative;-webkit-font-smoothing:antialiased}
.gok{position:absolute;inset:0;background:
 radial-gradient(520px 230px at 740px 500px,rgba(255,80,130,.38),transparent 70%),
 linear-gradient(180deg,#07040c 0,#120720 45%,#2a0b33 62%,#07040c 63%)}
.yildiz{position:absolute;left:0;top:0;width:1px;height:1px;box-shadow:%%YILDIZ%%}
.gunes{position:absolute;left:575px;top:168px;width:330px;height:330px;border-radius:50%;
 background:linear-gradient(180deg,#fff3b0 0%,#ffd060 24%,#ff9440 48%,#ff3d78 76%,#c4148e 100%);
 -webkit-mask:linear-gradient(180deg,#000 0 50%,transparent 50% 52%,#000 52% 60%,transparent 60% 63%,#000 63% 70%,transparent 70% 74.5%,#000 74.5% 80%,transparent 80% 86%,#000 86% 91%,transparent 91% 98%,#000 98%);
 filter:drop-shadow(0 0 46px rgba(255,70,120,.55))}
.sahne{position:absolute;left:0;top:0}
.zemin{position:absolute;left:0;right:0;top:500px;bottom:0;background:linear-gradient(180deg,#1a0820,#07040c 70%)}
.yansima{position:absolute;left:640px;top:501px;width:200px;height:210px;
 background:linear-gradient(180deg,rgba(255,190,90,.75),rgba(255,61,120,.45) 40%,transparent 100%);filter:blur(5px);
 -webkit-mask:repeating-linear-gradient(180deg,#000 0 3px,transparent 3px 9px),linear-gradient(90deg,transparent,#000 30%,#000 70%,transparent);-webkit-mask-composite:source-in}
.izgara{position:absolute;left:-500px;right:-500px;top:500px;height:440px;transform:perspective(280px) rotateX(60deg);transform-origin:top;
 background-image:linear-gradient(rgba(255,61,120,.9) 1.5px,transparent 1.5px),linear-gradient(90deg,rgba(255,61,120,.9) 1.5px,transparent 1.5px);
 background-size:96px 44px;background-position:center top;opacity:.32;-webkit-mask:linear-gradient(180deg,transparent 0,#000 25%)}
.ufuk{position:absolute;left:0;right:0;top:499px;height:1px;background:linear-gradient(90deg,transparent 8%,#ff9cc4 50%,transparent 92%)}
.gren{position:absolute;inset:0;background:url("%%GREN%%");opacity:.06;mix-blend-mode:overlay;pointer-events:none}

.ust{position:absolute;top:0;left:0;right:0;height:58px;display:flex;align-items:center;padding:0 24px;gap:4px;font-size:14px;color:#a497bb}
.logo{font:700 21px "Bahnschrift";font-stretch:75%;letter-spacing:.18em;color:#fff;display:flex;align-items:center;gap:10px;margin-right:24px}
.ust a{display:flex;align-items:center;gap:7px;padding:8px 13px;border-radius:9px}
.ust a.on{color:#fff;background:rgba(255,255,255,.07)}
.ust a .yeni{font:700 9px "Segoe UI";letter-spacing:.08em;color:#7dffb0;border:1px solid rgba(125,255,176,.4);padding:0 4px;border-radius:4px}
.surum{margin-left:auto;display:flex;align-items:center;gap:8px;font-size:12.5px;color:#b8abcd}
.surum i{width:6px;height:6px;border-radius:50%;background:#7dffb0}
.pencere{display:flex;gap:18px;color:#5f5476;margin-left:26px;font-size:13px}

.sol{position:absolute;left:64px;top:112px;width:560px}
.ust2{font:600 12px "Segoe UI";letter-spacing:.3em;color:#ff8ab4}
h1{font:700 110px/0.86 "Bahnschrift";font-stretch:68%;margin-top:16px}
h1 span{background:linear-gradient(180deg,#fff 0%,#fbe6f1 45%,#ff79ad 48%,#ffb36b 74%,#ff6fa8 100%);-webkit-background-clip:text;color:transparent;
 filter:drop-shadow(0 5px 0 #5e0a3e)}
.altyazi{margin-top:22px;color:#cdbfe2;font-size:16px;line-height:1.55}
.altyazi b{color:#fff;font-weight:600}
.satir{margin-top:28px;display:flex;align-items:center;gap:12px}
.oyna{display:inline-flex;align-items:center;gap:16px;height:68px;padding:0 30px 0 26px;border-radius:999px;
 background:linear-gradient(90deg,#ff2d75,#ff8040);font:700 26px "Bahnschrift";letter-spacing:.14em;color:#fff;
 box-shadow:inset 0 1px 0 rgba(255,255,255,.35),0 14px 40px -12px rgba(255,45,117,.9)}
.oyna kbd{font:700 10.5px "Segoe UI";letter-spacing:.1em;padding:4px 7px;border-radius:6px;background:rgba(0,0,0,.2);color:rgba(255,255,255,.85)}
.konsol{display:flex;height:68px;padding:4px;border-radius:16px;background:rgba(12,7,20,.75);border:1px solid rgba(255,255,255,.08)}
.konsol div{width:96px;border-radius:12px;font:600 13.5px "Segoe UI";color:#8d80a6;display:flex;flex-direction:column;justify-content:center;align-items:center}
.konsol div small{font-weight:400;font-size:11px;color:#6c6086;margin-top:1px}
.konsol .on{background:rgba(255,255,255,.08);color:#fff}
.konsol .on small{color:#ffaacb}
.notlar{margin-top:18px;display:flex;gap:18px;font-size:12.5px;color:#9d90b6}
.notlar span{display:flex;align-items:center;gap:7px}
.notlar svg{color:#7dffb0}

.kart{position:absolute;background:rgba(13,8,21,.84);backdrop-filter:blur(12px);border:1px solid rgba(255,255,255,.07);border-radius:16px;padding:16px 18px}
.kart h3{font:600 11px "Segoe UI";letter-spacing:.22em;color:#8f80aa;margin-bottom:10px;display:flex;justify-content:space-between;align-items:center}
.kart h3 em{font-style:normal;letter-spacing:.02em;font-size:11.5px;color:#7dffb0}
.kart h3 em.p{color:#ffaacb}
.sat{display:flex;align-items:center;gap:10px;padding:5.5px 0;font-size:13.5px;color:#e6dcf5}
.sat .d{width:18px;height:18px;border-radius:50%;display:grid;place-items:center;color:#7dffb0;border:1px solid rgba(125,255,176,.35);flex:none}
.sat.uyari .d{color:#ffb84d;border-color:rgba(255,184,77,.5)}
.sat span{flex:1} .sat em{font-style:normal;color:#7f7299;font-size:12px}
.sat.uyari{color:#fff} .sat.uyari em{color:#ffcf8a}
.btn-k{font:600 11.5px "Segoe UI";color:#ffb84d;border:1px solid rgba(255,184,77,.5);padding:2px 9px;border-radius:7px;margin-left:4px;font-style:normal}
.seg{display:grid;grid-template-columns:repeat(3,1fr);gap:4px;background:rgba(255,255,255,.04);padding:4px;border-radius:11px}
.seg div{text-align:center;padding:8px 0;border-radius:8px;font:600 13.5px "Segoe UI";color:#9d90b6}
.seg div.on{background:#ff3d78;color:#fff}
.segalt{font-size:12px;color:#9d90b6;margin-top:10px;display:flex;justify-content:space-between}
.segalt a{color:#ffaacb}

.ornek{display:grid;grid-template-columns:58px 1fr;row-gap:6px;font-size:13.5px;margin:2px 0 12px;padding:10px 12px;border-radius:10px;background:rgba(255,255,255,.035);border:1px solid rgba(255,255,255,.05)}
.ornek small{font:600 10.5px "Segoe UI";letter-spacing:.12em;color:#6f6388;padding-top:2px}
.ornek .eski{color:#8d80a6;text-decoration:line-through;text-decoration-color:rgba(255,61,120,.7)}
.ornek .yeni{color:#fff}
.bilgi{font-size:12.5px;color:#9d90b6;display:flex;gap:16px}
.bilgi b{color:#e6dcf5;font-weight:600}
.anahtar{display:flex;gap:8px;margin-top:12px;align-items:center}
.ac{display:flex;align-items:center;gap:7px;font-size:12px;color:#cdbfe2}
.ac i{width:26px;height:15px;border-radius:9px;background:#ff3d78;position:relative}
.ac i::after{content:"";position:absolute;right:2px;top:2px;width:11px;height:11px;border-radius:50%;background:#fff}
.ac.kapali i{background:rgba(255,255,255,.15)} .ac.kapali i::after{right:auto;left:2px}
.ac + .ac{margin-left:10px}
.tr-btn{margin-left:auto;font:600 12.5px "Segoe UI";padding:7px 14px;border-radius:9px;border:1px solid rgba(255,255,255,.18);color:#fff}

.rap{display:flex;gap:30px;margin-bottom:12px;align-items:flex-end}
.rap b{font:700 32px/1 "Bahnschrift";font-stretch:78%} .rap small{display:block;font-size:11.5px;color:#7f7299;margin-top:4px}
.oneri{margin-top:10px;font-size:12.5px;color:#cdbfe2}
.oneri b{color:#ffb84d;font-weight:600}

.alt-serit{position:absolute;left:0;right:0;bottom:0;height:32px;display:flex;align-items:center;gap:22px;padding:0 24px;font-size:11.5px;color:#6f6388;background:#07040c;border-top:1px solid rgba(255,255,255,.05)}
.alt-serit span:last-child{margin-left:auto}
</style><body>
<div class="gok"></div><div class="yildiz"></div><div class="gunes"></div>
<div class="zemin"></div><div class="yansima"></div><div class="izgara"></div>
<svg class="sahne" width="1280" height="501" viewBox="0 0 1280 501">%%DAG%%%%SEHIR%%%%PALM%%</svg>
<div class="ufuk"></div>

<div class="ust">
 <div class="logo"><svg width="22" height="22" viewBox="0 0 24 24"><defs><linearGradient id="lg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#ffd25e"/><stop offset="1" stop-color="#ff2d75"/></linearGradient></defs><path d="M2 20 L14 4 L22 4 L10 20Z" fill="url(#lg)"/></svg>RAMPA</div>
 %%NAV%%
 <div class="surum"><i></i>larp v1.1.6 · güncel</div>
 <div class="pencere"><span>—</span><span>□</span><span>✕</span></div>
</div>

<div class="sol">
 <div class="ust2">LARP İÇİN TÜRKÇE BAŞLATICI</div>
 <h1><span>GECEYE<br>HAZIRSIN.</span></h1>
 <div class="altyazi">Sistemi kontrol ettim, ayarları <b>8 GB ekran kartına</b> göre seçtim.<br>Pipeline'lar hazır, yükleme ekranında beklemezsin.</div>
 <div class="satir">
  <div class="oyna"><svg viewBox="0 0 24 24" width="24" height="24" fill="#fff"><path d="M7 4.5v15l12.5-7.5z"/></svg>OYNA<kbd>ENTER</kbd></div>
  <div class="konsol"><div class="on">Series S<small>8 GB için</small></div><div>Series X<small>12 GB+</small></div></div>
 </div>
 <div class="notlar"><span>%%TIK%%Klavye + fare</span><span>%%TIK%%Fare kamerası 1:1</span><span>%%TIK%%Türkçe yama</span></div>
</div>

<div class="kart" style="left:872px;top:78px;width:368px">
 <h3>SİSTEM KONTROLÜ <em>5/6</em></h3>
 %%KONTROL%%
</div>
<div class="kart" style="left:872px;top:336px;width:368px">
 <h3>HAZIR AYAR</h3>
 <div class="seg"><div class="on">Performans</div><div>Dengeli</div><div>Kalite</div></div>
 <div class="segalt"><span>DLSS Performans · FSR 2x · doku −2</span><a>Ayrıntı ›</a></div>
</div>

<div class="kart" style="left:40px;top:572px;width:580px;height:182px">
 <h3>TÜRKÇE YAMA <em class="p">AÇIK · topluluk v0.9</em></h3>
 <div class="ornek"><small>OYUN</small><span class="eski">Araca bin ve hedefe sür.</span><small>YAMA</small><span class="yeni">Arabaya atla, hedefe git.</span></div>
 <div class="anahtar">
  <div class="ac"><i></i>Altyazı</div><div class="ac"><i></i>Arayüz</div><div class="ac kapali"><i></i>Büyük yazı</div>
  <div class="bilgi" style="margin-left:18px"><span><b>1.240</b> satır düzeltildi</span></div>
  <div class="tr-btn">Güncelle</div>
 </div>
</div>

<div class="kart" style="left:640px;top:572px;width:600px;height:182px">
 <h3>SON OTURUM <span style="letter-spacing:.02em;color:#7f7299;font-size:11.5px">bugün 10:48 · 42 dk</span></h3>
 <div class="rap"><div><b>39</b><small>ort. fps (FG ile)</small></div><div><b>1</b><small>donma &gt; 1 sn</small></div><div><b style="color:#ffb84d">İşlemci</b><small>darboğaz · %91</small></div><div><b>5,7<span style="font-size:15px;color:#7f7299"> / 8 GB</span></b><small>VRAM tepe</small></div></div>
 %%SERIT%%
 <div class="oneri"><b>23. dk</b> donma, o an Chrome açıktı. Kapatırsan büyük ihtimalle gider.</div>
</div>

<div class="alt-serit"><span>Oyun klasörü: C:\Users\…\gta</span><span>Önbellek 3,1 GB</span><span>Kayıtlar: data\</span><span>Oyun dosyası içermez · larp resmi GitHub sürümünden indirilir</span></div>
<div class="gren"></div>
</body></html>"""

nav = "".join(
    f'<a class="{"on" if ad=="Oyna" else ""}">{svg_ik(p,15)}{ad}{"<span class=yeni>YENİ</span>" if ad=="Türkçe" else ""}</a>'
    for ad, p in NAV)
kontrol = "".join(
    f'<div class="sat {d}"><div class="d">{TIK if d=="ok" else UNLEM}</div><span>{a}</span><em>{v}</em>'
    f'{"<i class=btn-k>Kapat</i>" if d=="uyari" else ""}</div>' for d, a, v in KONTROL)

out = (HTML.replace("%%YILDIZ%%", YILDIZ).replace("%%GREN%%", GREN).replace("%%DAG%%", daglar())
       .replace("%%SEHIR%%", sehir())
       .replace("%%PALM%%", palmiye(612, 250, 1.0) + palmiye(585, 175, -.8) + palmiye(842, 200, -1.0) + palmiye(872, 135, .6))
       .replace("%%NAV%%", nav).replace("%%KONTROL%%", kontrol).replace("%%TIK%%", TIK).replace("%%SERIT%%", serit(564, 46)))
with open(os.path.join(KOK, "a4.html"), "w", encoding="utf-8") as f:
    f.write(out)
print("ok")
