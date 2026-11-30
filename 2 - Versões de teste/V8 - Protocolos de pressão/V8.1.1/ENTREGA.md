# V8.1.1 — Seca de verdade: sem luz basal e sem abiogênese

**Data:** 29/11/2026 · **Versão maior:** V8 — Protocolos de pressão · **Categoria:** 🐛 Correção

## Pedido
- Com o protocolo mostrando "sol desligado", o fitoplâncton continuava nascendo. Era para ser quase uma extinção. Validar se tem bug (talvez por ter mexido no sol na aba Física).

## Entregue
- **Causa:** o protocolo zerava só a **intensidade** do sol. A **luz basal** (0,10 no seu setup) continuava no mapa inteiro, e a **abiogênese** seguia criando fito. Na gravação 2026-11-30T00-13-08Z, você baixou a "Luz mínima para reproduzir" de 0,16 para 0,01 no tick 200.573. A partir daí a luz basal passou a bastar para o fito se multiplicar com o sol "desligado": os fitos foram de ~2 mil a ~16 mil, e os desligamentos 8 e 9 duraram 117 mil e 320 mil ticks sem os fitos caírem até o alvo.
- Mexer na intensidade do sol na aba Física durante um desligamento **não** era o problema: o protocolo já mantinha o sol em 0 depois de cada "Aplicar".
- **Correção:** "sol desligado" agora apaga **toda a luz** (intensidade e luz basal) e **para a abiogênese** enquanto durar. Quando o sol volta, voltam os valores da aba Física. O evento no gravador registra intensidade e luz basal, antes e depois.
- **O que muda para você:** durante o desligamento, nenhum fito nasce. Os fitos só caem, e o desligamento acaba quando sobra o % escolhido. A seca fica mais forte que na V8.1.0, então vale começar com "Fitos que sobrevivem" mais alto (70%).

## Medição
Só a interface mudou (protocolo e laço de ticks do programa). O motor da biblioteca é o mesmo da V8.1.0: o benchmark e os testes do motor dão o mesmo resultado. A compilação e os testes da interface passaram no CI.

**Resultado honesto:** com o protocolo desligado, nada muda. Com ele ligado, a simulação muda de propósito: durante o desligamento não há luz nem abiogênese. Isso deixa as secas mais fortes e mais curtas que na V8.1.0.

## Como testar
1. Abra a run, ligue o protocolo e espere o "sol desligado".
2. Na aba Camadas › iluminação, o mapa fica escuro por inteiro. A contagem de fitos só desce até o sol voltar.
3. Mexa no sol em Física e aplique: o protocolo continua com tudo apagado até religar.

## Ficou de fora
- Desligar só com fitos suficientes por célula e religar pela queda % das células (proposta, aguardando ok).
