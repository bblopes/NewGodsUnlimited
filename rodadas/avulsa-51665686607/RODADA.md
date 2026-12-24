# Rodada avulsa-51665686607

Execução: https://github.com/bblopes/NewGodsUnlimited/actions/runs/51665686607 · resultado das máquinas: **success** · fechada em 2026-12-24T22:13:46Z

# BAT-0045 · O preço volta: a reprodutora volta a caçar?

**Pergunta:** Um mundo que virou reprodutora porque brigar ficou caro volta a ser canibal quando o preço volta ao normal, ou a mudança fica?

**Previsão:** A mudança fica em mais da metade das seeds: 50 mil ticks depois de o preço voltar, elas ainda são reprodutoras, porque já perderam os sensores da caça.

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Os dois controles ficam na mesma bateria. Até o tick 100 mil, as duas condições de 3,5 são o mesmo mundo.
- Só as seeds que viraram reprodutoras até o tick 100 mil respondem à pergunta: são esperadas umas 5 de 8.
- Precisa da V13.7.0 (agenda).

**Nota de quem encerrou:** Primeiras com a V13.7.0: volta do preço, valor da presa e cérebro que encolhe · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/51665686607

Rodou no **ngu-placa 1.1.0**, de 2026-12-24T20:58:02Z a 2026-12-24T22:13:22Z, até o tick **200000**. Encerrada por: conclusão.

- Placa 9, tick 100000: muda {"dc_phago":0.4}
- Placa 10, tick 100000: muda {"dc_phago":0.4}
- Placa 11, tick 100000: muda {"dc_phago":0.4}
- Placa 12, tick 100000: muda {"dc_phago":0.4}
- Placa 13, tick 100000: muda {"dc_phago":0.4}
- Placa 14, tick 100000: muda {"dc_phago":0.4}
- Placa 15, tick 100000: muda {"dc_phago":0.4}
- Placa 16, tick 100000: muda {"dc_phago":0.4}

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · sempre 3,5 · seed 301 | 642 | 101989 | 101367 (97273 / 520 / 3574) | 839 | 594 | 6.0 → 3.9 | 7.0 → 3.9 | 0% → 100% | `1906875bd2edfbdd` |
| 2 · sempre 3,5 · seed 302 | 171 | 45705 | 45554 (9773 / 339 / 35442) | 2276 | 137 | 6.0 → 7.3 | 7.0 → 5.2 | 0% → 5% | `e8b1cfbd7fdf8a13` |
| 3 · sempre 3,5 · seed 303 | 905 | 100500 | 99615 (84644 / 631 / 14340) | 1025 | 564 | 6.0 → 1.8 | 7.0 → 1.3 | 0% → 100% | `810bf6a339914957` |
| 4 · sempre 3,5 · seed 304 | 147 | 63567 | 63440 (15128 / 862 / 47450) | 1747 | 150 | 6.0 → 4.9 | 7.0 → 3.8 | 0% → 2% | `52618faf3156dfb3` |
| 5 · sempre 3,5 · seed 305 | 157 | 73045 | 72908 (45930 / 479 / 26499) | 2679 | 371 | 6.0 → 2.9 | 7.0 → 2.3 | 0% → 0% | `428ff2215214bedb` |
| 6 · sempre 3,5 · seed 306 | 850 | 88557 | 87727 (78796 / 231 / 8700) | 1004 | 471 | 6.0 → 2.0 | 7.0 → 2.0 | 0% → 99% | `a7ac81c47e4bfac5` |
| 7 · sempre 3,5 · seed 307 | 828 | 96419 | 95611 (92290 / 711 / 2610) | 952 | 530 | 6.0 → 2.0 | 7.0 → 1.8 | 0% → 100% | `8aebc204bb485727` |
| 8 · sempre 3,5 · seed 308 | 126 | 44053 | 43947 (11835 / 212 / 31900) | 2027 | 138 | 6.0 → 8.1 | 7.0 → 4.3 | 0% → 14% | `6d3ee2ec2e8944f1` |
| 9 · 3,5 e volta a 0,4 no tick 100 mil · seed 301 | 671 | 103624 | 102973 (98908 / 491 / 3574) | 820 | 579 | 6.0 → 6.0 | 7.0 → 4.0 | 0% → 100% | `23d456c4b3791090` |
| 10 · 3,5 e volta a 0,4 no tick 100 mil · seed 302 | 160 | 44043 | 43903 (9392 / 284 / 34227) | 2264 | 133 | 6.0 → 8.2 | 7.0 → 6.7 | 0% → 5% | `72c5a9c5d494329e` |
| 11 · 3,5 e volta a 0,4 no tick 100 mil · seed 303 | 797 | 104568 | 103791 (84260 / 5113 / 14418) | 712 | 557 | 6.0 → 1.0 | 7.0 → 1.0 | 0% → 100% | `5b46323fb8c7bf35` |
| 12 · 3,5 e volta a 0,4 no tick 100 mil · seed 304 | 177 | 60294 | 60137 (14399 / 908 / 44830) | 2374 | 144 | 6.0 → 5.0 | 7.0 → 3.8 | 0% → 2% | `a9e24bc4a8d21ee4` |
| 13 · 3,5 e volta a 0,4 no tick 100 mil · seed 305 | 186 | 73968 | 73802 (40732 / 544 / 32526) | 3124 | 342 | 6.0 → 3.5 | 7.0 → 2.6 | 0% → 0% | `4f61fb6b5241dafc` |
| 14 · 3,5 e volta a 0,4 no tick 100 mil · seed 306 | 945 | 89229 | 88304 (79230 / 366 / 8708) | 1047 | 495 | 6.0 → 2.2 | 7.0 → 2.2 | 0% → 100% | `d1e80b0141c4e33f` |
| 15 · 3,5 e volta a 0,4 no tick 100 mil · seed 307 | 807 | 96237 | 95450 (92375 / 465 / 2610) | 846 | 535 | 6.0 → 3.0 | 7.0 → 2.0 | 0% → 100% | `0920cb9224f3352e` |
| 16 · 3,5 e volta a 0,4 no tick 100 mil · seed 308 | 174 | 41738 | 41584 (10467 / 408 / 30709) | 2381 | 138 | 6.0 → 5.6 | 7.0 → 4.1 | 0% → 8% | `70761d01fc98bcd7` |
| 17 · sempre 0,4 · seed 301 | 161 | 33152 | 33011 (7496 / 746 / 24769) | 2388 | 83 | 6.0 → 9.2 | 7.0 → 6.7 | 0% → 8% | `a0e4616abd01406e` |
| 18 · sempre 0,4 · seed 302 | 164 | 26716 | 26572 (4059 / 603 / 21910) | 2186 | 119 | 6.0 → 9.4 | 7.0 → 7.0 | 0% → 2% | `dda3d8bc7a272561` |
| 19 · sempre 0,4 · seed 303 | 160 | 44527 | 44387 (7208 / 434 / 36745) | 2274 | 167 | 6.0 → 7.8 | 7.0 → 5.3 | 0% → 5% | `5188a44adfb54c82` |
| 20 · sempre 0,4 · seed 304 | 177 | 19027 | 18870 (2279 / 1261 / 15330) | 2879 | 148 | 6.0 → 1.9 | 7.0 → 1.2 | 0% → 1% | `65fca4a79cc96639` |
| 21 · sempre 0,4 · seed 305 | 152 | 21018 | 20886 (634 / 550 / 19702) | 2009 | 175 | 6.0 → 10.5 | 7.0 → 7.2 | 0% → 1% | `3ef9f35a08d461f5` |
| 22 · sempre 0,4 · seed 306 | 171 | 39211 | 39060 (5099 / 1296 / 32665) | 2916 | 191 | 6.0 → 4.8 | 7.0 → 4.0 | 0% → 0% | `013ec0a6c88ac71f` |
| 23 · sempre 0,4 · seed 307 | 170 | 44504 | 44354 (7958 / 1321 / 35075) | 2480 | 219 | 6.0 → 4.0 | 7.0 → 3.0 | 0% → 0% | `8f1288890ae9d1c1` |
| 24 · sempre 0,4 · seed 308 | 159 | 24312 | 24173 (1580 / 1740 / 20853) | 2013 | 138 | 6.0 → 5.5 | 7.0 → 5.1 | 0% → 0% | `7ba9a93962274df7` |

Log: `execucoes/2026-12-24T20-58-02Z-o-preco-volta-a-reprodutora-volta-a-cacar`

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

Log: `execucoes/2026-12-24T20-57-50Z-valor-da-presa-0-5-1-e-2`

# BAT-0047 · Cérebro que encolhe: comida normal e em dobro, parte 1 de 2

**Pergunta:** O cérebro encolhe em mundos longos porque ler sensor não compensa com a comida que há?

**Previsão:** Com fito rendendo o dobro, menos mundos terminam com menos de 5 sensores: diferença média de pelo menos 2 sensores.

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- 14 seeds por condição em cada parte, 28 somando a BAT-0047 e a BAT-0048. Só se lê com as duas prontas.
- O estoque do fito é o que ele rende a quem o come. O limite também muda o ritmo de divisão do fito: os dois efeitos vêm juntos.

**Nota de quem encerrou:** Primeiras com a V13.7.0: volta do preço, valor da presa e cérebro que encolhe · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/51665686607

Rodou no **ngu-placa 1.1.0**, de 2026-12-24T20:58:04Z a 2026-12-24T21:41:41Z, até o tick **300000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · fito guarda 92 · seed 401 | 119 | 32203 | 32104 (1070 / 3148 / 27886) | 1368 | 301 | 6.0 → 8.0 | 7.0 → 6.4 | 0% → 0% | `2422019b0212b899` |
| 2 · fito guarda 92 · seed 402 | 160 | 38061 | 37921 (1943 / 881 / 35097) | 1970 | 200 | 6.0 → 8.0 | 7.0 → 5.3 | 0% → 7% | `e1fb31977f0a0b95` |
| 3 · fito guarda 92 · seed 403 | 179 | 30928 | 30769 (2469 / 394 / 27906) | 2642 | 115 | 6.0 → 6.2 | 7.0 → 4.0 | 0% → 39% | `9cfcc65af711a3bb` |
| 4 · fito guarda 92 · seed 404 | 144 | 26616 | 26492 (1152 / 1295 / 24045) | 1436 | 214 | 6.0 → 9.0 | 7.0 → 6.9 | 0% → 3% | `75dd550206e9fdd8` |
| 5 · fito guarda 92 · seed 405 | 171 | 43974 | 43823 (4498 / 1122 / 38203) | 2427 | 185 | 6.0 → 4.4 | 7.0 → 3.1 | 0% → 0% | `95f0eb42a4f2719d` |
| 6 · fito guarda 92 · seed 406 | 144 | 37364 | 37240 (1651 / 308 / 35281) | 2039 | 240 | 6.0 → 4.7 | 7.0 → 4.7 | 0% → 4% | `84b2492c13fd5ebb` |
| 7 · fito guarda 92 · seed 407 | 167 | 47177 | 47030 (9270 / 721 / 37039) | 1854 | 212 | 6.0 → 7.7 | 7.0 → 5.0 | 0% → 26% | `1a9598c5067fe21d` |
| 8 · fito guarda 92 · seed 408 | 186 | 33830 | 33664 (2022 / 502 / 31140) | 2818 | 181 | 6.0 → 9.0 | 7.0 → 7.0 | 0% → 6% | `7190062e9e4bce22` |
| 9 · fito guarda 92 · seed 409 | 153 | 33310 | 33177 (3448 / 448 / 29281) | 1948 | 214 | 6.0 → 9.8 | 7.0 → 9.0 | 0% → 6% | `831e4129435d956a` |
| 10 · fito guarda 92 · seed 410 | 144 | 30681 | 30557 (4848 / 934 / 24775) | 1996 | 169 | 6.0 → 6.7 | 7.0 → 5.6 | 0% → 0% | `0dc1bac8d02b2601` |
| 11 · fito guarda 92 · seed 411 | 114 | 63955 | 63861 (5723 / 3862 / 54276) | 1377 | 452 | 6.0 → 3.1 | 7.0 → 3.1 | 0% → 0% | `04244b0731e06dc6` |
| 12 · fito guarda 92 · seed 412 | 181 | 43216 | 43055 (4255 / 520 / 38280) | 2430 | 160 | 6.0 → 5.1 | 7.0 → 4.9 | 0% → 38% | `2434a4371ef582d9` |
| 13 · fito guarda 92 · seed 413 | 179 | 33507 | 33348 (3067 / 1103 / 29178) | 2331 | 175 | 6.0 → 1.0 | 7.0 → 2.0 | 0% → 0% | `1dd0bc26fd443d86` |
| 14 · fito guarda 92 · seed 414 | 137 | 87984 | 87867 (13415 / 3151 / 71301) | 1685 | 288 | 6.0 → 6.0 | 7.0 → 5.0 | 0% → 96% | `3d2359b8414294d6` |
| 15 · fito guarda 184 · seed 401 | 0 | 6939 | 6959 (3935 / 24 / 3000) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `7edcf620f1cd685f` |
| 16 · fito guarda 184 · seed 402 | 0 | 231 | 251 (130 / 13 / 108) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `670307323ae3990f` |
| 17 · fito guarda 184 · seed 403 | 0 | 280 | 300 (219 / 22 / 59) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `a71dc79892e4e9cc` |
| 18 · fito guarda 184 · seed 404 | 0 | 386 | 406 (322 / 17 / 67) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `9d13c879e095504c` |
| 19 · fito guarda 184 · seed 405 | 0 | 420 | 440 (248 / 15 / 177) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `5fd35e14520e9e33` |
| 20 · fito guarda 184 · seed 406 | 0 | 213 | 233 (120 / 20 / 93) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `4b3b8d25c3e9e52a` |
| 21 · fito guarda 184 · seed 407 | 0 | 269 | 289 (240 / 10 / 39) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `4696baefaf5ccd6c` |
| 22 · fito guarda 184 · seed 408 | 135 | 27162 | 27047 (6299 / 489 / 20259) | 2403 | 157 | 0.0 → 7.8 | 0.0 → 5.3 | 0% → 0% | `aa08bf91e15338b4` |
| 23 · fito guarda 184 · seed 409 | 121 | 23250 | 23149 (1870 / 2943 / 18336) | 1570 | 301 | 0.0 → 11.4 | 0.0 → 8.0 | 0% → 0% | `29f0ddb0763289be` |
| 24 · fito guarda 184 · seed 410 | 0 | 2506 | 2526 (1591 / 65 / 870) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `4fc2df3a32e60f7e` |
| 25 · fito guarda 184 · seed 411 | 0 | 16596 | 16616 (11941 / 190 / 4485) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `c8ab7d7f5320fa95` |
| 26 · fito guarda 184 · seed 412 | 0 | 396 | 416 (386 / 26 / 4) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `70862e7c00d15052` |
| 27 · fito guarda 184 · seed 413 | 0 | 224 | 244 (228 / 8 / 8) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `f3d8e873b2a1a7af` |
| 28 · fito guarda 184 · seed 414 | 0 | 324 | 344 (309 / 28 / 7) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `0ebaaefcba33cdff` |

Log: `execucoes/2026-12-24T20-58-04Z-cerebro-que-encolhe-comida-normal-e-em-dobro-parte-1-de-2`

# BAT-0048 · Cérebro que encolhe: comida normal e em dobro, parte 2 de 2

**Pergunta:** O cérebro encolhe em mundos longos porque ler sensor não compensa com a comida que há?

**Previsão:** Com fito rendendo o dobro, menos mundos terminam com menos de 5 sensores: diferença média de pelo menos 2 sensores.

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- 14 seeds por condição em cada parte, 28 somando a BAT-0047 e a BAT-0048. Só se lê com as duas prontas.
- O estoque do fito é o que ele rende a quem o come. O limite também muda o ritmo de divisão do fito: os dois efeitos vêm juntos.

**Nota de quem encerrou:** Primeiras com a V13.7.0: volta do preço, valor da presa e cérebro que encolhe · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/51665686607

Rodou no **ngu-placa 1.1.0**, de 2026-12-24T20:57:53Z a 2026-12-24T21:24:58Z, até o tick **300000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · fito guarda 92 · seed 415 | 174 | 33072 | 32918 (1754 / 879 / 30285) | 2616 | 184 | 6.0 → 6.7 | 7.0 → 5.7 | 0% → 2% | `c253d6cce2a1eccd` |
| 2 · fito guarda 92 · seed 416 | 201 | 39479 | 39298 (5603 / 687 / 33008) | 2787 | 138 | 6.0 → 5.6 | 7.1 → 4.9 | 0% → 0% | `a39530134c113b55` |
| 3 · fito guarda 92 · seed 417 | 149 | 64920 | 64791 (9025 / 568 / 55198) | 2044 | 278 | 6.0 → 7.7 | 7.0 → 6.6 | 0% → 5% | `85fa055525a922c3` |
| 4 · fito guarda 92 · seed 418 | 183 | 33516 | 33353 (2185 / 1111 / 30057) | 2604 | 143 | 6.0 → 7.9 | 7.0 → 6.5 | 0% → 0% | `dd0578edb6ec6747` |
| 5 · fito guarda 92 · seed 419 | 181 | 24453 | 24292 (1026 / 2126 / 21140) | 2616 | 144 | 6.0 → 3.2 | 7.0 → 3.6 | 0% → 0% | `8bef318e4e2e996f` |
| 6 · fito guarda 92 · seed 420 | 159 | 29178 | 29039 (1698 / 450 / 26891) | 2007 | 175 | 6.0 → 4.7 | 7.0 → 4.1 | 0% → 1% | `01a677e45eec7392` |
| 7 · fito guarda 92 · seed 421 | 164 | 43046 | 42902 (8739 / 384 / 33779) | 2457 | 226 | 6.0 → 7.8 | 7.0 → 5.8 | 0% → 1% | `295896a792a1aae7` |
| 8 · fito guarda 92 · seed 422 | 160 | 46174 | 46034 (4857 / 250 / 40927) | 2054 | 194 | 6.0 → 8.9 | 7.0 → 6.3 | 0% → 2% | `f4683d08472c098d` |
| 9 · fito guarda 92 · seed 423 | 173 | 27957 | 27804 (1883 / 1459 / 24462) | 2371 | 161 | 6.0 → 8.8 | 7.0 → 7.0 | 0% → 0% | `0d5fcc49be5343ce` |
| 10 · fito guarda 92 · seed 424 | 174 | 34539 | 34385 (2610 / 801 / 30974) | 2648 | 179 | 6.0 → 9.1 | 7.0 → 5.4 | 0% → 0% | `288f7e2a07ff0bfa` |
| 11 · fito guarda 92 · seed 425 | 153 | 39582 | 39449 (6874 / 1295 / 31280) | 2070 | 238 | 6.0 → 9.6 | 7.0 → 6.8 | 0% → 0% | `7563d357c1dd3112` |
| 12 · fito guarda 92 · seed 426 | 181 | 63401 | 63240 (13462 / 878 / 48900) | 2579 | 186 | 6.0 → 3.3 | 7.0 → 2.9 | 0% → 0% | `5db95530c2904ced` |
| 13 · fito guarda 92 · seed 427 | 192 | 35017 | 34845 (1654 / 646 / 32545) | 2874 | 135 | 6.0 → 4.0 | 7.0 → 3.8 | 0% → 76% | `c09a059269a71def` |
| 14 · fito guarda 92 · seed 428 | 161 | 49798 | 49657 (7617 / 1501 / 40539) | 1944 | 228 | 6.0 → 4.1 | 7.0 → 3.1 | 0% → 0% | `8b2b148e57102fcc` |
| 15 · fito guarda 184 · seed 415 | 0 | 404 | 424 (395 / 26 / 3) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `d8fa7ed75d56ad2a` |
| 16 · fito guarda 184 · seed 416 | 0 | 308 | 328 (245 / 5 / 78) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `7bcaca3e481f4407` |
| 17 · fito guarda 184 · seed 417 | 0 | 147 | 167 (92 / 11 / 64) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `25bb14d2f0127fba` |
| 18 · fito guarda 184 · seed 418 | 110 | 30459 | 30369 (3517 / 983 / 25869) | 1891 | 233 | 0.0 → 5.0 | 0.0 → 4.9 | 0% → 53% | `7d7f7555e28e6d60` |
| 19 · fito guarda 184 · seed 419 | 0 | 382 | 402 (317 / 13 / 72) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `9056b1a03eef6926` |
| 20 · fito guarda 184 · seed 420 | 0 | 356 | 376 (309 / 18 / 49) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `eb27246244e5e654` |
| 21 · fito guarda 184 · seed 421 | 0 | 179 | 199 (123 / 7 / 69) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `a0d5c1d4a5e1933c` |
| 22 · fito guarda 184 · seed 422 | 0 | 311 | 331 (302 / 25 / 4) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `76c730ede02aebb6` |
| 23 · fito guarda 184 · seed 423 | 0 | 30442 | 30462 (10540 / 202 / 19720) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `ef753418b3d14723` |
| 24 · fito guarda 184 · seed 424 | 0 | 301 | 321 (223 / 14 / 84) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `041b78b141c50b9b` |
| 25 · fito guarda 184 · seed 425 | 0 | 286 | 306 (177 / 16 / 113) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `40dff47e06594695` |
| 26 · fito guarda 184 · seed 426 | 0 | 5078 | 5098 (2516 / 61 / 2521) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `45f2642572ccaabe` |
| 27 · fito guarda 184 · seed 427 | 0 | 6930 | 6950 (2725 / 55 / 4170) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `c074305888aeb3cd` |
| 28 · fito guarda 184 · seed 428 | 0 | 271 | 291 (259 / 14 / 18) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `0aeb857d1c2103b5` |

Log: `execucoes/2026-12-24T20-57-53Z-cerebro-que-encolhe-comida-normal-e-em-dobro-parte-2-de-2`

