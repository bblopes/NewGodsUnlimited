# V10 — Linhagens e heranças (pré-documentação)

**Estado:** proposta, aguardando aprovação. Sessão NGU-2026-11-30-1748.
**Origem:** fala de 30/11, 16:45 ("enxergar a família, a linearidade, as
heranças… se não tiver muita mudança de um ser para o outro, a gente marca que
várias gerações ficaram nessa amarração").
**Base:** `main` na V9.5.0. Retoma a `PROPOSTA_LINHAGENS.md` (genealogia
aprovada em 22/11, nunca implementada) e o item F3 do backlog.
**Mock:** artifact "NGU V10 — Linhagens (mock)".

---

## 1. Pedido

- Ver a **família**: quem é filho de quem, desde o fundador.
- Ver a **linhagem** ao longo do tempo, como árvore genealógica.
- Ver as **heranças**: o que passou de mãe para filha e o que mudou.
- A árvore precisa **fazer sentido**: gerações quase iguais viram **um nó só**,
  com o rótulo "N gerações nessa amarração".

## 2. Como é hoje (V9.5.0)

- Cada célula tem `id` e `generation` (contador). **Não guarda a mãe.**
- Células › Genética › **Grupos** junta por semelhança (98,5% dos bits). Parece
  família, mas não é: dois primos distantes que convergem caem no mesmo grupo,
  e irmãs com uma mutação grande caem em grupos diferentes.
- A colônia já guarda de qual colônia nasceu (`#parent`). Célula, não.
- Caso real que a V10 deveria mostrar na hora: a run de 30/11 (V9.0.0)
  terminou com 819 células idênticas bit a bit, porque o mutador "geral ×0"
  congelou uma linhagem que varreu as outras. Hoje isso só apareceu cavando a
  gravação.

## 3. A ideia central: o nó é uma "amarração"

**Amarração** = a fiação que funciona: o conjunto de ligações ativas
(origem → destino, com o sinal do peso), mais quais neurônios e motores estão
ligados. É o que define o comportamento.

- Cada **nó da árvore** é um trecho de descendência com a mesma amarração.
- A filha **herda o nó da mãe** enquanto a amarração dela for igual à do
  fundador do nó.
- Quando a filha **ganha ou perde uma ligação funcional** (ou liga/desliga um
  neurônio), ela **abre um nó novo**, filho do nó da mãe.
- Pesos, genes do neurônio (b, k, L), longevidade e mutadores mudam dentro do
  nó sem abrir outro. Essa mudança aparece como **deriva** no detalhe do nó
  ("peso PF→Nado X: +0,41 → +0,58 ao longo de 212 gerações").
- Rótulo do nó: **"N gerações nessa amarração"** = geração mais alta vista no
  nó − geração em que ele abriu.
- Nome automático pelo que o nó **inventou**: `#3.7 · +PF→Nado X · −Contato→Queimar`.

Por que amarração, e não bits: a maioria das mutações cai em bits que não
mudam nada (ligação desligada, neurônio inativo). Contar bits abre ramos
"invisíveis". A amarração abre ramo só quando o comportamento pode mudar.

**Ruído:** uma ligação que aparece e some em poucas gerações abre nós
pequenos. A árvore mostra por padrão só nós que chegaram a **1% da população**
ou têm descendentes vivos. O resto fica somado em "+37 nós pequenos extintos"
(botão para abrir).

## 4. O que fica guardado (motor)

| Dado | Onde | Custo |
|---|---|---|
| `parent_id`, `node_id`, `birth_tick` | em cada célula | 24 bytes por célula |
| Tabela de nós: id, nó-pai, linhagem raiz, tick e geração de abertura, genoma e amarração do fundador, pico, vivos, nascimentos, geração máxima, tick de extinção | no mundo, no checkpoint | ~300 bytes por nó; mil nós = 300 KB |
| Deriva por nó (média dos pesos e de b/k/L, amostrada) | na tabela de nós | pequena |

- A comparação de amarração é feita **só no nascimento**, contra um único
  fundador: desprezível no tick.
- **Não mexe na simulação:** a genealogia não usa sorteio nem entra no hash
  do estado. Mesma seed → mesmo hash da V9.5.0.
- **Saves antigos:** cada célula vira fundadora da própria linhagem (nó raiz),
  e a árvore começa a contar a partir do carregamento.
- Células inseridas pelo mapa ou pelo banco: fundadoras, com marca da origem
  ("Baseline", "banco: nome").

## 5. Interface

### 5.1 Células › Genética › Linhagens (substitui Grupos)

Seletores: **Resumo | Linhagens | Circuitos**.

- **Árvore** (padrão): de cima para baixo, do fundador para hoje.
  - Nó = cápsula com a cor genética do fundador do nó.
  - Espessura = células vivas; cinza tracejado = extinto (com o tick).
  - Texto: `#3.7 · 212 gerações nessa amarração · 318 vivas`.
  - Uma corrente de nós com um filho só é recolhida numa barra
    "4 amarrações · 389 gerações" que abre no clique.
- **Lista** (alternativa): um nó vivo por linha, ordenado por população,
  com tendência (↑ ↓ →).
- **Varredura:** quando um nó passa de 90% da população, aparece o aviso
  "#4.2 domina 96% — risco de clone". É o alarme do caso de 30/11.

### 5.2 Detalhe do nó

- População, pico, idade, gerações, nascimentos e mortes na janela.
- **O que inventou:** ligações ganhas e perdidas em relação ao nó-pai.
- **Deriva:** pesos e genes do neurônio que mais andaram dentro do nó.
- **Herança:** caminho até o fundador (fundador → #3 → #3.4 → #3.7), clicável.
- Botões: **Destacar na arena** (apaga as outras células), **Seguir uma
  célula do nó**, **Ver o fundador do nó** (a rede dele, mesmo morto).

### 5.3 Células › Indivíduo

Seção nova **Família**:
- mãe (com "ir para a mãe", se viva), avó, fundador, nó;
- filhos vivos (lista curta, clicável);
- **Herança:** "igual à mãe em 99,8% · 3 mutações nesta célula" e a lista
  delas em linguagem de gente ("peso Contato→Queimar +0,12", "L do motor
  Nadar 0,30 → 0,34").

### 5.4 Demografia: gráfico de rio

Áreas empilhadas no tempo (Muller plot): cada faixa é um nó, altura = fatia
da população. Mostra um nó surgindo, tomando conta e outro sumindo. Usa a
amostragem atual (a cada 500 ticks); nós com menos de 1% vão para "outros".

### 5.5 Gravador

- O `RESUMO.md` da gravação ganha a árvore em texto e os eventos
  "nó novo dominante" e "varredura (≥90%)".

## 6. Cronograma proposto

| Versão | Categoria | Conteúdo |
|---|---|---|
| V10.0.0 | 🧰 Ferramenta | Genealogia no motor: mãe, nó, tabela de nós, amarração, deriva; save e migração. Mesmo hash. Grupos continua na tela. |
| V10.0.1 | 🖥️ Interface | Aba Linhagens (árvore recolhida, lista, aviso de varredura) e detalhe do nó. Grupos sai. |
| V10.0.2 | 🖥️ Interface | Indivíduo › Família e herança; destacar nó na arena. |
| V10.0.3 | 🖥️ Interface | Gráfico de rio na Demografia. |
| V10.0.4 | 🧰 Ferramenta | Árvore e eventos de varredura no gravador. |
| V10.0.5 | 🧪 Estudo | Ler a árvore de uma run longa (V9.5): quando e por que acontecem as varreduras de clone. |

Ordem: o motor primeiro (sem ele não há o que desenhar); a tela principal
antes do indivíduo; o rio depende da amostragem por nó; o gravador por último
porque reaproveita tudo.

## 7. Decisões para o Bruno

| # | Pergunta | Recomendação |
|---|---|---|
| D1 | Título da versão maior | **V10 - Linhagens e heranças** |
| D2 | O que abre um nó novo: amarração (ligações ativas), bits (18 = 98,5%) ou os dois? | Amarração |
| D3 | Sensibilidade: 1 ligação diferente já abre nó, ou 2? | 1, com o filtro de 1% na tela; slider "Sensibilidade da árvore" (1–3) |
| D4 | A aba Grupos sai de vez? | Sai na V10.0.1; a semelhança continua no motor |
| D5 | Fito e colônia também ganham árvore (a colônia já sabe de quem nasceu)? | Agora não; só células |
| D6 | O mock está no caminho? | — |
