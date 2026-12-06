# V12.0.3 — Medir desenho e frame rasterizado

**Data:** 06/12/2026 · **Versão maior:** V12 — Arena ASCII · **Categoria:** 🧰 Ferramenta

## Pedido
- Medir no app quadros/s e tempo de desenho, Clássico × ASCII.
- Comando `ascii_frame`: o motor rasteriza só a janela visível, só leitura.

## Entregue
- **Camadas › Medir desenho:** um botão desenha 3 s em cada visual, com a câmera de agora, e mostra quadros/s, tempo de desenho (mediana e pior 5%) dos dois. Depois lê 15 vezes o frame completo e 15 vezes o `ascii_frame` e mostra tamanho e tempo de cada um, mais o tempo gasto no motor.
- **`ascii_frame`** (comando novo do app): recebe a janela do mundo e o tamanho da grade (colunas × linhas da tela) e devolve, só para as casas ocupadas: quantas células, a cor da célula com mais energia, quantos fitos e se há colônia com membrana. Lê o último retrato publicado; não toca no mundo.
- **O que muda para você:** um botão novo em Camadas. A arena continua usando o frame completo; o `ascii_frame` existe para medir se vale trocar.

## Medição
Nenhum arquivo da simulação mudou (só `interface/src/engine.rs` e `main.rs`, na parte da tela), então o estado é igual ao da V12.0.2 por construção. Teste novo: `rasterizar_conta_por_casa_e_ignora_fora_da_janela`.

No Chrome de teste, com dados de mentira (60 células, 230 fitos, arena 1085×820, nível 1×): Clássico 60 quadros/s com 1,6 ms de desenho; ASCII 60 quadros/s com 2,1 ms. O tamanho e o tempo do `ascii_frame` só valem medidos no `.exe`.

**Resultado honesto:** os números de verdade são os do botão no `.exe`, com a sua população. Me mande a tabela de uma sessão pesada no mundo inteiro e no 1×: é ela que decide se a arena passa a pedir o `ascii_frame` no zoom afastado.

## Como testar
1. Abra uma sessão com bastante população e deixe o desenho ligado.
2. **Camadas › Medir desenho** › **Medir desenho**. Espere uns 7 s, sem mexer na câmera.
3. Repita com o mundo inteiro (Encaixar) e no 1×.

## Ficou de fora
- Usar o `ascii_frame` para desenhar o zoom afastado: depende dos números acima.
