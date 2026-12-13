# BAT-0018 · Canibalismo caro (v2, com réplicas)

**Pergunta:** Encarecer a fagocitose troca canibalismo por comer fito e aumenta a população, de forma consistente entre seeds?

**Previsão:** Com 5, nas 4 seeds a fagocitose cai para menos da metade das mortes e a população fica acima da âncora (mais de 250 células).

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Rodada curta: 100 mil ticks (sugestão do Lopes: iterar rápido e só depois esticar).
- Pelo menos 4 seeds por condição: na rodada 2 a mesma condição deu viva numa seed e morta na outra, então uma seed só não decide nada.
- Na validação da BAT-0014 (uma seed), com 5 a população foi a 705 e a fagocitose caiu de 74% para 37% das mortes.

**Nota de quem encerrou:** Rodada 3 do loop (Claude) · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49142311796

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T17:44:41Z a 2026-12-13T18:08:47Z, até o tick **100000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · fagocitar custa 0.4 · seed 181 | 149 | 11997 | 11868 (795 / 391 / 10682) | 1648 | 81 | 6.0 → 7.4 | 7.0 → 4.4 | 0% → 1% | `c39faa9b76e72988` |
| 2 · fagocitar custa 0.4 · seed 182 | 138 | 32411 | 32293 (8695 / 338 / 23260) | 2211 | 106 | 6.0 → 9.1 | 7.0 → 7.9 | 0% → 14% | `4665e2a42266c7e8` |
| 3 · fagocitar custa 0.4 · seed 183 | 106 | 18644 | 18558 (3668 / 86 / 14804) | 1178 | 145 | 6.0 → 8.7 | 7.0 → 8.1 | 0% → 12% | `4efa4488f0b00a17` |
| 4 · fagocitar custa 0.4 · seed 184 | 138 | 24943 | 24825 (3946 / 374 / 20505) | 1843 | 192 | 6.0 → 2.5 | 7.0 → 2.6 | 0% → 0% | `f3ab0fd04681fae7` |
| 5 · fagocitar custa 5 · seed 181 | 128 | 22097 | 21989 (8097 / 297 / 13595) | 2408 | 81 | 6.0 → 5.9 | 7.0 → 7.1 | 0% → 12% | `bf95b422912f1c91` |
| 6 · fagocitar custa 5 · seed 182 | 883 | 54373 | 53510 (50714 / 491 / 2305) | 815 | 309 | 6.0 → 2.3 | 7.0 → 2.5 | 0% → 93% | `6c193d5988a4a557` |
| 7 · fagocitar custa 5 · seed 183 | 862 | 55791 | 54949 (38848 / 161 / 15940) | 1025 | 354 | 6.0 → 2.3 | 7.0 → 2.6 | 0% → 97% | `af2302e482f9bc26` |
| 8 · fagocitar custa 5 · seed 184 | 889 | 49454 | 48585 (45325 / 154 / 3106) | 948 | 313 | 6.0 → 3.2 | 7.0 → 2.2 | 0% → 100% | `ef6b9dce15374f83` |
