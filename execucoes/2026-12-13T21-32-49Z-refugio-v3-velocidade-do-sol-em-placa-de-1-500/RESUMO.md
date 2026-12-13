# BAT-0029 · Refúgio v3: velocidade do sol em placa de 1.500

**Pergunta:** O benefício do sol que anda cresce com a velocidade ou tem um ponto ótimo?

**Previsão:** Ponto ótimo perto de 0,1: com 0,05 fica entre o parado e o 0,1; com 0,2 as populações caem.

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Rodada curta: 100 mil ticks (sugestão do Lopes: iterar rápido e só depois esticar).
- Pelo menos 4 seeds por condição: na rodada 2 a mesma condição deu viva numa seed e morta na outra, então uma seed só não decide nada.
- Mesma placa, mancha e densidade da BAT-0023/0025; só a velocidade muda.

**Nota de quem encerrou:** Rodada 6 · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49166663793

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T21:32:49Z a 2026-12-13T21:39:03Z, até o tick **100000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · sol anda 0.05 · seed 235 | 357 | 25535 | 25223 (22211 / 60 / 2952) | 783 | 415 | 0.0 → 4.3 | 0.0 → 4.0 | 0% → 100% | `d1143772d1141737` |
| 2 · sol anda 0.05 · seed 236 | 0 | 6703 | 6748 (3683 / 20 / 3045) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `a4bc1d4634cabc80` |
| 3 · sol anda 0.05 · seed 237 | 0 | 6053 | 6098 (2075 / 64 / 3959) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `36b663765116e19c` |
| 4 · sol anda 0.05 · seed 238 | 38 | 3880 | 3887 (1481 / 333 / 2073) | 1383 | 120 | 0.0 → 8.3 | 0.0 → 8.0 | 0% → 0% | `5d607866949da5cf` |
| 5 · sol anda 0.2 · seed 235 | 21 | 2995 | 3019 (361 / 63 / 2595) | 924 | 102 | 0.0 → 9.5 | 0.0 → 8.0 | 0% → 0% | `5ad6049e29975be7` |
| 6 · sol anda 0.2 · seed 236 | 134 | 11277 | 11188 (10372 / 267 / 549) | 614 | 129 | 0.0 → 11.8 | 0.0 → 8.0 | 0% → 75% | `0e48df205816b2ea` |
| 7 · sol anda 0.2 · seed 237 | 216 | 18616 | 18445 (17031 / 212 / 1202) | 492 | 204 | 0.0 → 3.0 | 0.0 → 3.0 | 0% → 92% | `33880660dc5ac878` |
| 8 · sol anda 0.2 · seed 238 | 24 | 3232 | 3253 (235 / 33 / 2985) | 1221 | 194 | 0.0 → 8.8 | 0.0 → 9.0 | 0% → 12% | `3c45af53008d97d6` |
