# V13.0.0 — Presets em cascata e Biologia reorganizada

**Data:** 12/12/2026 · **Versão maior:** V13 — Placa de Petri · **Categoria:** 🖥️ Interface

## Pedido
- O mecanismo de presets funcionava mal: deixar só os padrões, tirar o "abre com este" e revitalizar salvar e carregar.
- Hierarquia: o **preset global (Simulação)** chama três gerais: **Células** (Reprodução, Decisões caras, Corpo, Genoma e mutação), **Fito e biomassa** (Fito, Membrana, Biomassa) e **Mundo** (Corrente, Sol, Interações, Construção). Cada um aponta para presets locais salvos, pelo nome.
- Menus e dropdowns mostrando qual sub-preset cada nível usa; dropdown mais rico; nada de X feio; a abertura num modal, no preset global.
- Biologia reorganizada em grupos recolhíveis (começam fechados); voltar à Biologia sempre pelo menu.
- Base para a Placa de Petri conversar com os presets.

## Entregue
- **Biblioteca de presets** (`4 - Dados/Biblioteca de presets/<tipo>/<nome>.ngupreset`): cada preset guarda só as chaves do seu tipo, mais as partes (gerais e global) e a população inicial (global). Carregar parte sempre dos valores de fábrica do tipo, então o resultado é o mesmo toda vez.
- **Seletor em cada seção**: mostra o preset atual, se foi mexido (•) e de onde veio (Fábrica, Meus, Placa de Petri). O dropdown tem busca, filtros e "detalhes ›" com a tabela de valores, onde é usado e as partes.
- **Salvar em cascata**: salvar um geral ou o global oferece salvar junto as partes mexidas. Renomear atualiza quem aponta para o preset.
- **Abertura**: só o global decide. Fica no modal de detalhes ("O programa abre com este") e numa linha visível no preset da Simulação; o chip na barra do topo mostra o global atual.
- **Biologia**: seções Reprodução, Decisões caras, Corpo, Genoma e mutação, Fito, Membrana e Biomassa, com campos em grupos recolhíveis (Fadiga, Queimar, Fagocitar, Doar, Sinais, Sensores e custo mental, Perda na divisão…). O Peso da energia virou gráfico e tabela.
- **O que muda para você:** os presets antigos da pasta `Presets/` e as aberturas por seção não aparecem nem são usados mais. Sem abertura marcada, o programa abre no **Padrão de fábrica** (o mesmo de antes). Pressão continua com a barra antiga.

## Medição
Nenhum arquivo da simulação mudou (só `interface/`). Sem abertura marcada, os valores de início são os de fábrica, iguais aos da V12.0.3: o teste `abertura_usa_a_run_de_29_11` continua passando. Testes novos: `toda_chave_do_motor_tem_tipo_menos_pressao` e `local_parte_da_fabrica_e_cadeia_resolve` (16 de 16 passam).

A tela foi testada no Chrome ligada ao motor de verdade: salvar local, geral e global, marcar abertura e reabrir (o valor salvo volta), carregar de fábrica, detalhes com navegação entre níveis, renomear atualizando o geral, Sol no Mundo e a aba Pressão, sem erro de JavaScript.

**Resultado honesto:** é uma entrega de tela e de arquivos; o motor é o mesmo. O que só dá para confirmar no `.exe` é o salvar e reabrir no Windows.

## Como testar
1. **Biologia › Reprodução**: mude um campo, veja o • no seletor, **Salvar** com um nome.
2. **Biologia › Células**: o geral mostra a parte nova; salve o geral.
3. **Execução › Simulação**: salve um global e, em detalhes, marque "O programa abre com este". Feche e reabra o programa.
4. Abra o dropdown, use a busca e "detalhes ›"; carregue o Padrão de fábrica.

## Ficou de fora
- Campos novos do desenho (expor constantes fixas e mecânicas novas como intensidade de fagocitar, taxa de doar, força dos sinais): próximas versões.
- Pressão, Seres vivos, Demografia, Camadas e Behavior Spotter seguem como estavam.
- A Placa de Petri em si (V13.0.1 em diante) e a renumeração da antiga V13.0.0 "Motor organizado" (PR #69).
