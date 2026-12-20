# Instalador da Universal Magical (.um) para Windows 🩷
#
#   powershell -ExecutionPolicy Bypass -File .\install.ps1
#   powershell -ExecutionPolicy Bypass -File .\install.ps1 -Desinstalar
param([switch]$Desinstalar)

$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot

$PastaUm = Join-Path $HOME ".um"
$PastaBin = Join-Path $PastaUm "bin"
$PastaLibs = Join-Path $PastaBin "bibliotecas"

if ($Desinstalar) {
    if (Test-Path $PastaUm) { Remove-Item -Recurse -Force $PastaUm }
    Write-Host "Pronto, tirei a Universal Magical daqui. Tchau! 🩷"
    Write-Host "(Se quiser, tira $PastaBin do PATH nas configuracoes do Windows.)"
    exit 0
}

Write-Host "Instalando a Universal Magical (.um) 🩷"

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    $CargoHome = Join-Path $HOME ".cargo\bin"
    if (Test-Path (Join-Path $CargoHome "cargo.exe")) {
        $env:PATH = "$CargoHome;$env:PATH"
    } else {
        Write-Host "Ops! A UM e feita em Rust e precisa do cargo pra compilar."
        Write-Host "Instala o Rust em https://rustup.rs e roda esse instalador de novo."
        exit 1
    }
}

Write-Host "Compilando (isso pode demorar um pouquinho na primeira vez)..."
cargo build --release
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

New-Item -ItemType Directory -Force -Path $PastaBin | Out-Null
New-Item -ItemType Directory -Force -Path $PastaLibs | Out-Null
Copy-Item "target\release\um.exe" (Join-Path $PastaBin "um.exe") -Force
Copy-Item "bibliotecas\*.um" $PastaLibs -Force

# Coloca a pasta no PATH do usuario, se ainda nao estiver
$PathUsuario = [Environment]::GetEnvironmentVariable("Path", "User")
if ($PathUsuario -notlike "*$PastaBin*") {
    [Environment]::SetEnvironmentVariable("Path", "$PathUsuario;$PastaBin", "User")
    Write-Host "Adicionei $PastaBin ao seu PATH."
}

Write-Host ""
Write-Host "Pronto! A Universal Magical foi instalada. ✦"
Write-Host "Fecha e abre o terminal de novo, depois testa:"
Write-Host "  um --ajuda"
Write-Host "  um rodar exemplos\fofura.um"
Write-Host "  um            (conversa com a UM)"
