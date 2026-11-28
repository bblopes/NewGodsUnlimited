# Pendências e roadmap

Levantamento de 21/11/2026 de tudo que os documentos marcam como pendente,
conferido contra o código. Agrupado por tema, na ordem de dependência sugerida.

## V6 — Fitoplâncton e biomassa (planejada, 28/11/2026; revisão 2)

O fito ganha energia própria, gerada pela luz, e um genoma pequeno com três
canais de gasto: estoque e reprodução, membrana e coesão. Colônias nascem de
um fito e seus filhos ligados, e não se fundem. Toda colônia tem membrana, e
a grossura é a energia investida dividida pela borda. As células gastam
energia para perfurar, com custo calibrado pelo ROI da run 847291530. Fito
morto vira biomassa presa. Visão, calibração, cronograma e perguntas em
[PROPOSTA_V6_FITOPLANCTON_E_BIOMASSA.md](../Propostas/PROPOSTA_V6_FITOPLANCTON_E_BIOMASSA.md).
Simulador da mecânica em `Propostas/poc/SIM_V6_COLONIAS.html`. A V7 não
está decidida.

**Backlog sem data (28/11/2026): dinâmicas de sobrevivência.** Velocidade da
célula pela curva A (`8/r^1,5`), custo do motor pela velocidade aplicada,
arrasto e atrito da corrente pelo tamanho, colisão por massa, gradiente de
PF pelo diâmetro. Saiu da V6 por decisão do Bruno.

## V5 — funções novas (encerrada na V5.1.3)

O plano da V5, em paralelo com a otimização da V4, está em
[V5_FUNCOES_NOVAS.md](V5_FUNCOES_NOVAS.md), com o cronograma proposto. Ele
inclui: Behavior Spotter, sensor de idade e indivíduo Baseline, abas Física e
Mapa, tema claro, presets de mapa, sol contínuo com pincel, biomassa,
genealogia e linhagens, e o pacote genoma. Cada item tem a sua proposta em
`Propostas/`.

**Feature futura (28/11/2026): visão limitada pela luz.** A luz do lugar
limita o alcance da visão da célula. Deve ser simples (proposta inicial em
`PROPOSTA_SOL_E_LUZ.md`, seção da visão). Não entra agora.

Itens desta lista que entraram na V5: luz contínua, curva luz → visão,
genealogia real, mutação adaptativa, longevidade no
genoma, canais químicos fora da fiação, aba Física, presets de mapa.

## Ordem sugerida

1. ~~Reorganização das pastas e fluxo de versões~~ (feito em 21/11/2026)
2. **V2 — Revamp da interface**: fechada em 21/11/2026 na V2.0.3; salvar/carregar runs, presets e Laboratório ficam para uma retomada da V2
3. **V3 — Otimização** (fechada em 21/11/2026 na V3.0.4, aprovada como versão oficial): estudo de desempenho e paralelização (ver `Relatórios/AVALIACAO_DE_DESEMPENHO.md`). Diagnóstico de 21/11/2026: o
   feromônio de alimento (PF) consome 88% do tick com ~5.000 fitoplânctons.
   Roteiro: V3.0.0 PF pré-calculado · V3.0.1 assinatura PG em cache ·
   V3.0.2 grades planas · V3.0.3 paralelismo (rayon) · V3.0.4 interações em
   duas fases, se necessário.
   Sugestão de 21/11/2026 a incluir: não calcular sensores que nenhuma
   ligação ativa lê (visão e químicos por célula). Exige decidir o que a
   interface mostra nesses sensores, já que hoje eles são exibidos e salvos.
4. ~~Publicar visão + PF na versão oficial~~ (está na V3.0.4, conferido em 22/11/2026)
5. Livro-caixa de energia e marcos na Demografia
6. Calibração de custos com campanhas
7. Luz contínua → temperatura → correntes

## 0. Interface

- **Bug: clique desalinhado em X** (relatado na V2.0.3, 21/11/2026): numa instância recém-aberta o clique acerta a célula; depois de um tempo rodando, o eixo Y continua certo, mas o X desvia (é preciso clicar mais à direita para pegar uma célula à esquerda). Causa provável, vista no código: o canvas da arena só recalcula o tamanho quando a janela do Windows muda (`resize` em `app.js`). Quando a área da arena muda de largura sem a janela mudar (painel lateral arrastado, recolhido ou alargado pelo conteúdo, tela cheia da Demografia), o desenho fica esticado na horizontal, mas o mouse é lido pelo tamanho real. Correção: observar o próprio canvas (`ResizeObserver`) e recalcular sempre. Entra como fix na próxima versão.
- ~~**Rede neural ao vivo: deixar claro o que está ligado**~~ (feito na V3.0.4) (pedido de 21/11/2026): os nós inativos já aparecem em cinza, mas falta mostrar as ligações que existem no genoma e não funcionam (registro desligado, ilegal ou apontando para nó desligado), e destacar os sensores que nenhuma ligação lê.
- **Melhorar a apresentação das informações da célula** (pedido de 21/11/2026): a forma como Células › Indivíduo descreve a célula e o código genético ainda não está boa; revisitar numa próxima ocasião.
- **Aba Física** (pedido de 21/11/2026, a avaliar): ao lado de Biologia e Ambiente, com sol e intensidade do sol. Conversa com a luz contínua do item 2.
- **Nova interface** em Tauri + React, com o motor intocado. Ver [NOVA_INTERFACE.md](NOVA_INTERFACE.md).
- Reorganizar a aba Células / indivíduo em grupos recolhíveis (adiado do backlog; já previsto na nova interface).

## 1. Pronto, fora da versão oficial

- ~~**Visão genérica + quimiorrecepção PF**~~: o commit `516e938` está na `main`, que gerou a V3.0.4 oficial. Publicado.

## 2. Ambiente: luz → temperatura → correntes

- Máscara solar de intensidade contínua (hoje é 0 ou 1), interpolando reprodução e bônus de vida do fitoplâncton.
- Curva que liga luz ao raio efetivo de visão.
- PF com persistência, difusão, decaimento e transporte pela corrente.
- Temperatura, custo térmico, correntes e sol vivo: ver "Ideias guardadas".

## 3. Telemetria e análise

- **Livro-caixa de energia** por tick (saídas, transferências, entradas), com balanço que fecha. Pré-requisito para recalibrar custos.
- Gastos de energia na Demografia.
- **Marcos de mudança de configuração** nos gráficos e linha em degraus do mínimo de reprodução. Ver [proposta](../Propostas/PROPOSTA_TELEMETRIA_DEMOGRAFICA.md).
- Genealogia real (`parent_id` / `root_lineage_id`).
- Evolução temporal dos grupos genéticos no pós-morte da sessão.
- Telemetria química: massa total, emissoras, custo agregado.

## 4. Calibração (depende do livro-caixa)

- Campanhas comparando alcance 240 migrado com descendentes mutados.
- Recalibrar custo-base do sensor e escolher a curva de produção.
- Avaliar um gene de alcance para a percepção química.

## 5. Genética

- **Canais químicos sobrepostos à fiação** (achado de 21/11/2026): os 9 bits que escolhem P1/P2/P3 ficam dentro do registro de fiação #63 (bits 1207–1215). Decidir se separa numa região própria, o que exigiria migrar genomas e saves.
- ~~Atualizar `DOCUMENTACAO_ANALISE_GENETICA.md`~~ (feito em 22/11/2026).
- **Mutação adaptativa**: três coeficientes hereditários. Decisão em aberto: faixa 0,25×–3,36× ou teto 4×. Ver [proposta](../Propostas/PROPOSTA_MUTACAO_ADAPTATIVA.md).
- Decidir se a longevidade entra no `Genome` (hoje não afeta cor, PG nem similaridade).

## 6. Laboratório

- Matriz seed × ambiente.
- Ler `.ecosrun` para campanhas derivadas (reexecutar eventos, variações controladas).
- Val 2.0 no Laboratório.

## 7. Desempenho

- Separar no perfil as consultas de `World::update_sensors()` e otimizar (33,6% no cenário de estresse).

## 8. Interação celular

- Telemetria de predação (tentativas, energia, mortes por engolfamento, distribuição de raios).
- Sensores direcionais de outras células, se ainda fizerem sentido com a visão genérica.

## Ideias guardadas (decisão de 22/11/2026: não fazer agora)

- **Temperatura** (tirada da V5 em 22/11/2026, 1h44). Entra num pacote só:
  - temperatura como **função direta da luz** do momento, sem acúmulo de
    calor;
  - **custo térmico** para as células, de preferência com um gene de
    temperatura preferida por linhagem, para criar nichos;
  - **temperatura mexendo nas correntes**;
  - **sol vivo:** focos de luz que se movem, crescem e diminuem com o tempo.
- **Reprodução sexuada:** estudo futuro, depois da reprodução de última hora
  da V5.
- **Behavior Spotter:** outros detectores, salvar o momento e replay (depende
  do Laboratório dentro do app).

## Sem plano por enquanto

Genoma de tamanho variável e criação de neurônios, obstáculos, convecção física,
evolução de potência e alcance dos receptores químicos.

## Documentos desatualizados

Corrigidos em 22/11/2026, conferidos contra o código da `main`:

- ~~`Propostas/PROPOSTA_INTERACAO_CELULAR_E_COMBATE.md`~~: ganhou a seção "Como ficou no código", com fagocitose, `Fx`/`Fy` e os números reais.
- ~~`Documentação/DOCUMENTACAO_ANALISE_GENETICA.md`~~: genoma atual (56 slots, 1.251 bits).
- ~~`Propostas/PROPOSTA_MUTACAO_ADAPTATIVA.md`~~: tamanho atual do genoma e posição dos reguladores.
- ~~`BACKLOG.md`, `LUZ_SOLAR_E_FITOPLANCTON.md`, `PG_E_CANAL_DE_ALIMENTO.md`~~: visão + PF constam como publicados.

Regra: sempre que um documento divergir do código, ele é corrigido na mesma sessão em que a divergência for encontrada.
