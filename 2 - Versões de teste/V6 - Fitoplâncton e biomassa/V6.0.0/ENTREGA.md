# V6.0.0 — Livro-caixa de energia das células

28/11/2026 · V6 - Fitoplâncton e biomassa

## Pedido
Saber de onde vem e para onde vai a energia das células, e medir o ROI
delas (quanto gastam para conseguir comida) em vez de estimar pela fórmula.
Esses números vão calibrar o custo de perfurar a membrana das colônias da V6.

## Entregue
- **Livro-caixa no motor:** cada entrada e cada saída de energia das células
  é somada, sem mudar nada na simulação.
  - **Entradas:** comida (fito), presas e células inseridas.
  - **Saídas:** basal, nado, mental, feromônio, sensor de comida, acréscimo
    pela idade, sucção da fagocitose e taxa de doação.
  - **Perdas:** presas removidas, mortes por idade e por fome, e comida que
    passou do limite.
- **Fechamento:** a cada amostra, as contas são conferidas contra a energia
  real das células. A diferença aparece na telemetria e precisa ficar perto
  de zero.
- **Aba Telemetria:** dois cartões novos.
  - **Livro-caixa:** contas por célula por tick na janela escolhida, ROI e
    quantos ticks de vida um fito paga.
  - **Energia: entra × sai:** a curva da comida contra a dos gastos.
- **Gravador:** o `telemetria.jsonl` ganha as contas, e o `RESUMO.md` ganha a
  seção "Livro-caixa" com totais, ROI e fechamento da gravação.
- **Runs salvas:** guardam o livro-caixa e continuam de onde pararam. Runs
  antigas carregam normalmente; a energia que já existia vira o saldo
  inicial.

**O que muda para você:** a aba Telemetria mostra os dois cartões novos. A
simulação continua idêntica.

## Medição
**V5.1.3 (main) × V6.0.0** (5 rodadas alternadas, mesma máquina, mediana):

| Caso | Ganho | Faixa | Estado igual | Comportamento igual |
|---|---:|---|---|---|
| Realista (100 células) | 1,00× | 0,91–1,07× | sim | sim |
| Estresse (300 células) | 1,04× | 0,95–1,35× | sim | sim |
| Sessão (100 células) | 1,03× | 0,99–1,10× | sim | sim |
| Sessão (200 células) | 1,03× | 0,99–1,09× | sim | sim |

**Resultado honesto:** a simulação ficou idêntica (mesmo hash de estado em
todos os casos), e o livro-caixa não custa nada mensurável: as diferenças
estão dentro da variação da máquina. Os 71 testes passam, entre eles o novo,
que roda 800 ticks e confere que as contas fecham com a energia real das
células e que, ao carregar um checkpoint, a energia existente vira o saldo
inicial.

## Como testar
1. Abrir a V6.0.0, começar uma sessão e ir à aba Telemetria. Depois de duas
   amostras, aparecem o cartão "Livro-caixa" (com o ROI) e "Energia: entra ×
   sai".
2. Conferir o "Fechamento das contas": ele deve ficar perto de zero.
3. Gravar uma sessão por alguns minutos e encerrar. O `RESUMO.md` da
   gravação traz a seção "Livro-caixa".
4. Salvar uma run, fechar, carregar: o livro-caixa continua de onde estava.

## Ficou de fora
O livro-caixa por célula (no hover da célula) e o gasto de queimar
membrana, que só existe a partir da V6.0.4. Fitoplâncton com energia própria
é a V6.0.1.
