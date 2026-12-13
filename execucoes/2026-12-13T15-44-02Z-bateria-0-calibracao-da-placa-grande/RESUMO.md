# BAT-0001 · Bateria 0 · calibração da placa grande

**Pergunta:** Numa placa de 1.500 × 1.500 a população sobrevive até 300 mil ticks com as regras da run muito bom?

**Previsão:** Pelo menos 3 das 4 placas chegam ao fim com células vivas, e a população se estabiliza entre 20 e 200.

**Nota de quem encerrou:** Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49129456500

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T15:44:02Z a 2026-12-13T15:52:02Z, até o tick **40000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 48 | 1508 | 1465 (739 / 222 / 504) | 991 | 29 | 0.0 → 9.5 | 0.0 → 7.1 | 0% → 51% | `e00b50e3f5f269d2` |
| 2 | 24 | 1991 | 1972 (474 / 74 / 1424) | 815 | 24 | 0.0 → 8.6 | 0.0 → 8.7 | 0% → 59% | `48dad8412034ddc7` |
| 3 | 56 | 1076 | 1025 (342 / 74 / 609) | 1380 | 27 | 0.0 → 9.6 | 0.0 → 9.5 | 0% → 25% | `cd63784b0ac65aa8` |
| 4 | 74 | 1085 | 1016 (638 / 88 / 290) | 1271 | 31 | 0.0 → 6.3 | 0.0 → 8.0 | 0% → 43% | `0178430f8a3e9a5e` |
