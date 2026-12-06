# V12.0.2 — Colônias, Spotter e ferramentas em caracteres

**Data:** 06/12/2026 · **Versão maior:** V12 — Arena ASCII · **Categoria:** 🖥️ Interface

## Pedido
- Contorno das colônias no ASCII com `- |` (aprovado no mock), colônia aberta e colônia sob o mouse.
- Spotter: predador e presa entre `[ ]`, ligados por `~~~`.
- Ferramentas de mapa (pincel de parede/borracha, pincel de luz/sombra), fantasma de inserção e flags em caracteres, encaixando na grade.

## Entregue
- **Colônias:** cada caractere a até 27 u de um fito de colônia com membrana pertence a ela; o contorno `-` (em cima e embaixo) e `|` (dos lados) fica por fora, em verde. Trecho queimando: contorno amarelo.
- **Colônia aberta no painel:** fundo amarelo e contorno amarelo piscando. **Sob o mouse:** fundo verde-claro e contorno claro (o balão com o ID continua).
- **Ligações entre fitos** no 2× e no 4×: `-` `|` `/` `\` entre fitos ligados.
- **Spotter:** predador e presa entre `[ ]` vermelhos, ligados por `~~~`. Mesma regra do clássico: todos com a aba aberta ou com o detector pausando; senão, só o que está sendo seguido.
- **Flags:** mastro `|` com bandeira `>n` em amarelo.
- **Fantasma de inserção:** anel `:` com fundo tingido, `@` (célula) ou `%` (fito) no centro; azul onde pode, vermelho onde não pode.
- **Pincel de parede:** fundo cinza e anel `+` no raio, `█` no centro. **Borracha:** o mesmo em vermelho com `x`. **Luz/sombra:** anel `*` no raio e anel `.` na força da borda.
- **Célula sob o mouse:** fundo clareado na cor dela (no lugar do anel branco do clássico).
- Fundo das casas pintado por cor de uma vez (menos trocas de cor por quadro).
- **O que muda para você:** no ASCII, nada mais é desenhado em vetor por cima da arena. O clássico não muda. A simulação não muda.

## Medição
Só interface (`ascii.js` e `app.js`); nenhum arquivo do motor mudou, então o estado é igual ao da V12.0.1 por construção. A medição da V12.0.1 (execução 47692962086) deu estado igual à `main` nos 4 casos, com ganho de 0,97× a 1,01× (ruído).

Desenho por quadro no Chrome de teste (arena 1085×820, 300 células, 6.000 fitos, 40 colônias com membrana):

| Vista | V12.0.1 | V12.0.2 |
|---|---|---|
| 1× | 0,5 ms | 1,0 ms |
| 2× (com ligações) | 0,8 ms | 1,5 ms |
| 1× com colônia aberta | 0,3 ms | 3,6 ms |
| Mundo inteiro | 4,3 ms | 12 ms |

**Resultado honesto:** a montagem das colônias custa menos de 0,5 ms. A diferença no mundo inteiro vem de um degrau do Chrome de teste: quando o quadro passa de uns 3.800 caracteres, cada cópia de caractere fica mais cara. O mesmo salto acontece sem colônias, só com mais fitos soltos. Isso pode não acontecer no WebView do Windows; o número real vem do medidor no app (V12.0.3).

## Como testar
1. Clique em **ASCII** no cabeçalho (ou tecla **A**).
2. Passe o mouse sobre uma colônia: fundo clareia. Clique: ela abre no painel e fica amarela piscando.
3. Aproxime até **2×**: as ligações entre fitos aparecem.
4. Abra **Behavior Spotter**: predador e presa entre `[ ]` vermelhos, com `~~~` entre eles.
5. **Mundo › Mapa › Parede**: o pincel aparece em caracteres. **Mundo › Sol › Pintar luz**: anéis `*` e `.`.
6. **Inserir célula**: o fantasma fica azul em lugar livre e vermelho sobre uma célula.

## Ficou de fora
- Laço do mapa: não tem prévia no clássico nem no ASCII (o código existe, mas nenhuma ferramenta o liga).
- Medição de quadros/s Clássico × ASCII no app e comando `ascii_frame`: **V12.0.3**.
