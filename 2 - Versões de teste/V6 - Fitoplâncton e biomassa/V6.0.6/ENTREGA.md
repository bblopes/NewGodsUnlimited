# V6.0.6 — Membrana só em colônia grande, fina não bloqueia

**Data:** 29/11/2026 · **Versão maior:** V6 — Fitoplâncton e biomassa

## Pedido
- A célula Baseline não conseguia comer fito: "precisa fazer um indivíduo funcionar".
- "Agrupamentos de 2, 3 fitoplânctons não é para ter membrana", e nem membrana visível.
- A membrana só passa a valer com uma quantidade X de fitos, e só bloqueia a partir de uma grossura mínima.
- "A membrana mais grossa possível tá muito grossa… meio cancerígena a visão."

## Entregue
- **Colônia mínima (padrão 8 fitos):** colônia menor não forma membrana. A energia do canal Membrana fica guardada e vira membrana quando a colônia cresce.
- **Grossura que bloqueia (padrão 6 pontos):** abaixo disso a membrana não segura a célula nem protege a comida. Queimar a borda até aqui abre passagem.
- **Grossura máxima (padrão 40 pontos):** teto para qualquer colônia (antes passava de 500).
- **Desenho:** só aparece membrana em colônia que tem membrana, com espessura proporcional à grossura (bem mais fina que antes).
- Três controles novos em Biologia › Fitoplâncton: *colônia mínima*, *grossura que bloqueia* e *grossura máxima*.
- **O que muda para você:** a regra mudou de propósito, então a mesma seed não repete runs antigas. Presets salvos sem esses campos abrem com os padrões novos.

## Medição
Laboratório do Claude (motor sem interface, mapa padrão, seed 847291530, 40 Baseline inseridas no tick 6000):

| Cenário | V6.0.5 · pop. / nascimentos | V6.0.6 · pop. / nascimentos | Fitos blindados |
|---|---|---|---|
| Padrões (vida do fito 600), tick 14000 | 0 / 0 | 959 / 2348 | 99,6% → 2,6% |
| Vida do fito 4240, tick 17500 | 32 / 238 (sem teto) | 207 / 677 | 82% → 47% |

Velocidade (CI, mesma máquina, V6.0.5 × V6.0.6):

| Caso | V6.0.5 (ticks/s) | V6.0.6 (ticks/s) | Ganho | Estado igual | Comportamento igual |
|---|---:|---:|---:|---|---|
| realista-100 | 6054 | 6774 | 1,11× | não (regra nova) | não |
| estresse-300 | 998 | 955 | 0,97× | não (regra nova) | não |
| sessao-100 | 730 | 780 | 1,06× | não (regra nova) | não |
| sessao-200 | 759 | 726 | 0,96× | não (regra nova) | não |

**Resultado honesto:** a velocidade fica igual (as diferenças estão dentro da variação da máquina). O hash do estado muda (regra nova, de propósito). Com os padrões, quase nenhuma colônia chega a 8 fitos, então quase não há membrana: as células comem, a população explode e oscila com o fito. A membrana aparece de verdade com vida do fito longa. O começo da run continua difícil: no tick 0 há ~80 fitos no mapa e as células iniciais morrem de fome em ~450 ticks. Insira as células depois que o fito crescer (pré-aquecimento fica para a próxima).

## Como testar
1. Biologia › Fitoplâncton: confira os três controles novos (8 · 6 · 40).
2. Reinicie e deixe rodar uns 6000 ticks sem células (ou até ~3000 fitos).
3. Insira umas 40 Baseline no meio do fito: elas devem comer, se dividir e a população crescer.
4. Suba a *Vida-base sem sol* para ~4000 e veja as colônias grandes ganharem membrana fina; grupos pequenos ficam sem.

## Ficou de fora
- Pré-aquecimento (células só entram quando houver fito suficiente).
- Fitos mais grudados (espaço menor entre fitos): testado no laboratório, sozinho não ajuda; fica para depois desta.
