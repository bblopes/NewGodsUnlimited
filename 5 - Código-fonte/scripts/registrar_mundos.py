#!/usr/bin/env python3
"""V13.6.4: registro de mundos. Uma linha por placa de uma rodada fechada.

    python3 -I registrar_mundos.py <pasta da branch laboratorio> <R-XXXX> [--saida registro/mundos.jsonl]

Lê rodadas/<R>/PRONTO.json, os logs de cada bateria (manifesto + indicadores
por placa) e a bateria .json (config de cada placa). Acrescenta as linhas em
registro/mundos.jsonl, sem repetir (rodada, bateria, placa) já registrados.
Só biblioteca padrão.
"""
import json, os, sys

def ultima_e_extincao(caminho):
    ultima, extincao = None, None
    with open(caminho, encoding="utf-8") as f:
        for linha in f:
            linha = linha.strip()
            if not linha:
                continue
            d = json.loads(linha)
            if extincao is None and d.get("tick", 0) > 0 and d.get("vivas", 1) == 0:
                extincao = d["tick"]
            ultima = d
    return ultima, extincao

def main():
    args = sys.argv[1:]
    if len(args) < 2:
        print(__doc__); return 1
    lab, rodada = args[0], args[1]
    saida = os.path.join(lab, args[args.index("--saida") + 1] if "--saida" in args else "registro/mundos.jsonl")
    pronto = json.load(open(os.path.join(lab, "rodadas", rodada, "PRONTO.json"), encoding="utf-8"))
    ja = set()
    if os.path.exists(saida):
        for l in open(saida, encoding="utf-8"):
            if l.strip():
                d = json.loads(l); ja.add((d["rodada"], d["bateria"], d["placa"]))
    fabrica = None
    if os.path.exists(os.path.join(lab, "registro", "fabrica.json")):
        fabrica = json.load(open(os.path.join(lab, "registro", "fabrica.json"), encoding="utf-8"))
    novas = []
    for item in pronto.get("logs", []):
        bat_id, pasta = item["bateria"], os.path.join(lab, item["pasta"])
        man = json.load(open(os.path.join(pasta, "manifesto.json"), encoding="utf-8"))
        bat = json.load(open(os.path.join(lab, "baterias", bat_id + ".json"), encoding="utf-8"))
        placas_cfg = bat.get("experimento", {}).get("placas", [])
        # Referência: as regras de fábrica (registro/fabrica.json); sem ela, a 1ª placa.
        ref = fabrica or (placas_cfg[0].get("env", {}) if placas_cfg else {})
        tax = bat.get("taxonomia") or {}
        motores = man.get("motores", [])
        for p in man.get("placas", []):
            i = p["indice"]
            if (rodada, bat_id, i) in ja:
                continue
            cfg = placas_cfg[i - 1] if i - 1 < len(placas_cfg) else {}
            env = cfg.get("env", {})
            mudancas = {k: v for k, v in env.items() if ref.get(k) != v}
            rotulo = (p.get("rotulo") or cfg.get("rotulo") or "")
            papel = "controle" if ("controle" in rotulo.lower() or not mudancas) else "mudanca"
            mudancas = {k: {"de": ref.get(k), "para": v} for k, v in mudancas.items()}
            arq = os.path.join(pasta, "placas", "%02d" % i, "indicadores.jsonl")
            ult, ext = ultima_e_extincao(arq) if os.path.exists(arq) else (None, None)
            ult = ult or {}
            mortes = ult.get("mortes") or 0
            frac = lambda k: round(ult.get(k, 0) / mortes, 3) if mortes else None
            mot = dict(zip(motores, ult.get("motores", [])))
            novas.append({
                "rodada": rodada, "bateria": bat_id, "placa": i, "seed": p.get("seed"), "rotulo": rotulo,
                "commit": pronto.get("commit"), "ref": pronto.get("ref"), "ngu_placa": man.get("versao"),
                "bioma": tax.get("bioma"), "familia": tax.get("familia"), "eixo": tax.get("eixo"),
                "papel": papel, "mudancas": mudancas, "config": env,
                "ticks": p.get("tick"), "encerrado_por": man.get("encerrado_por"),
                "sobreviveu": (ult.get("vivas", 0) > 0), "tick_extincao": ext,
                "vivas_final": ult.get("vivas"), "fitos_final": ult.get("fitos"),
                "sensores_final": ult.get("sensores_lidos"), "nos_ativos_final": ult.get("nos_ativos"),
                "geracao_max": ult.get("geracao_max"),
                "motores_final": mot,
                "mortes": {"fome": frac("mortes_fome"), "idade": frac("mortes_idade"), "fagocitose": frac("mortes_fagocitose")},
                "hash": p.get("hash"),
            })
    os.makedirs(os.path.dirname(saida), exist_ok=True)
    with open(saida, "a", encoding="utf-8") as f:
        for d in novas:
            f.write(json.dumps(d, ensure_ascii=False) + "\n")
    print("%d mundos registrados em %s" % (len(novas), saida))
    return 0

if __name__ == "__main__":
    sys.exit(main())
