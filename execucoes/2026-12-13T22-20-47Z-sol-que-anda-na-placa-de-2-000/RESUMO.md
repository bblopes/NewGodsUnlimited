# BAT-0032 · Sol que anda na placa de 2.000

**Pergunta:** O efeito de refúgio do sol que anda fica mais forte numa placa ainda maior?

**Previsão:** Sim: com o sol andando, 4 de 4 vivas e mais células que com o sol parado.

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Rodada curta: 100 mil ticks (sugestão do Lopes: iterar rápido e só depois esticar).
- Pelo menos 4 seeds por condição: na rodada 2 a mesma condição deu viva numa seed e morta na outra, então uma seed só não decide nada.
- Mancha 600 mantém a fração de área iluminada parecida com a de 450 na placa de 1.500.
- Mais lenta: 8 placas de 2.000.

**Nota de quem encerrou:** Rodada 7 · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49171734019

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T22:20:47Z a 2026-12-13T22:29:49Z, até o tick **100000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · sol parado · seed 241 | 532 | 32239 | 31787 (24251 / 328 / 7208) | 677 | 314 | 0.0 → 8.0 | 0.0 → 4.0 | 0% → 86% | `79ba73109185b032` |
| 2 · sol parado · seed 242 | 65 | 10363 | 10378 (3365 / 663 / 6350) | 1154 | 113 | 0.0 → 11.7 | 0.0 → 6.0 | 0% → 1% | `192bae76820cf37b` |
| 3 · sol parado · seed 243 | 0 | 870 | 950 (744 / 39 / 167) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `9c60a9c1ae249d70` |
| 4 · sol parado · seed 244 | 698 | 39245 | 38627 (34245 / 121 / 4261) | 834 | 308 | 0.0 → 2.9 | 0.0 → 3.6 | 0% → 100% | `8a121ae96347a4f1` |
| 5 · sol anda 0.1 · seed 241 | 0 | 561 | 641 (344 / 13 / 284) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `292f193bf9f8705c` |
| 6 · sol anda 0.1 · seed 242 | 0 | 1094 | 1174 (509 / 4 / 661) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `080295bc6c6de8fc` |
| 7 · sol anda 0.1 · seed 243 | 0 | 783 | 863 (731 / 31 / 101) | 0 | 0 | 0.0 → 0.0 | 0.0 → 0.0 | 0% → 0% | `fc6b753ead2b5db6` |
| 8 · sol anda 0.1 · seed 244 | 750 | 31140 | 30470 (27487 / 171 / 2812) | 928 | 266 | 0.0 → 3.4 | 0.0 → 2.4 | 0% → 93% | `1d48dc13fcf512be` |
