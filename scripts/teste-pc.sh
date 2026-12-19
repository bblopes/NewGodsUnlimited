#!/usr/bin/env bash
# Primeiro teste do laboratório no PC (WSL): roda a BAT-0038 (a mesma da R-0010 no GitHub)
# para medir a velocidade do PC e conferir que os hashes saem iguais.
#   curl -fsSL https://raw.githubusercontent.com/bblopes/NewGodsUnlimited/laboratorio/scripts/teste-pc.sh | bash
set -euo pipefail
LAB="$HOME/laboratorio"
[ -d "$LAB/.git" ] || git clone -q -b laboratorio https://github.com/bblopes/NewGodsUnlimited.git "$LAB"
cd "$LAB" && git pull -q origin laboratorio || true
mkdir -p "$HOME/.local/bin"
curl -fsSL https://github.com/bblopes/NewGodsUnlimited/releases/download/v13.6.7/ngu-placa -o "$HOME/.local/bin/ngu-placa"
chmod +x "$HOME/.local/bin/ngu-placa"
N=$(nproc)
mkdir -p dias
LOG="$LAB/dias/teste-pc-$(date +%Y%m%d-%H%M).txt"
cat > /tmp/ngu-teste-pc.sh <<EOS
cd "$LAB"
inicio=\$(date +%s)
"$HOME/.local/bin/ngu-placa" rodar baterias/BAT-0038.json --saida execucoes --threads $N --limite-min 300 --nota "PC local (WSL, $N threads) · teste-pc R-0010-PC"
fim=\$(date +%s)
echo "TEMPO_TOTAL_SEG=\$((fim-inicio)) NUCLEOS=$N"
pasta=\$(grep -l 'teste-pc R-0010-PC' execucoes/*/manifesto.json | tail -1 | xargs dirname)
python3 -I - "\$pasta" <<'PY'
import json,sys,glob
p=sys.argv[1]; m=json.load(open(p+"/manifesto.json"))
gh=[json.load(open(f)) for f in glob.glob("execucoes/*/manifesto.json") if "50513344030" in json.load(open(f)).get("nota","") and json.load(open(f)).get("bateria_id")=="BAT-0038"]
h={x["indice"]:x["hash"] for x in gh[0]["placas"]} if gh else {}
iguais=sum(1 for x in m["placas"] if h.get(x["indice"])==x["hash"])
print(f"PC: {m['segundos']/60:.1f} min · GitHub: 68.5 min · hashes iguais ao GitHub: {iguais} de {len(m['placas'])}")
open("registro/tempos.jsonl","a").write(json.dumps({"bateria":"BAT-0038","maquina":"pc-local","nucleos":$N,"placas":len(m["placas"]),"lado":1000,"ticks":m["ticks"],"segundos":round(m["segundos"]),"encerrado_por":m["encerrado_por"],"hashes_iguais_github":iguais})+"\n")
PY
git add execucoes registro dias && git -c user.name=ngu-laboratorio -c user.email=ngu-laboratorio@users.noreply.github.com commit -qm "Teste do PC: BAT-0038 no WSL" && git push -q origin HEAD:laboratorio && echo "Resultado enviado para o GitHub." || echo "Não consegui enviar; o resultado está em $LAB."
EOS
nohup bash /tmp/ngu-teste-pc.sh > "$LOG" 2>&1 &
echo "Rodando em segundo plano com $N threads (a R-0010 no GitHub levou 68,5 min com 4)."
echo "Pode fechar este terminal. Acompanhar: tail -f $LOG"
