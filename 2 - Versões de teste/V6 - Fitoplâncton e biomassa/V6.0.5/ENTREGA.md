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
Mesma máquina do GitHub, V6.0.4 × V6.0.5:

| Caso | V6.0.4 (ticks/s, 1 thread) | V6.0.5 (1 thread) | Ganho | V6.0.5 todos os núcleos ÷ 1 thread | Estado igual | Comportamento igual |
|---|---:|---:|---:|---:|---|---|
| realista-100 | 11917 | 11985 | 1,01× | 1,05× | sim | sim |
| estresse-300 | 1506 | 1591 | 1,07× | 1,03× | sim | sim |
| sessao-100 | 1120 | 1251 | 1,12× | 1,61× | sim | sim |
| sessao-200 | 1142 | 1287 | 1,16× | 1,67× | sim | sim |

**Resultado honesto:** o código sozinho rende 12–16% na sessão (fase do alimento: 697 → 578 µs/tick). O ganho grande vem das threads: o programa agora abre em paralelo, e no cenário com fitoplâncton isso dá 1,6–1,7× a mais. Somando: **cerca de 1,8–1,9× na sessão** em relação à V6.0.4 como você usava (1 thread). Estado e comportamento idênticos: mesma seed, mesma run. Isso **não** recupera tudo o que as colônias custaram (a V6.0.0 era ~3× mais rápida); o resto só sai mudando regra, e isso está no relatório para você aprovar.

## Como testar
1. Abra a mesma run/seed da gravação de hoje (847291530, Baseline) e deixe passar de 10 mil fitos.
2. Compare os ticks/s com a V6.0.4 no mesmo ponto.
3. Na Sessão, o seletor de threads deve mostrar os núcleos em uso.

## Ficou de fora
- Mudanças que alteram a regra (PF recalculado a cada N ticks, colônia como corpo único): propostas no relatório de eficiência, esperando aprovação.
