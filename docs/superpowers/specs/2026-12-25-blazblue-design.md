# BlazBlue: Central Fiction no Hit Confirm

Aprovado em 25/12/2026. O Mortal Kombat 1 vem depois, com desenho próprio.

## Intenção

Quem joga BlazBlue: Central Fiction deve ter no Hit Confirm o mesmo que quem joga os outros cinco jogos: guia de cada
lutador, combos com progresso, guia de controles, quiz de nível e o Treino lendo os comandos.

## Objetivos

- Sexto cartão na escolha de jogo, com tema, progresso e calibração separados.
- Os 36 lutadores com retrato, resumo, pontos fortes e fracos, golpes e plano de jogo.
- Até 12 combos por lutador, do fácil ao difícil, só com rotas escritas na Dustloop. Onde ela não tem o bastante, ficam
  menos.
- Botões `A`, `B`, `C` e `D`, com filtro por Heat e Overdrive.
- Treino lendo teclado, controle e hitbox, incluindo Rapid Cancel, Crush Trigger e Overdrive.

## Fora do escopo

Tabela de frames, simulação, Stylish Mode e Trinity Glassfille, que só sai em maio de 2027.

## Antiobjetivos

- Combos inventados. Golpe opcional na rota da wiki pode sair ou ficar; nada além disso muda.
- Mexer no progresso, nas chaves ou no conteúdo dos cinco jogos de hoje.

## Abordagens

1. **Um combo gasta nada, Heat ou Overdrive (escolhida).** É a pergunta que se faz na partida: tenho barra? Tenho Burst?
2. **Separar por 25, 50 e 100 de Heat.** Mais exato, mas a wiki só traz o ganho líquido, e ele muda com o dano.
3. **Uma lista por lutador.** O Hakumen usa Magatama, a Nu não tem golpe caro... O filtro mudaria de tela em tela.

## Decisões

- **Rapid Cancel** é `RC` (A+B+C, 50 de Heat), **Crush Trigger** é `CT` (A+B, 25), **Overdrive** é `OD` (os quatro) e
  **Exceed Accel** é `EA` (os quatro de novo). O agarrão, B+C, aparece como `Throw`.
- **RC e OD** aceitam os botões com uma folga pequena entre eles, como o Roman Cancel do Strive.
- **Recurso do combo:** Overdrive ganha de Heat quando o combo usa os dois. Os Magatamas do Hakumen contam como Heat.
- **Super:** o que é Distortion Drive muda de lutador para lutador (o 236D da Mai é um), então quem diz é a ficha dele.
- **`5B` e `6B`:** com A, B e C o → sempre dá outro golpe. Com o D, só em quem tem um 6D.
- **`hjc`** pede ↓ e depois ↑. Pulo comum, corrida e `IAD` não são conferidos, como nos outros jogos.
- **Botão segurado:** `236[A]` recusa um toque curto. `]D[` é soltar, e não é conferido.
- **Marcas da wiki:** a Litchi com e sem bastão (`5Bm`, `5Be`) e o lobo do Valkenhayn (`w[...]`) usam os mesmos botões. O
  app escreve só o comando e explica no texto.
- **Dificuldade:** Very Easy e Easy = Fácil; Medium = Média; Hard e Very Hard = Difícil. Sem marca na wiki, o nível é
  estimado.
- **Posições de fábrica:** pelo manual oficial do Switch, A é o botão da esquerda, B o de cima, C o da direita e D o de
  baixo. As teclas do PC não estão publicadas: o app diz que as dele são sugestão.

## Fontes e arte

Dustloop (`dustloop.com`), pela API, com o texto reescrito em português; Arc System Works para o manual e as novidades.
Retratos e rostos da mesma wiki, © Arc System Works, em `ui/art/bbcf`, nas regras dos outros jogos: sem fins comerciais, e
saem se a dona pedir.

## Verificação

`core/tests/{data,games,input_routes,notation,device,art,theme}.rs` e `tests/e2e/bbcf.spec.ts`.
