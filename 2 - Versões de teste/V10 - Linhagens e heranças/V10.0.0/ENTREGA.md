# V10.0.0 — Genealogia no motor

**Data:** 30/11/2026 · **Versão maior:** V10 — Linhagens e heranças · **Categoria:** 🧰 Ferramenta

## Pedido
- Enxergar a família, a linhagem e as heranças numa árvore genealógica.
- Gerações quase sem mudança viram um nó só: "N gerações nessa amarração".
- Proposta aprovada em 30/11 (18:26): `Propostas/PROPOSTA_V10_LINHAGENS_E_HERANCAS.md`.

## Entregue
- **Cada célula sabe quem é a mãe** e quando nasceu.
- **Árvore por amarração:** a filha fica no nó da mãe enquanto a fiação que funciona (origem → destino, com o sinal do peso) for igual à do fundador do nó. Se ela ganha ou perde uma ligação, abre um nó novo, filho do nó da mãe. A sensibilidade fica guardada (padrão: 1 ligação).
- **Tabela de nós:** código `linhagem.n` (ex.: `1.9`), nó-pai, tick e geração de abertura, gerações nessa amarração, vivas, pico, nascimentos, extinção, genoma e amarração do fundador do nó.
- **Poda:** um nó que morreu sem nós-filhos e nunca passou de 5 células sai da tabela e vira só uma contagem no nó-pai. Sem isso, a árvore teria milhares de nós de uma célula só.
- **Save:** a genealogia vai num bloco próprio no fim da run salva. Runs antigas abrem normalmente: cada célula vira fundadora da própria linhagem, e a árvore começa a contar dali.
- **O que muda para você:** ainda nada na tela. A aba Linhagens chega na V10.0.1.

## Medição
| | main (V9.5.2) | V10.0.0 |
|---|---|---|
| Estado da simulação (hash do checkpoint) | — | igual: a genealogia não entra no checkpoint |
| Testes do motor | passam | passam, com 7 testes novos (5 da genealogia, 2 no mundo) |
| Custo por tick | — | recontagem da árvore a cada 16 ticks (uma passada nas células) e comparação da amarração em cada nascimento |

**Resultado honesto:** o hash do benchmark é o hash do checkpoint, e a genealogia fica num bloco separado. O teste `genealogia_volta_igual_no_bloco_e_nao_mexe_no_checkpoint` confere que o checkpoint sai byte a byte igual com a árvore montada. A comparação de velocidade main × branch ainda estava rodando quando a entrega saiu (o benchmark lado a lado leva mais de 20 minutos); o custo esperado é pequeno, mas ainda não está medido.

## Como testar
1. Abra uma run salva antiga: ela carrega normalmente.
2. Rode, salve e abra de novo: a run continua igual (a árvore aparece na V10.0.1).

## Ficou de fora
- Nome da origem do fundador ("Baseline", "banco: nome"): o fundador aparece como "Fundador".
- Tela (V10.0.1), família no indivíduo (V10.0.2), rio (V10.0.3), gravador (V10.0.4).
