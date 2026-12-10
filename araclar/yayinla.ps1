# Rampa sürümü yayınlar: derle, test et, imzala, GitHub'a taslak sürüm olarak yükle.
# Kullanım: powershell -File araclar\yayinla.ps1 [-Taslak:$false]
# Sürüm Cargo.toml'daki "version"dan alınır (etiket v<sürüm>). Gizli anahtar C:\CLLL\.gizli\rampa_imza.key;
# betik onu yalnız rampa-imza'ya okutur, hiçbir yere yazdırmaz.
# -Yayinla: -File ile de çalışır (-Taslak:$false -File altında bool geçmiyor)
param([bool]$Taslak = $true, [switch]$Yayinla)
if ($Yayinla) { $Taslak = $false }
$ErrorActionPreference = 'Stop'
$kok = Split-Path -Parent $PSScriptRoot
Set-Location $kok

# Kaynak kod sürümle aynı olsun (09.12 Yiğit): kaydedilmemiş değişiklikle yayın yapılmaz
if (git status --porcelain) { throw 'kaydedilmemiş değişiklik var: önce commit et (kaynak kodu exe ile aynı olmalı)' }

$surum = (Select-String -Path Cargo.toml -Pattern '^version = "([^"]+)"').Matches[0].Groups[1].Value
$etiket = "v$surum"
Write-Host "Rampa $etiket"

cargo test --profile hizli
if ($LASTEXITCODE -ne 0) { throw 'testler geçmedi' }
cargo build --release --bins
if ($LASTEXITCODE -ne 0) { throw 'derleme olmadı' }

$cikti = Join-Path $kok 'target\yayin'
New-Item -ItemType Directory -Force $cikti | Out-Null
Copy-Item target\release\rampa.exe (Join-Path $cikti 'rampa.exe') -Force
& target\release\rampa-imza.exe imzala (Join-Path $cikti 'rampa.exe')
if ($LASTEXITCODE -ne 0) { throw 'imzalanamadı' }

# kaynak kod: lordon1a/rampa'ya gönderilir, etiketlenir; sürüm sayfasına zip olarak da eklenir
if (-not (git tag --list $etiket)) { git tag $etiket; if ($LASTEXITCODE -ne 0) { throw 'etiket konamadı' } }
git push origin HEAD:main
if ($LASTEXITCODE -ne 0) { throw 'kaynak kod gönderilemedi' }
git push origin $etiket
if ($LASTEXITCODE -ne 0) { throw 'etiket gönderilemedi' }
$kaynak = Join-Path $cikti "rampa-kaynak-$etiket.zip"
git archive --format=zip --prefix="rampa-$surum/" -o $kaynak $etiket
if ($LASTEXITCODE -ne 0) { throw 'kaynak zip olmadı' }

# Sürüm notu İngilizce (sürüm sayfası herkese açık). duyuru/notes_<etiket>.md varsa başa eklenir.
$degisiklik = Join-Path $kok "duyuru/notes_$etiket.md"
$ust = if (Test-Path $degisiklik) { (Get-Content $degisiklik -Raw -Encoding UTF8).Trim() + "`n`n" } else { '' }
$notlar = $ust + "Rampa $etiket. Contains no game files. Rampa updates itself from this page (signed).`n`nSource code: https://github.com/lordon1a/rampa/tree/$etiket (rampa-kaynak-$etiket.zip)"
# not dosyadan: PS 5.1 notun içindeki çift tırnağı argümanı bölerek gh'a geçiriyordu (09.12)
$notDosya = Join-Path $cikti "notlar-$etiket.md"
[IO.File]::WriteAllText($notDosya, $notlar, (New-Object Text.UTF8Encoding $false))
$arg = @('release', 'create', $etiket, '-R', 'lordon1a/rampa-surumler', (Join-Path $cikti 'rampa.exe'), (Join-Path $cikti 'rampa.exe.sig'), $kaynak,
         '--title', "Rampa $etiket", '--notes-file', $notDosya)
if ($Taslak) { $arg += '--draft' }
gh @arg
if ($LASTEXITCODE -ne 0) { throw 'gh release create olmadı' }
Write-Host "tamam: $etiket"
