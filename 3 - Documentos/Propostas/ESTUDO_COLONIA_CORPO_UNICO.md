# Estudo — Colônia como corpo único (revisão 3)

**Estado:** estudo para discussão, sem código. Sessão NGU-2026-11-30-0759.
**Revisão 3 (11:51):** a reserva continua visível como biomassa, atrás dos fitos e carregada pela colônia; a biomassa solta degrada e gravita para dentro das colônias; a religação depende da coesão; o vermelho distribui para a malha inteira; na membrana, a célula colide com o lado de fora e o trecho queimado fica amarelado. A seção 8 lista o que entra na próxima entrega de código.
**Revisão 2 (11:32):** a revisão 1 propunha um corpo rígido em favos. O Bruno decidiu por um **corpo de geleia**: a borda se deforma e a célula pode ficar presa dentro; a forma continua orgânica, crescendo de onde nascem os filhos; a biomassa presa vira reserva de energia da colônia; o filho só nasce no miolo se houver uma vaga para fechar um hexágono.

---

## 1. Como é hoje (V9.3.0), em resumo

A colônia não existe como coisa: é o rótulo de um grupo de fitos ligados. Cada fito é uma partícula solta, presa aos vizinhos por até 6 molas. A cada tick, **cada fito procura todos os vizinhos num raio** (irmãos, fitos de outras colônias, soltos) e soma as forças. Isso é 38% do tick, e a maior parte vai em fitos do miolo conferindo vizinhos que são sempre os mesmos irmãos.

---

## 2. A proposta: colônia-geleia

A colônia passa a ser **uma entidade própria**: tem identidade, lista de fitos, centro, velocidade, borda, reserva de energia e membrana. Por dentro, os fitos continuam sendo partículas que se mexem e se deformam. O que muda é **com quem cada um precisa conversar a cada tick**.

### 2.1 Forma: geleia que tende a favos

- Cada fito continua com posição própria e se move de verdade: a colônia amassa, estica e envolve quem entra.
- **Dentro da colônia**, cada fito só puxa e empurra os **vizinhos ligados**, com no máximo 6 molas. Não procura mais ninguém em volta: os vizinhos de dentro são sempre os ligados.
- As molas tendem à distância de um fito e a **ângulos de 60°**, então a malha procura sozinha o desenho de favos sem ser rígida. Um empurrão deforma, e ela volta devagar.
- **Só a borda olha para fora:** os fitos da borda procuram, num raio, fitos de outras colônias, fitos soltos, paredes e células. É ali que acontecem o encosto, a membrana e o contato.
- **O corpo inteiro anda junto:** a corrente é somada sobre todos os fitos e aplicada ao centro, com massa igual ao número de fitos. Cada fito ainda sente uma pequena parte local da corrente, para a colônia poder ondular e girar.

**Por que fica mais rápido:** hoje cada fito do miolo procura ~20 a 30 vizinhos por tick; na geleia, olha só os 6 ligados. Como o miolo é 70% a 80% dos fitos de uma colônia grande, as molas devem cair para menos da metade **sem perder a geleia**.

### 2.2 Crescimento orgânico (como hoje)

- O filho nasce **ao lado do pai**, como hoje, e se liga a ele e aos vizinhos que ficarem a um passo. Por isso a colônia continua crescendo **de onde estão os fitos que enchem primeiro**, de forma irregular, e não em círculos perfeitos.
- **Pai no miolo:** o filho só nasce ali se houver uma **vaga que feche um hexágono** (um buraco deixado por um fito que morreu ou foi comido). Se não houver, o nascimento vai para **a borda mais próxima do pai**, num ponto livre. Assim o miolo é preenchido quando abre espaço, e o resto da colônia cresce pela borda.
- Sem espaço nem na borda (parede, outra colônia, densidade), o nascimento espera, como hoje.

### 2.3 Morte no miolo: a malha fecha o buraco

- Quando um fito do miolo morre ou é comido, os vizinhos dele perdem a ligação e ficam com uma vaga.
- Fitos com ligação sobrando (menos de 6) são **puxados uns para os outros pela coesão**. Quanto mais coesão, mais forte e mais longe eles se atraem. Quando chegam a um passo, se ligam, e as molas fecham o espaço. Colônia pouco coesa fecha devagar e pode até ficar com o buraco; colônia muito coesa fecha rápido.
- Se um filho nascer antes de a malha fechar, ele ocupa a vaga (regra 2.2).

### 2.4 Membrana: paga pela colônia inteira

- A membrana continua **na borda**, ponto a ponto, com a mesma fórmula de grossura de hoje.
- **Quem paga é a colônia inteira:** o canal Membrana de todos os fitos, do miolo e da borda, alimenta uma conta só da colônia, e a borda é mantida com essa conta. Um vermelho, ou qualquer fito, pode estar na borda sem problema: ele não precisa gerar energia para segurar o trecho dele.
- Com a membrana de pé, a célula não atravessa. **A borda da célula colide com o lado de fora da membrana**, sem entrar na espessura dela. Hoje a célula encosta até o lado de dentro, como se a membrana fosse fina.
- O Queimar abre o trecho, que fica aberto e fecha ao regenerar (regra da V9.0.0). **Enquanto é queimado, o trecho fica amarelado e vai afinando na tela**, mostrando onde a célula está furando.
- **Célula presa dentro:** quem entra pela abertura fica no meio da geleia, empurrando os fitos em volta (os fitos do miolo sentem a célula engolida). É o efeito "presinha" de hoje, que continua.

### 2.5 Biomassa da colônia (reserva visível)

- Toda a biomassa presa de uma colônia vira **uma só massa, a reserva da colônia**. Ela continua **visível**:
  - fica no **centroide** da colônia (a média das posições dos fitos), **atrás dos fitos** e semitransparente;
  - **o raio cresce com a energia** guardada. O teto de raio fica para depois, para ela não virar um monstrengo;
  - **anda com a colônia**, não com a corrente;
  - **não ocupa espaço:** não empurra fitos e não forma camada. Só é desenhada e carregada.
- **Quem consome:** o fito vermelho tira da reserva, fica com 10% e **distribui 90% para a colônia inteira**, em partes iguais entre todos os fitos, e não só entre os vizinhos.
- **Fito que morre** dentro da colônia com membrana soma a energia dele na reserva.
- **A reserva não degrada:** a colônia com membrana "cuida" dela.
- **Sem membrana:** a reserva se desprende e vira bolota solta, que anda com a corrente e degrada. A colônia só volta a reter biomassa quando a membrana fica de pé de novo.

### 2.5b Biomassa solta

- **Degrada com o tempo:** perde uma fração da energia por tick. Isso ganha um slider novo, **"Biomassa solta · degradação"**.
- **Gravita para as colônias com membrana:** além de atrair outras bolotas, ela é puxada pela reserva das colônias próximas.
- **Ao entrar na colônia** (passar a membrana), é absorvida em poucos ticks e soma na reserva.

### 2.6 Fissão e fim

- **Fissão:** quando a malha é cortada (fileira que morreu, foi comida ou queimada até separar), cada pedaço vira uma colônia, e a reserva é dividida pelo número de fitos.
- **Fim:** a colônia acaba quando o último fito morre. A reserva que sobrar vira bolota solta.

### 2.7 O que não muda

Cada fito continua gerando energia pela luz do lugar onde está, dividindo pelos genes Estoque, Membrana e Coesão, envelhecendo, morrendo, tendo filho, mutando e podendo nascer vermelho (1 em 50, na colônia com membrana). O PF continua saindo de uma fonte por colônia.

---

## 3. Comportamentos novos que a colônia-entidade permite (reescrito)

Hoje a simulação não sabe nada da colônia como um todo. Com ela virando entidade, dá para dar à colônia propriedades e regras **dela**. Exemplos concretos, para você escolher:

| # | Comportamento | Como seria, na prática |
|---|---|---|
| C1 ✅ | **Painel da colônia** | Clicar numa colônia mostra: fitos, idade da colônia, produção por tick, gasto da membrana, reserva e "aguenta X ticks sem sol". Ver, não mudar. |
| C2 ✅ | **Colônia longeva** | Uma colônia pode viver muito mais que os fitos dela, que vão sendo trocados aos poucos. Medir e mostrar a idade da colônia, para achar as "seculares". |
| C3 (talvez) | **Reserva que reage ao sol** | No sol, a colônia guarda uma parte do que produz na reserva; na seca, o vermelho distribui. Isso cria um ciclo de poupança natural. |
| C4 ❌ | ~~Membrana que reage a ataque~~ | Descartado: o trecho queimado fica aberto e regenera no ritmo normal. |
| C5 | **Colônia come colônia** | Uma colônia grande pode envolver e absorver uma pequena que encostar. Fica para o futuro. |

C1 e C2 entram no plano. C3 depende de como a reserva se comportar nas runs.

**Observação do Bruno (11:51):** hoje Queimar é quase inútil para as células, porque as colônias acabam morrendo nos ciclos de sol. A reserva e o vermelho devem ajudar as colônias a atravessar a seca, mas isso deve ser resolvido com outro mecanismo depois. A gravação feita na V9.3.0 em 30/11 vai ser a referência para medir.

---

## 4. Efeito nas otimizações

- **O1 deixa de existir:** a ideia dele, de o miolo trabalhar menos, já está dentro da geleia (seção 2.1).
- **O3 fica bem menor:** a biomassa presa vira saldo, e só a solta continua como bolota.
- **O2 (PF a cada 4 ticks)** e **O4 (corrente na malha)** continuam disponíveis para depois.

---

## 5. Riscos

- É uma mudança grande: fito, colônia, membrana, biomassa, vermelho, saves e interface. Runs antigas são convertidas ao abrir: cada grupo de fitos ligados vira uma colônia, e as bolotas presas viram reserva.
- A geleia pode ficar mais "mole" ou mais "dura" que a de hoje até calibrar as molas de ângulo. Por isso o mock e as runs de comparação vêm antes.
- A fissão e o fechamento de buracos precisam de testes, para não criar colônias quebradas ou fitos órfãos.

---

## 6. Plano em etapas

| Etapa | Categoria | Conteúdo |
|---|---|---|
| 1 | 🖥️ Interface | Mock animado da geleia: crescimento irregular pela borda, buraco que fecha, célula presa, reserva brilhando. Para você aprovar o visual antes do código. |
| 2 | ✨ Funcionalidade | Colônia-entidade + geleia (molas só entre ligados, só a borda olha para fora) + nascimento no miolo só em vaga + fechamento de buraco |
| 3 | ✨ Funcionalidade | Membrana paga pela conta da colônia + reserva de energia no lugar da biomassa presa + vermelho usando a reserva |
| 4 | 🧪 Estudo | Runs de comparação com a V9.3.0: forma, duração das colônias, células presas, velocidade |
| 5 | ✨ Funcionalidade | Comportamentos da seção 3 que você escolher |
| — | 🖥️ Interface | Flag com localização (pedido de 10:57), na próxima entrega de código |

---

## 7. Decisões que ainda faltam

1. Começo pelo **mock animado** da geleia, com a reserva atrás e a biomassa solta gravitando, para você aprovar o visual?
2. Na absorção da biomassa que entra na colônia, "rapidamente" = em torno de 30 ticks. Pode ser?
3. Valor inicial da degradação da biomassa solta: 1/10.000 por tick (meia-vida de ~7.000 ticks). Pode ser?

## 8. Próxima entrega de código (antes do corpo único)

Itens que não dependem da colônia-entidade e podem sair já:

| Item | Categoria | O que é |
|---|---|---|
| Presets: salvar não aparecia | 🐛 Correção | O preset era salvo no disco, mas a lista só era redesenhada nas abas Mapa, Sessão e Ambiente. Em Biologia e Pressão ele não aparecia e parecia não ter funcionado. |
| Presets: "alterado" | 🖥️ Interface | Com um preset selecionado, mexer em qualquer valor da seção mostra um ícone de "alterado, não salvo no preset". |
| Presets: abrir com este, por seção | 🖥️ Interface | Ao lado de Salvar, um botão de alfinete **"Fixar na abertura"**: o programa abre com esse preset nessa seção. Vale para cada seção e para o global; a seção fixada vence o global. (Nome a confirmar: "Fixar na abertura", "Usar ao abrir" ou "Padrão de abertura".) |
| Membrana: colisão por fora | 🐛 Correção | A célula colide com o lado de fora da membrana, não com o de dentro. |
| Membrana: queima amarelada | 🖥️ Interface | O trecho sendo queimado fica amarelado e afina na tela. |
| Biomassa solta degrada | ✨ Funcionalidade | Slider "Biomassa solta · degradação"; a presa não degrada. |
| Biomassa gravita para colônias | ✨ Funcionalidade | A biomassa solta é puxada para as colônias com membrana e absorvida ao entrar. |
| Flag com localização | 🖥️ Interface | Clicar na flag marca o momento; o cursor vira "colocando a flag nº N"; clicar no mapa grava o lugar. |
