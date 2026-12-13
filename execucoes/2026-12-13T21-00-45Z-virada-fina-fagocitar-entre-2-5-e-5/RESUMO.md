# BAT-0024 · Virada fina: fagocitar entre 2,5 e 5

**Pergunta:** Em que custo de fagocitar a placa passa a preferir o regime reprodutor?

**Previsão:** Perto de 4: com 3,5 no máximo 1 de 4 reprodutora; com 4,25, 2 ou mais.

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Rodada curta: 100 mil ticks (sugestão do Lopes: iterar rápido e só depois esticar).
- Pelo menos 4 seeds por condição: na rodada 2 a mesma condição deu viva numa seed e morta na outra, então uma seed só não decide nada.
- Mesmas seeds da BAT-0018 e BAT-0020, para comparar placa a placa.
- Reprodutora = Reproduzir acima de 80% e mais de 500 células.

**Nota de quem encerrou:** Rodada 5 · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49163148102

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T21:00:45Z a 2026-12-13T21:22:46Z, até o tick **100000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · fagocitar custa 3.5 · seed 181 | 153 | 39109 | 38976 (15350 / 319 / 23307) | 2411 | 85 | 6.0 → 7.4 | 7.0 → 6.7 | 0% → 1% | `85b0fe7b0b8b2f7f` |
| 2 · fagocitar custa 3.5 · seed 182 | 770 | 51792 | 51042 (47127 / 165 / 3750) | 1072 | 264 | 6.0 → 3.2 | 7.0 → 3.0 | 0% → 100% | `2dc69024d86eb89c` |
| 3 · fagocitar custa 3.5 · seed 183 | 793 | 45438 | 44665 (42149 / 154 / 2362) | 910 | 306 | 6.0 → 4.3 | 7.0 → 3.9 | 0% → 96% | `ff1fe1432aaee364` |
| 4 · fagocitar custa 3.5 · seed 184 | 298 | 54858 | 54580 (21736 / 169 / 32675) | 546 | 271 | 6.0 → 3.9 | 7.0 → 4.0 | 0% → 92% | `be9ddb3e7f99bb22` |
| 5 · fagocitar custa 4.25 · seed 181 | 382 | 54569 | 54207 (19657 / 149 / 34401) | 623 | 355 | 6.0 → 6.1 | 7.0 → 5.6 | 0% → 87% | `3f11c9335f6fb34a` |
| 6 · fagocitar custa 4.25 · seed 182 | 724 | 50623 | 49919 (36001 / 725 / 13193) | 713 | 369 | 6.0 → 4.8 | 7.0 → 4.6 | 0% → 95% | `ec6a2e6c9665cabd` |
| 7 · fagocitar custa 4.25 · seed 183 | 831 | 42726 | 41915 (36475 / 270 / 5170) | 1186 | 275 | 6.0 → 2.5 | 7.0 → 2.5 | 0% → 97% | `c1b593c39d4ed877` |
| 8 · fagocitar custa 4.25 · seed 184 | 733 | 46504 | 45791 (21380 / 319 / 24092) | 950 | 283 | 6.0 → 1.2 | 7.0 → 1.1 | 0% → 100% | `5b0d8e046a00e1f5` |
