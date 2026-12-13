# BAT-0021 · Membrana do fito: colônia mínima menor

**Pergunta:** Baixar o mínimo de colônia faz o fito formar membrana dentro de 100 mil ticks?

**Previsão:** Sim: com 3 aparecem colônias com membrana nas 4 seeds; com 8, quase nenhuma. As células comem menos fito protegido e a população cai um pouco.

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Rodada curta: 100 mil ticks (sugestão do Lopes: iterar rápido e só depois esticar).
- Pelo menos 4 seeds por condição: na rodada 2 a mesma condição deu viva numa seed e morta na outra, então uma seed só não decide nada.
- A membrana é vista entrando na placa (zoom); o resumo não conta membranas.
- Só muda membrane_min_colony; o resto é de fábrica.

**Nota de quem encerrou:** Rodada 4 · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49159161261

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T20:22:59Z a 2026-12-13T20:35:10Z, até o tick **100000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · colônia mínima 3 · seed 211 | 166 | 11521 | 11375 (856 / 247 / 10272) | 1929 | 93 | 6.0 → 11.8 | 7.0 → 8.7 | 0% → 4% | `5745b6d556000914` |
| 2 · colônia mínima 3 · seed 212 | 205 | 15758 | 15573 (1580 / 343 / 13650) | 2348 | 101 | 6.0 → 4.6 | 7.0 → 4.0 | 0% → 51% | `030a81a0c8f779a3` |
| 3 · colônia mínima 3 · seed 213 | 198 | 12830 | 12652 (1670 / 797 / 10185) | 2838 | 122 | 6.0 → 8.4 | 7.0 → 7.1 | 0% → 11% | `21a2e825007782cc` |
| 4 · colônia mínima 3 · seed 214 | 129 | 18737 | 18628 (2691 / 218 / 15719) | 1255 | 119 | 6.0 → 8.4 | 7.0 → 6.7 | 0% → 4% | `fc9136019be70823` |
| 5 · colônia mínima 8 · seed 211 | 158 | 16976 | 16838 (2636 / 477 / 13725) | 2474 | 81 | 6.0 → 7.1 | 7.0 → 5.2 | 0% → 0% | `a9c268315d0e2e7b` |
| 6 · colônia mínima 8 · seed 212 | 144 | 17069 | 16945 (3609 / 203 / 13133) | 1783 | 85 | 6.0 → 7.7 | 7.0 → 7.6 | 0% → 1% | `a3e19a064dc0a472` |
| 7 · colônia mínima 8 · seed 213 | 120 | 15064 | 14964 (1466 / 262 / 13236) | 1496 | 82 | 6.0 → 10.5 | 7.0 → 7.9 | 0% → 46% | `0e4ed55662c5504c` |
| 8 · colônia mínima 8 · seed 214 | 142 | 8798 | 8676 (279 / 163 / 8234) | 2002 | 89 | 6.0 → 8.4 | 7.0 → 8.9 | 0% → 3% | `6daff203f04e9fe3` |
