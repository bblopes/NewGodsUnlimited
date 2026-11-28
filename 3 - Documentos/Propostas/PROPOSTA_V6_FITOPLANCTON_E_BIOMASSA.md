# V6 — Fitoplâncton e biomassa

**Estado: revisão 3, para aprovar.** Registrada em 28/11/2026, sessão
NGU-2026-11-28-1459, falas das 15:13 e 15:47, com as imagens da célula
queimando a membrana. Revisões anteriores: 1 (sessão NGU-2026-11-28-03) e 2
(15:13). Base de código: `main` na V5.1.3.

Simulador da mecânica: [poc/SIM_V6_COLONIAS.html](poc/SIM_V6_COLONIAS.html).
Ele ainda roda a perfuração da revisão 2 e será atualizado com a 3.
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
4. **Toda colônia tem membrana**, de grossura variável.
5. A energia da membrana tem **dois usos**: **sustentação** (manter a
   grossura da borda toda) e **manutenção** (repor os trechos atacados).
6. A célula **empurra** a colônia, a membrana encosta nela e a célula
   **queima o trecho de contato**. É a corrida: mastigação da célula ×
   regeneração da colônia.
7. Se o trecho zera, a célula **entra**. A colônia pode **fechar atrás dela**,
   e ela fica presa até mastigar a saída ou comer a colônia toda.
8. Fito morto libera **70%** da energia como biomassa, que fica presa na
   colônia e pode ficar por cima dos fitos.
9. Membrana muito grossa **atenua o PF** da colônia (versão simples
   primeiro, relatório depois).
10. Os números saem do **ROI das células** da run 847291530.

## 2. O fito

### 2.1 Energia e vida

- Geração por tick: `G_sol × luz(casa)`. Na sombra (luz basal 0,1), ele gera
  10% do que geraria no sol.
- **Vida:** termina por idade ou porque alguém o comeu. O teto de idade é
  o slider de tempo de vida (×1,5 no sol, como hoje). *Opção (Q4):* um gene
  de longevidade no fito, como o das células, limitado pelo slider.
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

- Três prioridades: `gE`, `gM`, `gC`, entre 0 e 1. A fração de cada canal é
  a prioridade dividida pela soma das três. Todos os fitos são **a mesma
  espécie**: o que muda é só quanto cada um prioriza cada canal.
- O filho herda o genoma com uma pequena variação (mutação; ver Q5).
- Não há rede neural.

### 2.4 Resposta química: a colônia se otimiza sem decidir

**O problema que o simulador mostrou.** Com prioridades fixas, os fitos
que põem pouco em membrana se reproduzem mais e tomam conta da colônia
(seção 7.4). A membrana some aos poucos.

**A proposta**, no lugar do "gene de vizinhança": cada fito sente dois
sinais químicos simples, e o genoma diz **quanto ele reage** a cada um.

| Sinal | O que o fito sente | Como se calcula |
|---|---|---|
| **Exposição** | "estou encostado no meio externo" | 1 se o fito está na borda da colônia (tem lado sem vizinho), 0 no miolo |
| **Alarme** | "a membrana perto de mim está sendo atacada" | sobe nos fitos perto de um trecho queimado e se espalha pelas ligações, diminuindo a cada salto |

```text
prioridade de membrana efetiva = gM + sExp × exposição + sAlm × alarme
prioridade de estoque efetiva  = gE − (mesma quantia, sem ficar negativa)
```

- `sExp` e `sAlm` são **dois genes de sensibilidade** herdados. Um fito com
  `sExp` alto põe mais em membrana quando está na borda. Um com `sAlm` alto
  desvia energia para a membrana quando ela é atacada.
- **Ninguém decide.** É uma reação química fixa, como uma planta que fecha
  os poros no calor. A evolução ajusta as sensibilidades. Colônias cujas
  linhagens reagem bem resistem mais e deixam mais filhos.
- Resultado esperado: na **borda**, mais membrana; no **miolo**, mais
  estoque. Durante um **ataque**, a colônia toda desvia energia para o
  reparo. É a "otimização da disposição" que você pediu.
- Fica como pergunta Q3 (aprovar os dois sinais).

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

### 4.1 Reserva, sustentação e manutenção

```text
reserva M  ← + Σ (energia do canal M de cada fito)
           − sustentação:  δ × M                         (desgaste contínuo)
           − manutenção:   custo de repor os trechos atacados

grossura alvo T (em pontos) = escala × M / borda
```

- **Sustentação:** sem ataque, a reserva chega a um equilíbrio, e a
  grossura da borda toda fica em `T`.
- **Manutenção:** cada trecho da borda tem a sua grossura. Um trecho
  queimado volta a `T` a uma **taxa de regeneração** (pontos por tick),
  pagando com a reserva. Ataque longo **drena a reserva**: quando ela acaba,
  o reparo para e a membrana inteira afina.
- A grossura cresce com a raiz do tamanho da colônia: colônia grande é muito
  mais difícil de furar.
- **Escala:** a colônia de referência (100 fitos, metade contribuindo) fica
  com **T = 200 pontos**, o seu exemplo.

### 4.2 PF atenuado pela grossura

- Acima de uma grossura alta, a membrana passa a **diminuir o PF** que a
  colônia emite. Primeira versão simples: atenuação linear acima de um
  limiar, com teto.
- Depois, um **relatório** desse mecanismo: como as células passam a achar
  ou não as colônias.

### 4.3 O que a membrana segura

- Fitos, biomassa presa e colônias de dentro não saem.
- Células de fora não entram, até a membrana ser vencida.

## 5. A célula contra a membrana

Sequência (ver as imagens da fala das 15:47):

1. **Contato.** A célula encosta e **empurra** a colônia. A membrana se
   amolda e encosta nela num **arco de contato**.
2. **Queima.** No arco de contato, a célula tira **`mastigação` pontos por
   tick** da grossura e paga **energia por ponto**. A colônia repõe o trecho
   a **`regeneração` pontos por tick**, pagando com a reserva.
3. **Passagem.** Se o trecho chega a zero numa largura do tamanho da
   célula, ela **arrebenta e entra**. Comer membrana não dá energia.
4. **Dentro.** A célula come os fitos e a biomassa que encosta.
5. **Presa.** Como ela parou de queimar, o trecho regenera e a colônia
   **fecha atrás dela**. Para sair, ela queima a membrana de novo, por
   dentro, ou come a colônia toda.

**Seu exemplo em números:** T = 200, mastigação 20/tick, regeneração 5/tick.

```text
tempo para passar   = 200 / (20 − 5)          ≈ 13 ticks
pontos queimados    = 13 × 20                  ≈ 267
custo para a célula = 267 × 1,2 energia/ponto  ≈ 320   (≈ 8% da célula média)
custo para a colônia= 13 × 5 pontos repostos, pagos com a reserva
```

O custo de ~320 bate com a conta da revisão 2 (seção 7.3), então a célula
média passa com ROI positivo.

**Atenção à escala do tempo:** 13 ticks no motor é muito pouco (a célula
anda até 8 unidades por tick). Para durar "muitos ticks", com o mesmo custo
total, basta dividir por 10: mastigação 2 e regeneração 0,5 dão ~130 ticks.
Pergunta Q6.

A **mastigação** pode ser igual para todas, crescer com o tamanho da célula
ou, mais tarde, virar motor ou gene. Na V6, proponho que cresça com o
tamanho, como a mordida da biomassa (D4).

## 6. Biomassa

- Segue a `PROPOSTA_BIOMASSA.md` com as decisões de 28/11 (D1 excedente do
  predador, D2 arrasto menor nas grandes, D4 mordida proporcional e só
  encostando, D6 marrom, D3 gravidade atravessa paredes).
- **Fito morto libera 70%** da energia dele como biomassa, a mesma regra
  das células. A energia do fito é o estoque mais a parte dele na reserva
  da membrana.
- Dentro da colônia, a biomassa fica **presa**, anda com a corrente junto
  com os fitos e **pode ficar por cima deles** (coexistem no mesmo lugar).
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
grossura              = 1.850 / 425 ≈ 4,3 energia por unidade de borda  →  T = 200 pontos (escala ≈ 46)
```

| Célula | Energia | Custo para passar (T = 200, 20/5, 1,2/ponto) | % do estoque | Ganho provável lá dentro | ROI |
|---|---|---|---|---|---|
| pequena | 300 | ~320 | >100% (não consegue) | — | — |
| **média** | **3.764** | **~320** | **8%** | 10–25 fitos | **~3–7×** |
| grande | 20.000 | ~320 | 2% | colônia toda | alto |

Com custo por ponto fixo, a célula pequena não consegue passar, e a grande
passa fácil. Se a **mastigação crescer com o tamanho**, a grande passa mais
rápido, mas o custo total em pontos é o mesmo. Isso é coerente com "não
existe refúgio de tamanho": todo mundo paga o mesmo preço para entrar.

Como a grossura escala com a colônia:

| Colônia | T (pontos) | Custo para a célula média passar |
|---|---|---|
| 25 fitos | ~100 | ~160 |
| 100 fitos | ~200 | ~320 |
| 400 fitos | ~400 | ~640 |

### 7.4 O que o simulador mostrou (primeiras rodadas)

- **Os aproveitadores vencem.** Na colônia de referência (metade com
  `fM = 0,5`), depois de ~15 mil ticks o genoma médio foi para **E 82–87%,
  M 6–8%**. A grossura caiu de ~3,5 para ~1,9 enquanto a colônia crescia.
  Isso confirma o problema da seção 2.4: sem a resposta química (Q3), ou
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

## 9. Interface e telemetria

- **Biologia › Fitoplâncton:** limite do fito, geração no sol, desgaste da
  membrana, escala da grossura, regeneração, coesão base, ruptura base,
  espaçamento, mutação. O slider de taxa de reprodução de hoje sai.
- **Biologia › Células:** mastigação e energia por ponto.
- **Biologia › Biomassa:** como na proposta da biomassa.
- **Camadas:** membranas; grossura por trecho; genoma em cores (R = E,
  G = M, B = C); sinais de exposição e alarme.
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
| V6.0.1 | **Fito com energia e genoma**: luz, 3 canais, dobro da área → divide, vida, mutação | a base econômica |
| V6.0.2 | **Ligações e coesão**: filho ligado, molas, atração, fissão, não se fundem, PF por colônia | a colônia passa a existir |
| V6.0.3 | **Membrana**: reserva, sustentação, grossura por trecho, desenho, confinamento, colônia dentro de colônia | o "saquinho" |
| V6.0.4 | **Célula × membrana**: empurrar, arco de contato, mastigação × regeneração, entrar, ficar presa | a defesa passa a valer |
| V6.0.5 | **Resposta química** (exposição e alarme), se aprovada (Q3) | a colônia se otimiza |
| V6.1.0 | **Biomassa** (70% do fito morto, presa, por cima dos fitos) | reaproveita grade e ligações |
| V6.1.1 | **PF atenuado pela grossura** + relatório | pedido das 15:47 |
| V6.2.x | Otimizações | depois de medir |

## 11. Backlog (fora da V6)

- **Dinâmicas de sobrevivência:** velocidade pela curva A (`8/r^1,5`), custo
  do motor pela velocidade aplicada, arrasto pelo tamanho, colisão por
  massa, gradiente de PF pelo diâmetro.
- Carbono e oxigênio pela borda (borda cresce, miolo morre, supercolônias).
- O que a célula presa pode fazer lá dentro (ideia das 15:47: "depois a
  gente pensa").
- Linhagens e genealogia; pacote do genoma com mutação na mutação; visão
  pela luz; corrente em malha; temperatura; mais mapas.

## 12. Perguntas

**Já respondidas.**

- Q2: fito solto não é adotado.
- Membrana sempre presente.
- Colônias não se fundem.
- PF por colônia.
- Perfuração por trecho, com sustentação e manutenção.
- A célula entra e pode ficar presa.
- Fito morto libera 70%.
- Membrana grossa atenua o PF.

**Abertas, reescritas em linguagem direta:**

| # | Pergunta | Exemplo | Minha recomendação |
|---|---|---|---|
| **Q1** | Quando uma célula come um fito, **quanto de energia ela ganha?** | Hoje é sempre 92 (slider Comida). Agora o fito engorda antes de dividir. Ele vale **sempre 92**, ou vale **conforme o tamanho**, isto é, recém-dividido vale menos e gordo vale mais? | conforme o tamanho: entre 46 (recém-dividido) e 92 (pronto para dividir), assim a energia se conserva |
| **Q3** | Aprovar os **dois sinais químicos** (exposição e alarme) com dois genes de sensibilidade? (seção 2.4) | Fito na borda põe mais em membrana; quando a membrana é queimada, os fitos perto desviam energia para o reparo | sim, como V6.0.5, depois da membrana funcionar |
| **Q4** | A **idade máxima** do fito é igual para todos (slider) ou vem de um **gene**, com teto no slider? | Como as células, que já têm um gene de longevidade | gene, com teto no slider |
| **Q5** | Mutação: **quanto o filho pode sair diferente do pai** fica num slider global por enquanto? | Mutação 0,04 = cada prioridade do filho varia uns 4% para mais ou para menos | sim, global; decidir a herdada depois, quando você pensar o modelo das colônias |
| **Q6** | A corrida célula × membrana dura **~13 ticks** (20/5, o seu exemplo) ou **~130 ticks** (2/0,5, o mesmo custo)? | 13 ticks passa num piscar na velocidade normal | 2/0,5 (~130 ticks) |
| **Q7** | A **mastigação** cresce com o tamanho da célula? | Célula grande queima mais rápido, mas o custo em pontos é o mesmo | sim |
| **Q8** | Começar pelo **livro-caixa** (seção 8)? | | sim |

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
