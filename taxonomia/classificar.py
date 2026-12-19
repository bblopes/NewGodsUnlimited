#!/usr/bin/env python3
"""Classifica as baterias do laboratório no padrão da Taxonomia (TAXONOMIA.md).

Uso: python3 -I classificar.py <pasta laboratorio> <saida.json>
Lê todo BAT-*.json. Se a bateria já traz o bloco "taxonomia", ele manda.
Se não traz (baterias antigas), usa a tabela LEGADO abaixo.
A parte de "mundo" (placa, fundadoras, botões mexidos, seeds, ticks) é
sempre calculada do próprio JSON.
"""
import json, glob, os, sys

PADRAO = {  # botões de fábrica da âncora, para descobrir o que foi mexido
    "dc_phago": 0.4, "dc_sensor": 0.0015, "mental": 0.0025, "min_repro": 120.0,
    "dc_division": 0.05, "membrane_min_colony": 8.0, "food_energy": 50.0,
    "sun_drift_speed": 0.0, "sun_spot_radius": None, "sun_intensity": 1.0,
}
APELIDO = {"dc_phago": "PRED", "dc_sensor": "SENSOR", "mental": "MENTE",
           "min_repro": "DIV-MIN", "dc_division": "DIV-PERDA",
           "membrane_min_colony": "MEMBRANA", "food_energy": "FITO-VALOR",
           "sun_drift_speed": "SOL-ERRANTE", "sun_spot_radius": "MANCHA",
           "sun_intensity": "SOL"}
# regras da run "muito bom" (V13.4–13.6.1): outra base de fábrica
PADRAO_MB = dict(PADRAO, mental=None, min_repro=600.0, dc_division=0.2,
                 membrane_min_colony=30.0, sun_intensity=0.09)
BIOMA = {300: "Ilha 300", 600: "Lagoa 600", 1000: "Âncora 1000",
         1500: "Planície 1500", 2000: "Continente 2000"}

# id: (família, eixo, fenômeno, prova, veredito, selo, resultado em uma linha)
LEGADO = {
 "bateria-0":("Régua","Base","Degeneração","faixa entre seeds","Sem registro","Sem selo","Formato antigo (placa 300, 1M ticks); resultado não está no laboratório."),
 "H4":("Duelo","Divisão","Degeneração","pareado por seed","Sem registro","Sem selo","Formato antigo (2M ticks); resultado não está no laboratório."),
 "BAT-0001":("Régua","Base","Sobrevivência","k/n vivas","Acertou","Indício","3 de 4 vivas a 300 mil (39–108 células): a run 'muito bom' só vive em placa grande."),
 "BAT-0002":("Sonda","Luz","Sobrevivência","k/n vivas","Errou","Cega","Tudo morto antes de 30 mil: uma fundadora só é loteria."),
 "BAT-0003":("Sonda","Fito","Sobrevivência","hash","Sem resposta","Cega","Hashes iguais entre fito 50 e 400: food_energy é campo morto."),
 "BAT-0004":("Régua","Escala","Sobrevivência","k/n vivas","Sem resposta","Cega","Montagem inválida: pré-aquecimento pedia 300 fitos, placa segura ~200; células nunca entraram."),
 "BAT-0005":("Sonda","Luz","Cérebro","razão luz célula/placa","Sem resposta","Cega","Tudo morto antes de 30 mil (Ilha 300, 1 fundadora)."),
 "BAT-0006":("Régua","Base","População","faixa entre seeds","Errou","Cega","Tudo morto: a Ilha 300 não serve de régua."),
 "BAT-0007":("Sonda","Divisão","População","média por condição","Sem resposta","Cega","Tudo morto antes de 30 mil."),
 "BAT-0008":("Régua","Base","População","média ± faixa (régua 15%)","Acertou","Firme","4 de 4 vivas, 139–189 células (±12%). É A RÉGUA: diferença <15% é ruído de seed. 80% das mortes por fagocitose."),
 "BAT-0009":("Sonda","Luz","Cérebro","razão luz célula/placa","Sem resposta","Cega","Ficou só para o histórico: o fito some com o sol andando 5."),
 "BAT-0010":("Sonda","Fito","População","hash","Sem resposta","Cega","4 valores de fito, mesmo hash: food_energy não é lido pelo motor. Seed 101 revelou o regime reprodutor."),
 "BAT-0011":("Sonda","Divisão","População","média vs régua","Errou","Rascunho","60→157, 120→190, 240→152, 480→170: tudo dentro do ruído da régua."),
 "BAT-0012":("Sonda","Luz","Sobrevivência","k/n vivas","Errou","Rascunho","Sol parado vivo (Reproduzir 99%); 0,25, 0,5 e 1 morreram com fito farto."),
 "BAT-0013":("Sonda","Luz","Sobrevivência","k/n vivas","Errou","Rascunho","Não monotônico: 0,1 viveu nas 2 seeds, 0,05 morreu nas 2. Largada com 60 fitos é frágil."),
 "BAT-0014":("Sonda","Predação","Regime","% mortes por fagocitose","Em parte","Rascunho","0,4→170 células; 5→834, Reproduzir 100%. Não monotônico com 1 seed."),
 "BAT-0015":("Sonda","Luz","Degeneração","% Reproduzir","Errou","Rascunho","Mancha 600 → Reproduzir 45%; mancha 450 morreu; 300 → 0%. Não monotônico."),
 "BAT-0016":("Régua","Escala","População","faixa entre seeds","Acertou","Indício","~780 células nas 2 seeds, regime canibal."),
 "BAT-0017":("Censo","Base","Regime","k/n reprodutoras","Acertou","Firme","7 de 8 canibais; só a seed 101 vira reprodutora. Regime é decidido pela seed."),
 "BAT-0018":("Duelo","Predação","Regime","k/n reprodutoras + pareado","Acertou","Firme","Custo 0,4: 0 de 4 reprodutoras. Custo 5: 3 de 4 (862–889 células)."),
 "BAT-0019":("Duelo","Luz","Sobrevivência","k/n vivas","Acertou","Indício","Placa 1.000: parado 4/4 vivas; sol a 0,1, 2/4."),
 "BAT-0020":("Varredura","Predação","Regime","k/n reprodutoras","Errou","Firme","1,2 → 1/4; 2,5 → 0/4. Não é gradual."),
 "BAT-0021":("Duelo","Fito","População","média por condição","Sem resposta","Cega","Colônia mín. 3: média 175; 8: 141. O registro não conta membranas."),
 "BAT-0022":("Régua","Escala","Regime","k/n vivas + k/n reprodutoras","Acertou","Firme","4/4 vivas, 471–667 células, canibais. Com a 0016: 6/6 placas grandes estáveis."),
 "BAT-0023":("Duelo","Luz","Sobrevivência","k/n vivas","Errou","Caiu","Placa 1.500: sol andando 4/4 vivas e mais células. Não durou a 300 mil (BAT-0031)."),
 "BAT-0024":("Varredura","Predação","Regime","k/n reprodutoras","Errou","Firme","3,5 → 3/4; 4,25 → 4/4. A virada é antes de 4."),
 "BAT-0025":("Réplica","Luz","População","média por condição","Acertou","Caiu","Replicou a 0023 a 100 mil (parado ~75, andando ~280). Caiu a 300 mil."),
 "BAT-0026":("Esticada","Mente","Cérebro","pareado por seed","Em parte","Firme","Regime canibal se manteve a 300 mil, mas sensores caíram de 6 para 1,4–4,0 em 3 de 4 seeds."),
 "BAT-0027":("Varredura","Predação","Regime","k/n reprodutoras","Errou","Firme","3 → 3/4; 3,25 → 1/4. Entre 3 e 3,5 a seed decide."),
 "BAT-0028":("Duelo","Mente","Cérebro","pareado por seed","Acertou","Caiu","Sensor grátis: média 5,4 contra 3,9. Não replicou com seeds novas (BAT-0034)."),
 "BAT-0029":("Varredura","Luz","População","média por condição","Acertou","Caiu","Ótimo de velocidade perto de 0,1 a 100 mil. Benefício não durou (BAT-0031)."),
 "BAT-0030":("Censo","Predação","Regime","k/n reprodutoras","Errou","Firme","Custo 3: 6 de 8 reprodutoras. Somando a 0027: 9 de 12."),
 "BAT-0031":("Esticada","Luz","Sobrevivência","k/n vivas","Errou","Firme","Sol a 0,1 em 1.500 a 300 mil: 2/4 vivas (eram 4/4 a 100 mil). Derruba o refúgio."),
 "BAT-0032":("Duelo","Luz","Sobrevivência","k/n vivas","Errou","Indício","Placa 2.000: parado 3/4 vivas; andando 1/4."),
 "BAT-0033":("Duelo","Mente","Cérebro","pareado com controle emprestado","Em parte","Caiu","Sensor e mente grátis: 7,1 sensores (fábrica 3,9). Não replicou nas seeds 175–178 (BAT-0037)."),
 "BAT-0034":("Réplica","Mente","Cérebro","pareado por seed","Errou","Firme","Sensor grátis 6,0 contra fábrica 6,2: derrubou a BAT-0028."),
 "BAT-0035":("Esticada","Luz","Sobrevivência","k/n vivas (controle)","Acertou","Firme","Sol parado em 1.500 a 300 mil: 2/4 vivas, igual ao andando."),
 "BAT-0036":("Duelo","Mente","Cérebro","pareado com controle emprestado","Errou","Indício","Mente grátis: média 6,4 contra 5,0; 5 de 8 seeds subiram. Efeito menor que a variação entre seeds."),
 "BAT-0037":("Réplica","Mente","Cérebro","pareado com controle emprestado","Errou","Firme","Sensor e mente grátis: 6,3 contra 6,2. Derrubou a BAT-0033."),
}
CAMPOS = ("familia","eixo","fenomeno","prova","veredito","selo","resultado")

def mundo(d):
    e = d.get("experimento", {}); pl = e.get("placas", [])
    envs = [p.get("env", {}) for p in pl]
    lado = e.get("lado")
    mexidos = {}
    e0 = envs[0] if envs else {}
    mb = abs(e0.get("dc_division", 0) - 0.2) < 1e-4 and abs(e0.get("membrane_min_colony", 0) - 30) < 1e-4
    base = PADRAO_MB if mb else PADRAO
    for k, ap in APELIDO.items():
        vals = sorted({x.get(k) for x in envs if x.get(k) is not None}, key=str)
        if not vals: continue
        if len(vals) > 1 or (base.get(k) is not None and abs(vals[0]-base[k]) > 1e-4) or (base.get(k) is None and k=="sun_spot_radius"):
            mexidos[ap] = [round(v,4) if isinstance(v,float) else v for v in vals]
    seeds = sorted({p.get("seed") for p in pl}, key=lambda s: int(s))
    conds = max(1, len(pl) // max(1, len(seeds)))
    bioma = BIOMA.get(int(lado), f"Placa {int(lado)}") if lado else "Placa 300 (formato antigo)"
    if mb: bioma += " · regras 'muito bom'"
    return {"bioma": bioma, "lado": lado, "fundadoras": e.get("celulas"),
            "colonias_fito": e.get("fitos"), "aquecer": e.get("aquecer"),
            "botoes_mexidos": mexidos, "seeds": seeds, "n_seeds": len(seeds),
            "n_condicoes": conds, "n_placas": len(pl),
            "ticks": d.get("conclusao", {}).get("ate_tick")}

def main(lab, saida):
    fs = sorted(glob.glob(os.path.join(lab, "*", "BAT-*.json")) + glob.glob(os.path.join(lab, "estudos", "*", "baterias", "BAT-*.json")))
    fs += [os.path.join(lab, "baterias", n) for n in ("bateria-0-calibracao.json", "h4-divisao-mais-cara.json")]
    out = []
    for f in fs:
        if not os.path.exists(f): continue
        d = json.load(open(f, encoding="utf-8"))
        bid = d.get("id") or ("H4" if "h4" in f else "bateria-0")
        tx = d.get("taxonomia")
        if not tx and bid in LEGADO:
            tx = dict(zip(CAMPOS, LEGADO[bid]))
        tx = tx or {}
        m = mundo(d)
        mx = " ".join(f"{k} {'/'.join(str(v) for v in vs)}" for k, vs in m["botoes_mexidos"].items())
        codigo = f"{m['bioma']}" + (f" + {mx}" if mx else "")
        out.append({"id": bid, "arquivo": os.path.relpath(f, lab), "nome": d.get("nome"),
                    "tese_antiga": d.get("tese"), "pergunta": d.get("pergunta"),
                    "previsao": d.get("previsao"), **{k: tx.get(k) for k in CAMPOS},
                    "mundo": m, "codigo_mundo": codigo})
    json.dump(out, open(saida, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print(len(out), "baterias ->", saida)

if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
