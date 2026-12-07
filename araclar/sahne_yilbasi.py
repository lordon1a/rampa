"""Yılbaşı sahnesi: ui/img/sahne.html'in (varliklar.py) kış hâli -> ui/img/sahne_yilbasi.html.
PNG: Edge headless (araclar/varliklar.ps1 ile aynı ayarlar).
Eklenenler: dağ sırtlarında ve palmiye yapraklarında kar, çatılarda kar ve ışık dizileri, şehrin sağında neon çam,
gökte soluk kuzey ışığı, ufukta karın parıltısı, uzakta yumuşak kar taneleri. Yağan kar Slint'te hareketli."""
import os
import random
import re

KOK = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
IMG = os.path.join(KOK, "ui", "img")
R = random.Random(12)
UF = 500

html = open(os.path.join(IMG, "sahne.html"), encoding="utf-8").read()
m = re.search(r'(<svg class="sahne"[^>]*>)(.*?)(</svg>)', html, re.S)
bas, icerik, son = m.group(1), m.group(2), m.group(3)

# ---- dağlar: sırt çizgisi boyunca, dağın içinde kalan kar şeridi (sırtın kendisiyle kırpılır)
dag_kar = []
for i, poly in enumerate(re.findall(r'<polygon points="([^"]+)"[^>]*/>', icerik)):
    pts = [tuple(map(float, p.split(","))) for p in poly.split()]
    sirt = " ".join(f"{x:.0f},{y:.0f}" for x, y in pts[1:-1])
    kalin = 6 if i == 0 else 4
    dag_kar.append(
        f'<clipPath id="dk{i}"><polygon points="{poly}"/></clipPath>'
        f'<polyline points="{sirt}" fill="none" stroke="url(#kar)" stroke-width="{kalin}" stroke-linejoin="round" '
        f'clip-path="url(#dk{i})" opacity="{.6 if i == 0 else .45}"/>')

# ---- palmiyeler: koyu yaprakların 2 px üstünde beyaz kopya, koyular üstüne yeniden çizilir -> yalnız üst kenar karlı
palm = re.findall(r'<path d="[^"]+" fill="#0b0511"/>', icerik)
palm_kar = "".join(p.replace('fill="#0b0511"', 'fill="#eef0ff" opacity=".8" transform="translate(0,-1.8)"') for p in palm)

# ---- şehir: çatılarda ince kar, birkaç çatıda ışık dizisi
cati, isik = [], []
renk = ["#ff4d6d", "#ffd25e", "#57f29a", "#ff8ab4", "#7cc4ff"]
for x, y, w, h in re.findall(r'<rect x="(\d+)" y="(\d+)" width="(\d+)" height="(\d+)" fill="#0b0511"/>', icerik):
    x, y, w, h = int(x), int(y), int(w), int(h)
    if h < 8:
        continue
    cati.append(f'<rect x="{x}" y="{y-1.6}" width="{w}" height="2.6" rx="1.2" fill="#f2f0ff" opacity=".85"/>')
    if R.random() < .42:
        n = max(3, w // 5)
        for k in range(n):
            px = x + 2 + k * (w - 4) / max(1, n - 1)
            py = y + 4 + 2.2 * (1 - abs(2 * k / max(1, n - 1) - 1))
            c = renk[(k + x) % len(renk)]
            isik.append(f'<circle cx="{px:.1f}" cy="{py:.1f}" r="3.2" fill="{c}" opacity=".35" filter="url(#hale)"/>'
                        f'<circle cx="{px:.1f}" cy="{py:.1f}" r="1.1" fill="{c}"/>')

# ---- neon çam: güneşin sağ altında, şehrin önünde (Oyna'da kartların ve düğmelerin dışında kalan tek yer)
cx, taban, boy = 792, UF - 2, 96
katlar = [(0.0, 0.30, 13), (0.24, 0.58, 23), (0.50, 0.84, 32), (0.76, 1.0, 40)]
govde = f"M{cx-5} {taban} L{cx-5} {taban-12} L{cx+5} {taban-12} L{cx+5} {taban}"
agac = []
for ust, alt, yari in katlar:
    yu, ya = taban - 12 - boy * (1 - ust), taban - 12 - boy * (1 - alt)
    agac.append(f"M{cx} {yu:.0f} L{cx+yari} {ya:.0f} L{cx-yari} {ya:.0f} Z")
agac_d = " ".join(agac)
sus = []
for k in range(22):
    t = R.uniform(.12, .98)
    y = taban - 12 - boy * (1 - t)
    gen = 40 * t * .92
    x = cx + R.uniform(-gen, gen) * .85
    c = renk[k % len(renk)]
    sus.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="3.4" fill="{c}" opacity=".45" filter="url(#hale)"/>'
               f'<circle cx="{x:.1f}" cy="{y:.1f}" r="1.3" fill="{c}"/>')
yildiz_y = taban - 12 - boy
yildiz = " ".join(
    f"{cx + math_r * __import__('math').cos(__import__('math').radians(a - 90)):.1f},"
    f"{yildiz_y + math_r * __import__('math').sin(__import__('math').radians(a - 90)):.1f}"
    for a, math_r in [(i * 36, 9 if i % 2 == 0 else 3.8) for i in range(10)])
neon = (f'<g filter="url(#neon)"><path d="{agac_d}" fill="none" stroke="url(#agac)" stroke-width="2.4" stroke-linejoin="round"/>'
        f'<path d="{govde}" fill="none" stroke="#ff8ab4" stroke-width="2"/></g>'
        f'<path d="{agac_d}" fill="#ff3d78" opacity=".07"/>'
        + "".join(sus)
        + f'<polygon points="{yildiz}" fill="#fff1b0" filter="url(#neon)"/><polygon points="{yildiz}" fill="#fff8dc"/>')

# ---- uzak kar taneleri (sabit; hareketli olanlar Slint'te)
kar = []
for _ in range(90):
    x, y = R.uniform(0, 1280), R.random() ** 1.3 * 490
    r = R.uniform(.5, 1.6)
    kar.append(f'<circle cx="{x:.0f}" cy="{y:.0f}" r="{r:.1f}" fill="#ffffff" opacity="{R.uniform(.25, .7):.2f}"/>')

defs = """<defs>
<linearGradient id="kar" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffffff"/><stop offset="1" stop-color="#cfd6ff"/></linearGradient>
<linearGradient id="agac" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffe08a"/><stop offset=".55" stop-color="#ff8ab4"/><stop offset="1" stop-color="#ff3d78"/></linearGradient>
<filter id="neon" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="3.2" result="b"/>
 <feMerge><feMergeNode in="b"/><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
<filter id="hale" x="-100%" y="-100%" width="300%" height="300%"><feGaussianBlur stdDeviation="2"/></filter>
</defs>"""

# dağ karı dağların üstünde ama palmiye ve şehrin arkasında kalmalı: son dağ çizgisinden hemen sonra
son_poly = [mm.end() for mm in re.finditer(r'<polyline[^>]*/>', icerik)][-1]
govde_svg = icerik[:son_poly] + "".join(dag_kar) + icerik[son_poly:]
govde_svg = govde_svg.replace(palm[0], palm_kar + palm[0], 1)
yeni_svg = bas + defs + "".join(kar) + govde_svg + "".join(cati) + "".join(isik) + neon + son

ek_stil = """
.kuzey{position:absolute;left:380px;top:20px;width:760px;height:230px;filter:blur(28px);opacity:.55;
 background:radial-gradient(60% 40% at 35% 55%,rgba(70,255,190,.45),transparent 70%),
 radial-gradient(45% 35% at 68% 40%,rgba(90,170,255,.40),transparent 70%),
 radial-gradient(40% 30% at 50% 70%,rgba(160,110,255,.30),transparent 70%)}
.ufukkar{position:absolute;left:300px;top:499px;width:900px;height:46px;
 background:radial-gradient(50% 100% at 50% 0,rgba(255,236,245,.55),rgba(255,180,210,.18) 45%,transparent 75%)}
.zeminkar{position:absolute;left:0;right:0;top:500px;height:300px;
 background:linear-gradient(180deg,rgba(220,225,255,.10),rgba(220,225,255,0) 40%)}
"""
out = html.replace("</style>", ek_stil + "</style>")
out = out.replace('<div class="gunes"></div>', '<div class="kuzey"></div><div class="gunes"></div>')
out = out.replace('<div class="ufuk"></div>', '<div class="ufuk"></div><div class="ufukkar"></div><div class="zeminkar"></div>')
out = out.replace(m.group(0), yeni_svg)
open(os.path.join(IMG, "sahne_yilbasi.html"), "w", encoding="utf-8").write(out)
print("ok", len(palm), "yaprak/gövde,", len(cati), "çatı,", len(isik) // 2, "ışık")
