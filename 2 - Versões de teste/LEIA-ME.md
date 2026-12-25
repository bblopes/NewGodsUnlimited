# Versões de teste

Cada build novo chega aqui primeiro, já com o número definitivo, dentro da
pasta da sua **versão maior**. Cada versão maior tem um título que diz qual é a
grande mudança dela:

| Pasta | Versão maior | O que ela é |
| --- | --- | --- |
| `V1 - Interface original/` | V1.x | o programa com a interface original (Macroquad) |
| `V2 - Revamp da interface/` | V2.x | **revamp da interface de usuário**: interface nova (Tauri) sobre o mesmo motor |
| `V3 - Otimização/` | V3.x | **otimização**: motor mais rápido, com o mesmo resultado de simulação |
| `V4 - Paralelismo/` | V4.x | **paralelismo**: partes pesadas do tick divididas entre os núcleos, com o mesmo resultado |
| `V5 - Funções novas/` | V5.x | **funções novas**: mecânicas novas da simulação e da interface, em paralelo à V4 |
| `V7 - Dinâmicas de sobrevivência/` | V7.x | **dinâmicas de sobrevivência**: decisões caras (ligar um motor custa, com ou sem alvo), fadiga, custo dos sensores; começa pelas medidas de comportamento |
| `V8 - Protocolos de pressão/` | V8.x | **protocolos de pressão**: o programa aplica pressões sozinho na sessão (secas pelo sol em ciclos de estabilidade) e mostra estatísticas ao vivo; passo antes do Laboratório |
| `V9 - Simbiose e genoma/` | V9.x | **simbiose e genoma**: cérebro decidido pela fiação, fito vermelho que distribui a biomassa da colônia, membrana que só abre com Queimar, genes mutadores (mutação da mutação) e o genoma maior |
| `V10 - Linhagens e heranças/` | V10.x | **linhagens e heranças**: genealogia real (quem é filho de quem), árvore por amarração, aba Linhagens, família e herança no indivíduo, gráfico de rio |
| `V11 - Revamp da navegação/` | V11.x | **revamp da navegação**: modos Sandbox, Placa de Petri e Viveiro, abas em cards, Seres vivos, Demografia em componentes; protótipo aprovado em 05/12 |
| `V12 - Arena ASCII/` | V12.x | **arena ASCII**: a arena desenhada em caracteres coloridos, com zoom em níveis de detalhe e seletor Clássico/ASCII; motor intocado |
| `V13 - Placa de Petri/` | V13.x | **placa de Petri**: presets em cascata (global › gerais › locais) e Biologia reorganizada, depois a Placa de Petri para montar e testar populações |
| `V14 - Duas espécies/` | V14.x | **duas espécies**: vegetariano e canibal, com dieta travada no genoma e o feromônio do canibal |
| `V6 - Fitoplâncton e biomassa/` | V6.x | **fitoplâncton e biomassa**: fito com energia e genoma, colônias com membrana, biomassa; começa pelo livro-caixa de energia |

```text
2 - Versões de teste/
├── V1 - Interface original/
│   └── V1.1.0/
│       ├── New Gods Unlimited V1.1.0.exe
│       └── ENTREGA.md
├── V2 - Revamp da interface/
│   ├── V2.0.0/
│   │   ├── New Gods Unlimited V2.0.0.exe
│   │   └── ENTREGA.md
│   └── V2.0.1/
│       ├── New Gods Unlimited V2.0.1.exe
│       └── ENTREGA.md
└── _histórico/
```

Cada entrega tem a sua pasta, com o `.exe` e um `ENTREGA.md` curto: o que foi
pedido, o que foi entregue, como testar e o que ficou de fora. O número sobe a
cada entrega (`V2.0.0`, `V2.0.1`, `V2.1.0`…).
Quando você aprova uma versão, o mesmo arquivo passa para `1 - Versão oficial/`
e a oficial anterior vai para `_histórico/`. Versões reprovadas também vão para
`_histórico/`.

## Em validação

| Arquivo | O que validar | Data |
| --- | --- | --- |
| `V7 - Dinâmicas de sobrevivência/V7.1.0/` | Decisões caras: Queimar e Fagocitar cobram sempre (Fagocitar 10×), fadiga, limiar 0,5, perda de 5% na divisão, canal de doação, sinais 20×, custo dos sensores lidos; um slider por mecanismo | 29/11/2026 |
| `V7 - Dinâmicas de sobrevivência/V7.0.0/` | Medidas de comportamento: tempo ligado, ativação e precisão de cada motor, sensores lidos; na Telemetria e no RESUMO.md (não muda a simulação) | 29/11/2026 |
| `V8 - Protocolos de pressão/V8.0.0/` | Protocolo de pressão: status de estabilidade da simulação e ciclos controlados de estabilidade (desliga o sol quando estabiliza, religa quando sobra X% dos fitos); aba lateral Pressão e aba de estatísticas ao vivo | 29/11/2026 |
| `V8 - Protocolos de pressão/V8.0.1/` | 🎛️ Abre com as condições da última run (29/11): mapa SETUP DREAM 2, células, biologia e física | 29/11/2026 |
| `V8 - Protocolos de pressão/V8.0.2/` | 🐛 Protocolo de pressão reconhece a população depois de uma extinção (população mínima não fica em 0) | 29/11/2026 |
| `V8 - Protocolos de pressão/V8.1.0/` | ✨ Peso pela energia guardada (menos velocidade e nado mais caro para células cheias); Células com Reprodução, Decisões caras e Peso, com gráfico ao vivo | 29/11/2026 |
| `V8 - Protocolos de pressão/V8.1.1/` | 🐛 Sol desligado pelo protocolo apaga também a luz basal e para a abiogênese (fito não nasce mais durante a seca) | 29/11/2026 |
| `V9 - Simbiose e genoma/V9.0.0/` | ✨ Nó funciona só num caminho de sensor até motor; fito vermelho (Doomsday Protocol); biomassa presa só com membrana; membrana de pé só abre com Queimar; 24 genes mutadores (A1) e canais P1–P3 em região própria (A4); genoma de 207 bytes | 30/11/2026 |
| `V9 - Simbiose e genoma/V9.1.0/` | ✨ Neurônio genético (viés, inclinação e limiar por nó; sai o limiar fixo); longevidade dentro do genoma; presets por seção, preset global e "abrir com este"; genoma de 302 bytes | 30/11/2026 |
| `V9 - Simbiose e genoma/V9.2.0/` | ⚡ Rodada de otimização com o mesmo resultado: divisão do fito em duas fases, grade compacta das molas, grades que limpam só as casas usadas, raios da biomassa em cache; perfil do alimento em 4 partes | 30/11/2026 |
| `V9 - Simbiose e genoma/V9.3.0/` | 🐛 Mutador zerado que liga agora é neutro (antes congelava o genoma inteiro; causa do clone da run 30/11); geral e região não congelam; Baseline automutação | 30/11/2026 |
| `V9 - Simbiose e genoma/V9.4.0/` | ✨ Fito com relógio (sol desacelera a idade) e metabolismo (fome não deixa biomassa); colônia-geleia; reserva de biomassa visível; biomassa solta degrada e é absorvida pela membrana; célula bate na borda de fora da membrana; presets com Alterado e Padrão de abertura por seção; flag com lugar | 30/11/2026 |
| `V9 - Simbiose e genoma/V9.5.0/` | ✨ Painel da colônia (hover com ID, clique abre a aba, lista, anterior/próxima, seguir) e idade da colônia; paredes mais rígidas (teste exato, folga das células, membrana e biomassa não atravessam, borda do mundo conta) | 30/11/2026 |
| `V9 - Simbiose e genoma/V9.5.1/` | 🖥️ Clique na colônia abre a visão dela (corrigido); aba Colônia com margem, ordenação clicando no cabeçalho (inclusive pelo número) e colônia aberta com destaque amarelo forte | 30/11/2026 |
| `V9 - Simbiose e genoma/V9.5.2/` | 🧰 Membranas rompidas: rompimentos por 1k ticks e trechos abertos em Demografia, linha no painel da colônia e na gravação | 30/11/2026 |
| `V10 - Linhagens e heranças/V10.0.0/` | 🧰 Genealogia no motor: mãe, nó da árvore por amarração, tabela de nós com pico e extinção, bloco próprio no save; simulação e hash iguais | 30/11/2026 |
| `V10 - Linhagens e heranças/V10.0.1/` | 🖥️ Aba Linhagens no lugar de Grupos: árvore por amarração com correntes recolhidas, aviso de varredura, detalhe do nó (inventou, deriva, herança), destacar na arena, sensibilidade 1–3 | 30/11/2026 |
| `V10 - Linhagens e heranças/V10.0.2/` | 🖥️ Indivíduo › Família e herança: mãe, avó, filhos vivos, nó e linhagem; o que mudou em relação à mãe (ligações, pesos, L/k/b, longevidade) | 30/11/2026 |
| `V10 - Linhagens e heranças/V10.0.3/` | 🖥️ Demografia › Linhagens no tempo: gráfico de rio com a fatia de cada nó; telemetria guarda os 8 maiores nós por amostra | 30/11/2026 |
| `V10 - Linhagens e heranças/V10.0.4/` | 🧰 Gravador: árvore de linhagens no RESUMO.md e eventos de nó dominante e varredura (≥90%) na linha do tempo | 30/11/2026 |
| `V10 - Linhagens e heranças/V10.1.0/` | ✨ Estações: sol em onda (média, amplitude, período) com curva desenhada e gráfico na Demografia; protocolo antigo renomeado para Cortes brutos de Sol | 30/11/2026 |
| `V11 - Revamp da navegação/V11.0.0/` | 🖥️ Sandbox, Placa de Petri e Viveiro no topo; botão de desenho (headless) no cabeçalho; aba Execução; botão voltar do mouse | 05/12/2026 |
| `V11 - Revamp da navegação/V11.0.1/` | 🖥️ População inicial numa lista só (busca, arquivar, reativar, apagar); Inserir célula ou fito em modo contínuo | 05/12/2026 |
| `V11 - Revamp da navegação/V11.0.2/` | 🖥️ Aba Mundo (Física + Mapa) e Biologia em cards; preset de sol e de construção dentro das seções; presets do mundo; pendência nos cards | 05/12/2026 |
| `V11 - Revamp da navegação/V11.0.3/` | 🖥️ Aba Seres vivos (Célula e Colônia): observado obrigatório com halo; troca automática para um filho ou para a mais próxima | 05/12/2026 |
| `V11 - Revamp da navegação/V11.0.4/` | 🖥️ Demografia em componentes: valores no mouse, modo Editar (arrastar, combinar, deletar, altura), adicionar, visões salvas, coleta e janela novas | 05/12/2026 |
| `V11 - Revamp da navegação/V11.1.0/` | ✨ Biologia › Genoma e mutação: chave para desligar os genes mutadores (mutação da mutação) | 05/12/2026 |
| `V12 - Arena ASCII/V12.0.0/` | 🖥️ Arena em ASCII: botão Clássico/ASCII, células, fito, colônia, biomassa e paredes em caracteres; zoom em níveis 0,25×–4× (1000 de energia = 6 linhas); seleção em cores invertidas | 06/12/2026 |
| `V12 - Arena ASCII/V12.0.1/` | 🖥️ Camadas no ASCII: luz, corrente, cones, conflitos; modo químico (um químico por vez, fundo na cor dele, células em contraste; PG com matiz da assinatura); seletor Clássico/ASCII no cabeçalho e tecla A | 06/12/2026 |
| `V12 - Arena ASCII/V12.0.2/` | 🖥️ Colônias, Spotter e ferramentas no ASCII: contorno `- |` das colônias (aberta em amarelo piscando, sob o mouse clareando), ligações entre fitos no 2×/4×, Spotter com `[ ]` e `~~~`, flags, pincéis e fantasma de inserção em caracteres | 06/12/2026 |
| `V12 - Arena ASCII/V12.0.3/` | 🧰 Medir desenho: botão em Camadas compara quadros/s e tempo de desenho Clássico × ASCII e o frame completo × `ascii_frame` (motor rasteriza só as casas ocupadas da janela, só leitura) | 06/12/2026 |
| `V13 - Placa de Petri/V13.0.0/` | 🖥️ Presets em cascata: biblioteca nova (global › Células, Fito e biomassa, Mundo › locais), seletor com detalhes, salvar em cascata, abertura só no global; Biologia em grupos recolhíveis | 12/12/2026 |
| `V13 - Placa de Petri/V13.1.0/` | ✨ Placa de Petri: placas de 300 × 300 em favo, cada uma um mundo com a sua seed; modos Manual, Todas iguais e Combinação de fatores (com trava dos fatores em Biologia e Mundo); Demografia média ou por placa | 12/12/2026 |
| `V13 - Placa de Petri/V13.2.0/` | ✨ Sensor de claridade do sol: Lz (luz no ponto) e Lzx/Lzy (para onde a luz aumenta) nos slots 28–30; runs, banco e genealogia antigos migram sem mudar a fiação | 12/12/2026 |
| `V13 - Placa de Petri/V13.2.1/` | 🖥️ Escolher o preset de cada parte direto no preset geral (e no global), com busca e detalhes; a seta abre a seção | 12/12/2026 |
| `V13 - Placa de Petri/V13.3.0/` | ✨ Inserir em Seres vivos (célula: embutidos, salvos e indivíduo médio; fito com genes escolhidos), fito indivíduo com vida projetada × vivida, população inicial padrão no preset global, preset global só no topo; Baseline = antigo PF guia, Ideal = antigo Baseline automutação | 12/12/2026 |
| `V13 - Placa de Petri/V13.3.1/` | 🧰 Laboratório sem tela: a Placa de Petri vai para a biblioteca do motor, arquivo de bateria, indicadores por placa, log de execução e o programa `ngu-placa`, que roda baterias sem tela (Linux e Windows) | 12/12/2026 |
| `V13 - Placa de Petri/V13.3.2/` | 🐛 Mesmo resultado em qualquer máquina: funções matemáticas do `libm` (hash muda uma vez), pânico da membrana grande na Placa corrigido, várias células fundadoras por placa | 12/12/2026 |
| `V13 - Placa de Petri/V13.4.0/` | ✨ Baterias da Placa de Petri: preset de execução com id BAT-0001, etiquetas do Claude e minha, variação, apagar, carrega pausada, trava ao rodar, ponto de conclusão e Encerrar experimento com log | 12/12/2026 |
| `V13 - Placa de Petri/V13.4.1/` | ✨ Zoom e arrastar na Placa de Petri: roda do mouse, arrastar, duplo clique enquadra a placa, Encaixar | 12/12/2026 |
| `V13 - Placa de Petri/V13.4.2/` | ✨ Placa de tamanho ajustável: lado por bateria, pré-aquecimento, fito espalhado; BAT-0001 do Claude para calibrar a placa grande | 12/12/2026 |
| `V13 - Placa de Petri/V13.5.1/` | 🧰 Laboratório sem tela no Linux: workflow "Rodar bateria no Linux" acionável pelo celular, branch `laboratorio` com baterias e logs, `ngu-placa --limite-min/--nota` (sem .exe novo) | 13/12/2026 |
| `V13 - Placa de Petri/V13.6.0/` | ✨ Sol que anda (deriva da luz e mancha de sol na placa) e Estações em Execução › Ciclos do mundo, com estatística de estações × vida das células; Pressão só com os Cortes brutos | 12/12/2026 |
| `V13 - Placa de Petri/V13.6.2/` | 🖥️ Sol em modos (estático ou dinâmico) e modificadores (Estações por cima), com o gráfico da onda sempre visível no Sandbox e na Placa; Estações no preset do sol | 13/12/2026 |
| `V13 - Placa de Petri/V13.6.3/` | 🧫 Placa por dentro (membranas, fitos e células com cor), threads da Placa, Demografia completa, execuções na lista de baterias e 6 baterias novas do Claude | 13/12/2026 |
| `V13 - Placa de Petri/V13.6.4/` | 🧰 Rodada assíncrona: o workflow fecha a rodada quando todas as baterias terminam (`rodadas/<rodada>/PRONTO.json` e `RODADA.md`) e o Claude interpreta e dispara a próxima (sem .exe novo) | 19/12/2026 |
| `V13 - Placa de Petri/V13.6.5/` | 🧰 Windows acordado: a Placa e o `ngu-placa` (também no WSL) seguram o PC enquanto rodam; `ngu-placa acordado` para dias de baterias na VM; guia `PC_ACORDADO.md` | 19/12/2026 |
| `V13 - Placa de Petri/V13.6.6/` | 🧰 Secretário do laboratório local: expediente 7h30–19h no WSL, filas com até 2 baterias, chamada ao Claude ao fim de cada rodada, tokens e diário auditáveis (sem .exe novo) | 19/12/2026 |
| `V13 - Placa de Petri/V13.6.7/` | 🧰 `ngu-placa.exe` e `ngu-placa` (Linux) na Release, para `4 - Dados\Laboratorio\bin\`; secretário com 1 bateria por vez em máquina pequena | 19/12/2026 |
| `V13 - Placa de Petri/V13.6.8/` | 🧰 Baterias do expediente no `ngu-placa.exe` do Windows, disparadas pelo secretário no WSL; `ngu-placa` Linux sem `powershell.exe` | 19/12/2026 |
| `V13 - Placa de Petri/V13.6.9/` | ⚡ Baterias usando o PC inteiro: placas sem disputar o grupo de threads e sem barreira a cada 1.000 ticks (2,95× em 4 núcleos, hash igual) | 19/12/2026 |
| `V13 - Placa de Petri/V13.6.10/` | 🧰 Jornada contínua no secretário (madrugada inteira, relatório da manhã, teto de tokens da noite) e push travado na branch `laboratorio` | 19/12/2026 |
| `V13 - Placa de Petri/V13.6.12/` | 🧰 Estatísticas mais ricas na Placa e no Sandbox: sensores um por um, faixa entre as células, linhagens comparadas, lucro da caça, genomas gravados e tabela única com margem de erro | 24/12/2026 |
| `V13 - Placa de Petri/V13.7.0/` | ✨ Testar causas, na Placa e no Sandbox: fundadoras misturadas, agenda de regras que mudam num tick marcado e valor da presa | 24/12/2026 |
| `V14 - Duas espécies/V14.0.0/` | ✨ Duas espécies, vegetariano e canibal, na Placa e no Sandbox: dieta travada no genoma, feromônio do canibal (PC) e Demografia por espécie | 25/12/2026 |
| `V14 - Duas espécies/V14.1.0/` | ✨ Só duas espécies, Vegetal e Carnívoro: população inicial com a quantidade de cada baseline, um motor a menos em cada espécie, borda para dentro e a espécie sempre à vista | 25/12/2026 |
| `V13 - Placa de Petri/V13.5.0/` | ✨ Claude no controle: roteiros do Claude numa fila em arquivos, pedido de permissão, faixa e narração, campos travados e Assumir (Esc) | 13/12/2026 |
| `V6 - Fitoplâncton e biomassa/V6.0.4/` | Sensor de contato com membrana (Mb) e motor Queimar (Qm); Baseline já perfura; membrana segura a comida; empuxo × coesão, adesão e fagocitose pela colônia | 28/11/2026 |
| `V6 - Fitoplâncton e biomassa/V6.0.7/` | Pré-aquecimento: a run abre só com fito e as células entram com 3000 fitos; abre e já roda | 29/11/2026 |
| `V6 - Fitoplâncton e biomassa/V6.0.6/` | Membrana só em colônia com 8+ fitos, fina (<6) não bloqueia, teto de 40; a Baseline volta a comer | 29/11/2026 |
| `V6 - Fitoplâncton e biomassa/V6.0.5/` | Eficiência das colônias sem mudar o resultado (~1,8× na sessão: código + threads padrão) | 29/11/2026 |
| `V6 - Fitoplâncton e biomassa/V6.1.0/` | Biomassa: fito e célula velhos deixam 70%; presa na colônia; flocos → bolota por gravidade; comida por contato; PF fraco | 29/11/2026 |
| `V6 - Fitoplâncton e biomassa/V6.1.1/` | ⚡ Otimização: gravidade e puxão da biomassa a cada 4 ticks | 29/11/2026 |
| `V6 - Fitoplâncton e biomassa/V6.0.3/` | Membrana: reserva por colônia, grossura com rendimento decrescente, nós da borda com regeneração, tensão que fecha reentrâncias, desenho da membrana | 28/11/2026 |
| `V6 - Fitoplâncton e biomassa/V6.0.2/` | Colônias: filho nasce ligado à mãe, molas e coesão, fissão quando a ligação estica demais, colônias não se misturam, PF por colônia | 28/11/2026 |
| `V6 - Fitoplâncton e biomassa/V6.0.1/` | Fito com energia e genoma de bits: engorda pela luz e se divide no limite, cor pelo genoma, vale conforme o tamanho, vida pelo gene | 28/11/2026 |
| `V6 - Fitoplâncton e biomassa/V6.0.0/` | Livro-caixa de energia das células: de onde a energia vem e para onde vai, ROI, na Telemetria e no RESUMO.md das gravações | 28/11/2026 |
| `V5 - Funções novas/V5.1.0/` | Sol contínuo: malha de luz, luz basal, intensidade, limiar, escala e pincel de luz | 22/11/2026 |
| `V5 - Funções novas/V5.1.1/` | Presets de sol e de construção, combinação em mapas e mundos embutidos | 22/11/2026 |
| `V5 - Funções novas/V5.1.2/` | Correntes Redemoinho e Circular | 22/11/2026 |
| `V5 - Funções novas/V5.1.3/` | Medição repetida no CI e tabela de luz por casa (sessão 1,16–1,23× mais rápida) | 28/11/2026 |
| `V5 - Funções novas/V5.0.3/` | Abas Física e Mapa, modo dia, presets de mapa e runs salvas | 22/11/2026 |
| `V5 - Funções novas/V5.0.2/` | Behavior Spotter: fagocitoses ao vivo, Ir até / Próxima com rastreio, Pausar ao encontrar | 22/11/2026 |
| `V5 - Funções novas/V5.0.1/` | Gravador de sessão: gravar telemetria e mudanças da simulação, salvas linha a linha no disco | 22/11/2026 |
| `V5 - Funções novas/V5.0.0/` | Sensor de idade e indivíduo Baseline (reprodução de última hora); fim das configurações neurais; nome dos nós ao passar o mouse | 22/11/2026 |
| `V4 - Paralelismo/V4.0.1/` | Threads que ficam acordadas entre as etapas: todos os núcleos passam a render (1,09–1,16× sobre 1 thread); escolher Auto na Sessão | 22/11/2026 |
| `V4 - Paralelismo/V4.0.0/` | PF (feromônio do alimento) em paralelo por faixas e uma passada a menos no fitoplâncton; comparar 1 thread × todos os núcleos | 22/11/2026 |
| `V3 - Otimização/V3.0.4/` | Sensores não lidos deixam de ser calculados; rede neural mostra sensores não lidos e ligações inertes | 21/11/2026 |
| `V3 - Otimização/V3.0.3/` | Medidor de ticks/s corrigido (mostra a velocidade real) e paralelismo opcional (padrão 1 thread) | 21/11/2026 |
| `V3 - Otimização/V3.0.2/` | Índices de vizinhos leves e fitoplâncton mais barato (sessão 2× mais rápida) | 21/11/2026 |
| `V3 - Otimização/V3.0.1/` | Assinatura PG em cache e distância às paredes (células 4× mais rápidas); fitoplâncton e ticks/s na Demografia | 21/11/2026 |
| `V3 - Otimização/V3.0.0/` | PF pré-calculado (sessão 7× mais rápida) e clique da arena alinhado | 21/11/2026 |
| `V2 - Revamp da interface/V2.0.3/` | Demografia corrigida (sem dados na V2.0.0–V2.0.2) e coleta configurável | 21/11/2026 |
| `V2 - Revamp da interface/V2.0.2/` | aba Biologia e código genético explicado (canais de P1/P2/P3) | 21/11/2026 |
| `V2 - Revamp da interface/V2.0.1/` | salvar indivíduo no banco e usá-lo como configuração neural | 21/11/2026 |
| `V2 - Revamp da interface/V2.0.0/` | primeira versão da interface nova | 21/11/2026 |
| `V1 - Interface original/V1.1.0/` | visão genérica e quimiorrecepção PF | 21/11/2026 |

## `_histórico/`

Entregas antigas, só para consulta. Cada pasta começa com a data:

- `2026-10-16 …` e `2026-10-17 …` — builds da época em que o programa se chamava "Ecossistema Neural";
- `2026-10-24 visao-pf-experimental` — a primeira build experimental de visão + PF, substituída pela `V1.1.0`.
