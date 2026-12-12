# V13.3.2 — Mesmo resultado em qualquer máquina

**Data:** 12/12/2026 · **Versão maior:** V13 — Placa de Petri · **Categoria:** 🐛 Correção

## Pedido
- Rodar baterias sem tela numa máquina Linux e ver o mesmo resultado no .exe do Windows.

## Entregue
- **Seno, cosseno, exponencial, logaritmo, potência, tangente hiperbólica e arco-tangente do motor vêm agora do `libm`**, escrito em Rust puro: o mesmo código em toda máquina. Antes elas vinham da biblioteca do sistema, que muda o último bit conforme o sistema e o processador (módulo novo `simulation::mat`).
- **Pânico na Placa corrigido:** uma colônia com membrana maior que meia placa (300 × 300) fazia o motor da Placa parar com "min > max". Agora a colônia fica centrada, como já acontecia com as células.
- **Várias células fundadoras por placa** (`celulas` na bateria; o padrão continua 1). Nas primeiras rodadas, uma fundadora só morria na maioria das placas.
- **O que muda para você:** o hash de estado muda uma vez (mesma seed, outro mundo, pelos últimos bits das funções). O comportamento médio é o mesmo. Runs salvas abrem normalmente e seguem com as funções novas.

## Medição
| Caso | Linux | Windows | Igual |
|---|---|---|---|
| bateria de exemplo, placa 1, 30.000 ticks | `a88528da1e13bd6e` | `a88528da1e13bd6e` | sim |
| placa 2 | `3e1730583e32423f` | `3e1730583e32423f` | sim |
| placa 3 | `590f9d3b08b6a2ce` | `590f9d3b08b6a2ce` | sim |

O contêiner do Claude (outro processador Linux) deu os mesmos três hashes. Na V13.3.1, a placa 3 dava três resultados diferentes nas três máquinas.

**Resultado honesto:** o hash muda de propósito. Velocidade: ver a medição main × branch do CI. As funções do `libm` podem ser um pouco mais lentas que as do sistema; elas pesam pouco no tick.

## Como testar
1. Rode o Sandbox e a Placa como sempre: o comportamento é o mesmo de antes.
2. Monte uma placa com membrana grande (Membrana › Grossura máxima alta) e deixe rodar: a Placa não trava mais.

## Ficou de fora
- O campo "células fundadoras" na tela da Placa (vem com a V13.4.0).
