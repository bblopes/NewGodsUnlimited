# Laboratório sem tela no Linux (V13.5.1)

As baterias da Placa de Petri rodam sem tela em máquinas Linux do GitHub
(GitHub Actions), acionadas pelo celular. O resultado é o mesmo do .exe: o
motor é determinístico e usa as funções matemáticas do `libm` desde a
V13.3.2, então a mesma bateria dá o mesmo hash no Linux e no Windows (o CI
"Laboratório sem tela" confere isso a cada mudança no motor).

## Onde fica cada coisa

| O quê | Onde |
|---|---|
| Programa sem tela | `5 - Código-fonte/src/bin/ngu-placa.rs` |
| Workflow | `.github/workflows/rodar-bateria.yml` ("Rodar bateria no Linux") |
| Baterias para rodar | branch `laboratorio`, `baterias/<ID>.json` |
| Logs | branch `laboratorio`, `execucoes/<data>-<nome>/` (mesmo formato de `4 - Dados\Laboratorio\Execucoes`) |
| Atalho para o Claude | `5 - Código-fonte/scripts/rodar-no-linux.sh` |

A branch `laboratorio` é só de dados (não tem código e nunca entra na
`main`), para os logs não incharem o histórico do código.

## Como acionar

**Pelo app do GitHub no celular:** Actions › *Rodar bateria no Linux* ›
*Run workflow*. Campos:

- `baterias`: IDs separados por espaço ou vírgula (`BAT-0001 BAT-0003`).
  Cada uma roda numa máquina própria, em paralelo (até 20 de uma vez).
- `ate`: tick final; vazio usa o ponto de conclusão da bateria.
- `limite_min`: limite de tempo por bateria (padrão 330; a máquina para em
  360). Ao estourar, o log parcial é gravado com `encerrado_por: "tempo"`.
- `nota`: texto livre que vai para o log.

O `RESUMO.md` de cada bateria aparece na página da execução (*Summary*).

**Pedindo ao Claude** ("roda a BAT-0003 no Linux"): ele grava a bateria na
branch `laboratorio` e chama o workflow:

```bash
"5 - Código-fonte/scripts/rodar-no-linux.sh" BAT-0003.json            # grava e roda
"5 - Código-fonte/scripts/rodar-no-linux.sh" --ate 50000 BAT-0001 EXEMPLO   # já estão na branch
```

O Claude também pode agendar isso com uma tarefa programada, ou acompanhar a
execução e escrever o veredito quando ela terminar.

## Ler o resultado

```bash
gh api "repos/bblopes/NewGodsUnlimited/contents/execucoes?ref=laboratorio" --jq '.[].name'
gh api "repos/bblopes/NewGodsUnlimited/contents/execucoes/<pasta>/RESUMO.md?ref=laboratorio" -H "Accept: application/vnd.github.raw"
```

Para assistir no .exe, copie a pasta do log para
`4 - Dados\Laboratorio\Execucoes` (o Claude faz isso pela ponte do
computador) ou carregue a mesma bateria: com a mesma seed, a placa se repete
igual.

## Limites

- As máquinas públicas do GitHub têm 4 núcleos e param em 6 h. Uma placa
  por núcleo: baterias com mais de 4 placas dividem os núcleos.
- Placas grandes ficam lentas quando a população cresce (BAT-0001, 4 placas
  de 1.500: ~900 ticks/s por placa no começo, ~80 perto do tick 40 mil).
  Ainda não existe "continuar de onde parou": quando o tempo estoura, o log
  é parcial.
- O workflow só roda o que está na `main`; mudanças de motor numa branch
  precisam entrar na `main` antes de rodar baterias com elas.
