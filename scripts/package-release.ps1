$ErrorActionPreference = 'Stop'

$project = Split-Path -Parent $PSScriptRoot
Set-Location $project

cargo fmt --check
cargo check --locked
cargo build --locked --release

$dist = Join-Path $project 'dist\PDF-Studio-0.1.0-Windows-x64'
Remove-Item $dist -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $dist | Out-Null
New-Item -ItemType Directory -Force (Join-Path $dist 'licenses') | Out-Null
New-Item -ItemType Directory -Force (Join-Path $dist 'fonts') | Out-Null
New-Item -ItemType Directory -Force (Join-Path $dist 'assets') | Out-Null

Copy-Item 'target\release\pdf-studio.exe' $dist
Copy-Item 'assets\bin\pdfium.dll' $dist
Copy-Item 'assets\LICENSE' (Join-Path $dist 'licenses\PDFium-LICENSE.txt')
Copy-Item 'assets\licenses\pdfium.txt' (Join-Path $dist 'licenses\PDFium.txt')
Copy-Item 'assets\licenses\*' (Join-Path $dist 'licenses') -Recurse -Force
Copy-Item 'assets\fonts\*' (Join-Path $dist 'fonts') -Recurse -Force
Copy-Item 'assets\ui\logo.svg','assets\ui\logo.png','assets\ui\logo.ico' (Join-Path $dist 'assets')
Copy-Item 'README.md','RELEASE_NOTES.md' $dist

$shaExe = (Get-FileHash (Join-Path $dist 'pdf-studio.exe') -Algorithm SHA256).Hash
$shaDll = (Get-FileHash (Join-Path $dist 'pdfium.dll') -Algorithm SHA256).Hash
@{
    package = 'PDF-Studio-0.1.0-Windows-x64'
    executable = 'pdf-studio.exe'
    executable_sha256 = $shaExe
    pdfium_sha256 = $shaDll
} | ConvertTo-Json -Depth 3 | Set-Content -Encoding UTF8 (Join-Path $dist 'SHA256.json')

$zip = Join-Path $project 'dist\PDF-Studio-0.1.0-Windows-x64.zip'
Remove-Item $zip -Force -ErrorAction SilentlyContinue
Compress-Archive -Path $dist -DestinationPath $zip

(Get-FileHash $zip -Algorithm SHA256).Hash | Set-Content -Encoding ASCII (Join-Path $project 'dist\PDF-Studio-0.1.0-Windows-x64.zip.sha256')
Write-Output $zip
