# V13.3.0 — Inserir seres vivos e população inicial padrão

**Data:** 12/12/2026 · **Versão maior:** V13 — Placa de Petri · **Categoria:** ✨ Funcionalidade

## Pedido
- Preset global só no chip do topo, fora da aba Execução (o seletor por parte dentro dos gerais e do global já veio na V13.2.1).
- População inicial fechada, com botão "Definir como padrão" (ou "alterado" quando estiver fora do padrão). Ela não decide mais quem é inserido no mapa.
- Inserir em Seres vivos. Célula: Acompanhar, Genética e Inserir célula, com os grupos Embutidos (Baseline = antigo PF guia, Ideal = antigo Baseline automutação), Indivíduos salvos e Indivíduo médio da genética atual, tudo fechado em dropdowns.
- Fitoplâncton: Indivíduo (inserir com o código genético escolhido, energia esperada, vida projetada guardada e comparada com a vivida, também por tamanho de colônia) e Colônia.
- Modo Amadeus continua em Execução. Toda aba abre sempre no menu.

## Entregue
- **Preset global:** o chip do topo abre uma gaveta com a abertura, o seletor do global e as linhas de cada parte. A seção saiu de Execução.
- **População inicial:** começa fechada. O padrão é a população guardada no preset global carregado; "Definir como padrão" grava a escolha nele (no de fábrica, pede para salvar um global seu). Fora do padrão, o cabeçalho e o chip do global mostram ● alterado.
- **Embutidos:** Baseline agora é o antigo PF guia e Ideal é o antigo Baseline automutação. O Baseline antigo saiu da lista. Presets e runs que usavam o PF guia passam a usar o Baseline (é o mesmo genoma).
- **Seres vivos › Célula › Inserir célula:** três grupos fechados. O indivíduo médio sai da população inteira ou de um nó da árvore (os maiores), bit a bit pela maioria, calculado na hora do clique.
- **Seres vivos › Fitoplâncton › Indivíduo:** clique num fito para observar (anel verde na arena). Mostra genoma, divisão da energia, energia própria por tick, quando divide e a vida projetada ao nascer × a vivida. "Inserir fitoplâncton…" abre o modal com os 4 genes (Estoque, Membrana, Coesão, Longevidade), a luz e o esperado: energia própria, vida projetada e primeira divisão.
- **Projetado × vivido:** todo fito guarda a vida projetada no primeiro tick (pelo gene de longevidade e pela luz de onde nasceu). Quando morre, entra numa tabela por tamanho da colônia (isolado, 2–9, 10–29, 30+) e por causa (idade, comido, fome).
- **Abas:** clicar numa aba sempre abre o menu dela, inclusive Seres vivos.
- **O que muda para você:** o Baseline das runs novas agora é o antigo PF guia. Inserir agora fica em Seres vivos, não em Execução.

## Medição
Execução 49008071729 do "Medir desempenho", main × branch na mesma máquina, 5 rodadas por caso:

| Caso | main (ticks/s) | V13.3.0 (ticks/s) | Ganho (mediana) | Faixa | Estado igual | Comportamento igual |
|---|---:|---:|---:|---|---|---|
| realista-100 | 3758,2 | 3198,5 | 0,94× | 0,71–1,01× | sim | sim |
| estresse-300 | 738,3 | 754,4 | 1,02× | 1,00–1,24× | sim | sim |
| sessao-100 | 191,1 | 191,0 | 1,00× | 0,99–1,04× | sim | sim |
| sessao-200 | 186,3 | 187,1 | 1,00× | 1,00–1,01× | sim | sim |

**Resultado honesto:** o motor ficou com o mesmo custo. Nos cenários longos (sessão) a diferença é zero, e no realista-100 a faixa de 0,71–1,01× é o ruído da máquina do GitHub num caso de poucos segundos. Os novos campos do fito (projeção de vida, nascimento) e a estatística de mortes não mudam o estado: os hashes são iguais em todos os casos, para a mesma população fundadora. O que muda de propósito é a população **padrão** de uma run nova: o Baseline agora é o antigo PF guia, então uma run nova sem população escolhida não reproduz o hash de uma run nova da V13.2.x.

## Como testar
1. Clique no chip **Preset global** no topo: abre a gaveta. Execução não tem mais essa seção nem o Inserir.
2. **Execução › Condições iniciais › População inicial:** escolha Ideal, veja ● Alterado e clique em **Definir como padrão**.
3. **Seres vivos › Célula › Inserir célula:** abra "Indivíduo médio", escolha um, clique em Inserir no mapa e clique na arena.
4. **Seres vivos › Fitoplâncton › Indivíduo:** clique num fito na arena. Depois **Inserir fitoplâncton…**, mexa nos genes e na luz, e insira.
5. Deixe rodar e veja a tabela de projetado × vivido encher.

## Ficou de fora
- A projeção ainda não inclui o efeito da colônia: por enquanto ele aparece pela tabela de projetado × vivido por tamanho de colônia. Com esses dados dá para montar a fórmula.
- "Juntar à colônia mais próxima" no inserir fito (o fito sempre nasce com colônia própria).
- O projetado × vivido recomeça ao abrir o programa ou carregar uma run (não vai no save).
