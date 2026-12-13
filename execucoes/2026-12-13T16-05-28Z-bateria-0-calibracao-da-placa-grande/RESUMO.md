# BAT-0001 · Bateria 0 · calibração da placa grande

**Pergunta:** Numa placa de 1.500 × 1.500 a população sobrevive até 300 mil ticks com as regras da run muito bom?

**Previsão:** Pelo menos 3 das 4 placas chegam ao fim com células vivas, e a população se estabiliza entre 20 e 200.

**Nota de quem encerrou:** V13.5.1: primeira BAT-0001 completa pelo gatilho · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49131717813

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T16:05:28Z a 2026-12-13T17:06:49Z, até o tick **300000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 39 | 19262 | 19228 (3814 / 3857 / 11557) | 1410 | 271 | 0.0 → 5.7 | 0.0 → 5.5 | 0% → 5% | `750d27cbb4effae2` |
| 2 | 0 | 4316 | 4321 (935 / 112 / 3274) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `85b07890baa092cd` |
| 3 | 87 | 13387 | 13305 (1390 / 1415 / 10500) | 2724 | 253 | 0.0 → 8.0 | 0.0 → 5.9 | 0% → 0% | `bf059d6a00f6a972` |
| 4 | 108 | 9444 | 9341 (1701 / 1505 / 6135) | 4060 | 116 | 0.0 → 0.4 | 0.0 → 0.4 | 0% → 3% | `9d6b760a145097b2` |
