# V11.1.0 — Desligar os genes mutadores

**Data:** 05/12/2026 · **Versão maior:** V11 — Revamp da navegação · **Categoria:** ✨ Funcionalidade

## Pedido
- Poder desativar a mutação da mutação (genes mutadores) nativamente, numa configuração de Biologia, com um nome melhor.

## Entregue
- **Biologia › Genoma e mutação** (card novo): chave **Genes mutadores (mutação da mutação)**, ligada por padrão.
- **Desligada:** cada filho muta com a taxa base (1 bit em 1.024) no genoma inteiro; os genes mutadores continuam no genoma e passam para os filhos, só ficam sem efeito. Ligando de novo, eles voltam a valer.
- Vale ao **Aplicar** (sem reiniciar), entra no preset de **Reprodução** e no preset global.
- **O que muda para você:** com a chave ligada, nada muda. Desligada, muda a regra de propósito: o hash muda.

## Medição
Ligada (padrão), o sorteio e a mutação são exatamente os mesmos de antes: hash igual ao da V11.0.4. Desligada, a mutação usa a taxa base; o número de sorteios por nascimento é o mesmo, então o custo não muda.

## Como testar
1. Em **Biologia**, abra **Genoma e mutação**, desligue a chave e clique em **Aplicar**.
2. Deixe rodar: na aba Seres vivos › Célula, os mutadores aparecem no genoma, mas a variação entre gerações fica na taxa base.
3. Salve um preset de Reprodução com a chave desligada e carregue de novo.

## Ficou de fora
- Desligar os mutadores só de uma região (hoje é tudo ou nada).
