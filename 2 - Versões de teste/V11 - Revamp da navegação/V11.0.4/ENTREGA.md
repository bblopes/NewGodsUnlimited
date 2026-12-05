# V11.0.4 — Demografia em componentes

**Data:** 05/12/2026 · **Versão maior:** V11 — Revamp da navegação · **Categoria:** 🖥️ Interface

## Pedido
- Demografia como painel de componentes: preset da visão, mudar a ordem, componente combinado com a linha de marcação cruzando todos os gráficos, adicionar e remover (todas as estatísticas continuam existindo).
- Ver os valores dos gráficos; altura ajustável por uma alça embaixo (só no modo de edição, sem tamanhos prontos).
- Botão global **Editar**: ≡ para arrastar, seleção múltipla, Combinar e Deletar numa barra grudada no topo; com seleção ativa não arrasta.
- **+ Adicionar componente**: um "+" entre os componentes, modal com a estatística e o jeito de mostrar.
- Coleta da demografia em drop-down; mais controle sobre a janela do gráfico.

## Entregue
- **Todas as estatísticas de hoje** continuam no painel, na mesma ordem (visão "Completa (todas)").
- **Valores no mouse:** passar o mouse num gráfico mostra uma linha vertical em **todos** os gráficos de linha e troca o número do cabeçalho de cada um pelo tick e pelos valores daquele ponto.
- **Editar:** cada componente ganha ≡ (arrastar para trocar de posição) e uma caixa de seleção. A barra no topo mostra **Combinar**, **Separar** (combinado selecionado), **Deletar** e **Limpar seleção**. A **alça** embaixo de cada componente muda a altura.
- **Combinado:** os gráficos ficam empilhados no mesmo componente, com o mesmo eixo de tempo; as marcações e a linha do mouse cruzam todos.
- **+ Adicionar componente:** "+ adicionar aqui" entre os componentes abre o modal com a lista de estatísticas (diz quais já estão no painel) e, para as de linha, **Linha** ou **Área**.
- **Visões salvas:** "Salvar visão" guarda ordem, alturas e combinados com um nome; o drop-down troca entre elas. Fica guardado no computador.
- **Coleta** e **Janela** em drop-downs; janela **Personalizada** com a linha do tempo da run inteira: arraste a janela pelo meio ou pelas bordas; **Acompanhar o fim** faz a janela andar com a run.
- **Tela cheia** (Expandir) usa o mesmo painel e a mesma barra.
- **O que muda para você:** só a interface. A telemetria gravada é a mesma.

## Medição
Só interface: hash igual ao da V11.0.3.

## Como testar
1. Abra **Demografia** e passe o mouse num gráfico: os valores aparecem no cabeçalho de cada gráfico.
2. Clique **Editar**, arraste um ≡ para outra posição, marque dois gráficos e clique **Combinar**; arraste a alça de baixo para mudar a altura.
3. Clique **+ Adicionar componente**, escolha um "+", uma estatística e Linha ou Área.
4. Em **Janela do gráfico**, escolha Personalizada e arraste a janela na linha do tempo.
5. Salve a visão com um nome e troque pelo drop-down.

## Ficou de fora
- Histogramas novos (idade por célula, tamanho das colônias) e "+ Marcação" com comentário direto na demografia.
