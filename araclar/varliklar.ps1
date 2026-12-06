# Rampa görsel varlıkları: html -> png (Edge headless). Önce: python -I araclar\varliklar.py
$e = 'C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe'
$img = Join-Path (Split-Path -Parent $PSScriptRoot) 'ui\img'
$ud = "$env:TEMP\edge-rampa"
$isler = @(
    @{ ad = 'sahne'; boy = '1280,800'; seffaf = $false },
    @{ ad = 'baslik_hazir'; boy = '620,240'; seffaf = $true },
    @{ ad = 'baslik_neredeyse'; boy = '620,240'; seffaf = $true },
    @{ ad = 'baslik_kurulum'; boy = '620,240'; seffaf = $true },
    @{ ad = 'baslik_hazir_en'; boy = '620,240'; seffaf = $true },
    @{ ad = 'baslik_neredeyse_en'; boy = '620,240'; seffaf = $true },
    @{ ad = 'baslik_kurulum_en'; boy = '620,240'; seffaf = $true }
)
foreach ($i in $isler) {
    $a = @('--headless=new', '--disable-gpu', '--hide-scrollbars', '--force-device-scale-factor=1',
        "--window-size=$($i.boy)", "--user-data-dir=$ud", "--screenshot=$img\$($i.ad).png")
    if ($i.seffaf) { $a += '--default-background-color=00000000' }
    $u = 'file:///' + ($img -replace '\\', '/') + "/$($i.ad).html"
    Start-Process -FilePath $e -ArgumentList ($a + $u) -Wait
    Write-Host "$($i.ad).png $((Get-Item "$img\$($i.ad).png").Length) B"
}
