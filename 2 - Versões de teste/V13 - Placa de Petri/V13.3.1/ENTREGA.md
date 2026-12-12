# V13.3.1 — Laboratório sem tela

**Data:** 12/12/2026 · **Versão maior:** V13 — Placa de Petri · **Categoria:** 🧰 Ferramenta

## Pedido
- Baterias de teste da Placa de Petri como preset de execução, com log de execução para o Claude avaliar.
- Código modular, pronto para o Claude rodar a qualquer momento: com o .exe aberto agora e, no futuro, sem tela numa máquina Linux, acionado pelo celular.
- Primeiro passo do cronograma do laboratório: o núcleo, antes da tela.

## Entregue
- **A Placa de Petri saiu da interface para a biblioteca do motor** (`laboratorio`): regras do mundo (`EnvSettings`), protocolo de pressão, a placa e os formatos novos. O .exe usa exatamente esse código.
- **Arquivo de bateria (JSON, formato 1):** placas (regras e seed de cada uma), célula inicial (chave e, opcionalmente, o genoma em hexadecimal), fito inicial, ponto de conclusão (`ate_tick`), intervalo das amostras, pergunta, previsão, tese, modo, fatores e `deriva_de` para variações.
- **Indicadores por placa** a cada amostra: vivas, fito, energia, nascimentos, mortes por fome, idade e fagocitose, idade média, geração média e máxima, sensores lidos por célula, nós ativos e ligações por célula, fração do tempo com cada um dos 9 motores ligado, comida por célula e as 8 linhagens com mais vivas. A medição só lê o mundo.
- **Log de execução:** uma pasta com `manifesto.json` (programa, versão, início, fim, ticks e hash de cada placa), `bateria.json`, `eventos.jsonl`, `placas/NN/indicadores.jsonl` e `RESUMO.md`.
- **`ngu-placa`, o programa sem tela:** `ngu-placa rodar bateria.json --ate 200000` roda a bateria na velocidade máxima, uma placa por núcleo, e grava o log. `conferir` só imprime os hashes; `exemplo` imprime uma bateria de exemplo.
- **CI novo "Laboratório sem tela":** roda a mesma bateria no Linux e no Windows e compara o hash de cada placa.
- **O que muda para você:** nada na tela. O Sandbox e a Placa se comportam como na V13.3.0. A tela de baterias (carregar, variar, Encerrar experimento) vem na V13.4.0.

## Medição
- Testes do motor: 163 passam, 15 deles novos do laboratório. Entre eles: a mesma bateria rodada duas vezes dá o mesmo hash em todas as placas, medir a cada tick ou a cada 1.000 dá o mesmo mundo, e o log escrito e lido de volta é idêntico.
- `ngu-placa` no Linux (contêiner do Claude): bateria de exemplo, 3 placas × 20.000 ticks em 2,9 s.
- Mesma máquina, duas vezes: hash igual (local e no CI, no Linux e no Windows).
- **Linux × Windows: hash diferente.** E até entre duas máquinas Linux a placa que viveu mais divergiu. A causa provável: seno, cosseno, exponencial, tangente hiperbólica e potência vêm da biblioteca matemática do sistema, que muda o último bit conforme o sistema e o processador. Hoje uma bateria rodada sem tela no Linux não se repete bit a bit no .exe do Windows.

**Resultado honesto:** a promessa "rodou na nuvem, repete igual no .exe" ainda não vale; a correção (funções matemáticas próprias, iguais em qualquer máquina) é a V13.3.2 e muda o hash uma vez. Fora isso, é uma mudança de lugar, não de regra. O código da placa foi movido sem alteração e o hash de estado deve ser o mesmo da V13.3.0. A medição do CI (main × branch) confirma isso no Sandbox. Os indicadores novos ainda não aparecem na tela: por enquanto só saem no log do `ngu-placa`.

## Como testar
1. Abra a Placa de Petri, monte um experimento e rode: tudo igual à V13.3.0.
2. (Opcional, linha de comando) Na pasta `5 - Código-fonte`: `cargo run --release --bin ngu-placa -- exemplo > exemplo.json` e depois `cargo run --release --bin ngu-placa -- rodar exemplo.json`. Abra `execucoes/…/RESUMO.md`.

## Ficou de fora
- A tela das baterias em Presets › Placa de Petri, criar variação, Encerrar experimento e o log gravado pelo .exe (V13.4.0).
- Placa que começa com uma população em vez de uma célula (necessária para a competição direta e para o teste de invasão).
- Gravar o log aos poucos durante a execução (hoje ele é escrito inteiro no fim).
