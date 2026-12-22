# Botões do aparelho no lugar das siglas

"Mostrar comandos em" ganha a terceira opção, **Botões**: em vez de `HP` ou `SP`, o combo mostra o botão que a pessoa
aperta. As direções seguem em setas.

## Como funciona

- Três aparelhos: Xbox, PlayStation e Teclado. A escolha é salva e acompanha a troca de jogo.
- No Clássico valem as ligações do Treino: de fábrica ou as que a pessoa calibrou. Um golpe sem botão no aparelho
  escolhido continua na sigla.
- No Moderno e no NEXUS valem os botões de fábrica deles; a calibração do app é a do Clássico.
- `PP`, `KK` e `1+2` são dois botões ligados por `+`. `P` e `K` (qualquer força) mostram o leve, em cinza. No Tekken,
  quem calibrou o atalho 1+2 ou 3+4 vê um botão só.
- A cor continua a do golpe e a sigla fica no título e no leitor de tela.
- Copiar leva as siglas: os botões mudam de uma pessoa para outra.

## O que fica em texto

- `DR`, `SA1`, `RRC` e afins: são sequências ou têm mais de um jeito de fazer.
- O NEXUS no teclado: o jogo não publicou as teclas dele. O menu avisa.

## Fontes dos botões do Moderno

Teclado: a tela Controles do app. Controle: guias da Sports Illustrated e do RealSport101 (face, Assistência no RT/R2 e
Drive Impact no LB/L1). As fontes não concordam em tudo; falta conferir na tela de botões do jogo.

## Fonte dos botões do NEXUS

As imagens "ControlHelp" do Clássico e do NEXUS na nota da versão 2.04 (guiltygear.com/ggst/en/news/post-5378). O SP
ocupa o círculo que no Clássico é o Dust, o RB/R1.

## Testes

`core/tests/device.rs` (a tabela de cada jogo e todo botão de todo combo) e `tests/e2e/botoes-do-controle.spec.ts`.
