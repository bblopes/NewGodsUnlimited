# Laboratório de baterias (Placa de Petri)

Desde a V13.3.1, a Placa de Petri mora na biblioteca do motor (`5 - Código-fonte/src/laboratorio/`) e roda igual no .exe e no programa sem tela `ngu-placa`.

## Módulos

| Módulo | O que tem |
|---|---|
| `laboratorio::regras` | `EnvSettings` (as regras do mundo) e `aplicar_regras_na_placa` |
| `laboratorio::pressao` | protocolo de pressão (V8) |
| `laboratorio::placa` | `Placa`, `PlacaSpec`, `Indicadores`, hash do estado |
| `laboratorio::bateria` | `Bateria`, `Experimento`, `rodar_ate`, indivíduos embutidos, genoma em hexadecimal |
| `laboratorio::registro` | log de execução (`gravar`, `ler_indicadores`) |

## Arquivo de bateria (formato 1)

```json
{
  "formato": 1,
  "nome": "H4 · divisão cara",
  "deriva_de": "H4 · base",
  "pergunta": "Sem prêmio para qualidade, vence o replicador barato?",
  "previsao": "Com divisão cara, Reproduzir deixa de ficar ligado 90% e a idade média sobe.",
  "tese": "H4",
  "modo": "fatores",
  "fatores": [{ "campo": "dc_division", "de": 0.1, "ate": 0.3, "passos": 2 }],
  "replicas": 5,
  "experimento": {
    "placas": [{ "env": { "...": "EnvSettings completo" }, "seed": "1", "rotulo": "perda 10% · seed 1" }],
    "neural": "baseline_auto",
    "genoma": "hex opcional; quando existe, vale mais que neural",
    "fitos": 1,
    "celulas": 1
  },
  "conclusao": { "ate_tick": 2000000 },
  "amostra_a_cada": 1000
}
```

Campos que o programa não conhece são ignorados. `formato` maior que o suportado é recusado.

## Log de execução

```text
<data>-<nome-da-bateria>/
  manifesto.json            programa, versão, início, fim, ticks, encerrado_por, hash de cada placa
  bateria.json              a bateria como rodou (sempre com o genoma)
  eventos.jsonl             montar, rodar, regras, encerrar…
  placas/01/indicadores.jsonl
  RESUMO.md
```

Cada linha de `indicadores.jsonl`: `tick`, `vivas`, `fitos`, `energia_media`, `nascimentos`, `mortes`, `mortes_fome`, `mortes_idade`, `mortes_fagocitose`, `idade_media`, `geracao_media`, `geracao_max`, `sensores_lidos`, `nos_ativos`, `ligacoes`, `motores` (9 frações, na ordem nado, reproduzir, fagocitar, PG, P1, P2, P3, doar, queimar), `comida` e `linhagens` (`[nó, vivas]`). Os campos "na janela" valem para os ticks desde a amostra anterior.

## `ngu-placa`

```text
ngu-placa rodar <bateria.json> [--ate TICK] [--saida PASTA] [--threads N]
ngu-placa conferir <bateria.json> [--ate TICK]
ngu-placa exemplo
```

O CI "Laboratório sem tela" roda a bateria de exemplo no Linux e no Windows e compara os hashes. Desde a V13.3.2 eles têm que ser iguais: as funções matemáticas do motor vêm do `libm` (`simulation::mat`). Código novo do motor deve usar `Det` (`.dsin()`, `.dexp()`, `.dpowf()`…) e nunca `f32::sin` e afins.
