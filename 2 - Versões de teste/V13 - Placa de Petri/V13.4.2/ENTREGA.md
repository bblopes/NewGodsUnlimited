# V13.4.2 — Placa de tamanho ajustável

**Data:** 12/12/2026 · **Versão maior:** V13 — Placa de Petri · **Categoria:** ✨ Funcionalidade

## Pedido
- Escolha no card: "Placa de tamanho ajustável". Na placa de 300 × 300 a população quase sempre morre; manter as regras da run boa e dar espaço.

## Entregue
- **Lado da placa** por bateria (100 a 7.200; padrão 300), na aba Experimento › Em cada placa.
- **Pré-aquecimento** (como no Sandbox): a placa começa só com fito e as células entram quando houver esse tanto de fitos. 0 = desligado.
- **Fito espalhado** em placas maiores que 300: cada fito inicial vira uma colônia separada, espalhada pela placa toda (até 2.000; o botão anda de 10 em 10).
- **Fundadoras** continuam perto do centro (no máximo no raio da placa de 300), para não nascerem longe da comida.
- A tela mostra o tamanho real de cada placa e o log guarda o lado e o pré-aquecimento na bateria.
- **Bateria do Claude BAT-0001** ("Bateria 0 · calibração da placa grande"), já na pasta `4 - Dados/Laboratorio/Baterias/`: 4 placas de 1.500, 5 fundadoras, 100 colônias de fito, pré-aquecimento de 400, até 300 mil ticks.

## Medição
- **Hash da placa de 300: não muda.** A mesma bateria da V13.4.0 deu os mesmos três hashes (`3b049a1a56ad3788`, `fa9aeb3f9742d934`, `b050cf871bd61da6`). Placas maiores são novas, não há hash anterior.
- Testes: motor 166 passam; interface 16 passam. Na tela (app de verdade, Linux): bateria nova com lado 1.000 e pré-aquecimento 300 salva como BAT-0004, monta 7 placas de 1.000 × 1.000, pausada.
- **Calibração (sem tela, aqui na nuvem):**
  - Placa de 300, regras da run boa: 4 de cada 5 placas morrem em até 100 mil ticks. As células comem o fito todo em ~10 mil ticks e passam a se comer.
  - Mais sol, mais fito inicial, mais abiogênese e mínimo de divisão menor: quase todas ainda morrem.
  - Só fito, sem células: o fito para em ~170 numa placa de 600 com o sol de 9% (~0,5 fito por 1.000 u²), em ~300–380 com sol de 100%. O fito por área é o que limita.
  - Placa de 600 com 2 a 20 fundadoras: todas morrem.
  - Placas de 1.500 e 2.500 rodam devagar aqui (mais de 4 minutos para 100 mil ticks) e não terminaram. Por isso a BAT-0001 vai para você rodar no .exe, que usa todos os núcleos do seu PC.

## Como testar
1. Abra Baterias: a BAT-0001 do Claude aparece. Carregue (pausada) e clique Rodar na velocidade Máx.
2. Veja as placas de 1.500 com o zoom (roda do mouse). As células só aparecem quando o fito chegar a 400.
3. No fim (300 mil ticks), clique Encerrar experimento: eu leio o log e escrevo o veredito.

## Ficou de fora
- O veredito da calibração (depende da sua rodada da BAT-0001).
- A Bateria H4 reescrita (sai depois do veredito, com o lado que funcionar).
- Gravar o log aos poucos durante a execução.
