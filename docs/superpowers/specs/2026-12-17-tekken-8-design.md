# Tekken 8 no Hit Confirm (rodada 1: conteúdo)

## Intenção

Quem joga Tekken 8 deve ter no Hit Confirm o mesmo que quem joga Street Fighter 6 ou Strive: guia de cada
lutador, combos com marcação de progresso, guia de controles e o quiz de nível. Como no Strive, em duas rodadas:

- **Rodada 1 (este documento):** o Tekken abre na escolha de jogo e tem elenco, combos, controles, nível e a
  notação própria. O Treino mostra o combo, sem ler os comandos.
- **Rodada 2 (outro documento):** o Treino lê teclado, controle e hitbox com as regras do Tekken.

## Objetivos

- O cartão do Tekken 8 na escolha de jogo abre. Nenhum jogo fica "em breve".
- Elenco completo (43 lutadores, DLC incluída) com retrato e rosto oficiais, resumo, pontos fortes e fracos,
  Heat Engagers, Rage Art e Heat Smash, golpes-chave, plano de jogo e escada de 6 a 9 combos.
- Progresso separado (`hitconfirm:progress:tekken8`); aprender um combo do Tekken não mexe nos outros jogos.
- Notação do Tekken (`Style::Tekken`): direções em letras (`f`, `df`, `d`…; maiúscula = segurar), botões 1 a 4
  com combinações (`1+2`, `2+3`), `,` entre golpes de uma corrente, `>` entre golpes de um combo, `:` para
  frame exato e prefixos de postura terminados em ponto (`FC.`, `WS`, `ZEN.`, `H.`, `R.`). Setas ou números,
  como nos outros jogos.
- Recurso **Heat** no filtro de combos e situação nova **Parede**; Anti-aéreo, Pulando e Canto não aparecem
  no Tekken.
- Guias de teclado, controle e hitbox com 1 (soco esquerdo), 2 (soco direito), 3 (chute esquerdo) e
  4 (chute direito), e glossário com toda notação, mecânica e postura usada nos combos.

## Fora do escopo (rodada 1)

- Leitura de comandos no Treino do Tekken (rodada 2).
- Dados de frame, vídeos, golpes de 10 hits.

## Antiobjetivos

- Combos inventados. Toda rota vem da página de combos do lutador na Wavu Wiki; o mês da revisão da página
  aparece como "Ref.: Wavu MM/AAAA". Rotas com notação que a Wavu deixou incompleta (`/`, `_`, `#`, `*`,
  marcadores sem golpe) ficam de fora.
- Quebrar o SF6 ou o Strive: as chaves e o conteúdo deles não mudam.

## Fontes e arte

- Combos, golpes-chave e Heat Engagers: [Wavu Wiki](https://wavu.wiki) (combos, infobox e notas
  `{{HeatEngager}}` do movelist de cada lutador), reescritos em português.
- Retratos e rostos: site oficial do jogo (tk8.tekken-official.jp), © Bandai Namco Entertainment Inc.,
  em `ui/art/tekken8`, uso sem fins comerciais.

## Decisões

- A Wavu não marca dificuldade. O grau é nosso, pelo tamanho da rota e pela execução (frame exato, EWGF,
  posturas). Kunimitsu fica com um só combo difícil: foi o que deu para montar com as rotas dela na Wavu.
- A página do Panda na Wavu tem um combo; o Panda usa as rotas do Kuma, que divide o moveset com ele.
- "Golpes especiais" vira "Heat Engagers" e "Super Arts" vira "Rage Art e Heat Smash" no Tekken
  (`specials_title` e `supers_title` em `core/src/games.rs`).

## Verificação

- `core/tests/data.rs`: elenco de 43, pelo menos 250 combos, escada, recursos e situações do Tekken, comandos
  legíveis, ids únicos, guia e glossário cobrindo a notação usada.
- `core/tests/notation.rs`: `df+1:4`, `FC.df+1`, `WRA.1`, `qcf+1`.
- `tests/e2e/tekken.spec.ts`: quiz, elenco, página do Jin, cores dos botões, escada, filtros, Treino e Controles.
