# V7.1.0 — Decisões caras

**Data:** 29/11/2026 · **Versão maior:** V7 — Dinâmicas de sobrevivência

## Pedido
- Penalizar as células: ligar o motor já é fazer a ação, então querer queimar e querer fagocitar tem que custar energia, com ou sem alvo.
- Fadiga: usar sem parar fica cada vez mais caro.
- Avaliar todos os motores; o metabolismo deve crescer com os sensores que a célula mantém.
- Juntar numa entrega o máximo das próximas da V7 (V7.0.1 a V7.0.4).

## Entregue
Biologia ganha a seção **Decisões caras (V7)**, com um slider por mecanismo. Zerar um slider desliga aquele efeito (o "antigo" de cada um está na tabela):

| Mecanismo | Padrão | Antigo |
|---|---|---|
| Queimar e Fagocitar ligados **sem alvo** pagam o custo cheio | 1× | 0 (só com alvo) |
| Fagocitar · custo (ativação 1, raio R) | 0,40/tick | 0,04 |
| Fadiga: usar sem parar multiplica o custo até 1 + este valor (~100 ticks seguidos; zera em ~200 parado) | 4 (até 5×) | 0 |
| Limiar de ação: Queimar e Fagocitar só agem a partir daqui (abaixo pagam e não fazem nada) | 0,5 | 0 |
| Perda na divisão | 5% | 0 |
| Doar · canal aberto (com ou sem vizinho) | 0,05/tick | 0 |
| Sinais químicos: emitir PG (reforço) e P1–P3 | 20× | 1× |
| Sensores · custo de órgão por sensor lido (químicos em dobro; visão já paga pelo gene) | 0,0015/tick | 0 |

- **Livro-caixa** com quatro linhas novas: ligado sem alvo, canal de doação, órgãos dos sensores e perda na divisão.
- **O que muda para você:** a regra mudou de propósito; runs antigas abrem com a regra nova (espere queda de população no começo). A fadiga vai no arquivo da run (formato novo; runs antigas abrem com fadiga zero). Para comparar com a regra antiga, ponha os sliders nos valores da coluna "Antigo".

## Medição
Velocidade e estado (CI, mesma máquina, V7.0.0 × V7.1.0, mediana de 5 rodadas alternadas):

| Caso | V7.0.0 (ticks/s) | V7.1.0 (ticks/s) | Ganho | Faixa | Estado igual | Comportamento igual |
|---|---:|---:|---:|---|---|---|
| realista-100 | 5722 | 6185 | 1,19× | 1,06–1,29× | não (regra nova) | sim |
| estresse-300 | 920 | 1031 | 1,14× | 1,06–1,44× | não (regra nova) | não |
| sessao-100 | 533 | 536 | 1,00× | 0,92–1,04× | não (regra nova) | sim |
| sessao-200 | 503 | 501 | 1,00× | 0,76–1,76× | sim | sim |

**Resultado honesto:** o hash muda porque a regra mudou de propósito. A velocidade fica igual ou um pouco maior, provavelmente porque morrem mais células nos cenários de benchmark. Os 107 testes passam, incluindo os novos (fadiga, limiar, perda na divisão, fadiga no save).

## Como testar
1. Carregue uma run antiga e grave por alguns milhares de ticks.
2. Telemetria: compare "Comportamento dos motores" com a V7.0.0. O esperado é o tempo ligado de queimar e fagocitar cair e a precisão subir, depois de uma queda de população.
3. Livro-caixa: "ligado sem alvo" deve cair ao longo das gerações.
4. Para isolar um efeito, zere os outros sliders da seção "Decisões caras".

## Ficou de fora
- Experimento comparando as runs passadas e relatório (V7.0.5).
- Fadiga no nado (decidido: não no começo).
