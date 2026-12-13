# Laboratório sem tela (branch `laboratorio`)

Esta branch guarda só dados do laboratório da Placa de Petri, longe do código:

- `baterias/<ID>.json`: baterias no mesmo formato do .exe (Presets › Placa de Petri).
- `execucoes/<data>-<nome>/`: um log por execução, no mesmo formato de
  `4 - Dados\Laboratorio\Execucoes` (manifesto.json, eventos.jsonl,
  placas/NN/indicadores.jsonl, bateria.json, RESUMO.md).

Para rodar: no GitHub, Actions › **Rodar bateria no Linux** › Run workflow, com
os IDs (por exemplo `BAT-0001 EXEMPLO`). Cada bateria roda numa máquina Linux
própria, em paralelo, e o log volta para `execucoes/`. Pelo celular dá para
fazer o mesmo no app do GitHub, ou pedir ao Claude: "roda a BAT-0001 no Linux".

O código e as instruções completas ficam na `main`, em
`3 - Documentos/Documentação/LABORATORIO_SEM_TELA.md`.
