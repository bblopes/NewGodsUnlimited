# BAT-0046 · Valor da presa: 0,5, 1 e 2

**Pergunta:** O que decide a briga é o custo sozinho ou a conta entre custo e valor da presa?

**Previsão:** Com custo 2,5, presa valendo metade dá mais reprodutoras que valendo 1, e valendo o dobro dá menos. É a mesma ordem de aumentar ou baixar o custo.

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Custo de fagocitar 2,5, o último antes da virada: é onde o valor da presa deve pesar mais.
- Presa valendo 2 cria energia do nada; valendo 0,5, parte some.
- A condição "presa vale 1" é a de custo 2,5 da BAT-0038: os hashes têm que bater.
- Precisa da V13.7.0 (valor da presa).

**Nota de quem encerrou:** Primeiras com a V13.7.0: volta do preço, valor da presa e cérebro que encolhe · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/51665686607

Rodou no **ngu-placa 1.1.0**, de 2026-12-24T20:57:50Z a 2026-12-24T21:44:53Z, até o tick **100000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · presa vale 0,5 · seed 301 | 663 | 54687 | 54044 (52351 / 64 / 1629) | 461 | 313 | 6.0 → 6.4 | 7.0 → 6.1 | 0% → 100% | `6542bf6fd4a627d7` |
| 2 · presa vale 0,5 · seed 302 | 866 | 53466 | 52620 (49797 / 1952 / 871) | 819 | 258 | 6.0 → 3.4 | 7.0 → 3.2 | 0% → 98% | `e5f8bd3a8b5e3882` |
| 3 · presa vale 0,5 · seed 303 | 793 | 43991 | 43218 (39179 / 1301 / 2738) | 801 | 264 | 6.0 → 4.2 | 7.0 → 4.6 | 0% → 99% | `eba774c4139f2fae` |
| 4 · presa vale 0,5 · seed 304 | 620 | 47844 | 47244 (45550 / 79 / 1615) | 1120 | 275 | 6.0 → 2.9 | 7.0 → 2.7 | 0% → 98% | `abecca3b236ce463` |
| 5 · presa vale 0,5 · seed 305 | 744 | 51471 | 50747 (49106 / 233 / 1408) | 785 | 308 | 6.0 → 3.5 | 7.0 → 2.8 | 0% → 92% | `2284d28e71076f58` |
| 6 · presa vale 0,5 · seed 306 | 772 | 45791 | 45039 (43245 / 991 / 803) | 942 | 242 | 6.0 → 1.8 | 7.0 → 1.9 | 0% → 88% | `b22c8f53a2bbdfb3` |
| 7 · presa vale 0,5 · seed 307 | 810 | 54626 | 53836 (52251 / 47 / 1538) | 793 | 317 | 6.0 → 5.4 | 7.0 → 5.9 | 0% → 97% | `65ae9dd9536eb036` |
| 8 · presa vale 0,5 · seed 308 | 583 | 51866 | 51303 (48535 / 221 / 2547) | 679 | 293 | 6.0 → 5.4 | 7.0 → 5.0 | 0% → 99% | `f8cc798eda5967d9` |
| 9 · presa vale 1 · seed 301 | 149 | 54085 | 53956 (34028 / 397 / 19531) | 893 | 329 | 6.0 → 2.7 | 7.0 → 2.1 | 0% → 61% | `ff2d1223c041339a` |
| 10 · presa vale 1 · seed 302 | 361 | 50298 | 49957 (25362 / 232 / 24363) | 659 | 343 | 6.0 → 5.1 | 7.0 → 3.7 | 0% → 84% | `9afcb66e07081381` |
| 11 · presa vale 1 · seed 303 | 107 | 38773 | 38686 (13811 / 188 / 24687) | 2739 | 214 | 6.0 → 6.2 | 7.0 → 5.5 | 0% → 28% | `7d8c6dcbb589224e` |
| 12 · presa vale 1 · seed 304 | 241 | 48889 | 48668 (19773 / 341 / 28554) | 639 | 309 | 6.0 → 6.2 | 7.0 → 5.7 | 0% → 74% | `09122c2ab1e86c24` |
| 13 · presa vale 1 · seed 305 | 619 | 54711 | 54112 (31014 / 76 / 23022) | 458 | 379 | 6.0 → 7.5 | 7.0 → 7.6 | 0% → 97% | `cdb0b215add6b9d4` |
| 14 · presa vale 1 · seed 306 | 568 | 58284 | 57736 (21067 / 103 / 36566) | 749 | 319 | 6.0 → 2.4 | 7.0 → 2.3 | 0% → 96% | `e5371875a990de28` |
| 15 · presa vale 1 · seed 307 | 130 | 30520 | 30410 (12263 / 215 / 17932) | 2437 | 103 | 6.0 → 8.7 | 7.0 → 6.8 | 0% → 24% | `2f7db29117faff0e` |
| 16 · presa vale 1 · seed 308 | 182 | 43271 | 43109 (18310 / 224 / 24575) | 2953 | 208 | 6.0 → 4.5 | 7.0 → 4.4 | 0% → 8% | `585e65f6c227cc81` |
| 17 · presa vale 2 · seed 301 | 653 | 34949 | 34316 (2017 / 601 / 31698) | 3850 | 62 | 6.0 → 7.4 | 7.0 → 6.6 | 0% → 9% | `9308ee5b7233f5f5` |
| 18 · presa vale 2 · seed 302 | 802 | 30115 | 29333 (1484 / 3086 / 24763) | 2005 | 57 | 6.0 → 8.3 | 7.0 → 7.0 | 0% → 7% | `682ec255f25ce83f` |
| 19 · presa vale 2 · seed 303 | 828 | 39332 | 38524 (1902 / 3096 / 33526) | 1990 | 64 | 6.0 → 9.5 | 7.0 → 8.6 | 0% → 1% | `49946451a48125f8` |
| 20 · presa vale 2 · seed 304 | 795 | 32089 | 31314 (988 / 2345 / 27981) | 3148 | 64 | 6.0 → 7.4 | 7.0 → 6.7 | 0% → 23% | `8b7b09d4ec1c524c` |
| 21 · presa vale 2 · seed 305 | 586 | 24567 | 24001 (484 / 1215 / 22302) | 2734 | 66 | 6.0 → 7.8 | 7.0 → 5.7 | 0% → 1% | `89a95778e3f81fe6` |
| 22 · presa vale 2 · seed 306 | 947 | 57564 | 56637 (2990 / 3479 / 50168) | 1048 | 79 | 6.0 → 8.2 | 7.0 → 5.7 | 0% → 10% | `3425224f7b739d1a` |
| 23 · presa vale 2 · seed 307 | 702 | 34747 | 34065 (1110 / 1222 / 31733) | 3354 | 58 | 6.0 → 10.1 | 7.0 → 7.6 | 0% → 3% | `0af1ab0ad87b3798` |
| 24 · presa vale 2 · seed 308 | 823 | 30435 | 29632 (2441 / 1443 / 25748) | 3020 | 65 | 6.0 → 7.4 | 7.0 → 6.8 | 0% → 17% | `93ae0ec477c9b7c3` |
