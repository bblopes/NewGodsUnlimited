#!/usr/bin/env python3
"""V13.6.12: uma tabela só para todos os mundos, da Placa de Petri e do Sandbox.

    python3 -I estatisticas.py tabela <pasta>... --saida mundos.jsonl
    python3 -I estatisticas.py comparar mundos.jsonl --bateria BAT-0038 [--medida sensores]
    python3 -I estatisticas.py quantas --dp 2.65 --diferenca 2

`tabela` procura, dentro das pastas dadas, execuções da Placa (manifesto.json e
placas/NN/indicadores.jsonl) e gravações do Sandbox (telemetria.jsonl). Cada
mundo vira uma linha, com as mesmas medidas e a mesma definição de regime:

  morta         nenhuma célula viva no fim
  reprodutora   Reproduzir ligado em 90% ou mais das células-tick
  canibal       metade ou mais das mortes foi por fagocitose
  mista         o resto

Tudo é medido na janela final (os últimos 20% da história). A história inteira
entra em duas colunas: `virou_reprodutora`, o tick a partir do qual ficou em 90%
até o fim, e `cerebro_caiu`, o tick da maior queda duradoura de sensores lidos.

`comparar` dá a margem de erro de 95% de cada número (bootstrap para médias,
Wilson para proporções) e compara as condições seed por seed com a primeira.
`quantas` diz quantas seeds por condição a pergunta precisa. Só biblioteca padrão.
"""
import argparse, json, math, random, sys
from pathlib import Path
from statistics import NormalDist, mean, stdev

JANELA = 0.20
REPRODUZIR, FAGOCITAR = 1, 2
LIMIAR_REPRODUTORA, LIMIAR_CANIBAL = 0.9, 0.5
MEDIDAS = ["vivas", "sensores", "nos", "reproduzir", "fagocitar", "predacao", "precisao", "lucro_da_caca", "invasoras", "vegetarianos", "canibais"]


def ler_jsonl(caminho):
    """Linhas válidas; uma última linha cortada (o app fechou no meio) é ignorada."""
    linhas = []
    with open(caminho, encoding="utf-8") as f:
        for texto in f:
            try:
                linhas.append(json.loads(texto))
            except json.JSONDecodeError:
                continue
    return linhas


def do_sandbox(amostras):
    """Amostras do Sandbox (acumuladas) no formato dos indicadores da Placa (por janela)."""
    saida = []
    for a, b in zip([None] + amostras, amostras):
        d = (lambda k, i=None: 0.0) if a is None else (
            lambda k, i=None: (b[k] - a[k]) if i is None else (b[k][i] - a[k][i]))
        # Voltar um checkpoint zera os contadores: esse intervalo não é medido.
        ct = d("beh_cell_ticks")
        por = (lambda v: v / ct) if ct > 0 else (lambda v: 0.0)
        linha = {
            "tick": b["tick"], "vivas": b["population"], "geracao_max": b.get("max_generation", 0),
            "mortes": b["deaths_total"],
            "mortes_fagocitose": b.get("deaths_phagocytosis", 0),
            "sensores_lidos": por(d("beh_sensors_read")),
            "motores": [por(d("beh_active", i)) for i in range(9)],
            "ativacao": [por(d("beh_activation", i)) for i in range(9)],
            "com_alvo": [por(d("beh_effective", i)) for i in range(9)],
            "ganho_da_caca": por(d("ledger_prey")), "custo_da_caca": por(d("ledger_suction")),
            "retrato": b.get("retrato"), "invasoras": b.get("invasoras"), "medida": ct > 0,
        }
        saida.append(linha)
    return saida


def virou_reprodutora(linhas):
    """Tick a partir do qual Reproduzir fica em 90% até o fim (None: não ficou)."""
    desde = None
    for x in linhas:
        if x["motores"][REPRODUZIR] >= LIMIAR_REPRODUTORA:
            desde = x["tick"] if desde is None else desde
        else:
            desde = None
    return desde


def maior_queda(linhas):
    """(tick, antes, depois) do corte que melhor separa a história em dois patamares
    de sensores lidos, se o segundo for menor em pelo menos 1 sensor e o corte
    explicar metade da variação. Senão, None."""
    v = [x["sensores_lidos"] for x in linhas]
    n, minimo = len(v), max(3, len(v) // 20)
    if n < 2 * minimo:
        return None
    total, media = sum(v), sum(v) / n
    variacao = sum((x - media) ** 2 for x in v)
    melhor, soma = (0.0, None), 0.0
    for i in range(1, n):
        soma += v[i - 1]
        if minimo <= i <= n - minimo:
            antes, depois = soma / i, (total - soma) / (n - i)
            explica = i * (n - i) / n * (antes - depois) ** 2
            if explica > melhor[0]:
                melhor = (explica, (linhas[i]["tick"], antes, depois))
    explica, corte = melhor
    if corte is None or corte[1] - corte[2] < 1 or explica < 0.5 * variacao:
        return None
    return corte


def resumir(linhas):
    """As medidas de um mundo, iguais para a Placa e o Sandbox."""
    # A primeira amostra é a fundação: ainda não houve janela para medir.
    linhas = [x for i, x in enumerate(linhas) if x.get("medida", i > 0 or len(linhas) == 1)] or linhas[-1:]
    fim = linhas[-1]
    corte = linhas[0]["tick"] + (fim["tick"] - linhas[0]["tick"]) * (1 - JANELA)
    janela = [x for x in linhas if x["tick"] >= corte]
    ini = janela[0]
    media = lambda f: mean(f(x) for x in janela)
    mortes = fim["mortes"] - ini["mortes"]
    r = {
        "tick": fim["tick"], "vivas": fim["vivas"], "geracao_max": fim.get("geracao_max"),
        "sensores": media(lambda x: x["sensores_lidos"]),
        # A gravação do Sandbox só traz os neurônios pela célula do meio.
        "nos": media(lambda x: x["nos_ativos"]) if "nos_ativos" in fim else None,
        "reproduzir": media(lambda x: x["motores"][REPRODUZIR]),
        "fagocitar": media(lambda x: x["motores"][FAGOCITAR]),
        "predacao": (fim["mortes_fagocitose"] - ini["mortes_fagocitose"]) / mortes if mortes > 0 else 0.0,
        "precisao": None, "lucro_da_caca": None,
        # Parte das vivas que descende da fundadora invasora, no fim (V13.7.0).
        "invasoras": fim.get("invasoras"),
    }
    if fim["vivas"] == 0:
        r["regime"] = "morta"
    elif r["reproduzir"] >= LIMIAR_REPRODUTORA:
        r["regime"] = "reprodutora"
    elif r["predacao"] >= LIMIAR_CANIBAL:
        r["regime"] = "canibal"
    else:
        r["regime"] = "mista"
    # Medidas da V13.6.12: ausentes nas execuções antigas.
    if "com_alvo" in fim:
        ativacao = sum(x["ativacao"][FAGOCITAR] for x in janela)
        r["precisao"] = sum(x["com_alvo"][FAGOCITAR] for x in janela) / ativacao if ativacao > 0 else None
        r["lucro_da_caca"] = media(lambda x: x["ganho_da_caca"] - x["custo_da_caca"])
    retrato = fim.get("retrato")
    # As duas espécies (V13.8.0). Placa sem espécie fica sem valor, não com zero.
    especies = {k: (retrato or {}).get(k) for k in ("vegetarianos", "canibais")}
    if all(especies.values()) and any(e["vivas"] or e["contas"]["births"] for e in especies.values()):
        r.update({k: e["vivas"] for k, e in especies.items()})
        r["especies"] = especies
    if retrato and (retrato["faixa_nos"][4] > 0 or retrato["colonias"] > 0):
        r["sensores_um_a_um"] = retrato["sensores"]
        r["faixa_sensores"], r["faixa_nos"] = retrato["faixa_sensores"], retrato["faixa_nos"]
        r["colonias"], r["colonias_com_membrana"] = retrato["colonias"], retrato["colonias_com_membrana"]
        if r["nos"] is None:
            r["nos"] = retrato["faixa_nos"][2]
    r["virou_reprodutora"] = virou_reprodutora(linhas) if fim["vivas"] else None
    vivas = [x for x in linhas if x["vivas"] > 0]
    queda = maior_queda(vivas)
    r["cerebro_caiu"], r["queda"] = (queda[0], [round(queda[1], 2), round(queda[2], 2)]) if queda else (None, None)
    return {k: round(v, 5) if isinstance(v, float) else v for k, v in r.items()}


def mundos_da_placa(pasta):
    manifesto = json.loads((pasta / "manifesto.json").read_text(encoding="utf-8"))
    for p in manifesto["placas"]:
        linhas = ler_jsonl(pasta / "placas" / f"{p['indice']:02d}" / "indicadores.jsonl")
        if linhas:
            yield {"origem": "placa", "execucao": pasta.name, "bateria": manifesto.get("bateria_id"),
                   "condicao": p["rotulo"].split(" · seed")[0], "placa": p["indice"], "seed": str(p["seed"]),
                   "hash": p.get("hash"), "encerrado_por": manifesto.get("encerrado_por"), **resumir(linhas)}


def mundo_do_sandbox(pasta):
    amostras = [a for a in ler_jsonl(pasta / "telemetria.jsonl") if "beh_cell_ticks" in a]
    if len(amostras) < 2:
        return
    manifesto = json.loads((pasta / "manifesto.json").read_text(encoding="utf-8"))
    seed = manifesto.get("seed")
    yield {"origem": "sandbox", "execucao": pasta.name, "bateria": None, "condicao": "sandbox", "placa": None,
           "seed": None if seed is None else str(seed), "hash": None, "encerrado_por": None, **resumir(do_sandbox(amostras))}


def tabela(args):
    vistos, linhas = set(), []
    for raiz in args.pastas:
        for m in sorted(Path(raiz).rglob("manifesto.json")):
            pasta = m.parent
            try:
                novos = list(mundo_do_sandbox(pasta) if (pasta / "telemetria.jsonl").exists() else
                             mundos_da_placa(pasta) if (pasta / "placas").is_dir() else [])
            except (KeyError, IndexError, OSError, json.JSONDecodeError) as e:
                print(f"ignorada: {pasta.name} ({type(e).__name__}: {e})", file=sys.stderr)
                continue
            for x in novos:
                # O mesmo mundo rodado de novo fica, marcado: ele pode ser o
                # controle de outra bateria. Quem junta tudo é que não o repete.
                chave = (x["hash"], x["seed"], x["tick"]) if x["hash"] else (x["execucao"],)
                x["repetido"] = chave in vistos
                vistos.add(chave)
                linhas.append(x)
    with open(args.saida, "w", encoding="utf-8") as f:
        for x in linhas:
            f.write(json.dumps(x, ensure_ascii=False) + "\n")
    print(f"{len(linhas)} mundos em {args.saida} ({sum(x['repetido'] for x in linhas)} repetidos)")


def wilson(k, n, z=1.96):
    if n == 0:
        return 0.0, 1.0
    p, d = k / n, 1 + z * z / n
    centro = (p + z * z / (2 * n)) / d
    margem = z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n)) / d
    return max(0.0, centro - margem), min(1.0, centro + margem)


def bootstrap(valores, sorteios=4000):
    """Intervalo de 95% da média. Seed fixa: a mesma tabela dá o mesmo intervalo."""
    if len(valores) < 2:
        return None
    rnd = random.Random(1)
    medias = sorted(mean(rnd.choices(valores, k=len(valores))) for _ in range(sorteios))
    return medias[int(0.025 * sorteios)], medias[int(0.975 * sorteios) - 1]


def p_dos_pares(diferencas, sorteios=20000):
    """p bicaudal trocando o sinal das diferenças ao acaso (exato até 14 pares)."""
    n, obs = len(diferencas), abs(sum(diferencas)) - 1e-12
    if n <= 14:
        extremos = sum(abs(sum(d if m >> i & 1 else -d for i, d in enumerate(diferencas))) >= obs for m in range(1 << n))
        return extremos / (1 << n)
    rnd = random.Random(1)
    return (1 + sum(abs(sum(d if rnd.random() < 0.5 else -d for d in diferencas)) >= obs for _ in range(sorteios))) / (sorteios + 1)


def num(v):
    return f"{v:.0f}" if abs(v) >= 100 else f"{v:.3g}"


def comparar(args):
    linhas = [x for x in ler_jsonl(args.tabela) if not args.bateria or x["bateria"] in args.bateria]
    grupos, vistos = {}, set()
    for x in linhas:
        g = ("" if args.juntar else x["bateria"] or x["origem"], x["condicao"])
        # Dentro de uma condição, o mesmo mundo conta uma vez só.
        chave = (g, x["hash"], x["seed"], x["tick"]) if x["hash"] else (g, x["execucao"])
        if chave not in vistos:
            vistos.add(chave)
            grupos.setdefault(g, []).append(x)
    if not grupos:
        print("Nenhum mundo nessa seleção.")
        return 1
    # Só mundos com a mesma duração se comparam.
    if len({x["tick"] for x in linhas if x["regime"] != "morta"}) > 1:
        print("Aviso: há mundos com durações diferentes nesta comparação.\n")
    print("Intervalos de 95%. Médias só entre os mundos vivos.\n")
    print("| Condição | mundos | mortas | reprodutoras | " + " | ".join(args.medida) + " |")
    print("|---" * (4 + len(args.medida)) + "|")
    nome = lambda g: f"{g[0]} · {g[1]}" if len({b for b, _ in grupos}) > 1 else g[1]
    for g, xs in grupos.items():
        n, k = len(xs), sum(x["regime"] == "reprodutora" for x in xs)
        lo, hi = wilson(k, n)
        celulas = []
        for m in args.medida:
            v = [x[m] for x in xs if x["regime"] != "morta" and x.get(m) is not None]
            ic = bootstrap(v)
            celulas.append("—" if not v else num(mean(v)) + (f" ({num(ic[0])} a {num(ic[1])})" if ic else ""))
        print(f"| {nome(g)} | {n} | {sum(x['regime'] == 'morta' for x in xs)} | {k} ({lo:.0%} a {hi:.0%}) | " + " | ".join(celulas) + " |")
    base, *outras = grupos
    if not outras:
        return 0
    print(f"\n## Seed por seed, contra «{nome(base)}»\n")
    print("| Condição | medida | pares | diferença média | subiu em | p |\n|---|---|---|---|---|---|")
    vivos = lambda g, m: {x["seed"]: x[m] for x in grupos[g] if x["regime"] != "morta" and x["seed"] and x.get(m) is not None}
    testes = 0
    for g in outras:
        for m in args.medida:
            a, b = vivos(base, m), vivos(g, m)
            d = [b[s] - a[s] for s in sorted(a.keys() & b.keys())]
            if len(d) < 2:
                continue
            testes += 1
            ic = bootstrap(d)
            print(f"| {nome(g)} | {m} | {len(d)} | {num(mean(d))} ({num(ic[0])} a {num(ic[1])}) | {sum(x > 0 for x in d)} de {len(d)} | {p_dos_pares(d):.3f} |")
    if testes > 1:
        print(f"\nSão {testes} comparações: só vale como achado p abaixo de {0.05 / testes:.4f}; o resto é indício.")


def seeds_necessarias(dp, diferenca, poder=0.8, pareado=False):
    """Seeds por condição para enxergar `diferenca` em `poder` das vezes, a 5%."""
    z = NormalDist().inv_cdf
    n = (1 if pareado else 2) * ((z(0.975) + z(poder)) * dp / diferenca) ** 2
    # A aproximação normal erra para menos com poucas seeds: soma a correção do t.
    return math.ceil(n + z(0.975) ** 2 / (2 if pareado else 4))


def quantas(args):
    dp = args.dp
    if args.tabela:
        v = [x[args.medida] for x in ler_jsonl(args.tabela) if x["regime"] != "morta" and not x.get("repetido") and x.get(args.medida) is not None
             and (not args.bateria or x["bateria"] in args.bateria) and (not args.condicao or x["condicao"] == args.condicao)]
        if len(v) < 3:
            print("Preciso de pelo menos 3 mundos para medir a variação.")
            return 1
        dp = stdev(v)
        print(f"{len(v)} mundos: {args.medida} varia {dp:.3g} (desvio-padrão) de seed para seed.")
    if not dp or args.diferenca <= 0:
        print("Diga --dp ou --tabela, com --diferenca maior que zero.")
        return 1
    n = seeds_necessarias(dp, args.diferenca, args.poder, args.pareado)
    print(f"{n} seeds por condição para enxergar uma diferença de {args.diferenca:g} em {args.poder:.0%} das vezes.")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(required=True)
    t = sub.add_parser("tabela", help="junta tudo numa tabela só")
    t.add_argument("pastas", nargs="+")
    t.add_argument("--saida", default="mundos.jsonl")
    t.set_defaults(f=tabela)
    c = sub.add_parser("comparar", help="condições com margem de erro, seed por seed")
    c.add_argument("tabela")
    c.add_argument("--bateria", nargs="+")
    c.add_argument("--juntar", action="store_true", help="condições de mesmo nome em baterias diferentes viram uma só")
    c.add_argument("--medida", nargs="+", choices=MEDIDAS, default=["vivas", "sensores", "fagocitar"])
    c.set_defaults(f=comparar)
    q = sub.add_parser("quantas", help="quantas seeds por condição a pergunta precisa")
    q.add_argument("--dp", type=float, help="desvio-padrão entre seeds")
    q.add_argument("--tabela", help="mede o desvio-padrão desta tabela")
    q.add_argument("--bateria", nargs="+")
    q.add_argument("--condicao")
    q.add_argument("--medida", choices=MEDIDAS, default="sensores")
    q.add_argument("--diferenca", type=float, required=True)
    q.add_argument("--poder", type=float, default=0.8)
    q.add_argument("--pareado", action="store_true", help="--dp é o das diferenças seed por seed")
    q.set_defaults(f=quantas)
    args = p.parse_args()
    return args.f(args) or 0


if __name__ == "__main__":
    sys.exit(main())
