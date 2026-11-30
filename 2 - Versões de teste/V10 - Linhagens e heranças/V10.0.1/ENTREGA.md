# V10.0.1 — Aba Linhagens

**Data:** 30/11/2026 · **Versão maior:** V10 — Linhagens e heranças · **Categoria:** 🖥️ Interface

## Pedido
- Ver a árvore genealógica, com gerações quase iguais num nó só ("N gerações nessa amarração").
- Proposta aprovada em 30/11 (18:26), como no mock: aba Linhagens no lugar de Grupos, detalhe do nó, destacar na arena, aviso de varredura.

## Entregue
- **Células › Genética › Linhagens** (a aba Grupos saiu):
  - **Árvore:** cada nó mostra o código (`#1.9`), o que inventou (`+PF→Nado X`), "N gerações nessa amarração", as vivas e a fatia da população.
  - Um nó sem vivas e com um filho só, em sequência, vira a barra **"⋯ 3 amarrações em linha · 389 gerações"**. Clique para abrir.
  - Por padrão aparecem só os nós com descendentes vivos. **Mostrar extintos** mostra o resto.
  - **Varredura:** quando um nó passa de 90% da população, aparece o aviso amarelo de risco de clone.
- **Detalhe do nó** (clique num nó): vivas, pico, gerações, abertura e fechamento, nascimentos, vivas abaixo; **o que inventou** em relação ao nó-pai (verde ganhou, vermelho perdeu); **deriva** (peso, L/k/b e longevidade: fundador do nó → média das vivas); **herança** (caminho até o fundador, clicável).
- **Destacar na arena:** apaga as outras células e mostra só as do nó escolhido. **Seguir uma célula** abre uma célula do nó no Indivíduo.
- **Sensibilidade da árvore (1, 2, 3):** quantas ligações diferentes abrem um nó novo. Vale para os próximos nascimentos.
- O Resumo troca "grupos genéticos" por **nós vivos** e **nó dominante**.
- **O que muda para você:** a simulação é a mesma.

## Medição
Só interface e leitura do motor: a simulação e o hash são os mesmos. Os testes do motor passam, e o `app.js` passa no `node --check`. A aba foi testada com dados de exemplo: árvore, corrente recolhida, varredura e extintos. A árvore e a deriva só são calculadas com a aba Genética aberta, a cada 1,5 s, com no máximo 400 células por nó.

## Como testar
1. Rode uma sessão e abra **Células › Genética › Linhagens**.
2. Clique num nó e confira o detalhe; clique nos códigos do caminho para subir na árvore.
3. **Destacar na arena** e veja só as células do nó.
4. Deixe rodar bastante: as correntes de amarrações viram a barra "em linha".

## Ficou de fora
- Família e herança no Indivíduo (V10.0.2); ver a rede do fundador de um nó já morto.
- Gráfico de rio (V10.0.3) e árvore no gravador (V10.0.4).
