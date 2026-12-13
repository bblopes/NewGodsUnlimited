# V13.5.1 — Rodar sem tela no Linux, acionável pelo celular

**Data:** 13/12/2026 · **Versão maior:** V13 — Placa de Petri · **Categoria:** 🧰 Ferramenta

## Pedido
- Rodar as simulações da Placa de Petri em modo headless numa máquina Linux, fazendo "um montão de teste".
- Backend pronto para o Claude usar a qualquer momento: "eu vou querer te acionar pelo celular e falar, ó, roda aí".

## Entregue
- **Workflow "Rodar bateria no Linux"** (GitHub Actions): você escreve os IDs das baterias e cada uma roda numa máquina Linux própria, em paralelo (até 20 de uma vez). Aciona pelo app do GitHub no celular ou pedindo ao Claude.
- **Branch `laboratorio`**, só de dados: `baterias/` (o que rodar) e `execucoes/` (os logs, no mesmo formato do .exe). O log volta sozinho para lá no fim de cada bateria, e o `RESUMO.md` aparece na página da execução.
- **`ngu-placa`** ganhou `--limite-min` (encerra por tempo e grava o log parcial, com `encerrado_por: "tempo"`) e `--nota` (vai para o log; o workflow anota a máquina e o link da execução).
- **`rodar-no-linux.sh`**: atalho do Claude que grava a bateria na branch e chama o workflow.
- Documento novo: `3 - Documentos/Documentação/LABORATORIO_SEM_TELA.md`.
- **O que muda para você:** nada no .exe (a versão do app continua 13.6.0, por isso esta entrega não tem .exe novo). Muda o que dá para pedir pelo celular.

## Medição
| Bateria | Onde | Ticks | Tempo | Hash |
|---|---|---|---|---|
| EXEMPLO (3 placas) | GitHub Linux | 40.000 | 4 s | igual ao rodado aqui na nuvem |
| BAT-0001 (4 placas de 1.500) | GitHub Linux, 4 núcleos | 40.000 | 480 s | igual ao rodado aqui na nuvem (4 de 4 placas) |
| BAT-0001 | nuvem do Claude, 4 núcleos | 44.000 | 495 s (limite de tempo) | — |

**Resultado honesto:** o caminho inteiro funciona (acionar, rodar, log de volta na branch) e o Linux do GitHub dá exatamente os mesmos hashes que a nuvem do Claude. A velocidade cai quando a população cresce: a BAT-0001 sai de ~900 ticks/s por placa no começo para ~80 perto do tick 40 mil. Nesse ritmo os 300 mil ticks levam perto de 1h30, dentro das 6 h da máquina; se a população crescer muito mais, a bateria termina por tempo, com log parcial. A BAT-0001 completa foi disparada logo depois do merge para medir de verdade.

## Como testar
1. No celular, abra o app do GitHub › NewGodsUnlimited › Actions › **Rodar bateria no Linux** › Run workflow.
2. Em `baterias`, escreva `EXEMPLO` (roda em 1 minuto) e confirme.
3. Quando terminar, abra a execução: o resumo das placas aparece em Summary, e o log fica na branch `laboratorio`, em `execucoes/`.
4. Ou peça a mim: "roda a BAT-0001 no Linux até 50 mil ticks".

## Ficou de fora
- Continuar uma bateria de onde parou (salvar e carregar o estado da placa), para passar de 6 h.
- Gatilho que roda sozinho quando uma bateria nova cai na branch (hoje é por pedido).
- Trazer os logs da branch para `4 - Dados\Laboratorio\Execucoes` no PC automaticamente (o Claude faz pela ponte quando pedido).
