# Rampa

larp için Türkçe başlatıcı: sistem kontrolü, hazır grafik ayarları, klavye/fare, oturum raporu, güncellemeler.

**Oyun ya da larp dosyası içermez.** larp'ı resmi GitHub sürümünden sen indirirsin (ya da Rampa senin
onayınla indirir ve doğrular); oyun dosyaları senin bilgisayarında kalır.

Durum: geliştiriliyor, yayınlanmadı. Plan: [PLAN.md](PLAN.md).

## Derleme

```powershell
cargo build --release
```

Görsel varlıkları yeniden üretmek için (Python + Edge):

```powershell
python -I araclar\varliklar.py; powershell -File araclar\varliklar.ps1
```
