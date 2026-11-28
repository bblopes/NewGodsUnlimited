# V6 — Fitoplâncton e biomassa

**Estado: revisão 4, para aprovar.** Registrada em 28/11/2026, sessão
NGU-2026-11-28-1459, falas das 15:13, 15:47 (com as imagens da célula
queimando a membrana) e 16:09. Revisões anteriores: 1 (sessão
NGU-2026-11-28-03), 2 (15:13) e 3 (15:47). Base de código: `main` na V5.1.3.

Simulador da mecânica: [poc/SIM_V6_COLONIAS.html](poc/SIM_V6_COLONIAS.html).
Ele ainda roda a perfuração da revisão 2 e será atualizado.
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
4. **Toda colônia tem membrana**, com grossura até um **teto virtual**,
   feita de **nós** (os fitos da borda) e de trechos entre eles.
5. A energia da membrana tem **dois usos**: **sustentação** (manter a
   grossura da borda toda) e **manutenção** (repor os trechos atacados).
6. A célula **empurra** a colônia, e a membrana encosta nela. A célula só
   queima se **ativar o motor novo "Queimar"** (o "ácido"). A célula grande
   chega à mesma intensidade com menos ativação e gasta menos por ponto.
7. Se o trecho zera, a célula **entra**. A colônia pode **fechar atrás dela**,
   e ela fica presa até queimar a saída ou comer a colônia toda.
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

- Genes: três **intensidades** `gE`, `gM`, `gC`, entre 0 e 1, e um gene de
  **longevidade** (idade máxima, com teto no slider de tempo de vida, como
  nas células).
- A fração de cada canal é a intensidade dividida pela soma das três. Todos
  os fitos são **a mesma espécie**: o que muda é só quanto cada um prioriza
  cada canal.
- A filha herda o genoma com variação (mutação, slider global). Assim, cada
  fito da colônia sai com uma "tarefa" um pouco diferente.
- Não há rede neural nem sinais. A **estratégia da colônia** (como ela
  otimiza a disposição de estoque, membrana e coesão) fica para depois
  (seção 11).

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

### 4.2 Reserva, sustentação, manutenção e teto

```text
reserva M  ← + Σ (energia do canal M de cada fito)
           − sustentação:  δ × M                       (desgaste contínuo)
           − manutenção:   custo de repor os intervalos queimados

grossura sem teto   T_lin = escala × M / borda      (engrossar custa mais quanto maior a borda)
grossura com teto   T     = T_máx × (1 − e^(−T_lin / T_máx))
```

- **Teto virtual:** a grossura se aproxima de `T_máx` e nunca passa dele.
  Colônia de 1.000 ou 2.000 fitos não fica com membrana infinita: depois de
  um ponto, mais energia rende pouca grossura.
- **O que importa** é a energia que a colônia dedica à membrana, dividida
  pela borda.
- **Sustentação:** sem ataque, cada intervalo fica em `T`.
- **Manutenção:** um intervalo queimado volta a `T` a uma **taxa de
  regeneração** (pontos por tick), pagando com a reserva. Ataque longo
  **drena a reserva**. Quando ela acaba, o reparo para e a membrana inteira
  afina.
- **Valores iniciais:** `T_máx = 400` pontos. A escala é ajustada para a
  colônia de referência (100 fitos, metade contribuindo) ficar com
  **T = 200**. Regeneração de 0,5 ponto por tick por intervalo.

| Colônia | T (pontos) |
|---|---|
| 25 fitos | ~120 |
| 100 fitos | ~200 |
| 400 fitos | ~300 |
| 2.000 fitos | ~380 (perto do teto) |

### 4.3 PF atenuado pela grossura

- Acima de uma grossura alta, a membrana passa a **diminuir o PF** que a
  colônia emite. Primeira versão simples: atenuação linear acima de um
  limiar, com teto.
- Depois, um **relatório** desse mecanismo: como as células passam a achar
  ou não as colônias.

### 4.4 O que a membrana segura

- Fitos, biomassa e colônias de dentro **não saem**.
- Células de fora não entram, até a membrana ser vencida.

## 5. A célula contra a membrana: o motor Queimar

Sequência (ver as imagens da fala das 15:47):

1. **Contato.** A célula encosta e **empurra** a colônia. Os nós do contato
   encostam nela (o **arco de contato**).
2. **Queima, só se ela quiser.** A rede neural da célula ganha um **motor
   novo, "Queimar"** (o "ácido"). Sem ativar, ela só encosta. Ativando, ela
   gasta energia, e os pontos queimados são **divididos entre os intervalos
   do contato**. Exemplo: 10 intervalos encostados e 200 pontos queimados
   dão 20 pontos em cada.
3. **Passagem.** Se um intervalo chega a zero, a célula **arrebenta e
   entra**. Comer membrana não dá energia.
4. **Dentro.** Ela come os fitos e a biomassa que encosta.
5. **Presa.** Sem queima, os intervalos regeneram e a colônia **fecha atrás
   dela**. Para sair, ela queima de novo, por dentro, ou come a colônia toda.

### 5.1 Tamanho: mais intensidade e mais eficiência

```text
pontos por tick   = Q × ativação × (r / R)                (intensidade)
energia por tick  = pontos por tick × c × (r / R)^−0,5     (a grande paga menos por ponto)
```

- A célula **pequena** pode chegar na intensidade de uma grande, mas
  precisa de **ativação alta** e paga mais por ponto ("arregaçar").
- A **grande** chega lá com **pouca ativação** e gasta menos.
- É a mesma natureza planejada para velocidade, sensores e emissão de PF:
  tamanho muda o que é eficiente (backlog "dinâmicas de sobrevivência").
- **Valores iniciais:** `Q = 1` ponto/tick, `c = 2` de energia por ponto
  (célula de raio R).

| Célula (energia) | Pontos/tick no máximo | Contra a regeneração de 0,5 | Ticks para vencer T = 200 | Energia gasta | % do estoque |
|---|---|---|---|---|---|
| pequena (300) | 1,2 | +0,7 | ~290 | ~630 | não consegue sozinha |
| **média (3.764)** | **2,6** | **+2,1** | **~95** | **~310** | **8%** |
| grande (20.000) | 5,6 | +5,1 | ~40 | ~190 | 1% |

A célula média passa com o custo de ~310 da conta pelo ROI (seção 7.3), em
~100 ticks.

### 5.2 Impacto na rede neural

- Um **motor novo** muda o layout do genoma das células. É uma migração como
  a do sensor de idade (V5.0.0): runs salvas e Baseline precisam ser
  convertidos (ver pergunta).
- **Sensor de gasto da queima:** cogitado e descartado em favor do motor.
  O sensor de energia que já existe mostra o efeito.
- **Sensor "comendo":** descartado.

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
grossura              = 1.850 / 425 ≈ 4,3 energia por unidade de borda  →  T = 200 pontos (com teto de 400)
```

Com a grossura de 200 e o motor Queimar da seção 5.1, a célula média
gasta ~310 para passar, uns 8% do estoque. Lá dentro ela alcança de 10 a 25
fitos (de 460 a 2.300 de energia, pelo valor por tamanho), e o **ROI fica
entre 1,5× e 7×**. A pequena não passa sozinha e a grande passa barato, mas
toda célula paga para entrar: não existe refúgio de tamanho.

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
  membrana, grossura máxima (`T_máx`), regeneração, coesão base, ruptura
  base, espaçamento, mutação. O slider de tempo de vida vira o teto do gene.
  O slider de taxa de reprodução de hoje sai.
- **Biologia › Células:** intensidade da queima (`Q`) e custo por ponto
  (`c`).
- **Biologia › Biomassa:** como na proposta da biomassa.
- **Rede neural:** motor novo "Queimar".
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
| V6.0.1 | **Fito com energia e genoma**: luz, 3 canais, dobro da área → divide, gene de longevidade, mutação, valor por tamanho | a base econômica |
| V6.0.2 | **Ligações e coesão**: filho ligado, molas, atração, fissão, não se fundem, PF por colônia | a colônia passa a existir |
| V6.0.3 | **Membrana**: nós, reserva, sustentação, teto, grossura por intervalo, desenho, confinamento, colônia dentro de colônia | o "saquinho" |
| V6.0.4 | **Motor Queimar** e célula × membrana: empurrar, contato, queima por intervalo, entrar, ficar presa (migração do genoma das células) | a defesa passa a valer |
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

**Respondidas até a revisão 4:**

- fito solto não é adotado;
- membrana sempre presente, com teto e por nós;
- colônias não se fundem;
- PF por colônia;
- perfuração por intervalo, com sustentação e manutenção;
- a célula entra e pode ficar presa;
- fito morto libera 70%;
- biomassa não escapa;
- membrana grossa atenua o PF;
- fito vale conforme o tamanho;
- idade por gene, com teto;
- mutação global e genoma simples;
- queima por motor, com eficiência pelo tamanho;
- livro-caixa primeiro.

**Abertas:**

| # | Pergunta | Minha recomendação |
|---|---|---|
| **A1** | A filha sai **quase igual** à mãe (variação pequena, ex.: ±4%) ou **bem sorteada** ("randomizada com a tarefa")? | quase igual: a colônia vira família e a seleção funciona; sorteio forte apaga o que funcionou |
| **A2** | Os **nós** da membrana são os próprios **fitos da borda**? (seção 4.1) | sim: a membrana se move com a colônia e não precisa de outra estrutura |
| **A3** | **Teto da grossura** em 400 pontos, com a colônia de 100 em 200? | sim, para começar |
| **A4** | O motor Queimar entra na **Baseline** já ligado ("encostou numa membrana → queima") ou só aparece por evolução? | ligação fraca na Baseline, para a evolução ter de onde partir |
| **A5** | **Tempo para vencer a membrana:** a célula média leva ~100 ticks (seção 5.1). Está bom, ou você quer mais demorado? | ~100 ticks |
| **A6** | Confirma que os **sinais de exposição e alarme** ficam para a "estratégia da colônia", fora da V6? | sim |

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
