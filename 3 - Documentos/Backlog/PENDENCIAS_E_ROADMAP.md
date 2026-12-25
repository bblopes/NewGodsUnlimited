# Pendências e roadmap

Levantamento de 21/11/2026 de tudo que os documentos marcam como pendente,
conferido contra o código. Agrupado por tema, na ordem de dependência sugerida.

## V14 — Duas espécies (25/12/2026)

- ✅ V14.0.0 ✨: duas espécies, vegetariano e canibal, com dieta travada no genoma e o feromônio do canibal (PC). Próximas: calibrar a escala de energia (thread própria), reconhecimento mais fino entre canibais (hoje, com mais peso, eles param de caçar) e, mais adiante, fisionomia do corpo. A marca no corpo foi descartada em favor do feromônio.
- ✅ V14.1.0 ✨: população inicial só com Baseline vegetal e Baseline carnívoro; o vegetal não tem Fagocitar e o carnívoro não tem Queimar membrana; borda da espécie para dentro, selo e contagem; o programa abre com as duas. Próximas: 🧪 baterias só de equilíbrio populacional (pedido do Lopes, 25/12); 🖥️ Biologia, linhagens e genética separadas por espécie; ✨ transformar célula salva em Vegetal ou Carnívoro.

## V13 — Placa de Petri (12/12/2026)

- ✅ V13.0.0 🖥️: presets em cascata (Simulação › Células, Fito e biomassa, Mundo › locais) na `Biblioteca de presets`, abertura só no global, Biologia em grupos recolhíveis.
- ✅ V13.1.0 ✨: Placa de Petri: placas de 300 × 300 (limite `arena` no mapa), modos Manual, Todas iguais e Combinação de fatores, Demografia média ou por placa.
- V13.2.0 ✨: sensor de claridade do sol (Lz, Lzx, Lzy nos slots 28–30); o cérebro vai a 62 slots e sobram 2 dos 64 endereços do genoma.
- ✅ V13.2.1 🖥️: escolher o preset de cada parte direto no preset geral e no global.
- ✅ V13.3.0 ✨: Inserir em Seres vivos (célula e fito), fito indivíduo com vida projetada × vivida, população inicial padrão, preset global só no topo, Baseline/Ideal renomeados.
- ✅ V13.3.1 🧰: laboratório sem tela: Placa na biblioteca, arquivo de bateria, indicadores por placa, log de execução e `ngu-placa`. Próximas do laboratório: V13.4.0 ✨ baterias em Presets › Placa de Petri com Encerrar experimento; V13.5.0 ✨ Claude no controle com o .exe aberto; V13.5.1 🧰 rodar sem tela no Linux, acionável pelo celular.
- ✅ V13.3.2 🐛: mesmo resultado em qualquer máquina (funções do `libm`; hash muda uma vez), pânico da membrana grande na Placa, várias células fundadoras.
- ✅ V13.4.0 ✨: baterias da Placa de Petri (id BAT-0001, do Claude × minha, variação, apagar, carrega pausada, trava ao rodar, ponto de conclusão, Encerrar experimento com log). Próximas: V13.4.2 🧪 baterias do Claude e recalibração da placa; V13.5.0 ✨ Claude no controle.
- ✅ V13.4.1 ✨: zoom e arrastar na Placa de Petri (roda do mouse, duplo clique enquadra a placa, Encaixar). Teste de cegueira (copiar a população, cortar os sensores de uma cópia e comparar quanto cada uma come) entra junto com clonar e lesionar.
- ✅ V13.4.2 ✨: placa de tamanho ajustável (lado por bateria, pré-aquecimento, fito espalhado). Achado: na placa de 300 o fito sustenta ~0,5 fito por 1.000 u² com sol de 9% e a população morre. Próximo: veredito da BAT-0001 (placas de 1.500) e H4 reescrita.
- ✅ V13.6.0 ✨ (grande resolução 4, A + B): sol que anda (deriva da malha de luz; mancha de sol móvel na placa) e Estações movidas para Execução › Ciclos do mundo, com estatística de estações × vida das células; Estações e Cortes brutos convivem. V13.5.0 e V13.5.1 seguem reservadas para o laboratório. Próximo: Bateria H3 e teste de cegueira.
- V13.6.2 🖥️: sol em modos (estático ou dinâmico) e modificadores (Estações por cima), gráfico da onda sempre visível no Sandbox e na Placa; Estações passam a morar no preset do sol.
- V13.6.0 ✨ (grande resolução 4, A + B): sol que anda (deriva da malha de luz; mancha de sol móvel na placa) e Estações movidas para Execução › Ciclos do mundo, com estatística de estações × vida das células; Estações e Cortes brutos convivem. V13.5.0 e V13.5.1 seguem reservadas para o laboratório. Próximo: Bateria H3 e teste de cegueira.
- ✅ V13.5.0 ✨: Claude no controle com o .exe aberto: roteiros em `4 - Dados/Laboratorio/Fila`, pedido de permissão, faixa "Claude no controle", narração, campos travados, Assumir (Esc), Devolver e Cancelar, eventos no log. Formato em `Documentação/ROTEIROS_DO_CLAUDE.md`.
- ✅ V13.6.8 🧰: baterias do expediente no `ngu-placa.exe` do Windows (C:\Jarvis\laboratorio), secretário no WSL; `ngu-placa` Linux sem powershell.exe.
- ✅ V13.6.9 ⚡: placas lado a lado não dividem o tick (fila no grupo de threads) e não esperam a mais lenta; BAT-0038 15k ticks 370 → 125 s em 4 núcleos, hash igual.
- ✅ V13.7.0 ✨: testar causas na Placa e no Sandbox: fundadoras misturadas (invasora), agenda de regras que mudam num tick marcado e valor da presa (`prey_value`, padrão 1).
- ✅ V13.6.12 🧰: medidas novas na Placa e no Sandbox (sensores um por um, faixa entre as células, linhagens comparadas, lucro e precisão da caça, colônias com membrana), genomas das maiores linhagens gravados e `scripts/estatisticas.py` (tabela única, margem de erro, seed por seed, quantas seeds). A V13.6.11 está reservada para o laboratório da madrugada.
- ✅ V13.6.10 🧰: secretário com jornada contínua (`abrir --continuo --parar-em`), relatório da manhã, teto de tokens e de chamadas da noite; gancho pre-push só para a branch laboratorio; Claude local sem git de escrita.
- ✅ V13.6.7 🧰: `ngu-placa.exe` e `ngu-placa` Linux publicados na Release (vão para `4 - Dados/Laboratorio/bin/`).
- ✅ V13.6.6 🧰: secretário do laboratório local (WSL, timers do systemd, expediente 7h30–19h); ver `Documentação/LABORATORIO_LOCAL.md`.
- ✅ V13.6.5 🧰: Windows acordado na Placa, no `ngu-placa` (WSL pelo powershell.exe) e `ngu-placa acordado` para dias na VM; guia `Documentação/PC_ACORDADO.md`.
- ✅ V13.6.4 🧰: rodada assíncrona (job `fechar` grava `rodadas/<rodada>/PRONTO.json` quando todas as baterias terminam; ciclo e regras em `Documentação/LABORATORIO_ASSINCRONO.md`). Próximas: V13.6.5 🧰 Windows acordado; app "Laboratório NGU"; executor no WSL do PC.
- ✅ V13.5.1 🧰: baterias da Placa rodam sem tela no Linux do GitHub (workflow "Rodar bateria no Linux", branch `laboratorio`), acionáveis pelo celular. Pendente: continuar de onde parou (salvar o estado da placa), para baterias que passem das 6 h de uma máquina.
- V13.6.3 🧫: Placa por dentro (zoom mostra membranas, fitos e células com cor), seletor de threads da Placa, Demografia com 7 grupos (média ou placa a placa), execuções por bateria na lista e baterias BAT-0002 a 0007.
- Pendente (12/12): efeito da colônia na vida projetada do fito, a partir da tabela projetado × vivido por tamanho de colônia; "juntar à colônia mais próxima" ao inserir fito.
- Próximas: salvar experimento e placa como preset (origem "Placa de Petri") e exportar resultados; campos de química e feromônio na escala da placa; marca de fator travado no resumo dos grupos recolhidos; campos novos do desenho de presets (constantes fixas expostas, intensidade de fagocitar, taxa de doar, força e decaimento dos sinais, divisão da energia na reprodução); renumerar a antiga V13.0.0 "Motor organizado" (PR #69).

## V12 — Arena ASCII (06/12/2026)

- ✅ V12.0.0–V12.0.3: arena em caracteres com seletor Clássico/ASCII (tecla A), zoom em níveis, camadas, modo químico, colônias, Spotter, ferramentas de mapa e flags no grid; botão **Camadas › Medir desenho** (quadros/s Clássico × ASCII e frame × `ascii_frame`). Motor intocado.
- Pendente: o Bruno medir no `.exe` com sessão pesada (mundo inteiro e 1×). Se o ASCII afastado pesar, desenhar o zoom afastado a partir do `ascii_frame` (só casas ocupadas).
- Achado no teste: no Chrome de teste o custo por caractere sobe num degrau perto de 3.800 caracteres por quadro; conferir se o WebView do Windows faz o mesmo.
- Laço do mapa (`map_sun` por pontos) existe no código mas nenhuma ferramenta o liga.

## V9 — Simbiose e genoma (30/11/2026)

- ✅ V9.0.0: nó funciona só num caminho de sensor até motor (fim dos bits de ligado); fito vermelho (Doomsday Protocol); biomassa presa só com membrana; membrana de pé só abre com Queimar; A1 (24 genes mutadores móveis, camadas que multiplicam, 0 a 8×) e A4 (canais P1–P3 em região própria). Genoma de 207 bytes.
- ✅ V9.1.0: A2 neurônio genético (viés, inclinação e limiar por nó; sai o limiar fixo), A3 longevidade dentro do genoma, presets por seção + global + abrir com este. Genoma de 302 bytes.
- ✅ V9.2.0/V9.3.0: otimização medida; mutador zerado vira neutro; Baseline automutação.
- ✅ V9.4.0: fito com relógio (sol desacelera a idade, vida máxima = vida-base) e metabolismo 0,02 (fome não deixa biomassa); colônia-geleia (interior só com ligados; nascimento por vaga ou na borda); reserva de biomassa visível por colônia; biomassa solta degrada 1/10.000 e é absorvida pela membrana; vermelho reparte para a colônia inteira; célula bate na borda de fora da membrana; queima amarela; presets com Alterado e Padrão de abertura por seção; flag com lugar.
- ✅ V9.5.0: C1 painel da colônia e C2 idade da colônia; paredes mais rígidas (células, fito com membrana, biomassa, borda do mundo).
- **V10 (pedido de 30/11):** árvore genealógica, com família, linhagem e heranças. As gerações quase sem mudança viram um nó só ("N gerações nessa amarração").
- Depois da V9.5.0: idade da colônia no save; O2 PF a cada 4 ticks; O4 corrente pré-calculada; limite da reserva ("cap depois"); conferir na gravação nova se cortar o sol ainda derruba os fitos (na V9.3.0: metade some em 5–9 mil ticks, 80% em ~10,7 mil).
- Próximo: **Genome Disclose** (PDF de referência viva do genoma); medidas do neurônio na Demografia.
- Backlog do segmento genoma: ao observar uma célula que morre, pular para a mais parecida (hoje a aba some); descendência pai → filho que faça sentido (estudo, liga com genealogia).
- Fito vermelho: evoluir para simbiose (quem recebe, reserva); medir quanto ele prolonga a vida das colônias nos ciclos de sol.

## V6 — Fitoplâncton e biomassa (planejada, 28/11/2026)

Fitoplâncton em colônias com membrana (perfurar custa energia, fissão pela
distância, fito morto vira biomassa presa) e a biomassa. Visão, cronograma e
perguntas em [PROPOSTA_V6_FITOPLANCTON_E_BIOMASSA.md](../Propostas/PROPOSTA_V6_FITOPLANCTON_E_BIOMASSA.md).
POC da aparência em `Propostas/poc/`. A V7 não está decidida.

### Em aberto da V6 (29/11/2026, guardado pelo Bruno para depois)

Origem: conversa NGU-2026-11-29-1341 (relatório no cérebro: `_cerebro/ngu/laboratorio/2026-11-29_celula_que_come.md`).

- **V6.0.8 pronta, não lançada:** spawn de células programado por fitos **ou** tick (o que vier primeiro), com o aviso ao lado do Tick. Está na branch `v6-0-8`, CI verde. Para lançar: PR, merge e entregar o `.exe`.
- **Fitos mais grudados / mais concentrados** (espaço menor entre fitos). Testado no laboratório: sozinho dobra os fitos mas engrossa a membrana e não destrava a comida. Só vale junto com uma regra de atravessar a borda.
- **Borda queimada abre passagem ao toque (M3).** Hoje a célula precisa pôr o centro dentro do fito; com membrana o empurrão não deixa. Proposta: trecho queimado abaixo da grossura de bloqueio pode ser comido ao encostar (raio + 18).
- **Baseline queima em qualquer contato (M4).** Hoje só queima com ≥25% do perímetro encostado (quase nunca).
- **Salvar run durante o pré-aquecimento** não guarda as células que ainda esperam.
- **Calibrar a membrana nos padrões:** com vida do fito 600 quase nenhuma colônia chega a 8 fitos (membrana quase invisível). Decidir se baixa a colônia mínima ou sobe a vida padrão.
- **Ponto ótimo de população:** o Bruno gravou uma sessão regulando parâmetros (29/11, ~16h); analisar a gravação e virar preset.
- **Laboratório na nuvem:** o Claude compila só o motor (sem interface) e roda experimentos sem o PC. Decidir se entra no repositório para o CI e o Claude usarem a mesma versão (hoje: `Claude outputs/lab-nuvem/`, fora do git).
- **Saber se o PC caiu:** conferência agendada que avisa no celular se o PC sumiu ou se a gravação parou de escrever telemetria. Falta o Bruno escolher o intervalo (15/30/60 min).
- **Gravações de 29/11 00h08–00h19:** a sessão que travou ("deu um puta pau"); ler para achar a causa.

- **Colônia sem predação não deveria acabar (17:07).** Hoje cada fito morre de idade e a reposição depende de luz ≥ limiar e do limite de densidade (6 por casa de 120). Opções: C1 morte por energia (manutenção paga pelo estoque) em vez de idade; C2 reposição no buraco; C3 densidade contada por colônia. Recomendado: C1.
- **Biomassa:** não some sozinha (só comida; farelo < 0,5 vira "poeira" contabilizada). Só 70% da energia de quem morre de velhice vira biomassa; fome não deixa nada.

### Biomassa, eficiência e método (29/11/2026, noite — guardado pelo Bruno)

Origem: conversa NGU-2026-11-29-1341. V6.1.0 (biomassa) e V6.1.1 (⚡ gravidade a cada 4 ticks) entregues.

- **V6.1.2 🧰 + ⚡ — medir as partes da biomassa e cortar o que pesa.** A biomassa ainda custa ~0,47 ms/tick com ~2 mil bolotas (sessão a ~0,7× da V6.0.5). A gravidade não era o gargalo (V6.1.1 rendeu só 1,08×). Passo 1: profile separado de movimento, fusão, nascimento (acreção) e mordida. Passo 2: otimizar o que pesar (candidatos: fusão a cada N ticks, uma grade só por tick em vez de três, grade grossa para a gravidade).
- **V6.1.3 ✨ — PF atenuado pela membrana + relatório.**
- **V6.2 ⚡ — colônia como corpo único** (borda com molas, interior anda junto) ou fito interno que "dorme". Propostas C/D do `RELATORIO_EFICIENCIA_V6_2026-11-29.md`.
- **Outras propostas de regra da eficiência, ainda sem decisão:** B — PF recalculado a cada 4 ticks (~1,15×); E — menos fitos por casa (6 → 4).
- **Biomassa, pontas soltas:** célula engolida que morre de fome dentro da colônia não deixa biomassa (morre com 0); gravidade atravessa parede (D3); sem sensor próprio de biomassa (`Cb`).
- **Método — rótulos nas atividades.** Todo item de cronograma leva versão + categoria: ✨ Funcionalidade · ⚡ Otimização · 🎛️ Calibração · 🐛 Correção · 🖥️ Interface · 🧪 Estudo · 🧰 Ferramenta. ✨ abre versão menor; os outros sobem o patch. O rótulo vai no cronograma, no `ENTREGA.md`, no LEIA-ME de testes e no título do PR. Proposta de mudança na skill `ngu-coworking` mostrada como card (falta o Bruno salvar).

### Presets da simulação (V7?, a decidir)

Aba nova **Simulação** antes de Biologia, que junta um preset de cada parte; Biologia em sub-abas Células | Fitoplâncton; Física em Corrente | Sol | Interações; barra de preset no topo de cada sub-aba (salvar, carregar, "modificado").
Protótipo de front: https://claude.ai/artifact/Lh5tbyJvCC69nyASkjDk4H · proposta: `_cerebro/ngu/propostas/2026-11-29_presets_da_simulacao.md`.
Decisões pendentes: copiar ou apontar para os presets das partes; carregar reinicia na hora ou até Aplicar; condições iniciais entram por padrão; número da versão.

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

- ~~**Canais químicos sobrepostos à fiação**~~ (feito na V9.0.0: região própria no fim do genoma).
- ~~Atualizar `DOCUMENTACAO_ANALISE_GENETICA.md`~~ (feito em 22/11/2026).
- ~~**Mutação adaptativa**~~ (feito na V9.0.0 como 24 genes mutadores móveis por região, registro e campo, de 0 a 8×).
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
