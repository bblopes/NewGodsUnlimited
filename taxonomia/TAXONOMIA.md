# Taxonomia das baterias do NGU

Escrito pelo Claude em 19/12/2026 (revisão 2: Fenômenos Mistura e Precisão e Prova Mann-Whitney/Spearman, vindos do estudo Falcão-Pombo). É o padrão para montar, nomear, ler e guardar baterias de teste. Vale para as baterias antigas (BAT-0001 a 0037, classificadas no fim) e para toda bateria nova do loop assíncrono.

Arquivos desta pasta:
- `TAXONOMIA.md`: este texto (método + catálogo).
- `catalogo.json`: as 39 baterias classificadas, uma entrada por bateria.
- `classificar.py`: refaz o catálogo a partir das baterias (`python3 -I classificar.py <pasta laboratorio> catalogo.json`). Bateria que já traz o bloco `taxonomia` é lida dele; as antigas usam a tabela embutida.

## A ideia em uma frase

Toda bateria responde a cinco perguntas, e cada resposta tem um nome curto: **em que mundo** (Bioma), **que gesto** de experimento (Família), **qual botão** do mundo foi mexido (Eixo), **o que olhamos** (Fenômeno) e **com que conta provamos** (Prova). Depois de rodar, ganha um **Veredito** sobre a previsão e um **Selo** que diz quanto acreditar nela.

Assim, uma bateria se lê numa linha: *"BAT-0030 · Censo de Predação na Âncora 1000, olhando Regime, provado por k/n reprodutoras. Errou a previsão. Selo Firme."*

## 1. Bioma: a condição de mundo salvável

O Bioma é o mundo que a bateria usa, pronto para reaproveitar. Tem uma **base** e **modificadores**.

| Base | Placa | Fundadoras | Colônias de fito | Situação |
|---|---|---|---|---|
| Ilha 300 | 300 | 1 | 1 | Inviável: uma fundadora é loteria. Não usar. |
| Lagoa 600 | 600 | 5 | 40 | Inviável como montada (BAT-0004). |
| **Âncora 1000** | 1.000 | 20 | 40 | **A régua.** Regras de fábrica, células entram com 100 fitos, aquecimento 100. 139–189 células, ruído ±12%. |
| Planície 1500 | 1.500 | 45 | 90 | Estável; usada para o sol que anda. |
| Continente 2000 | 2.000 | 80 | 160 | 6 de 6 placas vivas e canibais. A mais estável. |

Sufixo `· regras 'muito bom'` marca as baterias antigas que usavam as regras daquela run (sol 9%, divisão mínima 600, perda 20%, colônia mínima 30).

Modificadores (só os botões que saem do padrão da base):

| Sigla | Campo no motor | Padrão da Âncora |
|---|---|---|
| PRED | `dc_phago` (custo de fagocitar) | 0,4 |
| SENSOR | `dc_sensor` (custo por leitura) | 0,0015 |
| MENTE | `mental` (custo de pensar) | 0,0025 |
| DIV-MIN / DIV-PERDA | `min_repro` / `dc_division` | 120 / 0,05 |
| SOL / MANCHA / SOL-ERRANTE | `sun_intensity` / `sun_spot_radius` / `sun_drift_speed` | 1 / sem mancha / parado |
| MEMBRANA | `membrane_min_colony` | 8 |
| FITO-VALOR | `food_energy` | 50 (**campo morto**, ver Lacunas) |

Código de mundo: `Âncora 1000 + PRED 3.0`, `Planície 1500 + SOL-ERRANTE 0.1 MANCHA 450`. É gerado sozinho pelo `classificar.py` e serve de nome para salvar o mundo como preset.

## 2. Família: o gesto do experimento

| Família | O que faz | Regra mínima | Exemplos |
|---|---|---|---|
| **Régua** | Mede o ruído de um mundo sem mexer nada. Toda comparação depende de uma Régua. | ≥4 seeds | 0008, 0016, 0022 |
| **Sonda** | Primeira olhada barata. Só aponta onde olhar; nunca conclui. | 1–2 seeds por condição | 0011–0015 |
| **Duelo** | A contra B, com as **mesmas seeds** dos dois lados (pareado). | ≥4 seeds, 2 condições | 0018, 0019, 0028 |
| **Varredura** | Um botão em vários valores para achar onde o efeito vira. | ≥4 seeds por valor | 0020, 0024, 0027, 0029 |
| **Censo** | Uma condição, muitas seeds, para contar com que frequência cada desfecho aparece. | ≥8 seeds | 0017, 0030 |
| **Réplica** | Repete outra bateria com **seeds novas**. Única forma de passar de Indício a Firme. | mesmas condições, seeds nunca usadas | 0025, 0034, 0037 |
| **Esticada** | Repete uma condição já vista a 300 mil ticks ou mais. Testa se o efeito dura. | mesmas seeds, ticks ×3 | 0026, 0031, 0035 |

Marcador extra **controle emprestado**: o lado de controle não roda de novo, vem de outra bateria com as mesmas seeds. É válido porque o motor é determinístico (mesma seed, mesmo hash), e economiza metade da bateria (0033, 0036, 0037).

## 3. Eixo: o botão do mundo

**Predação** (custo de comer outra célula), **Luz** (intensidade, mancha, sol que anda), **Mente** (custo de sensor e de pensar), **Divisão** (mínimo e perda), **Escala** (tamanho da placa), **Fito** (valor e membrana), **Base** (nada mexido).

## 4. Fenômeno: o que olhamos

| Fenômeno | Indicador | Leitura |
|---|---|---|
| **Sobrevivência** | placas vivas no último tick | k de n vivas |
| **População** | células no último tick | média e faixa entre seeds |
| **Regime** | Reproduzir % + células + causa de morte | **Canibal**: 80–200 células, Reproduzir <15%, morre de fagocitose. **Reprodutor**: 600–1.000 células, Reproduzir >90%, morre de fome. |
| **Cérebro** | sensores lidos e nós ativos por célula | média e diferença por seed |
| **Degeneração** | Reproduzir ligado % | sobe = célula vira só reprodução |
| **Mortes** | fração por fagocitose, fome, idade | proporções |
| **Mistura** | `motores[2]` do `indicadores.jsonl` = fração de células com Fagocitar ligado | fração de falcões na placa ao longo do tempo |
| **Precisão** | mortes por fagocitose ÷ célula-ticks com Fagocitar ligado | eficiência da predação; medida direta de "inteligência que paga" |

## 5. Prova: a conta que confirma

| Prova | Quando usar | Regra de decisão |
|---|---|---|
| **k/n** (vivas ou reprodutoras) | desfecho sim/não por placa | Diferença entre condições de pelo menos 3 placas em 8. |
| **Média contra a Régua** | população | Diferença <15% da Âncora é ruído. |
| **Pareado por seed** | Duelos e Réplicas | Contar em quantas seeds o efeito vai no sentido previsto; 7 de 8 ou 4 de 4 é sinal, 5 de 8 não é. |
| **Faixa** (mín–máx) | Réguas | Mostra a variância; obrigatória ao lado de toda média. |
| **Mann-Whitney / Spearman** | Mann-Whitney compara duas condições; Spearman mede a tendência ao longo de uma Varredura. Calculado pelo `estudos/falcao-pombo/analisa_fp.py` | p < 0,05 e efeito no sentido previsto, sempre junto com o pareado por seed |
| **Hash** | determinismo e campo morto | Hashes iguais com botão diferente = o botão não faz nada. |

## 6. Veredito e Selo (depois de rodar)

**Veredito** sobre a previsão escrita antes de rodar: Acertou, Em parte, Errou, Sem resposta.

**Selo**, o quanto acreditar no resultado:

| Selo | Critério |
|---|---|
| **Rascunho** | 1–2 seeds por condição. Só aponta. |
| **Indício** | ≥4 seeds, mas só a 100 mil ticks ou ainda sem Réplica. |
| **Firme** | ≥8 seeds somadas, ou Réplica com seeds novas concordando, ou Esticada concordando. |
| **Lei de bancada** | Firme, replicado e confirmado a 300 mil ticks. Vira premissa das próximas baterias. |
| **Caiu** | Uma Réplica ou Esticada desmentiu. Fica no catálogo como aviso. |
| **Cega** | O instrumento não mede o que a pergunta pede, ou a montagem falhou. |

O caminho normal de uma tese: **Sonda → Duelo/Varredura (Indício) → Réplica (Firme) → Esticada (Lei de bancada)**. As rodadas 4 a 9 mostraram as duas armadilhas: 4 seeds enganaram (0028) e 100 mil ticks enganaram (refúgio, 0023/0025/0029).

## 7. Bloco `taxonomia` em cada bateria .json

Toda bateria nova leva este bloco. A primeira parte se preenche ao montar; a segunda, ao concluir.

```json
"taxonomia": {
  "familia": "Duelo",
  "eixo": "Predação",
  "fenomeno": "Regime",
  "prova": "k/n reprodutoras + pareado por seed",
  "bioma": "Âncora 1000",
  "deriva_de": ["BAT-0018"],
  "achado_alvo": "A2",
  "veredito": "Errou",
  "selo": "Firme",
  "resultado": "Custo 3: 6 de 8 reprodutoras."
}
```

Os campos `veredito`, `selo` e `resultado` ficam `null` até a rodada terminar. O código de mundo não precisa ser escrito: o `classificar.py` calcula a partir do `experimento`.

Mapa para os nomes que a thread integradora sugeriu: `classe` = `familia`, `eixo` = `eixo`, `estatística de prova` = `prova`, `status de validação` = `selo`.

## 8. Achados: o que já está estabelecido

| Código | Achado | Selo | Baterias |
|---|---|---|---|
| A1 | **Dois regimes**: o mundo cai em Canibal ou Reprodutor, e a seed decide. | Lei de bancada | 0010, 0017, 0018, 0026 |
| A2 | **Virada da predação**: até custo 2,5, 1 em 12 vira reprodutor; com 3, 9 em 12; de 3,5 em diante, 10 em 12. | Firme | 0014, 0018, 0020, 0024, 0027, 0030 |
| A3 | **Continente estável**: placa de 2.000 sempre viva e canibal. | Firme | 0016, 0022 |
| A4 | **Refúgio do sol errante** em 1.500. | Caiu (não dura a 300 mil) | 0023, 0025, 0029, 0031, 0035, 0032 |
| A5 | **Cérebro encolhe em algumas seeds** no longo prazo (sensores de 1,4 a 9,6 entre seeds). | Firme | 0026, 0028, 0034, 0036, 0037 |
| A6 | O custo de sensor e de pensar explica o encolhimento. | Caiu | 0028, 0033, 0034, 0036, 0037 |
| A7 | **Motor determinístico**: mesma seed, mesmo hash. | Lei de bancada | 0026 × 0028 |
| A8 | Valor do fito (`food_energy`) muda o mundo. | Cega: campo morto | 0003, 0010 |
| A9 | Fito forma membrana com colônia mínima 3. | Cega: sem indicador | 0021 |

## 9. Ponte para o estudo Falcão-Pombo

Os dois regimes já são um jogo Falcão-Pombo em escala de placa:
- **Falcão** = célula canibal (toma energia da vizinha fagocitando).
- **Pombo** = célula reprodutora (só come fito e se divide).
- **C, o custo da briga** = `dc_phago`. Está calibrado (A2).
- **V, o valor do recurso** = energia ganha ao fagocitar ou ao comer fito. O botão natural (`food_energy`) é **campo morto** (A8): sem consertar, não dá para varrer V.

O modelo clássico prevê uma **mistura estável** com fração de falcões V/C quando C > V. O que vimos até aqui é diferente: cada placa vira **toda** canibal ou **toda** reprodutora (biestável). Para medir:
1. A **fração de falcões** já existe: `motores[2]` no `indicadores.jsonl` (Fagocitar ligado). Nenhuma bateria até a 0037 olhou para ela. Fenômeno **Mistura**.
2. V sem botão próprio: `food_energy` é campo morto. O estudo Falcão-Pombo usa `min_repro` (tamanho da presa) como substituto de V até o conserto.

As baterias Falcão-Pombo (BAT-0038 a 0042, em `laboratorio/estudos/falcao-pombo/baterias/`, seeds novas 301–308) já usam o padrão: Eixo **Predação**, Fenômenos **Regime**, **Mistura** e **Precisão**, Provas **k/n**, **pareado por seed** e **Mann-Whitney / Spearman**, Bioma Âncora 1000.

## 10. Lacunas do instrumento

- `food_energy` não é lido pelo motor (BAT-0003, 0010).
- Não há contagem de colônias de fito com membrana (BAT-0021).
- As baterias antigas não têm o bloco `taxonomia`; o `classificar.py` cobre com a tabela embutida.

## 11. Catálogo das 39 baterias

| Bateria | Nome | Família | Eixo | Fenômeno | Prova | Mundo | Seeds × condições · ticks | Veredito | Selo | Resultado |
|---|---|---|---|---|---|---|---|---|---|---|
| BAT-0001 | Bateria 0 · calibração da placa grande | Régua | Base | Sobrevivência | k/n vivas | Planície 1500 · regras 'muito bom' | 4 × 1 · 300 mil | Acertou | Indício | 3 de 4 vivas a 300 mil (39–108 células): a run 'muito bom' só vive em placa grande. |
| BAT-0002 | Sol forte segura a placa de 300? | Sonda | Luz | Sobrevivência | k/n vivas | Ilha 300 · regras 'muito bom' + SOL 0.09/0.25/0.5/1.0 | 2 × 4 · 200 mil | Errou | Cega | Tudo morto antes de 30 mil: uma fundadora só é loteria. |
| BAT-0003 | Comida mais nutritiva segura a placa? | Sonda | Fito | Sobrevivência | hash | Ilha 300 · regras 'muito bom' + FITO-VALOR 100.0/200.0/400.0/50.0 | 2 × 4 · 200 mil | Sem resposta | Cega | Hashes iguais entre fito 50 e 400: food_energy é campo morto. |
| BAT-0004 | Placa de 600 com sol pleno | Régua | Escala | Sobrevivência | k/n vivas | Lagoa 600 · regras 'muito bom' + SOL 1.0 | 4 × 1 · 300 mil | Sem resposta | Cega | Montagem inválida: pré-aquecimento pedia 300 fitos, placa segura ~200; células nunca entraram. |
| BAT-0005 | Sol que anda: a informação compensa? | Sonda | Luz | Cérebro | razão luz célula/placa | Ilha 300 · regras 'muito bom' + SOL-ERRANTE 0.0/10.0/2.0/5.0 MANCHA 90.0 SOL 0.5 | 2 × 4 · 300 mil | Sem resposta | Cega | Tudo morto antes de 30 mil (Ilha 300, 1 fundadora). |
| BAT-0006 | Réplicas: quanto as seeds variam? | Régua | Base | População | faixa entre seeds | Ilha 300 · regras 'muito bom' + SOL 0.5 | 8 × 1 · 200 mil | Errou | Cega | Tudo morto: a Ilha 300 não serve de régua. |
| BAT-0007 | Mínimo de divisão: filhos grandes ou muitos filhos? | Sonda | Divisão | População | média por condição | Ilha 300 · regras 'muito bom' + DIV-MIN 1200.0/300.0/600.0 SOL 0.5 | 2 × 3 · 200 mil | Sem resposta | Cega | Tudo morto antes de 30 mil. |
| BAT-0008 | Âncora: placa viva de 1.000 (réplicas) | Régua | Base | População | média ± faixa (régua 15%) | Âncora 1000 | 4 × 1 · 300 mil | Acertou | Firme | 4 de 4 vivas, 139–189 células (±12%). É A RÉGUA: diferença <15% é ruído de seed. 80% das mortes por fagocitose. |
| BAT-0009 | Sol que anda (v2): a informação compensa? | Sonda | Luz | Cérebro | razão luz célula/placa | Âncora 1000 + SOL-ERRANTE 5.0 MANCHA 300.0 | 2 × 2 · 300 mil | Sem resposta | Cega | Ficou só para o histórico: o fito some com o sol andando 5. |
| BAT-0010 | Valor do fito (v2) | Sonda | Fito | População | hash | Âncora 1000 + FITO-VALOR 100.0/200.0/25.0/50.0 | 1 × 4 · 300 mil | Sem resposta | Cega | 4 valores de fito, mesmo hash: food_energy não é lido pelo motor. Seed 101 revelou o regime reprodutor. |
| BAT-0011 | Dividir cedo ou tarde (v2) | Sonda | Divisão | População | média vs régua | Âncora 1000 + DIV-MIN 120.0/240.0/480.0/60.0 | 1 × 4 · 300 mil | Errou | Rascunho | 60→157, 120→190, 240→152, 480→170: tudo dentro do ruído da régua. |
| BAT-0012 | Sol que anda (v3): quanto movimento a população aguenta? | Sonda | Luz | Sobrevivência | k/n vivas | Âncora 1000 + SOL-ERRANTE 0.25/0.5/1.0 MANCHA 450.0 | 1 × 4 · 300 mil | Errou | Rascunho | Sol parado vivo (Reproduzir 99%); 0,25, 0,5 e 1 morreram com fito farto. |
| BAT-0013 | Sol que anda (v4): o limite de velocidade | Sonda | Luz | Sobrevivência | k/n vivas | Âncora 1000 + SOL-ERRANTE 0.05/0.1/0.2 MANCHA 450.0 | 2 × 4 · 300 mil | Errou | Rascunho | Não monotônico: 0,1 viveu nas 2 seeds, 0,05 morreu nas 2. Largada com 60 fitos é frágil. |
| BAT-0014 | Canibalismo caro | Sonda | Predação | Regime | % mortes por fagocitose | Âncora 1000 + PRED 0.4/1.2/2.5/5.0 | 1 × 4 · 300 mil | Em parte | Rascunho | 0,4→170 células; 5→834, Reproduzir 100%. Não monotônico com 1 seed. |
| BAT-0015 | Degeneração do Reproduzir: falta de luz? | Sonda | Luz | Degeneração | % Reproduzir | Âncora 1000 + MANCHA 300.0/450.0/600.0 | 1 × 4 · 300 mil | Errou | Rascunho | Mancha 600 → Reproduzir 45%; mancha 450 morreu; 300 → 0%. Não monotônico. |
| BAT-0016 | Placa grande: 2.000 × 2.000 | Régua | Escala | População | faixa entre seeds | Continente 2000 | 2 × 1 · 300 mil | Acertou | Indício | ~780 células nas 2 seeds, regime canibal. |
| BAT-0017 | Dois regimes: canibais ou reprodutores? | Censo | Base | Regime | k/n reprodutoras | Âncora 1000 | 8 × 1 · 100 mil | Acertou | Firme | 7 de 8 canibais; só a seed 101 vira reprodutora. Regime é decidido pela seed. |
| BAT-0018 | Canibalismo caro (v2, com réplicas) | Duelo | Predação | Regime | k/n reprodutoras + pareado | Âncora 1000 + PRED 0.4/5.0 | 4 × 2 · 100 mil | Acertou | Firme | Custo 0,4: 0 de 4 reprodutoras. Custo 5: 3 de 4 (862–889 células). |
| BAT-0019 | Sol que anda (v5, com réplicas) | Duelo | Luz | Sobrevivência | k/n vivas | Âncora 1000 + SOL-ERRANTE 0.1 MANCHA 450.0 | 4 × 2 · 100 mil | Acertou | Indício | Placa 1.000: parado 4/4 vivas; sol a 0,1, 2/4. |
| BAT-0020 | Canibalismo caro: custos do meio | Varredura | Predação | Regime | k/n reprodutoras | Âncora 1000 + PRED 1.2/2.5 | 4 × 2 · 100 mil | Errou | Firme | 1,2 → 1/4; 2,5 → 0/4. Não é gradual. |
| BAT-0021 | Membrana do fito: colônia mínima menor | Duelo | Fito | População | média por condição | Âncora 1000 + MEMBRANA 3.0/8.0 | 4 × 2 · 100 mil | Sem resposta | Cega | Colônia mín. 3: média 175; 8: 141. O registro não conta membranas. |
| BAT-0022 | Placa grande curta: 2.000 com 4 seeds | Régua | Escala | Regime | k/n vivas + k/n reprodutoras | Continente 2000 | 4 × 1 · 100 mil | Acertou | Firme | 4/4 vivas, 471–667 células, canibais. Com a 0016: 6/6 placas grandes estáveis. |
| BAT-0023 | Refúgio: sol que anda em placa de 1.500 | Duelo | Luz | Sobrevivência | k/n vivas | Planície 1500 + SOL-ERRANTE 0.1 MANCHA 450.0 | 4 × 2 · 100 mil | Errou | Caiu | Placa 1.500: sol andando 4/4 vivas e mais células. Não durou a 300 mil (BAT-0031). |
| BAT-0024 | Virada fina: fagocitar entre 2,5 e 5 | Varredura | Predação | Regime | k/n reprodutoras | Âncora 1000 + PRED 3.5/4.25 | 4 × 2 · 100 mil | Errou | Firme | 3,5 → 3/4; 4,25 → 4/4. A virada é antes de 4. |
| BAT-0025 | Refúgio v2: sol que anda em 1.500, seeds novas | Réplica | Luz | População | média por condição | Planície 1500 + SOL-ERRANTE 0.1 MANCHA 450.0 | 4 × 2 · 100 mil | Acertou | Caiu | Replicou a 0023 a 100 mil (parado ~75, andando ~280). Caiu a 300 mil. |
| BAT-0026 | Âncora longa: o regime canibal se mantém? | Esticada | Mente | Cérebro | pareado por seed | Âncora 1000 | 4 × 1 · 300 mil | Em parte | Firme | Regime canibal se manteve a 300 mil, mas sensores caíram de 6 para 1,4–4,0 em 3 de 4 seeds. |
| BAT-0027 | Virada fina 2: fagocitar a 3 e 3,25 | Varredura | Predação | Regime | k/n reprodutoras | Âncora 1000 + PRED 3.0/3.25 | 4 × 2 · 100 mil | Errou | Firme | 3 → 3/4; 3,25 → 1/4. Entre 3 e 3,5 a seed decide. |
| BAT-0028 | Cérebro de graça: sensor sem custo na âncora longa | Duelo | Mente | Cérebro | pareado por seed | Âncora 1000 + SENSOR 0.0/0.0015 | 4 × 2 · 300 mil | Acertou | Caiu | Sensor grátis: média 5,4 contra 3,9. Não replicou com seeds novas (BAT-0034). |
| BAT-0029 | Refúgio v3: velocidade do sol em placa de 1.500 | Varredura | Luz | População | média por condição | Planície 1500 + SOL-ERRANTE 0.05/0.2 MANCHA 450.0 | 4 × 2 · 100 mil | Acertou | Caiu | Ótimo de velocidade perto de 0,1 a 100 mil. Benefício não durou (BAT-0031). |
| BAT-0030 | Zona de transição: fagocitar a 3 com 8 seeds novas | Censo | Predação | Regime | k/n reprodutoras | Âncora 1000 + PRED 3.0 | 8 × 1 · 100 mil | Errou | Firme | Custo 3: 6 de 8 reprodutoras. Somando a 0027: 9 de 12. |
| BAT-0031 | Refúgio longo: sol a 0,1 em 1.500 por 300 mil ticks | Esticada | Luz | Sobrevivência | k/n vivas | Planície 1500 + SOL-ERRANTE 0.1 MANCHA 450.0 | 4 × 1 · 300 mil | Errou | Firme | Sol a 0,1 em 1.500 a 300 mil: 2/4 vivas (eram 4/4 a 100 mil). Derruba o refúgio. |
| BAT-0032 | Sol que anda na placa de 2.000 | Duelo | Luz | Sobrevivência | k/n vivas | Continente 2000 + SOL-ERRANTE 0.1 MANCHA 600.0 | 4 × 2 · 100 mil | Errou | Indício | Placa 2.000: parado 3/4 vivas; andando 1/4. |
| BAT-0033 | Cérebro de graça v2: pensar também sem custo | Duelo | Mente | Cérebro | pareado com controle emprestado | Âncora 1000 + SENSOR 0.0 MENTE 0.0 | 4 × 1 · 300 mil | Em parte | Caiu | Sensor e mente grátis: 7,1 sensores (fábrica 3,9). Não replicou nas seeds 175–178 (BAT-0037). |
| BAT-0034 | Cérebro de graça v3: replicar com seeds novas | Réplica | Mente | Cérebro | pareado por seed | Âncora 1000 + SENSOR 0.0/0.0015 | 4 × 2 · 300 mil | Errou | Firme | Sensor grátis 6,0 contra fábrica 6,2: derrubou a BAT-0028. |
| BAT-0035 | Controle do refúgio longo: sol parado em 1.500 por 300 mil ticks | Esticada | Luz | Sobrevivência | k/n vivas (controle) | Planície 1500 + MANCHA 450.0 | 4 × 1 · 300 mil | Acertou | Firme | Sol parado em 1.500 a 300 mil: 2/4 vivas, igual ao andando. |
| BAT-0036 | Pensar de graça: custo mental zero com 8 seeds | Duelo | Mente | Cérebro | pareado com controle emprestado | Âncora 1000 + MENTE 0.0 | 8 × 1 · 300 mil | Errou | Indício | Mente grátis: média 6,4 contra 5,0; 5 de 8 seeds subiram. Efeito menor que a variação entre seeds. |
| BAT-0037 | Cérebro de graça v4: replicar a BAT-0033 com seeds novas | Réplica | Mente | Cérebro | pareado com controle emprestado | Âncora 1000 + SENSOR 0.0 MENTE 0.0 | 4 × 1 · 300 mil | Errou | Firme | Sensor e mente grátis: 6,3 contra 6,2. Derrubou a BAT-0033. |
| H4 | H4 · divisão mais cara | Duelo | Divisão | Degeneração | pareado por seed | Placa 300 (formato antigo) + MENTE 0.0013 DIV-MIN 1200.0/600.0 DIV-PERDA 0.1/0.3 MEMBRANA 30.0 SOL 0.09 | 5 × 4 · 2000 mil | Sem registro | Sem selo | Formato antigo (2M ticks); resultado não está no laboratório. |
| bateria-0 | Bateria 0 · calibração | Régua | Base | Degeneração | faixa entre seeds | Placa 300 (formato antigo) · regras 'muito bom' | 5 × 1 · 1000 mil | Sem registro | Sem selo | Formato antigo (placa 300, 1M ticks); resultado não está no laboratório. |

Contagem por Família: Sonda 11, Duelo 9, Régua 7, Varredura 4, Réplica 3, Esticada 3, Censo 2

Contagem por Selo: Firme 13, Cega 9, Rascunho 5, Indício 5, Caiu 5, Sem selo 2

Contagem por Veredito: Errou 16, Acertou 11, Sem resposta 7, Em parte 3, Sem registro 2
