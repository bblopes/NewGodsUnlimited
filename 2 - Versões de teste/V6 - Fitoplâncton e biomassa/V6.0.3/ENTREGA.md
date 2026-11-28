# V6.0.3 — Membrana das colônias

28/11/2026 · V6 - Fitoplâncton e biomassa

## Pedido
Toda colônia tem membrana (o "saquinho de ervilha"); o que varia é a
grossura. A grossura reflete a energia que os fitos dedicam à membrana. Ela
tem dois usos: sustentação (manter a grossura) e manutenção (repor trechos
atacados). Os nós da membrana são os fitos da borda. Sem teto bruto: depois
de um ponto, engrossar rende cada vez menos. A tensão da membrana fecha
reentrâncias.

## Entregue
- **Reserva da membrana:** cada fito põe o canal Membrana (gene marrom) na
  sua parte da reserva da colônia. A reserva se desgasta um pouco por tick
  (sustentação).
- **Grossura da colônia:** `T = joelho × ln(1 + 46 × reserva / borda /
  joelho)`. A borda é o número de nós × espaçamento. Engrossar custa mais
  quanto maior a borda, e depois do joelho (300) cada ponto rende cada vez
  menos.
- **Nós:** fito com menos de 5 vizinhos da própria colônia é borda (nó). Cada
  nó tem a sua grossura e volta para `T` à taxa de regeneração (manutenção),
  pagando com a própria parte da reserva.
- **Tensão da membrana:** os nós são puxados de leve para o centro local da
  colônia, o que fecha reentrâncias. Fitos de coesão alta (amarelos) cedem
  menos.
- **Desenho:** cada colônia aparece com a borda verde-limão (mais grossa onde
  a membrana é mais grossa) e o miolo verde translúcido.
- **Biologia › Fitoplâncton:** quatro controles novos: joelho da membrana,
  desgaste, regeneração do trecho e tensão.
- **Telemetria:** cartão "Membrana das colônias" (grossura média e maior).
- **Ajuste pedido às 20:44 — o fito vale o que ele guardou:** o controle
  "Energia por fito" saiu. Quem come um fito ganha exatamente a energia que
  ele tem no estoque (de 0 até o limite do fito). O fito gera a própria
  energia pela luz, e só o que ele guarda para se reproduzir fica disponível.
  Fito que gasta tudo com membrana e coesão vale pouco como comida.

**O que muda para você:** as colônias ganham o saquinho, e o controle "Energia por fito" saiu de Biologia. A membrana ainda
não segura células (a perfuração é a V6.0.4). Runs salvas antes da V6.0.3
começam com a membrana vazia.

## Medição
**V6.0.2 (main) × V6.0.3** (5 rodadas alternadas, mesma máquina, mediana):

| Caso | Ganho | Faixa | Estado igual | Comportamento igual |
|---|---:|---|---|---|
| Realista (100 células) | 1,01× | 0,75–1,22× | não (regra nova) | não (regra nova) |
| Estresse (300 células) | 1,01× | 0,94–1,19× | não (regra nova) | não (regra nova) |
| Sessão (100 células) | 0,92× | 0,90–1,01× | não (regra nova) | não (regra nova) |
| Sessão (200 células) | 0,89× | 0,49–0,91× | não (regra nova) | não (regra nova) |

**Resultado honesto:** o hash muda de propósito (regra nova). A membrana
custa ~10% na sessão: uma passada a mais por tick para somar a reserva das
colônias e cuidar dos nós, e a tensão nas forças. Realista e estresse não
mudam. Os 83 testes passam, 3 deles novos: grossura com rendimento
decrescente, nó que se regenera pagando com a reserva, e checkpoint com a
membrana. A medição é do commit da membrana; o ajuste do valor do fito
(20:44) não muda o custo.

## Como testar
1. Abrir a V6.0.3 e começar uma sessão. As colônias aparecem com borda e
   miolo.
2. Ver o cartão "Membrana das colônias" na Telemetria.
3. Subir o "Desgaste da membrana": as bordas afinam. Subir a "Tensão": as
   colônias ficam mais redondas.

## Ficou de fora
A membrana como barreira para as células, o motor Queimar e a fagocitose pela
colônia (V6.0.4). O PF atenuado pela grossura (V6.1.1).
