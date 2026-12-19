# Rodada TESTE-V13-6-4

Execução: https://github.com/bblopes/NewGodsUnlimited/actions/runs/50512343114 · resultado das máquinas: **success** · fechada em 2026-12-19T16:41:33Z

# BAT-0008 · Âncora: placa viva de 1.000 (réplicas)

**Pergunta:** Quanto a população e os sensores lidos variam só pela seed?

**Previsão:** As 4 placas chegam a 300 mil ticks vivas, com 80 a 160 células, e a população final varia menos de 30% em torno da média.

**O que esta bateria assume:**

- Regras de fábrica do Sandbox (sol 100%, fito vale 50, divide com 120). As regras da run "muito bom" (sol 9%) deixaram as placas sem comida nas BAT-0002 a 0007.
- Placa de 1.000 × 1.000: maior que as de 300, que se mostraram pequenas demais.
- 20 fundadoras por placa, célula Ideal (baseline_auto). Com uma só, a placa vira loteria: a BAT-0003 morreu de fome antes de comer.
- 40 colônias de fito no começo e as células só entram com 100 fitos na placa (a placa de 1.000 segura uns 400).
- Calibrado no motor antes de entregar: com essa base a placa ficou viva até 100 mil ticks, com 110 a 125 células e 400 fitos.

**Nota de quem encerrou:** teste da V13.6.4 · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/50512343114

Rodou no **ngu-placa 1.1.0**, de 2026-12-19T16:40:56Z a 2026-12-19T16:41:03Z, até o tick **5000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · seed 81 | 67 | 130 | 83 (20 / 0 / 63) | 1025 | 8 | 6.0 → 7.0 | 7.0 → 7.4 | 0% → 4% | `a0f5dc558079e370` |
| 2 · seed 82 | 205 | 694 | 509 (299 / 0 / 210) | 566 | 23 | 6.0 → 8.1 | 7.0 → 7.7 | 0% → 69% | `56a384fd01c5910c` |
| 3 · seed 83 | 73 | 124 | 71 (26 / 0 / 45) | 1090 | 10 | 6.0 → 7.1 | 7.0 → 7.8 | 0% → 2% | `4767c7435053af54` |
| 4 · seed 84 | 64 | 168 | 124 (34 / 0 / 90) | 1062 | 8 | 6.0 → 6.2 | 7.0 → 7.4 | 0% → 5% | `229c908d2c0a3662` |

Log: `execucoes/2026-12-19T16-40-56Z-ancora-placa-viva-de-1-000-replicas`

## ❌ EXEMPLO

Sem log nesta execução (a máquina falhou antes de gravar).

