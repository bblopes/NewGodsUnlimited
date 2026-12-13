# BAT-0010 · Valor do fito (v2)

**Pergunta:** A população cresce na proporção do valor do fito, ou o fito acaba e ela cai do mesmo jeito?

**Previsão:** Com 100 e 200 a população sobe no começo, come o fito até perto de zero e oscila mais; com 25 fica menor e mais estável.

**O que esta bateria assume:**

- Regras de fábrica do Sandbox (sol 100%, fito vale 50, divide com 120). As regras da run "muito bom" (sol 9%) deixaram as placas sem comida nas BAT-0002 a 0007.
- Placa de 1.000 × 1.000: maior que as de 300, que se mostraram pequenas demais.
- 20 fundadoras por placa, célula Ideal (baseline_auto). Com uma só, a placa vira loteria: a BAT-0003 morreu de fome antes de comer.
- 40 colônias de fito no começo e as células só entram com 100 fitos na placa (a placa de 1.000 segura uns 400).
- Calibrado no motor antes de entregar: com essa base a placa ficou viva até 100 mil ticks, com 110 a 125 células e 400 fitos.
- Mesma seed nas quatro placas: o que muda entre elas é só o valor do fito.

**Nota de quem encerrou:** Rodada 1 do loop (Claude) · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49134585016

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T16:32:02Z a 2026-12-13T17:23:46Z, até o tick **300000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · fito vale 25 | 1000 | 143975 | 142995 (137484 / 1203 / 4308) | 935 | 783 | 6.0 → 3.6 | 7.0 → 3.1 | 0% → 99% | `e46be4dfec1edf88` |
| 2 · fito vale 50 | 1000 | 143975 | 142995 (137484 / 1203 / 4308) | 935 | 783 | 6.0 → 3.6 | 7.0 → 3.1 | 0% → 99% | `e46be4dfec1edf88` |
| 3 · fito vale 100 | 1000 | 143975 | 142995 (137484 / 1203 / 4308) | 935 | 783 | 6.0 → 3.6 | 7.0 → 3.1 | 0% → 99% | `e46be4dfec1edf88` |
| 4 · fito vale 200 | 1000 | 143975 | 142995 (137484 / 1203 / 4308) | 935 | 783 | 6.0 → 3.6 | 7.0 → 3.1 | 0% → 99% | `e46be4dfec1edf88` |
