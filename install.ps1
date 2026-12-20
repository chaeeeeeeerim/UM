# Instalador da University M+ (UM) para Windows (versão 0.7.0)
#
# No Windows, a instalação compila a partir do código-fonte com o
# Rust; os executáveis prontos com SHA-256 são os da release
# v0.7.0 para Termux/aarch64 e Linux/x86_64 (ver install.sh).
#
#   powershell -ExecutionPolicy Bypass -File.\install.ps1
#   powershell -ExecutionPolicy Bypass -File.\install.ps1 -Desinstalar
param([switch]$Desinstalar)

$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot

$PastaUm = Join-Path $HOME ".um"
$PastaBin = Join-Path $PastaUm "bin"
$PastaLibs = Join-Path $PastaBin "bibliotecas"
$PastaExts = Join-Path $PastaBin "extensoes"

if ($Desinstalar) {
    if (Test-Path $PastaUm) { Remove-Item -Recurse -Force $PastaUm }
    Write-Host "University M+ desinstalada."
    Write-Host "Se desejar, remova $PastaBin do PATH nas configurações do Windows."
    exit 0
}

Write-Host "Instalando a University M+ (UM)..."

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    $CargoHome = Join-Path $HOME ".cargo\bin"
    if (Test-Path (Join-Path $CargoHome "cargo.exe")) {
        $env:PATH = "$CargoHome;$env:PATH"
    } else {
        Write-Host "Erro: a UM é implementada em Rust e requer o cargo para compilação."
        Write-Host "Instale o Rust em https://rustup.rs e execute este instalador novamente."
        exit 1
    }
}

Write-Host "Compilando. O processo pode levar algum tempo na primeira execução..."
cargo build --release
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

New-Item -ItemType Directory -Force -Path $PastaBin | Out-Null
New-Item -ItemType Directory -Force -Path $PastaLibs | Out-Null
New-Item -ItemType Directory -Force -Path $PastaExts | Out-Null
Copy-Item "target\release\um.exe" (Join-Path $PastaBin "um.exe") -Force
Copy-Item "bibliotecas\*.um" $PastaLibs -Force
if (Test-Path "extensoes") { Copy-Item "extensoes\*.um" $PastaExts -Force -ErrorAction SilentlyContinue }

# Adiciona o diretório ao PATH do usuário, se ainda não constar.
$PathUsuario = [Environment]::GetEnvironmentVariable("Path", "User")
if ($PathUsuario -notlike "*$PastaBin*") {
    [Environment]::SetEnvironmentVariable("Path", "$PathUsuario;$PastaBin", "User")
    Write-Host "O diretório $PastaBin foi adicionado ao PATH."
}

Write-Host ""
Write-Host "University M+ instalada com sucesso."
Write-Host "Reinicie o terminal e execute os comandos de verificação:"
Write-Host "  um --ajuda"
Write-Host "  um rodar exemplos\fofura.um"
Write-Host "  um rodar exemplos\multi-um.um"
Write-Host "  um            (terminal interativo)"
