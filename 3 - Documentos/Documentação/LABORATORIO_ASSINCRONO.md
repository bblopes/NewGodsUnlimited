# Laboratório assíncrono (V13.6.4)

Como o Claude roda estudos sozinho, rodada após rodada, sem o Bruno coordenar.

## O ciclo

1. **Montar a rodada.** O Claude escreve as baterias (`baterias/BAT-xxxx.json` na
   branch `laboratorio`), cada uma com pergunta, previsão e a classe da
   taxonomia. A rodada ganha um nome: `R-0010`, `R-0011`…
2. **Disparar.** `rodar-no-linux.sh --rodada R-0010 BAT-0038 BAT-0039 …`. Cada
   bateria roda numa máquina Linux própria, em paralelo.
3. **Fechar.** Quando a última bateria termina (bem ou mal), o job `fechar` do
   workflow grava `rodadas/R-0010/RODADA.md` (todos os resumos juntos) e
   `rodadas/R-0010/PRONTO.json`.
4. **Acordar.** Uma conferência agendada acorda o Claude na hora prevista do
   fim. Se `PRONTO.json` ainda não existe, ele agenda outra (intervalos
   crescentes: +30 min, +1 h, +2 h).
5. **Interpretar e relatar.** O Claude lê os indicadores, escreve
   `relatorios/R-0010.md` e avisa no chat do projeto (notificação no celular).
6. **Seguir.** Monta a próxima rodada a partir do que viu e volta ao passo 2.

## `PRONTO.json`

```json
{ "formato": 1, "rodada": "R-0010", "run_id": "…", "execucao": "https://…",
  "resultado": "success | failure | cancelled", "fim": "…",
  "baterias": ["BAT-0038"], "logs": [{"bateria": "BAT-0038", "pasta": "execucoes/…"}],
  "faltando": [] }
```

## Relatório de cada rodada

`relatorios/R-NNNN.md`, nesta ordem:

1. **Em uma frase:** o que a rodada mostrou.
2. **Pergunta do estudo** e onde esta rodada entra nela.
3. **O que rodou:** tabela bateria × classe × condição × seeds × ticks.
4. **O que eu vi:** números lado a lado com a previsão; acertou, errou ou ficou no ruído.
5. **O que mudo e por quê:** a próxima rodada e o motivo de cada mudança.
6. **Validado até aqui:** o que passou a valer como conclusão (8 seeds e 300 mil ticks).
7. **Precisa de você:** só se houver decisão ou permissão.

## Regras do Claude no modo assíncrono

- Pode sozinho: criar e rodar baterias, escrever relatórios e conclusões,
  corrigir leitura própria, abrir e fazer merge de 🧪 e 🧰 que não mudam o motor.
- Não faz sem o Bruno: mudar regra do motor (hash muda), versão maior, apagar dados.
- Método: 8 seeds e confirmação a 300 mil ticks antes de chamar algo de conclusão;
  diferença menor que ~15% entre condições é ruído de seed.
- Para e pede ajuda quando: a pergunta precisa de instrumento novo, duas rodadas
  seguidas não acrescentam nada, ou algo quebra duas vezes.
- Limite de vazão: até 20 máquinas por rodada; rodada de no máximo ~5 h.
