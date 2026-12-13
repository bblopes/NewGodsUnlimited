# BAT-0033 · Cérebro de graça v2: pensar também sem custo

**Pergunta:** Zerando também o custo de pensar, o cérebro para de encolher em todas as seeds?

**Previsão:** Sim: as 4 seeds terminam com 6 ou mais sensores lidos e 6 ou mais nós ativos.

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Rodada curta: 100 mil ticks (sugestão do Lopes: iterar rápido e só depois esticar).
- Pelo menos 4 seeds por condição: na rodada 2 a mesma condição deu viva numa seed e morta na outra, então uma seed só não decide nada.
- Mesmas seeds da BAT-0026 e BAT-0028.
- mental é o custo de energia por nó ativo; dc_sensor, por leitura de sensor.

**Nota de quem encerrou:** Rodada 8 · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49177230354

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T23:12:35Z a 2026-12-13T23:30:31Z, até o tick **300000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · sensor e mente de graça · seed 171 | 193 | 58216 | 58043 (8778 / 753 / 48512) | 2531 | 222 | 6.0 → 8.1 | 7.0 → 5.4 | 0% → 6% | `0eb1788e10201321` |
| 2 · sensor e mente de graça · seed 172 | 182 | 48529 | 48367 (7167 / 811 / 40389) | 2742 | 195 | 6.0 → 3.8 | 7.0 → 3.9 | 0% → 0% | `d4b316d2a5d1772a` |
| 3 · sensor e mente de graça · seed 173 | 186 | 48372 | 48206 (3922 / 340 / 43944) | 2711 | 184 | 6.0 → 8.2 | 7.0 → 6.8 | 0% → 3% | `20d862fcdaf6d211` |
| 4 · sensor e mente de graça · seed 174 | 116 | 62287 | 62191 (9111 / 2989 / 50091) | 1321 | 284 | 6.0 → 8.3 | 7.0 → 11.0 | 0% → 16% | `add1891b52ebbada` |
