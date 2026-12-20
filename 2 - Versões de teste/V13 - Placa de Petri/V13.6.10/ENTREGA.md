# V13.6.10 — Laboratório a madrugada inteira

**Data:** 19/12/2026 · **Versão maior:** V13 — Placa de Petri · **Categoria:** 🧰 Ferramenta

## Pedido
- O laboratório rodando a madrugada inteira, sem limite de horário, com o relatório pronto ao acordar (pedido do Lopes ao Big Brother, 19/12, 20h42).
- Ciclo sozinho: bateria termina → secretário registra → Claude local interpreta e encadeia → secretário roda a próxima.
- Push só na branch `laboratorio`, nunca na `main`.

## Entregue
- **Jornada contínua:** `secretario.py abrir --continuo --parar-em 06:30`. Atravessa a meia-noite, fecha sozinha em `parar_em` e escreve o **relatório da manhã** (`relatorios/NOITE-<data>.md`). O `fechar` das 19h não a encerra. O estado fica em `dias/<data>-noite/`, sem pisar no expediente do mesmo dia.
- **Teto da noite:** 800 mil tokens (entrada + saída, sem cache) e 12 chamadas do Claude. O fechamento sempre tem a sua chamada.
- **Git travado:** o `instalar.sh` atualiza o clone e instala um gancho `pre-push` que só deixa subir a branch `laboratorio`. O Claude local não tem mais `git` de escrita; quem faz commit e push é o secretário.
- **Na branch `laboratorio`:** `CLAUDE.md` com as instruções fixas do Claude local, filas da madrugada (F-0000 régua do PC, F-0001 FP-3, F-0002 FP-4), plano da noite e `secretario.json`.
- **O que muda para você:** nada no app. Ao acordar, o relatório da madrugada está em `relatorios/` e no espelho `C:\Jarvis\laboratorio\relatorios`.

## Medição
Motor igual. Jornada contínua simulada com `ngu-placa` e `claude` falsos: abriu, o `fechar` foi ignorado, a fila F-0000 rodou e fechou, o Claude foi chamado, a fila que não cabia ficou para depois, e a jornada fechou sozinha com o relatório da manhã. O gancho `pre-push` deixou subir `laboratorio` e barrou `main`.

**Resultado honesto:** a noite de verdade (WSL, `.exe` e Claude logado) só se prova no Big Brother. As estimativas de tempo ainda usam o padrão do GitHub até a primeira bateria no PC entrar em `registro/tempos.jsonl`.

## Como testar
1. No Big Brother: `bash instalar.sh` (pela pasta `laboratorio-local` da `main`).
2. `NGU_LAB=~/laboratorio python3 -I ~/laboratorio/scripts/secretario.py abrir --continuo --parar-em 06:30`.
3. `... secretario.py estado` mostra a fila F-0000 rodando.

## Ficou de fora
- Telegram (o Hermes lê `avisos/`).
