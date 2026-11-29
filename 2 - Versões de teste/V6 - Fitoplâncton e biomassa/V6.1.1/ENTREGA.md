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
*(preenchida com o CI desta entrega)*

## Como testar
1. Abra uma run da Baseline e deixe a biomassa se formar.
2. Compare os ticks/s com a V6.1.0 no mesmo ponto da run.
3. As bolotas devem continuar se juntando, e a biomassa presa deve continuar dentro das colônias.

## Ficou de fora
- Grade grossa só para a gravidade (agregar casas distantes): fica para depois, se a medição mostrar que ainda pesa.
