# V10.0.4 — Árvore e varreduras no gravador

**Data:** 30/11/2026 · **Versão maior:** V10 — Linhagens e heranças · **Categoria:** 🧰 Ferramenta

## Pedido
- Árvore e eventos de varredura na gravação (proposta V10, seção 5.5), para analisar as runs depois.

## Entregue
- **RESUMO.md** ganha a seção **Árvore de linhagens (fim da gravação)**: os nós com vivas e os ancestrais deles, recuados por profundidade, cada um com o código, o que inventou, "N gerações nessa amarração", vivas e o tick em que abriu. Corta em 120 linhas.
- **Linha do tempo** da gravação ganha três eventos:
  - `linhagem_dominante`: um nó novo passa a ser o maior (com pelo menos 25%);
  - `varredura`: um nó passa de 90% da população (risco de clone);
  - `varredura_fim`: o maior nó cai abaixo de 80%.
- **O que muda para você:** a simulação é a mesma.

## Medição
Só o gravador muda: a simulação e o hash são os mesmos. A árvore é montada uma vez, ao parar a gravação. Os eventos de varredura usam a amostra de telemetria que já existia.

## Como testar
1. Grave uma sessão (botão **Gravar** no topo) por alguns milhares de ticks e clique em **Parar**.
2. Abra o `RESUMO.md` da pasta da gravação e procure a seção da árvore e os eventos na linha do tempo.

## Ficou de fora
- O estudo das varreduras numa run longa (V10.0.5) depende de uma gravação nova feita com esta versão.
