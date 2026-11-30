# V10.1.0 — Estações: sol em onda

**Data:** 30/11/2026 · **Versão maior:** V10 — Linhagens e heranças · **Categoria:** ✨ Funcionalidade

## Pedido
- Novo mecanismo de pressão: a intensidade do sol segue uma curva senoidal, com ciclos de inverno e verão.
- Controlar a amplitude (intensidade) e a frequência (em quantos ticks o ciclo se repete).
- Ver o ciclo desenhado.
- O protocolo atual passa a se chamar **Cortes brutos de Sol**.

## Entregue
- **Pressão › Estações (sol em onda):** liga e desliga, com três controles:
  - **Intensidade média** (padrão 60%);
  - **Amplitude**, o quanto sobe no verão e desce no inverno (padrão 40%);
  - **Período**, o tamanho de um ano em ticks (padrão 40.000).
- Fórmula: intensidade = média + amplitude × seno(2π × tick ÷ período), sempre entre 0% e 100%. O sol é atualizado a cada 25 ticks.
- **Curva desenhada** na aba Pressão: dois anos, com verão e inverno marcados, a linha da média e um ponto em "agora". Mexer nos controles redesenha a curva na hora.
- **Demografia › Intensidade do sol:** gráfico da intensidade ao longo do tempo (mostra também os Cortes brutos).
- **Um protocolo de cada vez:** ligar Estações desliga os Cortes brutos, e vice-versa.
- **Cortes brutos de Sol** é o novo nome do protocolo antigo (só o nome mudou).
- Os controles entram no preset da seção Pressão.
- **O que muda para você:** com Estações desligado, a simulação é a mesma. Ligado, muda a regra de propósito (o sol varia), e o hash muda.

## Medição
Com Estações desligado, nada muda no motor, então a simulação e o hash são os mesmos da V10.0.4. A curva foi testada com dados de exemplo. O custo é uma conta de seno a cada 25 ticks.

## Como testar
1. Em **Pressão**, abra **Estações (sol em onda)**, ligue, ajuste média, amplitude e período e clique em **Aplicar**.
2. Veja o ponto andando na curva e o gráfico **Intensidade do sol** na Demografia.
3. Use um período curto (por exemplo 5.000 ticks) para ver os ciclos rápido.

## Ficou de fora
- Fase inicial da onda (hoje todo ano começa no meio, subindo para o verão).
- Estações e Cortes brutos juntos.
