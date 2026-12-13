# BAT-0028 · Cérebro de graça: sensor sem custo na âncora longa

**Pergunta:** Sem custo de sensor, o cérebro para de encolher no regime canibal?

**Previsão:** Sim: com custo zero os sensores lidos ficam perto de 7 no tick 300 mil; com o de fábrica, caem como na BAT-0026.

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Rodada curta: 100 mil ticks (sugestão do Lopes: iterar rápido e só depois esticar).
- Pelo menos 4 seeds por condição: na rodada 2 a mesma condição deu viva numa seed e morta na outra, então uma seed só não decide nada.
- A metade com custo de fábrica repete a BAT-0026 (deve dar o mesmo hash).
- Só muda dc_sensor.

**Nota de quem encerrou:** Rodada 6 · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49166663793

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T21:32:46Z a 2026-12-13T22:20:06Z, até o tick **300000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · sensor custa 0 · seed 171 | 148 | 31164 | 31036 (2273 / 1872 / 26891) | 1652 | 229 | 6.0 → 5.7 | 7.0 → 7.3 | 0% → 0% | `33bcdf5644ce2941` |
| 2 · sensor custa 0 · seed 172 | 169 | 38672 | 38523 (4794 / 903 / 32826) | 2101 | 160 | 6.0 → 2.5 | 7.0 → 2.6 | 0% → 1% | `af88b243c9c23317` |
| 3 · sensor custa 0 · seed 173 | 185 | 45446 | 45281 (5611 / 1264 / 38406) | 2545 | 166 | 6.0 → 6.7 | 7.0 → 4.9 | 0% → 0% | `e9eeb2ebfb6d13e8` |
| 4 · sensor custa 0 · seed 174 | 171 | 79123 | 78972 (24976 / 1793 / 52203) | 2051 | 207 | 6.0 → 6.8 | 7.0 → 5.0 | 0% → 39% | `6c3665b44d8ed23b` |
| 5 · sensor custa 0.0015 · seed 171 | 177 | 49296 | 49139 (7058 / 1518 / 40563) | 2136 | 196 | 6.0 → 1.4 | 7.0 → 1.4 | 0% → 0% | `ed0709f9ed82b768` |
| 6 · sensor custa 0.0015 · seed 172 | 126 | 44533 | 44427 (4541 / 896 / 38990) | 1134 | 293 | 6.0 → 7.4 | 7.0 → 7.2 | 0% → 5% | `371538612f0cb80d` |
| 7 · sensor custa 0.0015 · seed 173 | 202 | 34877 | 34695 (5279 / 1739 / 27677) | 3272 | 158 | 6.0 → 2.8 | 7.0 → 2.1 | 0% → 0% | `49259f54bb420881` |
| 8 · sensor custa 0.0015 · seed 174 | 159 | 63348 | 63209 (11570 / 1834 / 49805) | 1915 | 249 | 6.0 → 4.0 | 7.0 → 4.0 | 0% → 0% | `2baaf39a15b3a764` |
