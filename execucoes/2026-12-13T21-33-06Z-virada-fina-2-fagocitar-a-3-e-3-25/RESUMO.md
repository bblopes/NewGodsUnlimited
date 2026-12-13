# BAT-0027 · Virada fina 2: fagocitar a 3 e 3,25

**Pergunta:** A virada para o regime reprodutor acontece antes ou depois de 3?

**Previsão:** Depois: com 3, no máximo 1 de 4 reprodutora; com 3,25, 2 de 4.

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Rodada curta: 100 mil ticks (sugestão do Lopes: iterar rápido e só depois esticar).
- Pelo menos 4 seeds por condição: na rodada 2 a mesma condição deu viva numa seed e morta na outra, então uma seed só não decide nada.
- Mesmas seeds da BAT-0018, BAT-0020 e BAT-0024.
- Reprodutora = Reproduzir acima de 80%.

**Nota de quem encerrou:** Rodada 6 · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49166663793

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T21:33:06Z a 2026-12-13T21:53:33Z, até o tick **100000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · fagocitar custa 3 · seed 181 | 440 | 55603 | 55183 (26216 / 268 / 28699) | 817 | 316 | 6.0 → 4.5 | 7.0 → 3.0 | 0% → 90% | `f0f12a1ff6bde504` |
| 2 · fagocitar custa 3 · seed 182 | 941 | 52902 | 51981 (48150 / 341 / 3490) | 731 | 332 | 6.0 → 5.0 | 7.0 → 4.0 | 0% → 100% | `022e6fa072e66143` |
| 3 · fagocitar custa 3 · seed 183 | 356 | 49862 | 49526 (19493 / 166 / 29867) | 556 | 335 | 6.0 → 5.0 | 7.0 → 4.1 | 0% → 91% | `a93d506fd2d2e1e9` |
| 4 · fagocitar custa 3 · seed 184 | 104 | 45384 | 45300 (15441 / 425 / 29434) | 1026 | 110 | 6.0 → 4.0 | 7.0 → 5.0 | 0% → 0% | `3553d54d3f22696b` |
| 5 · fagocitar custa 3.25 · seed 181 | 149 | 26160 | 26031 (10399 / 220 / 15412) | 2272 | 76 | 6.0 → 7.5 | 7.0 → 6.4 | 0% → 12% | `32f204cdf16c4b8f` |
| 6 · fagocitar custa 3.25 · seed 182 | 127 | 33339 | 33232 (10197 / 198 / 22837) | 2237 | 83 | 6.0 → 3.6 | 7.0 → 3.3 | 0% → 0% | `460265f9479ac0a6` |
| 7 · fagocitar custa 3.25 · seed 183 | 433 | 53546 | 53133 (13417 / 87 / 39629) | 511 | 427 | 6.0 → 3.7 | 7.0 → 1.6 | 0% → 93% | `d2606dc627eb44b6` |
| 8 · fagocitar custa 3.25 · seed 184 | 121 | 23898 | 23797 (8872 / 182 / 14743) | 1965 | 77 | 6.0 → 8.9 | 7.0 → 8.3 | 0% → 10% | `f2d9a22cdeb80e6c` |
