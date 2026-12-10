# Rampa ekran görüntüsünü görünmeyen ayrı bir Windows masaüstünde alır (10.12 Yiğit: "arkaplanda al, ekranıma çıkarma").
# Rampa "rampa_gizli" masaüstünde açılır, RAMPA_TEST_KARE ile kendi penceresini çizip BMP'ye yazar ve kapanır;
# kullanıcının ekranında hiçbir şey görünmez, odak alınmaz. Ortam değişkenleri (RAMPA_AYAR_DIR, RAMPA_TEST_SAYFA…) geçer.
# Kullanım: powershell -File araclar\gizli_ekran.ps1 -Cikti target\x.png [-Bekle 10] [-Exe yol]
param([string]$Cikti = 'target\gizli.png', [double]$Bekle = 10, [string]$Exe = '')
$ErrorActionPreference = 'Stop'
$kok = Split-Path -Parent $PSScriptRoot
# en yeni derleme: günlük denemede hızlı profil (target\hizli), yayında release
if (-not $Exe) { $Exe = @('target\hizli\rampa.exe', 'target\release\rampa.exe') | ForEach-Object { Join-Path $kok $_ } | Where-Object { Test-Path $_ } | Sort-Object { (Get-Item $_).LastWriteTime } -Descending | Select-Object -First 1 }
if (-not [IO.Path]::IsPathRooted($Cikti)) { $Cikti = Join-Path $kok $Cikti }
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class GM {
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] public struct SI {
    public int cb; public string r; public string desk; public string title; public int x, y, xs, ys, xc, yc, fill, flags;
    public short show, r2; public IntPtr r3, i, o, e; }
  [StructLayout(LayoutKind.Sequential)] public struct PI { public IntPtr hP, hT; public int pid, tid; }
  [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
  public static extern IntPtr CreateDesktop(string n, IntPtr d, IntPtr m, int f, uint a, IntPtr s);
  [DllImport("user32.dll")] public static extern bool CloseDesktop(IntPtr h);
  [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
  public static extern bool CreateProcess(string app, string cmd, IntPtr pa, IntPtr ta, bool inh, uint fl, IntPtr env, string cwd, ref SI si, out PI pi);
  [DllImport("kernel32.dll")] public static extern uint WaitForSingleObject(IntPtr h, uint ms);
  [DllImport("kernel32.dll")] public static extern bool TerminateProcess(IntPtr h, uint c);
  [DllImport("kernel32.dll")] public static extern bool CloseHandle(IntPtr h);
}
'@
$bmp = [IO.Path]::ChangeExtension($Cikti, '.bmp')
Remove-Item $bmp, "$bmp.hata.txt" -ErrorAction SilentlyContinue
$env:RAMPA_TEST_KARE = "$bmp;$Bekle"
$masa = [GM]::CreateDesktop('rampa_gizli', [IntPtr]::Zero, [IntPtr]::Zero, 0, 0x10000000, [IntPtr]::Zero)
if ($masa -eq [IntPtr]::Zero) { throw "masaüstü açılamadı: $([Runtime.InteropServices.Marshal]::GetLastWin32Error())" }
try {
    $si = New-Object GM+SI; $si.cb = [Runtime.InteropServices.Marshal]::SizeOf($si); $si.desk = 'rampa_gizli'
    $pi = New-Object GM+PI
    if (-not [GM]::CreateProcess($Exe, "`"$Exe`"", [IntPtr]::Zero, [IntPtr]::Zero, $false, 0, [IntPtr]::Zero, (Split-Path $Exe), [ref]$si, [ref]$pi)) {
        throw "Rampa başlamadı: $([Runtime.InteropServices.Marshal]::GetLastWin32Error())" }
    if ([GM]::WaitForSingleObject($pi.hP, [uint32](($Bekle + 30) * 1000)) -ne 0) { [GM]::TerminateProcess($pi.hP, 1) | Out-Null; Write-Host 'zaman aşımı' }
    [GM]::CloseHandle($pi.hP) | Out-Null; [GM]::CloseHandle($pi.hT) | Out-Null
} finally { [GM]::CloseDesktop($masa) | Out-Null; Remove-Item Env:RAMPA_TEST_KARE }
if (Test-Path "$bmp.hata.txt") { throw "çizim hatası: $(Get-Content "$bmp.hata.txt")" }
if (-not (Test-Path $bmp)) { throw 'görüntü yazılmadı' }
$im = [Drawing.Image]::FromFile($bmp); $im.Save($Cikti, [Drawing.Imaging.ImageFormat]::Png); $w = $im.Width; $h = $im.Height; $im.Dispose()
Remove-Item $bmp
Write-Host "tamam ${w}x${h} $Cikti"
