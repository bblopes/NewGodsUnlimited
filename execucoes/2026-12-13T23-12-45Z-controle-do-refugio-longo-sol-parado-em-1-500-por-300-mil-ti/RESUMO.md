# BAT-0035 · Controle do refúgio longo: sol parado em 1.500 por 300 mil ticks

**Pergunta:** No longo prazo, o sol parado segura mais ou menos placas que o sol andando a 0,1?

**Previsão:** Parecido: 2 ou 3 de 4 vivas, sem diferença clara para o sol andando (2 de 4).

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Rodada curta: 100 mil ticks (sugestão do Lopes: iterar rápido e só depois esticar).
- Pelo menos 4 seeds por condição: na rodada 2 a mesma condição deu viva numa seed e morta na outra, então uma seed só não decide nada.
- Mesmas seeds e placa da BAT-0031; até 100 mil deve repetir a metade parada da BAT-0025.

**Nota de quem encerrou:** Rodada 8 · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49177230354

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T23:12:45Z a 2026-12-13T23:19:17Z, até o tick **300000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · sol parado · seed 235 | 376 | 16512 | 16181 (2820 / 1096 / 12265) | 447 | 407 | 0.0 → 6.2 | 0.0 → 9.0 | 0% → 67% | `7556ae322b496608` |
| 2 · sol parado · seed 236 | 432 | 83631 | 83244 (82011 / 156 / 1077) | 789 | 1091 | 0.0 → 3.0 | 0.0 → 3.0 | 0% → 100% | `764749d4b05e7eb2` |
| 3 · sol parado · seed 237 | 0 | 8334 | 8379 (1740 / 716 / 5923) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `4a3ead4872bd3a79` |
| 4 · sol parado · seed 238 | 0 | 6652 | 6697 (4366 / 24 / 2307) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `c46aa1aebe40c038` |
