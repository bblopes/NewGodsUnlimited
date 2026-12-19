# PC acordado para uma noite de baterias (V13.6.5)

## O que o NGU faz sozinho

- **Placa de Petri (.exe):** enquanto houver placa rodando, por você ou por um
  roteiro do Claude, o programa pede ao Windows para não suspender nem
  hibernar. Pausou, concluiu ou encerrou: solta. A tela pode apagar.
- **Sandbox:** continua com o "Manter Windows ativo" da aba Sessão.
- **`ngu-placa` (sem tela):** segura o PC enquanto a bateria roda. No WSL ele
  pede pelo `powershell.exe` do Windows, e solta quando termina ou cai. Se o
  Windows Update tiver um reinício pendente, ele avisa no começo.
- Bloquear a tela (Win+L) não atrapalha: a simulação continua.

Para conferir: abra o PowerShell e rode `powercfg /requests`. Com a placa
rodando, o NGU aparece em SYSTEM.

## O que um programa não consegue impedir

O **reinício do Windows Update**. Antes de uma noite de baterias:

1. Configurações › Windows Update › **Pausar atualizações** por 1 semana.
2. Ou: Configurações › Windows Update › Opções avançadas › **Horário ativo**,
   cobrindo a madrugada.
3. Se houver "Reinicialização pendente", reinicie antes de começar.

E, se estiver num notebook, deixe na tomada: na bateria o Windows pode
suspender mesmo com o pedido.
