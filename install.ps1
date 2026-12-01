[Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
$ErrorActionPreference = 'Stop'

$installDir = "$HOME\.local\bin"
if (!(Test-Path $installDir)) { New-Item -ItemType Directory -Force -Path $installDir | Out-Null }

Write-Host "Downloading xray..." -ForegroundColor Cyan
$url = "https://github.com/alessioparolini2011/pxray/releases/latest/download/xray.exe"
$dest = "$installDir\xray.exe"

if (Get-Command curl.exe -ErrorAction SilentlyContinue) {
    curl.exe -L -o $dest $url
    if ($LASTEXITCODE -ne 0) { throw "Download fallito con curl.exe" }
} else {
    Invoke-WebRequest -Uri $url -OutFile $dest -UseBasicParsing -UserAgent "pxray-installer"
}

if (!(Test-Path $dest) -or (Get-Item $dest).Length -eq 0) {
    throw "Download fallito: file mancante o vuoto"
}

$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($userPath -notlike "*$installDir*") {
    $newPath = if ([string]::IsNullOrEmpty($userPath)) { $installDir } else { "$userPath;$installDir" }
    [Environment]::SetEnvironmentVariable("Path", $newPath, "User")
    Write-Host "Added $installDir to your PATH." -ForegroundColor Green
}

Write-Host "Installation complete! Restart your terminal and type 'xray --help'." -ForegroundColor Green
