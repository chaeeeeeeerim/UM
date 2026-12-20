#!/usr/bin/env bash
# Instalador da Universal Magical (.um) 🩷
# Funciona no Termux (Android) e em qualquer terminal Linux.
#
# O jeito normal é LEVE: baixa o programa já pronto (menos de 1 MB),
# confere a assinatura (sha256) e instala. Não precisa do Rust —
# compilar no aparelho pediria uns 621 MB, e ninguém merece isso.
#
#   bash install.sh               instala a UM (baixa o pronto)
#   bash install.sh --compilar    compila do código-fonte (precisa do Rust)
#   bash install.sh --desinstalar tira a UM do aparelho
#
# Pra instalar numa pasta específica (teste): UM_PREFIX=/tmp/um-teste bash install.sh
# Pra testar com um binário local:            UM_BIN_LOCAL=/caminho/do/um bash install.sh
set -e

cd "$(dirname "$0")"

VERSAO="0.2.0"
BASE_RELEASE="https://github.com/chaeeeeeeerim/UM/releases/download/v$VERSAO"

# Assinaturas (sha256) dos programas prontos da release v0.2.0.
# Se baixar qualquer outra coisa, a instalação para e avisa.
SHA_TERMUX_AARCH64="062eace612085d6b72818f8cb74e3dc59a3f3db7d9844c465e6ef6163f23bdd7"
SHA_LINUX_X86_64="0b113e69a0abf3d5e48da3da4532ce64dfa5ef458a834f53e6e1476bdb07d3b0"

# --- onde instalar -------------------------------------------------------
EH_TERMUX=""
if [ -n "$UM_PREFIX" ]; then
  PREFIXO="$UM_PREFIX"
  # mesmo instalando numa pasta de teste, se estamos no Termux, avisa
  case "${PREFIX:-}" in *com.termux*) EH_TERMUX=1;; esac
elif [ -n "${PREFIX:-}" ] && case "$PREFIX" in *com.termux*) true;; *) false;; esac; then
  # Termux: $PREFIX já está no PATH, então o comando `um` funciona na hora
  PREFIXO="$PREFIX"
  EH_TERMUX=1
else
  PREFIXO="$HOME/.local"
fi

PASTA_BIN="$PREFIXO/bin"
PASTA_LIBS="$PREFIXO/share/um/bibliotecas"

COMPILAR=""
for arg in "$@"; do
  case "$arg" in
    --desinstalar)
      rm -f "$PASTA_BIN/um"
      rm -rf "$PREFIXO/share/um"
      echo "Pronto, tirei a Universal Magical daqui. Tchau! 🩷"
      exit 0
      ;;
    --compilar) COMPILAR=1 ;;
    *)
      echo "Não conheço a opção: $arg"
      echo "Usa: bash install.sh [--compilar|--desinstalar]"
      exit 1
      ;;
  esac
done

echo "Instalando a Universal Magical (.um) 🩷"

# --- conferir assinatura ---------------------------------------------------
confere_sha() {
  # $1 = arquivo, $2 = sha256 esperado
  if command -v sha256sum >/dev/null 2>&1; then
    echo "$2  $1" | sha256sum -c - >/dev/null 2>&1
  elif command -v shasum >/dev/null 2>&1; then
    echo "$2  $1" | shasum -a 256 -c - >/dev/null 2>&1
  else
    echo "Aviso: não achei sha256sum pra conferir a assinatura."
    return 0
  fi
}

# --- caminho 2: compilar do código-fonte -----------------------------------
instala_compilando() {
  if ! command -v cargo >/dev/null 2>&1 && [ -x "$HOME/.cargo/bin/cargo" ]; then
    PATH="$HOME/.cargo/bin:$PATH"
  fi
  if ! command -v cargo >/dev/null 2>&1; then
    echo ""
    echo "Pra compilar, a UM precisa do Rust (cargo), que não está aqui."
    if [ -n "$EH_TERMUX" ]; then
      echo "No Termux ele é grandão: uns 132 MB de download e 621 MB de espaço."
      echo "Se couber e você quiser mesmo compilar:"
      echo "  pkg install rust"
      echo "  bash install.sh --compilar"
    else
      echo "Instala o Rust assim:"
      echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
      echo "Depois roda: bash install.sh --compilar"
    fi
    exit 1
  fi
  echo "Compilando do código-fonte (pode demorar um pouquinho)..."
  cargo build --release
  mkdir -p "$PASTA_BIN" "$PASTA_LIBS"
  cp target/release/um "$PASTA_BIN/um"
  chmod +x "$PASTA_BIN/um"
  cp bibliotecas/*.um "$PASTA_LIBS/"
}

# --- caminho 1: baixar o programa já pronto (leve, sem Rust) ---------------
instala_baixando() {
  ARQ=""
  SHA_ESPERADO=""
  case "$(uname -m)" in
    aarch64|arm64)
      ARQ="um-v$VERSAO-termux-aarch64"
      SHA_ESPERADO="$SHA_TERMUX_AARCH64"
      ;;
    x86_64|amd64)
      ARQ="um-v$VERSAO-linux-x86_64"
      SHA_ESPERADO="$SHA_LINUX_X86_64"
      ;;
    *)
      echo "Não tenho programa pronto pra esta arquitetura: $(uname -m)"
      return 1
      ;;
  esac

  TMP_BIN="$(mktemp)"
  trap 'rm -f "$TMP_BIN"' EXIT

  if [ -n "${UM_BIN_LOCAL:-}" ]; then
    echo "Usando o binário local de teste: $UM_BIN_LOCAL"
    cp "$UM_BIN_LOCAL" "$TMP_BIN"
  else
    if ! command -v curl >/dev/null 2>&1; then
      if [ -n "$EH_TERMUX" ]; then
        echo "Instalando o curl no Termux (pequenininho)..."
        pkg install -y curl
      else
        echo "Preciso do curl pra baixar o programa pronto."
        return 1
      fi
    fi
    echo "Baixando o programa pronto ($ARQ, menos de 1 MB)..."
    if ! curl -fL --progress-bar -o "$TMP_BIN" "$BASE_RELEASE/$ARQ"; then
      echo "O download não deu certo."
      return 1
    fi
  fi

  if ! confere_sha "$TMP_BIN" "$SHA_ESPERADO"; then
    echo "A assinatura (sha256) do arquivo baixado não confere!"
    echo "Não vou instalar um arquivo diferente do esperado."
    return 1
  fi
  echo "Assinatura conferida ✓"

  mkdir -p "$PASTA_BIN" "$PASTA_LIBS"
  cp "$TMP_BIN" "$PASTA_BIN/um"
  chmod +x "$PASTA_BIN/um"
  cp bibliotecas/*.um "$PASTA_LIBS/"

  # testa se o programa roda neste aparelho de verdade
  if ! "$PASTA_BIN/um" --versao >/dev/null 2>&1; then
    echo "O programa pronto não rodou neste aparelho."
    rm -f "$PASTA_BIN/um"
    return 1
  fi
  rm -f "$TMP_BIN"
  trap - EXIT
}

if [ -n "$COMPILAR" ]; then
  instala_compilando
elif ! instala_baixando; then
  echo ""
  echo "O caminho leve não deu certo por aqui, então vou tentar compilar"
  echo "do código-fonte. (No Termux isso precisa do Rust, que ocupa uns"
  echo "621 MB — se não couber, me avisa que a gente resolve de outro jeito.)"
  instala_compilando
fi

if ! command -v curl >/dev/null 2>&1; then
  echo ""
  echo "Aviso: sem o curl, as partes de internet (Discord, Telegram, buscar)"
  echo "não funcionam. O resto da linguagem funciona normalmente."
  if [ -n "$EH_TERMUX" ]; then
    echo "Pra instalar: pkg install curl"
  fi
fi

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
