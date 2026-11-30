# V9.5.1 — Aba Colônia: clique corrigido, margem, ordenação por coluna e destaque amarelo

**Data:** 30/11/2026 · **Versão maior:** V9 — Simbiose e genoma · **Categoria:** 🖥️ Interface

## Pedido
- A tabela da aba Colônia estava colada na lateral: o "#" e os números grudados na borda.
- Poder ordenar a lista clicando, inclusive pelo número da colônia.
- A colônia aberta no painel precisa de um destaque bem mais forte no mapa, amarelado.
- Clicar na colônia no mapa não abria a visão dela.

## Entregue
- **Margem:** a aba Colônia ganhou margem de 16 px dos lados. As linhas da tabela têm espaçamento e uma linha divisória fina, tanto na lista quanto no painel.
- **Ordenar:** clique no cabeçalho **Colônia, Fitos, Verm., Idade ou Reserva** para ordenar. Clicar de novo inverte a ordem, e a seta ▲/▼ mostra qual está valendo. O ◀ Anterior / Próxima ▶ segue a ordem escolhida.
- **Destaque:** a colônia aberta no painel fica com a área amarelada e um contorno amarelo forte por fora, que pulsa de leve. O destaque aparece enquanto a aba Colônia está aberta. O hover das outras colônias continua com o verde suave.
- **Clique na colônia (corrigido):** clicar numa colônia no mapa agora abre a visão dela e centraliza a câmera. O bug: enquanto o botão do mouse estava apertado, o hover ficava desligado, e o clique procurava a colônia pelo hover. Agora a colônia é procurada na hora do clique.
- **O que muda para você:** só a tela. A simulação é a mesma da V9.5.0.

## Medição
Mudança só na interface (`app.js`): a simulação não muda, e o hash é o mesmo da V9.5.0. A interface compila no CI. O contorno é desenhado numa tela à parte, só para a colônia aberta, e reaproveitada entre quadros.

## Como testar
1. Clique numa colônia no mapa: a aba Colônia abre já na visão dela, com a câmera em cima.
2. Abra a lista: a tabela tem margem e os números não encostam na borda.
3. Clique em "Colônia" no cabeçalho para ordenar pelo número; clique de novo para inverter. Faça o mesmo em Fitos, Idade e Reserva.
4. Abra uma colônia: ela fica amarela no mapa, com o contorno pulsando. Use Próxima ▶ e veja o destaque pular para a próxima.

## Ficou de fora
- V10 (árvore genealógica), a idade da colônia no save, O2/O4 e o PDF.
