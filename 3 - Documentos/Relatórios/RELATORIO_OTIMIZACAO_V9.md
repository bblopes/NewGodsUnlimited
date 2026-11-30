# Relatório de otimização — V9 (30/11/2026)

Pedido do Bruno (01:28): "tá bem gargalado"; rodada em profundidade usando o benchmark, mexendo o máximo sem quebrar nada.

## Onde está o tempo (sessão, ~5.400 fitos, 1 thread, V9.2.0)

| Etapa | µs/tick | % |
|---|---:|---:|
| Molas das colônias | 332 | 38% |
| Feromônio PF | 142 | 16% |
| Divisão do fito e vermelhos | 120 | 14% |
| Biomassa (movimento, gravidade, fusão) | 115 | 13% |
| Movimento do fito (corrente, paredes) | 84 | 10% |
| Rótulos e membrana | 36 | 4% |
| Limpeza | 30 | 3% |

No estresse (137 células), mandam o feromônio das células (39%), as interações (23%) e as grades de sensores (10%).

## Feito na V9.2.0 (mesmo resultado bit a bit)

Divisão do fito em duas fases (parte sem sorteio em paralelo), grade compacta nas molas, grades que só limpam as casas usadas (o mundo tem até 71 mil casas por grade), raios da biomassa em cache e membrana em paralelo. Ganho de 1,02× a 1,05× nos cenários pesados, com estado igual em todos.

**Por que não deu mais:** as molas das colônias já custam uns 4 ns por par de vizinhos. Isso é conta, não desperdício. Para manter o resultado bit a bit, cada fito precisa somar os vizinhos na mesma ordem, o que impede calcular cada par uma vez só.

## Propostas que mudam a regra (esperando ok)

Estimativa para a sessão a partir da tabela acima, 1 thread. Todas mudam o hash, mas não o comportamento médio; cada uma seria validada com gravação ou cenário antes de virar padrão.

| # | Proposta | O que muda | Ganho estimado |
|---|---|---|---|
| O1 | **Fito do interior "dorme"**: só a borda (nós) e quem tem vizinho de outra colônia calcula as molas a cada tick; o interior, a cada 4 ticks, com a força acumulada | interior da colônia se ajeita mais devagar | molas −60% → ~1,30× |
| O2 | **PF a cada 4 ticks** (proposta B do relatório da V6) | o cheiro do fito atualiza 4× mais devagar | PF −75% → ~1,13× |
| O3 | **Biomassa: fusão a cada 4 ticks** e grade grossa na gravidade | bolotas fundem até 3 ticks depois | biomassa −60% → ~1,08× |
| O4 | **Corrente pré-calculada numa malha** (pendência de 28/11) | corrente interpolada em vez de exata | movimento −50% → ~1,05× |
| O5 | **Colônia como corpo único** (V6.2) | interior anda junto como um bloco | molas −80% → ~1,45× (maior e mais arriscada) |

O1 + O2 + O3 juntas: cerca de **1,6× a 1,8×** nas sessões com muito fito. Com várias threads o ganho se soma ao paralelismo atual.
