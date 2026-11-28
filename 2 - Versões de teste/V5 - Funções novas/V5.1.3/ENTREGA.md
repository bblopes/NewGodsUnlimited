# V5.1.3 — Medição repetida e otimização da luz

28/11/2026 · V5 - Funções novas

## Pedido
Medir direito os ~15% mais lentos da V5.1.0 e otimizar a luz, sem mudar o
resultado da simulação.

## Entregue
- **Tabela de luz por casa da malha:** vida máxima do fitoplâncton e chance de
  multiplicação ficam calculadas por casa. O tick só lê a tabela. Ela é refeita
  sozinha quando o mapa, o sol, a vida-base ou a taxa de multiplicação mudam.
- **Fitoplâncton jovem pula a verificação de idade:** quem é mais novo que a
  menor vida possível não pode morrer, então nem consulta a luz.
- **Medição repetida no CI:** cada caso roda 5 rodadas alternadas e o ganho é a
  mediana, com a faixa mínima–máxima ao lado. À mão dá para escolher a
  referência e o alvo (por exemplo v5.0.3 × v5.1.0).
- Nada muda na interface nem nas regras.

## Medição
**V5.1.2 × V5.1.3** (5 rodadas alternadas, mesma máquina, mediana):

| Caso | Ganho | Faixa | Estado igual | Comportamento igual |
|---|---:|---|---|---|
| Realista (100 células) | 1,02× | 1,01–1,37× | sim | sim |
| Estresse (300 células) | 1,02× | 0,98–1,44× | sim | sim |
| Sessão (100 células) | 1,16× | 1,12–1,23× | sim | sim |
| Sessão (200 células) | 1,23× | 1,14–1,24× | sim | sim |

**Os 15% da V5.1.0, remedidos** (V5.0.3 × V5.1.0, mesma forma): realista
0,96×, estresse 0,99×, sessão 0,87× e 0,93×. A perda era real (7–13%), e a
conta de luz por partícula era mesmo a causa.

**Resultado honesto:** a sessão ficou 16–23% mais rápida que a V5.1.2, com
estado idêntico. Isso recupera a perda da V5.1.0 e passa um pouco: a conta
cruzada das duas medições dá ~1,01–1,14× sobre a V5.0.3 (estimativa entre
execuções diferentes, só indicativa). Realista e estresse quase não mudam
(pouco fitoplâncton; a faixa larga é variação da máquina). 70 testes passam;
os 2 novos provam que a tabela dá exatamente o mesmo valor que a conta direta.

## Como testar
1. Abrir a V5.1.3 e rodar uma sessão longa em velocidade máxima, comparando os
   ticks/s com a V5.1.2.
2. Pintar sol, mudar basal e limiar e aplicar: o fitoplâncton reage na hora
   (a tabela se refaz).

## Ficou de fora
Trocar a divisão por multiplicação na hora de achar a casa (pode mudar o
arredondamento nas bordas). A corrente, que também é calculada por partícula
a cada tick, é o próximo candidato. Visão limitada pela luz fica para a V5.1.4.
