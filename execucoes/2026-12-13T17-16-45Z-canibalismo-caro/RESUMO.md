# BAT-0014 · Canibalismo caro

**Pergunta:** Encarecer a fagocitose troca canibalismo por comer fito, e muda os sensores lidos?

**Previsão:** Com 2,5 ou mais, a fração de mortes por fagocitose cai de 80% para menos de 40%, a população sobe e os sensores lidos também.

**O que esta bateria assume:**

- Base da BAT-0008 (âncora): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Régua da rodada 1: com essa base, 4 seeds terminaram 300 mil ticks com 139 a 189 células (média 168, ±12%). Diferença menor que isso é ruído de seed.
- Mesma seed nas quatro: muda só o custo de decidir fagocitar.
- dc_phago é o custo de decisão da fagocitose (V7.1.0), não a energia ganha ao comer. O motor limita em 5.
- Na validação (40 mil ticks), com 5 a população foi a 705 células e a fagocitose caiu para 37% das mortes, contra 74% na fábrica.

**Nota de quem encerrou:** Rodada 2 do loop (Claude) · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49139342012

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T17:16:45Z a 2026-12-13T17:51:43Z, até o tick **300000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · fagocitar custa 0.4 | 170 | 46134 | 45984 (5113 / 739 / 40132) | 2493 | 203 | 6.0 → 7.0 | 7.0 → 5.0 | 0% → 36% | `263249e0801327cc` |
| 2 · fagocitar custa 1.2 | 543 | 121298 | 120775 (34790 / 340 / 85645) | 523 | 842 | 6.0 → 2.4 | 7.0 → 2.3 | 0% → 99% | `0d4538937b95c1f9` |
| 3 · fagocitar custa 2.5 | 111 | 108431 | 108340 (43946 / 950 / 63444) | 1151 | 361 | 6.0 → 10.1 | 7.0 → 7.4 | 0% → 79% | `c39f3e92a028db20` |
| 4 · fagocitar custa 5 | 834 | 150635 | 149821 (133222 / 113 / 16486) | 829 | 802 | 6.0 → 2.0 | 7.0 → 2.0 | 0% → 100% | `6837c024b2cd3cc7` |
