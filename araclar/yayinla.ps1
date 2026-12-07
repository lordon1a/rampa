# Rampa sürümü yayınlar: derle, test et, imzala, GitHub'a taslak sürüm olarak yükle.
# Kullanım: powershell -File araclar\yayinla.ps1 [-Taslak:$false]
# Sürüm Cargo.toml'daki "version"dan alınır (etiket v<sürüm>). Gizli anahtar C:\CLLL\.gizli\rampa_imza.key;
# betik onu yalnız rampa-imza'ya okutur, hiçbir yere yazdırmaz.
param([bool]$Taslak = $true)
$ErrorActionPreference = 'Stop'
$kok = Split-Path -Parent $PSScriptRoot
Set-Location $kok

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

$notlar = "Rampa $etiket. Oyun dosyası içermez. Rampa kendini bu sayfadan günceller (imzalı)."
$arg = @('release', 'create', $etiket, '-R', 'lordon1a/rampa-surumler', (Join-Path $cikti 'rampa.exe'), (Join-Path $cikti 'rampa.exe.sig'),
         '--title', "Rampa $etiket", '--notes', $notlar)
if ($Taslak) { $arg += '--draft' }
gh @arg
if ($LASTEXITCODE -ne 0) { throw 'gh release create olmadı' }
Write-Host "tamam: $etiket"
