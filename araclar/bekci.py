"""Rampa bekçisi: Rampa'nın kurduğu port ve modların depolarında yeni sürüm çıkınca öncekiyle karşılaştırır ve
Discord'a kısa bir Türkçe rapor yazar. Yapay zekâ kullanmaz; GitHub Actions'ta saatte bir çalışır (.github/workflows/bekci.yml).

Neye bakar (her yeni sürümde):
  - sürüm dosyaları (adı değişen/kaybolan dosya Rampa'nın indirmesini bozar), SHA256SUMS ya da GitHub özeti var mı
  - zip içindeki dosya düzeni: eklenen / kaldırılan dosyalar
  - exe/dll'lerdeki LARP_* ortam değişkenleri: yeni gelenler ve Rampa'nın kodunda hiç geçmeyenler (yeni ayar = Rampa'da eksik)
İzlenecek depolar Rampa'nın kaynağından okunur (modlar.rs KATALOG `repo:` + `*REPO` sabitleri + Gimzzy'nin Gitea'sı).

  python araclar/bekci.py                       # durum dosyasına göre yeni sürümleri raporla (ilk çalıştırma: yalnız taban)
  python araclar/bekci.py --karsilastir skuza-oss/vodka v0.5.1 v0.5.2   # iki sürümü elle karşılaştır, raporu yaz
Ortam: BEKCI_DURUM (durum dosyası, varsayılan bekci_durum.json), BEKCI_WEBHOOK (yoksa rapor yalnız ekrana yazılır).
GitHub'a `gh` ile gidilir (Actions'ta GH_TOKEN); Gitea'ya doğrudan.
"""
import datetime
import io
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import urllib.request
import zipfile

KOK = pathlib.Path(__file__).resolve().parent.parent
GITEA = {"gimzzy/GimzzyLarp": "https://git.gtahub.st"}
AD = {  # raporda okunur ad
    "larpcity/larp": "larp", "skuza-oss/vodka": "VODKA", "RicerBoy/DropItLikeItsHot": "larp-dilih",
    "SASKOMANDO/SAS-CNF-LARP-LAUNCHER": "SAS-CNF", "gimzzy/GimzzyLarp": "Gimzzy", "lordon1a/rampa-surumler": "Rampa",
}
ATLA = {"lordon1a/rampa-surumler"}  # kendimiz
EN_BUYUK = 1_500_000_000  # bundan büyük dosya indirilmez (yalnız adı ve boyu karşılaştırılır)
LARP_RE = re.compile(rb"LARP_[A-Z0-9_]+")


def larp_bul(b):
    """exe/dll'deki LARP_* adları. Rust metinleri ayraçsız dizer ("LARP_VSYNCLARP_WEATHER_FIX"): "LARP_"den bölünür."""
    s = set()
    for m in LARP_RE.findall(b):
        for parca in m.decode().split("LARP_")[1:]:
            if len(parca) >= 2:
                s.add("LARP_" + parca)
    return s


def temizle(anahtarlar):
    """Yapışık metin artığını at: başka bir adın sonuna 1-4 harf eklenmiş hali (LARP_CACHE_DIR3M → LARP_CACHE_DIR) ve
    MSVC'nin kısa metni 8 baytlık parçalarla koda gömmesinden kalan "LARP_CAR" + "H3" gibi kırıntılar."""
    a = {k for k in anahtarlar if not re.fullmatch(r"(.{8}|.{16}|.{24})[HLI].{0,3}", k) and "__" not in k}
    return {k for k in a if not any(k != b and k.startswith(b) and len(k) - len(b) <= 4 and not k[len(b)] == "_" for b in a)}


def norm(yol):
    """Karşılaştırma için sürüm numaraları silinmiş yol (Menyoo-DX12-v3.7.0-Windows-x64/… ↔ v3.6.1)."""
    return re.sub(r"\d+(?:\.\d+)*", "#", yol.lower())


ATLANAN_KANAL = {"linux", "mac", "macos", "android", "arm64", "steamdeck"}


def kanal(tag):
    """Aynı depodaki ayrı yayın kolu: v1.3.1-amd.2 → "amd", v1.3.1-linux-rc.4 → "linux", v0.5.2 / v1.3.1-rc.4 → ""."""
    k = [w for w in re.findall(r"[a-z]+", tag.lower()) if w not in {"v", "rc", "beta", "alpha", "pre", "preview", "hotfix", "final", "release", "b"}]
    return "-".join(k)


UA = "rampa-bekci"


def depolar():
    kaynak = "\n".join(p.read_text(encoding="utf-8", errors="replace") for p in (KOK / "src").glob("*.rs"))
    v = set(re.findall(r'repo:\s*"([\w.-]+/[\w.-]+)"', kaynak))
    v |= set(re.findall(r'pub const \w*REPO: &str = "([\w.-]+/[\w.-]+)"', kaynak))
    v |= set(GITEA)
    return sorted(v - ATLA, key=str.lower)


def rampa_larp_anahtarlari():
    s = set()
    for p in (KOK / "src").glob("*.rs"):
        s |= larp_bul(p.read_bytes())
    return s


def gh_json(yol):
    r = subprocess.run(["gh", "api", "-H", "Accept: application/vnd.github+json", yol], capture_output=True, text=True,
                       encoding="utf-8")
    if r.returncode != 0:
        raise RuntimeError(r.stderr.strip()[:200])
    return json.loads(r.stdout)


def url_oku(url, sinir=None):
    istek = urllib.request.Request(url, headers={"User-Agent": UA})
    with urllib.request.urlopen(istek, timeout=120) as y:
        return y.read() if sinir is None else y.read(sinir)


def surumler(repo):
    """En yeni önce, taslaksız: [{tag, tarih, govde, on, dosyalar: [{ad, boy, ozet, url}]}]"""
    if repo in GITEA:
        ham = json.loads(url_oku(f"{GITEA[repo]}/api/v1/repos/{repo}/releases?limit=10"))
    else:
        ham = gh_json(f"repos/{repo}/releases?per_page=10")
    v = []
    for s in ham:
        if s.get("draft"):
            continue
        v.append({
            "tag": s["tag_name"], "tarih": s.get("published_at") or s.get("created_at") or "",
            "govde": (s.get("body") or "").strip(), "on": bool(s.get("prerelease")),
            "dosyalar": [{"ad": a["name"], "boy": a.get("size", 0), "ozet": a.get("digest"),
                          "url": a.get("browser_download_url", "")} for a in s.get("assets", [])],
        })
    return v


def indir(repo, tag, d, hedef):
    if repo in GITEA:
        hedef.write_bytes(url_oku(d["url"]))
        return
    r = subprocess.run(["gh", "release", "download", tag, "-R", repo, "-p", d["ad"], "-O", str(hedef), "--clobber"],
                       capture_output=True, text=True)
    if r.returncode != 0:
        raise RuntimeError(r.stderr.strip()[:200])


def zip_incele(yol):
    """(dosya listesi, LARP_* anahtarları, başlatıcı exe'lerindekiler). İç içe zip'e girilmez; yalnız exe/dll taranır."""
    dosyalar, anahtar, baslatici = [], set(), set()
    with zipfile.ZipFile(yol) as z:
        for i in z.infolist():
            if i.is_dir():
                continue
            ad = i.filename.replace("\\", "/")
            dosyalar.append(ad)
            if ad.lower().endswith((".exe", ".dll", ".asi")) and i.file_size < 400_000_000:
                k = larp_bul(z.read(i))
                anahtar |= k
                if "launcher" in ad.lower().rsplit("/", 1)[-1]:
                    baslatici |= k
    return sorted(dosyalar), temizle(anahtar), temizle(baslatici)


def ozetle(repo, s):
    """Bir sürümün karşılaştırılabilir özeti: dosya adları, zip içerikleri (dosya adına göre), LARP anahtarları."""
    oz = {"tag": s["tag"], "tarih": s["tarih"], "dosyalar": {d["ad"]: d["boy"] for d in s["dosyalar"]},
          "ozetli": all(d["ozet"] for d in s["dosyalar"]) or any(d["ad"].upper().startswith("SHA256SUMS") for d in s["dosyalar"]),
          "zip": {}, "larp": [], "baslatici": [], "atlanan": []}
    anahtar, baslatici = set(), set()
    with tempfile.TemporaryDirectory() as t:
        for d in s["dosyalar"]:
            if not d["ad"].lower().endswith(".zip"):
                continue
            if d["boy"] > EN_BUYUK:
                oz["atlanan"].append(d["ad"])
                continue
            hedef = pathlib.Path(t) / "a.zip"
            try:
                indir(repo, s["tag"], d, hedef)
                liste, k, b = zip_incele(hedef)
            except Exception as e:  # bozuk zip / indirme hatası: raporda söylenir
                oz["atlanan"].append(f"{d['ad']} ({e})"[:160])
                continue
            finally:
                hedef.unlink(missing_ok=True)
            oz["zip"][d["ad"]] = liste
            anahtar |= k
            baslatici |= b
    oz["larp"] = sorted(anahtar)
    oz["baslatici"] = sorted(baslatici)
    return oz


def benzer(k, kume):
    """k kümede var mı (yapışık metin artığıyla: biri ötekinin 1-4 harf uzunu, araya "_" girmeden)."""
    if k in kume:
        return True
    for b in kume:
        kisa, uzun = (k, b) if len(k) < len(b) else (b, k)
        if uzun.startswith(kisa) and 0 < len(uzun) - len(kisa) <= 4 and uzun[len(kisa)] != "_":
            return True
    return False


def zip_eslestir(eski, yeni):
    """Sürüm numarası adında olan zip'leri eşleştir (vodka-win64.zip ↔ aynı; larp-1.3.0.zip ↔ larp-1.3.1.zip)."""
    kok = lambda a: re.sub(r"[\d.]+", "#", a.lower())
    ciftler = []
    for ya in yeni:
        ea = ya if ya in eski else next((e for e in eski if kok(e) == kok(ya)), None)
        if ea:
            ciftler.append((ea, ya))
    return ciftler


def kisalt(liste, n=8):
    liste = sorted(liste)
    return ", ".join(liste[:n]) + (f" ve {len(liste) - n} tane daha" if len(liste) > n else "")


def rapor(repo, eski, yeni, govde, bilinen):
    ad = AD.get(repo, repo.split("/")[-1])
    satir = [f"**{ad} {yeni['tag']}** çıktı ({repo}, önceki {eski['tag']})"]
    dikkat = False
    ed, yd = set(eski["dosyalar"]), set(yeni["dosyalar"])
    giden = ed - yd
    # adında sürüm numarası olan dosya değişmiş sayılmaz
    kok = lambda a: re.sub(r"[\d.]+", "#", a.lower())
    giden = {g for g in giden if kok(g) not in {kok(y) for y in yd}}
    if giden:
        dikkat = True
        satir.append(f"⚠️ Sürüm dosyası kayboldu ya da adı değişti: {kisalt(giden)} (Rampa'nın indirmesi bozulabilir)")
    gelen = {y for y in yd - ed if kok(y) not in {kok(e) for e in ed}}
    if gelen:
        satir.append(f"Yeni sürüm dosyası: {kisalt(gelen)}")
    if eski.get("ozetli") and not yeni.get("ozetli"):
        dikkat = True
        satir.append("⚠️ SHA256 özeti yok: Rampa doğrulayamadığı dosyayı indirmez")
    for ea, ya in zip_eslestir(eski["zip"], yeni["zip"]):
        e, y = set(eski["zip"][ea]), set(yeni["zip"][ya])
        en, yn = {norm(x) for x in e}, {norm(x) for x in y}
        if en == yn:
            continue
        eklenen, kalkan = {x for x in y if norm(x) not in en}, {x for x in e if norm(x) not in yn}
        parca = []
        if eklenen:
            parca.append(f"+{len(eklenen)} ({kisalt(eklenen, 6)})")
        if kalkan:
            parca.append(f"-{len(kalkan)} ({kisalt(kalkan, 6)})")
        exe_kalkti = [k for k in kalkan if k.lower().endswith(".exe")]
        if exe_kalkti:
            dikkat = True
            parca.append(f"⚠️ exe kalktı: {kisalt(exe_kalkti)}")
        satir.append(f"{ya} içi: " + " · ".join(parca))
    yeni_k = {k for k in yeni["larp"] if not benzer(k, set(eski["larp"]))}
    kalkan_k = {k for k in eski["larp"] if not benzer(k, set(yeni["larp"]))}
    # başlatıcısı olan portta (VODKA) başlatıcının verdiği yeni değişken Rampa'da yoksa Rampa da vermeli
    bas_yeni = {k for k in yeni.get("baslatici", []) if not benzer(k, set(eski.get("baslatici", [])))}
    bas_eksik = sorted(k for k in bas_yeni if k not in bilinen)
    if bas_eksik:
        dikkat = True
        satir.append(f"⚠️ Başlatıcının yeni verdiği, Rampa'nın vermediği: {kisalt(bas_eksik, 12)}")
    if bas_yeni - set(bas_eksik):
        satir.append(f"Başlatıcıya yeni gelen, Rampa'da zaten var: {kisalt(bas_yeni - set(bas_eksik), 12)}")
    oyun_yeni = sorted(yeni_k - bas_yeni)
    if oyun_yeni:
        eksik = [k for k in oyun_yeni if k not in bilinen]
        satir.append(f"Yeni ayar değişkenleri: {kisalt(oyun_yeni, 12)}"
                     + (f" (Rampa'da geçmeyen: {kisalt(eksik, 12)}; başlatıcı vermiyorsa elle ayar, bilgi için)" if eksik and yeni.get("baslatici") else
                        f" (Rampa'da geçmeyen: {kisalt(eksik, 12)})" if eksik else ""))
    if kalkan_k:
        satir.append(f"Kalkan ayar değişkenleri: {kisalt(kalkan_k, 12)}")
    if yeni["atlanan"]:
        satir.append(f"İncelenemedi: {kisalt(yeni['atlanan'], 4)}")
    ilk = next((l.strip("#*> ").strip() for l in govde.splitlines()
                if l.strip("#*> ").strip() and not l.lstrip().startswith("#")
                and l.strip("#*> ").strip().lower() not in {"what's changed", "changelog", "changes"}), "")
    if not ilk:  # yalnız başlık varsa ilk başlık
        ilk = next((l.strip("#*> ").strip() for l in govde.splitlines() if l.strip("#*> ").strip()), "")
    if ilk:
        satir.append(f"Notu: {ilk[:180]}")
    satir.insert(1, "Bakılması gereken var 👇" if dikkat else "✅ Rampa açısından sorun görünmüyor")
    return "\n".join(satir), dikkat


def gonder(metin):
    url = os.environ.get("BEKCI_WEBHOOK", "").strip()
    print(metin, end="\n\n")
    if not url:
        return
    parcalar, p = [], ""
    for blok in metin.split("\n\n"):
        if len(p) + len(blok) + 2 > 1900:
            parcalar.append(p)
            p = ""
        p += blok + "\n\n"
    if p.strip():
        parcalar.append(p)
    for parca in parcalar:
        veri = json.dumps({"content": parca[:1990], "allowed_mentions": {"parse": []}}).encode()
        istek = urllib.request.Request(url, data=veri, headers={"Content-Type": "application/json", "User-Agent": UA})
        urllib.request.urlopen(istek, timeout=30).read()


def calis():
    durum_yol = pathlib.Path(os.environ.get("BEKCI_DURUM", "bekci_durum.json"))
    durum = json.loads(durum_yol.read_text(encoding="utf-8")) if durum_yol.is_file() else {}
    ilk = not durum
    bilinen = rampa_larp_anahtarlari()
    raporlar, hatalar = [], []
    for repo in depolar():
        try:
            v = surumler(repo)
        except Exception as e:
            hatalar.append(f"{repo}: {e}")
            continue
        # her yayın kolunun (windows / amd / …) en yenisi kendi önceki sürümüyle karşılaştırılır
        kollar = {}
        for x in v:
            k = kanal(x["tag"])
            if k not in kollar and not (set(k.split("-")) & ATLANAN_KANAL):
                kollar[k] = x
        for k, s in kollar.items():
            anahtar = repo if not k else f"{repo}|{k}"
            onceki = durum.get(anahtar)
            if onceki and onceki["tag"] == s["tag"]:
                continue
            try:
                oz = ozetle(repo, s)
            except Exception as e:
                hatalar.append(f"{repo} {s['tag']}: {e}")
                continue
            if onceki:
                metin, _ = rapor(repo, onceki, oz, s["govde"], bilinen)
                raporlar.append(metin)
            durum[anahtar] = oz
        # her depodan sonra yaz: iş yarıda kesilirse yapılan kaybolmasın
        durum_yol.write_text(json.dumps(durum, ensure_ascii=False), encoding="utf-8")
    if ilk:
        gonder(f"Rampa bekçisi başladı: {len(durum)} depo izleniyor. Yeni sürüm çıkınca buraya yazacağım.")
    for r in raporlar:
        gonder(r)
    if hatalar:
        print("hatalar:\n  " + "\n  ".join(hatalar), file=sys.stderr)
    print(f"{datetime.datetime.now():%H:%M} {len(durum)} depo, {len(raporlar)} rapor, {len(hatalar)} hata")


def karsilastir(repo, eski_tag, yeni_tag):
    v = {s["tag"]: s for s in surumler(repo)}
    if eski_tag not in v or yeni_tag not in v:
        sys.exit(f"sürüm bulunamadı (son 10'da olmalı): {sorted(v)}")
    metin, _ = rapor(repo, ozetle(repo, v[eski_tag]), ozetle(repo, v[yeni_tag]), v[yeni_tag]["govde"], rampa_larp_anahtarlari())
    gonder(metin)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    a = sys.argv[1:]
    if a[:1] == ["--karsilastir"] and len(a) == 4:
        karsilastir(*a[1:])
    elif a[:1] == ["--depolar"]:
        print("\n".join(depolar()))
    elif not a:
        calis()
    else:
        print(__doc__)
        sys.exit(2)
