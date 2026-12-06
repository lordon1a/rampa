"""Rampa simgesi: gece moru yuvarlak kare, üstünde logodaki rampa (sarı → pembe eğik çizgi).

Çıktı: ui/img/simge.png (256 px, pencere ve görev çubuğu) ve ui/img/simge.ico (16-256, exe).
Çalıştır: python -I araclar\\simge.py
"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter

KOK = Path(__file__).resolve().parent.parent
B = 1024  # büyük çizip küçült: kenarlar yumuşak


def dogrusal(boy, renkler, aci_135=False):
    """Dikey (ya da 135 derece) renk geçişi."""
    im = Image.new("RGBA", (boy, boy))
    px = im.load()
    for y in range(boy):
        for x in range(boy):
            t = ((x + y) / (2 * (boy - 1))) if aci_135 else y / (boy - 1)
            for i in range(len(renkler) - 1):
                (t0, c0), (t1, c1) = renkler[i], renkler[i + 1]
                if t0 <= t <= t1:
                    k = (t - t0) / (t1 - t0)
                    px[x, y] = tuple(int(c0[j] + (c1[j] - c0[j]) * k) for j in range(3)) + (255,)
                    break
    return im


def ciz(kucuk=False):
    # zemin: yuvarlak kare, yukarıda mor, aşağıda gece
    zemin = dogrusal(B // 4, [(0, (58, 26, 102)), (0.55, (28, 13, 52)), (1, (12, 7, 22))]).resize((B, B), Image.BICUBIC)
    maske = Image.new("L", (B, B), 0)
    ImageDraw.Draw(maske).rounded_rectangle((0, 0, B - 1, B - 1), radius=int(B * 0.23), fill=255)
    im = Image.new("RGBA", (B, B), (0, 0, 0, 0))
    im.paste(zemin, (0, 0), maske)

    # ufuk parıltısı: altta pembe ışık
    isik = Image.new("RGBA", (B, B), (0, 0, 0, 0))
    ImageDraw.Draw(isik).ellipse((B * 0.12, B * 0.62, B * 0.88, B * 1.15), fill=(255, 61, 120, 60))
    isik = isik.filter(ImageFilter.GaussianBlur(B * 0.08))
    im = Image.alpha_composite(im, Image.composite(isik, Image.new("RGBA", (B, B)), maske))

    # rampa: logodaki "M2 20 L14 4 L22 4 L10 20 Z" (24'lük kutu); küçük boyda daha iri
    pay = 0.09 if kucuk else 0.19
    o = (1 - 2 * pay) * B / 20  # 20 birim genişlik (2..22)
    def p(x, y):
        return (pay * B + (x - 2) * o, pay * B + (y - 2) * o * 1.0 + (1 - 2 * pay) * B * 0.05)
    sekil = [p(2, 20), p(14, 4), p(22, 4), p(10, 20)]
    m2 = Image.new("L", (B, B), 0)
    ImageDraw.Draw(m2).polygon(sekil, fill=255)
    # renk geçişi rampanın kendi boyunca: üstte sarı, altta pembe
    ust, alt = sekil[1][1], sekil[0][1]
    renk = Image.new("RGBA", (B, B))
    rd = ImageDraw.Draw(renk)
    for y in range(B):
        k = min(1, max(0, (y - ust) / (alt - ust)))
        rd.line((0, y, B, y), fill=(255, int(214 - 169 * k), int(94 + 23 * k), 255))
    # rampanın parıltısı
    golge = Image.new("RGBA", (B, B), (255, 61, 120, 0))
    golge.putalpha(m2.filter(ImageFilter.GaussianBlur(B * 0.035)).point(lambda v: int(v * 0.55)))
    im = Image.alpha_composite(im, golge)
    im.paste(renk, (0, 0), m2)

    # ince kenar çizgisi
    kenar = Image.new("RGBA", (B, B), (0, 0, 0, 0))
    ImageDraw.Draw(kenar).rounded_rectangle((3, 3, B - 4, B - 4), radius=int(B * 0.23), outline=(255, 255, 255, 34), width=6)
    return Image.alpha_composite(im, kenar)


def main():
    buyuk, kucuk = ciz(), ciz(kucuk=True)
    out = KOK / "ui" / "img"
    buyuk.resize((256, 256), Image.LANCZOS).save(out / "simge.png")
    boylar = [256, 128, 64, 48, 32, 24, 16]
    kareler = [(buyuk if b >= 48 else kucuk).resize((b, b), Image.LANCZOS) for b in boylar]
    kareler[0].save(out / "simge.ico", format="ICO", sizes=[(b, b) for b in boylar], append_images=kareler[1:])
    # önizleme: tüm boylar yan yana
    on = Image.new("RGBA", (sum(boylar) + 10 * len(boylar), 260), (24, 24, 28, 255))
    x = 0
    for k in kareler:
        on.alpha_composite(k, (x, 0))
        x += k.width + 10
    on.save(KOK / "target" / "simge_onizleme.png")
    print("simge.png, simge.ico yazıldı")


if __name__ == "__main__":
    main()
