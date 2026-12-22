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

## Ações do sistema

- SF6: `DI`, `DP` e `DRC` são o botão do Impact ou do Parry; `DR` é o Parry e duas vezes frente; `dash` são as duas
  direções. `SA1`, `SA2`, `SA3` e `CA` viram o comando do Super do lutador (o Moderno já escreve `SP+H`).
- Strive: os Roman Cancels são P+K+S (L+M no NEXUS); `dash`, `microdash`, `dc` e `adc` são o botão de Dash.
- Tekken: `HB!` é o botão do Heat. O agarrão, a Rage Art e o Heat Smash já aparecem pelos botões do comando.
- Quem calibrou o atalho vê um botão só.

## O que fica em texto

- Estado e condição (`PC`, `CH`, `AA`, `WS`, posturas) e pulos (`jc`, `HJC`), que são uma direção à escolha.
- O NEXUS no teclado: o jogo não publicou as teclas dele. O menu avisa.

## Tela Controles

Além da lista de fábrica, `more` traz o Moderno inteiro (teclado e controle), o NEXUS (controle) e as ações de mais de um
botão: Drive Rush, Drive Reversal, Burst, Faultless Defense, agarrões, Wild Assault. Um teste compara a tela com as
tabelas do app.

## Fontes, conferidas em 22/12/2026

- **SF6, controle:** manual oficial da Capcom (game.capcom.com/manual/SF6/en/steam/page/2/3 e a página do PS5). LB/L1 é
  Drive Impact e LT/L2 é Drive Parry no Clássico; o app trazia os dois trocados. Calibração salva com a troca antiga é
  corrigida uma vez ao carregar (`checked` marca o que já foi salvo depois).
- **SF6, teclado:** o manual não lista as teclas. Dexerto, Outsider Gaming (só o Moderno) e ShortcutPosters concordam.
- **SF6, Drive Reversal:** Sportskeeda e GameSkinny (comando), GameSkinny e GamingBolt (2 barras). Que ele também sai de um
  Drive Parry que deu certo, só a GameSkinny diz, num guia de 2023.
- **Strive, teclado:** MagicGameWorld e ShortcutPosters. **Controle, CLASSIC e NEXUS:** as imagens "ControlHelp" da nota da
  versão 2.04 (guiltygear.com/ggst/en/news/post-5378). As ações do sistema são da Dustloop.
- **Tekken:** ShortcutPosters.
- Sem fonte: as teclas do NEXUS e a tecla da provocação.

## Testes

`core/tests/device.rs` (a tabela de cada jogo e todo botão de todo combo) e `tests/e2e/botoes-do-controle.spec.ts`.
