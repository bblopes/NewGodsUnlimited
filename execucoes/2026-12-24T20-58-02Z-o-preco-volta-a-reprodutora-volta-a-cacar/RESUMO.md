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
