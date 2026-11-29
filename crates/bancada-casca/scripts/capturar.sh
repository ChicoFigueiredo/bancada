#!/usr/bin/env bash
# Captura uma cena de um app da casca num PNG, sem tocar na tela do usuário.
# Uso: scripts/capturar.sh <binario> <cena> <saida.png> [largura] [altura]
#   <binario>  executável que usa bancada_casca::captura (ex.: target/debug/examples/demonstracao)
#   <cena>     nome da cena ("" para a tela inicial)
# Variável: BANCADA_XVFB_TELA (tamanho da tela virtual, padrão 1600x1000x24).
set -euo pipefail
if [ $# -lt 3 ]; then
  echo "uso: $0 <binario> <cena> <saida.png> [largura] [altura]" >&2
  exit 2
fi
binario=$1; cena=$2; saida=$3; largura=${4:-1280}; altura=${5:-800}
command -v Xvfb >/dev/null || { echo "Xvfb não encontrado" >&2; exit 1; }
# -displayfd escolhe um display livre (não colide com outro Xvfb) e avisa quando está pronto.
arquivo=$(mktemp)
Xvfb -displayfd 3 -screen 0 "${BANCADA_XVFB_TELA:-1600x1000x24}" 3>"$arquivo" >/dev/null 2>&1 &
xvfb=$!
trap 'kill "$xvfb" 2>/dev/null || true; wait "$xvfb" 2>/dev/null || true; rm -f "$arquivo"' EXIT
for _ in $(seq 1 50); do [ -s "$arquivo" ] && break; sleep 0.1; done
[ -s "$arquivo" ] || { echo "Xvfb não subiu" >&2; exit 1; }
tela=$(head -n1 "$arquivo")
DISPLAY=":$tela" LIBGL_ALWAYS_SOFTWARE=1 WAYLAND_DISPLAY= \
  BANCADA_CENA="$cena" BANCADA_CAPTURA="$saida" \
  BANCADA_LARGURA="$largura" BANCADA_ALTURA="$altura" \
  timeout 60 "$binario"
[ -s "$saida" ] || { echo "a captura não foi gravada: $saida" >&2; exit 1; }
echo "$saida"
