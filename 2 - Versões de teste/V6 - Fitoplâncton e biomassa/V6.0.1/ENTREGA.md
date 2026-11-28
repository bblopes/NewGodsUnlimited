# V6.0.1 — Fito com energia e genoma

28/11/2026 · V6 - Fitoplâncton e biomassa

## Pedido
O fito ganha energia própria, gerada pela luz, e um genoma pequeno de bits
que reparte essa energia em três canais: estoque (engorda e se divide),
membrana e coesão. Sem rede neural, sem decisão. A filha herda o genoma com
chance de flip por bit. A cor mostra o genoma. O fito vale para quem come
conforme o tamanho, e a idade máxima vem de um gene.

## Entregue
- **Energia pela luz:** cada fito gera `geração no sol × luz` por tick. Onde
  a luz não passa do limiar, ele não gera, como antes não se reproduzia.
- **Genoma de 4 genes de 8 bits:** estoque, membrana, coesão e longevidade.
  A intensidade de cada gene é a soma dos bits ligados, e a fração da energia
  de cada canal é relativa à soma dos três.
- **Divisão pelo estoque:** o fito engorda (o tamanho na tela cresce até o
  dobro da área) e se divide ao chegar no **limite do fito**: metade do
  estoque para cada um. O sorteio de antes (taxa × luz) saiu.
- **Herança:** cada bit da filha tem uma **chance de flip** (slider).
- **Vida pelo gene:** de 40% a 100% da vida-base (×1,5 no sol, como antes).
- **Valor como comida:** de metade (recém-dividido) ao valor cheio do slider
  "Energia por fito" (pronto para dividir).
- **Fito gordo anda um pouco mais devagar** na corrente.
- **Cor pelo genoma:** verde = estoque, marrom = membrana, amarelo = coesão.
- **Membrana e coesão ainda não fazem nada:** a energia desses canais só
  deixa o fito crescer mais devagar. Elas passam a valer com as colônias
  (V6.0.2 e V6.0.3).
- **Telemetria:** cartão "Genoma do fitoplâncton" (média de cada canal e do
  estoque cheio) e o livro-caixa da V6.0.0, com o fito valendo pelo tamanho.

**O que muda para você:** em Biologia › Fitoplâncton, "Multiplicação sob luz"
deu lugar a **Geração no sol**, **Limite do fito** (92) e **Chance de flip por
bit** (2%). A geração é convertida da taxa que você usava (**taxa × 276**),
para o fito neutro manter o mesmo ritmo médio de divisão: a taxa padrão 0,002
vira 0,55, e a 0,0004 da sua run 847291530 vira 0,11. "Vida-base sem sol"
passa a ser o teto do gene. Runs salvas antes da V6.0.1 carregam com o fito
neutro (4 bits em cada gene).

## Medição
**V6.0.0 (main) × V6.0.1** (5 rodadas alternadas, mesma máquina, mediana):

| Caso | Ganho | Faixa | Estado igual | Comportamento igual |
|---|---:|---|---|---|
| Realista (100 células) | 0,98× | 0,69–1,18× | não (regra nova) | não (regra nova) |
| Estresse (300 células) | 1,02× | 0,92–1,52× | não (regra nova) | não (regra nova) |
| Sessão (100 células) | **0,62×** | 0,35–0,65× | não (regra nova) | não (regra nova) |
| Sessão (200 células) | **0,59×** | 0,57–0,61× | não (regra nova) | não (regra nova) |

**Resultado honesto:** o hash muda de propósito, porque a reprodução do fito
é outra. Realista e estresse ficam iguais. A **sessão ficou ~40% mais lenta**:
com a divisão pelo estoque, o fito ocupa o espaço com sol de forma mais
regular, e a evolução favorece quem põe mais energia no estoque (membrana e
coesão ainda não servem para nada). O resultado é mais fitoplâncton vivo, e
o PF dele é o que mais pesa no tick. Isso se corrige de dois jeitos: pela
regra (as colônias da V6.0.2/V6.0.3 dão valor à membrana e à coesão) e pela
otimização (PF por colônia, na V6.2). Os 74 testes passam, 3 deles novos:
divisão no limite com herança do genoma, genes e vida, e checkpoint com
estoque e genoma.

## Como testar
1. Abrir a V6.0.1 e começar uma sessão. O fito aparece colorido e com
   tamanhos diferentes; perto de se dividir, ele fica maior.
2. Ver o cartão "Genoma do fitoplâncton" na Telemetria, com as frações
   mudando conforme a população evolui.
3. Baixar a "Chance de flip por bit" para 0: as cores param de variar entre
   mãe e filha.
4. Subir a "Geração no sol": o fito se multiplica mais rápido.

## Ficou de fora
Colônias, ligações e membrana (V6.0.2 em diante). O filho ainda nasce perto
da mãe, mas não encostado nem ligado a ela.
