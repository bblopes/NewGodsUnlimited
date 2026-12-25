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
  "id": "BAT-0002",
  "origem": "usuario",
  "criada": "2026-12-12T19:21:05Z",
  "modificada": "2026-12-12T19:21:05Z",
  "nome": "H4 · divisão cara",
  "deriva_de": "BAT-0001",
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
    "celulas": 1,
    "lado": 300,
    "aquecer": 0
  },
  "conclusao": { "ate_tick": 2000000 },
  "amostra_a_cada": 1000,
  "ui": { "mode": "fatores", "factors": ["…estado da tela da Placa…"] }
}
```

Campos que o programa não conhece são ignorados.

### V13.4.0: id, origem e onde ficam

- **`id`** (`BAT-0001`, `BAT-0002`…): fixo, independente do nome, sequencial entre as baterias do Claude e as do usuário. O próximo é o maior número da pasta ou do contador `Baterias/ultimo-id.txt` + 1: um id apagado nunca volta (os logs citam a bateria pelo id). O arquivo se chama `<id>.json`.
- **`origem`**: `claude` ou `usuario`. A do Claude não é sobrescrita pelo programa: para mexer em qualquer coisa (inclusive tese, pergunta e previsão), salva-se como variação, que ganha id novo, origem `usuario` e `deriva_de` com o id da original.
- **`ui`**: o estado da tela (modo, fatores, base, réplicas…) para a bateria abrir no .exe do jeito que foi montada. O motor não lê. Sem `ui`, a tela mostra as placas do arquivo como estão, só para leitura.
- **Pastas:** `4 - Dados/Laboratorio/Baterias/` (uma bateria por arquivo) e `4 - Dados/Laboratorio/Execucoes/` (um log por experimento encerrado). Fora da pasta do projeto, ficam na pasta de dados do app (`laboratorio/`).
- **Na tela:** carregar monta as placas pausadas. Rodar trava a bateria: até encerrar, só dá para navegar e mudar a velocidade. Mudou alguma coisa? Precisa salvar para rodar. No ponto de conclusão as placas pausam sozinhas; **Encerrar experimento** grava o log (com a nota de quem encerrou) e mostra o `RESUMO.md`.
- **V13.4.2:** `experimento.lado` (100 a 7.200, padrão 300) e `experimento.aquecer` (fitos antes de as células entrarem; 0 desliga). Em placas maiores que 300 os fitos iniciais se espalham pela placa toda; as fundadoras ficam no raio da placa de 300. Na placa de 300 nada muda (mesmo hash).
- O .exe e o `ngu-placa` dão o mesmo hash para a mesma bateria (conferido na V13.4.0 com 3 placas × 3.000 ticks). `formato` maior que o suportado é recusado.

## Log de execução

```text
<data>-<nome-da-bateria>/
  manifesto.json            programa, versão, bateria_id, origem, nota, início, fim, ticks, encerrado_por, hash de cada placa
  bateria.json              a bateria como rodou (sempre com o genoma)
  eventos.jsonl             carregar, rodar, pausar, velocidade, conclusao, encerrar…
  placas/01/indicadores.jsonl
  placas/01/genomas.jsonl        (V13.6.12)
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

## Medidas da V13.6.12 e tabela única

As mesmas medidas aparecem na Placa (Demografia › Entre as células) e no Sandbox (Demografia), e vão para os logs dos dois: `indicadores.jsonl` na Placa, `telemetria.jsonl` nas gravações do Sandbox.

- **`retrato`**: parte das células que lê cada um dos 31 sensores; faixas de 10%, 25%, 50%, 75% e 90% entre as células para sensores, neurônios e energia; as 8 maiores linhagens (vivas, sensores, caçando, dividindo, energia); colônias, colônias com membrana e a maior; energia média de um fito.
- **Só na Placa, por janela:** `ativacao` e `com_alvo` por motor, `ganho_da_caca` e `custo_da_caca`. O Sandbox já tem os totais (`beh_*` e `ledger_*`), e a tela tira deles a mesma conta.
- **`genomas.jsonl`**: a cada 10 mil ticks, o genoma da célula mais antiga de cada uma das 3 maiores linhagens. O hexadecimal serve direto em `experimento.genoma`.

`5 - Código-fonte/scripts/estatisticas.py` junta tudo (só biblioteca padrão):

```bash
python3 -I estatisticas.py tabela <pasta de execuções> <pasta de gravações> --saida mundos.jsonl
python3 -I estatisticas.py comparar mundos.jsonl --bateria BAT-0038 --medida sensores fagocitar
python3 -I estatisticas.py quantas --tabela mundos.jsonl --bateria BAT-0008 --medida sensores --diferenca 2
```

A definição de regime é uma só: **reprodutora** tem Reproduzir ligado em 90% ou mais das células-tick; **canibal** tem metade ou mais das mortes por fagocitose; **mista** é o resto; tudo nos últimos 20% da história. Ela não usa o número de células, então vale para qualquer tamanho de mundo. O `analisa_fp.py` do estudo Falcão-Pombo exigia também 500 células e pode discordar em casos raros.

## Testar causas (V13.7.0)

Os três valem na Placa e no Sandbox. Sem usá-los, o mundo é o mesmo de antes, com o mesmo hash.

- **Fundadoras misturadas:** `experimento.invasora` = `{ "neural": "baseline_auto", "genoma": null, "fracao": 0.05 }`. Entra pelo menos uma de cada, espalhadas. A medida `invasoras` diz a parte das vivas que descende dela. A origem é achada subindo a árvore até a fundadora e vendo com qual das duas ela mais se parece.
- **Agenda:** `experimento.placas[i].agenda` = `[{ "tick": 150000, "regras": { "dc_phago": 0.4 } }]`. Cada placa pode ter a sua (assim o controle fica na mesma bateria). Os campos são os de `EnvSettings`; regra que não existe é erro ao montar. A mudança entra depois de T ticks completos. No Sandbox, reiniciar volta às regras de antes da agenda.
- **Duas espécies (V14.0.0):** `neural` e `invasora.neural` aceitam `vegetariano` e `canibal`. Regras do canibal em `env`: `cannibal_repro` (energia mínima para se dividir, padrão 1.500), `cannibal_upkeep` (gasto por tick em relação ao vegetariano, padrão 0,15) e `cannibal_after` (vegetarianos nascidos na placa antes de os canibais fundadores entrarem, padrão 100; 0 = entram junto). Cada amostra traz `retrato.vegetarianos` e `retrato.canibais`: vivas, energia, quem sente e quem emite PC, nascimentos, mortes por causa e energia por fonte.
- **Valor da presa:** `env.prey_value` (padrão 1) multiplica a energia que o predador ganha. Acima de 1 a caça cria energia, abaixo de 1 parte dela some.
