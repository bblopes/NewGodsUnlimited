# V6.0.2 — Colônias de fitoplâncton

28/11/2026 · V6 - Fitoplâncton e biomassa

## Pedido
A colônia começa num fito e nos filhos dele: eles ficam ligados ("lista
ligada"), com uma força de coesão entre si, como um ímã que não gruda. A
corrente deforma a colônia; quando os fitos se afastam demais, ela se
divide. Colônias que se tocam encostam, mas não se misturam. Fito solto não
é adotado. O PF passa a ser emitido por colônia.

## Entregue
- **Filho ligado:** o filho nasce encostado na mãe (a um espaçamento) e
  ligado a ela, na mesma colônia. Ele só nasce num lugar livre.
- **Ligações e molas:** cada fito tem até 6 ligações. Ligados se empurram
  quando perto demais e se puxam quando longe. Vizinhos da mesma colônia
  que se encostam criam ligação nova, e os sem ligação se atraem de leve.
- **Coesão:** a energia do canal Coesão (gene amarelo) se acumula e deixa a
  mola mais dura e a ruptura mais longe. Fitos amarelos funcionam como
  "alfinetes".
- **Fissão:** se a corrente estica uma ligação além da ruptura, ela se
  rompe. Se a colônia fica partida, vira duas.
- **Colônias não se misturam:** fitos de colônias diferentes só se
  empurram. Fito solto continua sozinho.
- **PF por colônia:** cada colônia emite do seu centro, com a força de todos
  os seus fitos.
- **Na tela:** as ligações aparecem como linhas finas verde-claras entre os
  fitos.
- **Telemetria:** cartão "Colônias de fitoplâncton" (número, maior e
  tamanho médio).

**O que muda para você:** os fitos passam a andar em grupos ligados. O
espaçamento entre eles é de 36 unidades, para o limite de densidade de
antes (6 por casa de 120) continuar valendo e a população não explodir. Runs
salvas antes da V6.0.2 carregam com cada fito sozinho na própria colônia.

## Medição
*(preenchida com o CI desta entrega)*

## Como testar
1. Abrir a V6.0.2 e começar uma sessão. Em pouco tempo aparecem grupos de
   fitos ligados por linhas.
2. Com a corrente forte, ver colônias esticando e se partindo.
3. Ver o cartão "Colônias de fitoplâncton" na Telemetria.

## Ficou de fora
A membrana em volta da colônia (V6.0.3) e a perfuração pelas células
(V6.0.4). O espaçamento "grudadinho" de verdade depende de afrouxar o limite
de densidade, o que pesa no desempenho; fica para depois das otimizações.
