#!/usr/bin/env bash
# V13.5.1: manda baterias para rodar sem tela numa máquina Linux do GitHub.
#
#   rodar-no-linux.sh [--rodada R-0010] [--ate TICK] [--limite-min MIN] [--nota TEXTO] <bateria.json | ID>...
#
# Cada arquivo .json é gravado na branch `laboratorio` (baterias/<id>.json);
# um ID sozinho (BAT-0001) usa a bateria que já está lá. Depois chama o
# workflow "Rodar bateria no Linux". Cada bateria roda numa máquina própria e
# o log volta para a branch `laboratorio`, em execucoes/.
# Precisa do `gh` com acesso de escrita ao repositório (é o que o Claude usa).
set -euo pipefail
REPO=${NGU_REPO:-bblopes/NewGodsUnlimited}
ate="" limite="330" nota="" rodada="" ids=()
while [ $# -gt 0 ]; do
  case "$1" in
    --ate) ate=$2; shift 2 ;;
    --limite-min) limite=$2; shift 2 ;;
    --nota) nota=$2; shift 2 ;;
    --rodada) rodada=$2; shift 2 ;;
    -h|--help) sed -n '2,10p' "$0"; exit 0 ;;
    *.json)
      id=$(jq -r '.id // empty' "$1"); [ -n "$id" ] || id=$(basename "$1" .json)
      caminho="baterias/$id.json"
      sha=$(gh api "repos/$REPO/contents/$caminho?ref=laboratorio" --jq .sha 2>/dev/null || true)
      args=(-X PUT "repos/$REPO/contents/$caminho" -f "message=Bateria $id" -f branch=laboratorio -f "content=$(base64 -w0 "$1")")
      [ -n "$sha" ] && args+=(-f "sha=$sha")
      gh api "${args[@]}" --jq '.content.path' >/dev/null
      echo "gravada: $caminho"
      ids+=("$id"); shift ;;
    *) ids+=("$1"); shift ;;
  esac
done
[ ${#ids[@]} -gt 0 ] || { echo "diga ao menos uma bateria"; exit 1; }
gh api -X POST "repos/$REPO/actions/workflows/rodar-bateria.yml/dispatches" \
  -f ref=main -f "inputs[baterias]=${ids[*]}" -f "inputs[ate]=$ate" \
  -f "inputs[limite_min]=$limite" -f "inputs[nota]=$nota" -f "inputs[rodada]=$rodada"
sleep 5
gh api "repos/$REPO/actions/workflows/rodar-bateria.yml/runs?per_page=1" --jq '.workflow_runs[0].html_url'
