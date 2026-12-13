# BAT-0017 · Dois regimes: canibais ou reprodutores?

**Pergunta:** Com que frequência a mesma regra cai em cada regime, e já dá para ver a diferença aos 100 mil ticks?

**Previsão:** De 1 a 3 das 8 placas vão para o regime reprodutor (mais de 600 células e Reproduzir acima de 80%); as outras ficam entre 100 e 250 células.

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Rodada curta: 100 mil ticks (sugestão do Lopes: iterar rápido e só depois esticar).
- Pelo menos 4 seeds por condição: na rodada 2 a mesma condição deu viva numa seed e morta na outra, então uma seed só não decide nada.
- A seed 101 aqui é a mesma da BAT-0010; com o valor do fito sem efeito, ela repete a placa 2 de lá até 100 mil ticks.

**Nota de quem encerrou:** Rodada 3 do loop (Claude) · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49142311796

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T17:44:39Z a 2026-12-13T18:01:02Z, até o tick **100000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · seed 101 | 729 | 49678 | 48969 (44412 / 249 / 4308) | 1340 | 265 | 6.0 → 2.5 | 7.0 → 2.4 | 0% → 95% | `fc3618791e9f3fc0` |
| 2 · seed 171 | 152 | 32290 | 32158 (7020 / 223 / 24915) | 2141 | 96 | 6.0 → 6.8 | 7.0 → 5.9 | 0% → 4% | `e847a635460aacd4` |
| 3 · seed 172 | 116 | 17966 | 17870 (3827 / 213 / 13830) | 991 | 111 | 6.0 → 9.5 | 7.0 → 7.6 | 0% → 12% | `36aee1f855a1cb1d` |
| 4 · seed 173 | 124 | 21356 | 21252 (5207 / 339 / 15706) | 1439 | 91 | 6.0 → 7.0 | 7.0 → 5.4 | 0% → 4% | `751a9359bd97c3ff` |
| 5 · seed 174 | 106 | 42933 | 42847 (11317 / 623 / 30907) | 1042 | 117 | 6.0 → 6.7 | 7.0 → 5.8 | 0% → 5% | `f892587904f9a112` |
| 6 · seed 175 | 142 | 14363 | 14241 (3576 / 243 / 10422) | 2230 | 94 | 6.0 → 7.2 | 7.0 → 7.3 | 0% → 11% | `8508f3d420942ad3` |
| 7 · seed 176 | 150 | 10590 | 10460 (1385 / 271 / 8804) | 2251 | 83 | 6.0 → 6.2 | 7.0 → 4.7 | 0% → 7% | `4365ac2efe86f884` |
| 8 · seed 177 | 80 | 37395 | 37335 (11784 / 119 / 25432) | 824 | 116 | 6.0 → 10.1 | 7.0 → 8.5 | 0% → 0% | `a35b6a3cdfb56c96` |
