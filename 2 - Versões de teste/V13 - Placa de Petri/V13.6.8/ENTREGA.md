# V13.6.8 — Baterias do expediente no Windows

**Data:** 19/12/2026 · **Versão maior:** V13 — Placa de Petri · **Categoria:** 🧰 Ferramenta

## Pedido
- As baterias do expediente rodam no `ngu-placa.exe` do Windows, para não ficarem presas aos 8 GB do WSL (decisão do Lopes com o Big Brother).
- O secretário continua no WSL e não chama mais o `powershell.exe`.

## Entregue
- **Secretário:** dispara o `ngu-placa.exe` em `C:\Jarvis\laboratorio\bin\` pela interoperabilidade do WSL, com caminhos convertidos para o Windows; saídas em `C:\Jarvis\laboratorio\execucoes\`, copiadas para `~/laboratorio/execucoes` no fechamento da fila; threads = núcleos − 2; medições com `maquina: windows-local`.
- **`instalar.sh`:** baixa o `ngu-placa.exe` da Release mais nova para `C:\Jarvis\laboratorio\bin\`.
- **`ngu-placa` Linux:** não chama mais o `powershell.exe` (religa com `NGU_ACORDADO_WSL=1`). O Windows fica acordado pelo próprio `ngu-placa.exe` e pela tarefa das 7h25.
- **O que muda para você:** nada no app. No expediente, as baterias aparecem como processos `ngu-placa.exe` no Gerenciador de Tarefas.

## Medição
Motor igual. Dia simulado com um `.exe` falso: fila fechada com `maquina: windows-local` e logs copiados de volta.

**Resultado honesto:** a interoperabilidade WSL → Windows e os caminhos `\\wsl.localhost\...` das baterias só se provam no PC de verdade.

## Como testar
1. No WSL: `bash instalar.sh` (quando o Big Brother liberar).
2. `ls /mnt/jarvis/laboratorio/bin/` mostra o `ngu-placa.exe`.

## Ficou de fora
- Telegram (o bot ainda vai ser criado).
