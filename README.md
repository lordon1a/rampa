# Rampa

larp için Türkçe başlatıcı: sistem kontrolü, hazır grafik ayarları, klavye/fare, oturum raporu, güncellemeler.

**Oyun ya da larp dosyası içermez.** larp'ı resmi GitHub sürümünden sen indirirsin (ya da Rampa senin
onayınla indirir ve doğrular); oyun dosyaları senin bilgisayarında kalır.

Durum: v0.2.0, yayınlanmadı. Plan: [PLAN.md](PLAN.md), durum: [STATUS.md](STATUS.md).

## Neler var
- **Oyna:** larp'ı kendi başlatıcısıyla açar; eksik larp ya da oyun klasörünü adım adım seçtirir, istenirse
  larp'ı resmi GitHub sürümünden indirip kurar. Oyun öncesi RAM azsa arka plan programlarını kapatmayı sorar.
- **Grafik:** bilgisayarı 6 seviyede notlar (Patates, Zayıf, Orta, İyi, Güçlü, Canavar) ve nedenini yazar;
  5 hazır ayar, her birinde yaklaşık fps. Tüm larp ayarları uygulamadan değişir, birbirine bağlı ayarlar
  (kare üretimi ile ölçekleyici gibi) kendiliğinden uyumlu tutulur.
- **Tuşlar:** klavye + fare varsayılan; oyunda klavye tuş resimleri, 1:1 fare kamerası, tuş atama.
- **Sistem:** tek tık optimize (güç modu, NVIDIA shader belleği 1024 MB, hazır ayar), RAM yiyenler, güncellemeler.
- **Rapor:** her oturum bir satır; donmaların nedeni (shader, RAM, kart belleği, işlemci, disk), hata paketi.
- **Türkçe:** topluluk yamasını kurar, günceller, kaldırır. **Yardım:** sık sorular, her biri senin
  bilgisayarına bakarak. **Başka port:** istenen exe yalnız başlatılır.
- Arayüz Türkçe ve İngilizce.

## Derleme

```powershell
cargo build --release
```

Görsel varlıkları yeniden üretmek için (Python + Edge):

```powershell
python -I araclar\varliklar.py; powershell -File araclar\varliklar.ps1
```
