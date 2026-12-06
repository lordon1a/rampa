"""Rampa görsel varlıkları: mockup a4'ten arayüzsüz sahne + krom başlık PNG'leri.
python -I araclar/varliklar.py  ->  html'ler; PNG'yi varliklar.ps1 (Edge headless) çeker."""
import os, re, sys

KOK = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
MOCK = os.path.dirname(os.path.abspath(__file__))
import runpy; runpy.run_path(os.path.join(MOCK, "sahne_a4.py"))
CIK = os.path.join(KOK, "ui", "img")
os.makedirs(CIK, exist_ok=True)

html = open(os.path.join(MOCK, "a4.html"), encoding="utf-8").read()
# sahne: tüm arayüz katmanlarını gizle
# sahne: arayüz yok; zeminin yatay çizgileri Slint'te hareketli çizilir, burada yalnız dikeyler kalır
sahne = html.replace("</style>", ".ust,.sol,.kart,.alt-serit{display:none!important}"
                     ".izgara{background-image:linear-gradient(90deg,rgba(255,61,120,.9) 1.5px,transparent 1.5px)!important}</style>")
open(os.path.join(CIK, "sahne.html"), "w", encoding="utf-8").write(sahne)

# başlık: a4'teki krom h1 stili, şeffaf zemin
stil = re.search(r"h1\{.*?\}\nh1 span\{.*?\}\n", html, re.S).group(0)
BASLIK = {"baslik_hazir": "GECEYE<br>HAZIRSIN.",
          "baslik_neredeyse": "NEREDEYSE<br>HAZIR.",
          "baslik_kurulum": "BİR ADIM<br>KALDI.",
          "baslik_hazir_en": "READY FOR<br>THE NIGHT.",
          "baslik_neredeyse_en": "ALMOST<br>READY.",
          "baslik_kurulum_en": "ONE STEP<br>LEFT."}
for ad, metin in BASLIK.items():
    open(os.path.join(CIK, ad + ".html"), "w", encoding="utf-8").write(
        f'<!doctype html><html lang="tr"><meta charset="utf-8"><style>*{{margin:0;padding:0}}'
        f'body{{background:transparent;width:620px;height:240px;overflow:hidden}}{stil}h1{{margin:18px 0 0 2px}}</style>'
        f'<body><h1><span>{metin}</span></h1></body></html>')
print("ok")
