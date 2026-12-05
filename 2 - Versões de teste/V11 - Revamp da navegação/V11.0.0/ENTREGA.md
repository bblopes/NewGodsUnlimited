# V11.0.0 — Sandbox, Viveiro e desenho no cabeçalho

**Data:** 05/12/2026 · **Versão maior:** V11 — Revamp da navegação · **Categoria:** 🖥️ Interface

## Pedido
- Modo "Sessão" passa a se chamar **Sandbox**; ao lado, **Placa de Petri** e **Viveiro** (o laboratório).
- Execução headless (desligar o desenho) disponível no cabeçalho, ao lado de Pausar, só desligando o desenho.
- Botão "voltar" do mouse volta um nível na barra lateral.
- Primeira entrega da V11, seguindo o protótipo navegável aprovado em 05/12.

## Entregue
- **Topo:** a troca de modo agora é **Sandbox · Placa de Petri · Viveiro**. A Placa de Petri ainda avisa que chega na V11.1.0; o Viveiro é o antigo Laboratório.
- **Botão "Desenho ligado / desligado"** no cabeçalho, ao lado de Pausar: um clique desliga o desenho da arena (headless), sem caixa de confirmação; outro clique (ou o botão do painel headless) liga de novo.
- **A aba Sessão virou "Execução"** (o modo é que se chama Sandbox). O botão antigo de headless saiu da aba.
- **Botão voltar do mouse** (o lateral que volta no navegador): fecha uma janela ou gaveta aberta; senão, volta para a aba anterior. Quando as abas em cards chegarem (V11.0.2), ele volta um nível dentro da aba.
- **O que muda para você:** só a interface. Runs, presets e saves são os mesmos.

## Medição
Só interface: o motor não mudou, então a simulação e o hash são os mesmos da V10.1.0.

## Como testar
1. Abra o .exe: o topo mostra Sandbox, Placa de Petri e Viveiro.
2. Clique em **Desenho ligado**: a arena some e aparece o painel headless; clique de novo para voltar.
3. Troque de aba algumas vezes e aperte o botão lateral "voltar" do mouse: volta para a aba anterior.

## Ficou de fora
- Placa de Petri funcionando (V11.1.0).
- Abas em cards, Seres vivos e Demografia nova (V11.0.1 a V11.0.4).
