# Collect only process and class names on disposable desktops. Do not
# activate the shell or record another application's text or pixels.
$ErrorActionPreference = 'Stop'
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or $env:RUNNER_OS -ne 'Windows') {
    throw 'Disposable Windows desktop required'
}
Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class DesktopOwner {
    [DllImport("user32")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32")] public static extern IntPtr WindowFromPoint(System.Drawing.Point point);
    [DllImport("user32")] public static extern IntPtr GetAncestor(IntPtr hwnd, uint flag);
    [DllImport("user32")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint id);
    [DllImport("user32", CharSet=CharSet.Unicode)]
    public static extern int GetClassName(IntPtr hwnd, StringBuilder text, int count);
}
'@ -ReferencedAssemblies System.Drawing
function Show-Owner([string]$source, [IntPtr]$handle) {
    if ($handle -eq [IntPtr]::Zero) { Write-Host "$source unavailable"; return }
    $className = [Text.StringBuilder]::new(128)
    $null = [DesktopOwner]::GetClassName($handle, $className, $className.Capacity)
    [uint32]$owner = 0
    $null = [DesktopOwner]::GetWindowThreadProcessId($handle, [ref]$owner)
    $process = Get-Process -Id $owner -ErrorAction SilentlyContinue
    Write-Host "$source owner $($process.ProcessName) class $className"
}
$area = [Windows.Forms.Screen]::PrimaryScreen.WorkingArea
Write-Host "Working area $area"
Show-Owner 'Foreground' ([DesktopOwner]::GetForegroundWindow())
foreach ($y in 1,5,9) {
    foreach ($x in 1,5,9) {
        $point = [Drawing.Point]::new(($area.Left + $area.Width * $x / 10), ($area.Top + $area.Height * $y / 10))
        Show-Owner "$point" ([DesktopOwner]::GetAncestor([DesktopOwner]::WindowFromPoint($point),2))
    }
}
Get-Process ctfmon,TextInputHost,imebroker,imjp*,Microsoft.IME.JP*,InputApp -ErrorAction SilentlyContinue |
    Format-Table ProcessName,SessionId,StartTime
Get-WinEvent -FilterHashtable @{LogName='Application'; Id=1000,1001,1002; StartTime=(Get-Date).AddMinutes(-20)} -ErrorAction SilentlyContinue |
    Where-Object { $_.Message -match 'imebroker|imjp|TextInputHost|ctfmon' } |
    Select-Object -First 12 TimeCreated,Id,ProviderName,@{n='Component';e={if ($_.Message -match 'imebroker|imjp|TextInputHost|ctfmon') {$Matches[0]}}} | Format-Table
