# V7 — Dinâmicas de sobrevivência: decisões caras

**Estado: aprovada às 16:33 ("pode fazer"), com as recomendações da seção 6.
V7.0.0 em andamento.** Sessão NGU-2026-11-29-1559 (falas das 15:59, 16:06 e
16:33). Base de código: `main` na V6.0.7.

## 1. Pedido

- Revitalizar comportamentos para **penalizar mais** as células.
- Hoje elas **queimam membrana o tempo todo** e **tentam fagocitar o tempo
  todo**, até que uma hora dá certo. Isso não é o que se quer: tem que ser uma
  decisão tomada só na hora certa.
- (16:06) Não é "intenção": **ligar o motor é fazer a ação** (soltar o ácido,
  abrir a boca). Tem que haver penalidade por gastar essa energia.
- (16:06) Gostou da **fadiga**.
- (16:06) Avaliar **todos os motores** com a mesma lógica.
- (16:06) Sensores são passivos, mas o **metabolismo deve crescer com a
  quantidade de sensores** que a célula mantém ativos.
- Usar execuções passadas para **ver a otimização surgir**.

## 2. Diagnóstico (código da V6.0.7)

Gravação de 29/11 às 15:51 (77 mil ticks, livro-caixa): queima = 7% da
comida ganha; sucção 2,45 mil para 250 mil de presa (**ROI ~100×**); o maior
gasto da população é o mental (5,43 mi).

### 2.1 Auditoria dos 12 motores

| Motor | Quando cobra hoje | Custo hoje (ativação 1, célula 1R) | Problema | Proposta |
|---|---|---:|---|---|
| Nado (←, →, ↑, ↓) | **sempre** que ligado | 0,20 por eixo | nenhum: já cobra a ação | manter |
| **Queimar** | só com membrana encostada | ~0,59 | sem contato é **grátis** | cobrar **sempre**; fadiga |
| **Fagocitar** | só com alvo ao alcance | 0,04 | grátis sem alvo e barato com alvo | cobrar **sempre**, **10×** (0,40); fadiga |
| Reproduzir | nunca (só age acima de 0,60) | 0 | ficar "querendo reproduzir" é grátis | custo de divisão: 5% da energia se perde |
| Doar | só quando a transferência acontece (2% de taxa) | 0 sem contato | ligado sem vizinho é grátis | custo de ativação pequeno (abrir o canal) |
| Emitir PG (reforço) | sempre | 0,0004 × (1 + a) | 500× mais barato que nadar | subir para a ordem de 0,01 |
| Emitir P1/P2/P3 | sempre | 0,001 cada | 200× mais barato que nadar | subir para a ordem de 0,02 |

### 2.2 Sensores

- São 28 sensores externos. Desde a V3.0.4 só é calculado o sensor que alguma
  conexão lê.
- O único sensor que cobra como **órgão** é a visão (alcance hereditário). Os
  outros só pesam indiretamente, pelo custo mental de cada conexão.
- **Proposta:** custo de órgão por sensor **lido** (com ao menos uma conexão
  efetiva) somado ao metabolismo basal:
  `basal = 0,03 + n_sensores_lidos × c_sensor`, com `c_sensor` de partida
  0,0015 (igual ao neurônio ativo) e escala de corpo `tamanho^0,485`.
  Sensores químicos de gradiente (PF, PG, P1–P3) custam o dobro dos simples
  (energia, idade, contato).

## 3. Mecânica

### 3.1 Custo da ação sempre que o motor está ligado

O alvo só decide se a ação **tem efeito**; o gasto acontece de qualquer jeito.

```text
queimar    = 0,45 × a × r × 1,3 / √r        (a fórmula de hoje, sem exigir contato)
fagocitar  = 0,40 × a × tamanho^0,485 × senescência
```

Custo por tick numa célula de 1.000 de energia, ativação 1: nado de um eixo
0,25 · queimar 0,74 · fagocitar 0,50 (hoje 0,05 e só com alvo).

### 3.2 Fadiga

```text
fadiga ← fadiga + 0,01 × a − 0,005 × (1 − a)      (entre 0 e 1)
custo × (1 + 4 × fadiga)
```

Em 400 ticks queimando na célula de 1.000: ligado o tempo todo gasta
**~1.330**; ligado 20 ticks a cada 100 gasta **~84** (16× menos). A fadiga
volta a zero em ~200 ticks parado. Novo estado por célula no save.

### 3.3 Limiar de ação

O motor só age acima de 0,5 de ativação. Abaixo, paga e não faz nada. Entra
depois da fadiga, para separar o efeito de cada um.

### 3.4 Atenção à calibração

A energia média na gravação de 15:51 é **59**. Com a regra nova, uma célula
média queimando no máximo sem parar morre em ~80 ticks. É a pressão pedida,
mas a primeira run pode ter queda forte de população. Os valores ficam em
sliders.

## 4. Como ver a otimização surgir

| Medida | O que mostra | Esperado |
|---|---|---|
| Tempo ligado de cada motor | fração de ticks com ativação > 0,1 | cai |
| Precisão | fração da ativação gasta com alvo | sobe |
| ROI por comportamento | ganho ÷ gasto de cada ação | cai, depois se recupera |
| Gasto sem efeito | livro-caixa: energia de ação sem alvo | cai ao longo das gerações |
| Fadiga média | quanto a população insiste | cai |
| Sensores lidos por célula | tamanho do "aparelho sensorial" | cai para o essencial |

Experimento: a V7.0.0 só mede (mesmo hash). Rodar as runs passadas nela dá a
linha de base; depois o mesmo save roda na regra antiga e na nova, mesma seed,
~200 mil ticks, e comparamos as curvas.

## 5. Cronograma

| Versão | Conteúdo | Muda regra? |
|---|---|---|
| V7.0.0 | Medidas de comportamento (tempo ligado, ativação, precisão, sensores lidos) | não |
| V7.0.1 | Queimar e Fagocitar cobram sempre; Fagocitar 10×; sliders; gasto sem efeito no livro-caixa | sim |
| V7.0.2 | Fadiga | sim |
| V7.0.3 | Demais motores: reproduzir (5% na divisão), doar, PG e P1–P3; limiar de 0,5 | sim |
| V7.0.4 | Custo de órgão por sensor lido | sim |
| V7.0.5 | Experimento nas runs passadas + relatório | — |

## 6. Decisões (aprovadas com a recomendação, 16:33)

| # | Pergunta | Decisão |
|---|---|---|
| D1 | Nome | **V7 — Dinâmicas de sobrevivência** |
| D2 | Fadiga também no nado? | não no começo (o nado já cobra sempre) |
| D3 | Reproduzir: custo de ativação ou custo de divisão? | custo de divisão (5%) |
| D4 | Limiar de 0,5? | sim, depois da fadiga |
| D5 | Custo por sensor lido | 0,0015, o dobro para gradientes |
| D6 | Runs de base do experimento | gravação de 29/11 15:51 e uma run longa da V6 |
| D7 | V7 sai da V6.0.7, com a biomassa (V6.1.0) em paralelo? | sim; merge depois |
