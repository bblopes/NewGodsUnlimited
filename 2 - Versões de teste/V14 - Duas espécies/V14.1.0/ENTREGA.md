# V14.1.0 — Só duas espécies: Vegetal e Carnívoro

**Data:** 25/12/2026 · **Versão maior:** V14 — Duas espécies · **Categoria:** ✨ Funcionalidade

## Pedido
- A população inicial só pode ter o **baseline carnívoro** e o **baseline vegetal**. Nada das 6 opções de antes, nem de "misturar com outra fundadora" (Lopes, 25/12).
- O vegetal não pode nem ter o motor de fagocitose. O carnívoro não deve ter o motor de queima de membrana, mas pode usar a informação do contato com ela.
- Bordinha verde no vegetal e vermelha no carnívoro, crescendo **para dentro** da célula, clara também na Placa de Petri.
- Ao interagir com uma célula, a espécie tem que ficar muito aparente. Os nomes são **Carnívoro** e **Vegetal**.

## Entregue
- **O que muda para você:** a população inicial virou duas linhas, "Baseline vegetal" e "Baseline carnívoro", com a quantidade de cada uma. É igual no Sandbox (Execução › Condições iniciais) e na Placa (Experimento › Em cada placa). O olho mostra o cérebro.
- **Um motor a menos em cada espécie:** o Fagocitar não existe no vegetal e o Queimar membrana não existe no carnívoro. Eles saíram do desenho do cérebro e do genoma dos baselines, e a mutação não consegue criá-los. O sensor de contato com a membrana continua nos dois.
- **Borda para dentro:** verde no vegetal, vermelha no carnívoro, no Sandbox e na Placa. No ASCII, que não tem borda, a letra toda leva a cor da espécie.
- **Espécie sempre à vista:** selo colorido no balão do mouse, faixa larga na ficha da célula, no indivíduo e na inserção, e selo na árvore genealógica. O canto da arena mostra quantos vegetais e quantos carnívoros estão vivos, e cada placa mostra os seus.
- **O programa abre com as duas espécies:** 360 vegetais e 40 carnívoros, com as regras em que elas conviveram nos testes. O mapa é o mesmo de antes. A bateria nova da Placa também já nasce assim.
- **Inserir célula:** os dois baselines, os salvos que têm espécie e o indivíduo médio **de cada espécie** (antes a média misturava as duas).

## Medição
- **As duas espécies sem o motor de queima**, placa de 2.000, 16 mil ticks: vivas nas 4 seeds.

| Seed | Vegetais | Carnívoros |
|---|---|---|
| 301 | 638 | 72 |
| 302 | 515 | 127 |
| 303 | 659 | 73 |
| 304 | 474 | 120 |

- **Mundo sem espécies:** 24 placas de uma bateria antiga até 5 mil ticks deram os mesmos indicadores da V13.7.0, no mesmo tempo (17,8 s e 17,5 s).
- **Testes:** 191 do motor (1 novo) e 22 da interface (1 novo).

**Resultado honesto:** mundo com carnívoro não repete a V14.0.0 na mesma seed, porque ele perdeu um motor. São só 4 seeds e 16 mil ticks. Na V14.0.0, 1 de 4 seeds perdeu os carnívoros entre 16 e 40 mil ticks, e isso não foi medido de novo aqui. As telas foram conferidas no navegador com o motor de verdade, não no `.exe` do Windows.

## Como testar
1. Abra o programa: ele já começa com as duas espécies. Primeiro cresce o fito, depois entram os vegetais e, com 1.000 nascidos no mundo, os carnívoros.
2. Aproxime com a roda do mouse, passe por cima de uma célula e clique nela.
3. **Execução › Condições iniciais:** mude as quantidades e reinicie. O olho mostra o cérebro de cada baseline.
4. **Placa de Petri › bateria nova › Todas iguais › Salvar para rodar.** Dê zoom numa placa para ver as bordas.

## Ficou de fora
- **Runs, baterias e presets antigos** continuam abrindo. Preset global com uma fundadora antiga abre com a mistura das duas espécies, na mesma quantidade de células.
- **Mudou o padrão de fábrica.** Preset seu que apontava para uma parte "Padrão de fábrica" passa a usar os números novos, incluindo o sol.
- **Indivíduos salvos sem espécie** continuam no banco, mas não aparecem na lista. Transformar um deles em Vegetal ou Carnívoro fica para depois.
- Nos arquivos, as chaves continuam `vegetariano` e `canibal`, para as baterias da V14.0.0 seguirem funcionando.
