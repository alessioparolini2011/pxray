[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$ErrorActionPreference = 'Stop'
$installDir = "$HOME\.local\bin"
if (!(Test-Path $installDir)) { New-Item -ItemType Directory -Force -Path $installDir | Out-Null }

Write-Host "Downloading xray..." -ForegroundColor Cyan
$url = "https://github.com/alessioparolini2011/pxray/releases/latest/download/xray.exe"
Invoke-WebRequest -Uri $url -OutFile "$installDir\xray.exe"

$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($userPath -notlike "*$installDir*") {
    [Environment]::SetEnvironmentVariable("Path", "$userPath;$installDir", "User")
    Write-Host "Added $installDir to your PATH." -ForegroundColor Green
}

Write-Host "Installation complete! Restart your terminal and type 'xray --help'." -ForegroundColor Green
