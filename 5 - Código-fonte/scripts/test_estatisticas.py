"""python3 test_estatisticas.py: a Placa e o Sandbox dão a mesma leitura, e as contas batem."""
import argparse, json, tempfile, unittest
from pathlib import Path

import estatisticas as e


def historia(n=60):
    """Placa que lê 8 sensores até o tick 30.000, depois 3, e então só se divide."""
    linhas = []
    for t in range(n):
        tarde = t >= 30
        motores = [0.0] * 9
        motores[e.REPRODUZIR], motores[e.FAGOCITAR] = (1.0, 0.0) if tarde else (0.5, 0.4)
        linhas.append({"tick": t * 1000, "vivas": 100, "geracao_max": t, "mortes": t * 10, "mortes_fagocitose": min(t, 30) * 8,
                       "sensores_lidos": 3.0 if tarde else 8.0, "motores": motores, "ativacao": motores,
                       "com_alvo": [m / 2 for m in motores], "ganho_da_caca": 0.3, "custo_da_caca": 0.1, "retrato": None})
    return linhas


def como_sandbox(linhas):
    """A mesma história nos contadores acumulados da telemetria."""
    ct, soma, saida = 0.0, {}, []
    for i, x in enumerate(linhas):
        c = 100_000.0 if i else 0.0
        ct += c
        for k, v in (("beh_active", x["motores"]), ("beh_activation", x["ativacao"]), ("beh_effective", x["com_alvo"])):
            soma[k] = [a + b * c for a, b in zip(soma.get(k, [0.0] * 9), v)]
        for k, v in (("beh_sensors_read", x["sensores_lidos"]), ("ledger_prey", x["ganho_da_caca"]), ("ledger_suction", x["custo_da_caca"])):
            soma[k] = soma.get(k, 0.0) + v * c
        saida.append({"tick": x["tick"], "population": x["vivas"], "max_generation": x["geracao_max"], "deaths_total": x["mortes"],
                      "deaths_phagocytosis": x["mortes_fagocitose"], "beh_cell_ticks": ct, **soma})
    return saida


class Testes(unittest.TestCase):
    def test_placa_e_sandbox_dao_a_mesma_leitura(self):
        placa = e.resumir(historia())
        with tempfile.TemporaryDirectory() as pasta:
            Path(pasta, "manifesto.json").write_text('{"seed": 7}', encoding="utf-8")
            linhas = "\n".join(json.dumps(x) for x in como_sandbox(historia()))
            Path(pasta, "telemetria.jsonl").write_text(linhas + '\n{"tick": 1, "cort', encoding="utf-8")
            sandbox, = e.mundo_do_sandbox(Path(pasta))
        self.assertEqual(sandbox["seed"], "7")
        for k, v in placa.items():
            self.assertAlmostEqual(sandbox[k], v, 4, k) if isinstance(v, float) else self.assertEqual(sandbox[k], v, k)

    def test_controle_repetido_continua_na_comparacao(self):
        with tempfile.TemporaryDirectory() as pasta:
            for nome in ("a", "b"):
                placa = Path(pasta, nome, "placas", "01")
                placa.mkdir(parents=True)
                (placa / "indicadores.jsonl").write_text("\n".join(json.dumps(x) for x in historia()), encoding="utf-8")
                (placa.parents[1] / "manifesto.json").write_text(json.dumps(
                    {"bateria_id": nome, "placas": [{"indice": 1, "rotulo": "c · seed 1", "seed": "1", "hash": "h"}]}), encoding="utf-8")
            saida = Path(pasta, "t.jsonl")
            e.tabela(argparse.Namespace(pastas=[pasta], saida=saida))
            self.assertEqual([(x["bateria"], x["repetido"]) for x in e.ler_jsonl(saida)], [("a", False), ("b", True)])

    def test_historia_acha_as_viradas(self):
        r = e.resumir(historia())
        self.assertEqual((r["regime"], r["virou_reprodutora"], r["cerebro_caiu"]), ("reprodutora", 30000, 30000))
        self.assertEqual(r["queda"], [8.0, 3.0])
        self.assertIsNone(e.maior_queda([{"tick": t, "sensores_lidos": 5 + t % 2} for t in range(50)]))

    def test_especies_so_aparecem_onde_existem(self):
        uma = lambda vivas, births: {"vivas": vivas, "contas": {"births": births}}
        base = {"faixa_nos": [0] * 5, "colonias": 0}
        linhas = historia()
        linhas[-1]["retrato"] = {**base, "vegetarianos": uma(90, 40), "canibais": uma(0, 3)}
        r = e.resumir(linhas)
        self.assertEqual((r["vegetarianos"], r["canibais"]), (90, 0))
        linhas[-1]["retrato"] = {**base, "vegetarianos": uma(0, 0), "canibais": uma(0, 0)}
        self.assertNotIn("canibais", e.resumir(linhas))

    def test_contas_conhecidas(self):
        lo, hi = e.wilson(5, 10)
        self.assertAlmostEqual(lo, 0.2366, 3)
        self.assertAlmostEqual(hi, 0.7634, 3)
        self.assertEqual(e.p_dos_pares([1, 1, 1, 1, 1]), 2 / 32)
        # Tabelas do teste t: 64 por grupo para meio desvio, 17 para um; 34 pares para meio desvio.
        self.assertEqual([e.seeds_necessarias(1, 0.5), e.seeds_necessarias(1, 1), e.seeds_necessarias(1, 0.5, pareado=True)], [64, 17, 34])


if __name__ == "__main__":
    unittest.main()
