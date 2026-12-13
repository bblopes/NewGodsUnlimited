# BAT-0020 · Canibalismo caro: custos do meio

**Pergunta:** O efeito de encarecer a fagocitose cresce aos poucos ou aparece de uma vez?

**Previsão:** Gradual: com 1,2 a população fica um pouco acima da âncora; com 2,5, perto do que a BAT-0018 mostrar para 5.

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Rodada curta: 100 mil ticks (sugestão do Lopes: iterar rápido e só depois esticar).
- Pelo menos 4 seeds por condição: na rodada 2 a mesma condição deu viva numa seed e morta na outra, então uma seed só não decide nada.
- Mesmas seeds da BAT-0018 (181 a 184), para comparar placa a placa.
- O motor limita o custo em 5.

**Nota de quem encerrou:** Rodada 4 · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49159161261

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T20:22:57Z a 2026-12-13T20:42:20Z, até o tick **100000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · fagocitar custa 1.2 · seed 181 | 903 | 47842 | 46959 (40558 / 96 / 6305) | 721 | 280 | 6.0 → 2.3 | 7.0 → 2.3 | 0% → 100% | `7f99b73b5ade2838` |
| 2 · fagocitar custa 1.2 · seed 182 | 152 | 8966 | 8834 (1861 / 347 / 6626) | 2674 | 80 | 6.0 → 7.1 | 7.0 → 5.2 | 0% → 0% | `423c0e210b82be27` |
| 3 · fagocitar custa 1.2 · seed 183 | 115 | 11739 | 11644 (1252 / 695 / 9697) | 1500 | 96 | 6.0 → 10.9 | 7.0 → 9.0 | 0% → 0% | `1eff8f820f968b8a` |
| 4 · fagocitar custa 1.2 · seed 184 | 135 | 16712 | 16597 (4612 / 265 / 11720) | 1633 | 89 | 6.0 → 9.4 | 7.0 → 5.5 | 0% → 1% | `343eec2399abb798` |
| 5 · fagocitar custa 2.5 · seed 181 | 118 | 32628 | 32530 (12908 / 415 / 19207) | 1521 | 92 | 6.0 → 8.4 | 7.0 → 6.0 | 0% → 0% | `a615f20ed4382d28` |
| 6 · fagocitar custa 2.5 · seed 182 | 178 | 39386 | 39228 (12730 / 104 / 26394) | 1960 | 68 | 6.0 → 10.3 | 7.0 → 6.8 | 0% → 9% | `e29594387e182aa4` |
| 7 · fagocitar custa 2.5 · seed 183 | 99 | 47981 | 47902 (11265 / 711 / 35926) | 1079 | 90 | 6.0 → 10.5 | 7.0 → 8.1 | 0% → 3% | `39b23f98288d58ad` |
| 8 · fagocitar custa 2.5 · seed 184 | 144 | 38217 | 38093 (8796 / 102 / 29195) | 1288 | 190 | 6.0 → 7.4 | 7.0 → 6.0 | 0% → 39% | `12501cd34957ac7f` |
