# V6.1.1 — Gravidade da biomassa mais barata

**Data:** 29/11/2026 · **Versão maior:** V6 — Fitoplâncton e biomassa · **Categoria:** ⚡ Otimização

## Pedido
- "Pode seguir. Você vai otimizar agora, né?" Aprovou a proposta da V6.1.0: gravidade da biomassa mais barata.

## Entregue
- A gravidade, o puxão da colônia e a soltura da biomassa presa passam a ser calculados a cada 4 ticks, e o acumulado desses 4 ticks é aplicado de uma vez.
- A corrente continua a cada tick, assim como a fusão, a acreção e as mordidas.
- A grade da gravidade só é montada nos ticks em que ela é calculada.
- **O que muda para você:** a biomassa anda do mesmo jeito, em média, mas em passos de 4 ticks. Na tela isso não aparece, porque cada quadro mostra vários ticks. O hash muda: as contas da gravidade agora acontecem em outro ritmo.

## Medição
Mesma máquina do GitHub, V6.1.0 × V6.1.1 (1 thread):

| Caso | V6.1.0 (ticks/s) | V6.1.1 (ticks/s) | Ganho | Estado igual | Comportamento igual |
|---|---:|---:|---:|---|---|
| realista-100 | 6188 | 6185 | 1,02× | não | sim |
| estresse-300 | 950 | 955 | 0,99× | sim | sim |
| sessao-100 | 484 | 526 | 1,09× | não | sim |
| sessao-200 | 464 | 500 | 1,08× | não | sim |

**Resultado honesto:** rendeu pouco. A etapa da biomassa caiu de 618 para 466 µs/tick, e a sessão ganhou só 8–9%. Ou seja, a gravidade **não** era o que mais pesava: o resto está no movimento, na fusão e nas grades de cada tick. O próximo passo é medir cada parte separada antes de mexer de novo. 101 testes passaram. O comportamento das células é o mesmo; o estado do mundo muda porque a biomassa anda em outro ritmo.

## Como testar
1. Abra uma run da Baseline e deixe a biomassa se formar.
2. Compare os ticks/s com a V6.1.0 no mesmo ponto da run.
3. As bolotas devem continuar se juntando, e a biomassa presa deve continuar dentro das colônias.

## Ficou de fora
- Grade grossa só para a gravidade (agregar casas distantes): fica para depois, se a medição mostrar que ainda pesa.
