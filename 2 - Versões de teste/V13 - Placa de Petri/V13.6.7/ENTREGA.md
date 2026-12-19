# V13.6.7 — ngu-placa na Release

**Data:** 19/12/2026 · **Versão maior:** V13 — Placa de Petri · **Categoria:** 🧰 Ferramenta

## Pedido
- Rodar o laboratório no Linux do PC (Big Brother, WSL) e segurar o Windows com a tarefa das 7h25: os dois precisam do `ngu-placa` atualizado num caminho fixo.

## Entregue
- A Release de cada versão passa a trazer, além do .exe do app, o **`ngu-placa.exe`** (Windows: `acordado` e baterias sem tela) e o **`ngu-placa`** (Linux, para o WSL).
- Os dois ficam no PC em `4 - Dados\Laboratorio\bin\`. No WSL, `bash instalar.sh` sem argumento baixa o `ngu-placa` Linux da Release mais nova (o WSL não precisa enxergar o D:). Com um caminho, usa aquele binário.
- Secretário: com menos de 4 núcleos, roda 1 bateria por vez.
- **O que muda para você:** o app é o mesmo da V13.6.5 (só muda o número).

## Medição
Motor igual. A entrega só muda o empacotamento.

**Resultado honesto:** a build Linux sai de uma máquina Ubuntu do GitHub; se o WSL tiver uma glibc muito antiga, o binário pode não abrir. O Ubuntu atual do WSL é mais novo que a máquina do GitHub, então não deve acontecer.

## Como testar
1. Na pasta `4 - Dados\Laboratorio\bin\`: `ngu-placa.exe exemplo` imprime uma bateria.
2. No WSL: `~/.local/bin/ngu-placa exemplo`.

## Ficou de fora
- Os modos Normal e Sem gráficos comandados pela Fila (frente da ponte).
