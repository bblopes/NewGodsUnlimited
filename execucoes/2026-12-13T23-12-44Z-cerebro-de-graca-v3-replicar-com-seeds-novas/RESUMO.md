# BAT-0034 · Cérebro de graça v3: replicar com seeds novas

**Pergunta:** O sensor sem custo segura o cérebro também em seeds novas?

**Previsão:** Sim: média de sensores lidos no tick 300 mil pelo menos 1,5 acima com custo zero.

**O que esta bateria assume:**

- Base da âncora (BAT-0008): regras de fábrica, placa de 1.000 × 1.000, 20 fundadoras Ideal, 40 colônias de fito, células entram com 100 fitos.
- Rodada curta: 100 mil ticks (sugestão do Lopes: iterar rápido e só depois esticar).
- Pelo menos 4 seeds por condição: na rodada 2 a mesma condição deu viva numa seed e morta na outra, então uma seed só não decide nada.
- Seeds novas, nunca usadas antes.
- Só muda dc_sensor.

**Nota de quem encerrou:** Rodada 8 · Linux (GitHub Actions, 4 núcleos): https://github.com/bblopes/NewGodsUnlimited/actions/runs/49177230354

Rodou no **ngu-placa 1.1.0**, de 2026-12-13T23:12:44Z a 2026-12-13T23:58:49Z, até o tick **300000**. Encerrada por: conclusão.

Primeira → última amostra de cada placa. Sensores = sensores externos lidos por célula por tick; Rep = fração do tempo com o motor Reproduzir ligado.

| Placa | Vivas | Nascimentos | Mortes (fome / idade / fagocitose) | Idade média | Geração máx. | Sensores | Nós ativos | Rep | Hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 · sensor custa 0 · seed 175 | 162 | 50471 | 50329 (7227 / 2256 / 40846) | 2066 | 190 | 6.0 → 3.7 | 7.0 → 3.9 | 0% → 2% | `ed22c2b7761b7991` |
| 2 · sensor custa 0 · seed 176 | 193 | 61779 | 61606 (12290 / 255 / 49061) | 3119 | 138 | 6.0 → 5.9 | 7.0 → 4.1 | 0% → 10% | `e2f4de25cb21c47d` |
| 3 · sensor custa 0 · seed 177 | 160 | 28781 | 28641 (686 / 827 / 27128) | 2034 | 215 | 6.0 → 5.4 | 7.0 → 4.2 | 0% → 14% | `b059ac1f16559d61` |
| 4 · sensor custa 0 · seed 178 | 148 | 43568 | 43440 (2944 / 1637 / 38859) | 1612 | 252 | 6.0 → 8.9 | 7.0 → 6.9 | 0% → 0% | `4be0a2552d9de83b` |
| 5 · sensor custa 0.0015 · seed 175 | 183 | 33713 | 33550 (3736 / 844 / 28970) | 2489 | 201 | 6.0 → 4.1 | 7.0 → 4.9 | 0% → 12% | `03cf5815766c9c2a` |
| 6 · sensor custa 0.0015 · seed 176 | 174 | 25365 | 25211 (1460 / 470 / 23281) | 2638 | 164 | 6.0 → 6.5 | 7.0 → 4.9 | 0% → 1% | `0b1e646acb142877` |
| 7 · sensor custa 0.0015 · seed 177 | 125 | 58965 | 58860 (12341 / 155 / 46364) | 1193 | 316 | 6.0 → 9.6 | 7.0 → 9.0 | 0% → 18% | `1f47c31ec7c22abe` |
| 8 · sensor custa 0.0015 · seed 178 | 178 | 44210 | 44052 (7155 / 1074 / 35823) | 2665 | 161 | 6.0 → 4.4 | 7.0 → 4.8 | 0% → 0% | `ac638078742b32ce` |
