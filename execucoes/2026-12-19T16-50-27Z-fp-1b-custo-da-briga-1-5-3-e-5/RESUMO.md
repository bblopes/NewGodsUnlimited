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
