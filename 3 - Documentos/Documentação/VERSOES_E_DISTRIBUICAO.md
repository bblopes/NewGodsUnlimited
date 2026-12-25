# Versões e distribuição

## Nome das versões

Padrão: **`New Gods Unlimited V<maior>.<média>.<correção>.exe`**, só números.

| Parte | Exemplo | Quando sobe |
| --- | --- | --- |
| maior | `V1.4.2` → `V2.0.0` | mudança grande de produto (interface nova, formato de save incompatível) |
| média | `V1.0.0` → `V1.1.0` | entra uma novidade |
| correção | `V1.1.0` → `V1.1.1` | ajuste, correção ou novo build da mesma novidade |

Todo build recebe um número novo e nunca é renomeado. O que diz se ele é
oficial ou está em validação é a pasta (e, no GitHub, a marca *pre-release*).
A tag no Git tem o mesmo número com `v` minúsculo: `v1.1.0`.

Histórico: o que estava publicado em 21/11/2026 virou `V1.0.0`. As entregas de
outubro de 2026 ("Ecossistema Neural") estão em `2 - Versões de teste/_histórico/`.

## Títulos das versões maiores

Cada versão maior tem um título fixo, usado no nome da pasta de testes e no
título das Releases do GitHub:

| Versão maior | Título | O que mudou |
| --- | --- | --- |
| V1 | **Interface original** | o programa com a interface desenhada em Macroquad |
| V2 | **Revamp da interface** | interface de usuário refeita (Tauri), mesmo motor de simulação |
| V3 | **Otimização** | motor mais rápido com o mesmo resultado; ver `Relatórios/AVALIACAO_DE_DESEMPENHO.md` |
| V4 | **Paralelismo** | continuação da otimização: usar os núcleos do processador nas partes pesadas do tick, com o mesmo resultado |
| V5 | **Funções novas** | mecânicas novas: sensor de idade e Baseline, gravador, Behavior Spotter, abas Física e Mapa, sol contínuo, presets, correntes novas; encerrada na V5.1.3 |
| V6 | **Fitoplâncton e biomassa** | fito com energia e genoma, colônias com membrana, perfuração e biomassa; começa pelo livro-caixa de energia (V6.0.0); ver `Propostas/PROPOSTA_V6_FITOPLANCTON_E_BIOMASSA.md` |
| V7 | **Dinâmicas de sobrevivência** | decisões caras: ligar Queimar, Fagocitar e outros motores custa com ou sem alvo, fadiga, custo dos sensores lidos; começa pelas medidas de comportamento (V7.0.0); ver `Propostas/PROPOSTA_V7_DECISOES_CARAS.md` |
| V8 | **Protocolos de pressão** | pressões automáticas na sessão: status de estabilidade da simulação e ciclos controlados de estabilidade (desliga o sol quando estabiliza, religa quando sobra X% dos fitos), painel lateral e aba de estatísticas ao vivo; sai da V7.0.0, junção com a V7 depois |
| V9 | **Simbiose e genoma** | cérebro pela fiação, fito vermelho (Doomsday Protocol) e biomassa presa só com membrana, membrana que só abre com Queimar, genes mutadores (mutação da mutação), depois neurônio genético, longevidade no genoma e presets |
| V10 | **Linhagens e heranças** | genealogia real: quem é filho de quem, árvore em que cada nó é uma amarração ("N gerações nessa amarração"), aba Linhagens, família e herança no indivíduo, gráfico de rio, varreduras no gravador; ver `Propostas/PROPOSTA_V10_LINHAGENS_E_HERANCAS.md` |
| V11 | **Revamp da navegação** | modos Sandbox, Placa de Petri e Viveiro; abas em cards (Mundo, Biologia); Seres vivos com observado obrigatório; Demografia em componentes; Placa de Petri e editor de rede; protótipo no canvas "NGU V11 — Revamp da navegação" |
| V12 | **Arena ASCII** | versão paralela estética: a arena desenhada em caracteres coloridos (zoom em níveis, seleção em cores invertidas, modo químico), painéis e gráficos continuam em HTML; motor intocado; ver `Propostas/PROPOSTA_V12_ARENA_ASCII.md` |
| V13 | **Placa de Petri** | presets em cascata (V13.0.0: global › gerais › locais, Biologia reorganizada) e a Placa de Petri para montar populações e testar; a antiga V13.0.0 "Motor organizado" (PR #69) será renumerada |
| V14 | **Duas espécies** | vegetariano e canibal, no Sandbox e na Placa; saiu primeiro como V13.8.0 e foi renumerada a pedido do Lopes (25/12) |

Uma nova versão maior (V3…) ganha o título da mudança grande que ela traz.

## Onde cada versão fica

| Onde | O quê |
| --- | --- |
| `2 - Versões de teste/V<n> - <título>/V<versão>/` | cada entrega, com o `.exe` e o `ENTREGA.md`, até ser aprovada |
| `1 - Versão oficial/` | só a última aprovada, mais presets e runs salvas |
| `2 - Versões de teste/_histórico/` | versões substituídas ou reprovadas |
| GitHub → Releases | todas as versões; as ainda não aprovadas marcadas como *pre-release* |

## Como cada entrega é feita

Este é o jeito padrão de trabalhar no projeto:

1. **Pedido.** O que você pediu vira o primeiro bloco do `ENTREGA.md`.
2. **Número.** Ajuste ou novidade pequena sobe a correção (`V2.0.0` → `V2.0.1`);
   novidade maior sobe a média (`V2.1.0`); mudança grande de produto abre uma
   versão maior nova com título.
3. **Pasta da entrega.** `2 - Versões de teste/V<n> - <título>/V<versão>/` com
   um `ENTREGA.md` curto: *Pedido*, *Entregue*, *Como testar*, *Ficou de fora*.
   Esse documento vai para o Git e vira as notas da Release.
4. **Código.** Branch → Pull Request → merge na `main`.
5. **Compilação.** O GitHub compila e publica a Release (*pre-release*); o
   `.exe` é colocado na pasta da entrega.
6. **Validação.** Você testa; aprovado, o `.exe` vai para `1 - Versão oficial/`.

O `ENTREGA.md` tem que caber numa tela: é registro do que foi feito, não
especificação.

## Aprovar uma versão

1. Você testa o `.exe` em `2 - Versões de teste/` e diz que aprovou.
2. O arquivo passa para `1 - Versão oficial/`; a oficial anterior vai para `_histórico/`.
3. No GitHub, a Release perde a marca *pre-release* e vira a *latest*.

## Como uma versão é compilada

O padrão é o **GitHub Actions** (`.github/workflows/compilar-windows.yml`):

1. A versão é escrita no campo `version` de `5 - Código-fonte/Cargo.toml`
   (por exemplo `1.1.1`).
2. Quando essa mudança entra na `main`, o GitHub compila no Windows (MSVC,
   `crt-static`), cria a tag `v1.1.1` e publica a Release (*pre-release*) com o
   `.exe` já no nome final. Se a versão já tiver Release, nada é recompilado.
3. O `.exe` é baixado e colocado na pasta certa do computador.

Também dá para rodar o workflow manualmente pela aba **Actions**; nesse caso ele
recompila a versão atual e substitui o `.exe` da Release.

**Reserva local** (sem internet): `5 - Código-fonte/scripts/COMPILAR_VERSAO.bat <versão>`.
Precisa de Rust e do Visual Studio Build Tools 2022 instalados. O script coloca
o `.exe` em `2 - Versões de teste/`.

## Entrega portátil

O `.exe` é autônomo: basta copiá-lo para uma pasta gravável e executá-lo. Não
exige Rust, Cargo nem instalação, e só usa bibliotecas do próprio Windows.

Na primeira vez que algo é salvo, o programa cria ao lado dele:

- `runs_salvas/` — sessões e telemetria exportadas;
- `presets_sessao.ecopreset` e `presets_mapa.ecomap` — presets do usuário.

Mover a pasta inteira preserva os dados. Para compartilhar um ambiente limpo,
entregue só o `.exe`.
