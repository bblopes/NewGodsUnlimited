# Estudo: determinismo forte e inteiros (Conversa 3 de 3, paralelo de 06/12)

**Data:** 06/12/2026 · **Categoria:** 🧪 Estudo · **Branch:** `estudo-inteiros` (só arquivos novos; motor intocado)
**Base:** `ESTUDO_V12_ARQUITETURA_E_ASCII_NO_MOTOR.md`, item A2 e Parte 2 (2.3 e 2.4)

## O que foi feito

| Arquivo novo | Conteúdo |
|---|---|
| `src/simulation/rng.rs` | sorteio por contador `f(seed, tick, id, etapa, n)` (misturador SplitMix64), `Fluxo` para vários sorteios por entidade, 5 testes |
| `src/simulation/fixed.rs` | ponto fixo: posição Q8 (`i32`, 1/256), força Q16 (`i32`, 1/65.536), acumulador `i64`, raiz inteira exata, 5 testes |
| `src/bin/prototipo_inteiros.rs` | bancada: sorteio, molas, PF por diferença, feromônio das células por malha; 3 testes |
| `.github/workflows/estudo-inteiros.yml` | roda testes e bancada no Windows (com retrato do motor) e no Linux (só std, via `rustc`) |

`rng.rs` e `fixed.rs` **não** estão em `simulation/mod.rs`: a bancada os inclui por caminho. Zero conflito com as Conversas 1 e 2.

**Dados reais:** o CI monta o cenário *sessão* do benchmark com a população de referência (`populacao-referencia.ecosrun`), seed 42, 15.000 ticks de aquecimento: **9.798 fitos, 15.473 ligações, 2.041 células vivas**. Grava 200 ticks seguidos para o PF. Também há um retrato sintético (5.400 fitos em favo) usado para comparar Windows × Linux.

Todos os números abaixo são da mesma execução no Windows do GitHub (4 threads), mediana de 21 repetições.

## Resultado: técnica × ganho × erro × hash

| Técnica | Ganho medido na etapa | Erro introduzido | Determinismo | Muda o hash? | Veredito |
|---|---|---|---|---|---|
| **Sorteio por contador** | custo 2,1 ns × 1,1 ns do LCG (desprezível: µs por tick) | nenhum (outra sequência, mesma distribuição) | independe de ordem e threads (teste em 1/2/4/8 threads e ordem embaralhada) | sim, uma vez | ✅ **integrar** — é o que libera paralelizar divisão e reprodução |
| **PF por diferença em inteiros** | **3,8×** (fontes por colônia, como o motor) a **5,8×** (fonte por fito) | 3×10⁻⁴ ppm (1×10⁻⁵ relativo) | campo idêntico ao recálculo completo em todos os 200 ticks | sim, uma vez (quantização dos pesos em 2⁻¹⁶) | ✅ **integrar** — maior ganho do estudo, sem erro prático |
| **Molas: par uma vez, soma em inteiros (B)** | **1,41×** com 1 thread; 1,90× com 2 (A: 1,68×); com 4, 1,68× (A: 2,03×) | 4×10⁻⁵ un/tick (força média 0,155); 200 ticks só de molas divergem 0,07 un no pior fito | hash igual em 1/2/4/8 threads, ordem espelhada **e Windows × Linux** | sim, uma vez | 🟡 integrar com 1–2 threads; ganho menor que o estimado |
| Molas: tudo em inteiros (B′: posição Q8, raiz inteira) | 1,12× | até 0,1 un/tick | determinístico | sim | ❌ descartar: mais lento e menos preciso que B |
| Molas: par uma vez somando em f32 (C) | 1,49× | — | **a ordem muda o resultado** | — | ❌ só contraprova: o inteiro custa ~6% sobre o f32 |
| **Feromônio das células, malha 128×72** (depósito bilinear + desfoque separável) | **6,0×** contra o motor real (3.650 → 606 µs/tick com 2.041 células) | sensor até 1,3 ppm (1,9% do máximo de 67 ppm), gradiente até 1,1 ppm | trivial de fazer em inteiros e em faixas paralelas | sim | 🟡 promissor, **falta paredes** |
| Pirâmide 64×36 | 29× contra o motor real | sensor até 6,8 ppm (10%) | — | sim | ❌ erro grande demais |
| Pirâmide 32×18 | 80× | até 12,5 ppm (19%) | — | sim | ❌ |
| Núcleo pronto por casa (emissora no centro da casa) | 1,7× a 4× sobre o depósito sem paredes (medido só no contêiner) | maior que a malha fina (snap de meia casa) | — | sim | ❌ a malha fina é melhor em erro e, acima de ~2.000 células, em tempo |

## Hipóteses do estudo V12: confirmadas ou derrubadas

| Hipótese (estudo V12, 2.4) | Medido | |
|---|---|---|
| Molas −50% a −75% com par único em inteiros | −29% (1,41×) com 1 thread | **derrubada em parte.** O par único corta metade dos pares, mas cada par fica mais caro (ordem canônica, quem "ouve" quem no miolo-geleia, escrita em dois lugares). Com 4 threads o atual escala melhor: a junção dos acumuladores custa O(fitos × threads) e as faixas de linhas ficam desequilibradas (colônias concentradas). |
| PF −70% a −90% por diferença | −74% (como o motor) a −83% | **confirmada.** Só ~7–13% das casas com fonte mudam por tick. |
| Feromônio das células −60% a −80% pela pirâmide | malha fina −83%; pirâmide grossa com erro inaceitável | **confirmada pela malha fina, derrubada pela pirâmide.** A surpresa: 70% do custo atual é linha de visão/paredes e montagem das amostras, não a gaussiana. |
| Inteiros dão determinismo entre máquinas | hashes inteiros iguais no Windows (cargo) e Linux (rustc) | **confirmada.** |
| Ganho total 2× a 3× | ver abaixo | depende do peso de cada etapa na sessão |

Estimativa somando só o que passou (PF ÷3,8, molas ÷1,4, feromônio das células ÷6 se as paredes couberem): na sessão pesada do relatório V9 (molas 38%, PF 16%), o tick cai para ~0,77 do atual (**~1,3×**). No estresse, onde o feromônio das células pesa 39%, ~0,68 (**~1,5×**). **2× a 3× não se confirma** com estas três técnicas sozinhas; o resto viria das aproximações 2.4 não medidas aqui (biomassa, corrente em malha, miolo que dorme).

## Achados que mudam o plano

1. **Posição continua em f32.** Basta que cada par seja uma função pura dos dois fitos (calculada sempre do menor id para o maior, IEEE é exato na troca de sinal) e que a **soma** seja inteira. Ponto fixo nas posições (B′) piorou tempo e erro.
2. **Força em Q16, não Q8.** A atração fraca (0,004) vira 1 passo em Q8; em Q16 vira 262.
3. **O motor já é determinístico hoje** (cada fito soma na mesma ordem). O ganho do inteiro nas molas é velocidade e liberdade de ordem; o ganho decisivo de determinismo é o **sorteio por contador**, porque hoje ele trava o paralelismo nas etapas que sorteiam.
4. **PF por diferença usa os núcleos que o motor já guarda** (com paredes): só os pesos viram inteiros. Não há problema de paredes aqui.
5. **Feromônio das células:** a malha fina ignora paredes. Antes de integrar, medir: (a) desfoque com máscara de linha de visão por casa, ou (b) núcleos em cache por casa no motor com depósito bilinear (4 núcleos por célula).

## Plano de integração na V13 (cada passo uma entrega, depois da V13.0.1 da Conversa 2)

| Passo | Categoria | Conteúdo | Muda hash? | Prova |
|---|---|---|---|---|
| 1 | 🧰 | registrar `rng.rs` e `fixed.rs` em `simulation/mod.rs`; testes no `cargo test --lib` | não | CI |
| 2 | ✨ | **troca única de hash:** sorteio por contador em todas as etapas + PF por diferença em inteiros + molas com par único e soma inteira | sim, uma vez | validação por gravação (abaixo); checkpoint ganha versão nova |
| 3 | ⚡ | paralelizar divisão do fito e reprodução (agora sem depender de ordem) | não | hash igual em 1/2/4/8 threads |
| 4 | 🧪→⚡ | feromônio das células: malha fina com paredes (bancada primeiro) | sim | erro do sensor < 2% + gravação |

Juntar tudo que muda hash num passo só (2) evita três rodadas de revalidação.

## Protocolo de validação por gravação (passo 2)

1. Mesma população de referência, 5 seeds, 50.000 ticks, main × branch.
2. Comparar por janela de 1.000 ticks: população de células, fitos, nº e tamanho de colônias, biomassa, nascimentos/mortes por causa, energia média.
3. Aprovado se a média de cada série fica dentro da faixa de variação entre seeds da própria main (a troca de sorteio é como trocar a seed).
4. Conferir o determinismo novo: mesma seed com 1, 2 e 4 threads → hash idêntico.

## Ficou de fora

- Pirâmide com paredes e a malha fina com máscara de linha de visão.
- Paralelizar melhor as molas B (faixas por carga em vez de por linha; acumuladores esparsos).
- Biomassa, corrente em malha e "miolo dorme" (outras linhas do 2.4).
- O retrato do motor é um tick só para molas e feromônio; o PF usa 200 ticks seguidos.
