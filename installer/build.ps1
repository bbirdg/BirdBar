# Makes the setup from a program that is already built, with birdbar-sensors.exe next to it.
param([string]$Exe = '..\target\release\birdbar.exe')
$iscc = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe", "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe" | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) {
    choco install innosetup -y --no-progress
    $iscc = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
}
& $iscc /Qp "/DExe=$Exe" "$PSScriptRoot\birdbar.iss"
exit $LASTEXITCODE
