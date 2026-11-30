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
Os 132 testes do motor passam no CI, entre eles 4 novos:
- cortar o sol não mata o fito velho de uma vez;
- fito de fome morre e não deixa biomassa;
- biomassa solta degrada e a presa não;
- biomassa solta que encosta na membrana é absorvida.

A interface compila. Benchmark main (V9.3.0) × branch, 1 rodada, mesma máquina:

| Caso | main (ticks/s) | V9.4.0 (ticks/s) | Ganho | Estado igual | Comportamento igual |
|---|---:|---:|---:|---|---|
| realista-100 | 5.408 | 4.779 | 0,88× | não (regra nova) | não |
| estresse-300 | 738 | 963 | 1,31× | não (regra nova) | não |
| sessao-100 | 841 | 6,4 | — | não | não: a população de células explodiu (10.452 no fim, contra 0 na main) |

**Resultado honesto:**
- O hash muda em tudo de propósito, porque a entrega muda regras.
- No estresse, a colônia-geleia deixou o tick 31% mais rápido.
- No realista, a reserva e a absorção pela membrana custam 12%.
- O **sessao** não serve como medida de velocidade nesta versão. Rodei um diagnóstico de 15 mil ticks, com metabolismo 0,02 × 0:
  - com o metabolismo, os fitos crescem bem mais rápido no começo (7.558 × 1.826 no tick 5 mil). O fito de abiogênese que fica no escuro morre de fome e libera espaço para os fitos no sol;
  - com isso aparecem muito mais colônias com membrana (~300 × ~20) e mais vermelhos (~100 × ~2);
  - a biomassa de fito velho ficou parecida nos dois (14 milhões × 12,5 milhões de energia);
  - com o metabolismo, as poucas células que sobraram acharam essa biomassa e explodiram para 15 mil. Sem o metabolismo, as células se extinguiram por acaso antes de chegar nela, como na main.
- Ou seja, a explosão vem de "célula viva + muita biomassa", e não de energia criada do nada. Mesmo assim é um risco real de desempenho numa run longa. Vale olhar na sua próxima gravação.
- O benchmark agora aceita `NGU_DIAG=N`, que imprime o estado a cada N ticks, e `NGU_METAB`.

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
