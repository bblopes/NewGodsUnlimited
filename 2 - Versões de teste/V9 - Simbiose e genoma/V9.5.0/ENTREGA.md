# V9.5.0 — Painel e idade da colônia, paredes mais rígidas

**Data:** 30/11/2026 · **Versão maior:** V9 — Simbiose e genoma · **Categoria:** ✨ Funcionalidade

## Pedido
- Painel da colônia (C1) e idade da colônia (C2), a partir do mock aprovado. Hover na colônia muda um pouco a cor da superfície e mostra o ID; o clique leva para a aba.
- Andar de colônia em colônia. O "seguir com a câmera" fica.
- Células batendo na parede: espaçamento mais rígido.
- Fito, comida e biomassa sobrepondo as paredes e os limites do mapa com facilidade demais: regra mais rígida.

## Entregue
- **Hover:** com o mouse a até ~1 fito de distância de uma colônia (2 fitos ou mais), a superfície da colônia inteira clareia. Um balão mostra "Colônia #ID · N fitos". Se houver uma célula embaixo do mouse, a célula tem prioridade.
- **Aba Colônia (nova).** Clicar numa colônia abre a aba e centraliza a câmera nela.
  - O painel mostra:
    - idade e de qual colônia ela se partiu;
    - se tem membrana;
    - fitos (borda e miolo), vermelhos e reserva de biomassa;
    - estoque total e médio;
    - membrana (média, mínima e máxima);
    - energia guardada para a membrana e coesão;
    - trechos queimando e células dentro;
    - tamanho, centro e genes médios;
    - um gráfico do número de fitos desde que você abriu a colônia.
  - **◀ Anterior / Próxima ▶** anda pela lista na ordem escolhida.
  - **Seguir com a câmera** liga e desliga.
  - **Lista** mostra todas as colônias, ordenadas por tamanho, idade ou reserva. Clicar numa linha abre a colônia.
  - Se a colônia morrer ou se juntar a outra, o painel avisa.
  - Com a aba aberta, a colônia escolhida continua levemente destacada no mapa.
- **Idade (C2):** o motor guarda o tick em que cada colônia nasceu (de um fito solto, ou ao se partir de outra). A colônia mantém o número quando cresce. Quando se parte, o pedaço maior fica com o número e o outro nasce "da divisão da #X".
- **Paredes:**
  - **Teste exato:** o disco inteiro é testado contra a parede. Antes eram 9 pontos, e uma parede fina passava entre eles. A borda do mundo conta como parede. Quem já está dentro da parede é empurrado para fora pela normal dela, em vez de ficar preso.
  - **Células:** têm uma folga fixa de 2 u da parede. Depois de todos os empurrões (membrana, anticramming, sucção), há um passe final de parede.
  - **Fito de colônia com membrana:** bate na parede e na borda do mundo com a borda de fora da membrana, e não com o miolo de 5 u. Por isso a membrana parava dentro da parede.
  - **Biomassa:** a reserva, colada no centro da colônia, e as bolotas que crescem ao se juntar são empurradas para fora da parede pelo próprio raio.
- **O que muda para você:** num save carregado, as colônias que já existiam aparecem com idade "antes da abertura". A data de nascimento não vai no save, para não mudar o formato do arquivo. As colônias que nascerem depois têm idade normal.

## Medição
Os 134 testes do motor passam no CI. Os 2 novos são o empurrão pela normal da parede (com a borda do mundo) e o relatório da colônia, com o nascimento do pedaço que se parte. A interface compila.

Benchmark main (V9.4.0) × branch, 1 rodada, mesma máquina:

| Caso | main (ticks/s) | V9.5.0 (ticks/s) | Ganho | Estado igual | Comportamento igual |
|---|---:|---:|---:|---|---|
| realista-100 | 3.654 | 3.064 | 0,84× | não (regra de parede nova) | não |
| estresse-300 | 613 | 742 | 1,21× | não | não |
| sessao-100 | — | — | — | — | não medido: o cenário ainda explode de células desde a V9.4.0 e leva horas |

**Resultado honesto:**
- O hash muda de propósito: a parede ficou mais rígida e a borda do mundo passou a contar.
- No realista, o tick ficou ~16% mais lento. Isso vem do teste exato do disco e do passe final de parede para células e biomassa. Com uma rodada só, o número tem ruído.
- No estresse, ficou 21% mais rápido. O motivo provável é que menos células ficam espremidas contra as paredes, mas não medi isso separado.
- O painel da colônia só calcula com a aba aberta: com ela fechada, o custo é zero.

## Como testar
1. Passe o mouse numa colônia: a superfície clareia e aparece "Colônia #ID". Clique: abre a aba Colônia e a câmera vai até ela.
2. Use **Próxima ▶** e **◀ Anterior**. Ligue **Seguir com a câmera** numa colônia que está andando.
3. Em **Lista**, ordene por Idade e por Reserva.
4. Pinte uma parede perto de colônias com membrana: a membrana para encostada, sem entrar. As células param com uma pequena folga.
5. Pinte uma parede em cima de uma reserva de biomassa: ela é empurrada para fora.

## Ficou de fora
- **V10:** árvore genealógica, com família, linhagem e heranças. As gerações quase sem mudança aparecem num nó só.
- A idade da colônia ainda não vai no save.
- O O2 (PF a cada 4 ticks), o O4 (corrente pré-calculada) e o PDF Genome Disclose.
