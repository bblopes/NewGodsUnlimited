# V6 — Fitoplâncton e biomassa

**Estado: revisão 2, para aprovar.** Reorganizada em 28/11/2026 (sessão
NGU-2026-11-28-1459, fala das 15:13), a partir da revisão 1 (sessão
NGU-2026-11-28-03, falas das 14:29 e 14:47). Base de código: `main` na V5.1.3.

Simulador da mecânica: [poc/SIM_V6_COLONIAS.html](poc/SIM_V6_COLONIAS.html)
(abra no navegador). POC antiga, só da aparência:
[poc/POC_COLONIA_FITOPLANCTON.html](poc/POC_COLONIA_FITOPLANCTON.html).
Proposta anterior da biomassa, ainda válida no que não mudar aqui:
[PROPOSTA_BIOMASSA.md](PROPOSTA_BIOMASSA.md).

## 0. Onde paramos

- A **V5 - Funções novas** termina na **V5.1.3**.
- A **V6 - Fitoplâncton e biomassa** é a única V6. A "V6 — Dinâmicas de
  sobrevivência" (curva de velocidade pelo tamanho, custo do motor, corrente
  pelo tamanho), que outra conversa abriu às 14:09, **sai da V6**. Ela vai
  para o backlog, sem data (seção 10).
- **V7: não decidida.**

## 1. O que mudou da revisão 1 para a 2

| Revisão 1 | Revisão 2 (decisão do Bruno, 15:13) |
|---|---|
| a membrana aparece quando há um grupo | **todo fito tem membrana**; o que varia é a grossura |
| fito sem energia; o custo da membrana encurta a vida | **fito com energia própria**, gerada pela luz; vida fixa, e o sol só dá buff de vida |
| reprodução por sorteio (taxa × luz) | **reprodução por estoque**: o fito engorda e se divide ao bater o "limite do fito" (slider novo) |
| ninguém escolhe nada | **genoma pequeno** com 3 canais de gasto, herdado com mutação, sem rede neural |
| colônias que se tocam se fundem | **não se fundem**: encostam e não se misturam |
| custo pela borda que cabe a cada fito | a grossura é **energia da colônia ÷ borda da colônia** |
| emissão de PF por fito | **PF por colônia** (lógica multicelular) |
| perfuração com custo chutado (P4) | custo **calibrado pelo ROI** das células na run 847291530 (seção 7) |

## 2. O fito novo

### 2.1 Energia

- O fito **gera energia** a cada tick, conforme a luz da casa:
  `geração = G_sol × luz(casa)`. Na sombra a luz é a basal (0,1), e ele gera
  10% do que geraria no sol.
- A **vida é fixa** (slider de tempo de vida que já existe). No sol ela é
  ×1,5, como hoje. Esse é só um buff de vida e não mexe na energia.
- Ele **não decide nada**. Toda a energia gerada vai, todo tick, para os
  três canais na proporção do genoma.

### 2.2 Os três canais

| Canal | Para onde vai a energia | Efeito |
|---|---|---|
| **E — Estoque** | para o corpo do próprio fito | ele engorda (raio cresce um pouco) e, ao chegar no **limite do fito**, divide-se: metade do estoque para cada um |
| **M — Membrana** | para a reserva de membrana da **colônia** | a membrana de todos fica mais grossa |
| **C — Coesão** | para a força das ligações do próprio fito | ele puxa mais forte os vizinhos ligados e as ligações dele rompem menos |

Fito gordo fica um pouco **maior e mais lento na corrente**, com a mesma
compensação de tamanho das células. Assim, dentro da colônia, os fitos
mudam de lugar conforme a corrente, cada um num ritmo.

### 2.3 Genoma do fito

- São três números entre 0 e 1: `gE`, `gM`, `gC`. A fração que vai para cada
  canal é o gene dividido pela soma dos três: `fE = gE / (gE + gM + gC)`.
  Isso deixa tudo relativo à energia que o fito gera.
- O filho herda os três genes com **mutação**: cada gene recebe um ruído de
  tamanho `taxa de mutação` (slider). O resultado fica preso entre 0 e 1.
- O genoma ocupa 3 floats por fito. Não há rede neural.

**Problema da evolução (posição técnica).** A membrana é um bem comum: quem
paga é o fito, quem ganha é a colônia toda. Por isso um fito "aproveitador"
(muito E, pouco M) se reproduz mais rápido que os vizinhos e tende a tomar
conta da colônia. Duas coisas seguram isso:

1. **A colônia é um clone.** O filho nasce ligado ao pai, e colônias não se
   misturam. Por isso a colônia inteira é quase uma família, e colônias com
   membrana boa sobrevivem mais à predação. É seleção de parentesco, e na
   biologia real funciona assim também.
2. **Borda × miolo.** A ideia do Bruno ("na borda, mais filhos; no miolo,
   mais membrana") pede que o mesmo genoma se comporte diferente conforme a
   posição. Com genes fixos isso só aparece se linhagens diferentes ficarem
   em lugares diferentes, o que é fraco. A opção **G2** resolve sem rede
   neural: um quarto gene `gV` (vizinhança) desloca a fração de membrana
   conforme quantos vizinhos ligados o fito tem.
   `gM_efetivo = gM + gV × (vizinhos / 6 − 0,5)`. É uma regra fixa de
   reação, não uma decisão. Fica como pergunta (Q3).

### 2.4 Reprodução

- O fito divide-se quando `estoque ≥ limite do fito`. O filho nasce
  **encostado** no pai, a um espaçamento de distância, **ligado** a ele e na
  mesma colônia.
- O limite de densidade que já existe continua valendo, mas por colônia:
  fito que não tem espaço livre perto de si não se divide e segue engordando
  até o limite.
- **Calibração inicial:** `limite do fito = 92` (o valor de comida de hoje).
  Como só a fração `fE` vai para o estoque, `G_sol = 92 / (2.500 × fE
  típico)`. Com `fE ≈ 0,5`, fica `G_sol ≈ 0,074` por tick, e um fito típico no
  sol se divide a cada ~2.500 ticks, o mesmo ritmo de hoje (taxa 0,0004 ×
  luz 1). Na sombra (luz 0,1), a divisão levaria ~25.000 ticks, mais que a
  vida (6.000), e ele não se reproduz, como hoje. No simulador, com
  `G_sol = 0,037`, a população morria antes de crescer.

## 3. Colônia: ligações, coesão e fissão

### 3.1 Quem está ligado a quem

- Cada fito guarda as suas **ligações** (até 6 vizinhos) e o **id da
  colônia**. A colônia é o grupo de fitos ligados entre si, direta ou
  indiretamente. É a "lista ligada" que o Bruno descreveu.
- A ligação nasce:
  - entre **pai e filho**, no nascimento;
  - entre dois fitos **da mesma colônia** que ficam próximos (fecha a malha).
- Fitos de **colônias diferentes não se ligam** (não se fundem): as
  membranas encostam e se empurram.

### 3.2 Força entre fitos

```text
fitos ligados:
  d < espaçamento            → empurra (não se sobrepõem)
  espaçamento < d < ruptura  → puxa, com rigidez k = k0 × (1 + (cᵢ + cⱼ) / C_ref)
  d > ruptura                → a ligação rompe
fitos da mesma colônia sem ligação: atração fraca de curto alcance (o "ímã")
fitos de colônias diferentes: só repulsão de contato entre as membranas
```

- `cᵢ` é a energia de coesão acumulada pelo fito (canal C), que se desgasta
  devagar. Mais coesão quer dizer mola mais dura e ruptura mais longe:
  `ruptura = R0 × (1 + (cᵢ + cⱼ) / C_ref)`, com teto.
- A corrente age em cada fito. Quando ela puxa partes da colônia em sentidos
  diferentes com mais força que as molas, as ligações rompem.

### 3.3 Fissão

- Quando ligações rompem e a colônia fica partida em dois grupos sem
  ligação entre eles, ela vira **duas colônias**. A reserva de membrana é
  dividida na proporção dos fitos.
- Isso é checado com uma busca de componentes conexas, só nas colônias que
  perderam alguma ligação naquele tick.

### 3.4 Fito sozinho

- Ele é uma colônia de 1: tem membrana (fininha), emite PF e pode começar
  uma colônia quando se divide.
- **Pergunta Q2:** um fito solto (colônia de 1) que encosta numa colônia
  pode ser adotado por ela? Pela regra "não se fundem", não pode.

## 4. Membrana

### 4.1 Reserva e grossura

```text
reserva M da colônia:  M ← M + Σ (fMᵢ × geraçãoᵢ) − δ × M        (por tick)
borda P da colônia:    perímetro do contorno (ou 2π × raio equivalente)
grossura:              g = M / P
```

- `δ` é o desgaste natural (manutenção): sem contribuição, a membrana
  afina sozinha. Em regime, `M* = Σ contribuição / δ`.
- Como a contribuição cresce com o número de fitos (N) e a borda cresce com
  √N, **a grossura cresce com √N**. Colônia grande é bem mais difícil de
  furar, sem precisar programar isso.
- A membrana sempre existe. Abaixo de uma grossura mínima ela é só
  desenhada fininha e não resiste quase nada.

### 4.2 Desenho

- O contorno continua saindo do **campo de coesão** (metaballs) em volta dos
  fitos da colônia, calculado por colônia para duas colônias não virarem
  uma só no desenho.
- A espessura da borda desenhada é proporcional a `g`. O miolo é
  verde-claro translúcido.
- O motor manda posições, id de colônia e grossura. O navegador desenha o
  contorno.

### 4.3 O que a membrana segura

- **Fitos e biomassa presa** não saem: quem cruza a borda da própria colônia
  é empurrado de volta (a "resistência de movimento").
- A **biomassa presa** anda junto com a colônia, só pela corrente, e fica
  confinada.
- **Células** de fora não entram: a membrana é uma barreira, até ser
  perfurada.

## 5. Células comendo: perfuração

- Encostada na membrana e empurrando para dentro, a célula **perfura**:
  a cada tick ela gasta `taxa de perfuração` de energia e tira a mesma
  quantidade da grossura **naquele trecho** da borda.
- Abrir um furo custa `grossura × largura do furo`. A largura é o diâmetro da
  célula, e isso faz a célula grande pagar mais. **Não existe refúgio de
  tamanho:** toda célula paga.
- Com o trecho aberto, a célula come os fitos expostos do jeito normal
  (contato) e também a biomassa que estava presa ali.
- O furo **fecha** quando a colônia repõe a reserva naquele trecho.
- Comer membrana não dá energia.
- A célula não ganha sensor novo. A visão vê fitos, e o sensor de energia
  mostra se valeu a pena.
- **Valor do fito para quem come:** pergunta Q1.

## 6. Biomassa

Segue a `PROPOSTA_BIOMASSA.md` com as decisões de 28/11:

- **D1:** o excedente do predador no teto vira biomassa.
- **D2:** a corrente arrasta menos as bolotas grandes.
- **D4:** a mordida é proporcional ao tamanho, e a célula come só enquanto
  encosta.
- **D6:** marrom.
- **D3/P8:** a gravidade atravessa paredes (sim, na 1ª versão).

E acrescenta:

- Fito que morre dentro da membrana vira biomassa **presa e confinada**.
  Fito não come biomassa.
- Quando a membrana abre, a biomassa daquele trecho fica acessível.
- Pergunta Q5: a biomassa conserva a energia do fito (estoque + parte da
  membrana dele)?

## 7. Calibração pelo ROI das células (run 847291530)

A gravação analisada é a `gravacao-2026-11-28T16-19-45Z-ecossistema`:
V5.1.2, seed e run **847291530**, 4,46 milhões de ticks, 8.912 amostras.
Corrente Redemoinho, comida de 92, limite de 20.000 e mínimo de reprodução
caindo de 810 para 294 no meio. O número que o Bruno ditou, "7291530", é o
final dessa seed.

### 7.1 O que a gravação diz

| Trecho | População | Energia média | Fito | 1 filho a cada | Mortes por fagocitose / fome / idade |
|---|---|---|---|---|---|
| run inteira | 112 | 2.456 | 3.354 | 1.964 ticks | 73% / 24% / 2% |
| fim estável (mental 0) | 97 | **3.764** (p10 2.502, p90 5.219) | 2.804 | 1.834 ticks | **82%** / 17% / 0,5% |

### 7.2 Quanto a célula gasta

A gravação não tem gasto por categoria (falta o livro-caixa; ver V6.0.0). O
gasto abaixo sai da fórmula do motor, aplicada à energia média. Por tick,
a fórmula é `(basal + motor) × tamanho^0,485 + mental + feromônio + sensor de
comida × tamanho²`, tudo × senescência.

| Situação (célula de 3.764 de energia, raio 2,6R) | Gasto por tick | Ticks pagos por 1 fito (92) |
|---|---|---|
| parada (basal + sensor) | ~0,09 | ~1.000 |
| nadando com metade do motor | ~0,25 | ~370 |
| nadando no máximo num eixo | ~0,40 | ~230 |

**Leitura honesta:**

- As células estão **muito ricas**: a média guarda o equivalente a ~40 fitos.
- **Comer fito é barato demais.** Um fito paga de 230 a 1.000 ticks de vida.
  O ROI de caçar fito livre está na casa de dezenas para 1.
- **82% das mortes são por fagocitose.** Hoje a energia vem principalmente
  de célula comendo célula. Quando a membrana encarecer o fito, essa
  pressão tende a aumentar. É bom saber disso antes.
- Conclusão para a calibração: para pesar, perfurar precisa custar
  **centenas** de energia, não 2 ticks de metabolismo (a recomendação P4 da
  revisão 1 estava baixa demais).

### 7.3 Conta de referência: colônia de 100, metade contribuindo

| Parâmetro | Valor inicial |
|---|---|
| geração no sol `G_sol` | 0,074/tick |
| contribuintes | 50 fitos com `fM = 0,5` |
| desgaste da membrana `δ` | 1/1.000 por tick |
| espaçamento entre fitos | 12 unidades |

```text
entrada na reserva   = 50 × 0,5 × 0,074          ≈ 1,85 / tick
reserva em regime M* = 1,85 / (1/1.000)           ≈ 1.850
borda P              = 2π × √(100 × 12² / π)      ≈ 425
grossura g           = 1.850 / 425                ≈ 4,3 por unidade de borda
```

| Célula | Energia | Diâmetro | Custo do furo (g × diâmetro) | % do estoque | Fitos alcançados pelo furo | Ganho | ROI |
|---|---|---|---|---|---|---|---|
| pequena | 300 | ~34 | ~150 | 50% | ~5 | ~460 | ~3× (arriscado) |
| **média** | **3.764** | **~72** | **~310** | **8%** | **~10–25** | **~900–2.300** | **~3–7×** |
| grande | 20.000 | ~156 | ~670 | 3% | ~25+ | ~2.300+ | ~3×+ |

Com a taxa de perfuração em 2 por tick, o furo da célula média leva ~150
ticks. A colônia repõe esse trecho em ~1.000 ticks, então quem perfura
ganha a corrida, mas precisa ficar ali.

Pela regra √N, como cresce a dificuldade:

| Colônia | Grossura | Furo da célula média |
|---|---|---|
| 25 fitos | ~2,2 | ~155 |
| 100 fitos | ~4,3 | ~310 |
| 400 fitos | ~8,7 | ~620 |

**Proposta:** esses números são o ponto de partida. Os sliders `G_sol`,
`δ`, `taxa de perfuração` e `limite do fito` ficam na interface, e a
calibração final é feita olhando o livro-caixa.

### 7.4 O que o simulador mostrou (primeiras rodadas)

- **Os aproveitadores vencem.** Na colônia de referência (metade com
  `fM = 0,5`), depois de ~15 mil ticks o genoma médio foi para **E 82–87%,
  M 6–8%**. A grossura caiu de ~3,5 para ~1,9 enquanto a colônia crescia.
  Isso confirma o problema da seção 2.3: sem o gene de vizinhança (Q3), ou
  sem predação forte o bastante para punir colônias finas, a membrana não
  se sustenta pela evolução.
- **Convivência.** Com 2 células de 3.764 e perfuração em 2/tick, células e
  colônias convivem. O ROI das células ficou entre **1,1× e 1,9×**: positivo,
  mas bem abaixo do ROI de hoje com fito livre (dezenas para 1). É o efeito
  esperado da membrana.
- Os números do simulador servem para ver a mecânica. A calibração de
  verdade é feita no motor, com o livro-caixa.

## 8. Interface e telemetria

- **Biologia › Fitoplâncton:** limite do fito, geração no sol, taxa de
  mutação, desgaste da membrana, coesão base (k0), ruptura base (R0),
  espaçamento, taxa de perfuração. O slider de taxa de reprodução de hoje
  sai.
- **Biologia › Biomassa:** como na proposta da biomassa.
- **Camadas:** membranas; espessura; genoma dos fitos em cores (R = E,
  G = M, B = C).
- **Behavior Spotter:** "célula perfurando membrana".
- **Telemetria:** colônias (número, tamanho médio e maior), grossura média,
  genoma médio (E/M/C) na borda e no miolo, energia gasta perfurando,
  biomassa presa e solta.
- **Livro-caixa das células:** ganho por fonte (fito, célula, biomassa,
  doação) e gasto por categoria (basal, motor, mental, feromônio, sensor,
  perfuração).

## 9. Cronograma da V6 (reorganizado)

| Versão | Conteúdo | Por quê |
|---|---|---|
| V6.0.0 | **Livro-caixa de energia** das células na telemetria e no gravador | a calibração da seção 7 é estimada; com o livro-caixa ela vira medida |
| V6.0.1 | **Fito com energia e genoma**: geração pela luz, 3 canais, limite do fito, reprodução por estoque, mutação, fito gordo maior e mais lento (sem colônia ainda) | a base econômica de tudo |
| V6.0.2 | **Ligações e coesão**: filho ligado ao pai, molas, atração, ruptura, fissão por componentes, colônias não se misturam, PF por colônia | a colônia passa a existir |
| V6.0.3 | **Membrana**: reserva, grossura, desenho por colônia, confinamento dos fitos | a colônia ganha o "saquinho" |
| V6.0.4 | **Perfuração**: barreira, custo, furo por trecho, regeneração, Behavior Spotter | a defesa passa a valer contra as células |
| V6.1.0 | **Biomassa** (proposta anterior + 28/11), com biomassa presa e confinada na colônia | reaproveita a grade e as ligações |
| V6.2.x | **Otimizações**: colônia estável como entidade, uma grade de vizinhança só | depois de medir o custo real |

## 10. Backlog (fora da V6)

- **Dinâmicas de sobrevivência:** velocidade pela curva A (`8/r^1,5`), custo
  do motor pela velocidade aplicada, arrasto e atrito da corrente pelo
  tamanho, colisão por massa, gradiente de PF pelo diâmetro. Sem data.
- Carbono e oxigênio (borda cresce, miolo morre, supercolônias em anel) e a
  "respiração" pela borda.
- Linhagens, genealogia e gráfico de rio.
- Pacote do genoma com mutação na mutação (`PROPOSTA_MUTACAO_ADAPTATIVA.md`).
  O genoma do fito pode ganhar um gene de taxa de mutação herdada (Q4).
- Visão limitada pela luz; corrente em malha; temperatura e sol vivo; mais
  mapas.

## 11. Perguntas

As perguntas P1–P8 da revisão 1 foram respondidas às 15:13:

- P1: sim.
- P2: energia própria, já.
- P3: grossura = reserva ÷ borda da colônia.
- P4: pela run.
- P5: sim.
- P6: não se fundem.
- P7: por colônia.
- P8: sim.

Perguntas novas:

| # | Pergunta | Minha recomendação |
|---|---|---|
| Q1 | O valor do fito para quem come é fixo (92) ou é o estoque dele? | **base + estoque**: 46 + estoque (de 46 a 138). Fito gordo vale mais, e a energia se conserva |
| Q2 | Fito solto (colônia de 1) pode ser adotado por uma colônia que encosta? | não; só se liga dentro da própria família (coerente com "não se fundem") |
| Q3 | Genoma fixo (3 genes) ou com o gene de vizinhança `gV` (borda × miolo)? | **com `gV`**: é a forma de a borda virar "mais filhos" e o miolo "mais membrana" sem rede neural |
| Q4 | Taxa de mutação global (slider) ou herdada por fito? | global na V6.0.1; herdada fica no pacote do genoma |
| Q5 | Fito que morre dentro vira biomassa com que energia? | o estoque dele + a parte dele na reserva da membrana |
| Q6 | Com o furo aberto, a célula entra na colônia ou come só pela abertura? | só pela abertura (o furo é do tamanho dela; entrar inteira abriria a colônia demais) |
| Q7 | A grossura reduz o PF que a colônia emite (camuflagem)? | não na V6; fica como ideia |
| Q8 | Começar pelo livro-caixa (V6.0.0) antes do fito novo? | sim |

## 12. Referências de biologia

- Colônias de Microcystis por divisão (células continuam grudadas) ou por
  adesão; na natureza predomina a expansão clonal. Xiao, Li & Reynolds
  (2018), *Biological Reviews*: https://pubmed.ncbi.nlm.nih.gov/29473286/
- A "cola" é a camada de substâncias poliméricas extracelulares (EPS);
  colônias por divisão são mais fortes; o fluxo fragmenta e agrega
  colônias. Sinzato et al., *eLife*: https://elifesciences.org/articles/103503
- Colônia como defesa induzida, com custo de alocação (cresce mais devagar),
  no Phaeocystis: https://int-res.com/abstracts/ame/v27/n3/p261-273
- Cadeias de diatomáceas e acesso a nutrientes: Pahlow, Riebesell &
  Wolf-Gladrow (1997): https://oceanrep.geomar.de/id/eprint/2199
- Vida colonial no Trichodesmium (revisão):
  https://par.nsf.gov/servlets/purl/10437789
