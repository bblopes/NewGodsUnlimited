# BAT-0036 · Pensar de graça: custo mental zero com 8 seeds

**Pergunta:** Zerar só o custo de pensar já segura o cérebro?

**Previsão:** Sim: média de sensores lidos acima de 6,5 nas 8 seeds (as de fábrica deram 5,0).

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Rodada curta: 100 mil ticks (sugestão do Lopes: iterar rápido e só depois esticar).
- Pelo menos 4 seeds por condição: na rodada 2 a mesma condição deu viva numa seed e morta na outra, então uma seed só não decide nada.
- Mesmas seeds das BAT-0026, 0028, 0033 e 0034, que já têm a referência de fábrica.
- Só muda mental.

**Nota de quem encerrou:** Rodada 9 · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49183064424

Rodou no **ngu-placa 1.1.0**, de 2026-12-14T00:09:41Z a 2026-12-14T00:53:11Z, até o tick **300000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · mente de graça · seed 171 | 128 | 68932 | 68824 (7833 / 1031 / 59960) | 1466 | 253 | 6.0 → 8.0 | 7.0 → 8.6 | 0% → 26% | `b0c0a4be46d65d8c` |
| 2 · mente de graça · seed 172 | 164 | 27772 | 27628 (1055 / 1120 / 25453) | 2205 | 250 | 6.0 → 7.7 | 7.0 → 8.4 | 0% → 4% | `8fcb8ba243d63047` |
| 3 · mente de graça · seed 173 | 172 | 49316 | 49164 (8297 / 913 / 39954) | 2444 | 156 | 6.0 → 8.4 | 7.0 → 6.0 | 0% → 1% | `901bc1f7750bbddc` |
| 4 · mente de graça · seed 174 | 177 | 54950 | 54793 (11535 / 2417 / 40841) | 3062 | 159 | 6.0 → 3.8 | 7.0 → 4.7 | 0% → 0% | `d255ad6f360bb627` |
| 5 · mente de graça · seed 175 | 185 | 28771 | 28606 (1286 / 2021 / 25299) | 3053 | 148 | 6.0 → 3.7 | 7.0 → 2.1 | 0% → 0% | `85f886c319f25e0d` |
| 6 · mente de graça · seed 176 | 178 | 33537 | 33379 (2998 / 409 / 29972) | 2315 | 161 | 6.0 → 8.0 | 7.0 → 6.8 | 0% → 1% | `6e9d49e69250f222` |
| 7 · mente de graça · seed 177 | 377 | 122023 | 121666 (26885 / 629 / 94152) | 573 | 719 | 6.0 → 5.2 | 7.0 → 5.1 | 0% → 78% | `04839f30a6790bf9` |
| 8 · mente de graça · seed 178 | 162 | 43989 | 43847 (4054 / 1413 / 38380) | 2036 | 166 | 6.0 → 6.3 | 7.0 → 4.6 | 0% → 6% | `0a5a000399f6cbfd` |
