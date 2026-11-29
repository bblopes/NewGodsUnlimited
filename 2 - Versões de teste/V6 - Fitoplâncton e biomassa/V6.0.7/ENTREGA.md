# V6.0.7 — Pré-aquecimento: abre e já roda

**Data:** 29/11/2026 · **Versão maior:** V6 — Fitoplâncton e biomassa

## Pedido
- "A gente bota 2.000 células para nascer. Quando não tem fitoplâncton, todo mundo morre."
- Um modo de execução que resolva o início da simulação.
- "Só faz com que abra… e ele já roda a simulação sem eu ter que ficar fazendo manutenção manual."

## Entregue
- **Pré-aquecimento (ligado por padrão):** a run começa só com fito. As células iniciais esperam e entram todas de uma vez, ao lado de fitos sorteados, quando o mapa chega na meta (padrão **3000 fitos**).
- Durante o pré-aquecimento a simulação roda na **velocidade máxima**. Quando as células entram, ela volta para a velocidade escolhida.
- **Ao abrir o programa** a run padrão já começa com o pré-aquecimento: não precisa reiniciar nem inserir células à mão.
- Barra de cima: "Pré-aquecimento 1234 / 3000 fitos" e "Células: 20 aguardando" enquanto espera.
- Sessão › Condições iniciais: chave *Pré-aquecimento*, meta *Fitos para as células entrarem* (200 a 20000) e *Células iniciais* até 3000.
- O gravador registra o evento `pre_aquecimento_concluido` (quantas células entraram e com quantos fitos).
- **O que muda para você:** a run padrão não começa mais com células no tick 0. Para o comportamento antigo, desligue o *Pré-aquecimento* e reinicie.

## Medição
Velocidade e estado (CI, mesma máquina, V6.0.6 × V6.0.7, cenários sem pré-aquecimento):

| Caso | V6.0.6 (ticks/s) | V6.0.7 (ticks/s) | Ganho | Estado igual | Comportamento igual |
|---|---:|---:|---:|---|---|
| realista-100 | 12500 | 12542 | 0,99× | sim | sim |
| estresse-300 | 1552 | 1531 | 1,06× | sim | sim |
| sessao-100 | 1327 | 1313 | 1,02× | sim | sim |
| sessao-200 | 1256 | 1244 | 0,99× | sim | sim |

**Resultado honesto:** com o pré-aquecimento desligado, a run é idêntica à da V6.0.6 (mesmo hash) e a velocidade é a mesma. Ligado, a run muda de propósito: as células só entram depois que o fito cresce.

Laboratório do Claude (motor sem interface, mapa padrão, regras da V6.0.6, seed 847291530):

| Células · meta | Entram no tick | Pop. tick 12000 | Pop. tick 24000 | Nascimentos até 24000 |
|---|---|---|---|---|
| 20 · 3000 | ~6000 | 332 | 822 | 5414 |
| 2000 · 3000 | ~6000 | 904 | 850 | 8224 |
| 2000 · 1500 | ~4500 | 102 | 343 | 4283 |
| 20 sem pré-aquecimento (V6.0.6) | 0 | 0 | 0 | 0 |

## Como testar
1. Abra o `.exe` e não mexa em nada: a barra mostra o pré-aquecimento subindo.
2. Perto de 3000 fitos as células entram e a velocidade volta a 1×.
3. Para 2000 células: Sessão › Células iniciais = 2000 › Reiniciar. Muitas morrem logo depois de entrar (falta fito para todas), e a população se acomoda em centenas.

## Ficou de fora
- Salvar a run durante o pré-aquecimento não guarda as células que ainda esperam.
- Fitos mais grudados (espaço menor entre fitos).
