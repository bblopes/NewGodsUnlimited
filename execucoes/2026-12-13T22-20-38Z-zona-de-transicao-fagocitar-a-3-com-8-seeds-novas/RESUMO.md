# BAT-0030 · Zona de transição: fagocitar a 3 com 8 seeds novas

**Pergunta:** Com custo 3, qual a chance de uma placa virar reprodutora?

**Previsão:** Cerca de metade: 3 a 5 das 8 placas reprodutoras.

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Rodada curta: 100 mil ticks (sugestão do Lopes: iterar rápido e só depois esticar).
- Pelo menos 4 seeds por condição: na rodada 2 a mesma condição deu viva numa seed e morta na outra, então uma seed só não decide nada.
- Seeds novas, nunca usadas antes.
- Reprodutora = Reproduzir acima de 80%.

**Nota de quem encerrou:** Rodada 7 · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49171734019

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T22:20:38Z a 2026-12-13T22:52:21Z, até o tick **100000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · fagocitar custa 3 · seed 185 | 577 | 52295 | 51738 (30741 / 165 / 20832) | 743 | 334 | 6.0 → 5.3 | 7.0 → 4.5 | 0% → 99% | `d4c05b610aa7506f` |
| 2 · fagocitar custa 3 · seed 186 | 553 | 53989 | 53456 (32423 / 143 / 20890) | 688 | 304 | 6.0 → 4.5 | 7.0 → 3.4 | 0% → 94% | `a3c8ebc187ffa153` |
| 3 · fagocitar custa 3 · seed 187 | 125 | 49512 | 49407 (15843 / 1166 / 32398) | 1893 | 84 | 6.0 → 9.3 | 7.0 → 5.7 | 0% → 3% | `3da0f54924b89654` |
| 4 · fagocitar custa 3 · seed 188 | 942 | 45347 | 44425 (38500 / 131 / 5794) | 921 | 296 | 6.0 → 1.2 | 7.0 → 1.2 | 0% → 100% | `31edba5a129a70f8` |
| 5 · fagocitar custa 3 · seed 189 | 151 | 35570 | 35439 (12884 / 125 / 22430) | 1412 | 80 | 6.0 → 6.2 | 7.0 → 6.9 | 0% → 20% | `2d0da0b64722aeab` |
| 6 · fagocitar custa 3 · seed 190 | 265 | 61750 | 61505 (20350 / 218 / 40937) | 565 | 329 | 6.0 → 4.5 | 7.0 → 3.8 | 0% → 90% | `ae693f487a1963ab` |
| 7 · fagocitar custa 3 · seed 191 | 863 | 47999 | 47156 (43896 / 238 / 3022) | 1165 | 287 | 6.0 → 2.7 | 7.0 → 1.7 | 0% → 92% | `414594c7ed81579b` |
| 8 · fagocitar custa 3 · seed 192 | 720 | 51578 | 50878 (45772 / 157 / 4949) | 674 | 346 | 6.0 → 5.5 | 7.0 → 4.4 | 0% → 99% | `c6ea70a5dc2c74e9` |
