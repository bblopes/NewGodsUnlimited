# V9.5.2 — Acompanhamento de membranas rompidas

**Data:** 30/11/2026 · **Versão maior:** V9 — Simbiose e genoma · **Categoria:** 🧰 Ferramenta

## Pedido
- Acompanhar a quantidade de membranas rompidas.

## Entregue
- **O que conta como rompida:** um trecho de membrana que o Queimar de uma célula levou abaixo do bloqueio. É o mesmo "trecho aberto" que deixa célula passar. Cada abertura nova conta 1 rompimento. O trecho fecha sozinho quando a membrana volta acima do bloqueio.
- **Demografia, dois gráficos novos:**
  - **Membranas rompidas:** rompimentos por 1.000 ticks, com o total desde a abertura no título;
  - **Trechos de membrana abertos:** quantos trechos estão abertos agora e em quantas colônias.
- **Painel da colônia:** a linha nova **Membrana rompida** mostra os trechos abertos agora e os rompimentos dessa colônia desde a abertura.
- **Gravação:** a telemetria grava os três números (`membrane_breaches`, `membrane_open` e `membrane_open_colonies`), então dá para analisar depois.
- **O que muda para você:** a simulação é a mesma. Os contadores começam do zero a cada abertura e não vão no save.

## Medição
Contadores só leem o estado: a simulação não muda, e o hash é o mesmo da V9.5.1. Os testes do motor passam, e o teste da queima agora confere a contagem. A interface compila. A contagem de trechos abertos roda só na amostra de telemetria, a cada 500 ticks.

## Como testar
1. Rode com colônias com membrana e células com Queimar. Em Demografia, olhe os cards **Membranas rompidas** e **Trechos de membrana abertos**.
2. Abra uma colônia que está sendo atacada e veja a linha **Membrana rompida** no painel.

## Ficou de fora
- "Colônia que perdeu a membrana inteira" (por encolher abaixo do mínimo) não é contada como rompimento. Se quiser, entra como contador separado.
