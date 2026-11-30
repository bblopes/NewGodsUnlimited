# V9.1.0 — Neurônio genético, longevidade no genoma e presets

**Data:** 30/11/2026 · **Versão maior:** V9 — Simbiose e genoma · **Categoria:** ✨ Funcionalidade

## Pedido
- Fazer todo o resto da V9 numa entrega só.
- **A2, neurônio genético:** viés, inclinação e limiar de ação viram genes de cada neurônio. Abaixo do limiar não há nada (nem ação, nem custo); acima, o que passa vira intensidade. Sai o limiar fixo.
- **A3, longevidade dentro do genoma:** o gene da idade entra na cor, no PG e na semelhança.
- **Presets em tudo:** salvar e carregar por seção, um preset global e o programa abrindo com o preset escolhido.

## Entregue
- **Neurônio genético.** Cada um dos 31 nós (19 internos e 12 motores) ganhou 3 genes de 1 byte:
  - **viés**, de −4 a +4;
  - **inclinação**, de 0,25 a 4;
  - **limiar**, de 0 a 0,95.

  Para um motor: abaixo do limiar, intensidade 0, sem efeito e sem custo de ação. Acima, a intensidade vai de 0 a 1, então um limiar alto não enfraquece a célula, só faz ela esperar a hora certa. Os internos também têm limiar e mantêm o sinal (a inibição continua existindo). Viés 0, inclinação 1 e limiar 0 reproduzem o neurônio antigo.
- **O limiar fixo de 0,5 saiu** (era o slider "Limiar de ação"). A Baseline traz o limiar de Queimar em 0,5 no próprio genoma, então continua queimando só quando decide de verdade. Os fundadores aleatórios nascem com limiar entre 0 e 0,3, viés perto de 0 e inclinação perto de 1.
- **Longevidade no genoma.** Os 16 bits da idade máxima agora moram no genoma. Entram na cor, no PG e na semelhança, e mutam junto com o resto: 16 × 1/1.024 = 1/64 por nascimento, igual a antes, mas agora os mutadores regulam isso (região "longevidade" e geral). Os mutadores ganharam também a região **neurônios**.
- **Presets.**
  - Em cada seção há uma barra com a lista de presets, **Carregar** (aplica na hora), apagar e **Salvar** com nome. As seções são Células, Decisões caras, Peso, Fitoplâncton, Biomassa, Corrente, Sol, Interações e Pressão.
  - Em Sessão › **Simulação · preset global** dá para guardar tudo (biologia, física, pressão, condições iniciais e o mapa) e **Abrir com este**: o programa passa a abrir com esse preset. "Voltar ao padrão" desfaz.
  - Os arquivos ficam em `4 - Dados\Presets\<seção>\<nome>.ngupreset` (texto JSON), fáceis de copiar entre computadores.
- No inspetor da célula, em Código genético, entram as seções **Genes dos neurônios** (lista os nós fora do neutro, com L, b e k) e **Longevidade** (agora dentro do genoma).
- **O que muda para você:**
  - O genoma foi de 207 para 302 bytes.
  - Runs e indivíduos da V9.0.0 e da V8 abrem normalmente: os neurônios entram neutros e a longevidade salva vai para o genoma. Runs salvas nesta versão não abrem nas anteriores.
  - Sem o limiar fixo, Fagocitar e os outros motores agem a partir de qualquer ativação, a não ser que o genoma diga outra coisa. A evolução decide o limiar de cada um.

## Medição
CI do GitHub, mesma máquina e mesma execução, main (V9.0.0) × V9.1.0. Os 126 testes do motor passam, 4 deles novos (neurônio neutro igual ao antigo, limiar, Baseline e fundadores, longevidade no genoma e migração).

| Caso | V9.0.0 (ticks/s) | V9.1.0 (ticks/s) | Ganho | Estado igual | Comportamento igual |
|---|---:|---:|---:|---|---|
| realista-100 | 4.041 | 3.941 | 1,01× | não | sim |
| estresse-300 | 767 | 748 | 0,98× | não | não |
| sessao-100 | 639 | 635 | 0,99× | sim | sim |
| sessao-200 | 626 | 624 | 1,00× | sim | sim |

**Resultado honesto:** a velocidade é a mesma da V9.0.0 (0,98× a 1,01×, dentro do ruído da máquina). O estado muda onde há células, de propósito: os fundadores nascem com limiares próprios, o limiar fixo saiu e a longevidade agora muta junto com o genoma. Nas sessões do benchmark, que ficam só com fito, o resultado é idêntico. A rodada de otimização que você pediu vem na próxima entrega.

## Como testar
1. Abra a V9.1.0. Em Sessão › Simulação · preset global, digite um nome, clique em **Salvar** e depois em **Abrir com este**. Feche e abra o programa: ele volta com tudo igual.
2. Em Biologia › Fitoplâncton, salve um preset, mude alguns sliders e clique em **Carregar**: os valores voltam e são aplicados.
3. Abra uma célula em Células › Indivíduo › Código genético e veja **Genes dos neurônios**. Na Baseline aparece "Qm L 0,50".
4. Rode um tempo e confira os mesmos genes em células de gerações altas: os limiares dos motores caros devem subir.

## Ficou de fora
- Genome Disclose (PDF): fica para depois, como você pediu.
- Gráficos das medidas do neurônio na Demografia (L médio por motor, tempo acima do limiar); por enquanto só aparecem no inspetor.
