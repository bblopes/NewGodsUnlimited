# V8.0.2 — Protocolo de pressão reconhece a população depois de uma extinção

**Data:** 29/11/2026 · **Versão maior:** V8 — Protocolos de pressão · **Categoria:** 🐛 Correção

## Pedido
- Quando a população morreu e voltou com alguns indivíduos, a aba Pressão continuou mostrando **população mínima 0** e não reconhecia que havia células vivas.

## Entregue
- **Causa:** a regra guarda a mediana de células de cada janela de 100 mil ticks. Depois da extinção, as janelas com 0 ficavam valendo até saírem da conta (4 janelas, ~400 mil ticks). Além disso, o painel mostrava a mediana das 4 janelas, enquanto a regra usa a última janela: os dois números não batiam.
- **Correção:** população 0 apaga o histórico de janelas, e a contagem recomeça quando há células de novo. A linha "População mínima" mostra a mediana da última janela (o número que a regra usa) e a população agora. Antes da primeira janela fechar, aparece "coletando 1ª janela".
- **O que muda para você:** depois de uma extinção, o protocolo espera de novo as 4 janelas estáveis, contadas a partir da volta das células.

## Medição
O motor da simulação não muda: com o protocolo desligado, o hash é o mesmo. Teste novo: 20 amostras com 0 células e depois 4 com 50 → as janelas zeram e o painel mostra 50.

**Resultado honesto:** com o protocolo ligado, uma run que passe por extinção pode desligar o sol em outro momento que na V8.0.1, porque as janelas recomeçam do zero. É esse o comportamento certo.

## Como testar
1. Ligar o protocolo, deixar a população morrer (ou zerar à mão) e esperar as células voltarem.
2. Na aba Pressão, "População mínima" mostra "coletando 1ª janela · agora N" e, depois de uma janela, o número da janela.

## Ficou de fora
- Validar na gravação de 23:48 UTC: ela tinha só começado quando a correção foi feita.
