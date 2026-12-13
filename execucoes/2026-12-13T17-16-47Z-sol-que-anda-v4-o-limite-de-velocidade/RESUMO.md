# BAT-0013 · Sol que anda (v4): o limite de velocidade

**Pergunta:** Existe uma velocidade do sol baixa o bastante para a população acompanhar?

**Previsão:** 0,05 fica viva como o sol parado; 0,2 morre como 0,25; o limite está perto de 0,1.

**O que esta bateria assume:**

- Base da BAT-0008 (âncora): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Régua da rodada 1: com essa base, 4 seeds terminaram 300 mil ticks com 139 a 189 células (média 168, ±12%). Diferença menor que isso é ruído de seed.
- Mancha de 450 e células entrando com 60 fitos, como na BAT-0012.
- Duas seeds por velocidade: na validação, a placa parada da seed 131 morreu de fome logo no começo, antes de comer (loteria de largada).
- Uma casa = 40 unidades: 0,1 casa por mil ticks é a mancha andar 4 unidades a cada mil ticks.

**Nota de quem encerrou:** Rodada 2 do loop (Claude) · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49139342012

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T17:16:47Z a 2026-12-13T17:29:17Z, até o tick **300000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · sol parado · seed 131 | 0 | 0 | 20 (20 / 0 / 0) | 0 | 0 | 6.0 → 0.0 | 7.0 → 0.0 | 0% → 0% | `4001d6db627160ed` |
| 2 · sol parado · seed 132 | 91 | 59194 | 59123 (42357 / 733 / 16033) | 614 | 511 | 6.0 → 3.0 | 7.0 → 3.0 | 0% → 74% | `fbaddf806d9bef81` |
| 3 · sol anda 0.05 · seed 131 | 0 | 35326 | 35346 (32432 / 256 / 2658) | 0 | 0 | 6.0 → 0.0 | 7.0 → 0.0 | 0% → 0% | `8e8806aa9d5069dd` |
| 4 · sol anda 0.05 · seed 132 | 0 | 47229 | 47249 (36370 / 236 / 10643) | 0 | 0 | 6.0 → 0.0 | 7.0 → 0.0 | 0% → 0% | `b36b1c6bfcd3effa` |
| 5 · sol anda 0.1 · seed 131 | 44 | 10776 | 10752 (1818 / 163 / 8771) | 2180 | 260 | 6.0 → 7.7 | 7.0 → 7.8 | 0% → 1% | `504bb204ec63d97a` |
| 6 · sol anda 0.1 · seed 132 | 46 | 17238 | 17212 (3134 / 1974 / 12104) | 1331 | 569 | 6.0 → 7.6 | 7.0 → 5.8 | 0% → 0% | `bb30ad3769545488` |
| 7 · sol anda 0.2 · seed 131 | 0 | 16074 | 16094 (14474 / 263 / 1357) | 0 | 0 | 6.0 → 0.0 | 7.0 → 0.0 | 0% → 0% | `2665f1cc7e21b910` |
| 8 · sol anda 0.2 · seed 132 | 28 | 21106 | 21098 (4917 / 43 / 16138) | 635 | 474 | 6.0 → 7.1 | 7.0 → 8.0 | 0% → 15% | `48d0eddc2b8f9634` |
