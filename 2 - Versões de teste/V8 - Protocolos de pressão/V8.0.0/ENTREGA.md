# V8.0.0 — Protocolo de pressão: ciclos controlados de estabilidade

**Data:** 29/11/2026 · **Versão maior:** V8 — Protocolos de pressão

## Pedido
- O programa aplicar sozinho, na sessão, a pressão que fazíamos à mão: tirar a comida (sol), deixar os fitos caírem e devolver, em ciclos, para ir limando a população até surgir comportamento de falta de comida.
- Uma aba lateral "Protocolos de pressão", com "Abrir em aba" para ver estatísticas ao vivo (fora do seletor Ecossistema/Laboratório).
- Modelo de seleção única; por ora só **Ciclos controlados de estabilidade**: estável → desliga o sol → quando sobra X% dos fitos → religa o sol → espera estabilizar de novo.
- **Status da simulação** visível, com as regras de estabilidade à mostra. Regra tirada das runs antigas.
- Só dois estados: aguardando estabilidade e sol desligado. Sem botões de pular ou encerrar.

## Entregue
- **Aba lateral Pressão** (ícone de pulso): liga/desliga o protocolo, status ao vivo (aguardando estabilidade / sol desligado / protocolo desligado), barrinhas das janelas estáveis, modelo, **"Fitos que sobrevivem para religar o sol"** (padrão 50%), **Regras de estabilidade** com ✓ ao vivo e valores editáveis, e a lista dos últimos desligamentos.
- **Abrir em aba:** visão inteira com status, desligamentos, células, fitos, ROI e velocidade no topo; gráficos de células, fitos, ROI, energia média, velocidade e gerações com faixas vermelhas onde o sol esteve desligado; "Últimos 10 desligamentos" ou "Completo"; tabela de todos os desligamentos com horário. Esc ou Fechar volta.
- **Regra de estabilidade** (calibrada em 6 gravações de 22/11 a 29/11): janelas de 100 mil ticks; estável quando as medianas de células e de fitos das últimas 4 janelas ficam a até ±25% da mediana delas, com ≥ 20 células e sem mudança manual de parâmetro nas últimas 2 janelas.
- **Freio de extinção:** se as células caem a 10 ou menos com o sol desligado, ele religa na hora (ajustável; 0 desliga o freio).
- **Gravador:** cada desligamento e religamento entra no `eventos_eco.jsonl` como `parametros_aplicados` com `origem: "protocolo"` (intensidade do sol antes/depois e número do desligamento). O `relatorio_secas.py` já lê esses eventos.
- Na arena, um selo mostra quando o protocolo está ligado e em que estado.
- **O que muda para você:** com o protocolo desligado (padrão), nada muda na simulação. Mexer à mão em outro parâmetro adia o próximo desligamento por 2 janelas. Ajustar o próprio protocolo não conta como mudança manual. Runs antigas abrem com o protocolo desligado.

## Medição
Velocidade e estado (CI, mesma máquina, main V7.1.0 × V8.0.0, mediana de 5 rodadas alternadas):

| Caso | V7.1.0 (ticks/s) | V8.0.0 (ticks/s) | Ganho | Faixa | Estado igual | Comportamento igual |
|---|---:|---:|---:|---|---|---|
| realista-100 | 7154 | 6972 | 1,01× | 0,97–1,21× | sim | sim |
| estresse-300 | 1018 | 1026 | 1,01× | 0,97–1,32× | sim | sim |
| sessao-100 | 563 | 560 | 1,00× | 0,99–1,11× | sim | sim |
| sessao-200 | 531 | 535 | 1,01× | 0,93–1,27× | sim | sim |

**Resultado honesto:** o motor é o mesmo da main (mesmo hash em todos os casos). A V7.1.0 (decisões caras) entrou na main durante este trabalho e foi juntada aqui: **a V8.0.0 inclui as regras da V7.1.0**. O protocolo mora na interface, que o benchmark não mede: ele só lê células e fitos a cada 500 ticks e calcula uma mediana por janela, o que é desprezível perto do tick. Com o protocolo ligado, a simulação muda de propósito (o sol desliga e religa). Os 4 testes novos do protocolo (ciclo completo, oscilação grande não é estável, mudança manual segura o desligamento, freio) passaram no CI.

## Como testar
1. Abra o `.exe`, carregue sua run (ou deixe a padrão rodar) e abra a aba **Pressão** na barra lateral.
2. Ligue **Protocolo de pressão**, ajuste os "Fitos que sobrevivem" e clique em **Aplicar** (barra de cima).
3. Acompanhe o status: as barrinhas enchem a cada janela estável. Com 4, o sol desliga; quando sobra o % escolhido de fitos, ele volta.
4. **Abrir em aba** mostra os gráficos com as faixas de sol desligado e a tabela com o horário de cada desligamento.
5. Para testar rápido: Regras de estabilidade → janela 10.000 ticks e 2 janelas seguidas.

## Ficou de fora
- Outros modelos (por tempo etc.), fotografia dos genomas e rede média ao vivo (segurados).
- "Abrir em aba" abre dentro da janela do programa, não numa janela separada do Windows.
- Junção com o que vier da V7 depois da V7.1.0.
