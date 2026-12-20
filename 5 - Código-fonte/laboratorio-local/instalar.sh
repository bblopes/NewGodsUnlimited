#!/usr/bin/env bash
# V13.6.6 (V13.6.10: atualiza o clone e trava o push na branch laboratorio): instala o secretário do laboratório no Linux do PC (WSL).
#   bash instalar.sh [caminho do ngu-placa Linux]
# Sem caminho, baixa o ngu-placa Linux da Release mais nova do GitHub (V13.6.7+).
# Cria ~/laboratorio (clone da branch laboratorio, se ainda não existir),
# copia o secretário e os scripts, e liga os timers do systemd do usuário.
set -euo pipefail
AQUI=$(cd "$(dirname "$0")" && pwd)
LAB="$HOME/laboratorio"
if [ ! -d "$LAB/.git" ]; then
  git clone -b laboratorio https://github.com/bblopes/NewGodsUnlimited.git "$LAB" || mkdir -p "$LAB"
else
  git -C "$LAB" pull -q --ff-only origin laboratorio || echo "AVISO: não deu para atualizar $LAB (mudanças locais?)"
fi
# V13.6.10: trava no git. Daqui só sai push para a branch laboratorio, nunca para a main.
if [ -d "$LAB/.git" ]; then
  cat > "$LAB/.git/hooks/pre-push" <<'GANCHO'
#!/bin/sh
# Instalado pelo instalar.sh do laboratório (V13.6.10): só a branch laboratorio sobe daqui.
while read -r _local _sha remoto _rsha; do
  if [ "$remoto" != "refs/heads/laboratorio" ]; then
    echo "pre-push: bloqueado ($remoto). Daqui só sobe a branch laboratorio." >&2
    exit 1
  fi
done
exit 0
GANCHO
  chmod 755 "$LAB/.git/hooks/pre-push"
fi
mkdir -p "$LAB/scripts" "$LAB/docs" "$HOME/.config/systemd/user" "$HOME/.local/bin"
cp "$AQUI/secretario.py" "$AQUI/../scripts/registrar_mundos.py" "$LAB/scripts/"
cp "$AQUI/../../3 - Documentos/Documentação/LABORATORIO_ASSINCRONO.md" "$LAB/docs/" 2>/dev/null || true
if [ -n "${1:-}" ]; then
  install -m 755 "$1" "$HOME/.local/bin/ngu-placa"
else
  url=$(curl -fsSL https://api.github.com/repos/bblopes/NewGodsUnlimited/releases \
        | python3 -c 'import json,sys; print(next(a["browser_download_url"] for r in json.load(sys.stdin) for a in r["assets"] if a["name"]=="ngu-placa"))')
  curl -fsSL "$url" -o "$HOME/.local/bin/ngu-placa" && chmod 755 "$HOME/.local/bin/ngu-placa"
  echo "ngu-placa baixado de $url"
fi
# V13.6.8: as baterias do expediente rodam no ngu-placa.exe do Windows.
if [ -d /mnt/jarvis ]; then
  mkdir -p /mnt/jarvis/laboratorio/bin /mnt/jarvis/laboratorio/execucoes
  exe=$(curl -fsSL https://api.github.com/repos/bblopes/NewGodsUnlimited/releases \
        | python3 -c 'import json,sys; print(next(a["browser_download_url"] for r in json.load(sys.stdin) for a in r["assets"] if a["name"]=="ngu-placa.exe"))')
  curl -fsSL "$exe" -o /mnt/jarvis/laboratorio/bin/ngu-placa.exe && echo "ngu-placa.exe em C:\Jarvis\laboratorio\bin (de $exe)"
else
  echo "AVISO: /mnt/jarvis não existe; o secretário vai usar o ngu-placa Linux (ajuste ngu_placa em secretario.json)."
fi
cp "$AQUI"/systemd/* "$HOME/.config/systemd/user/"
timedatectl show -p Timezone --value 2>/dev/null | grep -q America/Sao_Paulo || echo "AVISO: o fuso do Linux não é America/Sao_Paulo; os horários dos timers vão errar."
loginctl enable-linger "$USER" 2>/dev/null || echo "AVISO: sem linger, os timers só rodam com uma sessão do WSL aberta (a tarefa das 7h25 abre uma)."
systemctl --user daemon-reload
systemctl --user enable --now ngu-secretario-abrir.timer ngu-secretario-ciclo.timer ngu-secretario-fechar.timer
systemctl --user list-timers 'ngu-*'
echo "Pronto. Teste: NGU_LAB=$LAB python3 -I $LAB/scripts/secretario.py estado"
echo "Jornada contínua (madrugada): NGU_LAB=$LAB python3 -I $LAB/scripts/secretario.py abrir --continuo --parar-em 06:30"
