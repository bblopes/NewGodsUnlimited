# Proposta V12 — Arena ASCII

**Data:** 06/12/2026 · **Versão maior:** V12 — Arena ASCII (versão paralela, estética) · **Categoria:** 🖥️ Interface
**Status:** regras e mock aprovados em 06/12 (15:43); V12.0.0 em código.

## 1. Ponto de partida

- O front é HTML/JS sem build (`interface/ui/index.html` + `app.js`). A arena é um `<canvas id="arena">` desenhado por `draw()` a cada quadro, com dados de `invoke('frame')`.
- Painéis, gráficos, gavetas e modais são HTML montado só quando algo muda ou é aberto.

## 2. Três camadas

| Camada | O que é | Muda na V12? |
|---|---|---|
| 1. Motor (Rust) | simulação, regras, `frame` | **Não.** Hash igual. |
| 2. Desenho da arena | transforma o `frame` em pixels | **Sim:** `ui/ascii.js` |
| 3. Interface HTML | topo, abas, painéis, gráficos, gaveta, modais | **Não**, só ganha o botão Clássico/ASCII |

- O ASCII usa a mesma câmera (`toScreen`/`toWorld`): clique, dica e ferramentas seguem funcionando.
- Clássico e ASCII convivem; o botão troca na hora.

## 3. Regras do grid

| Regra | Definição |
|---|---|
| Fonte | monoespaçada 12 px, linha de 14 px |
| Tamanho do grid | acompanha a janela (≈210×70 em tela cheia 1080p) |
| Escala | no 1×, célula de 1000 de energia = **6 linhas de raio**; raio de cada célula = raio real do motor |
| Proporção | caractere ~2× mais alto que largo: o círculo sai redondo com a mesma escala nos dois eixos |
| Zoom | roda do mouse para nos níveis, dobrando a cada passo |
| Desenho | cada par caractere × cor é desenhado uma vez num atlas e depois copiado; nada de `<span>` no DOM |

| Nível | Raio da célula de 1000 | O que aparece |
|---|---|---|
| 0,25× | 1,5 linha | `@` por célula; fito em densidade |
| 0,5× | 3 linhas | disco sem número |
| 1× | 6 linhas | borda `#`, corpo `o :`, energia |
| 2× | 12 linhas | + id, seta de direção |
| 4× | 24 linhas | + barra de energia; selecionada: idade e neurônios |

## 4. Funcionalidade × tela

| Funcionalidade | Onde se acessa | No ASCII | Versão |
|---|---|---|---|
| Células, fito, biomassa, paredes | arena | discos e caracteres | V12.0.0 |
| Selecionar / destacar | clique, Seres vivos, Linhagens | cores invertidas + `[ ]` piscando; outras linhagens em cinza | V12.0.0 |
| Dica, Seguir, inserir, flags | arena | iguais (mesma câmera) | V12.0.0 |
| Luz, corrente, cones, conflitos | Camadas | fundo por caractere, setas, pontilhado, `!` | V12.0.1 |
| Mapa químico | Camadas | **modo químico** (4.1) | V12.0.1 |
| Colônias, Spotter, ferramentas de mapa | Seres vivos, Spotter, Mundo | contorno, colchetes, pincel na grade | V12.0.2 |

### 4.1 Modo químico (decisão do Bruno, 06/12)

- Ligar o mapa químico entra num **modo de visualização**: um químico por vez.
- O fundo de cada caractere fica na cor do químico; a força da cor segue a concentração. O fundo aparece também por baixo das células.
- A cor da linhagem é ignorada no modo: células e textos usam uma cor de alto contraste com a cor do químico.
- **PG (assinatura genética):** o matiz mostra qual assinatura; a saturação, a intensidade.
- Sair do modo devolve as cores das linhagens.

### Continua em HTML

Gaveta do indivíduo, gráficos (Demografia, Pressão, rio), tabelas e presets: montados ao abrir ou a cada amostra, sem custo por quadro.

## 5. Custo

O ASCII no canvas com atlas custa parecido ou menos que os círculos. A V12.0.3 mede quadros/s Clássico × ASCII no app.

## 6. Cronograma

| Versão | Categoria | Conteúdo |
|---|---|---|
| V12.0.0 | 🖥️ Interface | `ascii.js` + botão Clássico/ASCII: células, fito, biomassa, paredes, zoom em níveis, seleção, dica |
| V12.0.1 | 🖥️ Interface | Camadas: luz, corrente, modo químico, cones, conflitos |
| V12.0.2 | 🖥️ Interface | colônias, Spotter, ferramentas de mapa |
| V12.0.3 | 🧰 Ferramenta | quadros/s Clássico × ASCII; motor rasteriza a janela visível (só leitura) |
