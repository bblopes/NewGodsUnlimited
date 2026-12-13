# BAT-0011 · Dividir cedo ou tarde (v2)

**Pergunta:** Qual mínimo de divisão deixa a população maior e mais estável?

**Previsão:** Com 60 a população sobe rápido e despenca; com 480 fica pequena mas estável; 120 e 240 ficam no meio.

**O que esta bateria assume:**

- Regras de fábrica do Sandbox (sol 100%, fito vale 50, divide com 120). As regras da run "muito bom" (sol 9%) deixaram as placas sem comida nas BAT-0002 a 0007.
- Placa de 1.000 × 1.000: maior que as de 300, que se mostraram pequenas demais.
- 20 fundadoras por placa, célula Ideal (baseline_auto). Com uma só, a placa vira loteria: a BAT-0003 morreu de fome antes de comer.
- 40 colônias de fito no começo e as células só entram com 100 fitos na placa (a placa de 1.000 segura uns 400).
- Calibrado no motor antes de entregar: com essa base a placa ficou viva até 100 mil ticks, com 110 a 125 células e 400 fitos.
- Mesma seed nas quatro placas: o que muda é só quando a célula divide.

**Nota de quem encerrou:** Rodada 1 do loop (Claude) · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49134585016

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T16:31:50Z a 2026-12-13T16:52:27Z, até o tick **300000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · divide com 60 | 157 | 34046 | 33909 (1823 / 432 / 31654) | 2170 | 165 | 6.0 → 8.2 | 7.0 → 6.1 | 0% → 5% | `840898feb2cce706` |
| 2 · divide com 120 | 190 | 43305 | 43135 (4828 / 988 / 37319) | 2370 | 181 | 6.0 → 2.4 | 7.0 → 2.9 | 0% → 7% | `25fa21a9347a5547` |
| 3 · divide com 240 | 152 | 31858 | 31726 (815 / 1870 / 29041) | 1893 | 291 | 6.0 → 10.8 | 7.0 → 6.9 | 0% → 19% | `dbeb0aea31d475f9` |
| 4 · divide com 480 | 170 | 24743 | 24593 (255 / 419 / 23919) | 2483 | 172 | 6.0 → 8.7 | 7.0 → 8.2 | 0% → 3% | `569f865a74c925ca` |
