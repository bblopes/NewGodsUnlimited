# Estudo Falcão-Pombo · programa de baterias

**Data:** 19/12/2026 · **Categoria:** 🧪 Estudo · **Escrito por:** Claude (thread "Desenhar o estudo Falcão-Pombo")
**Pergunta-mãe:** o NGU mostra **otimização de inteligência**? Ou seja, quando brigar custa caro, a seleção produz células que decidem melhor (fagocitam menos, mas acertam mais) e cérebros que se mantêm?

## 1. O jogo dentro da placa

| Falcão-Pombo clássico | No NGU | Onde se lê |
|---|---|---|
| Falcão (briga) | célula com **Fagocitar** ligado | `motores[2]` no `indicadores.jsonl` |
| Pombo (não briga) | célula que só come fito e se divide | `1 − motores[2]`; `motores[1]` = Reproduzir |
| C, custo da briga | `dc_phago` (custo fixo) e `dc_fatigue` (custo de insistir) | env da bateria |
| V, valor do recurso | energia da presa. `food_energy` é campo morto (A8); proxy: `min_repro` (tamanho da presa) | env da bateria |
| Previsão clássica | se V < C, a fração de falcões fica perto de V/C (mistura estável) | — |

**O que já sabemos (achados A1, A2 e A5 da [taxonomia](../../taxonomia/TAXONOMIA.md)):** a placa cai inteira num regime: **Canibal** (~150 células, ~6 sensores) ou **Reprodutor** (~800 células, Reproduzir >90%, ~2 sensores). A virada fica entre custo 2,5 e 3,5. Isso já contradiz a mistura estável do modelo clássico: o NGU parece **biestável**.

**Correção para a taxonomia:** a fração de falcões por placa **já existe**. `motores[2]` é a fração das células com Fagocitar ligado em cada amostra. Nenhuma bateria anterior olhou para ela.

## 2. Teses

| Código | Tese | Fenômeno | Previsão escrita antes de rodar |
|---|---|---|---|
| **FP-T1 Mistura** | A fração de falcões cai com C. A pergunta é se cai aos poucos (mistura, como o modelo) ou de uma vez (biestável). | Mistura | Cai de uma vez: biestável. |
| **FP-T2 Precisão** | Quando brigar fica caro, os falcões que sobram são **mais precisos**: menos tempo com Fagocitar ligado, mais presas por tick ligado. **É a prova direta de otimização de inteligência.** | Precisão | A eficiência sobe com C entre as placas canibais. |
| **FP-T3 Ferimento** | Custo de insistir (fadiga) seleciona precisão sem empurrar para o regime reprodutor, ao contrário do custo fixo. | Precisão | Fadiga alta: regime canibal mantido e eficiência pelo menos 30% maior. |
| **FP-T4 Valor** | Presa mais gorda (V maior) aumenta a fração de falcões. | Mistura | Spearman positivo entre `min_repro` e fração de falcões. |
| **FP-T5 Corrida armamentista** | O cérebro é maior onde há falcões. Sem predador, a informação perde valor e o cérebro encolhe. Liga A1 a A5. | Cérebro | Spearman sensores × fração de falcões ≥ 0,4 a 300 mil ticks. |
| **FP-T6 Invasão** | Num mundo de pombos, um falcão mutante invade se V > C. Num mundo de falcões, um pombo invade se V < C. | Invasão | Precisa de instrumento novo (§5). |

## 3. Indicadores e estatísticas (`analisa_fp.py`)

Calculados na **janela final** (últimos 20% das amostras) de cada placa:

- **f_falcão**: média de `motores[2]`.
- **pred**: parte das mortes da janela causada por fagocitose.
- **eficiência**: mortes por fagocitose ÷ célula-ticks com Fagocitar ligado, ×1.000. É a precisão do falcão.
- **sensores** e **nós**: o tamanho do cérebro.
- **regime**: morta, reprodutor (Rep ≥ 0,9 e ≥ 500 células), canibal (pred ≥ 0,5) ou misto.

Por condição, o script calcula a mediana e os quartis, e a proporção de reprodutoras com intervalo de Wilson de 95%. Compara cada condição com a primeira por Mann-Whitney (p exato por permutação, pareamento implícito pelas mesmas seeds) e, numa varredura, calcula o Spearman entre o valor do botão e cada medida. Uso: `python3 -I analisa_fp.py <pasta-da-execução> --json resumo.json`.

**Régua de decisão (somada às regras da taxonomia §5):**
- **Sinal:** p < 0,05 **e** pareado por seed com pelo menos 7 de 8 no sentido previsto.
- **Indício:** p < 0,05 ou pareado com 6 de 8.
- **Ruído:** diferença menor que 15% da Âncora, ou pareado com 5 de 8 ou menos.
- Tudo o que sair a 100 mil ticks é **Indício**. Só vira **Firme** com Réplica (seeds 309–316) ou Esticada a 300 mil ticks.

## 4. Fila de baterias (prontas em `baterias/`, conferidas com `ngu-placa conferir`)

Todas partem da Âncora 1000 com regras de fábrica e usam as **seeds 301 a 308** em todas as condições (pareadas). Cada uma tem o bloco `taxonomia`.

| Ordem | Bateria | Família · Eixo · Fenômeno | Condições | Placas · ticks | Tese |
|---|---|---|---|---|---|
| 1 | **BAT-0038** FP-1a | Varredura · Predação · Mistura | fagocitar 0,4 / 2,5 / 3,5 | 24 · 100 mil | T1, T2 |
| 1 | **BAT-0039** FP-1b | Varredura · Predação · Mistura | fagocitar 1,5 / 3 / 5 | 24 · 100 mil | T1, T2 |
| 2 | **BAT-0040** FP-2 | Varredura · Predação · Precisão | fadiga 0 / 4 / 12 | 24 · 100 mil | T3 |
| 2 | **BAT-0041** FP-3 | Varredura · Divisão · Mistura | divisão 60 / 120 / 240 | 24 · 100 mil | T4 |
| 3 | **BAT-0042** FP-4 | Esticada · Predação · Cérebro | fagocitar 0,4 / 2,5 / 3 / 5 | 32 · 300 mil | T5 |

**Custo medido aqui:** 24 placas até 15 mil ticks levaram 5 min 46 s em 4 núcleos, cerca de 1.000 placa-ticks por segundo. Uma bateria de 24 placas a 100 mil ticks leva uns 40 min, mais se a placa explodir no regime reprodutor. A FP-4 leva de 2,5 a 3 h.

**Primeiro vislumbre (Rascunho, BAT-0038 a só 15 mil ticks, rodado aqui para testar o analisador):** com fagocitar a 2,5 e 3,5, a fração de falcões caiu de 0,31 para 0,05 a 0,08 (p ≈ 0,02), e a eficiência da predação **triplicou** (4,9 para 15 a 17 presas por mil ticks ligados, p ≈ 0,02 a 0,04). É o sinal que a FP-T2 procura, mas é cedo demais para acreditar.

## 5. Regra para escolher o próximo estudo

Depois de cada rodada, a thread integradora aplica a primeira regra que bater:

| Se… | então a próxima rodada é… |
|---|---|
| FP-1 mostra **degrau** (k/n reprodutoras salta ≥ 5 de 8 entre pontos vizinhos, e f_falcão é bimodal dentro da condição) | T1 = **biestável**. Roda a FP-2 e a FP-3 e pede o instrumento de invasão e histerese (V13.7.0 ✨). |
| FP-1 mostra **rampa** (Spearman de f_falcão ≤ −0,6 e pelo menos 2 pontos com mediana entre 0,05 e 0,25 em placas canibais) | Existe **mistura**. Roda a FP-3 (V) para testar se f acompanha V/C, e depois a FP-4 nos pontos da rampa. |
| A eficiência sobe com C em ≥ 7 de 8 seeds canibais (T2 com Sinal) | **Réplica** da FP-1 com as seeds 309–316 e, depois, **Esticada** a 300 mil ticks (FP-4). Se as duas confirmarem, vira Lei de bancada: **"brigar caro seleciona predadores mais precisos"**. |
| Uma tese fica **Ruído** em duas rodadas seguidas | Arquivar com selo Caiu e seguir para a próxima da fila. |
| Uma placa morre em mais de 2 de 8 seeds numa condição | Marcar a condição como Cega (montagem) e não tirar conclusão dela. |

**Critério de parada do estudo:** T1, T2 e T5 com selo final (Lei de bancada ou Caiu), ou a fila esgotada sem instrumento novo. Aí o relatório final responde a pergunta-mãe.

## 6. Instrumento que falta (proposta de V13.7.0 ✨, para decidir com o Lopes)

1. **Fundadoras mistas:** o `experimento` aceita hoje um único `genoma`. Para o teste de invasão (FP-T6), ele precisaria aceitar dois genomas e uma fração (por exemplo 95% residente + 5% mutante com Fagocitar travado ou ligado).
2. **V de verdade:** fazer o motor ler `food_energy`, ou criar um fator de ganho da fagocitose.
3. **Agenda de regras:** mudar `dc_phago` num tick dado, para medir histerese (sair do regime canibal e voltar).
4. **Fração de falcões por linhagem** no `indicadores.jsonl`, para seguir o mutante.
