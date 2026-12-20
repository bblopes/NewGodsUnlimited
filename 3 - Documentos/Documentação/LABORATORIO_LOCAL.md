# Laboratório local: o secretário (V13.6.6, V13.6.8)

**V13.6.8:** as baterias rodam no `ngu-placa.exe` do Windows (`C:\Jarvis\laboratorio\bin\`), sem o teto de 8 GB do WSL. O secretário continua no WSL e chama o .exe pela interoperabilidade; as saídas vão para `C:\Jarvis\laboratorio\execucoes\` e são copiadas para `~/laboratorio/execucoes` quando a fila fecha. Threads = núcleos − 2, divididos pelas baterias em paralelo. Medições com `maquina: windows-local`.

As rodadas rodam no PC do Lopes, no Linux do WSL. Quem toca o dia é o
**secretário**, um programa (`5 - Código-fonte/laboratorio-local/secretario.py`,
só Python padrão) que executa o Manual do Hermes. O Hermes (LLM) fica só com o
Telegram: lê `avisos/` e repassa as mensagens do Lopes.

## O dia

| Hora | Timer do systemd | O secretário |
|---|---|---|
| 07h25 | Agendador do Windows (lado do Big Brother) | `ngu-placa.exe acordado --limite-min 690` e `wsl.exe --exec sleep 43200` seguram o Windows e o WSL. |
| 07h30 | `ngu-secretario-abrir` | Cria `EXPEDIENTE.lock`, faz o relatório pendente de ontem (se houver), escreve `avisos/<dia>-abertura.md` e começa as filas. |
| a cada 5 min | `ngu-secretario-ciclo` | Vê quem terminou, fecha a fila (`rodadas/<R>/PRONTO.json` e `RODADA.md`, tempo em `registro/tempos.jsonl`), chama o Claude e começa o que couber. |
| 18h30 | — | Nada novo começa. Fila que não cabe fica para amanhã (`pulada_hoje`). |
| 19h00 | `ngu-secretario-fechar` | Chama o Claude para `relatorios/DIA-<dia>.md`, escreve `avisos/<dia>-fechamento.md`, tira o `EXPEDIENTE.lock`. |

## Jornada contínua (V13.6.10): a madrugada inteira

`secretario.py abrir --continuo --parar-em 06:30` abre uma jornada sem expediente. Ela atravessa a meia-noite, guarda o estado em `dias/AAAA-MM-DD-noite/` e fecha sozinha no ciclo que passar de `parar_em`, com o **relatório da manhã** em `relatorios/NOITE-AAAA-MM-DD.md` e o aviso `avisos/...-relatorio-da-manha.md`. O `fechar` das 19h não a encerra. Nada começa nos últimos 30 min (`continuo_ultimo_inicio_min`).

Limites da noite (em `secretario.json`): `teto_tokens_continuo` (800 mil, entrada + saída sem cache) e `max_chamadas_claude` (12). O fechamento sempre tem a sua chamada, mesmo com o teto estourado.

Segurança do git: o `instalar.sh` põe um gancho `pre-push` no clone que só deixa subir `refs/heads/laboratorio`. O Claude local não usa git para escrever; quem faz commit e push é o secretário. As instruções fixas do Claude local ficam no `CLAUDE.md` da branch `laboratorio`.

## Regras do secretário

- No máximo `paralelo` baterias ao mesmo tempo (padrão 2), cada uma com `núcleos ÷ paralelo` threads.
- Cada bateria recebe `--limite-min` para terminar antes das 18h55 com log parcial, se for o caso.
- Uma fila só começa se a estimativa (histórico de `registro/tempos.jsonl` do PC, com margem de 30%) couber até 18h30.
- Chamada ao Claude: `claude -p` com `--max-turns` e `--allowedTools` fixos. Cada chamada vai para `hermes/tokens.jsonl` (entrada, saída, cache, custo equivalente, `cota: assinatura`) e o texto, nos dois sentidos, para `hermes/conversa.jsonl`.
- Teto diário de tokens (`teto_tokens_dia`). Passou do teto ou a assinatura recusou: `COTA_ESGOTADA`, e o dia segue só com as filas já prontas.
- Tudo vai para `hermes/diario.jsonl`. Relatórios e avisos são copiados para `C:\Jarvis\laboratorio\relatorios`. Se `~/laboratorio` for um clone, commit e push na branch `laboratorio`.

## Instalar (uma vez)

```bash
bash "5 - Código-fonte/laboratorio-local/instalar.sh"            # baixa o ngu-placa da Release mais nova
bash "5 - Código-fonte/laboratorio-local/instalar.sh" <caminho>  # ou usa um binário que já está no PC
```

Configuração em `~/laboratorio/secretario.json` (horários, paralelo, teto de tokens, caminhos).
Ver o dia: `python3 -I ~/laboratorio/scripts/secretario.py estado`.
