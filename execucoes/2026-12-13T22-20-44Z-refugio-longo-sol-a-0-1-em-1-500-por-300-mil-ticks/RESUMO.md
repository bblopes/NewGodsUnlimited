# BAT-0031 · Refúgio longo: sol a 0,1 em 1.500 por 300 mil ticks

**Pergunta:** As populações alimentadas pelo sol que anda continuam grandes no longo prazo?

**Previsão:** Sim: as 4 vivas no tick 300 mil, média acima de 200 células.

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Rodada curta: 100 mil ticks (sugestão do Lopes: iterar rápido e só depois esticar).
- Pelo menos 4 seeds por condição: na rodada 2 a mesma condição deu viva numa seed e morta na outra, então uma seed só não decide nada.
- Até o tick 100 mil deve repetir a BAT-0025 (mesmas seeds e condição).

**Nota de quem encerrou:** Rodada 7 · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49171734019

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T22:20:44Z a 2026-12-13T22:39:20Z, até o tick **300000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · sol anda 0.1 · seed 235 | 0 | 50066 | 50111 (44549 / 80 / 5482) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `a518bb044ae8ced7` |
| 2 · sol anda 0.1 · seed 236 | 223 | 61460 | 61282 (58811 / 261 / 2210) | 963 | 997 | 0.0 → 2.3 | 0.0 → 2.4 | 0% → 65% | `ed87e05bc739e571` |
| 3 · sol anda 0.1 · seed 237 | 0 | 68106 | 68151 (67343 / 54 / 754) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `2d1a9985981d33e2` |
| 4 · sol anda 0.1 · seed 238 | 50 | 18200 | 18195 (4478 / 24 / 13693) | 1298 | 303 | 0.0 → 5.0 | 0.0 → 5.9 | 0% → 44% | `fa40d2c06708db10` |
