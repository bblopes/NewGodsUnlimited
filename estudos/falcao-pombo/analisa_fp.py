#!/usr/bin/env python3
"""Leitura Falcão-Pombo de uma execução do ngu-placa (só biblioteca padrão).

uso: python3 -I analisa_fp.py <pasta-da-execucao> [--json saida.json]

A pasta é a que o `ngu-placa rodar --saida` cria: bateria.json, manifesto.json
e placas/NN/indicadores.jsonl. Agrupa as placas por condição (o rótulo antes de
" · seed") e calcula, na janela final (últimos 20% das amostras):

  f_falcao   fração das células com Fagocitar ligado (motores[2])
  pred       parte das mortes da janela causada por fagocitose
  eficiencia mortes por fagocitose por 1.000 célula-ticks de Fagocitar ligado
             (quanto o falcão acerta por energia gasta: a "precisão")
  rep        fração com Reproduzir ligado (motores[1])
  sensores   sensores lidos por célula;  nos  nós ativos por célula
  regime     morta | reprodutor (rep >= 0,9 e vivas >= 500) | canibal (pred >= 0,5) | misto

Por condição: mediana e quartis, proporção de regimes com intervalo de Wilson
95%, e Mann-Whitney (exato por permutação) contra a primeira condição.
Na varredura, Spearman entre o fator numérico do rótulo e cada medida.
"""
import json, math, os, re, sys, itertools, random
from pathlib import Path

JANELA = 0.20
I_REP, I_FAG = 1, 2


def ler_jsonl(p):
    with open(p, encoding="utf-8") as f:
        return [json.loads(l) for l in f if l.strip()]


def placa(linhas):
    n = len(linhas)
    ini = linhas[max(0, int(n * (1 - JANELA)) - 1)]
    fim = linhas[-1]
    jan = linhas[int(n * (1 - JANELA)):]
    vivas = fim["vivas"]
    mortes = fim["mortes"] - ini["mortes"]
    fag = fim["mortes_fagocitose"] - ini["mortes_fagocitose"]
    ticks_fag = 0.0
    for a, b in zip(jan, jan[1:]):
        ticks_fag += b["motores"][I_FAG] * b["vivas"] * (b["tick"] - a["tick"])
    media = lambda k, i=None: (sum((x[k][i] if i is not None else x[k]) for x in jan) / len(jan)) if jan else 0.0
    r = {
        "tick": fim["tick"], "vivas": vivas,
        "f_falcao": media("motores", I_FAG), "rep": media("motores", I_REP),
        "pred": fag / mortes if mortes else 0.0,
        "eficiencia": 1000 * fag / ticks_fag if ticks_fag else 0.0,
        "sensores": media("sensores_lidos"), "nos": media("nos_ativos"),
        "geracao_max": fim["geracao_max"],
    }
    if vivas == 0:
        r["regime"] = "morta"
    elif r["rep"] >= 0.9 and vivas >= 500:
        r["regime"] = "reprodutor"
    elif r["pred"] >= 0.5:
        r["regime"] = "canibal"
    else:
        r["regime"] = "misto"
    return r


def quartis(v):
    v = sorted(v)
    if not v:
        return (None, None, None)
    q = lambda p: v[min(len(v) - 1, max(0, round(p * (len(v) - 1))))]
    return (q(0.25), q(0.5), q(0.75))


def wilson(k, n, z=1.96):
    if n == 0:
        return (0.0, 1.0)
    p = k / n
    d = 1 + z * z / n
    c = (p + z * z / (2 * n)) / d
    m = z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n)) / d
    return (max(0.0, c - m), min(1.0, c + m))


def mann_whitney_p(a, b, sorteios=20000):
    """p bicaudal por permutação da diferença de postos médios."""
    if not a or not b:
        return None
    tudo = a + b
    ordem = sorted(range(len(tudo)), key=lambda i: tudo[i])
    postos = [0.0] * len(tudo)
    i = 0
    while i < len(ordem):
        j = i
        while j + 1 < len(ordem) and tudo[ordem[j + 1]] == tudo[ordem[i]]:
            j += 1
        for k in range(i, j + 1):
            postos[ordem[k]] = (i + j) / 2 + 1
        i = j + 1
    na = len(a)
    obs = abs(sum(postos[:na]) / na - sum(postos[na:]) / len(b))
    idx = list(range(len(tudo)))
    comb = math.comb(len(tudo), na)
    if comb <= sorteios:
        grupos = itertools.combinations(idx, na)
        total = comb
    else:
        rnd = random.Random(1)
        grupos = (rnd.sample(idx, na) for _ in range(sorteios))
        total = sorteios
    soma = sum(postos)
    cont = 0
    for g in grupos:
        sa = sum(postos[i] for i in g)
        if abs(sa / na - (soma - sa) / len(b)) >= obs - 1e-12:
            cont += 1
    return cont / total


def spearman(x, y):
    def postos(v):
        o = sorted(range(len(v)), key=lambda i: v[i]); r = [0.0] * len(v); i = 0
        while i < len(o):
            j = i
            while j + 1 < len(o) and v[o[j + 1]] == v[o[i]]:
                j += 1
            for k in range(i, j + 1):
                r[o[k]] = (i + j) / 2
            i = j + 1
        return r
    if len(x) < 3:
        return None
    rx, ry = postos(x), postos(y)
    mx, my = sum(rx) / len(rx), sum(ry) / len(ry)
    num = sum((a - mx) * (b - my) for a, b in zip(rx, ry))
    den = math.sqrt(sum((a - mx) ** 2 for a in rx) * sum((b - my) ** 2 for b in ry))
    return num / den if den else None


def numero(rotulo):
    m = re.search(r"(-?\d+(?:[.,]\d+)?)", rotulo)
    return float(m.group(1).replace(",", ".")) if m else None


def main():
    pasta = Path(sys.argv[1])
    bat = json.load(open(pasta / "bateria.json", encoding="utf-8"))
    man = json.load(open(pasta / "manifesto.json", encoding="utf-8"))
    rot = {str(p["indice"]).zfill(2): p for p in man["placas"]}
    placas_cfg = bat["experimento"]["placas"]
    grupos = {}
    linhas_saida = []
    for d in sorted((pasta / "placas").iterdir()):
        ind = d / "indicadores.jsonl"
        if not ind.exists():
            continue
        r = placa(ler_jsonl(ind))
        i = int(d.name) - 1
        rotulo = (placas_cfg[i].get("rotulo") if i < len(placas_cfg) else "") or rot.get(d.name, {}).get("rotulo", "")
        cond = rotulo.split(" · seed")[0] or "(sem rótulo)"
        r["placa"], r["condicao"], r["seed"] = d.name, cond, rot.get(d.name, {}).get("seed")
        grupos.setdefault(cond, []).append(r)
        linhas_saida.append(r)

    medidas = ["vivas", "f_falcao", "pred", "eficiencia", "sensores", "nos", "rep"]
    print(f"# {bat.get('id','?')} · {bat.get('nome','')}\n")
    print(f"Tese: {bat.get('tese')} · ticks: {man.get('ticks')} · placas: {len(linhas_saida)}\n")
    print("| Condição | n | regimes (can/rep/misto/morta) | " + " | ".join(f"{m} med [q1–q3]" for m in medidas) + " |")
    print("|---" * (3 + len(medidas)) + "|")
    resumo = {}
    for cond, rs in grupos.items():
        reg = {k: sum(1 for r in rs if r["regime"] == k) for k in ("canibal", "reprodutor", "misto", "morta")}
        cel = []
        for m in medidas:
            q1, q2, q3 = quartis([r[m] for r in rs if r["regime"] != "morta"])
            cel.append("—" if q2 is None else f"{q2:.3g} [{q1:.3g}–{q3:.3g}]")
        print(f"| {cond} | {len(rs)} | {reg['canibal']}/{reg['reprodutor']}/{reg['misto']}/{reg['morta']} | " + " | ".join(cel) + " |")
        lo, hi = wilson(reg["reprodutor"], len(rs))
        resumo[cond] = {"n": len(rs), "regimes": reg, "p_reprodutor_ic95": [round(lo, 3), round(hi, 3)]}

    conds = list(grupos)
    if len(conds) > 1:
        base = conds[0]
        print(f"\n## Mann-Whitney contra «{base}» (p bicaudal, placas vivas)\n")
        print("| Condição | " + " | ".join(medidas) + " |")
        print("|---" * (1 + len(medidas)) + "|")
        for c in conds[1:]:
            ps = []
            for m in medidas:
                a = [r[m] for r in grupos[base] if r["regime"] != "morta"]
                b = [r[m] for r in grupos[c] if r["regime"] != "morta"]
                p = mann_whitney_p(a, b)
                ps.append("—" if p is None else f"{p:.3f}")
                resumo[c].setdefault("p_vs_base", {})[m] = p
            print(f"| {c} | " + " | ".join(ps) + " |")
        xs = [(numero(c), c) for c in conds]
        if all(x is not None for x, _ in xs):
            print("\n## Spearman: fator do rótulo × medida (todas as placas vivas)\n")
            for m in medidas:
                pts = [(numero(r["condicao"]), r[m]) for r in linhas_saida if r["regime"] != "morta"]
                rho = spearman([a for a, _ in pts], [b for _, b in pts])
                print(f"- {m}: ρ = {'—' if rho is None else f'{rho:+.2f}'}")
                resumo.setdefault("_spearman", {})[m] = rho

    if "--json" in sys.argv:
        out = sys.argv[sys.argv.index("--json") + 1]
        json.dump({"bateria": bat.get("id"), "placas": linhas_saida, "condicoes": resumo},
                  open(out, "w", encoding="utf-8"), ensure_ascii=False, indent=1)


if __name__ == "__main__":
    main()
