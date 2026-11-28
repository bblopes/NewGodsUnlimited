# V6 — Fitoplâncton e biomassa

**Estado: visão nova, para aprovar.** Registrada em 28/11/2026 (sessão
NGU-2026-11-28-03, falas das 14:29 e 14:47). Base de código: `main` na
V5.1.3. Este documento serve de ponto de partida para continuar a conversa em
outro lugar.

POC da aparência: [poc/POC_COLONIA_FITOPLANCTON.html](poc/POC_COLONIA_FITOPLANCTON.html)
(abra no navegador). Proposta anterior da biomassa, ainda válida no que não
for mudado aqui: [PROPOSTA_BIOMASSA.md](PROPOSTA_BIOMASSA.md).

## 0. Onde paramos (para quem chega agora)

- **V5 - Funções novas** termina na **V5.1.3**: sensor de idade e Baseline,
  gravador de sessão, Behavior Spotter, abas Física e Mapa, tema claro,
  presets de mapa, runs salvas, sol contínuo com pincel, presets de sol e de
  construção, correntes Redemoinho e Circular, e a tabela de luz por casa
  (sessão 1,16–1,23× mais rápida). Os `.exe` estão em
  `2 - Versões de teste\V5 - Funções novas\`.
- **V6 - Fitoplâncton e biomassa** (decisão do Bruno, 28/11): revitalizar o
  fitoplâncton (colônias com membrana) e criar a biomassa.
- **V7: não decidida.** Itens guardados no backlog (seção 8).
- Método de trabalho: skills `ngu-coworking` (código e entregas) e
  `segundo-cerebro` (bruto, diário e progresso em `D:\Bruno\Times New Ramming\_cerebro`).
  Pasta de trabalho: `D:\Bruno\Times New Ramming\ECOSSYSTEM`.

## 1. A ideia, nas palavras do Bruno (resumida)

- O fitoplâncton passa a viver em **colônias**: cresce grudadinho, sem nadar.
  Ele só tem "indecisão" (um tremor pequeno; ver pergunta P1).
- Toda colônia fica dentro de uma **membrana**, como um saquinho de ervilha:
  bolinhas verdes dentro de uma mancha verde-clara com borda.
- Os fitos **gastam um pouco da própria energia** para emitir e manter a
  membrana. Todos os de dentro pagam a manutenção.
- Fito que morre dentro da colônia vira **biomassa que fica presa ali**. O
  fito não come biomassa.
- A célula que quer comer precisa **gastar energia para perfurar a
  membrana**. Comer membrana não dá energia; o que dá energia são os fitos.
  À medida que ela perfura, a borda da membrana vai entrando para dentro.
- Não existe "refúgio de tamanho": **toda** célula gasta energia para romper
  a membrana. Esse é o mecanismo de proteção do fitoplâncton.
- A corrente age como hoje. O que segura a colônia é um **coeficiente de
  aproximação** entre os fitos de dentro. Onde eles se afastam demais, a
  membrana fura e a colônia se divide (fissão). Duas coisas deformam a
  colônia: a corrente e uma célula comendo pela borda.
- **Fito do miolo se multiplicar menos: hoje não.** Fica para quando houver
  carbono e oxigênio (seção 7).
- Agrupar os fitos em colônias é também uma **oportunidade de otimização**:
  tratar a colônia como uma entidade só (seção 5).

## 2. Como eu faria (visão técnica)

### 2.1 A membrana é a borda de um campo de coesão

Em vez de simular a membrana como uma linha de pontos, que é cara e frágil,
ela sai de um **campo de coesão numa malha**:

```text
coesão(ponto) = Σ  núcleo(distância até cada fito próximo)  −  dano(ponto)
membrana       = a linha onde coesão = limiar
dentro         = coesão ≥ limiar
```

- Cada fito soma um "morrinho" de coesão em volta de si, com alcance curto
  (alguns raios de fito). É a técnica de *metaballs*.
- Fitos próximos somam os morrinhos e formam uma região contínua: a colônia.
  A borda dessa região é a membrana, e ela envolve os fitos sozinha, no
  formato do grupo, como no desenho.
- **Fissão sai de graça:** se dois grupos de fitos se afastam, a coesão entre
  eles cai abaixo do limiar, e a membrana se divide em duas. Não é preciso
  código especial para "romper ligação".
- **Furo da célula:** o `dano` é uma segunda malha. A célula perfurando soma
  dano no ponto onde encosta. A coesão ali cai, a borda recua para dentro, e
  os fitos que ficam do lado de fora passam a poder ser comidos.
- **Regeneração:** o dano diminui devagar com o tempo. É a manutenção paga
  pelos fitos (2.4).
- A malha tem o tamanho da malha do mapa ou da química (a decidir na
  medição). Só as casas perto de fitos são atualizadas.

### 2.2 Coesão física: o "coeficiente de aproximação"

O campo diz onde está a membrana. Para os fitos ficarem juntos, cada par de
vizinhos próximos tem uma mola:

```text
distância < espaçamento    → empurra (não se sobrepõem)
espaçamento < d < ruptura  → puxa, com força = coesão × (d − espaçamento)
d > ruptura                → nada (já estão em colônias diferentes)
```

- A corrente continua agindo em cada fito. Se ela puxa partes da colônia em
  sentidos diferentes (cisalhamento) com mais força que a coesão, a colônia
  estica, a distância passa da ruptura e ela se divide. Na POC isso
  acontece com a colônia de baixo.
- Os vizinhos saem de uma grade, então o custo é linear no número de fitos.
- Fito sozinho é uma colônia de um: tem a própria membrana pequena.

### 2.3 Crescimento

- O filho nasce **encostado** no pai, a uma distância de um espaçamento, e
  entra na colônia (é a "divisão sem separação" das colônias reais).
- O limite de densidade que já existe continua valendo, para a colônia não
  crescer sem fim.

### 2.4 Custo da membrana

O fito hoje não tem energia própria: a "energia" dele é o tempo de vida. Há
dois níveis possíveis:

| Nível | Como | Prós e contras |
|---|---|---|
| N1 (recomendado para começar) | a manutenção **encurta a vida**: cada fito da colônia envelhece um pouco mais rápido | barato e simples; não muda o valor do fito para quem come |
| N2 (depois) | o fito ganha **energia interna**: a luz carrega, a manutenção gasta, morre se zerar ou se ficar velho | mais realista, prepara carbono e oxigênio; mais caro e muda mais regras |

Proposta para o custo: proporcional à **parte da borda que cabe a cada
fito**. Colônia grande tem pouca borda por fito (perímetro cresce mais devagar
que a área), então cada um paga menos. Isso dá uma vantagem natural a viver
em colônia, sem precisar programar a vantagem.

### 2.5 Células comendo

- A membrana funciona como **barreira para a célula**: encostada nela, a
  célula não entra.
- A cada tick encostada e "empurrando" para dentro, a célula **gasta energia
  ativa** e soma dano naquele ponto da membrana. Membrana não dá energia.
- Quando o dano abre o ponto, o fito que ficou exposto é comido do jeito
  normal (contato) e dá a energia de sempre.
- A resistência da membrana (dano por tick, energia por tick, regeneração)
  vira controle e precisa ser calibrada observando (ver pergunta P4).
- A célula não precisa de sensor novo: a visão vê fitos e colônias, e o
  sensor de energia mostra se compensa.

### 2.6 Morte dentro da colônia e biomassa

- Fito que morre dentro da membrana vira biomassa **presa ali dentro**. Fito
  não come biomassa.
- Quando uma célula abre a membrana, a biomassa daquela região fica
  acessível como qualquer biomassa (P5).
- A biomassa segue a proposta anterior, com as decisões de 28/11:
  - **D1:** a energia que sobra quando o predador está no teto vira biomassa;
  - **D2:** a corrente arrasta menos as bolotas grandes (mesma compensação de
    tamanho das células);
  - **D4:** a mordida é proporcional ao tamanho da célula, e ela só come
    enquanto continua encostando (teste de colisão a cada tick);
  - **D6:** marrom;
  - **D3 (gravidade atravessa paredes?):** sem resposta; recomendação "sim"
    na primeira versão.
- O sensor de contato que existe é de célula com célula. Comer biomassa usa
  só o teste de colisão.

### 2.7 Aparência (ver a POC)

- Fito: bolinha verde com um brilho pequeno.
- Colônia: miolo verde-claro translúcido e borda verde-limão mais forte.
- Furo: a borda some no ponto perfurado e volta a fechar devagar.
- Biomassa: marrom.
- Precisa funcionar nos temas dia e noite. A POC já tem os dois.
- Na interface real, a malha de coesão é desenhada no próprio navegador a
  partir das posições dos fitos e de uma malha de dano enviada pelo motor.
  Assim o motor não manda o contorno a cada quadro.

## 3. O que muda para o fitoplâncton no motor

| Hoje | V6 |
|---|---|
| partícula solta, levada pela corrente | membro de colônia, com mola de coesão e tremor |
| filho nasce num raio aleatório | filho nasce encostado |
| vida = base × luz | vida = base × luz − manutenção da membrana (N1) |
| morre e some | morre e vira biomassa presa na colônia |
| qualquer célula encostada come | só come o fito exposto; antes precisa perfurar |

## 4. Interface

- **Biologia › Fitoplâncton:** coesão, espaçamento, ruptura, custo da
  membrana, resistência da membrana, regeneração.
- **Biologia › Biomassa:** rendimento, gravidade, alcance, mordida (já
  propostos).
- **Camadas:** ver membranas; ver malha de coesão (diagnóstico).
- **Behavior Spotter:** uma detecção nova, "célula perfurando membrana".
- **Telemetria:** número de colônias, tamanho médio e maior, fitos por
  colônia, energia gasta perfurando, biomassa presa e solta.

## 5. Desempenho

O Bruno já previu: vai precisar de muita otimização. O plano:

1. **Medir antes:** benchmark com colônias e sem, no cenário sessão.
2. **Grade de vizinhança única** para coesão dos fitos, fusão e gravidade da
   biomassa, e contato das células. Uma estrutura só, refeita uma vez por
   tick.
3. **Campo de coesão incremental:** só recalcular as casas perto de fitos
   que se moveram.
4. **Colônia como entidade (estudo):** quando a colônia está estável (sem
   furo, sem cisalhamento forte), mover todos os membros juntos com uma
   corrente lida no centro da colônia e pular as molas internas. Isso muda o
   resultado da simulação, então vira decisão com medição de comportamento.
   Também dá para emitir o PF por colônia em vez de por fito.
5. O teto de densidade que já existe limita o pior caso.

## 6. Cronograma proposto da V6

| Versão | Conteúdo | Por quê |
|---|---|---|
| V6.0.0 | Aparência: membranas desenhadas em volta dos grupos de fito atuais (só visual, regra igual) | ver o visual cedo, sem mexer na simulação |
| V6.0.1 | Colônias: filho encostado, mola de coesão, fissão pela distância, tremor | a mecânica central |
| V6.0.2 | Membrana como barreira: perfurar gasta energia, malha de dano, regeneração | a defesa do fito |
| V6.0.3 | Custo da membrana (N1) | a membrana passa a ter preço |
| V6.1.0 | Biomassa (proposta anterior + decisões de 28/11) com biomassa presa na colônia | reaproveita a grade da V6.0.1 |
| V6.1.1 | Livro-caixa de energia (se aprovado) | valida o balanço |
| V6.2.x | Otimizações (colônia como entidade, PF por colônia) | depois de medir o custo real |

## 7. Anotado para depois (não entra na V6)

- **Carbono e oxigênio:** a colônia troca pela borda. Na borda os fitos se
  multiplicam mais, no miolo menos. O ciclo esperado: colônias crescem pelas
  bordas, o miolo morre e vira biomassa, e surgem "supercolônias" em anel.
- **Energia interna do fito (N2),** se carbono e oxigênio entrarem.

## 8. Backlog depois da V6 (V7 não decidida)

- Linhagens, genealogia e gráfico de rio (aprovados antes, sem versão agora).
- **Pacote do genoma, com mutação na mutação:** um trecho do DNA controla
  quanto outros trechos mutam. A linhagem herda isso, e trechos diferentes do
  genoma passam a ter graus de mutação diferentes. Proposta em matriz já
  registrada em `PROPOSTA_MUTACAO_ADAPTATIVA.md`. O Bruno lembrou que também
  falta algo mais nessa linha, ainda a recuperar.
- Visão limitada pela luz (simples).
- Corrente em malha (desempenho, muda o resultado).
- Temperatura, custo térmico e sol vivo.
- Mais mapas embutidos.

## 9. Perguntas em aberto

| # | Pergunta | Minha recomendação |
|---|---|---|
| P1 | "Indecisão" é um tremor aleatório pequeno, sem nado? | Sim: tremor de ~0,1 unidade por tick, só visual e anti-empilhamento |
| P2 | Custo da membrana em vida (N1) ou energia interna (N2)? | N1 agora, N2 junto com carbono e oxigênio |
| P3 | O custo é por fito igual, ou pela borda que cabe a cada um? | pela borda (colônia grande fica mais barata por fito) |
| P4 | Resistência da membrana: quanto custa perfurar? | começar com o custo de ~2 ticks de metabolismo por tick perfurando; calibrar |
| P5 | Biomassa presa sai quando a membrana abre? | sim, a parte exposta fica acessível |
| P6 | A membrana bloqueia outras coisas (biomassa de fora, outras colônias)? | duas colônias que se tocam se fundem; biomassa de fora não entra |
| P7 | O PF continua por fito ou passa a ser por colônia? | por fito na V6.0.x; por colônia como otimização na V6.2 |
| P8 | Gravidade da biomassa atravessa parede (D3)? | sim na primeira versão |

## 10. Referências de biologia

- Colônias de Microcystis por divisão (células continuam grudadas) ou por
  adesão; no ambiente natural, predomina a expansão clonal.
  Xiao, Li & Reynolds (2018), *Biological Reviews*,
  https://pubmed.ncbi.nlm.nih.gov/29473286/ ;
  https://pmc.ncbi.nlm.nih.gov/articles/PMC10996927
- A "cola" é a camada de substâncias poliméricas extracelulares (EPS);
  colônias por divisão são mais fortes que as por agregação; o fluxo da água
  fragmenta e agrega colônias. Sinzato et al., *eLife*,
  https://elifesciences.org/articles/103503 (preprint:
  https://arxiv.org/abs/2407.21115)
- Colônia como defesa induzida contra predadores no Phaeocystis, com custo
  de alocação (cresce mais devagar):
  https://int-res.com/abstracts/ame/v27/n3/p261-273 ;
  https://pmc.ncbi.nlm.nih.gov/articles/PMC1965544 ;
  https://www.ncbi.nlm.nih.gov/pmc/articles/PMC4455181/
- Cadeias de diatomáceas e acesso a nutrientes: Pahlow, Riebesell &
  Wolf-Gladrow (1997), *Limnology and Oceanography*,
  https://oceanrep.geomar.de/id/eprint/2199
- Vantagens e desvantagens da vida colonial no Trichodesmium (revisão):
  https://par.nsf.gov/servlets/purl/10437789
