# V8.0.1 — Abre com as condições da última run

**Data:** 29/11/2026 · **Versão maior:** V8 — Protocolos de pressão · **Categoria:** 🎛️ Calibração

## Pedido
- Copiar as condições do mapa, das células e de toda a biologia e física da última run salva.
- Hotfix para todas as versões futuras abrirem assim, sem ter que clicar e acertar tudo de novo. Já na V8.

## Entregue
- O programa abre com o **estado final da gravação de 29/11 (23:04 UTC, V7.1.0)**: todos os parâmetros de biologia, física, sol, corrente, membrana, biomassa e decisões caras, incluindo as mudanças manuais da run (limite obrigatório 20.000 e custo mental 0,001325).
- **Células/início:** 20 células, Baseline, pré-aquecimento com 3.000 fitos, seed 847291530.
- **Mapa:** "SETUP DREAM 2" (paredes e malha de sol conferidas casa a casa com o mapa da gravação: 57.600 de 57.600 iguais).
- Os valores ficam em `interface/src/padrao/` e entram no `.exe`. Parâmetros mais novos que a run (protocolo de pressão) ficam no padrão de antes.
- **O que muda para você:** abrir o programa (ou um mundo novo) já traz esse setup. Saves e mapas salvos não mudam.

## Medição
Motor da simulação sem mudança (só os valores iniciais da interface). Os testes do CI rodam; há um teste novo que confere os valores de abertura.

**Resultado honesto:** o hash de uma run nova muda em relação à V8.0.0 porque a run começa com outros parâmetros e outro mapa. Com os mesmos parâmetros, o resultado é o mesmo.

## Como testar
1. Abrir o `.exe`.
2. Conferir: corrente Redemoinho 0,02, mínimo de reprodução 800, limite 20.000, sol 0,09 com basal 0,10 e limiar 0,16, mapa SETUP DREAM 2.

## Ficou de fora
- Botão "salvar como padrão de abertura" dentro do programa: entra junto com os presets.
