# V13.4.1 — Zoom e arrastar na Placa de Petri

**Data:** 12/12/2026 · **Versão maior:** V13 — Placa de Petri · **Categoria:** ✨ Funcionalidade

## Pedido
- "Eu não posso dar zoom, né? Tô rodando a placa de Petri aqui, eu não vejo. Não consigo dar zoom em nada." No Sandbox dá; na Placa tem que dar também.

## Entregue
- **Roda do mouse:** zoom no ponto do cursor, de 100% (grade inteira) até 6.000% (cada célula de perto).
- **Arrastar:** com zoom, move a vista. O clique simples continua selecionando a placa.
- **Duplo clique numa placa:** enquadra só ela.
- **Encaixar** (canto de baixo, como no Sandbox): volta para a grade inteira. Ao lado, o zoom atual.
- **Etiqueta fixa:** com zoom, o canto de baixo mostra a placa do centro da tela (número, condição, seed, células e fitos).
- Placas fora da tela não são desenhadas (fica mais leve com zoom).
- Ao carregar uma bateria com outra quantidade de placas, a vista volta para a grade inteira.

## Medição
- Teste no app de verdade (Linux, sem tela, pelo WebDriver): a roda leva o zoom a 306% em cima da placa 1, o Encaixar volta a 100% e o duplo clique na placa 3 a enquadra (206%).
- Hash: não muda (só a tela mudou).

## Como testar
1. Abra a Placa, carregue uma bateria e rode.
2. Gire a roda do mouse em cima de uma placa: o zoom vai para onde está o cursor. Arraste para andar.
3. Dê duplo clique noutra placa: ela enche a tela. Clique em **Encaixar** para voltar.

## Ficou de fora
- Recalibrar a placa para as populações não morrerem (V13.4.2).
- Abrir uma placa sozinha numa vista própria, com as abas da célula (como no Sandbox).
