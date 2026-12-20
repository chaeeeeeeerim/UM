#!/usr/bin/env bash
# Instalador da Universal Magical (.um) 🩷
# Funciona no Termux (Android) e em qualquer terminal Linux.
#
#   bash install.sh              instala a UM
#   bash install.sh --desinstalar  tira a UM do aparelho
#
# Pra instalar numa pasta específica (teste): UM_PREFIX=/tmp/um-teste bash install.sh
set -e

cd "$(dirname "$0")"

# --- onde instalar -------------------------------------------------------
if [ -n "$UM_PREFIX" ]; then
  PREFIXO="$UM_PREFIX"
elif [ -n "$PREFIX" ] && case "$PREFIX" in *com.termux*) true;; *) false;; esac; then
  # Termux: $PREFIX já está no PATH, então o comando `um` funciona na hora
  PREFIXO="$PREFIX"
  EH_TERMUX=1
else
  PREFIXO="$HOME/.local"
fi

PASTA_BIN="$PREFIXO/bin"
PASTA_LIBS="$PREFIXO/share/um/bibliotecas"

# --- desinstalar ---------------------------------------------------------
if [ "$1" = "--desinstalar" ]; then
  rm -f "$PASTA_BIN/um"
  rm -rf "$PREFIXO/share/um"
  echo "Pronto, tirei a Universal Magical daqui. Tchau! 🩷"
  exit 0
fi

echo "Instalando a Universal Magical (.um) 🩷"

# --- dependências --------------------------------------------------------
if [ -n "$EH_TERMUX" ]; then
  FALTANDO=""
  command -v cargo >/dev/null 2>&1 || FALTANDO="$FALTANDO rust"
  command -v git   >/dev/null 2>&1 || FALTANDO="$FALTANDO git"
  command -v curl  >/dev/null 2>&1 || FALTANDO="$FALTANDO curl"
  if [ -n "$FALTANDO" ]; then
    echo "Instalando o que falta no Termux:$FALTANDO"
    # shellcheck disable=SC2086
    pkg install -y $FALTANDO
  fi
fi

if ! command -v cargo >/dev/null 2>&1; then
  if [ -x "$HOME/.cargo/bin/cargo" ]; then
    PATH="$HOME/.cargo/bin:$PATH"
  else
    echo "Ops! A UM é feita em Rust e precisa do cargo pra compilar."
    echo "Instala o Rust assim:"
    echo "  Termux:  pkg install rust"
    echo "  Linux:   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    echo "Depois roda bash install.sh de novo."
    exit 1
  fi
fi

if ! command -v curl >/dev/null 2>&1; then
  echo "Aviso: sem o curl, as partes de internet (Discord, Telegram, buscar)"
  echo "não funcionam. O resto da linguagem funciona normalmente."
  if [ -n "$EH_TERMUX" ]; then
    echo "Pra instalar: pkg install curl"
  fi
fi

# --- compilar e instalar -------------------------------------------------
echo "Compilando (isso pode demorar um pouquinho na primeira vez)..."
cargo build --release

mkdir -p "$PASTA_BIN" "$PASTA_LIBS"
cp target/release/um "$PASTA_BIN/um"
chmod +x "$PASTA_BIN/um"
cp bibliotecas/*.um "$PASTA_LIBS/"

echo ""
echo "Pronto! A Universal Magical foi instalada. ✦"
echo "  comando:     $PASTA_BIN/um"
echo "  bibliotecas: $PASTA_LIBS"
echo ""

case ":$PATH:" in
  *":$PASTA_BIN:"*)
    echo "Testa agora:"
    echo "  um --ajuda"
    echo "  um rodar exemplos/fofura.um"
    echo "  um            (conversa com a UM)"
    ;;
  *)
    echo "Falta um passinho: a pasta $PASTA_BIN não está no seu PATH."
    echo "Adiciona essa linha no fim do arquivo ~/.bashrc (ou ~/.zshrc):"
    echo ""
    echo "  export PATH=\"$PASTA_BIN:\$PATH\""
    echo ""
    echo "Depois fecha e abre o terminal de novo e testa: um --ajuda"
    ;;
esac
