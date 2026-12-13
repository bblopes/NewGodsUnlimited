# BAT-0019 · Sol que anda (v5, com réplicas)

**Pergunta:** Com réplicas, o sol andando devagar (0,1) mata mais placas que o sol parado?

**Previsão:** Parado: 3 ou 4 das 4 vivas. Andando 0,1: 2 ou menos vivas, e as vivas com mais sensores lidos.

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Rodada curta: 100 mil ticks (sugestão do Lopes: iterar rápido e só depois esticar).
- Pelo menos 4 seeds por condição: na rodada 2 a mesma condição deu viva numa seed e morta na outra, então uma seed só não decide nada.
- Na BAT-0013, 0,1 ficou vivo nas 2 seeds e 0,05 morreu nas 2: o resultado parece ruído, por isso 4 seeds.

**Nota de quem encerrou:** Rodada 3 do loop (Claude) · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49142311796

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T17:44:53Z a 2026-12-13T17:51:37Z, até o tick **100000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · sol parado · seed 191 | 32 | 4802 | 4790 (1034 / 81 / 3675) | 1167 | 97 | 0.0 → 9.8 | 0.0 → 8.9 | 0% → 10% | `441e9109c0d99342` |
| 2 · sol parado · seed 192 | 47 | 9409 | 9382 (5597 / 39 / 3746) | 1034 | 66 | 0.0 → 10.0 | 0.0 → 8.3 | 0% → 25% | `f5a6d1061d0d3ba1` |
| 3 · sol parado · seed 193 | 171 | 19390 | 19239 (17787 / 69 / 1383) | 451 | 247 | 0.0 → 8.4 | 0.0 → 5.1 | 0% → 96% | `319349d46cde4724` |
| 4 · sol parado · seed 194 | 341 | 23246 | 22925 (15428 / 342 / 7155) | 1001 | 282 | 0.0 → 3.0 | 0.0 → 2.2 | 0% → 6% | `6d113af2c07b400c` |
| 5 · sol anda 0.1 · seed 191 | 25 | 3164 | 3159 (701 / 294 / 2164) | 1338 | 104 | 0.0 → 11.6 | 0.0 → 5.4 | 0% → 0% | `94f6b02c7236bf13` |
| 6 · sol anda 0.1 · seed 192 | 0 | 4474 | 4494 (3988 / 66 / 440) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `a5cb6414fa43713d` |
| 7 · sol anda 0.1 · seed 193 | 48 | 16057 | 16029 (8297 / 129 / 7603) | 1577 | 233 | 0.0 → 8.1 | 0.0 → 7.4 | 0% → 20% | `61088be78cdc97d3` |
| 8 · sol anda 0.1 · seed 194 | 0 | 16465 | 16485 (16156 / 66 / 263) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `28f7cff34940f37b` |
