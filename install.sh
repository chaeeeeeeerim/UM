#!/usr/bin/env bash
# Instalador da University M+ (UM)
# Compatível com o Termux (Android) e com terminais Linux.
#
# O procedimento padrão é leve: obtém o executável pronto (cerca de 1 MB),
# verifica a assinatura SHA-256 e realiza a instalação. O Rust não é
# necessário; a compilação no aparelho requeria aproximadamente 621 MB.
#
#   bash install.sh               instala a UM a partir do executável pronto
#   bash install.sh --compilar    compila a partir do código-fonte (requer Rust)
#   bash install.sh --desinstalar remove a UM do aparelho
#
# Para instalar em um diretório específico (teste): UM_PREFIX=/tmp/um-teste bash install.sh
# Para testar com um executável local:          UM_BIN_LOCAL=/caminho/do/um bash install.sh
set -e

cd "$(dirname "$0")"

VERSAO="0.7.0"
BASE_RELEASE="https://github.com/chaeeeeeeerim/UM/releases/download/v$VERSAO"

# Assinaturas SHA-256 dos executáveis da release v0.7.0.
# Se o arquivo obtido for diferente do esperado, a instalação é interrompida.
SHA_TERMUX_AARCH64="c0b3d155e2f054287aa1b82e8f402830f2a5b0cdaec8ec5d0cb08a4745f6daad"
SHA_LINUX_X86_64="8cd9d125f6897eb5b645839eb247bba163a0c689dbed0f2f5115d47c643582bf"

# --- onde instalar -------------------------------------------------------
EH_TERMUX=""
if [ -n "$UM_PREFIX" ]; then
  PREFIXO="$UM_PREFIX"
  # Mesmo em diretório de teste, detecta a execução no Termux.
  case "${PREFIX:-}" in *com.termux*) EH_TERMUX=1;; esac
elif [ -n "${PREFIX:-}" ] && case "$PREFIX" in *com.termux*) true;; *) false;; esac; then
  # Termux: $PREFIX já consta no PATH; o comando `um` fica disponível de imediato.
  PREFIXO="$PREFIX"
  EH_TERMUX=1
else
  PREFIXO="$HOME/.local"
fi

PASTA_BIN="$PREFIXO/bin"
PASTA_LIBS="$PREFIXO/share/um/bibliotecas"
PASTA_EXTS="$PREFIXO/share/um/extensoes"

COMPILAR=""
for arg in "$@"; do
  case "$arg" in
    --desinstalar)
      rm -f "$PASTA_BIN/um"
      rm -rf "$PREFIXO/share/um"
      echo "University M+ desinstalada."
      exit 0
;;
    --compilar) COMPILAR=1;;
    *)
      echo "Erro: opção não reconhecida: $arg"
      echo "Utilização: bash install.sh [--compilar|--desinstalar]"
      exit 1
;;
  esac
done

echo "Instalando a University M+ (UM)..."

# --- conferir assinatura ---------------------------------------------------
confere_sha() {
  # $1 = arquivo, $2 = sha256 esperado
  if command -v sha256sum >/dev/null 2>&1; then
    echo "$2  $1" | sha256sum -c - >/dev/null 2>&1
  elif command -v shasum >/dev/null 2>&1; then
    echo "$2  $1" | shasum -a 256 -c - >/dev/null 2>&1
  else
    echo "Aviso: sha256sum não localizado; a assinatura não pôde ser verificada."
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
    echo "Para compilar, é necessário o Rust (cargo), que não está instalado."
    if [ -n "$EH_TERMUX" ]; then
      echo "No Termux, o Rust requer aproximadamente 132 MB de download e 621 MB de espaço."
      echo "Se houver espaço disponível e a compilação for desejada:"
      echo "  pkg install rust"
      echo "  bash install.sh --compilar"
    else
      echo "Instale o Rust com o comando:"
      echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
      echo "Em seguida, execute: bash install.sh --compilar"
    fi
    exit 1
  fi
  echo "Compilando a partir do código-fonte. O processo pode levar algum tempo..."
  cargo build --release
  mkdir -p "$PASTA_BIN" "$PASTA_LIBS" "$PASTA_EXTS"
  cp target/release/um "$PASTA_BIN/um"
  chmod +x "$PASTA_BIN/um"
  cp bibliotecas/*.um "$PASTA_LIBS/"
  # Extensões próprias em arquivo (extensoes/*.um), se existirem; as
  # oficiais estilo, servidor, unispeak, multiUM e video são nativas do executável.
  if [ -d extensoes ]; then cp extensoes/*.um "$PASTA_EXTS/" 2>/dev/null || true; fi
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
      echo "Erro: não há executável pronto para esta arquitetura: $(uname -m)"
      return 1
;;
  esac

  TMP_BIN="$(mktemp)"
  trap 'rm -f "$TMP_BIN"' EXIT

  if [ -n "${UM_BIN_LOCAL:-}" ]; then
    echo "Utilizando o executável local de teste: $UM_BIN_LOCAL"
    cp "$UM_BIN_LOCAL" "$TMP_BIN"
  else
    if ! command -v curl >/dev/null 2>&1; then
      if [ -n "$EH_TERMUX" ]; then
        echo "Instalando o curl no Termux..."
        pkg install -y curl
      else
        echo "Erro: o curl é necessário para obter o executável pronto."
        return 1
      fi
    fi
    echo "Obtendo o executável pronto ($ARQ, cerca de 1 MB)..."
    if ! curl -fL --progress-bar -o "$TMP_BIN" "$BASE_RELEASE/$ARQ"; then
      echo "Erro: o download não foi concluído."
      return 1
    fi
  fi

  if ! confere_sha "$TMP_BIN" "$SHA_ESPERADO"; then
    echo "Erro: a assinatura SHA-256 do arquivo obtido não confere."
    echo "A instalação foi interrompida por segurança."
    return 1
  fi
  echo "Assinatura SHA-256 verificada."

  mkdir -p "$PASTA_BIN" "$PASTA_LIBS" "$PASTA_EXTS"
  cp "$TMP_BIN" "$PASTA_BIN/um"
  chmod +x "$PASTA_BIN/um"
  cp bibliotecas/*.um "$PASTA_LIBS/"
  if [ -d extensoes ]; then cp extensoes/*.um "$PASTA_EXTS/" 2>/dev/null || true; fi

  # Verifica se o executável funciona neste aparelho.
  if ! "$PASTA_BIN/um" --versao >/dev/null 2>&1; then
    echo "Erro: o executável pronto não funcionou neste aparelho."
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
  echo "O procedimento leve não foi concluído; será tentada a compilação"
  echo "a partir do código-fonte. No Termux, isso requer o Rust, que ocupa"
  echo "aproximadamente 621 MB de espaço em disco."
  instala_compilando
fi

if ! command -v curl >/dev/null 2>&1; then
  echo ""
  echo "Aviso: sem o curl, as funcionalidades de internet (Discord, Telegram, buscar)"
  echo "não estarão disponíveis. As demais funcionalidades permanecem operacionais."
  if [ -n "$EH_TERMUX" ]; then
    echo "Para instalá-lo: pkg install curl"
  fi
fi

echo ""
echo "University M+ instalada com sucesso."
echo "  comando:     $PASTA_BIN/um"
echo "  bibliotecas: $PASTA_LIBS"
echo "  extensões:   $PASTA_EXTS"
echo ""

case ":$PATH:" in
  *":$PASTA_BIN:"*)
    echo "Comandos de verificação:"
    echo "  um --ajuda"
    echo "  um rodar exemplos/fofura.um"
    echo "  um            (terminal interativo)"
;;
  *)
    echo "Etapa adicional necessária: o diretório $PASTA_BIN não consta no PATH."
    echo "Adicione a linha a seguir ao final do arquivo ~/.bashrc (ou ~/.zshrc):"
    echo ""
    echo "  export PATH=\"$PASTA_BIN:\$PATH\""
    echo ""
    echo "Em seguida, reinicie o terminal e execute: um --ajuda"
;;
esac
