# V13.8.0 — Duas espécies: vegetariano e canibal

**Data:** 25/12/2026 · **Versão maior:** V13 — Placa de Petri · **Categoria:** ✨ Funcionalidade

## Pedido
- Separar as células em duas espécies, **vegetariano** e **canibal**, mais o fitoplâncton (Lopes, 24/12).
- O vegetariano nunca pode ter o motor de fagocitose. O canibal tromba no fito e não come.
- Sem marca no corpo: o canibal emite um feromônio só dele, obrigatório, ligado no cérebro e com custo pequeno.
- O vegetariano nasce com a fiação que sente esse feromônio. Pode evoluir para emitir também.
- Tudo vale no Sandbox **e** na Placa de Petri.

## Entregue
- **O que muda para você:** um botão, **Preparar as duas espécies**, no Sandbox (Execução › Condições iniciais) e na Placa (Experimento › Em cada placa). Ele escolhe as fundadoras e as regras que sustentam as duas. Sem usá-lo, o mundo é o de antes.
- **Vegetariano:** come fito e biomassa. Ligação que chegue em Fagocitar não funciona nele. Nasce nadando para longe do feromônio do canibal (**PC**).
- **Canibal:** só come células, inclusive outros canibais. Empurra o fito em que encosta. Emite PC sempre, no mínimo 25%, e o cérebro pode emitir mais. Usa o PC para se afastar dos outros canibais e atacá-los menos.
- **A espécie não muta:** a filha é sempre da espécie da mãe.
- **Na arena,** o canibal tem contorno vermelho (no ASCII, é todo vermelho). É só para você ver: as células não enxergam isso.
- **Demografia por espécie:** quantos há, do que morrem, de onde vem a energia, quem sente o PC e quantos vegetarianos o imitam.
- **Camadas › Mapa químico** ganhou o **PC**.
- **Biologia** ganhou três regras do canibal: energia mínima para se dividir (1.500), gasto por tick (15% do vegetariano) e quantos vegetarianos nascidos no mundo ele espera antes de entrar (100).

## Medição
- **Mundo igual sem as espécies:** 24 placas da BAT-0038 até 5 mil ticks e 4 até 25 mil deram os mesmos hashes da V13.7.0. O hash só é outro em mundo com vegetariano ou canibal.
- **Convivência na placa de 2.000 (a que o botão prepara):** 4 seeds até 16 mil ticks, as duas espécies vivas nas 4.

| Seed | Vegetarianos | Canibais | Nasceram canibais |
|---|---|---|---|
| 301 | 627 | 55 | 227 |
| 302 | 572 | 130 | 619 |
| 303 | 429 | 114 | 582 |
| 304 | 531 | 86 | 388 |

- **Sandbox, mapa padrão:** 1 seed até 11 mil ticks. Os 40 canibais viraram 110, com 2.110 vegetarianos.
- **Testes:** 190 do motor (8 novos) e 21 da interface.

**Resultado honesto:** o tamanho do mundo decide. Em placas de 1.000 os canibais são poucos e sumiram em 2 de 4 seeds antes de 30 mil ticks. Quem mais mata canibal é outro canibal. O reconhecimento pelo PC nasce fraco de propósito: com mais peso, eles paravam de caçar e morriam de velhice. As telas foram conferidas no navegador com o motor de verdade, não no `.exe` do Windows.

## Como testar
1. **Sandbox › Execução › Condições iniciais:** clique em "Preparar as duas espécies" e reinicie. Primeiro cresce o fito, depois entram os vegetarianos e, com 1.000 nascidos, os canibais. O topo mostra a espera.
2. **Demografia:** os cartões "Vegetarianos e canibais" e "De que morrem os canibais".
3. **Camadas › Mapa químico › PC:** veja o cheiro dos canibais e os vegetarianos em volta.
4. **Placa de Petri › bateria nova › Experimento:** o mesmo botão, depois "Salvar para rodar". A Demografia ganhou a aba Espécies.

## Ficou de fora
- **Escala de energia:** a calibração do ecossistema continua na outra conversa. Os números daqui são um ponto de partida.
- **Terceiro canal químico:** nas duas espécies o P3 vira o PC, porque só sobravam 2 endereços livres no cérebro. P1 e P2 continuam livres.
- **Biomassa:** o canibal não come, porque ela também é resto de fito. Comendo, ele vivia sem caçar mesmo depois da última presa.
- **Canibais na espera** não vão para o save. Salve a run depois que eles entrarem.
- Fisionomia mais rica do corpo fica para depois, como combinado.
