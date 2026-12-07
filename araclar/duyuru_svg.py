"""Discord duyuru görseli (SVG): v0.3.1'den bu yana Rampa'da değişenler. Arka plan uygulamanın kendi sahnesi.
Kullanım: python araclar/duyuru_svg.py <cikti.svg>"""
import base64
import sys
from pathlib import Path
from xml.sax.saxutils import escape

KOK = Path(__file__).resolve().parent.parent
G, Y = 1600, 1100
SAHNE = base64.b64encode((KOK / "ui" / "img" / "sahne.png").read_bytes()).decode()

KARTLAR = [
    ("KAYITLAR", "#7dffb0", [
        "Başka launcher'daki kaydını (CNF,",
        "Darner, VIctory…) tek tıkla al.",
        "Her Oyna'da otomatik yedek.",
        "Zip'e aktar, zip'ten geri al.",
    ]),
    ("LARP 1.2.2", "#ffb84d", [
        "NVIDIA 1.2.2, AMD 1.2.1 kendiliğinden",
        "iner. Eski shader dosyaları temizlenir,",
        "ayarın ve kaydın yeni build'e taşınır.",
        "Gimzzy 3.0.0 da destekli.",
    ]),
    ("GRAFİK", "#ffaacb", [
        "Hazır ayarlar larp'ın kendi seçenekleri:",
        "kare üretimine dokunmaz. Klasik =",
        "oyunun kendi ayarı. Öneri artık kart",
        "belleğine ve RAM'e göre.",
    ]),
    ("RAPOR", "#9fd4ff", [
        "Yalnız açık dünya fps'i sayılır:",
        "menüdeki 60'lar ortalamayı şişirmez.",
        "Yeni BUILD sütunu: hangi build",
        "daha akıcı, yan yana gör.",
    ]),
    ("KARE ÜRETİMİ", "#ff8ab4", [
        "RTX 40/50'de larp'ın kendi MFG'si,",
        "RTX 30'da 2x üstü için MVFG.",
        "HelixSR FG tek tıkla (deneysel).",
        "Gimzzy'de MFG menüsü F7.",
    ]),
    ("SHADER", "#c9a6ff", [
        "Derleme hızı ayarı (otomatikte 12 iş",
        "parçacığı), sürüşte shader bekleme.",
        "Yeni build'de uzun ilk açılış önceden",
        "söylenir, şaşırtmaz.",
    ]),
]


def kart(x, y, w, h, baslik, renk, satirlar):
    kid = f"k{x}_{y}"
    s = [f'<g transform="translate({x},{y})">',
         f'<clipPath id="{kid}"><rect width="{w}" height="{h}" rx="22"/></clipPath>',
         f'<rect width="{w}" height="{h}" rx="22" fill="#150c24" fill-opacity="0.86" stroke="#ffffff" stroke-opacity="0.10"/>',
         f'<rect x="0" y="0" width="6" height="{h}" fill="{renk}" clip-path="url(#{kid})"/>',
         f'<circle cx="40" cy="44" r="7" fill="{renk}"/>',
         f'<text x="60" y="53" font-family="Bahnschrift, Segoe UI" font-weight="700" font-size="25" letter-spacing="3.5" fill="{renk}">{escape(baslik)}</text>']
    for i, t in enumerate(satirlar):
        s.append(f'<text x="32" y="{102 + i * 34}" font-family="Segoe UI, sans-serif" font-size="23" fill="#e6dcf5">{escape(t)}</text>')
    s.append('</g>')
    return "\n".join(s)


def svg():
    p = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{G}" height="{Y}" viewBox="0 0 {G} {Y}">',
         '<defs>',
         '<linearGradient id="sol" x1="0" y1="0" x2="1" y2="0">'
         '<stop offset="0" stop-color="#07040c" stop-opacity="0.92"/><stop offset="0.55" stop-color="#07040c" stop-opacity="0.55"/>'
         '<stop offset="1" stop-color="#07040c" stop-opacity="0.15"/></linearGradient>',
         '<linearGradient id="alt" x1="0" y1="0" x2="0" y2="1">'
         '<stop offset="0.55" stop-color="#07040c" stop-opacity="0"/><stop offset="1" stop-color="#07040c" stop-opacity="0.85"/></linearGradient>',
         '<linearGradient id="vurgu" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#ff2d75"/><stop offset="1" stop-color="#ff8040"/></linearGradient>',
         '</defs>',
         # sahne: güneş sağda, ufuk kartların arkasında
         f'<image href="data:image/png;base64,{SAHNE}" x="0" y="-100" width="2048" height="1280" preserveAspectRatio="none"/>',
         f'<rect width="{G}" height="{Y}" fill="url(#sol)"/>',
         f'<rect width="{G}" height="{Y}" fill="url(#alt)"/>',
         # logo
         '<g transform="translate(70,62)">',
         '<path d="M0 44 L18 0 L32 0 L14 44 Z" fill="url(#vurgu)"/>',
         '<text x="50" y="40" font-family="Bahnschrift, Segoe UI" font-weight="700" font-size="44" letter-spacing="9" fill="#ffffff">RAMPA</text>',
         '</g>',
         # sürüm rozeti
         '<g transform="translate(1290,66)">',
         '<rect width="240" height="48" rx="24" fill="#ff3d78" fill-opacity="0.16" stroke="#ff6a9a" stroke-opacity="0.7"/>',
         '<text x="120" y="32" text-anchor="middle" font-family="Bahnschrift, Segoe UI" font-weight="700" font-size="23" letter-spacing="1.5" fill="#ffaacb">v0.3.1 → v0.3.14</text>',
         '</g>',
         # başlık
         '<text x="70" y="178" font-family="Segoe UI, sans-serif" font-weight="600" font-size="22" letter-spacing="5" fill="#ff8ab4">SON DUYURUDAN BU YANA</text>',
         '<text x="66" y="262" font-family="Bahnschrift, Segoe UI" font-weight="700" font-size="74" fill="#ffffff">Kaydın artık gitmiyor,</text>',
         '<text x="66" y="346" font-family="Bahnschrift, Segoe UI" font-weight="700" font-size="74" fill="#ffffff">fps\'in <tspan fill="#ffb84d">yalan söylemiyor.</tspan></text>',
         ]
    w, h, gx, gy, x0, y0 = 460, 252, 40, 30, 70, 410
    for i, (b, r, s) in enumerate(KARTLAR):
        p.append(kart(x0 + (i % 3) * (w + gx), y0 + (i // 3) * (h + gy), w, h, b, r, s))
    p += [
        f'<rect x="70" y="1000" width="{G - 140}" height="1" fill="#ffffff" fill-opacity="0.12"/>',
        '<text x="70" y="1050" font-family="Segoe UI, sans-serif" font-size="24" fill="#d8cbe9">'
        'Bir şey yapmana gerek yok: <tspan fill="#ffffff" font-weight="700">Rampa açılınca kendini günceller.</tspan></text>',
        f'<text x="{G - 70}" y="1050" text-anchor="end" font-family="Bahnschrift, Segoe UI" font-size="22" letter-spacing="2" fill="#a497bb">'
        'WINDOWS 10/11 · RTX · GTX · RX</text>',
        '</svg>',
    ]
    return "\n".join(p)


if __name__ == "__main__":
    Path(sys.argv[1]).write_text(svg(), encoding="utf-8")
