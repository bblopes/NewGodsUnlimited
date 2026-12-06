# V13.0.0 — Migrações do save num registro só

**Data:** 06/12/2026 · **Versão maior:** V13 — Motor organizado · **Categoria:** 🧰 Ferramenta

## Pedido
- Plano paralelo de 06/12, Conversa 2, entrega 1 (item A4 do estudo de arquitetura): trocar as funções `read_checkpoint_pre_*` por uma lista de migrações, um formato por versão do save.
- Regra de ouro da V13: nenhuma mudança no resultado da simulação (hash igual).

## Entregue
- **`CheckpointFormat` em ordem cronológica:** os 23 formatos do save viram uma lista ordenada. O leitor pergunta "este save já tem X?" com `formato >= CheckpointFormat::PreBiomass`, no lugar de listas de 10 a 20 nomes repetidas em 28 lugares.
- **Registro único `RUN_VERSION_FORMATS`:** versão do `.ecosrun` (1 a 28) → formato, com uma frase sobre o que cada formato ainda não tinha. Antes essa tabela estava copiada em `app.rs` e no benchmark.
- **Uma porta de entrada:** `World::read_checkpoint_as(leitor, formato)`. Saíram as 22 funções `read_checkpoint_pre_*` e `read_checkpoint_v1`…`v4`. As runs da V5+ (`arquivos.rs`) usam a mesma porta, com a tabela `formato_do_mundo`.
- **Teste novo:** o registro cobre as versões 1 a 28 sem buraco, em ordem, e dá exatamente o formato que o `match` antigo dava.
- `world.rs`: −219 linhas (−358 +139). Formato novo de save passa a ser: um nome antes de `Current` e uma linha no registro.
- **O que muda para você:** nada. Saves e runs antigos abrem igual.

## Medição
Mudança só de organização: nenhuma conta foi tocada. Cada lista substituída foi conferida por script (o conjunto de formatos tinha que ser exatamente um intervalo contínuo da ordem; os que não eram ficaram como estavam). Hash e tempos na tabela main × branch do CI desta entrega.

**Resultado honesto:** o ganho é de manutenção, não de velocidade. Uma esquisitice antiga ficou registrada com nome próprio: a V4 de sessão (runs 4 e 5) não gravava força nem o motor de fagocitose, que a V3 já tinha.

## Como testar
1. Abra o `.exe` e carregue uma run ou um save antigo (V5 a V11): deve abrir como antes.
2. Rode alguns minutos e salve; abra o save de novo.

## Ficou de fora
- Os campos de amostra de telemetria e de configuração de sessão ainda decidem por `version >= N` direto; entram junto com a quebra do `app.rs` (V13.0.2).
