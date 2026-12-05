# V11.0.3 — Seres vivos: observado obrigatório com halo

**Data:** 05/12/2026 · **Versão maior:** V11 — Revamp da navegação · **Categoria:** 🖥️ Interface

## Pedido
- Aba "Seres vivos" com dois cards grandes: Célula e Colônia.
- Dentro de Célula ou Colônia, sempre há um ser observado, com destaque claro (halo) na arena.
- Se a célula observada morrer, seguir um filho vivo aleatório; sem filhos, a próxima. Se a colônia acabar, seguir a mais próxima.

## Entregue
- **Aba Seres vivos** (no lugar de Células e Colônia), com os cards **Célula** e **Colônia**. **← Seres vivos** (ou o botão voltar do mouse) volta para os cards.
- **Célula:** ao entrar, já seleciona a célula mais perto do centro da câmera (se nenhuma estiver selecionada). A célula observada ganha um **halo azul pulsando**.
  - Morreu: segue um **filho vivo aleatório**; sem filhos vivos, a **célula mais próxima** de onde ela estava. A barra de status diz para quem foi.
- **Colônia:** ao entrar, seleciona a maior colônia (se nenhuma estiver escolhida). Se ela acabar, segue a **colônia mais próxima**. O destaque da colônia é o de sempre.
- Clicar numa célula na arena abre Seres vivos › Célula com ela.
- **O que muda para você:** só a interface.

## Medição
Só interface: hash igual ao da V11.0.2.

## Como testar
1. Abra **Seres vivos › Célula**: uma célula já aparece selecionada, com halo.
2. Deixe rodar até ela morrer: a seleção pula para um filho (ou para a mais próxima) e a barra de status avisa.
3. Abra **Seres vivos › Colônia**: a maior colônia já vem selecionada.

## Ficou de fora
- Botões "anterior / próxima" para trocar o observado (hoje: clicar na arena ou as teclas [ e ]).
