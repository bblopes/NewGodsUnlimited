# V13.1.0 — Placa de Petri

**Data:** 12/12/2026 · **Versão maior:** V13 — Placa de Petri · **Categoria:** ✨ Funcionalidade

## Pedido
- Placas pequenas de 300 × 300 para testes 1 a 1: uma célula contra o fitoplâncton.
- Muitas placas individuais lado a lado, como grupos de controle, num modo próprio (diferente do Viveiro).
- A aba Execução vira **Experimento**, sem "Inserir células" e "Condições iniciais".
- Início de sessão "Como vamos trabalhar aqui?": **Manual** (clica numa placa e mexe só nela), **Todas iguais** (com seed variando ou não) e **Combinação de fatores** (de, até, passos; placas = produto dos passos × réplicas).
- Placas em disco, em favo que tende a um quadrado (7 placas = 2-3-2).
- Fatores de toda a Biologia e, do Mundo, só Sol e Interações. Campo que é fator fica travado em Biologia e Mundo.
- A placa não para. Demografia mostra a média de todas; clicar numa placa mostra a dela.

## Entregue
- **Botão Placa de Petri** no topo, entre Sandbox e Viveiro. Ao entrar, o Sandbox pausa e o início de sessão pergunta o modo. Voltar ao Sandbox devolve tudo como estava.
- **Cada placa é um mundo próprio** de 300 × 300, com a sua seed e as suas regras, e todas rodam em paralelo num motor separado do Sandbox. Começam com 1 célula (o genoma escolhido) e o fito do experimento. A luz é igual em toda a placa: quem manda é a intensidade do sol (e as Estações, se ligadas).
- **Experimento**: modo, número de placas ou fatores, réplicas, seed base, célula e fito iniciais, velocidade (1× a Máx) e Começar / Recomeçar.
- **Fatores**: busca em Biologia (Reprodução, Decisões caras, Corpo, Genoma e mutação, Fito, Membrana, Biomassa) e Mundo (Sol, Interações). Cada placa mostra os valores dos fatores no rótulo. Os campos que são fator aparecem travados com a marca "fator do experimento".
- **Manual**: clicar numa placa mostra "Editando só a placa N"; Aplicar muda só aquela placa.
- **Demografia**: média de todas as placas ou só da placa clicada (vivas, fito, energia média, nascimentos e mortes) e uma tabela com todas as placas.
- **O que muda para você:** o Sandbox não muda. A placa usa um limite de área novo no motor; com o valor padrão (o mapa inteiro), o resultado do Sandbox é o mesmo de antes.

## Medição
O motor ganhou um limite de área (`arena`) que substitui o tamanho fixo do mundo nas bordas. No Sandbox ele vale o mapa inteiro. Medição do CI, main × branch na mesma máquina:

| Caso | main (ticks/s) | branch (ticks/s) | Ganho | Estado igual | Comportamento igual |
|---|---|---|---|---|---|
| realista-100 | 3340 | 3350 | 0,95× (0,83–1,14) | sim | sim |
| estresse-300 | 785 | 777 | 0,99× (0,96–1,22) | sim | sim |
| sessao-100 | 185 | 192 | 1× (0,99–1,63) | sim | sim |
| sessao-200 | 181 | 201 | 1× (1–1,11) | sim | sim |

Testes novos: `placa_de_petri_mantem_tudo_dentro_da_arena` (nada sai dos 300 × 300 em 3.000 ticks) e `placas_com_a_mesma_seed_e_as_mesmas_regras_dao_o_mesmo_resultado`; todos os testes passam.

A tela foi testada no Chrome com um motor simulado: início de sessão, fator Membrana 20–200 em 4 passos × Sol em 5 passos (20 placas, favo 4-5-4-5-2), trava em Mundo › Sol, Demografia por placa, modo Manual com 7 placas (2-3-2) aplicando sol só na placa 4, e a volta ao Sandbox, sem erro de JavaScript.

**Resultado honesto:** o que só o `.exe` mostra é a velocidade real com muitas placas e o comportamento biológico dentro delas.

## Como testar
1. Clique **Placa de Petri** no topo e escolha **Combinação de fatores**.
2. Adicione um fator (por exemplo Biologia › Membrana) e veja o número de placas mudar; clique **Começar**.
3. Abra **Mundo › Sol** e veja o campo do fator travado.
4. Clique numa placa e abra **Demografia**; clique fora para voltar à média.
5. Recomece em **Manual**, clique numa placa, mude o sol e Aplicar: só ela muda.

## Ficou de fora
- Os campos de química e feromônio continuam na resolução do mundo grande (casas de 100), então uma placa cobre só 3 × 3 casas de feromônio. Um mundo do tamanho da placa é um passo futuro.
- Num grupo recolhido da Biologia, o resumo ainda não mostra que há fator travado dentro; a trava aparece ao abrir o grupo.
- Salvar o experimento ou uma placa como preset (origem "Placa de Petri") e exportar os resultados das placas.
