# clobak installer - Windows PowerShell
# irm https://raw.githubusercontent.com/rootmykel/clobak/main/install.ps1 | iex
$ErrorActionPreference = 'Stop'
$Version = $env:CLOBAK_VERSION; if (-not $Version) { $Version = '0.1.0' }
$Arch = if ([Environment]::Is64BitProcess) { 'x86_64' } else { 'aarch64' }
$Url = "https://github.com/rootmykel/clobak/releases/download/v$Version/clobak-$Arch-pc-windows-msvc.zip"
$Dest = "$env:LOCALAPPDATA\clobak"
New-Item -ItemType Directory -Force -Path $Dest | Out-Null
$Zip = "$env:TEMP\clobak.zip"
Invoke-WebRequest -Uri $Url -OutFile $Zip
Expand-Archive -Path $Zip -DestinationPath $Dest -Force
Write-Host "clobak installed to $Dest"
Write-Host "Add to PATH or run: $Dest\clobak.exe login"
