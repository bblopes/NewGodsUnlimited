# V10.0.3 — Gráfico de rio

**Data:** 30/11/2026 · **Versão maior:** V10 — Linhagens e heranças · **Categoria:** 🖥️ Interface

## Pedido
- Ver as linhagens no tempo: um nó surgindo, tomando conta e outro sumindo (proposta V10, seção 5.4).

## Entregue
- **Demografia › Linhagens no tempo:** gráfico de áreas empilhadas. Cada faixa é um nó da árvore, com a cor do fundador do nó; a altura é a fatia da população. O resto fica na faixa cinza "outros".
- Passe o mouse numa faixa para ver o código do nó. A legenda mostra os 5 maiores na última amostra.
- A telemetria passa a guardar, em cada amostra (a cada 500 ticks), os 8 nós com mais vivas. Isso também vai para a gravação (`lin_ids` e `lin_alive` no `telemetria.jsonl`).
- **O que muda para você:** a simulação é a mesma.

## Medição
A simulação e o hash são os mesmos. O custo é uma passada nas células a cada amostra de telemetria (a cada 500 ticks). O gráfico foi testado com dados de exemplo.

## Como testar
1. Rode uma sessão por alguns milhares de ticks.
2. Em **Demografia**, procure o card **Linhagens no tempo**, logo depois de Diversidade genética.

## Ficou de fora
- Runs carregadas: as amostras antigas não têm os nós, então o rio começa do carregamento. A legenda (código e cor) não vai no save; nós de antes aparecem como `#?id` com cor provisória.
