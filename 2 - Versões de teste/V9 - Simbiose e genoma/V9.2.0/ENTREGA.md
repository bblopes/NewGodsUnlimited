# V9.2.0 — Rodada de otimização (mesmo resultado)

**Data:** 30/11/2026 · **Versão maior:** V9 — Simbiose e genoma · **Categoria:** ⚡ Otimização

## Pedido
- "Tá bem gargalado": fazer uma rodada de otimização em profundidade, usando os estudos de benchmark para comparar e mexendo o máximo possível sem quebrar nada.

## Entregue
- **Perfil mais fino.** O "movimento do alimento", que era 63% do tick nas sessões, agora aparece em quatro partes no benchmark: molas das colônias, movimento, divisão e vermelhos, e rótulos e membrana. Foi isso que mostrou onde está o tempo.
- **Divisão do fito em duas fases.** O desgaste e o ganho de energia pela luz rodam em paralelo, fito a fito. Só quem encheu passa para a parte com sorteios, na mesma ordem de antes.
- **Molas das colônias com grade compacta.** Os vizinhos de cada casa ficam em memória contínua, na mesma ordem de visita de antes, e as somas saem iguais bit a bit.
- **Grades que limpam só as casas usadas.** O mundo tem 12.800 × 7.200 unidades, e as grades de nascimento, de contato com a membrana e da biomassa têm de 18 mil a 71 mil casas, quase todas vazias. Antes elas eram zeradas inteiras a cada tick; agora só as casas usadas são limpas. A grade de nascimento ganhou uma grade só dela, para não alternar de tamanho com a de contato.
- **Biomassa:** os raios usados na fusão são calculados uma vez (antes, várias raízes quadradas por par).
- **Membrana:** a manutenção de cada trecho roda em paralelo.
- **O que muda para você:** nada no comportamento. É a mesma simulação, um pouco mais rápida.

## Medição
CI do GitHub, mesma máquina e mesma execução, main (V9.1.0) × V9.2.0, 1 thread:

| Caso | V9.1.0 (ticks/s) | V9.2.0 (ticks/s) | Ganho | Estado igual | Comportamento igual |
|---|---:|---:|---:|---|---|
| realista-100 | 7.839 | 7.278 | 0,94× | sim | sim |
| estresse-300 | 1.218 | 1.232 | 1,05× | sim | sim |
| sessao-100 | 1.073 | 1.128 | 1,04× | sim | sim |
| sessao-200 | 1.034 | 1.052 | 1,02× | sim | sim |

Na sessão, as etapas do alimento somadas caíram de 580 para 535 µs por tick (−8%).

**Resultado honesto:** o ganho é pequeno, de 2% a 5% nos cenários pesados, e o realista oscila dentro do ruído (faixa de 0,70× a 1,05×). Com a regra de "mesmo resultado bit a bit", sobra pouco a ganhar: a parte cara (molas das colônias, PF e biomassa) já era eficiente por par de vizinhos. Os ganhos grandes exigem mudar a regra, por exemplo calcular o PF a cada 4 ticks, deixar os fitos do interior da colônia "dormir" ou fundir a biomassa a cada 4 ticks. Estão no relatório `Relatórios/RELATORIO_OTIMIZACAO_V9.md`, com a estimativa de cada um, esperando o seu ok.

## Como testar
1. Abra a V9.2.0 com a mesma run da V9.1.0. O comportamento é idêntico; o "Teto de cálculo" na aba Sessão deve subir um pouco.

## Ficou de fora
- As otimizações que mudam a regra (relatório), esperando a sua decisão.
