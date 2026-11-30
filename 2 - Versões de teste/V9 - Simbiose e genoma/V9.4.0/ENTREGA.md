# V9.4.0 — Fito com relógio e metabolismo, colônia-geleia, reserva visível, presets e flag com lugar

**Data:** 30/11/2026 · **Versão maior:** V9 — Simbiose e genoma · **Categoria:** ✨ Funcionalidade

## Pedido
- Cortar o sol não pode derrubar a vida dos fitos de uma vez: relógio mais lento no sol e metabolismo. Morte por fome não deixa nada.
- Colônia como corpo único, mas **gelatinosa** (borda flexível, buracos que se fecham), com o interior mais barato de calcular. Nascimento no interior só se houver vaga; senão, na borda.
- Biomassa presa visível como reserva da colônia (atrás dos fitos, no centro, crescendo com a energia). A biomassa solta degrada (com slider), é puxada pelas reservas e é absorvida quando encosta na membrana. O vermelho distribui para **a colônia inteira**. Colônia sem membrana solta a reserva.
- A célula bate na borda **de fora** da membrana. O trecho sendo queimado fica amarelado e afina.
- Presets: corrigir o salvamento em Biologia/Pressão, indicador de "Alterado" e um "Padrão de abertura" por seção.
- Flag com lugar no mapa, numerada, para citar na conversa.

## Entregue
- **Fito: relógio biológico.** A vida máxima agora é a vida-base × gene de longevidade. A luz passou a mexer no ritmo do relógio: no sol pleno a idade anda 1/1,5 por tick, e no escuro anda 1. O bônus de vida no sol é o mesmo de antes, mas cortar o sol só acelera o relógio, e ninguém morre na hora do corte.
- **Fito: metabolismo.** Todo fito, inclusive o vermelho, gasta 0,02 por tick do estoque (slider **Fito · metabolismo**, em Biologia › Fito). Estoque abaixo de zero significa morte por fome, **sem biomassa**. Quem nasce tem 100 ticks de carência. Morte por idade continua deixando biomassa.
- **Colônia-geleia.**
  - O fito do interior, com as 6 ligações, só calcula força com os vizinhos ligados. Borda e fitos com vaga continuam procurando ao redor.
  - Nascimento: um pai do interior com vaga põe o filho ali. Senão, o nascimento anda pelas ligações até a borda e sai num leque de ±60° para fora.
  - Buracos se fecham pela coesão.
- **Biomassa.**
  - A presa vira uma reserva só por colônia, no centro dela. Ela anda com a colônia e é desenhada atrás dos fitos, semitransparente, com o raio crescendo com a energia. Ela não degrada.
  - A solta perde 1/10.000 por tick (slider **Biomassa solta · degradação**). Ela é puxada pela gravidade das reservas e entra na hora se encostar numa membrana.
  - O vermelho tira da reserva, fica com 10% e reparte 90% igualmente pela colônia inteira.
  - Colônia que perde a membrana solta a reserva.
- **Membrana.** A célula agora colide com a borda de fora, a mesma grossura do desenho, e não mais com o centro do fito. Quando a membrana está sendo queimada, o trecho aparece amarelo e com metade da grossura.
- **Presets.**
  - Corrigido: os presets salvos em Biologia e Pressão não apareciam, porque a lista não era redesenhada nessas abas.
  - Ao lado do seletor aparece **Alterado** quando os valores da seção mudaram desde o último Carregar ou Salvar.
  - Cada seção tem o botão **📌 Padrão de abertura**. O preset marcado é aplicado ao abrir o programa e vence o padrão global ("simulação").
- **Flag com lugar.** Clicar na flag (ou apertar F8) marca o momento. O cursor passa a mostrar "colocando a flag nº N", e o próximo clique no mapa grava a posição e desenha a flag numerada. Esc deixa a flag só com o momento. A gravação registra a linha `marca_local` com o número e as coordenadas.
- **O que muda para você:**
  - Saves antigos abrem normalmente, mas os fitos passam a seguir as regras novas.
  - Em lugares totalmente escuros, um fito de abiogênese que nunca ganha energia morre de fome em ~100 ticks. Com a luz basal da sua run (0,1), isso não acontece. O slider de metabolismo em 0 desliga a regra.

## Medição
MEDICAO_PLACEHOLDER

## Como testar
1. Abra a run com o sol que você usa e deixe as colônias crescerem. Depois corte o sol (intensidade 0): os fitos devem ir morrendo aos poucos, não de uma vez.
2. Numa colônia com membrana e um vermelho, veja a mancha marrom atrás dos fitos, no centro. Ela cresce quando biomassa solta encosta na membrana.
3. Ligue a gravação e clique na flag: o cursor mostra "colocando a flag nº 1". Clique num ponto do mapa e a flag aparece ali.
4. Em Biologia, mexa num slider: aparece **Alterado**. Salve um preset, marque **📌 Padrão de abertura** e reabra o programa: o valor volta.
5. Uma célula com queima ligada encostando numa membrana grossa deixa o trecho amarelo e mais fino.

## Ficou de fora
- Painel da colônia (C1) e idade da colônia (C2).
- PF a cada 4 ticks (O2), corrente pré-calculada (O4) e o PDF "New God's Unlimited Genome Disclose".
- Limite de tamanho da reserva (você disse "cap depois").
