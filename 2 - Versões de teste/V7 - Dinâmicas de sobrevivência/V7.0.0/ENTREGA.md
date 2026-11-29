# V7.0.0 — Medidas de comportamento

**Data:** 29/11/2026 · **Versão maior:** V7 — Dinâmicas de sobrevivência

## Pedido
- Penalizar as células: hoje elas queimam membrana e tentam fagocitar o tempo todo, até que uma hora dá certo.
- Ligar o motor já é fazer a ação: tem que custar energia, para virar uma decisão tomada na hora certa.
- Usar execuções passadas para ver essa otimização surgir depois da mudança.
- Primeira entrega: medir antes de mudar a regra.

## Entregue
- **Telemetria › Comportamento dos motores:** para cada motor (nado, reproduzir, fagocitar, PG, P1–P3, doar, queimar), em quanto do tempo ele fica **ligado** (ativação acima de 0,1) e a **ativação média** na janela.
- **Precisão** nos motores que têm alvo: quanto da ativação aconteceu com alvo (fagocitar: presa ao alcance; doar: doação feita; queimar: membrana encostada).
- **Sensores lidos por célula:** quantos dos 28 sensores a rede de fato usa.
- Gráficos de **tempo ligado** e **precisão** de queimar, fagocitar e doar ao longo da run.
- **Gravador:** o `RESUMO.md` ganha a seção "Comportamento", e o `telemetria.jsonl` ganha os campos `beh_*`.
- **O que muda para você:** nada na simulação. As medidas começam do zero quando uma run é carregada; para a linha de base, carregue uma run antiga e grave por um tempo.

## Medição
MEDICAO_PENDENTE

## Como testar
1. Abra o `.exe`, carregue uma run da V6 e deixe rodar alguns milhares de ticks.
2. Telemetria: o cartão "Comportamento dos motores" mostra o tempo ligado, a ativação e a precisão de cada motor.
3. Grave uma sessão: o `RESUMO.md` traz a tabela "Comportamento".

## Ficou de fora
- As regras novas (cobrar Queimar e Fagocitar sempre, fadiga, demais motores e custo dos sensores) entram a partir da V7.0.1.
- As medidas não vão para o arquivo da run: recomeçam do zero ao carregar.
