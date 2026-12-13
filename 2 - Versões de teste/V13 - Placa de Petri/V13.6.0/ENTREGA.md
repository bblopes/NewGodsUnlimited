# V13.6.0 — Sol que anda e Estações no relógio do mundo

**Data:** 12/12/2026 · **Versão maior:** V13 — Placa de Petri · **Categoria:** ✨ Funcionalidade

## Pedido
- Grande resolução 4 ("o mundo não dá valor à informação"): começar por **A, o sol que anda**, e **B, as Estações**, juntas.
- As Estações já existiam na aba Pressão: levar para a **tela de Execução**, como algo do próprio mundo, e deixar a Placa de Petri usar o mesmo controle.
- Redesenhar a aba Pressão por causa disso.
- Deriva contínua. Estação curta, com 2 a 3 estações por vida de célula.
- Uma **seção de estatística**, que abre e fecha, comparando o período das Estações com a vida das células.

## Entregue
- **Execução › Ciclos do mundo** (nova seção):
  - **Estações**: ligar, média, amplitude, período e a onda com o ponto de agora. São os mesmos campos de antes, então saves, presets e baterias antigas abrem iguais.
  - **Sol que anda**: velocidade (em casas da malha por 1.000 ticks; uma casa tem 40 unidades) e direção (0 = leste, 90 = sul). A luz pintada desliza e dá a volta pelas bordas. O fito, o sensor Lz/Lzx/Lzy e o desenho da camada de sol leem a mesma luz deslocada.
  - **Estatística: estações × vida das células** (fechada por padrão). Mostra o período, a duração de uma estação (meio ano), a idade média ao morrer (todas as causas e só de velhice), a vida pelo gene das vivas, a idade da mãe ao dividir e na 1ª divisão. Em destaque, **estações por vida**, **por vida do gene** e **por geração**: verde de 2 a 3, amarelo perto disso, vermelho longe. Tem um gráfico ao longo da run e o botão **Usar**, que coloca o período que daria 2,5 estações por vida.
- **Aba Pressão** fica só com os **Cortes brutos**, a regra de estabilidade, o freio e o histórico, mais um link para Ciclos do mundo. Estações e Cortes agora **convivem**: durante um corte o sol fica desligado, e quando ele religa a onda continua de onde estava.
- **Placa de Petri** (Mundo › Sol e catálogo de fatores):
  - **Mancha de sol**: um raio em unidades. 0 é luz na placa toda, como antes. Com raio, só um círculo no centro recebe sol, com borda suave. A deriva leva a mancha pela placa, e a tela mostra ela andando.
  - Deriva (velocidade e direção) também na placa, e as três viram fatores de bateria.
  - Demografia ganha **Estações por vida** (com a faixa de 2 a 3) e **As células seguem o sol?** (luz onde as células estão ÷ luz média da placa; 1 = ao acaso).
  - Os indicadores da bateria passam a ter `idade_ao_morrer`, `idade_ao_dividir`, `vida_do_gene`, `estacoes_por_vida`, `luz_nas_celulas` e `luz_da_placa`.
- **O que muda para você:** as Estações saíram da aba Pressão e foram para Execução. O resto continua onde estava.

## Medição
- **Hash: não muda com a deriva desligada e sem mancha** (o padrão). Mesma seed, main × branch, compilados aqui na nuvem:

  | Cenário | main | branch | Igual |
  |---|---|---|---|
  | Placa 300, regras padrão, 4.000 ticks | `d319a33950e6770e` | `d319a33950e6770e` | sim |
  | Placa 300, Estações de 2.400 ticks, 4.000 ticks | `313173b91d35ec8d` | `313173b91d35ec8d` | sim |
  | Sandbox, 300 células, 600 ticks | `f67b9f55ca83c566` | `f67b9f55ca83c566` | sim |

- Testes do motor: 171 passam (5 novos: deriva desligada, deriva com volta na arena, luz e tabela do fito seguindo o deslocamento, tick aplicando a deriva e contando as idades, mancha de sol na placa).
- **Resultado honesto:** com a deriva ligada, o hash muda de propósito, porque a comida nasce em outro lugar. O custo é um desvio de casa a mais em cada leitura de luz, e só com a deriva ligada. A comparação de desempenho main × branch do CI mede o caso padrão. Ainda não medi se as células passam a seguir o sol: essa é a Bateria H3.

## Como testar
1. Execução › Ciclos do mundo: ligue as Estações com período 2.400 e aplique. Abra "Estatística: estações × vida das células" e veja as razões. Se estiverem fora da faixa, clique **Usar** e aplique.
2. Ligue a camada Sol (Camadas), ponha Sol que anda em 5 casas/1k ticks e aplique: a luz desliza pelo mapa e o fito vai atrás.
3. Pressão: ligue os Cortes brutos junto com as Estações. No corte o sol apaga, e ao religar a onda segue.
4. Placa de Petri › Mundo › Sol: mancha de 100 e deriva de 5. A mancha amarela anda pela placa, e a Demografia mostra "As células seguem o sol?".

## Ficou de fora
- A **Bateria H3** (deriva {parada, lenta, rápida} × Estações {sem, com} × 5 sementes) e o teste de cegueira, na thread do laboratório.
- Uma coluna de estações por vida no log da bateria (os números já vão nas amostras).
- Suavizar a malha de luz da placa: a mancha tem a resolução da malha (40 unidades), então numa placa de 300 ela é desenhada em umas 7 × 7 casas.
