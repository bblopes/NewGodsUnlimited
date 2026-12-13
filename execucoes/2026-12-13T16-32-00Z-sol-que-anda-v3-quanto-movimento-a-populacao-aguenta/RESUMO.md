# BAT-0012 · Sol que anda (v3): quanto movimento a população aguenta?

**Pergunta:** A partir de que velocidade do sol a população não consegue mais seguir a luz?

**Previsão:** Parado e 0,25 chegam vivos a 300 mil ticks; 0,5 oscila forte; com 1 a população morre antes de 40 mil ticks.

**O que esta bateria assume:**

- Regras de fábrica do Sandbox (sol 100%, fito vale 50, divide com 120). As regras da run "muito bom" (sol 9%) deixaram as placas sem comida nas BAT-0002 a 0007.
- Placa de 1.000 × 1.000: maior que as de 300, que se mostraram pequenas demais.
- 20 fundadoras por placa, célula Ideal (baseline_auto). Com uma só, a placa vira loteria: a BAT-0003 morreu de fome antes de comer.
- 40 colônias de fito no começo e as células só entram com 100 fitos na placa (a placa de 1.000 segura uns 400).
- Mancha de sol de raio 450: a luz plena cobre uns 64% da placa no começo.
- Testado no motor: com a mancha de 450, o sol parado fica vivo (25 a 70 células) e o sol andando 1 mata a população perto de 25 mil ticks.
- Células entram com 60 fitos (em vez de 100), porque a mancha segura menos fito que a placa inteira.
- Sol que anda precisa do modo Dinâmico (V13.6.2 em diante).

**Nota de quem encerrou:** Rodada 1 do loop (Claude) · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49134585016

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T16:32:00Z a 2026-12-13T16:40:19Z, até o tick **300000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · sol parado | 302 | 75015 | 74733 (70875 / 383 / 3475) | 686 | 941 | 6.0 → 6.0 | 7.0 → 4.0 | 0% → 99% | `364c4171cb59ba88` |
| 2 · sol anda 0.25 | 0 | 1776 | 1796 (930 / 18 / 848) | 0 | 0 | 6.0 → 0.0 | 7.0 → 0.0 | 0% → 0% | `50c1815f0c2f6e0d` |
| 3 · sol anda 0.5 | 0 | 0 | 20 (20 / 0 / 0) | 0 | 0 | 6.0 → 0.0 | 7.0 → 0.0 | 0% → 0% | `29b0126c9e2ffffc` |
| 4 · sol anda 1 | 0 | 625 | 645 (185 / 36 / 424) | 0 | 0 | 6.0 → 0.0 | 7.0 → 0.0 | 0% → 0% | `6758c8d030a52600` |
