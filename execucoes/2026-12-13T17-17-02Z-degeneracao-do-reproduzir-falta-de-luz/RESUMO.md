# BAT-0015 · Degeneração do Reproduzir: falta de luz?

**Pergunta:** Quanto menor a área com luz, mais a célula vira só reprodução?

**Previsão:** O Reproduzir sobe conforme a mancha encolhe: placa inteira abaixo de 15%, mancha de 300 acima de 80%.

**O que esta bateria assume:**

- Base da BAT-0008 (âncora): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Régua da rodada 1: com essa base, 4 seeds terminaram 300 mil ticks com 139 a 189 células (média 168, ±12%). Diferença menor que isso é ruído de seed.
- Células entram com 60 fitos em todas, para a mancha pequena não travar o começo.

**Nota de quem encerrou:** Rodada 2 do loop (Claude) · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49139342012

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T17:17:02Z a 2026-12-13T17:29:35Z, até o tick **300000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · luz na placa toda | 174 | 52742 | 52588 (14501 / 1303 / 36784) | 2214 | 182 | 6.0 → 2.0 | 7.0 → 2.1 | 0% → 8% | `59dc48324833c265` |
| 2 · mancha 600 | 114 | 43268 | 43174 (6773 / 341 / 36060) | 2002 | 266 | 6.0 → 5.8 | 7.0 → 5.7 | 0% → 45% | `a2f4c4ca4a902287` |
| 3 · mancha 450 | 0 | 36409 | 36429 (34698 / 24 / 1707) | 0 | 0 | 6.0 → 0.0 | 7.0 → 0.0 | 0% → 0% | `612371cc18763517` |
| 4 · mancha 300 | 34 | 6047 | 6033 (1823 / 150 / 4060) | 3076 | 339 | 0.0 → 8.0 | 0.0 → 6.9 | 0% → 0% | `c5cf93218445d461` |
