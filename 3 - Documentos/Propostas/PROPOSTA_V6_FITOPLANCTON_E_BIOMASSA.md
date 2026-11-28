# V6 — Fitoplâncton e biomassa

**Estado: revisão 6, para aprovar.** Registrada em 28/11/2026, sessão
NGU-2026-11-28-1459, falas das 15:13, 15:47, 16:09, 16:28 e 16:51, com as imagens da
célula queimando a membrana e da colônia engolindo a célula em 3 passos.
Revisões anteriores: 1 (sessão NGU-2026-11-28-03), 2 (15:13), 3 (15:47), 4
(16:09) e 5 (16:28). Base de código: `main` na V5.1.3.

Simulador da mecânica: [poc/SIM_V6_COLONIAS.html](poc/SIM_V6_COLONIAS.html).
Versão 2 (16:28): cenário livre e dois cenários forçados, de coesão baixa (a
colônia engole a célula) e de coesão alta (borda rígida).
Proposta anterior da biomassa, válida no que não mudar aqui:
[PROPOSTA_BIOMASSA.md](PROPOSTA_BIOMASSA.md).

## 0. Onde paramos

- A **V5 - Funções novas** termina na **V5.1.3**.
- A **V6 - Fitoplâncton e biomassa** é a única V6. As "dinâmicas de
  sobrevivência" (velocidade e tamanho da célula) estão no backlog, sem data.
- **V7: não decidida.**

## 1. Resumo em 10 linhas

1. Todo fito **gera energia** pela luz. A vida é fixa e o sol dá buff de vida.
2. O fito divide a energia em **3 canais**, conforme o genoma: **estoque**
   (cresce até o dobro da área e se divide), **membrana** (para a colônia) e
   **coesão** (ligações mais fortes).
3. O filho nasce **ligado** ao pai. Colônia = família ligada. Colônias **não
   se fundem**, e fito solto **não é adotado**.
4. **Toda colônia tem membrana**, feita de **nós** (os fitos da borda). A
   grossura sobe com rendimento cada vez menor: não há teto bruto.
5. A energia da membrana tem **dois usos**: **sustentação** (manter a
   grossura da borda toda) e **manutenção** (repor os trechos atacados).
6. A célula acha a colônia pelo **PF**, sente a membrana (sensor novo de
   **contato com membrana**), empurra e ativa o **motor Queimar** (o
   "ácido"). Vencer uma membrana de proteção máxima leva mais da metade da
   vida de uma célula de 5 mil.
7. **Empuxo × resistência:** a **coesão** define a **elasticidade** da borda
   (a grossura é outra coisa, vem da membrana). Borda rígida segura a célula
   do lado de fora; borda elástica cede, a célula afunda,
   e a colônia pode **engolir** a célula (fagocitose pela colônia). Presa,
   ela só sobrevive se conseguir queimar a membrana e comer.
8. Fito morto libera **70%** da energia como biomassa, que **não escapa** da
   colônia e pode ficar por cima dos fitos.
9. Membrana muito grossa **atenua o PF** da colônia (versão simples
   primeiro, relatório depois).
10. Os números saem do **ROI das células** da run 847291530.

## 2. O fito

### 2.1 Energia e vida

- Geração por tick: `G_sol × luz(casa)`. Na sombra (luz basal 0,1), ele gera
  10% do que geraria no sol.
- **Vida:** termina por idade ou porque alguém o comeu. O teto de idade é
  dado pelo **gene de longevidade** do fito, limitado pelo slider de tempo de
  vida (×1,5 no sol, como hoje).
- **Valor como comida:** conforme o tamanho. Recém-dividido vale 46, pronto
  para dividir vale 92 (o dobro da área).
- Ele **não decide nada**. A energia gerada vai, todo tick, para os três
  canais.

### 2.2 Os três canais

| Canal | Para onde vai | Efeito |
|---|---|---|
| **E — Estoque** | para o corpo do fito | ele cresce; ao chegar no **dobro da área** (= "limite do fito", slider novo), divide-se em dois |
| **M — Membrana** | para a reserva de membrana da **própria** colônia | paga sustentação e manutenção |
| **C — Coesão** | para as ligações do fito | ele puxa mais forte e rompe menos |

- O estoque serve **só para multiplicar**.
- Fito maior anda um pouco **mais devagar** na corrente, por isso os fitos
  se movem dentro da colônia em ritmos diferentes.
- **Calibração inicial:** limite do fito = 92 (o valor de comida de hoje).
  `G_sol = 92 / (2.500 × fE típico)`, que dá ≈ 0,074 com `fE ≈ 0,5`. Assim,
  um fito típico no sol se divide a cada ~2.500 ticks, o mesmo ritmo de
  hoje, e na sombra não se reproduz. Com 0,037, a população morria no
  simulador.

### 2.3 Genoma do fito

- O genoma tem **4 genes de bits**, como o das células: **estoque**,
  **membrana**, **coesão** e **longevidade**. Proposta: 8 bits cada.
- A intensidade de cada gene é a **soma dos bits ligados**. A fração da
  energia que vai para cada canal é a intensidade dele dividida pela soma
  das três (estoque + membrana + coesão). A longevidade dá a idade máxima,
  com teto no slider de tempo de vida.
- **Herança:** na divisão, cada bit da filha tem uma **chance de flipar**
  (slider global). Por isso a filha sai quase igual à mãe, e cada fito da
  colônia acaba com uma "tarefa" um pouco diferente.
- Todos os fitos são **a mesma espécie**; o que muda é a prioridade de cada
  um. Não há rede neural nem sinais químicos (a estratégia da colônia fica
  para depois, na seção 11).
- **Cor pelo genoma:**

  | Prioridade alta em | Cor | Leitura |
  |---|---|---|
  | estoque | **verde** | fotossintetizante, faz filhos |
  | membrana | **marrom** | cascudo, celulósico, faz borda |
  | coesão | **amarelo** | "alfinete": puxa forte os vizinhos e enrijece a colônia |

  A cor é a mistura das três, na proporção do genoma. Todos os fitos puxam
  os vizinhos, mas os amarelos puxam mais.

**O que esperar:** o simulador mostrou que, com genoma simples, os fitos que
põem pouco em membrana tendem a tomar conta da colônia (seção 7.4). A
membrana pode afinar com o tempo. A V6 aceita isso. É exatamente o que a
"estratégia da colônia" vai resolver depois, e é bom ver acontecer.

## 3. Colônia

### 3.1 Ligações

- Cada fito guarda até 6 ligações e o id da colônia (a "lista ligada").
- A ligação nasce entre **pai e filho** e entre dois fitos **da mesma
  colônia** que ficam próximos.
- Fitos de colônias diferentes **não se ligam**. Fito solto **não é
  adotado**.

### 3.2 Forças

```text
ligados:   d < espaçamento → empurra;  até a ruptura → puxa (rigidez cresce com a coesão);  além → rompe
mesma colônia, sem ligação: atração fraca de curto alcance (o "ímã")
colônias diferentes: as membranas encostam e se empurram
```

### 3.3 Fissão

- Quando a colônia fica partida em dois grupos sem ligação, ela vira duas.
  A reserva de membrana é dividida na proporção dos fitos.

### 3.4 Colônia dentro de colônia

O simulador mostrou colônias nascendo **dentro** de outras (fissão no
miolo). Você gostou. As regras:

- A colônia de dentro guarda quem é a **colônia mãe** (a de fora).
- A membrana da mãe **segura** a de dentro, como segura a biomassa: ela não
  escapa.
- A de dentro **só paga a própria membrana**, não a da mãe.
- As duas membranas encostam e não se misturam, como colônias vizinhas.
- Se a mãe acabar (comida ou dividida), a de dentro fica livre.

## 4. Membrana

### 4.1 Nós e trechos

- Os **nós** da membrana são os **fitos da borda** da colônia (os que têm
  lado sem vizinho). O trecho entre dois nós vizinhos é um **intervalo**.
- Cada intervalo tem a sua **grossura** em pontos. É nele que a célula
  queima e que a colônia repõe.
- Como os nós são fitos, a membrana se move e se deforma junto com a
  colônia: quando a célula empurra, os nós do contato encostam nela.
- Colônia de 100 fitos ≈ 35 nós. Fito sozinho = 1 nó, membrana fininha em
  volta.

### 4.2 Reserva, sustentação, manutenção e rendimento decrescente

```text
reserva M  ← + Σ (energia do canal M de cada fito)
           − sustentação:  δ × M                       (desgaste contínuo)
           − manutenção:   custo de repor os intervalos queimados

grossura "linear"   T_lin = escala × M / borda       (engrossar custa mais quanto maior a borda)
grossura real       T     = J × ln(1 + T_lin / J)      (J = joelho)
```

- **Sem teto bruto:** a grossura sempre pode subir, mas, depois do joelho,
  cada ponto a mais custa cada vez mais energia. O rendimento de um ponto a
  mais é `e^(−T/J)`: com joelho 300, em T = 400 cada energia rende 26%, e
  em T = 500 rende 19%.
- **O que importa** é a energia que a colônia dedica à membrana, dividida
  pela borda. Colônia de 2.000 não tem ganho de escala sem fim.
- **Sustentação:** sem ataque, cada intervalo fica em `T`.
- **Manutenção:** um intervalo queimado volta a `T` a uma **taxa de
  regeneração** (pontos por tick), pagando com a reserva. Ataque longo
  **drena a reserva**. Quando ela acaba, o reparo para e a membrana inteira
  afina.
- **Valores iniciais:** joelho J = 300; escala ajustada para a colônia de
  referência (100 fitos, metade contribuindo) ficar com **T = 200**;
  regeneração de 0,05 ponto por tick por nó.

| Colônia | T (pontos) |
|---|---|
| 25 fitos | ~115 |
| 100 fitos | ~200 |
| 400 fitos | ~320 |
| 2.000 fitos | ~500 ("proteção máxima" na prática) |

### 4.3 Tensão da membrana *(proposta minha, nova)*

- Cada nó é puxado de leve para o centro local da própria colônia. Isso
  **fecha reentrâncias** (baías) e deixa a colônia arredondada, como a
  tensão superficial de uma gota.
- A tensão age **menos em fitos rígidos** (muita coesão). Sem ela, o
  simulador nunca fechava a colônia atrás da célula. É ela que torna
  possível o passo 3 do seu desenho.

### 4.4 PF atenuado pela grossura

- Acima de uma grossura alta, a membrana passa a **diminuir o PF** que a
  colônia emite. Primeira versão simples: atenuação linear acima de um
  limiar, com teto.
- Depois, um **relatório** desse mecanismo: como as células passam a achar
  ou não as colônias.

### 4.5 O que a membrana segura

- Fitos, biomassa e colônias de dentro **não saem**.
- Células de fora não entram, até a membrana ser vencida.

## 5. A célula contra a membrana

Sequência (ver as imagens das 15:47 e das 16:28):

1. **Achar.** A célula segue o gradiente do PF (PFx, PFy) até a colônia.
2. **Sentir.** Um **sensor novo, "contato com membrana"**, separado do
   contato com célula que já existe, mede **quanto do perímetro** da célula
   está encostado em membrana. O máximo (1) quer dizer engolida por
   completo. A **força externa** (X, Y), que já existe, passa a mostrar
   também o **empurrão de volta** da membrana.
3. **Empurrar.** Ela nada para dentro (empuxo). A membrana resiste conforme
   a **coesão** dos nós (seção 5.2).
4. **Queimar, só se ativar.** O **motor novo "Queimar"** (o "ácido") gasta
   energia. Os pontos queimados são **divididos entre os nós do contato**:
   10 nós e 200 pontos dão 20 em cada. Sem ativar, ela só encosta.
5. **Passar ou ser engolida.** Se um nó chega a zero, ela come aquele fito
   e avança. Se a borda é elástica, a colônia pode **envolvê-la** antes disso
   (seção 5.3).
6. **Presa.** Lá dentro, cercada, ela queima de novo para comer e sair.
   Se não conseguir, morre **sem energia** e vira biomassa presa.

### 5.1 Tamanho e tempo

```text
pontos por tick   = Q × ativação × (r / R)               (intensidade)
energia por tick  = pontos por tick × c × (r / R)^−0,5    (a grande paga menos por ponto)
```

- A **pequena** pode chegar na intensidade de uma grande, mas com ativação
  alta e pagando mais por ponto. A **grande** chega lá com pouca ativação.
  É a mesma natureza planejada para velocidade, sensores e emissão de PF.
- **Meta do Bruno:** uma célula de **5 mil** leva **mais da metade da vida**
  (quase a vida toda) para vencer uma membrana de proteção máxima.
- **Valores que atendem a meta:** `Q = 0,45`, `c = 1,3`, regeneração 0,05
  por nó, ~6 nós no contato. Você regula depois.

| Célula de 5 mil (r ≈ 2,9R), ativação máxima | Membrana | Ticks para vencer | Energia gasta |
|---|---|---|---|
| colônia de 100 | T = 200 | ~1.200 | ~1.200 (24%) |
| colônia de 2.000 ("proteção máxima") | T = 500 | **~3.000** (metade de uma vida de 6.000) | ~3.000 (60%) |

### 5.2 Empuxo × resistência (coesão)

- A célula empurra os nós. Cada nó **cede** ou **devolve o empurrão**
  conforme a sua **rigidez**, que vem da coesão (gene de coesão e energia
  de coesão acumulada) e do número de ligações.
- **Atenção: elasticidade ≠ grossura.** A coesão diz o quanto a borda
  estica; a membrana diz o quanto ela é grossa. São independentes: pode haver
  borda grossa e elástica, ou fina e rígida.
- **Borda rígida** (muitos fitos amarelos): a célula fica do lado de fora,
  queimando.
- **Borda elástica:** os nós cedem e a membrana estica. A célula afunda na
  colônia, seguindo o gradiente.

### 5.3 Fagocitose pela colônia

- Com borda elástica, a célula afunda, as bordas (lóbulos) **envolvem** a
  célula, e a tensão da membrana (4.3) **fecha atrás dela**: é o passo 3 do
  seu desenho.
- **Adesão** *(proposta minha)*: a membrana gruda de leve no que toca e
  escorrega em volta da célula. Ela ajuda o envolvimento e é mais fraca em
  fitos rígidos.
- **Engolida:** a colônia cerca a célula por (quase) todos os lados. Não
  há custo extra: ela morre só se acabar a energia, porque não consegue
  queimar a membrana para comer. Morta, vira **biomassa presa** (70%). Com
  o tempo, colônias que engolem células acumulam biomassa ("monstros de
  biomassa").
- **Percepção:** contato com membrana alto e força externa alta (a
  membrana empurrando de volta) dizem à célula que ela está sendo engolida.
  A rede pode aprender a gastar tudo queimando nessa hora, já que, se não
  gastar, morre de qualquer jeito.
- No simulador, cenário "Forçado: coesão baixa (borda elástica)": a célula de 5 mil entra
  pela baía, é envolvida em ~2.900 ticks. Presa, ela continua queimando e às vezes
  consegue comer alguns fitos antes de acabar a energia. No
  cenário "coesão alta (borda rígida)", ela nunca é envolvida e morre na entrada, sem
  energia, depois de comer ~25 fitos.

### 5.4 Impacto na rede neural

- **1 sensor novo** (contato com membrana, fração do perímetro) e **1 motor
  novo** (Queimar) mudam o layout do genoma das células. O sensor de força
  externa ganha a reação da membrana, sem mudar o layout. É uma migração como a do sensor de
  idade (V5.0.0): runs salvas e Baseline são convertidas.
- **Baseline:** uma amarração por **interno**:
  `gradiente PF + pressão + contato com membrana → interno → Queimar`. O
  mesmo interno pode também segurar o nado na direção do gradiente, formando
  um comportamento inteiro de "perfurar".
- Descartados: sensor de gasto da queima e sensor "comendo".

## 6. Biomassa

- Segue a `PROPOSTA_BIOMASSA.md` com as decisões de 28/11 (D1 excedente do
  predador, D2 arrasto menor nas grandes, D4 mordida proporcional e só
  encostando, D6 marrom, D3 gravidade atravessa paredes).
- **Fito morto libera 70%** da energia dele como biomassa, a mesma regra
  das células. A energia do fito é o estoque mais a parte dele na reserva
  da membrana.
- Dentro da colônia, a biomassa fica **presa** (não escapa), anda com a
  corrente junto com os fitos e **pode ficar por cima deles** (coexistem no
  mesmo lugar).
- Quando a membrana abre, a biomassa daquele trecho fica acessível.
- **Flóculos (16:57):** presa na colônia, a biomassa não some; ela se
  agrupa em bolinhas e tende a formar uma **bolota gigante**, que diminui
  conforme a célula encosta e come. Emite pouco feromônio. As bolotas
  grandes estão aceitas no começo; depois estudamos como evitar.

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
| desgaste `δ` | 1/1.000 por tick |
| espaçamento | 12 unidades |

```text
entrada na reserva    = 50 × 0,5 × 0,074        ≈ 1,85 / tick
reserva em equilíbrio = 1,85 / (1/1.000)        ≈ 1.850
borda                 = 2π × √(100 × 12² / π)    ≈ 425
grossura              = 1.850 / 425 ≈ 4,3 energia por unidade de borda  →  T = 200 pontos (joelho 300)
```

Com a calibração da seção 5.1, a célula de 5 mil gasta ~1.200 (24%) para
vencer a membrana da colônia de 100. Lá dentro, comendo de 25 a 100 fitos (de
46 a 92 cada, ~69 em média), ela ganha de ~1.700 a ~6.900: **ROI de 1,4× a
5,8×**, se não for engolida. Contra a proteção máxima (~3.000 de custo), só
compensa se a colônia for muito grande. Esse é o equilíbrio pedido: entrar
é caro e demorado, mas pode valer a pena.

### 7.4 O que o simulador mostrou (primeiras rodadas)

- **Os aproveitadores vencem.** Na colônia de referência (metade com
  `fM = 0,5`), depois de ~15 mil ticks o genoma médio foi para **E 82–87%,
  M 6–8%**. A grossura caiu de ~3,5 para ~1,9 enquanto a colônia crescia.
  Isso confirma o problema da seção 2.3: sem uma estratégia da colônia, ou
  sem predação forte o bastante para punir colônias finas, a membrana não
  se sustenta pela evolução.
- **Convivência.** Com 2 células de 3.764 e perfuração em 2/tick, células e
  colônias convivem. O ROI das células ficou entre **1,1× e 1,9×**: positivo,
  mas bem abaixo do ROI de hoje com fito livre (dezenas para 1). É o efeito
  esperado da membrana.
- Os números do simulador servem para ver a mecânica. A calibração de
  verdade é feita no motor, com o livro-caixa.

## 8. Livro-caixa de energia das células (o que é)

Hoje a gravação diz **quanta** energia as células têm, mas não diz **de
onde ela veio nem para onde foi**. Na seção 7, os gastos são estimados pela
fórmula, não medidos.

O livro-caixa é um extrato bancário da população: a cada amostra da
telemetria, o motor soma

- **entradas:** comeu fito, comeu célula, comeu biomassa, recebeu doação;
- **saídas:** basal, motor (nadar), mental, feromônio, sensor de comida,
  queimar membrana, doação feita, energia perdida ao morrer.

Com ele, o ROI das células vira **medida**: "a população gastou X nadando e
ganhou Y comendo fito". A calibração da membrana (seção 7) também passa a
ser conferida com números reais. Por isso ele vem primeiro no cronograma: é
pequeno, não muda a simulação e serve para todo o resto.

### 8.1 Como será feito (V6.0.0)

**Regra de ouro:** só contar, nunca mudar. A simulação fica idêntica (mesmo
hash de estado com a mesma seed), e o CI confere isso.

| Onde no motor | O que passa a ser contado |
|---|---|
| alimentação (etapa 11) | **entrada: fito** (o que entrou de fato) e **perda: teto** (o que passou do limite e se perdeu) |
| fagocitose (etapa 8) | **entrada: presa**, **saída: sucção** (custo de ativar a fagocitose) e **perda: teto** |
| doação (etapa 8) | **transferência** (sai de uma, entra na outra) e **saída: custo da doação** |
| custo de existir (etapa 9) | **saídas:** basal, nado, mental, feromônio, sensor de comida; e quanto disso é **acréscimo pela idade** (senescência) |
| mortes (etapa 10) | **perda: morte** (energia de quem morre de idade ou de fome) |
| nascimento | divisão é neutra (metade para cada); conta só o número |

- Os totais ficam no mundo (`World`) como contadores acumulados, ao lado de
  `births_total` e `deaths_total`, e vão para a amostra de telemetria e o
  `telemetria.jsonl`.
- **Fechamento:** a cada amostra, a variação da energia total das células
  é conferida contra entradas − saídas − perdas. O erro aparece na
  telemetria e precisa ser ~0. É o teste de que nada escapou da conta.
- **Interface, aba Telemetria:** um cartão "Livro-caixa" com as entradas e
  saídas por célula por tick na janela visível, o **ROI** (ganho com
  comida ÷ gasto total) e quantos ticks de vida um fito paga.
- **Gravador:** o `RESUMO.md` ganha uma seção "Livro-caixa" com os totais
  e o ROI da gravação.
- **Runs salvas:** os contadores entram no arquivo da run (versão nova do
  formato; runs antigas carregam com zero).
- **Medição:** `main` × branch na mesma execução, com estado igual e custo
  extra esperado perto de zero (somas simples).

## 9. Interface e telemetria

- **Biologia › Fitoplâncton:** limite do fito, geração no sol, desgaste da
  membrana, joelho da grossura, regeneração, tensão da membrana, adesão,
  coesão base, ruptura base, espaçamento, chance de flip por bit. O slider de tempo de vida vira o teto do gene.
  O slider de taxa de reprodução de hoje sai.
- **Biologia › Células:** intensidade da queima (`Q`), custo por ponto
  (`c`).
- **Biologia › Biomassa:** como na proposta da biomassa.
- **Rede neural:** sensor novo "contato com membrana" e motor novo
  "Queimar".
- **Camadas:** membranas; grossura por intervalo; genoma em cores (R = E,
  G = M, B = C).
- **Behavior Spotter:** "célula queimando membrana", "célula presa dentro
  da colônia".
- **Telemetria:** colônias (número, tamanho médio e maior, colônias dentro
  de colônias), grossura média, genoma médio na borda e no miolo, energia
  gasta queimando, células presas, biomassa presa e solta.
- **Livro-caixa** (seção 8).

## 10. Cronograma da V6

| Versão | Conteúdo | Por quê |
|---|---|---|
| V6.0.0 | **Livro-caixa** de energia das células | a calibração deixa de ser estimada; não muda a simulação |
| V6.0.1 | **Fito com energia e genoma de bits**: luz, 3 canais, dobro da área → divide, gene de longevidade, flip de bits, valor por tamanho, **cor pelo genoma** | a base econômica |
| V6.0.2 | **Ligações e coesão**: filho ligado, molas, atração, fissão, não se fundem, PF por colônia | a colônia passa a existir |
| V6.0.3 | **Membrana**: nós, reserva, sustentação, teto, grossura por intervalo, desenho, confinamento, colônia dentro de colônia | o "saquinho" |
| V6.0.4 | **Sensor de contato com membrana + motor Queimar** (migração do genoma das células, amarração na Baseline); empuxo × resistência pela coesão; tensão e adesão da membrana; força externa com a reação da membrana; **fagocitose pela colônia** | a defesa passa a valer |
| V6.1.0 | **Biomassa** (70% do fito morto, presa, por cima dos fitos) | reaproveita grade e ligações |
| V6.1.1 | **PF atenuado pela grossura** + relatório | pedido das 15:47 |
| V6.2.x | Otimizações | depois de medir |

## 11. Backlog (fora da V6)

- **Estratégia da colônia:** como a colônia otimiza a disposição de estoque,
  membrana e coesão. Ideias guardadas: sinais químicos de **exposição** e
  **alarme** com genes de sensibilidade (revisão 3, seção 2.4). Gene de
  vizinhança descartado.
- **Dinâmicas de sobrevivência:** velocidade pela curva A (`8/r^1,5`), custo
  do motor pela velocidade aplicada, arrasto pelo tamanho, colisão por
  massa, gradiente de PF pelo diâmetro. Mesma natureza "tamanho muda a
  eficiência" do motor Queimar.
- Carbono e oxigênio pela borda (borda cresce, miolo morre, supercolônias).
- O que a célula presa pode fazer lá dentro.
- Linhagens e genealogia; pacote do genoma com mutação na mutação (taxa de
  mutação herdada); visão pela luz; corrente em malha; temperatura; mais
  mapas.

## 12. Perguntas

**Respondidas até a revisão 5:**

- fito solto não é adotado;
- membrana por nós, com rendimento decrescente (sem teto bruto);
- colônias não se fundem;
- PF por colônia;
- perfuração por nó, com sustentação e manutenção;
- fito morto libera 70%;
- biomassa não escapa;
- membrana grossa atenua o PF;
- fito vale conforme o tamanho;
- genoma de bits com flip;
- idade por gene, com teto;
- queima por motor, com eficiência pelo tamanho;
- sensor de contato com membrana;
- amarração da Baseline por interno;
- resistência pela coesão e fagocitose pela colônia;
- perfurar leva mais da metade da vida;
- cor pelo genoma;
- livro-caixa primeiro.

**Respondidas às 16:57:** coesão = elasticidade, não grossura; C1: a
biomassa presa não some, agrupa em flóculos e tende a formar uma bolota
gigante, que diminui quando uma célula encosta e come, e emite pouco
feromônio; C3: livro-caixa aprovado (V6.0.0 em andamento).

**Respondidas na revisão 6 (16:51):** sem custo de sufocamento (a
engolida morre sem energia); tensão e adesão aprovadas; sensor de contato =
fração do perímetro; força externa com a reação da membrana; engolida morta
vira biomassa presa; o empuxo é da rede neural.

**Abertas (poucas, e nenhuma bloqueia o começo):**

| # | Pergunta | Minha recomendação |
|---|---|---|
| **C1** | A **biomassa presa** numa colônia some com o tempo ou fica lá até a membrana abrir? Os "monstros de biomassa" dependem disso | fica, sem desgaste, enquanto estiver presa; só a biomassa solta decai |
| **C2** | Na **Baseline**, a amarração "contato com membrana → interno → Queimar" deve ficar **mais forte quanto maior o contato** (engolida = queima no máximo)? | sim: é a reação de "vou morrer de qualquer jeito, queima tudo" |
| **C3** | **Aprovar a revisão 6** para fazer o merge do PR #28 e começar a V6.0.0 (livro-caixa)? | sim |

## 13. Referências de biologia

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
