# V13.6.2 — Sol em modos e modificadores

**Data:** 13/12/2026 · **Versão maior:** V13 — Placa de Petri · **Categoria:** 🖥️ Interface

## Pedido
- Organizar o sol dentro do preset em **dois modos**, **estático** ou **dinâmico**.
- Uma seção separada de **modificadores**, em que as **Estações** viram um modificador por cima do modo do sol (por exemplo, o sol andando e a estação por cima), com as mesmas configurações de hoje.
- O **gráfico da estação sempre à vista**, tanto na Placa de Petri quanto no Sandbox.

## Entregue
- **Mundo › Sol** (Sandbox e Placa), em três blocos:
  - **Luz**: intensidade, luz basal e luz mínima. No Sandbox vem com o desenho da luz (pincel); na Placa, com o raio da mancha de sol.
  - **Modo do sol**: botões **Estático** e **Dinâmico**. A velocidade e a direção só aparecem (e só valem) no dinâmico.
  - **Modificadores**: as **Estações**, com média, amplitude e período, e o **gráfico da onda sempre visível**, mesmo desligadas (aí ele mostra como ficaria). Na Placa, o ponto de agora segue o tick das placas.
- **Preset do sol**: o modo, a deriva e as Estações agora vão juntos no preset de sol (na biblioteca e nos presets antigos por seção). O preset da Pressão fica só com os Cortes brutos e a estabilidade.
- **Execução › Ciclos do mundo** fica só para olhar: o gráfico da onda, um resumo do modo do sol, o link para Mundo › Sol e a estatística de estações × vida das células.
- **Placa de Petri**: "Sol dinâmico" virou fator de bateria, e o grupo de fatores das Estações se chama "Modificador: Estações".
- **O que muda para você:** o sol que anda só vale com o modo Dinâmico ligado. Uma sessão da V13.6.0 com velocidade maior que zero abre no modo Estático; é só trocar para Dinâmico.

## Medição
- O motor só ganhou o campo `sun_dynamic` (desligado por padrão). Sem deriva o hash não muda, como na V13.6.0.
- Testes do motor: 171 passam. O teste da mancha agora também confere que, no modo estático, a velocidade não move a luz.
- **Resultado honesto:** a interface foi conferida com testes das funções de desenho (blocos do sol no Sandbox e na Placa, gráfico com o tick da placa), não com cliques no .exe. A compilação e os testes da interface rodam no CI.

## Como testar
1. Sandbox › Mundo › Sol: troque entre Estático e Dinâmico; no Dinâmico aparecem a velocidade e a direção. Ligue a camada Sol, aplique e veja a luz andar.
2. Ligue as Estações em Modificadores: o gráfico mostra o ponto de agora andando na onda.
3. Placa de Petri › Mundo › Sol: mancha 100, Dinâmico com velocidade 5 e Estações ligadas. O gráfico acompanha o tick das placas.
4. Salve um preset de sol e abra de novo: modo, deriva e Estações voltam juntos.

## Ficou de fora
- A Bateria H3 e o teste de cegueira (thread do laboratório).
