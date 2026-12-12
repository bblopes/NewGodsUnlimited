# V13.0.1 — Escolher as partes dentro do preset geral

**Data:** 12/12/2026 · **Versão maior:** V13 — Placa de Petri · **Categoria:** 🖥️ Interface

## Pedido
- No preset geral de Células, escolher ali mesmo qual preset de Reprodução (e das outras partes) está em uso, sem trocar de tela, e salvar o geral com essa escolha.

## Entregue
- Cada linha de um preset geral (Células, Fito e biomassa, Mundo) e do global (Simulação) virou um seletor: clicar no nome abre a mesma lista da seção, com busca, filtros e "detalhes ›". Escolher carrega o preset daquela parte na hora.
- A linha mostra **trocado** quando a parte difere do que o geral salvo aponta; o ● alterado aparece no geral, e o botão Salvar do geral grava a escolha.
- A seta no fim da linha continua abrindo a seção, para mexer nos valores.
- **O que muda para você:** dá para montar um geral inteiro no menu da Biologia (ou do Mundo) sem entrar em cada seção.

## Medição
Só `presets.js` e o CSS mudaram; o motor é o mesmo da V13.0.0. Testado no Chrome com o motor real: trocar Decisões caras para o Padrão de fábrica mostra "trocado" e ● alterado no geral; voltar para "Teste B" limpa os dois; sem erro de JavaScript.

**Resultado honesto:** entrega pequena de tela; o motor não mudou.

## Como testar
1. **Biologia** (menu) › Preset geral de células.
2. Clique no nome ao lado de Reprodução e escolha outro preset.
3. Veja "trocado" na linha e ● alterado no geral; clique no disquete para salvar o geral.

## Ficou de fora
- Os campos novos do desenho de presets seguem para as próximas versões.
