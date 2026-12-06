# Rampa penceresinin ekran görüntüsü (PrintWindow; pencere başka pencerenin altında olsa da çalışır).
# Kullanım: powershell -File araclar\ekran.ps1 -Cikti ekran.png [-Bekle 3]
param([string]$Cikti = 'ekran.png', [int]$Bekle = 3, [string]$Exe = '', [string]$Kareler = '', [int]$Surec = 0)
$ErrorActionPreference = 'Stop'
$kok = Split-Path -Parent $PSScriptRoot
if (-not $Exe) { $Exe = Join-Path $kok 'target\release\rampa.exe' }
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class W {
  [StructLayout(LayoutKind.Sequential)] public struct R { public int L, T, Ri, B; }
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
}
'@
[W]::SetProcessDPIAware() | Out-Null
# -Surec: açık bir Rampa'ya bağlan, sonunda kapatma
if ($Surec) { $p = Get-Process -Id $Surec } else { $p = Start-Process -FilePath $Exe -PassThru }
$sw = [Diagnostics.Stopwatch]::StartNew()
function Al-Kare([string]$yol) {
    $p.Refresh(); $h = $p.MainWindowHandle
    if ($h -eq [IntPtr]::Zero) { return }
    $r = New-Object W+R; [W]::GetWindowRect($h, [ref]$r) | Out-Null
    $bmp = New-Object System.Drawing.Bitmap ($r.Ri - $r.L), ($r.B - $r.T)
    $g = [System.Drawing.Graphics]::FromImage($bmp); $dc = $g.GetHdc()
    [W]::PrintWindow($h, $dc, 2) | Out-Null
    $g.ReleaseHdc($dc); $g.Dispose(); $bmp.Save($yol, [System.Drawing.Imaging.ImageFormat]::Png); $bmp.Dispose()
}
# animasyon kareleri: açılıştan itibaren verilen saniyelerde
foreach ($t in ($Kareler -split ',' | Where-Object { $_ } | ForEach-Object { [double]::Parse($_, [Globalization.CultureInfo]::InvariantCulture) })) {
    while ($sw.Elapsed.TotalSeconds -lt $t) { Start-Sleep -Milliseconds 15 }
    Al-Kare (Join-Path $kok ("kare_{0:000}.png" -f [int]($t * 100)))
}
while ($sw.Elapsed.TotalSeconds -lt $Bekle) { Start-Sleep -Milliseconds 50 }
$p.Refresh()
$h = $p.MainWindowHandle
if ($h -eq [IntPtr]::Zero) { throw 'pencere bulunamadı' }
$r = New-Object W+R
[W]::GetWindowRect($h, [ref]$r) | Out-Null
$w = $r.Ri - $r.L; $y = $r.B - $r.T
$bmp = New-Object System.Drawing.Bitmap $w, $y
$g = [System.Drawing.Graphics]::FromImage($bmp)
$dc = $g.GetHdc()
[W]::PrintWindow($h, $dc, 2) | Out-Null   # 2 = PW_RENDERFULLCONTENT
$g.ReleaseHdc($dc); $g.Dispose()
$bmp.Save((Join-Path $kok $Cikti), [System.Drawing.Imaging.ImageFormat]::Png)
$bmp.Dispose()
$p.Refresh()
$ozel = [math]::Round($p.PrivateMemorySize64 / 1MB, 1)
Write-Host "pencere ${w}x${y}, özel bellek $ozel MB"
if (-not $Surec) { Stop-Process -Id $p.Id }
