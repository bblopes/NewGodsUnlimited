# BAT-0022 · Placa grande curta: 2.000 com 4 seeds

**Pergunta:** A placa grande sempre fica estável e no regime canibal?

**Previsão:** Sim: as 4 seeds acima de 500 células, nenhuma com Reproduzir acima de 50%.

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Rodada curta: 100 mil ticks (sugestão do Lopes: iterar rápido e só depois esticar).
- Pelo menos 4 seeds por condição: na rodada 2 a mesma condição deu viva numa seed e morta na outra, então uma seed só não decide nada.
- Placa 4× maior que a âncora, com 4× as fundadoras e colônias.
- Mais lenta: a BAT-0016 levou 47 min para 2 placas.

**Nota de quem encerrou:** Rodada 4 · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49159161261

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T20:23:03Z a 2026-12-13T20:45:35Z, até o tick **100000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · 2.000 · seed 221 | 471 | 90810 | 90419 (8462 / 1181 / 80776) | 1269 | 126 | 6.0 → 10.3 | 7.0 → 8.2 | 0% → 6% | `ef304afc6ccbde8b` |
| 2 · 2.000 · seed 222 | 667 | 65289 | 64702 (10439 / 994 / 53269) | 2199 | 97 | 6.0 → 5.6 | 7.0 → 5.2 | 0% → 32% | `ce27dd2876308a4b` |
| 3 · 2.000 · seed 223 | 595 | 111749 | 111234 (24266 / 318 / 86650) | 1800 | 96 | 6.0 → 7.4 | 7.0 → 6.8 | 0% → 4% | `451a5c412dbe60b1` |
| 4 · 2.000 · seed 224 | 570 | 82588 | 82098 (10569 / 1355 / 70174) | 1912 | 120 | 6.0 → 8.3 | 7.0 → 6.9 | 0% → 18% | `6be8d89ffbfe5952` |
