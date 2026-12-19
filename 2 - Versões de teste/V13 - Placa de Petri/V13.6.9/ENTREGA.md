# V13.6.9 — Baterias usando o PC inteiro

**Data:** 19/12/2026 · **Versão maior:** V13 — Placa de Petri · **Categoria:** ⚡ Otimização

## Pedido
- Rodar as baterias no PC do Lopes, e não no GitHub, porque o PC tem que ser bem mais rápido.
- No teste de hoje, o PC (14 threads) rendeu só 1,4× o GitHub (4 threads): 35 contra 24 ticks/s por placa.

## Entregue
- **Causa:** cada placa tentava dividir o próprio tick entre threads, usando o mesmo grupo de threads que atende **um trabalho por vez**. Com 24 placas rodando juntas, elas faziam fila nesse grupo, e as threads giravam esperando em vez de calcular. Quanto mais núcleos, pior.
- **Correção:** com várias placas lado a lado, cada placa fica numa thread só (`Placa::passo_ao_lado`). Uma placa sozinha continua dividindo o tick como antes.
- **Sem barreira:** as placas também não esperam mais a mais lenta a cada 1.000 ticks. Cada uma anda em lotes numa fila, e quem fica livre pega o próximo lote. O progresso mostra o tick médio. Ao parar pelo limite de tempo, todas terminam no mesmo tick.
- Vale para o `ngu-placa`, o secretário e a Placa de Petri do app (com mais de uma placa).
- **O que muda para você:** baterias bem mais rápidas, com o mesmo resultado.

## Medição
BAT-0038 (24 placas) até o tick 15.000, máquina de 4 núcleos, mesma máquina para as duas:

| Versão | Tempo | Estado igual (hash, 24 placas) |
|---|---|---|
| V13.6.8 | 370 s | — |
| V13.6.9 | 125 s | ✅ igual nas 24 |

**Resultado honesto:** 2,95× numa máquina de 4 núcleos. No PC de 16 o ganho deve ser maior, porque a fila no grupo de threads piorava com mais núcleos, mas isso só se prova lá. A placa mais pesada sozinha leva ~34 s até o tick 15.000, então ela não é o gargalo agora.

## Como testar
1. No PC: `ngu-placa.exe conferir BAT-0038.json --ate 15000` com a V13.6.8 e a V13.6.9.
2. Os hashes das 24 placas são iguais e o tempo cai.

## Ficou de fora
- Repetir a medição no PC de 16 núcleos e gravar em `registro/tempos.jsonl`.
