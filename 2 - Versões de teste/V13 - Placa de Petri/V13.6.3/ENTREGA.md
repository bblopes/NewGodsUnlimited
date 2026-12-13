# V13.6.3 — Placa de Petri por dentro

**Data:** 13/12/2026 · **Versão maior:** V13 — Placa de Petri · **Categoria:** 🧫 Placa

## Pedido
- O visual da placa estava simplificado: entrar numa placa e ver os indivíduos e as membranas do fitoplâncton (sem as ligações e sem biomassa).
- A Demografia da Placa estava rasa demais.
- Poder escolher quantas threads a Placa usa, para deixar várias instâncias rodando ao mesmo tempo.
- Várias baterias de teste prontas.
- Na lista de baterias, ver quantas vezes cada uma rodou e quando foi a última.
- Cada bateria com um resumo rápido do que ela assume, para servir de ponto de ancoragem. Nunca modificar uma bateria: criar sempre uma nova.

## Entregue
- **Placa por dentro.** Dê zoom numa placa (roda do mouse, duplo clique ou o botão **Entrar na placa N**, que aparece com uma placa selecionada). Quando ela fica grande na tela, passa a ser desenhada como o Sandbox: membranas das colônias (com o trecho queimado em amarelo), fitos com a cor dos genes e o tamanho pelo estoque e células com a cor genética. Passe o mouse numa célula para ver o id, a energia e o raio. Só a placa do centro recebe o detalhe; as outras continuam leves.
- **Cores em todas as placas.** Mesmo na grade, as células já aparecem com a cor genética, em vez de tudo azul.
- **Threads da Placa.** Um seletor na barra de cima, ao lado da velocidade: **Auto** (todos os núcleos, como antes) ou um número fixo. Cada placa roda numa thread e as placas rodam em paralelo. Com duas instâncias abertas numa máquina de 16 núcleos, ponha 8 em cada. O resultado é o mesmo com qualquer número; só muda a velocidade. A escolha fica guardada.
- **Demografia completa.** 7 grupos: População, Mortes e nascimentos (com a causa: fome, idade, comida por outra), Idade e gerações, Cérebro e sentidos (sensores lidos, nós, ligações), Comportamento (os 9 motores), Sol e estações, Linhagens. Dá para ver a **média**, **placa a placa** (uma linha por placa, com legenda de cores) ou uma placa só.
- **Execuções na lista de baterias.** Cada bateria mostra "N× · última há X" (ou "nunca rodou"). No detalhe aparecem as execuções, a data da última e o total de ticks rodados.
- **O que a bateria assume.** Campos novos no arquivo da bateria: `premissas` (frases curtas) e `aprendizado` (o que mudou em relação às anteriores). A lista de baterias e o painel Experimento mostram esse bloco e as **Condições** tiradas do próprio arquivo (placas e lado, fundadoras, fito no começo, sol, comida, vida, até quando). O RESUMO.md do log também traz as premissas.
- **Status ao vivo.** Cada instância aberta grava a cada 5 s um `4 - Dados/Laboratorio/Status/instancia-<número>.json` com a bateria, o tick, o ponto de conclusão, a velocidade (agora e média), a previsão de fim e as células e fitos de cada placa. É assim que o Claude acompanha as baterias rodando no seu PC.
- **Baterias novas do Claude** (BAT-0002 a BAT-0007 e, depois de ler os logs delas, BAT-0008 a BAT-0012, já calibradas no motor), na pasta `4 - Dados/Laboratorio/Baterias`.

## Medição
- O motor não mudou: o hash das placas é o mesmo da V13.6.2.
- Testes da interface passam. O teste do quadro agora também confere que a placa vista por dentro traz a colônia de cada fito e a cor de cada célula.
- Testado no app (Linux, WebDriver): bateria carregada, seletor de threads em 2 ("em uso 2" de 4), zoom numa placa de 600 mostra fitos coloridos e a membrana de uma colônia, Demografia nos modos média e placa a placa.
- **Correção encontrada no teste:** com sol pleno a membrana passa de 900 e virava um disco cobrindo a placa. A grossura desenhada agora para em 30.

## Como testar
1. Abra uma bateria com várias placas e rode em Máx.
2. Dê duplo clique numa placa: ela enquadra e passa a mostrar membranas, fitos coloridos e células com cor. Passe o mouse numa célula.
3. Na barra de cima, troque as threads de Auto para 2 e veja "em uso 2". Os ticks/s caem.
4. Demografia: troque entre Média e Placa a placa e passe pelos grupos.
5. Abra Baterias: cada uma mostra quantas vezes rodou e quando.
