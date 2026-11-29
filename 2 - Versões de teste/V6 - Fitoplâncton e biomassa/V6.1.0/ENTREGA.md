# V6.1.0 — Biomassa

**Data:** 29/11/2026 · **Versão maior:** V6 — Fitoplâncton e biomassa

## Pedido
- "Vamos de biomassa. Vamos implementar."
- Das falas de 28/11:
  - A biomassa se junta em flocos e forma uma bolota gigante, que encolhe quando uma célula encosta e come.
  - Emite pouco feromônio.
  - Fito que morre dentro da colônia vira biomassa presa ali, que anda junto com a colônia.
  - 70% da energia de quem morre vira biomassa.

## Entregue
- **De onde vem:**
  - Fito que morre de velhice deixa 70% da energia dele (estoque + reserva da membrana + coesão).
  - Célula que morre de velhice deixa 70% da energia que tinha.
  - O excedente da fagocitose (quando o predador já está no teto) também vira biomassa.
  - Morte por fome não deixa nada.
- **Presa na colônia:** a biomassa de um fito que morreu ligado a uma colônia fica presa nela. Ela é puxada para o centro da colônia e só se funde com a biomassa da mesma colônia. Quando a colônia acaba, ela fica solta.
- **Flocos → bolota:** gravidade de curto alcance (150, cresce com o tamanho até 300) e fusão ao encostar, conservando energia e centro de massa. A corrente arrasta menos as bolotas grandes.
- **Comer:** a célula come por contato, mordendo a bolota mais próxima. A mordida é 25% de um fito por tick, × a área da célula, até o teto de energia.
- **Cheiro:** PF fraco, 10% do PF de um fito por 50 de energia. A visão das células também enxerga a biomassa.
- **Biologia › Biomassa:** controles de rendimento, gravidade, alcance, mordida e cheiro.
- **Camadas:** botão para mostrar ou esconder a biomassa.
- **Demografia:** card da biomassa. O livro-caixa ganhou a entrada "biomassa", e o RESUMO.md da gravação ganhou a seção Biomassa com o fechamento das contas.
- **O que muda para você:** a energia de quem morre de velhice não some mais; aparecem bolotas marrons no mapa. Runs salvas antes continuam abrindo, sem biomassa.

## Medição
*(preenchida com o CI desta entrega)*

## Como testar
1. Abra uma run nova com Baseline e espere os primeiros fitos morrerem de velhice: aparecem pontinhos marrons. Os mais escuros, com contorno, são os presos em colônias.
2. Os soltos devem se atrair e se fundir em bolotas.
3. Leve uma célula até uma bolota: a bolota encolhe e a energia da célula sobe.
4. Na Demografia, o card **Biomassa** mostra a energia guardada e o quanto já foi comido. No RESUMO.md da gravação, a seção Biomassa deve fechar perto de zero.

## Ficou de fora
- Célula engolida que morre de fome dentro da colônia não deixa biomassa (morre com 0 de energia).
- Gravidade atravessa paredes nesta versão (D3).
- Sem sensor próprio de biomassa (`Cb`): a célula a vê pela visão comum e pelo cheiro fraco.
