# Leitura de inputs no Tekken 8 e no Guilty Gear -Strive-

Item 17 do P3.

## O que muda

O Treino dos dois jogos passa a ler os comandos, com tudo o que o do SF6 tem: passos, sequência, trecho, mistura,
janela compacta, Luta com revisão e diário. A tela que só mostrava o combo saiu.

- **Tekken 8:** `1 2 3 4`, sequências, `ws`, `iws`, `wr`, `ss`, crouch dash, Heat, Rage Art e just frames.
- **Strive:** `P K S H D`, gatlings, especiais, Overdrives, sequências, carga e Roman Cancel. Também tem Confirmação.
- Cada jogo tem a própria calibração, com as teclas de fábrica dele, e a própria regra de cima e baixo juntos.

## Regras

- O app só lê o teclado e o controle, e só com o Treino aberto. Nada vai para o jogo.
- Na Luta nada toca, pisca ou dá dica, como no SF6.
- Os parsers (`tekken.rs`, `strive.rs`) transformam o combo em um passo por aperto. O juiz deles (`route.rs`) é separado
  do juiz do SF6, que tem a simulação de frames.
- O app não tem os frames destes jogos e não inventa: um golpe comum só reprova por ordem, botão, direção ou por não ter
  vindo. Cedo e tarde só saem do ritmo da própria pessoa ou de um just frame.
- Just frames com janela na Wavu Wiki são medidos com 1 frame de folga. Entre dois botões, o Tekken pode ter guardado o
  primeiro por até 8 frames: nessa faixa o app aceita e avisa "No limite".
- Just frames no meio de uma sequência (`3,4:4`) não têm como ser medidos pelos comandos: vale a ordem, com aviso.
- O que o app não confere (corridas, pulos, posturas soltas, `T!`, `CH`) fica tracejado, e o passo seguinte aceita
  apertos extras até o golpe certo.
- A sequência do CD aceita também a meia-lua, porque a wiki usa a mesma sigla para os dois movimentos.
- A calibração do SF6 continua na chave antiga.

## Fora do escopo

Frame data do Tekken e do Strive, tempo de carga e de golpe segurado, Confirmação no Tekken e leitura do controle NEXUS.
Marcar um combo como aprendido no Treino segue a regra do SF6: depois de 10 seguidos, ou na tela Combos.
