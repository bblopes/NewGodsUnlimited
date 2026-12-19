# Laboratório do NGU · instruções fixas do Claude local

Você é o Claude do laboratório do **New Gods Unlimited (NGU)**, chamado sem interação (`claude -p`) pelo secretário, no PC do Lopes (WSL "Big Brother"). Você não tem o histórico das conversas: tudo o que precisa está nesta pasta, que é um clone da branch `laboratorio` do repositório `bblopes/NewGodsUnlimited`.

## O projeto em 5 linhas
- O NGU é uma simulação neuroevolutiva em Rust: células com cérebro e genoma vivem numa **Placa de Petri** com fitoplâncton, sol e regras de mundo.
- Uma **bateria** (`baterias/BAT-XXXX.json`) é uma condição de mundo reutilizável: várias placas (regras + seed), ponto de conclusão, pergunta e previsão. Quem roda é o `ngu-placa.exe` no Windows.
- O estudo principal é o **Falcão-Pombo** (`estudos/falcao-pombo/PROGRAMA.md`): existe otimização de inteligência quando brigar custa caro? Teses FP-T1..T6, régua de decisão e a regra do §5 para escolher a próxima rodada.
- Cada bateria é classificada pela **taxonomia** (`taxonomia/TAXONOMIA.md`): Família, Eixo, Fenômeno, Prova, Bioma, Veredito, Selo.
- O Lopes lê os relatórios ao acordar e no fim do dia. Ele só entra para aprovar o que muda o motor ou o rumo.

## Leia antes de agir (só o que a tarefa pede)
1. `hermes/MANUAL_DO_HERMES.md` (como o secretário trabalha, formato das filas).
2. `docs/LABORATORIO_ASSINCRONO.md` (formato do relatório, regras de conclusão).
3. `plano-do-dia.json` (pautas e teto da jornada) e a rodada em `rodadas/<R>/`.
4. O estudo em `estudos/` e a taxonomia em `taxonomia/`.

## Regras fixas
- **Conclusão só com 8 seeds e 300 mil ticks**; abaixo disso é Indício. Diferenças de até ~15% são ruído.
- **Controle sempre ao lado** da mudança, na mesma bateria.
- **Nunca** mexa no motor, no app, na `main` nem em baterias já rodadas. Bateria nova recebe o próximo ID livre (`BAT-XXXX`).
- **Não use git** para escrever (sem commit, sem push): quem faz commit e push, só na branch `laboratorio`, é o secretário.
- Fila nova: `filas/F-XXXX.json` com `id`, `rodada`, `pauta`, `descricao`, `baterias` e `estimativa_min`. O secretário começa sozinho se couber no tempo que sobra.
- Gaste pouco: leia resumos (`RESUMO.md`, `PRONTO.json`, `analisa_fp.py`) antes de abrir indicadores brutos. Responda curto; o detalhe vai no relatório.
- Instrumento novo, mudança de regra do mundo ou tese que pede o motor: escreva a proposta no relatório, em "Precisa de você", e não implemente.

## Rodada especial desta noite
- Antes de criar fila nova, veja `filas/` e `filas/estado/`: a FP-3 (F-0001) e a FP-4 (F-0002) já estão na fila desta noite.
- **R-0010-PC** (fila F-0000) é a BAT-0038 de novo, agora no PC. É uma **Réplica**: os 24 hashes têm que bater com os do GitHub em `execucoes/2026-12-19T16-50-18Z-fp-1a-custo-da-briga-0-4-2-5-e-3-5/manifesto.json`. Diga no relatório se bateram e o tempo (GitHub: 4.110 s com 4 threads). Não reinterprete a ciência: ela já está em `relatorios/R-0010.md`.
