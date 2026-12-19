# Rodada R-0010

Execução: https://github.com/bblopes/NewGodsUnlimited/actions/runs/50513344030 · resultado das máquinas: **success** · fechada em 2026-12-19T18:08:59Z

# BAT-0038 · FP-1a · Custo da briga: 0,4, 2,5 e 3,5

**Pergunta:** A fração de falcões cai aos poucos com C (como prevê o Falcão-Pombo, perto de V/C) ou despenca de uma vez?

**Previsão:** Despenca: fração de falcões parecida em 0,4 e 2,5 e perto de zero em 3,5 em pelo menos 6 de 8 seeds. A eficiência (mortes por fagocitose por célula-tick de Fagocitar) sobe com C entre os canibais.

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Seeds novas 301 a 308, iguais em todas as baterias do estudo: cada seed vira um par pareado entre condições.
- 8 seeds por condição (rodada 9: 4 seeds às vezes enganam).
- Falcão = célula com Fagocitar ligado (motores[2]); Pombo = quem não fagocita. C = custo de fagocitar (dc_phago) e fadiga (dc_fatigue); V = energia da presa.
- Leitura com analisa_fp.py na janela final (últimos 20% das amostras).

**Nota de quem encerrou:** Estudo Falcão-Pombo, rodada 1 (FP-1) · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/50513344030

Rodou no **ngu-placa 1.1.0**, de 2026-12-19T16:50:18Z a 2026-12-19T17:58:48Z, até o tick **100000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · fagocitar custa 0,4 · seed 301 | 163 | 27480 | 27337 (7431 / 501 / 19405) | 2703 | 98 | 6.0 → 9.3 | 7.0 → 7.9 | 0% → 10% | `1602ebb88fe803ef` |
| 2 · fagocitar custa 0,4 · seed 302 | 153 | 18633 | 18500 (3936 / 233 / 14331) | 2332 | 101 | 6.0 → 9.3 | 7.0 → 7.6 | 0% → 4% | `4071d81536b738f5` |
| 3 · fagocitar custa 0,4 · seed 303 | 143 | 28493 | 28370 (5595 / 341 / 22434) | 1226 | 198 | 6.0 → 8.7 | 7.0 → 6.4 | 0% → 50% | `53e0deb10bb0144f` |
| 4 · fagocitar custa 0,4 · seed 304 | 161 | 10729 | 10588 (2269 / 711 / 7608) | 2256 | 92 | 6.0 → 1.3 | 7.0 → 1.0 | 0% → 0% | `9f1798b8aae44fa8` |
| 5 · fagocitar custa 0,4 · seed 305 | 134 | 11543 | 11429 (553 / 308 / 10568) | 1552 | 113 | 6.0 → 11.6 | 7.0 → 7.7 | 0% → 4% | `f32d1d03466b4233` |
| 6 · fagocitar custa 0,4 · seed 306 | 119 | 28511 | 28412 (4935 / 422 / 23055) | 878 | 128 | 6.0 → 6.9 | 7.0 → 5.7 | 0% → 50% | `110625605a27040e` |
| 7 · fagocitar custa 0,4 · seed 307 | 126 | 36050 | 35944 (7894 / 602 / 27448) | 2133 | 189 | 6.0 → 3.3 | 7.0 → 2.0 | 0% → 0% | `4083f78a896faa84` |
| 8 · fagocitar custa 0,4 · seed 308 | 127 | 13229 | 13122 (1470 / 850 / 10802) | 1514 | 107 | 6.0 → 7.2 | 7.0 → 5.8 | 0% → 1% | `d942cdaa6f9e728b` |
| 9 · fagocitar custa 2,5 · seed 301 | 149 | 54085 | 53956 (34028 / 397 / 19531) | 893 | 329 | 6.0 → 2.7 | 7.0 → 2.1 | 0% → 61% | `ff2d1223c041339a` |
| 10 · fagocitar custa 2,5 · seed 302 | 361 | 50298 | 49957 (25362 / 232 / 24363) | 659 | 343 | 6.0 → 5.1 | 7.0 → 3.7 | 0% → 84% | `9afcb66e07081381` |
| 11 · fagocitar custa 2,5 · seed 303 | 107 | 38773 | 38686 (13811 / 188 / 24687) | 2739 | 214 | 6.0 → 6.2 | 7.0 → 5.5 | 0% → 28% | `7d8c6dcbb589224e` |
| 12 · fagocitar custa 2,5 · seed 304 | 241 | 48889 | 48668 (19773 / 341 / 28554) | 639 | 309 | 6.0 → 6.2 | 7.0 → 5.7 | 0% → 74% | `09122c2ab1e86c24` |
| 13 · fagocitar custa 2,5 · seed 305 | 619 | 54711 | 54112 (31014 / 76 / 23022) | 458 | 379 | 6.0 → 7.5 | 7.0 → 7.6 | 0% → 97% | `cdb0b215add6b9d4` |
| 14 · fagocitar custa 2,5 · seed 306 | 568 | 58284 | 57736 (21067 / 103 / 36566) | 749 | 319 | 6.0 → 2.4 | 7.0 → 2.3 | 0% → 96% | `e5371875a990de28` |
| 15 · fagocitar custa 2,5 · seed 307 | 130 | 30520 | 30410 (12263 / 215 / 17932) | 2437 | 103 | 6.0 → 8.7 | 7.0 → 6.8 | 0% → 24% | `2f7db29117faff0e` |
| 16 · fagocitar custa 2,5 · seed 308 | 182 | 43271 | 43109 (18310 / 224 / 24575) | 2953 | 208 | 6.0 → 4.5 | 7.0 → 4.4 | 0% → 8% | `585e65f6c227cc81` |
| 17 · fagocitar custa 3,5 · seed 301 | 745 | 50014 | 49289 (45482 / 233 / 3574) | 840 | 320 | 6.0 → 5.3 | 7.0 → 4.1 | 0% → 100% | `e39598578b40b6d0` |
| 18 · fagocitar custa 3,5 · seed 302 | 126 | 33745 | 33639 (9275 / 141 / 24223) | 1936 | 96 | 6.0 → 8.4 | 7.0 → 7.6 | 0% → 1% | `c2fdd98cfbc7d19a` |
| 19 · fagocitar custa 3,5 · seed 303 | 934 | 53143 | 52229 (37717 / 172 / 14340) | 947 | 305 | 6.0 → 2.1 | 7.0 → 1.1 | 0% → 98% | `d2e8a4bf47b2f12d` |
| 20 · fagocitar custa 3,5 · seed 304 | 243 | 49960 | 49737 (14111 / 569 / 35057) | 1626 | 120 | 6.0 → 7.8 | 7.0 → 4.9 | 0% → 46% | `579ef4e95da1a3d3` |
| 21 · fagocitar custa 3,5 · seed 305 | 653 | 48786 | 48153 (35557 / 167 / 12429) | 741 | 318 | 6.0 → 3.7 | 7.0 → 3.8 | 0% → 95% | `ac73ea8ae80d5067` |
| 22 · fagocitar custa 3,5 · seed 306 | 724 | 42760 | 42056 (33203 / 153 / 8700) | 1340 | 233 | 6.0 → 1.8 | 7.0 → 1.8 | 0% → 98% | `8e68826eb23d8a9a` |
| 23 · fagocitar custa 3,5 · seed 307 | 724 | 45487 | 44783 (41927 / 246 / 2610) | 690 | 280 | 6.0 → 2.0 | 7.0 → 2.0 | 0% → 100% | `47e8a9a25f695123` |
| 24 · fagocitar custa 3,5 · seed 308 | 165 | 31146 | 31001 (10142 / 100 / 20759) | 1494 | 106 | 6.0 → 7.9 | 7.0 → 6.1 | 0% → 35% | `83d35cb445713d1e` |

Log: `execucoes/2026-12-19T16-50-18Z-fp-1a-custo-da-briga-0-4-2-5-e-3-5`

# BAT-0039 · FP-1b · Custo da briga: 1,5, 3 e 5

**Pergunta:** Onde fica a fração de falcões entre os pontos da BAT-0038, e a zona de 3 continua decidida pela seed?

**Previsão:** Em 1,5 igual a 0,4; em 3, metade das seeds reprodutoras (IC95 largo); em 5, 7 de 8 reprodutoras.

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Seeds novas 301 a 308, iguais em todas as baterias do estudo: cada seed vira um par pareado entre condições.
- 8 seeds por condição (rodada 9: 4 seeds às vezes enganam).
- Falcão = célula com Fagocitar ligado (motores[2]); Pombo = quem não fagocita. C = custo de fagocitar (dc_phago) e fadiga (dc_fatigue); V = energia da presa.
- Leitura com analisa_fp.py na janela final (últimos 20% das amostras).

**Nota de quem encerrou:** Estudo Falcão-Pombo, rodada 1 (FP-1) · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/50513344030

Rodou no **ngu-placa 1.1.0**, de 2026-12-19T16:50:27Z a 2026-12-19T18:08:42Z, até o tick **100000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · fagocitar custa 1,5 · seed 301 | 141 | 11468 | 11347 (2071 / 193 / 9083) | 2134 | 79 | 6.0 → 10.2 | 7.0 → 8.4 | 0% → 75% | `57a51283ecea577d` |
| 2 · fagocitar custa 1,5 · seed 302 | 676 | 52146 | 51490 (26565 / 214 / 24711) | 971 | 320 | 6.0 → 3.1 | 7.0 → 3.0 | 0% → 97% | `3df1cc8df2be58ae` |
| 3 · fagocitar custa 1,5 · seed 303 | 115 | 22806 | 22711 (7349 / 208 / 15154) | 1428 | 116 | 6.0 → 10.3 | 7.0 → 6.4 | 0% → 84% | `758a19938f2018c9` |
| 4 · fagocitar custa 1,5 · seed 304 | 100 | 25287 | 25207 (5299 / 452 / 19456) | 1002 | 131 | 6.0 → 10.5 | 7.0 → 8.5 | 0% → 32% | `65f5b9d962a3b543` |
| 5 · fagocitar custa 1,5 · seed 305 | 228 | 33145 | 32937 (11409 / 224 / 21304) | 2477 | 96 | 6.0 → 2.7 | 7.0 → 3.0 | 0% → 7% | `c7b61ee56c4669bd` |
| 6 · fagocitar custa 1,5 · seed 306 | 797 | 55175 | 54398 (41501 / 4930 / 7967) | 781 | 394 | 6.0 → 3.8 | 7.0 → 2.5 | 0% → 100% | `d692d511da555dc9` |
| 7 · fagocitar custa 1,5 · seed 307 | 102 | 38366 | 38284 (10798 / 222 / 27264) | 1004 | 130 | 6.0 → 4.3 | 7.0 → 4.2 | 0% → 3% | `6c42aa77ca775c85` |
| 8 · fagocitar custa 1,5 · seed 308 | 134 | 32225 | 32111 (12230 / 241 / 19640) | 2407 | 105 | 6.0 → 10.4 | 7.0 → 6.6 | 0% → 2% | `10fa3785040b1ebb` |
| 9 · fagocitar custa 3,0 · seed 301 | 102 | 29468 | 29386 (10459 / 130 / 18797) | 1357 | 112 | 6.0 → 10.6 | 7.0 → 8.0 | 0% → 6% | `c212fa92381587d1` |
| 10 · fagocitar custa 3,0 · seed 302 | 632 | 53855 | 53243 (46449 / 110 / 6684) | 938 | 320 | 6.0 → 2.0 | 7.0 → 2.0 | 0% → 99% | `afdae5fc1faa7970` |
| 11 · fagocitar custa 3,0 · seed 303 | 598 | 47795 | 47217 (43145 / 194 / 3878) | 1008 | 309 | 6.0 → 1.5 | 7.0 → 1.6 | 0% → 99% | `20523d56cfb676ca` |
| 12 · fagocitar custa 3,0 · seed 304 | 252 | 54427 | 54195 (10552 / 52 / 43591) | 603 | 321 | 6.0 → 3.2 | 7.0 → 3.0 | 0% → 61% | `e59a3ee7571575ba` |
| 13 · fagocitar custa 3,0 · seed 305 | 799 | 47171 | 46392 (24505 / 376 / 21511) | 939 | 300 | 6.0 → 2.4 | 7.0 → 2.4 | 0% → 99% | `70448b901994d935` |
| 14 · fagocitar custa 3,0 · seed 306 | 808 | 54094 | 53306 (42328 / 204 / 10774) | 714 | 326 | 6.0 → 5.5 | 7.0 → 3.1 | 0% → 100% | `c5032f50b983f4cc` |
| 15 · fagocitar custa 3,0 · seed 307 | 844 | 31666 | 30842 (23472 / 100 / 7270) | 914 | 204 | 6.0 → 4.8 | 7.0 → 3.2 | 0% → 98% | `3511185420fdc69b` |
| 16 · fagocitar custa 3,0 · seed 308 | 863 | 51962 | 51119 (22314 / 190 / 28615) | 1091 | 340 | 6.0 → 2.3 | 7.0 → 2.4 | 0% → 99% | `c0cc1a20ca476040` |
| 17 · fagocitar custa 5,0 · seed 301 | 142 | 20157 | 20035 (3824 / 109 / 16102) | 1927 | 82 | 6.0 → 6.7 | 7.0 → 7.1 | 0% → 8% | `0226bf47dfc6b5d9` |
| 18 · fagocitar custa 5,0 · seed 302 | 817 | 54673 | 53876 (46985 / 139 / 6752) | 1021 | 347 | 6.0 → 2.7 | 7.0 → 2.7 | 0% → 99% | `7c2aa3fab9a65d24` |
| 19 · fagocitar custa 5,0 · seed 303 | 684 | 47968 | 47304 (46155 / 51 / 1098) | 1167 | 253 | 6.0 → 4.0 | 7.0 → 3.0 | 0% → 99% | `ea1a9816829c444d` |
| 20 · fagocitar custa 5,0 · seed 304 | 707 | 48210 | 47523 (43398 / 210 / 3915) | 840 | 341 | 6.0 → 4.4 | 7.0 → 2.5 | 0% → 99% | `ec4b7ce99daa317a` |
| 21 · fagocitar custa 5,0 · seed 305 | 803 | 47461 | 46678 (42717 / 789 / 3172) | 890 | 228 | 6.0 → 3.2 | 7.0 → 3.4 | 0% → 97% | `f91256a5946f7c8f` |
| 22 · fagocitar custa 5,0 · seed 306 | 840 | 53010 | 52190 (49121 / 388 / 2681) | 674 | 331 | 6.0 → 4.0 | 7.0 → 5.0 | 0% → 100% | `981713cce55457be` |
| 23 · fagocitar custa 5,0 · seed 307 | 939 | 48737 | 47818 (45220 / 333 / 2265) | 1116 | 285 | 6.0 → 1.7 | 7.0 → 2.0 | 0% → 100% | `d3ce2e360e849261` |
| 24 · fagocitar custa 5,0 · seed 308 | 542 | 56509 | 55987 (51889 / 72 / 4026) | 784 | 359 | 6.0 → 8.1 | 7.0 → 5.7 | 0% → 99% | `343bb244f51d41fe` |

Log: `execucoes/2026-12-19T16-50-27Z-fp-1b-custo-da-briga-1-5-3-e-5`

