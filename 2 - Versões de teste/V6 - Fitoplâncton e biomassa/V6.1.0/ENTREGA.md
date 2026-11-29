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
Mesma máquina do GitHub, V6.0.5 × V6.1.0 (1 thread):

| Caso | V6.0.5 (ticks/s) | V6.1.0 (ticks/s) | Ganho | Biomassa no fim | Estado igual |
|---|---:|---:|---:|---:|---|
| realista-100 | 7618 | 6811 | 0,87× | — | não (regra nova) |
| estresse-300 | 1161 | 1154 | 1,03× | — | não (regra nova) |
| sessao-100 | 997 | 633 | 0,63× | 2145 bolotas | não (regra nova) |
| sessao-200 | 925 | 658 | 0,70× | 2042 bolotas | não (regra nova) |

**Resultado honesto:** a biomassa custa ~0,46–0,49 ms por tick com ~2 mil bolotas: a sessão fica com 0,63–0,70× da V6.0.5. A primeira versão custava 15 ms; acreção, grade fina e "fusão vista pelo lado maior" trouxeram para esse valor. O que ainda pesa é a gravidade, calculada a cada tick para cada partícula solta. Próximo passo, se você aprovar: gravidade a cada 4 ticks e grade mais grossa para a gravidade (deve levar o custo para perto de 0,1–0,15 ms). 98 testes passaram; o hash muda porque a regra é nova.

## Como testar
1. Abra uma run nova com Baseline e espere os primeiros fitos morrerem de velhice: aparecem pontinhos marrons. Os mais escuros, com contorno, são os presos em colônias.
2. Os soltos devem se atrair e se fundir em bolotas.
3. Leve uma célula até uma bolota: a bolota encolhe e a energia da célula sobe.
4. Na Demografia, o card **Biomassa** mostra a energia guardada e o quanto já foi comido. No RESUMO.md da gravação, a seção Biomassa deve fechar perto de zero.

## Ficou de fora
- Célula engolida que morre de fome dentro da colônia não deixa biomassa (morre com 0 de energia).
- Gravidade atravessa paredes nesta versão (D3).
- Sem sensor próprio de biomassa (`Cb`): a célula a vê pela visão comum e pelo cheiro fraco.
