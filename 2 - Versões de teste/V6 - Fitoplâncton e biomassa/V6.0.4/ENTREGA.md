# V6.0.4 — Sensor de membrana e motor Queimar

28/11/2026 · V6 - Fitoplâncton e biomassa

## Pedido
Células que conseguem atacar as colônias: um sensor de contato com membrana
(quanto do perímetro está encostado) e um motor Queimar (o "ácido"). Sem o
motor, a célula só encosta. A Baseline já nasce com a amarração por interno:
PF + contato com membrana → interno → Queimar. A força externa mostra o
empurrão de volta da membrana. Borda elástica cede e pode engolir a célula;
borda rígida (coesão alta) segura.

## Entregue
- **Sensor `Mb` (slot 27):** fração do perímetro encostada em membrana, de 0
  a 1. O máximo é a célula engolida por completo.
- **Motor `Qm` (último motor):** pontos por tick = intensidade × ativação ×
  (r/R), divididos entre os trechos encostados. A energia gasta é pontos ×
  custo × (r/R)^−0,5, então a célula grande paga menos por ponto. Sem
  ativar, a célula só encosta.
- **Membrana segura a comida:** fito da borda com membrana não pode ser
  comido. Só depois de o trecho chegar a zero.
- **Empuxo × coesão:** a borda é empurrada para longe da célula conforme
  cede (elástica) e devolve o empurrão conforme é rígida (coesão alta). O
  empurrão de volta entra na força externa (Fx, Fy).
- **Adesão:** a membrana gruda de leve no que toca e escorrega para trás da
  célula; com a tensão, uma borda elástica pode envolver a célula. Presa, ela
  só sobrevive se conseguir queimar e comer.
- **Baseline:** amarração "perfurar": 4 × Mb + 0,25 × PF − 1 → interno I0 →
  Queimar (peso 3). Acende com o contato acima de ~25% do perímetro e queima
  mais forte quanto mais engolida.
- **Biologia › Células:** controles "Queimar · intensidade", "Queimar ·
  custo" e "Adesão da membrana".
- **Livro-caixa:** linha nova "queimar membrana".

**O que muda para você:** a rede neural ganha `Mb` e `Qm`. Runs salvas e o
banco de indivíduos são convertidos ao abrir: internos e motores andam uma
posição, sem mudar a fiação, e o banco antigo fica guardado como cópia.

## Medição
*(preenchida com o CI desta entrega)*

## Como testar
1. Abrir a V6.0.4 e começar uma sessão com a Baseline. Na rede neural de uma
   célula aparecem `Mb`, o interno I0 e `Qm`.
2. Ver células encostando nas colônias, a borda afinando (laranja não
   existe ainda na tela; a borda fica mais fina) e o "queimar membrana" no
   livro-caixa.
3. Subir a "Adesão" e baixar a coesão (menos fitos amarelos): procurar
   células envolvidas pelas colônias.

## Ficou de fora
Desenho do trecho queimando em laranja e Behavior Spotter de "célula
queimando membrana". Biomassa presa (V6.1.0). O estudo de eficiência continua
na fila, com a sua gravação de hoje.
