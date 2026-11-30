# V9.0.0 — Cérebro pela fiação, fito vermelho, membrana de verdade e mutação da mutação

**Data:** 30/11/2026 · **Versão maior:** V9 — Simbiose e genoma · **Categoria:** ✨ Funcionalidade

## Pedido
- Neurônio (interno ou motor) não pode ficar "desligado geneticamente": ele funciona só se tiver ligação. Sem ligação, não funciona e não custa nada. Interno que só recebe e não chega a um motor também não paga ("não punir quem expande o cérebro").
- Biomassa só fica presa em colônia **com membrana**. Sem membrana, fica solta.
- **Fito vermelho (Doomsday Protocol):** 1 chance em 50 (ajustável) de nascer vermelho numa colônia com membrana de pé. Não faz fotossíntese e não se divide. Digere uma quantidade fixa da biomassa presa da colônia, fica com 10% e repassa 90%, em partes iguais, só aos fitos ligados a ele. Não tira nada dos vizinhos. Sem biomassa, morre. Também morre de idade e conta como borda. Calibrar de baixo para cima: ele repassa metade do que um fito gera.
- Célula sem o motor Queimar funcionando **não pode atravessar** membrana de pé.
- **A1, mutação da mutação:** reguladores por registro **e** por campo, móveis (o alvo também muta), em camadas que multiplicam, nível de 0 (congela) a 8×. Eles mesmos têm a mutação regulada (mutação da mutação da mutação), entram na cor, no PG e na semelhança, e começam neutros.
- Tudo numa entrega só. O Genome Disclose (PDF) fica para depois.

## Entregue
- **Cérebro pela fiação:** um nó funciona quando está num caminho de algum sensor até algum motor, por ligações ativas e legais. Os 31 bits antigos de ligado/desligado viraram vestígio: ficam em 1 e não mutam. Interno sem saída para motor, interno que ninguém alimenta e motor sem ligação ficam parados e não custam nada. A Baseline passa a pagar só por 7 nós (I0 da queima, 4 de nado, Reproduzir e Queimar), em vez de 13.
- **Saves antigos:** ao abrir uma run ou um indivíduo da V8, as ligações que o bit antigo matava são desligadas, então o comportamento salvo continua o mesmo.
- **Biomassa:** só colônia com membrana retém a biomassa de quem morre. Colônia que perde a membrana solta a biomassa que tinha.
- **Fito vermelho:** pinta de vermelho no mapa. Por tick, digere 0,31 (padrão) da biomassa presa da colônia. Fica com 10% e paga os mesmos 10% de manutenção, então só sobrevive enquanto houver biomassa. Os 90% vão em partes iguais para os fitos ligados a ele, que usam como se tivessem produzido (divididos pelos genes Estoque, Membrana e Coesão). Conta: um fito em luz plena gera 0,552/tick; o vermelho repassa 0,279 (metade). Sem fitos ligados, ele digere só a própria manutenção. O livro-caixa da biomassa ganhou a linha "digerida pelos vermelhos" e continua fechando.
- **Membrana de pé:** quando a grossura-alvo da colônia passa da grossura de bloqueio, **todo** nó da borda segura a célula, mesmo um trecho fino (recém-nascido ou pobre). Só abre o trecho que o Queimar levou abaixo do bloqueio, e ele fecha de novo quando regenera. A borda virou parede firme mesmo com pouca coesão. Antes, bastavam um trecho fino ou uma borda mole para a célula entrar sem queimar.
- **A1, mutadores:** o genoma ganhou 24 genes mutadores de 16 bits: ativo, tipo, endereço, campo e nível.
  - Tipos: **geral**, **região** (fiação, alcance, canais, longevidade, mutadores), **registro** (os 19 bits de uma ligação) e **campo** (origem, destino, peso ou ativo de uma ligação).
  - Nível: 0 congela, 8 é neutro (1×), 15 é 8×, em escala logarítmica.
  - Camadas multiplicam: geral × região × registro × campo, com teto de 1/16 por bit.
  - O endereço muta como qualquer bit, então o mutador "anda" pelo genoma.
  - Um mutador da região "mutadores" regula os próprios mutadores (mutação da mutação da mutação).
  - Geral e "longevidade" também mexem na chance do gene de idade.
  - Todos nascem desligados (neutros) e entram na cor, no PG e na semelhança. O inspetor mostra os ativos em palavras.
- **A4 de brinde (mesma migração):** os canais P1–P3 saíram de dentro do registro 63 e ganharam região própria. Mudar a ligação 63 não troca mais de canal.
- Sliders novos em Biologia › Fitoplâncton: **Fito vermelho · chance** (2%) e **Fito vermelho · consumo** (0,31/tick), e a leitura "Vermelhos".
- **O que muda para você:**
  - O genoma foi de 157 para 207 bytes.
  - Runs e indivíduos da V8 abrem normalmente; as runs salvas nesta versão não abrem na V8.
  - A cor das linhagens muda um pouco, porque ela passa a ver os bits novos.
  - Colônias sem membrana não seguram mais biomassa.

## Medição
CI do GitHub, mesma máquina e mesma execução, main (V8.1.1) × V9.0.0. Os 122 testes do motor passam, 12 deles novos (regra do cérebro, migração, fito vermelho, membrana, mutadores).

| Caso | V8.1.1 (ticks/s) | V9.0.0 (ticks/s) | Ganho | Estado igual | Comportamento igual | População final V8 → V9 |
|---|---:|---:|---:|---|---|---|
| realista-100 | 9.517 | 5.945 | 0,62× | não | não | 0 → 1 |
| estresse-300 | 1.306 | 975 | 0,74× | não | não | 28 → 137 |
| sessao-100 | 691 | 822 | 1,19× | não | não | 0 → 0 (biomassa 2.059 → 607) |
| sessao-200 | 651 | 804 | 1,23× | não | não | 0 → 0 (biomassa 2.141 → 561) |

**Resultado honesto:** o hash mudou de propósito, porque a regra mudou. Como o comportamento mudou, a velocidade não é comparável caso a caso. No estresse, o cérebro mais barato (nó sem caminho não paga) fez **5× mais células sobreviverem** (28 → 137), e mais células custam mais por tick. Nas sessões, que são o cenário mais perto do seu uso, a V9 ficou **~1,2× mais rápida**: com a biomassa solta das colônias sem membrana, sobra **~70% menos biomassa** no mapa. O nascimento ficou um pouco mais caro (genoma de 1.649 bits e mutadores), o que pesa mais no cenário realista, que é pequeno e rápido.

## Como testar
1. Abra a V9.0.0 e rode com o seu setup (colônia mínima 40).
2. Em Biologia › Fitoplâncton, confira "Vermelhos". Quando surgirem colônias com membrana, aparecem pontos vermelhos dentro delas, e os fitos encostados neles ficam mais cheios enquanto houver biomassa presa.
3. Observe uma célula da Baseline encostada numa colônia com membrana: ela só entra quando o Queimar dispara. Células sem o caminho de queima ficam do lado de fora.
4. Em Células › Indivíduo › Código genético, veja a seção **Mutadores** (0 de 24 ativos no começo) e, com o tempo, os primeiros que ligarem.
5. Abra uma run salva na V8.1.1: ela deve continuar igual.

## Ficou de fora
- **Genome Disclose (PDF):** fica para depois, como você pediu.
- **A2, neurônio genético** (viés, inclinação e limiar como genes), **A3, longevidade dentro do genoma** e os **presets** da antiga proposta V9 ficaram para a próxima entrega desta V9.
- O fito vermelho ainda não tem lógica de simbiose (decidir quem recebe, guardar reserva). Ficou a base para isso.
