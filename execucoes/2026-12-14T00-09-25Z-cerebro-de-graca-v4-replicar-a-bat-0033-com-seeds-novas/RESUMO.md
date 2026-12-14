# BAT-0037 · Cérebro de graça v4: replicar a BAT-0033 com seeds novas

**Pergunta:** Com sensor e mente de graça, o cérebro fica grande também nas seeds 175 a 178?

**Previsão:** Sim: média de sensores lidos acima de 7 (fábrica nessas seeds: 6,2).

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Rodada curta: 100 mil ticks (sugestão do Lopes: iterar rápido e só depois esticar).
- Pelo menos 4 seeds por condição: na rodada 2 a mesma condição deu viva numa seed e morta na outra, então uma seed só não decide nada.
- Mesmas seeds da BAT-0034.

**Nota de quem encerrou:** Rodada 9 · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49183064424

Rodou no **ngu-placa 1.1.0**, de 2026-12-14T00:09:25Z a 2026-12-14T00:28:03Z, até o tick **300000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · sensor e mente de graça · seed 175 | 180 | 54997 | 54837 (6602 / 3498 / 44737) | 2183 | 281 | 6.0 → 3.0 | 7.0 → 3.8 | 0% → 0% | `487f03808332b37c` |
| 2 · sensor e mente de graça · seed 176 | 153 | 31753 | 31620 (1211 / 2406 / 28003) | 1837 | 227 | 6.0 → 7.3 | 7.0 → 7.0 | 0% → 0% | `4fd1822a548d9d0c` |
| 3 · sensor e mente de graça · seed 177 | 179 | 37153 | 36994 (1506 / 876 / 34612) | 2608 | 188 | 6.0 → 6.4 | 7.0 → 5.7 | 0% → 0% | `aa7015069f358d5a` |
| 4 · sensor e mente de graça · seed 178 | 181 | 44155 | 43994 (3407 / 1404 / 39183) | 2813 | 181 | 6.0 → 8.6 | 7.0 → 4.0 | 0% → 0% | `5adbc42393cd0a48` |
