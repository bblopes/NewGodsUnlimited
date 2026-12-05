# V11.0.1 — População inicial numa lista só e Inserir contínuo

**Data:** 05/12/2026 · **Versão maior:** V11 — Revamp da navegação · **Categoria:** 🖥️ Interface

## Pedido
- População inicial recolhível, embutidos e salvos numa lista só, com apagar e arquivar (e um jeito de reativar).
- "Inserir célula" vira "Inserir", com Célula ou Fitoplâncton.
- Inserção sem limite: o modo continua ligado e cada clique insere mais um.

## Entregue
- **Execução › Condições iniciais › População inicial:** um bloco que abre e fecha, com o indivíduo escolhido no cabeçalho.
  - Lista única (marcada "embutido" ou "salvo") e **busca** por nome.
  - **Arquivar** tira da lista; **Mostrar arquivados** abre os arquivados, com **Reativar** e, para os salvos, **Apagar** (pede confirmação).
  - Não dá para arquivar o indivíduo selecionado. O arquivo fica guardado no computador e vale nas próximas aberturas.
- **Inserir:** escolha **Célula** ou **Fitoplâncton** e clique em **Inserir no mapa**.
  - Cada clique insere um; um contador mostra quantos já entraram.
  - Sai com **Esc**, **clique direito** ou o botão **Sair**.
  - Fito entra um por clique, com colônia própria.
- **O que muda para você:** a simulação só muda quando você insere um fito (ele usa o gerador da run, como um fito que nasce sozinho).

## Medição
Sem inserir fito, o motor faz exatamente o mesmo de antes: hash igual ao da V11.0.0. Inserir fito é uma ação sua e muda a run de propósito.

## Como testar
1. Em **Execução**, abra a População inicial, busque um nome, arquive e depois reative pelo **Mostrar arquivados**.
2. Em **Inserir**, escolha Célula, clique em **Inserir no mapa** e clique várias vezes na arena. Repita com Fitoplâncton.
3. Saia com Esc ou clique direito.

## Ficou de fora
- Fito em corpo ou em quantidade (vem com a Placa de Petri).
