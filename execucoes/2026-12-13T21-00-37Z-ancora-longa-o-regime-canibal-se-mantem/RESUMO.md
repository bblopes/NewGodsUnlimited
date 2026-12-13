# BAT-0026 · Âncora longa: o regime canibal se mantém?

**Pergunta:** O regime canibal é estável ou vira reprodutor com o tempo?

**Previsão:** Estável: as 4 seguem com 80 a 200 células e Reproduzir abaixo de 30% no tick 300 mil.

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Rodada curta: 100 mil ticks (sugestão do Lopes: iterar rápido e só depois esticar).
- Pelo menos 4 seeds por condição: na rodada 2 a mesma condição deu viva numa seed e morta na outra, então uma seed só não decide nada.
- Mesmas seeds da BAT-0017; até o tick 100 mil deve repetir aquela bateria (mesmo hash parcial).

**Nota de quem encerrou:** Rodada 5 · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49163148102

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T21:00:37Z a 2026-12-13T21:20:49Z, até o tick **300000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · âncora longa · seed 171 | 177 | 49296 | 49139 (7058 / 1518 / 40563) | 2136 | 196 | 6.0 → 1.4 | 7.0 → 1.4 | 0% → 0% | `ed0709f9ed82b768` |
| 2 · âncora longa · seed 172 | 126 | 44533 | 44427 (4541 / 896 / 38990) | 1134 | 293 | 6.0 → 7.4 | 7.0 → 7.2 | 0% → 5% | `371538612f0cb80d` |
| 3 · âncora longa · seed 173 | 202 | 34877 | 34695 (5279 / 1739 / 27677) | 3272 | 158 | 6.0 → 2.8 | 7.0 → 2.1 | 0% → 0% | `49259f54bb420881` |
| 4 · âncora longa · seed 174 | 159 | 63348 | 63209 (11570 / 1834 / 49805) | 1915 | 249 | 6.0 → 4.0 | 7.0 → 4.0 | 0% → 0% | `2baaf39a15b3a764` |
