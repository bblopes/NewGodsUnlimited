# BAT-0025 · Refúgio v2: sol que anda em 1.500, seeds novas

**Pergunta:** Em placa de 1.500, o sol andando a 0,1 dá mais células que o sol parado?

**Previsão:** Sim: o sol andando espalha a luz e alimenta mais colônias; média de células maior que a do parado.

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Rodada curta: 100 mil ticks (sugestão do Lopes: iterar rápido e só depois esticar).
- Pelo menos 4 seeds por condição: na rodada 2 a mesma condição deu viva numa seed e morta na outra, então uma seed só não decide nada.
- Mesma configuração da BAT-0023 (placa 1.500, mancha 450, 45 fundadoras, 90 colônias), só as seeds mudam.

**Nota de quem encerrou:** Rodada 5 · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49163148102

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T21:00:50Z a 2026-12-13T21:09:29Z, até o tick **100000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · sol parado · seed 235 | 59 | 4270 | 4256 (616 / 132 / 3508) | 819 | 121 | 0.0 → 9.8 | 0.0 → 9.0 | 0% → 71% | `b41bccb771ae09a1` |
| 2 · sol parado · seed 236 | 357 | 25366 | 25054 (23875 / 135 / 1044) | 699 | 352 | 0.0 → 4.0 | 0.0 → 4.0 | 0% → 100% | `1d472b6a820236ac` |
| 3 · sol parado · seed 237 | 25 | 3052 | 3072 (227 / 336 / 2509) | 865 | 159 | 0.0 → 10.5 | 0.0 → 8.0 | 0% → 0% | `4ed38d817342408f` |
| 4 · sol parado · seed 238 | 0 | 6652 | 6697 (4366 / 24 / 2307) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `d6755be2d30358be` |
| 5 · sol anda 0.1 · seed 235 | 428 | 14416 | 14033 (9171 / 74 / 4788) | 905 | 157 | 0.0 → 2.0 | 0.0 → 2.0 | 0% → 98% | `e88c6a194f3617a2` |
| 6 · sol anda 0.1 · seed 236 | 528 | 23845 | 23362 (21395 / 43 / 1924) | 838 | 337 | 0.0 → 3.0 | 0.0 → 3.0 | 0% → 81% | `140466196b19ecfd` |
| 7 · sol anda 0.1 · seed 237 | 414 | 25841 | 25472 (24664 / 54 / 754) | 373 | 342 | 0.0 → 8.0 | 0.0 → 5.0 | 0% → 100% | `c12ea6c1c958612f` |
| 8 · sol anda 0.1 · seed 238 | 39 | 8758 | 8764 (4338 / 19 / 4407) | 1913 | 97 | 0.0 → 5.3 | 0.0 → 6.2 | 0% → 39% | `a9489a43c2d5c819` |
