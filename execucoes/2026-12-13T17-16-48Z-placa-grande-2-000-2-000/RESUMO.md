# BAT-0016 · Placa grande: 2.000 × 2.000

**Pergunta:** A população cresce na proporção da área (uns 4 × 168 ≈ 670 células)?

**Previsão:** As 2 placas chegam vivas a 300 mil ticks com 450 a 900 células.

**O que esta bateria assume:**

- Base da BAT-0008 (âncora): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Régua da rodada 1: com essa base, 4 seeds terminaram 300 mil ticks com 139 a 189 células (média 168, ±12%). Diferença menor que isso é ruído de seed.
- Tudo multiplicado por 4 em relação à âncora: área, fundadoras, colônias e pré-aquecimento.
- É a bateria mais lenta da rodada.

**Nota de quem encerrou:** Rodada 2 do loop (Claude) · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49139342012

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T17:16:48Z a 2026-12-13T18:03:30Z, até o tick **300000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · 2.000 · seed 161 | 765 | 212673 | 211988 (29808 / 5929 / 176251) | 2964 | 212 | 6.0 → 2.8 | 7.0 → 2.9 | 0% → 37% | `75c8a3f2f3fcd6f9` |
| 2 · 2.000 · seed 162 | 796 | 164043 | 163327 (30140 / 6358 / 126829) | 3176 | 203 | 6.0 → 1.3 | 7.0 → 3.4 | 0% → 0% | `6b76d9673dbb09ce` |
