# V13.5.0 — Claude no controle

**Data:** 13/12/2026 · **Versão maior:** V13 — Placa de Petri · **Categoria:** ✨ Funcionalidade

## Pedido
- O Claude orquestra os experimentos no próprio .exe que você está vendo, de forma controlada, com um indicador visível de "Claude no controle", sem tirar a tela de você.
- Um botão **Assumir** para pegar o controle de volta a qualquer momento.
- Mock aprovado em 13/12 (pedido, faixa, narração, campos acendendo, travas, Assumir, conclusão e fila).

## Entregue
- **Fila do Claude:** eu gravo roteiros em `4 - Dados\Laboratorio\Fila`. O programa olha a pasta a cada segundo e não abre nenhuma porta de rede.
- **Pedido de permissão:** cada roteiro chega como um card com os passos. Nada roda antes de **Permitir**. Há a opção "não perguntar de novo até fechar o programa".
- **Faixa "Claude no controle"** no topo, com borda roxa na placa e o passo atual. Os campos que eu confiro acendem em roxo, e um painel embaixo à esquerda narra os passos e as minhas falas.
- **O mouse continua seu:** zoom, arrastar, abas e Demografia ficam livres. Rodar, Encerrar, velocidade, trocar de modo e os campos ficam comigo; quem clica neles vê o aviso de Assumir.
- **Assumir (ou Esc):** pausa na hora e eu paro no passo em que estava. Depois você pode **Devolver ao Claude**, que continua de onde parou e volta a rodar, ou **Cancelar o roteiro**.
- **Log:** o log da bateria ganha os eventos `claude_roteiro`, `assumiu`, `devolveu`, `cancelou` e `claude_fim`. Quando eu encerro, ele fica marcado como encerrado pelo Claude.
- **Vários .exe abertos:** só um pega cada roteiro (uma trava em `Fila\estado\`). O estado de cada roteiro (rodando, assumido, feito, cancelado, erro) fica em `Fila\estado\<id>.json`, que eu leio para acompanhar.
- **Chip "Claude"** na barra da Placa: abre a fila com o que está rodando, o que espera e o que já passou. Dá para tirar um roteiro ou pausar a fila.
- O formato do roteiro está em `3 - Documentos/Documentação/ROTEIROS_DO_CLAUDE.md`.

**O que muda para você:** nada, enquanto a pasta `Fila` estiver vazia. O motor não mudou.

## Medição
- O motor e as regras não mudaram: o hash da simulação é o mesmo da main. O único acréscimo na Placa é anotar eventos no log.
- Testes novos da interface (Rust): leitura da fila em ordem, roteiros quebrados ignorados com motivo, trava entre dois .exe e gravação do estado.
- Na tela, testei com um simulador do app no Chrome um roteiro de 7 passos: carregar, conferir, velocidade Máx, rodar, falar no tick 5 mil, esperar a conclusão e encerrar. Nesse teste:
  - clicar em Rodar durante o roteiro não fez nada além de mostrar o aviso;
  - o Esc pausou na hora;
  - Devolver voltou a rodar;
  - o log ficou com `carregar, claude_roteiro, rodar, pausar, assumiu, devolveu, rodar, conclusao, encerrar (por claude), claude_fim`.
- **Resultado honesto:** testei no simulador do app, não no .exe com uma bateria de verdade. A primeira rodada real é a sua, com o roteiro que deixei na pasta.

## Como testar
1. Abra a Placa de Petri. Na pasta `4 - Dados\Laboratorio\Fila` já há um roteiro meu, e o card pede permissão em até 1 segundo.
2. Clique **Permitir** e acompanhe a faixa roxa, os campos acendendo e o painel de narração.
3. Durante a execução, tente clicar em Rodar ou num campo para ver o aviso. Aperte **Esc** para assumir e depois **Devolver ao Claude**.
4. No fim, a faixa fica verde com o caminho do log. O chip **Claude** no topo mostra a fila.

## Ficou de fora
- Eu escrever falas ao vivo depende de eu estar com o seu PC conectado numa conversa. O roteiro já traz as falas dos marcos.
- Mudar regras ou criar baterias pelo roteiro. Por enquanto ele só carrega baterias que já existem em Presets › Placa de Petri.
- Rodar sem tela no Linux (V13.5.1, outra thread).
