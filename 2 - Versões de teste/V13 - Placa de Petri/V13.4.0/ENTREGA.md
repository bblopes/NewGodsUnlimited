# V13.4.0 — Baterias da Placa de Petri

**Data:** 12/12/2026 · **Versão maior:** V13 — Placa de Petri · **Categoria:** ✨ Funcionalidade

## Pedido
- A bateria de teste é um preset de execução da Placa: abrir em Presets › Placa de Petri, navegar, carregar e criar variações.
- Cada experimento tem um ponto de conclusão e um botão **Encerrar experimento**, que grava o log de execução para o Claude avaliar.
- Ajustes do mock aprovado: a bateria carrega pausada e não muda enquanto roda (só navegar e mudar a velocidade); fatores só mudam antes de rodar; baterias do Claude e do usuário separadas; a do Claude só muda via "Salvar como variação", que tira a etiqueta Claude; id de banco de dados (BAT-0001, BAT-0002…) independente do nome e sequencial entre os dois autores; selecionar e apagar; pergunta e previsão sempre presentes nas do usuário (vazias não aparecem na lista); mudou, tem que salvar para rodar.

## Entregue
- **Baterias** (botão com o nome da bateria no topo da Placa): lista com filtro Todas / Do Claude / Minhas, busca por id, nome ou tese, detalhe com pergunta, previsão, fatores, réplicas, célula e execuções. Rodapé: Apagar (pede confirmação), Criar variação, Carregar (pausada) e Nova bateria.
- **Id fixo** `BAT-0001`… para cada bateria, de quem quer que seja. Um id apagado nunca volta.
- **Etiquetas** `do Claude` e `minha`. Bateria do Claude é só leitura; **Salvar como variação** cria uma cópia sua com id novo, que lembra de qual veio (`variação de BAT-0001`).
- **Aba Experimento** reorganizada em Bateria (nome, tese, pergunta, previsão, ponto de conclusão, intervalo das amostras, Salvar), Placas (modo, fatores, réplicas, seed, célula, células fundadoras, fitos) e Execuções desta bateria.
- **Fluxo:** carregar monta pausada → **Rodar** trava a bateria (selo "rodando · travada") → no ponto de conclusão as placas pausam sozinhas e aparece **Encerrar experimento** → encerrar pede uma nota opcional, grava o log e mostra o RESUMO.md na tela. Depois: Ver log ou Recomeçar.
- **Mudou e quer rodar:** o botão vira "Salvar para rodar" (ou "Salvar como variação", se for do Claude). Ao salvar, as placas montam de novo, pausadas.
- **Células fundadoras** por placa na tela (1 a 500).
- **Log:** agora com `bateria_id`, `origem` e a sua nota no manifesto; eventos de carregar, rodar, pausar, velocidade, conclusão e encerrar.
- **Pastas:** `4 - Dados/Laboratorio/Baterias/` e `4 - Dados/Laboratorio/Execucoes/`.
- Correção de quebra: uma mudança de estado logo depois de outra (como pausar) às vezes não aparecia na tela até a próxima.

## Medição
- Testes: motor 166 passam (17 do laboratório); interface 16 passam, 3 novos (ids sobem e variação ganha id novo; bateria do Claude não é sobrescrita e id apagado não volta; carrega pausada, para no ponto de conclusão, trava e grava o log).
- **Teste de ponta a ponta no app de verdade** (Linux, sem tela, pelo WebDriver): abrir BAT-0001 do Claude, carregar (tick 0, pausada), Rodar (travou), parou sozinha no tick 3.000, Encerrar com nota, log gravado; variação virou BAT-0002 "minha"; mudar a pergunta pediu "Salvar para rodar"; apagar a BAT-0002 e criar uma nova deu BAT-0003.
- **O .exe e o `ngu-placa` deram o mesmo hash** nas 3 placas da bateria (3.000 ticks): `3b049a1a56ad3788`, `fa9aeb3f9742d934`, `b050cf871bd61da6`.
- Hash do Sandbox: não muda (nada da simulação mudou nesta versão).

## Como testar
1. Abra a Placa de Petri: a janela de Baterias abre sozinha. Clique em **Nova bateria**, escolha Combinação de fatores, dê um nome e clique **Salvar para rodar**: ela vira `BAT-0001`, minha, pausada.
2. Clique **Rodar**. Tente mexer em Biologia ou nos fatores: está travado; a velocidade muda.
3. Ligue um ponto de conclusão numa bateria nova (por exemplo 20.000), salve, rode na velocidade Máx e veja as placas pausarem sozinhas. Clique **Encerrar experimento**, escreva uma nota e veja o log.
4. Abra Baterias, escolha uma, **Criar variação**: ela ganha o próximo id. Apague-a e crie outra: o id não se repete.
5. As baterias do Claude chegam na V13.4.1, direto na pasta `4 - Dados/Laboratorio/Baterias/`.

## Ficou de fora
- As baterias do Claude (Bateria 0 e H4) reescritas com id, etiqueta e estado da tela, e a recalibração da placa (V13.4.1).
- Duplicar sem virar variação (a variação já cobre).
- Gravar o log aos poucos durante a execução (hoje sai inteiro ao encerrar).
- "Claude no controle" com o .exe aberto (V13.5.0).
