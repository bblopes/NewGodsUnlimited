# V12.0.0 — Arena em ASCII

**Data:** 06/12/2026 · **Versão maior:** V12 — Arena ASCII · **Categoria:** 🖥️ Interface

## Pedido
- Desenhar a arena em caracteres ASCII coloridos, mais leve e com outra cara, dentro do mesmo app.
- Célula de 1000 de energia com uns 6 caracteres de raio; grid que acompanha a janela.
- Zoom que aumenta a definição (mais detalhe por célula), não só amplia.
- Simulação numa camada, desenho em outra: painéis, gráficos e gaveta da célula continuam como estão.
- Mock aprovado em 06/12 (cores invertidas na seleção, `█` nas paredes, informações por nível de zoom).

## Entregue
- Botão **Clássico / ASCII** sobre a arena, ao lado de **Encaixar**. A escolha fica salva.
- No ASCII, a arena vira texto colorido: células em disco (`#` borda, `o :` corpo), fitoplâncton `, : %`, colônia `%` verde-escuro, biomassa `O .` marrom, paredes `█`.
- **Zoom em níveis** (roda do mouse para exatamente neles; a etiqueta mostra o nível):

  | Nível | Raio da célula de 1000 | O que aparece |
  |---|---|---|
  | 0,25× | 1,5 linha | `@` por célula; fito em densidade |
  | 0,5× | 3 linhas | disco sem número |
  | 1× | 6 linhas | borda, corpo e energia |
  | 2× | 12 linhas | + id e seta de direção |
  | 4× | 24 linhas | + barra de energia; na selecionada, idade e os neurônios reais (`*` ativo, `·` parado) |

- **Seleção:** cores invertidas (fundo na cor da linhagem) e `[ ]` piscando dos dois lados. Linhagem destacada: as outras células ficam cinza.
- Clique, dica do mouse, Seguir, inserir célula ou fito, flags, pincel do mapa e Spotter funcionam igual (mesma câmera).
- **O que muda para você:** nada até clicar em **ASCII**. A simulação não muda.

## Medição
Só interface: o motor não foi tocado, então o hash é igual ao da V11.1.0 (o CI confere).

| Teste (Chrome, arena 1000×560, 300 células, 6.000 fitos) | Tempo de desenho por quadro |
|---|---|
| Mundo inteiro (0,25×) | ~5 ms |
| 1× | ~2 ms |
| 4× | ~3,5 ms |

**Resultado honesto:** é a medição do desenho num teste fora do app, com um mundo de mentira. A comparação Clássico × ASCII no próprio app, em quadros por segundo, é a V12.0.3.

## Como testar
1. Abra o app e clique em **Clássico** (sobre a arena, canto inferior direito): ele vira **ASCII**.
2. Gire a roda do mouse sobre uma célula: a etiqueta passa por 0,25× → 4× e o detalhe aumenta.
3. Clique numa célula: ela fica em cores invertidas, com `[ ]` piscando, e a gaveta abre como sempre. No 4×, veja a idade e os neurônios.
4. Clique em **ASCII** para voltar ao clássico.

## Ficou de fora
- Camadas no ASCII (luz, corrente, modo químico, cones): **V12.0.1**. Até lá, com o ASCII ligado essas camadas não aparecem (voltam no Clássico).
- Contorno das colônias, Spotter e ferramentas de mapa em caracteres: **V12.0.2**.
- Medição de quadros/s Clássico × ASCII: **V12.0.3**.
