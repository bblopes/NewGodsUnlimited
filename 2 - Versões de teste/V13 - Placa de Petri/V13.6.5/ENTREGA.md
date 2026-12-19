# V13.6.5 — Windows acordado

**Data:** 19/12/2026 · **Versão maior:** V13 — Placa de Petri · **Categoria:** 🧰 Ferramenta

## Pedido
- "Eu preciso de uma feature para garantir que o Windows não bloqueie" durante o trabalho AFK.
- Rodar as baterias também no Linux que já existe no PC.

## Entregue
- **Placa de Petri:** enquanto houver placa rodando (Rodar ou roteiro do Claude), o Windows não suspende nem hiberna. Pausou, concluiu ou encerrou, libera. Antes, só o Sandbox segurava o PC, e só quando ele mesmo estava rodando.
- **`ngu-placa`:** segura o PC enquanto a bateria roda. No WSL, pede pelo `powershell.exe` do Windows e solta quando termina ou cai. Avisa se o Windows Update tem um reinício pendente.
- **`ngu-placa acordado`:** só segura o Windows acordado por um tempo (padrão 690 min = 7h30 às 19h). Serve para os dias em que as baterias rodam na VM Linux: o Agendador de Tarefas do Windows abre isto às 7h30.
- Módulo novo `acordado` na biblioteca, usado pelos três.
- Guia `3 - Documentos/Documentação/PC_ACORDADO.md`: o que o NGU faz sozinho e o que ajustar no Windows Update antes de uma noite de baterias.
- **O que muda para você:** pode deixar uma bateria rodando na Placa e sair. A tela pode apagar, o PC não dorme.

## Medição
Não muda o motor: mesmo hash, a mudança é só o pedido ao Windows. O CI compila e roda os testes no Windows.

**Resultado honesto:** o reinício do Windows Update não dá para barrar por programa. O guia mostra como pausar antes. Quem protege contra isso de verdade é o "continuar de onde parou", que ainda não existe.

## Como testar
1. Abra o .exe, carregue uma bateria na Placa de Petri e clique Rodar.
2. No PowerShell: `powercfg /requests`. O NGU aparece em SYSTEM.
3. Pause a placa: a linha some.
4. Num terminal: `ngu-placa.exe acordado --limite-min 2` e `powercfg /requests` de novo. Depois de 2 min solta sozinho.

## Ficou de fora
- Aviso de reinício pendente na tela do .exe (hoje só no `ngu-placa`).
- Continuar bateria de onde parou.
