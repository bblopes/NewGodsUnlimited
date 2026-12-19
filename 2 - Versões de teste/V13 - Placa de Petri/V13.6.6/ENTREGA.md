# V13.6.6 — Secretário do laboratório local

**Data:** 19/12/2026 · **Versão maior:** V13 — Placa de Petri · **Categoria:** 🧰 Ferramenta

## Pedido
- "Não executa nada no GitHub… a gente tem que executar aqui": as rodadas rodam no Linux do PC.
- Expediente auditável: começa 7h30, tudo termina até 18h30, encerra às 19h, com aviso de início e relatório de fechamento.
- Um "secretário" que agenda, roda as filas, chama o Claude quando termina e conta os tokens nos dois sentidos.

## Entregue
- **`secretario.py`** (Python padrão): abre o dia, roda filas com até 2 baterias em paralelo, estima o tempo pelo histórico do PC, fecha cada rodada no mesmo formato do GitHub, chama o Claude com limite de turnos e ferramentas, registra tokens, conversa e diário, fecha o dia.
- **Timers do systemd** (7h30, a cada 5 min, 19h) e **`instalar.sh`**.
- Documento `3 - Documentos/Documentação/LABORATORIO_LOCAL.md`.
- **O que muda para você:** nada no .exe. Depois de instalar, o laboratório roda sozinho no WSL, e você recebe dois avisos por dia.

## Medição
| Teste | Resultado |
|---|---|
| Dia simulado (ngu-placa e Claude falsos, 3 baterias, paralelo 2) | abriu, rodou 2 + 1, fechou a rodada, chamou o Claude, registrou tempos e tokens, fechou o dia e marcou o relatório pendente quando o Claude não o escreveu |

**Resultado honesto:** testado com programas falsos no lugar do `ngu-placa` e do Claude. O primeiro dia de verdade no WSL é o teste real: horário dos timers, linger do systemd e cota da assinatura.

## Como testar
1. No WSL: `bash instalar.sh /caminho/do/ngu-placa`.
2. `python3 -I ~/laboratorio/scripts/secretario.py estado` mostra o dia.
3. Às 7h30 aparece `~/laboratorio/avisos/<dia>-abertura.md`.

## Ficou de fora
- Os modos Normal e Sem gráficos do app Windows, comandados pela Fila (frente da ponte com o Big Brother).
- Painel de estatísticas (depois que a arquitetura estabilizar).
