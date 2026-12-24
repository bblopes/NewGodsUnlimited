# V13.6.12 — Estatísticas mais ricas, na Placa e no Sandbox

**Data:** 24/12/2026 · **Versão maior:** V13 — Placa de Petri · **Categoria:** 🧰 Ferramenta

## Pedido
- Planejar e lançar o que falta para as estatísticas das baterias ficarem mais ricas (Lopes, 24/12; plano aprovado às 17h15).
- "Tudo que você estiver lançando tem que afetar transversalmente o sistema": vale na Placa de Petri **e** no Sandbox (Lopes, 24/12).

## Entregue
- **O que muda para você:** a Demografia do Sandbox ganhou cartões novos, e a da Placa ganhou o grupo **Entre as células** com os mesmos cartões:
  - **Sensores, um por um:** quantas células leem cada sensor e o que mudou na janela;
  - **Sensores, Neurônios e Energia entre as células:** a célula do meio e os 10% de cima e de baixo, em vez de só a média;
  - **Linhagens comparadas:** as 8 maiores, com sensores, quantas caçam, quantas se dividem e energia;
  - **Lucro da caça:** energia ganha com presas contra a gasta puxando. Na Placa, também a **precisão da caça** (o Sandbox já tinha);
  - **Colônias com membrana** e **Energia por fito**.
- **Gravações:** tudo isso vai para os logs das baterias e para as gravações do Sandbox. As duas também guardam `genomas.jsonl`, com o genoma das 3 maiores linhagens a cada 10 mil ticks.
- **Tabela única:** `5 - Código-fonte/scripts/estatisticas.py` junta baterias e gravações do Sandbox com uma só definição de canibal e reprodutora, margem de erro de 95%, comparação seed por seed, o tick em que cada mundo virou reprodutora ou perdeu cérebro, e a conta de quantas seeds uma pergunta precisa.
- O `RESUMO.md` das gravações dizia "de 28" sensores; são 31.

## Medição
O mundo é o mesmo de antes; só a leitura mudou.
- **Hashes:** 4 placas da BAT-0038 (custos 0,4, 2,5 e 3,5) rodadas de novo até 100 mil ticks deram os 4 hashes gravados em 19/12. As 24 placas até 5 mil ticks também bateram com o programa anterior.
- **Velocidade:** as mesmas 24 placas até 4 mil ticks, três vezes cada, alternadas: 11,4 s antes e 11,5 s agora em média, com repetições variando de 10,5 a 12,3 s.
- **Tabela única:** 243 mundos das execuções guardadas lidos em 0,7 s.
- **Testes:** 176 do motor, 20 da interface e 3 da tabela passaram.

**Resultado honesto:** as telas foram conferidas com dados de verdade da Placa, fora do aplicativo; no `.exe` do Windows ainda não foram abertas. Cada amostra ficou maior no disco (cerca de 2 KB por placa a cada mil ticks).

## Como testar
1. **Sandbox:** abrir, deixar rodar alguns milhares de ticks e abrir a Demografia. Os cartões novos vêm depois de "Precisão".
2. **Placa de Petri:** rodar uma bateria, Demografia › **Entre as células**. Clicar numa placa mostra as linhagens dela.
3. Gravar um trecho no Sandbox e conferir o `genomas.jsonl` na pasta da gravação.

## Ficou de fora
- Fundadoras misturadas, regra que muda no meio e valor da presa: V13.7.0.
- Execuções antigas não ganham as medidas novas: é preciso rodar de novo.
