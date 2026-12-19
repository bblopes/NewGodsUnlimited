# V13.6.4 — Rodada assíncrona

**Data:** 19/12/2026 · **Versão maior:** V13 — Placa de Petri · **Categoria:** 🧰 Ferramenta

## Pedido
- Trabalhar AFK: "você roda um programa que vai ficar executando todas as baterias".
- "Quando o job terminar todas, ele te dispara" para interpretar a saída e montar o próximo estudo.
- Relatório completo a cada checkpoint e notificação no celular.

## Entregue
- **Rodada com nome** no workflow "Rodar bateria no Linux" (campo `rodada`, ex.: `R-0010`). O nome aparece no título da execução no app do GitHub.
- **Job `fechar`:** roda quando todas as baterias da execução terminam, mesmo se alguma falhar. Junta os resumos em `rodadas/<rodada>/RODADA.md` e grava `rodadas/<rodada>/PRONTO.json` na branch `laboratorio`. É o sinal de que o Claude pode interpretar e disparar a próxima.
- `rodar-no-linux.sh --rodada R-0010 …`.
- Documento novo: `3 - Documentos/Documentação/LABORATORIO_ASSINCRONO.md` (ciclo, formato do relatório e regras do Claude no modo assíncrono).
- **O que muda para você:** nada no .exe (sem .exe novo). No celular, cada rodada aparece no GitHub com nome, e o resumo dela abre em Summary.

## Medição
| Teste | Baterias | Resultado |
|---|---|---|
| Rodada `TESTE-V13-6-4` ([execução](https://github.com/bblopes/NewGodsUnlimited/actions/runs/50512343114)) | EXEMPLO + BAT-0008 até 5 mil ticks | `fechar` rodou depois das duas; `PRONTO.json` e `RODADA.md` na branch 37 s após a última bateria. O EXEMPLO (bateria sem id) ficou como "faltando" |
| Rodada `TESTE-V13-6-4b` ([execução](https://github.com/bblopes/NewGodsUnlimited/actions/runs/50512606594)), depois da correção | EXEMPLO até 2 mil ticks | log achado pelo nome; `faltando` vazio |

**Resultado honesto:** o motor não mudou; a entrega é só do caminho em volta. O GitHub não acorda o Claude diretamente (não há porta de entrada para isso), então o "disparo" é uma conferência agendada na hora prevista do fim, que lê o `PRONTO.json`. Na prática o atraso entre o fim e a leitura fica em até ~30 min.

## Como testar
1. No app do GitHub: Actions › **Rodar bateria no Linux** › Run workflow, `baterias` = `EXEMPLO`, `rodada` = `TESTE`.
2. No fim aparece um terceiro job, **fechar**, com todos os resumos juntos.
3. Na branch `laboratorio`, a pasta `rodadas/TESTE/` tem `RODADA.md` e `PRONTO.json`.

## Ficou de fora
- Continuar bateria de onde parou (passar de 6 h).
- Windows acordado na Placa e no `ngu-placa` (V13.6.5).
- Taxonomia das baterias e estudo Falcão-Pombo (frentes próprias, entram nas próximas rodadas).
