# V13.2.0 — Sensor de claridade do sol

**Data:** 12/12/2026 · **Versão maior:** V13 — Placa de Petri · **Categoria:** ✨ Funcionalidade

## Pedido
- Um neurônio sensorial de claridade: a intensidade do sol no ponto onde a célula está.
- Formato escolhido no card: intensidade **e** direção (3 slots, como o PF).

## Entregue
- **Três sensores novos** nos slots 28–30 do cérebro:
  - **Lz**: a luz efetiva no ponto da célula, de 0 (escuro) a 1 (sol pleno). É a mesma luz que o fitoplâncton usa: luz basal + intensidade do sol × malha pintada, e acompanha as Estações e os Cortes de Sol.
  - **Lzx** e **Lzy**: para onde a luz aumenta, de −1 a 1 (Lzx positivo = mais luz à direita; Lzy positivo = mais luz acima, como no PF). Medem a diferença de luz a 80 unidades (2 casas da malha de sol) de cada lado.
- Pagam o custo de órgão como os outros sensores (não é química, então não paga em dobro) e só são calculados para quem tem ligação lendo.
- O cérebro passa de 59 para 62 slots: internos começam em 31 e motores em 50. Sobram 2 dos 64 endereços do genoma.
- **O que muda para você:** runs, banco de indivíduos e genealogias antigos abrem sozinhos na topologia nova. Internos e motores andam 3 casas, nenhuma ligação antiga passa a ler a luz, e a fiação efetiva é a mesma. O banco antigo fica guardado como `banco_de_individuos.v3.json`. Na rede da célula aparecem Lz, Lzx e Lzy entre os sensores.

## Medição
Benchmark local (Linux), V13.1.0 × V13.2.0, mesma população de referência e mesma seed:

| Cenário | Estado igual | Comportamento igual |
|---|---|---|
| realista (1.000 ticks) | não (`e56f0c91…` → `3838be69…`) | sim (`dd778b70…`) |
| sessão 100 (1.000 ticks) | sim | sim (`6b1974c5…`) |

**Resultado honesto:** o hash de estado muda de propósito, porque os índices dos genomas andam 3 casas. O comportamento é idêntico porque nenhuma célula antiga lê a luz. Na sessão o estado ficou igual porque a população morreu antes do fim. A comparação de velocidade que vale é a do CI (main × branch na mesma máquina). Testes novos: sensor no miolo, na borda e no escuro, célula sentindo o sol no tick, checkpoint V28 migrado, migração do genoma mantendo a cadeia antiga funcionando e banco de formato 3 migrado.

## Como testar
1. Abra uma run ou um indivíduo salvo antes desta versão: ele abre e se comporta como antes.
2. Na rede de uma célula, passe o mouse em Lz, Lzx e Lzy para ver as descrições.
3. Pinte um sol no Mapa, rode com mutação e espere surgirem ligações saindo de Lz/Lzx/Lzy (a aba de uso dos slots mostra quem lê).
4. Na Placa de Petri, use Sol › intensidade como fator: Lz muda por placa (a luz é uniforme na placa, então Lzx e Lzy ficam em 0).

## Ficou de fora
- Nenhum indivíduo embutido (Baseline, PF guia) nasce lendo a luz: o uso vem da evolução. Um "Baseline fototático" fica como ideia.
- A interface original (V1) só lê as runs novas. Os pools de genomas que ela grava com 157 bytes não guardam a topologia e não foram mexidos.
