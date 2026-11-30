# V9.3.0 — Mutadores não congelam mais a evolução + Baseline automutação

**Data:** 30/11/2026 · **Versão maior:** V9 — Simbiose e genoma · **Categoria:** 🐛 Correção

## Pedido
- Na run 30/11, a população inteira convergiu para uma espécie só, que não mudava mais. "O cérebro está praticamente idêntico desde o início." Estudar e corrigir.
- Criar uma variação da Baseline: **Baseline automutação**.

## Entregue
- **O que aconteceu na run 30/11** (V9.0.0, ~3,7 milhões de ticks, ~735 gerações):
  - As 819 células do fim tinham **o mesmo genoma, bit a bit**. A diversidade genética foi a 0 no tick 2,69 milhões e ficou em 0.
  - O clone tinha um mutador ligado com "genoma inteiro × 0", que congela tudo.
  - Erro de desenho da V9.0.0: um mutador que nunca foi usado tem todos os bits em zero, e ligá-lo com um único bit criava exatamente "geral, nível 0".
  - A linhagem congelada nunca mais teve filho estragado por mutação, venceu e tomou a população. Como ela congela também os próprios mutadores, nunca mais saiu desse estado.
- **Correção 1: zero passou a ser neutro.** O nível é gravado com XOR 8, então um mutador zerado que liga vale 1× (nível 8) e só passa a ter efeito quando mutar de verdade.
- **Correção 2: geral e região não congelam.** O piso deles é 1/8×. Só ligação e campo (o nível micro) ainda podem ir a 0.
- **Saves antigos descongelam ao abrir.** A mesma leitura vale para eles, então o mutador congelador da run 30/11 vira neutro e a evolução volta a andar.
- **Baseline automutação**, novo indivíduo embutido na lista de população inicial: a Baseline com dois mutadores já ligados, geral ×2,6 e neurônios ×4,4. Ela explora mais desde o começo, e os mutadores evoluem a partir daí.
- **O que muda para você:** os mutadores ativos em saves da V9.0 a V9.2 são lidos de outro jeito (o nível muda). Essa é a correção. Runs novas não são afetadas, porque todo mutador nasce desligado.

## Medição
Todos os testes do motor passam no CI do GitHub, inclusive 3 novos: mutador zerado que liga é neutro; geral e região têm piso de 1/8×, enquanto ligação e campo ainda congelam; a Baseline automutação tem a mesma fiação, com os multiplicadores certos.

**Resultado honesto:** nos cenários do benchmark nenhuma célula tem mutador ligado, então a simulação e a velocidade não mudam. A correção só age em genomas com mutadores ativos, como os da run 30/11.

## Como testar
1. Abra a `run 30_11` na V9.3.0 e deixe rodar. Em Demografia, a diversidade genética deve sair do 0 em poucas gerações.
2. Comece uma run nova com **Baseline automutação** como população inicial e compare com a Baseline comum: a diversidade deve subir mais rápido.
3. No inspetor (Código genético › Mutadores), a Baseline automutação mostra "M0 → genoma inteiro ×2,60 · M1 → região neurônios ×4,44".

## Ficou de fora
- A run 30/11 também mostra uma população que sobe e desaba sem parar: 95% das mortes são por fome, e ela oscila entre ~200 e ~2.200 células. Isso favorece varreduras de um clone só. Vale estudar à parte (mínimo de reprodução, ritmo do fito).
