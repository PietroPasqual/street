# Tela Frames: tabela, punição, okizeme e quiz

Itens 8, 9 e 12 do P2.

## O que muda

Uma tela nova, **Frames** (tecla 6, só no Street Fighter 6), com quatro abas:

- **Tabela de golpes**: início, ativo, recuperação, vantagem no acerto e na defesa de cada golpe. O que mudou no
  último patch aparece destacado com o valor antigo, e dá para ver só isso.
- **O que pune**: escolhe-se o golpe do rival (ou digita-se o número) e a tela lista os golpes e os combos do
  lutador que chegam a tempo. No Moderno, só o que tem comando no Moderno.
- **Okizeme**: a partir da vantagem da queda, o que fazer (nada, corrida, um golpe no vazio, ou os dois) para o
  golpe seguinte já estar ativo quando o rival levanta.
- **Plus, Safe ou Punível?**: um golpe por vez; a resposta diz o número e o que fazer.

O combo que usa um golpe alterado ganha a linha "Mudou no patch ...".

## Dados

`core/data/sf6/moves.json` é gerado por `tools/golpes.py` a partir da wiki SuperCombo e vai embutido no app: nada é
pedido à rede. O diff entre patches também é calculado ali, comparando a página de agora com a de antes do patch.
A wiki pode corrigir um número sem o jogo ter mudado: a tela diz isso.

## Regras

- Plus: +1 ou mais. Safe: de 0 a -3. Punível: -4 ou menos (o golpe mais rápido do jogo começa em 4).
- Pune quem tem início menor ou igual à desvantagem. O alcance não está nos dados: a tela avisa.
- Okizeme com vantagem X: o golpe que começa em `s`, depois de `F` frames gastos, acerta se
  `F + s <= X + 1 <= F + s + ativos - 1`.
- Agarrão fica fora do okizeme: quem levanta não pode ser agarrado no primeiro frame.

## Fora do escopo

Tekken 8 e Strive (sem tabela embutida), alcance dos golpes e levantar para trás.
