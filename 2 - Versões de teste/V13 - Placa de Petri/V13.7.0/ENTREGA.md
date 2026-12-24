# V13.7.0 — Testar causas, na Placa e no Sandbox

**Data:** 24/12/2026 · **Versão maior:** V13 — Placa de Petri · **Categoria:** ✨ Funcionalidade

## Pedido
- Segunda parte do plano das estatísticas (Lopes, 24/12): além de medir melhor, poder mexer em uma causa de cada vez.
- Tudo vale na Placa de Petri **e** no Sandbox (Lopes, 24/12).

## Entregue
- **O que muda para você:** três controles novos, nos dois lugares. Sem mexer neles, o mundo é o mesmo de antes.
  - **Misturar com outra fundadora:** uma parte das células iniciais (5%, por exemplo) vem de outro indivíduo. A Demografia mostra que parte das vivas descende dele.
  - **Agenda de regras:** marque um tick e o novo valor de qualquer regra da Biologia, do sol ou do anti-cramming, e ela muda sozinha. No Sandbox vale na run em curso e aparece marcada nos gráficos. Ao reiniciar, a run volta às regras de antes da agenda.
  - **Valor da presa** (Biologia › Decisões › Fagocitar): quanto da energia da presa vai para quem a come. O padrão é 100%.
- **Baterias:** a invasora fica em `experimento.invasora`, a agenda em cada placa (o controle pode ficar na mesma bateria) e o valor da presa em `env.prey_value`. O `RESUMO.md` conta as mudanças e quem tomou o mundo.
- `estatisticas.py` ganhou a coluna `invasoras`.

## Medição
- **Mundo igual sem os controles:** 4 placas da BAT-0038 até 100 mil ticks deram os hashes gravados em 19/12, e as 24 placas até 5 mil ticks também bateram.
- **Velocidade:** as 24 placas até 3 mil ticks, três vezes cada, alternadas: 6,8 s antes das duas versões e 6,3 s agora em média. Não ficou mais lento.
- **Testes:** 182 do motor e 21 da interface. Um deles liga o motor do Sandbox pelos comandos da tela: mistura 30% de invasoras, vê a agenda mudar a regra e o reinício voltar às regras de antes.
- **Ensaio:** 3 placas de 10 mil ticks com valor da presa 50%, 100% e 200%, 30% de invasoras e uma agenda. Terminaram com 225, 90 e 853 células. É uma seed só: mostra que os controles agem, não o que eles causam.

**Resultado honesto:** as telas foram conferidas fora do aplicativo; no `.exe` do Windows ainda não foram abertas.

## Como testar
1. **Sandbox › Execução › Agenda de regras:** marque "Fagocitar · Custo" 3 para daqui a mil ticks, rode e veja o valor mudar em Biologia.
2. **Sandbox › Execução › Condições iniciais:** escolha uma segunda fundadora, reinicie e abra a Demografia: cartão "Descendentes da invasora".
3. **Placa de Petri › Experimento:** os mesmos controles ficam em "Em cada placa" e "Agenda de regras". A parte da invasora aparece em Demografia › Linhagens.

## Ficou de fora
- Na tela, a agenda vale para todas as placas da bateria. Uma agenda por placa só pelo arquivo.
- Uma run salva depois que a agenda agiu não guarda as regras de antes: reiniciar a partir dela começa com as novas.
- Valor da presa acima de 100% cria energia do nada; abaixo, parte dela some. O livro-caixa mostra o que o predador ganhou.
