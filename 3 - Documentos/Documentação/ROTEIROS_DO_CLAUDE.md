# Roteiros do Claude (V13.5.0)

O Claude controla o .exe aberto por arquivos, sem porta de rede.

```text
4 - Dados/Laboratorio/Fila/
  R-0001.json          um roteiro por arquivo; a fila anda em ordem de nome
  falas.jsonl          falas soltas do Claude (opcional)
  estado/R-0001.json   o programa grava: pendente, rodando, assumido, feito, recusado, cancelado, erro
  estado/R-0001.lock   o .exe que pegou o roteiro (só um pega)
```

## Roteiro

```json
{
  "formato": 1,
  "id": "R-0001",
  "titulo": "Bateria 0 · calibração",
  "descricao": "Uma linha que aparece no pedido de permissão.",
  "passos": [
    { "tipo": "carregar", "bateria": "BAT-0001" },
    { "tipo": "conferir", "texto": "Conferindo a previsão e o ponto de conclusão." },
    { "tipo": "velocidade", "valor": "Máx" },
    { "tipo": "rodar" },
    { "tipo": "narrar", "no_tick": 50000, "texto": "50 mil ticks: as placas seguem vivas." },
    { "tipo": "aba", "aba": "pdemo" },
    { "tipo": "esperar" },
    { "tipo": "encerrar", "nota": "Encerrada pelo Claude no ponto de conclusão." }
  ]
}
```

O `id` aceita letras, números, `-` e `_`. Sem `id`, vale o nome do arquivo.

| Passo | Campos | O que faz |
|---|---|---|
| `carregar` | `bateria` | Abre a bateria de Presets › Placa de Petri e carrega pausada. Se outra já rodou e não foi encerrada, encerra e grava o log dela antes. |
| `conferir` | `texto`, `ms` | Acende um a um os campos da aba Experimento. |
| `velocidade` | `valor` (0–5 ou `"Máx"`) | Muda a velocidade das placas. |
| `rodar` / `pausar` | | Roda ou pausa as placas. |
| `narrar` | `texto`, `no_tick` | Escreve no painel; com `no_tick`, espera o tick antes. |
| `aba` | `aba` (`pexp`, `biologia`, `mundo`, `pdemo`) | Mostra a aba. |
| `esperar` | `ate_tick` ou `segundos` | Sem campos: espera o ponto de conclusão. |
| `encerrar` | `nota` | Encerra o experimento e grava o log (`encerrado_por: claude`). |

Qualquer passo aceita `titulo` (como aparece na lista) e `detalhe` (linha menor).

## Falas soltas

Uma linha por fala em `falas.jsonl`: `{"roteiro": "R-0001", "texto": "…"}`. Aparecem no painel enquanto aquele roteiro roda. Sem `roteiro`, valem para qualquer um.

## Assumir

Esc ou o botão Assumir pausam as placas e param o roteiro no passo atual. O log da bateria ganha `assumiu`, e depois `devolveu` ou `cancelou`.
