# V8.1.0 — Peso pela energia guardada

**Data:** 29/11/2026 · **Versão maior:** V8 — Protocolos de pressão · **Categoria:** ✨ Funcionalidade

## Pedido
- Aumentar a penalidade de movimento das células grandes.
- A penalidade escala pela **energia guardada** (a célula está mais pesada), não pela área ou pelo raio.
- Em Células, um espaço para regular o impacto na velocidade, com **gráfico em tempo real** da velocidade em função da energia.
- Decisões caras dentro de Células; Queimar e custo mental vão para lá. (Mock aprovado às 21:48.)

## Entregue
- **Regra nova:** peso = 1 + energia ÷ energia de referência. Velocidade máxima = 8 ÷ peso^a. Custo do nado = 0,20 × peso^b (por ativação). O basal continua pelo raio.
- **Padrão:** ligado, referência 1.000, a = 0,5, b = 1. Desligado, volta a regra antiga (pelo raio).
- **Biologia › Células** agora tem três blocos: **Reprodução** (mínimo e limite), **Decisões caras** (custo mental, Queimar e os custos de decisão) e **Peso da energia no movimento** (liga/desliga, três sliders, gráfico ao vivo e tabela com 800, 5 mil e o limite, comparando com a regra antiga). O gráfico mostra os valores dos campos antes de aplicar, e as células vivas como pontos.
- A adesão da membrana foi para Fitoplâncton.
- **O que muda para você:** células grandes ficam bem mais lentas e caras de mover. Com 5 mil de energia: velocidade 41% (antes 58%) e nado 6× (antes 1,7×). Com 20 mil: 22% (antes 42%) e 21× (antes 2,3×). Saves antigos abrem com o peso ligado e os valores padrão.

## Medição
A biblioteca continua com a regra antiga por padrão: o benchmark e os testes do motor têm o mesmo hash da main. No programa, o peso vem ligado: **o hash de uma run nova muda de propósito**. Teste novo: fatores de peso, velocidade e custo, e limites dos parâmetros.

**Resultado honesto:** com os valores de partida, a pressão é forte (custo do nado 21× numa célula de 20 mil). A primeira run pode ter queda de população ou células que param de nadar quando cheias. Os sliders estão aí para isso.

## Como testar
1. Abrir o `.exe` e ir em Biologia › Células › Peso da energia no movimento.
2. Arrastar os sliders: o gráfico e a tabela mudam na hora. Aplicar.
3. Desligar "Usar o peso da energia" e aplicar: volta a regra antiga (curvas tracejadas).

## Ficou de fora
- Presets por seção e preset global (V9).
