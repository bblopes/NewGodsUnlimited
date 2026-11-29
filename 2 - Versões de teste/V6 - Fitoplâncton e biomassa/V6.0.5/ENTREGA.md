# V6.0.5 — Eficiência das colônias (mesmo resultado)

**Data:** 29/11/2026 · **Versão maior:** V6 — Fitoplâncton e biomassa

## Pedido
- "Já vê tudo de eficiência… a gente tem que buscar uma solução já."
- Queda grande de velocidade desde as colônias e a membrana (V6.0.1–V6.0.3).

## Entregue
- **Molas das colônias:** cada fito lê os vizinhos de uma cópia enxuta (posição, id, colônia, coesão, alfinete: 24 bytes) em vez do fito inteiro, e acha as ligações por busca numa lista contínua de ids. Mesmas contas, na mesma ordem.
- **Divisão do fito:** a contagem por casa de densidade virou grade plana (antes, tabela de espalhamento refeita a cada tick), e a grade de vagas livres só é montada quando algum fito tenta se dividir.
- **Threads:** o programa abre usando os núcleos da máquina (até 8), não mais 1. O resultado da run é o mesmo em 1 ou N threads (conferido pelo CI).
- **Quadro da tela:** as linhas das colônias deixam de montar uma tabela de 10 mil entradas a cada quadro.
- **O que muda para você:** só a velocidade. Mesma seed → mesma run. O seletor de threads na Sessão continua lá.

## Medição
*(preenchida com o CI desta entrega)*

## Como testar
1. Abra a mesma run/seed da gravação de hoje (847291530, Baseline) e deixe passar de 10 mil fitos.
2. Compare os ticks/s com a V6.0.4 no mesmo ponto.
3. Na Sessão, o seletor de threads deve mostrar os núcleos em uso.

## Ficou de fora
- Mudanças que alteram a regra (PF recalculado a cada N ticks, colônia como corpo único): propostas no relatório de eficiência, esperando aprovação.
