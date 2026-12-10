# Rampa kaynak izcisi (zamanlanmış görev, 3 saatte bir). Yayındaki rampa.exe --denetle ile her portun ve mod
# kartının kaynağını sınar. Sorun yoksa sessiz. Yeni bir sorun varsa Discord'a (oyun) yazar ve sorunu düzeltecek bir
# Claude oturumunu başsız başlatır (görev: araclar\izci-gorev.md). Aynı sorun için ikinci kez bildirmez/başlatmaz.
# Elle: powershell -NoProfile -ExecutionPolicy Bypass -File araclar\izci.ps1 [-Kuru]   (-Kuru: Claude başlatma)
param([switch]$Kuru)
$ErrorActionPreference = 'Continue'
$kok = Split-Path -Parent $PSScriptRoot
$klasor = Join-Path $env:LOCALAPPDATA 'Rampa\denetim'
New-Item -ItemType Directory -Force $klasor | Out-Null
$rapor = Join-Path $klasor 'rapor.json'
$log = Join-Path $klasor 'izci.log'
$imzaYolu = Join-Path $klasor 'son-sorun.txt'
$python = 'C:\Users\lordo\AppData\Local\Programs\Python\Python311\python.exe'
$notify = 'C:\CLLL\tools\notify.py'
function Yaz([string]$m) { Add-Content -Path $log -Value ("{0} {1}" -f (Get-Date -Format s), $m) -Encoding UTF8 }

# yayındaki (imzalı) exe; yoksa son derleme
$exe = Join-Path $kok 'target\yayin\rampa.exe'
if (-not (Test-Path $exe)) { $exe = Join-Path $kok 'target\release\rampa.exe' }
Remove-Item $rapor -ErrorAction SilentlyContinue
$p = Start-Process -FilePath $exe -ArgumentList @('--denetle', ('"{0}"' -f $rapor)) -Wait -PassThru -WindowStyle Hidden
$kod = $p.ExitCode

$sorunlar = @()
if (Test-Path $rapor) {
    $r = Get-Content $rapor -Raw -Encoding UTF8 | ConvertFrom-Json
    $sorunlar = @($r.satirlar | Where-Object { $_.durum -eq 'sorun' })
} else {
    $sorunlar = @([pscustomobject]@{ ad = 'denetçi'; son_surum = ''; not = "rampa.exe --denetle rapor yazmadı (çıkış $kod)" })
}
Yaz ("çıkış={0} sorun={1}" -f $kod, $sorunlar.Count)

if ($sorunlar.Count -eq 0) {
    Remove-Item $imzaYolu -ErrorAction SilentlyContinue
    exit 0
}

# aynı sorun kümesi için tekrar bildirme / oturum açma
$imza = ($sorunlar | ForEach-Object { "{0}|{1}|{2}" -f $_.ad, $_.son_surum, $_.not }) -join "`n"
$onceki = if (Test-Path $imzaYolu) { Get-Content $imzaYolu -Raw -Encoding UTF8 } else { '' }
if ($onceki.Trim() -eq $imza.Trim()) { Yaz 'aynı sorunlar, bildirilmedi'; exit 0 }
Set-Content -Path $imzaYolu -Value $imza -Encoding UTF8

$ozet = ($sorunlar | Select-Object -First 3 | ForEach-Object { "- {0} {1}: {2}" -f $_.ad, $_.son_surum, $_.not }) -join "`n"
$son = if ($Kuru) { 'Kuru çalıştırma: düzeltme oturumu başlatılmadı.' } else { 'Düzeltme oturumu başladı; bitince buraya yazar.' }
& $python $notify oyun ("Rampa izcisi: {0} kaynak sorunu.`n{1}`n{2}" -f $sorunlar.Count, $ozet, $son) | Out-Null

if ($Kuru) { exit 1 }

# başsız Claude: yalnız Rampa klasöründe, dar araç izniyle (derleme, git, gh, yayın betiği, bildirim)
$gorev = Get-Content (Join-Path $PSScriptRoot 'izci-gorev.md') -Raw -Encoding UTF8
$gorev = $gorev.Replace('{RAPOR}', $rapor)
$cikti = Join-Path $klasor ("oturum-{0}.log" -f (Get-Date -Format 'yyyyMMdd-HHmm'))
$izinler = @(
    'Read', 'Edit', 'Write', 'Grep', 'Glob',
    'Bash(cargo *)', 'Bash(git *)', 'Bash(gh *)', 'Bash(curl *)',
    'Bash(python araclar/ceviri.py *)', "Bash($python *notify.py*)",
    'Bash(powershell -NoProfile -ExecutionPolicy Bypass -File araclar/yayinla.ps1 -Yayinla*)'
)
# PS 5.1 boruya ASCII yazar: Türkçe görev metni bozulmasın
$OutputEncoding = New-Object Text.UTF8Encoding $false
Push-Location $kok
try {
    $gorev | & claude -p --permission-mode acceptEdits --allowedTools $izinler *> $cikti
    Yaz ("düzeltme oturumu bitti (çıkış {0}), kayıt {1}" -f $LASTEXITCODE, $cikti)
} finally { Pop-Location }
