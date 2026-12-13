# BAT-0023 · Refúgio: sol que anda em placa de 1.500

**Pergunta:** Placa maior salva as populações do sol que anda?

**Previsão:** Não: mais escuro em volta, mais mortes; sol andando deixa no máximo 2 de 4 vivas, como na BAT-0019.

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Rodada curta: 100 mil ticks (sugestão do Lopes: iterar rápido e só depois esticar).
- Pelo menos 4 seeds por condição: na rodada 2 a mesma condição deu viva numa seed e morta na outra, então uma seed só não decide nada.
- Mesma mancha (450) e velocidade (0,1) da BAT-0019, só a placa cresce.
- Sol só anda com sun_dynamic ligado (V13.6.2+).

**Nota de quem encerrou:** Rodada 4 · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49159161261

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T20:23:06Z a 2026-12-13T20:28:46Z, até o tick **100000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · sol parado · seed 231 | 67 | 12250 | 12228 (5380 / 196 / 6652) | 472 | 157 | 0.0 → 13.1 | 0.0 → 9.6 | 0% → 53% | `c387c72ce370b6a0` |
| 2 · sol parado · seed 232 | 44 | 3113 | 3114 (461 / 94 / 2559) | 1044 | 95 | 0.0 → 8.8 | 0.0 → 7.2 | 0% → 7% | `421c56f4890012d4` |
| 3 · sol parado · seed 233 | 32 | 4623 | 4636 (1334 / 93 / 3209) | 772 | 106 | 0.0 → 7.0 | 0.0 → 8.0 | 0% → 13% | `ac9406d1ab02e782` |
| 4 · sol parado · seed 234 | 11 | 7880 | 7914 (1374 / 45 / 6495) | 1126 | 185 | 0.0 → 6.1 | 0.0 → 8.0 | 0% → 4% | `0afe3d18b955c3f8` |
| 5 · sol anda 0.1 · seed 231 | 47 | 6762 | 6760 (1359 / 24 / 5377) | 1722 | 121 | 0.0 → 12.3 | 0.0 → 8.1 | 0% → 3% | `7ffa0a7b3c0cafa6` |
| 6 · sol anda 0.1 · seed 232 | 56 | 3184 | 3173 (723 / 113 / 2337) | 915 | 112 | 0.0 → 10.0 | 0.0 → 8.0 | 0% → 33% | `6a315bf8cd725490` |
| 7 · sol anda 0.1 · seed 233 | 420 | 18372 | 17997 (15989 / 260 / 1748) | 894 | 239 | 0.0 → 3.8 | 0.0 → 4.5 | 0% → 97% | `61a86a577300e354` |
| 8 · sol anda 0.1 · seed 234 | 320 | 19389 | 19114 (17466 / 73 / 1575) | 829 | 310 | 0.0 → 5.0 | 0.0 → 3.0 | 0% → 100% | `14ae6eba0bc02512` |
