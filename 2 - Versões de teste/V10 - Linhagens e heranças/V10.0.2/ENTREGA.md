# V10.0.2 — Família e herança no indivíduo

**Data:** 30/11/2026 · **Versão maior:** V10 — Linhagens e heranças · **Categoria:** 🖥️ Interface

## Pedido
- Ver as heranças: o que passou de mãe para filha e o que mudou (proposta V10, seção 5.3).

## Entregue
- **Células › Indivíduo › Família e herança** (seção nova, aberta por padrão):
  - **Mãe** e **avó**: botão para ir até elas quando estão vivas; "morta" quando não.
  - **Nó da árvore** (clique leva à aba Linhagens com o nó escolhido), **linhagem** e desde quando ela existe, tick de nascimento, gerações do nó.
  - **Filhos vivos**, clicáveis.
  - **Herança:** "igual à mãe em 99,8% · 3 bits mudaram" e a lista do que mudou de fato: ligação ganha ou perdida, peso, genes do neurônio (L, k, b) e longevidade. Os bits que não fazem nada aparecem só como contagem.
- **Como funciona:** no nascimento a filha guarda quais bits mudaram em relação à mãe (até 64). A mãe é reconstruída trocando esses bits de volta, mesmo que ela já tenha morrido.
- **O que muda para você:** a simulação é a mesma.

## Medição
A simulação e o hash são os mesmos: os campos novos não vão no checkpoint. O teste do motor confere que a mãe reconstruída a partir da filha bate bit a bit com a mãe real. O custo por nascimento é comparar os 250 bytes do genoma, e o relatório só é montado com a célula aberta.

## Como testar
1. Clique numa célula que nasceu na sessão e abra **Família e herança**.
2. Clique na mãe ou num filho para navegar; clique no nó para ver a árvore.
3. Fundadoras mostram "não tem mãe na simulação".

## Ficou de fora
- A herança não vai no save: em run carregada, as células que já existiam mostram "a herança da mãe não foi registrada". As que nascerem depois mostram normalmente.
