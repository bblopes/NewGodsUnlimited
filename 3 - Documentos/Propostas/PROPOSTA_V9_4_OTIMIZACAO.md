# V9.4.0 — Otimização O1 + O2 + O3 (proposta)

**Estado:** proposta, aguardando aprovação. Sessão NGU-2026-11-30-0759 (falas de 10:07 e 10:39).
**Base:** V9.3.0. **Categoria:** ⚡ Otimização, com mudança de regra (o hash muda; o comportamento médio, não).
**Fora desta entrega:** O4 (corrente pré-calculada) e O5 (colônia como corpo único), que ficam para depois.

## 1. Onde está o tempo hoje

Sessão com ~5.400 fitos, 1 thread (benchmark da V9.2.0):

| Etapa | Fatia | O que é |
|---|---:|---|
| Molas das colônias | 38% | força entre cada fito e os vizinhos (mola da ligação, encosto, coesão) |
| PF | 16% | o campo de cheiro do fito espalhado pelo mapa |
| Divisão do fito | 14% | ganho de energia pela luz, desgaste e filhos |
| Biomassa | 13% | movimento, gravidade e fusão das bolotas |
| Movimento do fito | 10% | corrente e paredes |

## 2. O que NÃO muda (pedido de 10:39)

**Todo fito, inclusive os do miolo, continua a cada tick:**
- gerando energia pela luz (Estoque, Membrana, Coesão);
- tendo filho quando enche, com a mesma regra de espaço livre;
- envelhecendo, morrendo e virando biomassa;
- andando com a corrente e respeitando as paredes;
- recebendo energia do fito vermelho;
- sendo comido por célula.

O1, O2 e O3 só mexem em três cálculos de **física e cheiro**. A divisão (os 14% da tabela) não entra em nenhuma delas e continua igual para todo mundo, a cada tick.

## 3. O1 — Miolo da colônia calcula as molas com menos frequência

**Hoje:** a cada tick, cada fito soma a força de todos os vizinhos num raio de ~58 unidades. No miolo de uma colônia grande, a soma quase não muda de um tick para o outro, porque todo mundo em volta é irmão e está quase parado.

**Proposta:** cada fito fica "acordado" ou "cochilando".

- **Sempre acordado (calcula a cada tick):**
  - todo fito da borda (nó da membrana);
  - quem tem vizinho de outra colônia, ou fito solto, por perto;
  - quem tem uma célula encostando (contato com a membrana, engolida dentro);
  - **quem acabou de nascer, nos primeiros 16 ticks**, para o filho se ajeitar no lugar sem ficar sobreposto;
  - **quem ganhou ou perdeu uma ligação** (filho novo, ruptura, fissão), nos 16 ticks seguintes;
  - colônias pequenas (abaixo da colônia mínima da membrana): todos os fitos.
- **Cochilando (só o miolo de colônia grande):** recalcula as molas a cada 4 ticks. Nos ticks entre um cálculo e outro, reaplica a última força calculada, de modo que o fito continua se mexendo e não "trava".
- Os fitos que cochilam são divididos em 4 turmas por número, uma por tick. Assim o trabalho fica igual em todo tick, sem picos.

**Por que não atrapalha a divisão:**
- A posição do fito continua sendo atualizada a cada tick, pela força reaplicada e pela corrente.
- A divisão procura espaço livre com as posições atuais, como hoje.
- O filho nasce acordado, então encontra o lugar dele com a física completa.

**O que pode ficar um pouco diferente:**
- O miolo reage até 3 ticks mais devagar a um aperto. Na prática, a colônia demora um pouco mais para "assentar" depois de um empurrão forte.
- A ruptura de uma ligação esticada no miolo pode acontecer até 3 ticks depois. Na borda continua imediata.

**Ganho estimado:** em colônias grandes, 70% a 80% dos fitos estão no miolo. As molas devem cair cerca de 55% a 60%, o que dá ~1,30× na sessão.

## 4. O2 — Cheiro do fito (PF) a cada 4 ticks

**Hoje:** a cada tick, o campo PF é refeito inteiro, a partir do centro de cada colônia e de cada bolota de biomassa.

**Proposta:** refazer a cada 4 ticks e manter o mesmo campo nos 3 ticks entre uma atualização e outra.

- As células continuam lendo o PF a cada tick; só o campo é que chega com até 3 ticks de atraso.
- Uma colônia anda bem menos que uma casa da malha química (100 unidades) em 4 ticks, então o cheiro praticamente não muda nesse intervalo.
- Quando a colônia some (comida, fissão, desligamento do sol), o cheiro dela pode durar até 3 ticks a mais.

**Ganho estimado:** −75% no PF, ~1,13× na sessão.

## 5. O3 — Biomassa funde a cada 4 ticks

**Hoje:** a cada tick, procura bolotas encostadas para juntar.

**Proposta:** fazer isso a cada 4 ticks, no mesmo tick em que a gravidade da biomassa já roda.

- O movimento, a mordida das células e a digestão do fito vermelho continuam a cada tick.
- Duas bolotas que se encostam se juntam até 3 ticks depois. Enquanto isso, as duas continuam existindo e podendo ser comidas.

**Ganho estimado:** a biomassa cai cerca de 40%, ~1,08× na sessão.

## 6. Juntas

| | Antes | Depois (estimado) |
|---|---:|---:|
| Molas | 38% | ~16% |
| PF | 16% | ~4% |
| Biomassa | 13% | ~8% |
| **Sessão com muito fito** | 1,00× | **~1,6× a 1,8×** |

No app, isso se soma ao paralelismo que já existe (até 8 threads).

## 7. Interruptores e validação

- Cada otimização ganha um interruptor em Sessão › Desempenho: "Miolo cochila", "PF a cada 4 ticks" e "Fusão a cada 4 ticks", todos ligados por padrão. Com os três desligados, o resultado é idêntico ao da V9.3.0, bit a bit, e há um teste que garante isso.
- **Validação antes de entregar**, com a mesma seed e 200 mil ticks, comparando com e sem as otimizações:
  - número de fitos e de colônias, tamanho médio e máximo das colônias;
  - nascimentos de fito por tick, a confirmação de que o miolo continua tendo filho;
  - energia que as células comem por tick e população de células.

  O critério é que cada média fique dentro de ±5%. O `ENTREGA.md` traz a tabela.
- O benchmark mede o ganho real lado a lado.

## 8. Decisões para o Bruno

1. Aprova O1, O2 e O3 como descrito?
2. O intervalo de 4 ticks está bom para as três, ou prefere começar com 2, mais conservador, com metade do ganho?
3. Os interruptores ficam visíveis em Sessão › Desempenho (recomendado) ou escondidos?
