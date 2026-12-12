# Sets one of the two system values the probe reads, on a Windows runner. Called by run.sh:
#
#   windows-set.ps1 scheme   a|b     a = dark (apps and system), b = light
#   windows-set.ps1 contrast a|b     a = High Contrast off,      b = High Contrast on ("High Contrast Black")
#
# Exits non-zero, with the reason on standard error, when the setting cannot be set: run.sh prints that and the cell is NOT-SETTABLE.
# Nothing here is a promise that the setting takes effect on the runner; the probe's own reading says whether it did.
param(
  [Parameter(Mandatory = $true)][ValidateSet('scheme', 'contrast')][string]$Setting,
  [Parameter(Mandatory = $true)][ValidateSet('a', 'b')][string]$Value
)
$ErrorActionPreference = 'Stop'

Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
[StructLayout(LayoutKind.Sequential)]
public struct HIGHCONTRASTW { public uint cbSize; public uint dwFlags; public IntPtr lpszDefaultScheme; }
public static class SnoraProbeNative {
  [DllImport("user32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
  public static extern IntPtr SendMessageTimeoutW(IntPtr hWnd, uint msg, UIntPtr wParam, string lParam, uint flags, uint timeout, out UIntPtr result);
  [DllImport("user32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
  public static extern bool SystemParametersInfoW(uint action, uint param, ref HIGHCONTRASTW hc, uint winIni);
}
"@

if ($Setting -eq 'scheme') {
  $light = if ($Value -eq 'a') { 0 } else { 1 }
  $key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'
  if (-not (Test-Path $key)) { New-Item -Path $key -Force | Out-Null }
  Set-ItemProperty -Path $key -Name AppsUseLightTheme -Value $light -Type DWord
  Set-ItemProperty -Path $key -Name SystemUsesLightTheme -Value $light -Type DWord
  # A registry write is not heard by anything. This is what the Settings app broadcasts after it writes.
  $result = [UIntPtr]::Zero
  [void][SnoraProbeNative]::SendMessageTimeoutW([IntPtr]0xffff, 0x001A, [UIntPtr]::Zero, 'ImmersiveColorSet', 2, 5000, [ref]$result)
  Write-Host "AppsUseLightTheme=$light, broadcast WM_SETTINGCHANGE ImmersiveColorSet"
} else {
  # SPI_SETHIGHCONTRAST = 0x43; HCF_HIGHCONTRASTON = 1; SPIF_UPDATEINIFILE | SPIF_SENDCHANGE = 3 (Windows broadcasts the change itself).
  $hc = New-Object HIGHCONTRASTW
  $hc.cbSize = [Runtime.InteropServices.Marshal]::SizeOf([type][HIGHCONTRASTW])
  $name = [Runtime.InteropServices.Marshal]::StringToHGlobalUni('High Contrast Black')
  $hc.lpszDefaultScheme = $name
  $hc.dwFlags = if ($Value -eq 'b') { 1 } else { 0 }
  $ok = [SnoraProbeNative]::SystemParametersInfoW(0x43, $hc.cbSize, [ref]$hc, 3)
  [Runtime.InteropServices.Marshal]::FreeHGlobal($name)
  if (-not $ok) {
    $err = [Runtime.InteropServices.Marshal]::GetLastWin32Error()
    [Console]::Error.WriteLine("SystemParametersInfo(SPI_SETHIGHCONTRAST) failed, Win32 error $err")
    exit 1
  }
  Write-Host "SPI_SETHIGHCONTRAST flags=$($hc.dwFlags)"
}
