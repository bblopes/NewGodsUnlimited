#!/usr/bin/env bash
# V13.6.6: instala o secretário do laboratório no Linux do PC (WSL).
#   bash instalar.sh [caminho do ngu-placa Linux]
# Cria ~/laboratorio (clone da branch laboratorio, se ainda não existir),
# copia o secretário e os scripts, e liga os timers do systemd do usuário.
set -euo pipefail
AQUI=$(cd "$(dirname "$0")" && pwd)
LAB="$HOME/laboratorio"
if [ ! -d "$LAB/.git" ]; then
  git clone -b laboratorio https://github.com/bblopes/NewGodsUnlimited.git "$LAB" || mkdir -p "$LAB"
fi
mkdir -p "$LAB/scripts" "$LAB/docs" "$HOME/.config/systemd/user" "$HOME/.local/bin"
cp "$AQUI/secretario.py" "$AQUI/../scripts/registrar_mundos.py" "$LAB/scripts/"
cp "$AQUI/../../3 - Documentos/Documentação/LABORATORIO_ASSINCRONO.md" "$LAB/docs/" 2>/dev/null || true
if [ -n "${1:-}" ]; then install -m 755 "$1" "$HOME/.local/bin/ngu-placa"; fi
cp "$AQUI"/systemd/* "$HOME/.config/systemd/user/"
timedatectl show -p Timezone --value 2>/dev/null | grep -q America/Sao_Paulo || echo "AVISO: o fuso do Linux não é America/Sao_Paulo; os horários dos timers vão errar."
loginctl enable-linger "$USER" 2>/dev/null || echo "AVISO: sem linger, os timers só rodam com uma sessão do WSL aberta (a tarefa das 7h25 abre uma)."
systemctl --user daemon-reload
systemctl --user enable --now ngu-secretario-abrir.timer ngu-secretario-ciclo.timer ngu-secretario-fechar.timer
systemctl --user list-timers 'ngu-*'
echo "Pronto. Teste: NGU_LAB=$LAB python3 -I $LAB/scripts/secretario.py estado"
