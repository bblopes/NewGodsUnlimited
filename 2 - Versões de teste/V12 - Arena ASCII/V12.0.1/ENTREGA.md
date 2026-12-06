# V12.0.1 — Camadas e modo químico no ASCII

**Data:** 06/12/2026 · **Versão maior:** V12 — Arena ASCII · **Categoria:** 🖥️ Interface

## Pedido
- Camadas funcionando no ASCII (luz, corrente, cones, conflitos).
- Mapa químico como **modo de visualização**: um químico por vez, fundo na cor do químico (também por baixo das células), células numa cor de alto contraste com o químico, ignorando a cor da linhagem.
- No **PG**, dois degraus: o matiz é a assinatura emitida e a força da cor é a intensidade.
- Não achei onde ligar o ASCII no .exe da V12.0.0.

## Entregue
- **Seletor no cabeçalho**, ao lado de "Desenho ligado": **Clássico | ASCII**. Tecla **A** alterna. Também em **Camadas › Visual da arena**.
- **Luz:** fundo de cada caractere na escala de cores da luz (legenda e valor sob o mouse como no clássico).
- **Corrente:** setas em grade esparsa, tamanho fixo na tela.
- **Cones:** anel pontilhado `·` no alcance do sensor; na célula selecionada, mais denso e com raios `:`.
- **Conflitos:** `!` vermelho sobre a célula.
- **Modo químico:** fundo na cor do químico (PF verde, C0–C7 roxo), mais forte onde há mais ppm, também por baixo das células. Células em cor de contraste (PF magenta, C0–C7 amarelo, PG branco); fito e biomassa ficam neutros. "Todos" some no ASCII (um químico por vez); voltando ao clássico ele reaparece.
- **PG:** o matiz de cada casa é a direção média da assinatura genética de quem emitiu ali; a força da cor é a intensidade.
- **O que muda para você:** no ASCII, as camadas passam a aparecer. A simulação não muda.

## Medição
O motor ganhou só uma leitura (`pg_signature_moment`) usada para montar o mapa do PG na tela; nada da simulação muda, então o hash é igual ao da V12.0.0. O frame cresce 9 KB só com o PG ligado (um byte de matiz por casa, 128×72).

| Teste (Chrome, arena 1000×560, 300 células, 6.000 fitos) | Desenho por quadro |
|---|---|
| Luz + corrente + cones, 1× | ~5 ms |
| Modo químico PF, mundo quase inteiro | ~9 ms |
| Modo químico PG, 1× | ~3 ms |

**Resultado honesto:** medido fora do app, com dados de mentira. O pior caso é o mundo inteiro com químico (um cálculo de fundo por caractere); fica dentro de um quadro a 60 Hz. A comparação no app é a V12.0.3.

## Como testar
1. No cabeçalho, clique em **ASCII** (ou tecla **A**).
2. Em **Camadas**, ligue **Vetores da corrente** e **Cones dos sensores**.
3. Ligue **Mostrar mapa químico** e escolha **PF**: fundo verde, células magenta. Escolha **PG**: cores por assinatura.
4. Desligue o mapa químico: as cores das linhagens voltam.

## Ficou de fora
- Contorno das colônias, Spotter e ferramentas de mapa em caracteres: **V12.0.2**.
- Medição de quadros/s Clássico × ASCII no app: **V12.0.3**.
