# Manual do Hermes · laboratório do NGU

Escrito pelo Claude, rev 2 (19/12/2026, depois da resposta do Big Brother).

**Quem faz o quê.** O secretário é um **programa** (`secretario.py`, V13.6.6, timers
do systemd no WSL): agenda, filas, estimativa, chamadas ao Claude, livro-caixa e
diário. O **Hermes (LLM)** só conversa com o Lopes pelo Telegram: manda os avisos
de `avisos/`, repassa literal o que o Lopes escrever e responde "como está o dia"
lendo `secretario.py estado`. Quem decide e interpreta é o Claude. Quem aprova é o
Lopes. Onde este manual diz "o Hermes faz", leia "o secretário faz".

**Pastas.** Trabalho em `~/laboratorio` (ext4, clone da branch `laboratorio`);
espelho de relatórios e avisos em `C:\Jarvis\laboratorio\relatorios`.
Detalhes técnicos: `3 - Documentos/Documentação/LABORATORIO_LOCAL.md`.

## 1. Expediente (horário de São Paulo)

| Hora | O Hermes faz |
|---|---|
| 07h30 | Confere que o Windows está acordado (`ngu-placa.exe acordado` aberto pelo agendador do Windows). Lê `plano-do-dia.json`. Manda ao Lopes **"Iniciamos o dia"**: pautas, filas e horário previsto de cada uma. Registra `abertura` no diário. |
| 07h30–18h30 | Roda as filas em ordem, no máximo 2 baterias ao mesmo tempo. Uma fila só começa se o **fim estimado** couber até 18h30. Ao fim de cada fila, chama o Claude (seção 4). |
| 18h30 | Não começa mais nada. O que ainda roda segue até 19h; se passar, encerra com log parcial (`ngu-placa --limite-min`). |
| 19h00 | Chama o Claude para o **relatório do dia**. Manda ao Lopes o aviso de fechamento com o link. Registra `fechamento`. |

O Lopes só recebe dois avisos por dia (abertura e fechamento), salvo se pedir mais ou se algo travar.

## 2. Arquivos (pasta `laboratorio/` na VM, espelho da branch `laboratorio`)

```text
plano-do-dia.json        o Claude escreve; o Hermes lê às 07h30
filas/F-0001.json        uma fila = um pacote de baterias com orçamento de tempo
baterias/BAT-xxxx.json   as condições de mundo (formato da Placa + bloco taxonomia)
execucoes/…              logs do ngu-placa (o Hermes só grava, nunca edita)
rodadas/R-xxxx/          PRONTO.json e RODADA.md de cada fila fechada
relatorios/              R-xxxx.md (por rodada) e DIA-AAAA-MM-DD.md (do dia)
registro/mundos.jsonl    uma linha por placa (o Claude acrescenta)
registro/tempos.jsonl    uma linha por bateria rodada (o Hermes acrescenta)
hermes/diario.jsonl      tudo que o Hermes fez, com hora (auditoria)
hermes/tokens.jsonl      livro-caixa de tokens
```

### Fila

```json
{ "id": "F-0001", "rodada": "R-0010", "pauta": "falcao-pombo",
  "baterias": ["BAT-0038", "BAT-0039"], "paralelo": 2, "threads_por_bateria": 8,
  "estimativa_min": 70, "nao_comecar_depois_de": "17:20",
  "ao_terminar": "chamar_claude", "se_falhar": "chamar_claude" }
```

Ao terminar a fila, o Hermes grava `rodadas/<rodada>/PRONTO.json` no mesmo
formato do GitHub (`formato`, `rodada`, `commit`, `resultado`, `baterias`,
`logs`, `faltando`, mais `"maquina": "vm-local"`).

## 3. Tempo: estimar antes, medir depois

Cada bateria rodada vira uma linha em `registro/tempos.jsonl`:
`{bateria, maquina, nucleos, placas, lado, ticks, segundos, us_por_placa_tick}`.

Estimativa de uma bateria nova = mediana de `us_por_placa_tick` das baterias
parecidas (mesmo lado de placa) × placas × ticks ÷ núcleos, com margem de 30%.
Referência atual (GitHub, 4 núcleos): placa de 1.000 ≈ 1.000–2.500 µs por
placa·tick; de 1.500 ≈ 400–3.000; de 2.000 ≈ 700–4.700. Regime reprodutor
(muitas células) fica no topo da faixa. As medições da VM substituem estas.

## 4. Quando e como chamar o Claude

O Hermes chama o Claude **só** nestes momentos:

| Momento | Mensagem (modelo) |
|---|---|
| Fila fechou | `Fila F-0001 (rodada R-0010) fechada às HH:MM, resultado <ok/falha>. Logs em rodadas/R-0010/. Tempo previsto X min, real Y min. Sobram Z min até 18h30.` |
| Algo travou (2 falhas seguidas, máquina sem resposta) | `Travou: <o quê>, desde HH:MM. Tentei <o quê>. Filas paradas: …` |
| 19h00 | `Fechamento do dia: filas rodadas …, tokens do dia por pauta …. Escrever DIA-AAAA-MM-DD.md.` |
| O Lopes mandou algo pelo Telegram | Repassa a mensagem **literal**, com a hora. |

O Hermes **não** interpreta resultado, **não** monta bateria e **não** muda
fila por conta própria. Se a fila seguinte não couber no tempo, ele pula para a
próxima que caiba e avisa o Claude na mesma chamada.

## 5. Livro-caixa de tokens

Uma linha por chamada, nos dois sentidos:

```json
{ "hora": "2026-12-20T10:42:00-03:00", "sentido": "hermes->claude",
  "pauta": "falcao-pombo", "motivo": "fila_fechou", "fila": "F-0001",
  "tokens_entrada": 0, "tokens_saida": 0, "cache_leitura": 0, "cache_escrita": 0,
  "custo_equivalente_usd": 0, "cota": "assinatura", "turnos": 0 }
```

`sentido` também pode ser `claude->hermes` (instruções que o Claude devolve).
No fechamento, o Hermes soma por pauta e por sentido; o relatório do dia mostra
"quanto cada pauta gastou" e "quanto gastou a conversa Hermes ↔ Claude".

## 6. Auditoria

Tudo que o Hermes faz entra em `hermes/diario.jsonl` com hora: abertura, início
e fim de cada bateria, chamada ao Claude, aviso ao Lopes, erro, fechamento.
Nada é apagado; correção é uma linha nova que aponta a antiga.

## 7. O que o Hermes nunca faz

- Mudar regra do motor, versão do app ou bateria já rodada.
- Apagar log, relatório ou linha de registro.
- Rodar depois das 19h sem pedido do Lopes.
- Aprovar algo em nome do Lopes.

## 8. Orçamento do Claude

Cada chamada usa `claude -p` com `--max-turns` e `--allowedTools` fixos. Há um teto
diário de tokens (`teto_tokens_dia` em `secretario.json`). Passou do teto, ou a
assinatura recusou: o secretário registra `cota_esgotada`, para de chamar e segue
só com as filas prontas. Se o fechamento das 19h não sair, o relatório do dia é
feito na abertura seguinte, antes de qualquer fila.
