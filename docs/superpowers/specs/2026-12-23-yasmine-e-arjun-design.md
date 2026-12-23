# Yasmine e Arjun no SF6

Os dois primeiros lutadores do Ano 4 estavam no jogo, mas não no app. Agora o elenco do SF6 tem os 32 lutadores
lançados: ficha, 12 combos cada um (Clássico e Moderno), tabela de frames, retrato e rosto.

## Fontes

- Frames, dano, redução e comandos do Moderno: SuperCombo (páginas "Data" dos dois), a mesma dos outros 30.
- Rotas da Yasmine: SuperCombo (página "Combos"), sf6-lab.net/fighters/yasmine/combo e sukoreru.com/sf6-modern-yasmine.
- Rotas do Arjun: a SuperCombo ainda não tem combos dele. Vieram de três guias que concordam nas rotas e no dano:
  note.com/dos236236/n/n058ae738d1e2, sf6-lab.net/fighters/arjun/combo e takukakugamer.com/sf6-arjun-combo.
  Moderno: sukoreru.com/sf6-modern-arjun.
- Mudanças da 2.0510: nota oficial (texto em eventhubs.com). Onde a wiki ainda mostra o valor velho, vale a nota
  (`tools/golpes-oficial.json`).

## Dano

A conta refaz o combo golpe a golpe, como em `2026-12-22-dano-moderno-nexus-design.md`. Ela dá os 21 valores publicados
pelas fontes, com diferença de até 1 ponto.

- Arjun: a 2.0510 não mexe em nenhum destes combos. Vale o dano publicado.
- Yasmine: o 5HP passou de 800 (200+200+400) para 900 (300×3). Os combos com 5HP foram recalculados.
- `yasmine-counter-hit-no-5lk` e `yasmine-soco-medio-no-canto` existem só desde a 2.0510: o dano é o da conta.
- `yasmine-talim-depois-do-super-2` fica sem dano, porque a fonte não publica.

## Tempos da simulação

`core/data/sf6/frames.json` não tinha os dois, e o Treino não acusava "cedo demais" nem "tarde demais" com eles. As linhas saem
da página "Data" da SuperCombo, no formato `[início, acaba, cancela, último cancelamento, solta, solta em PC, marcas]`:

- acaba = total + pausa do impacto; cancela = início + pausa do primeiro acerto; último = início + maior confirmação;
- solta = acaba + maior vantagem (0 quando a wiki não dá um número, como em Crumple e Wall Splat);
- marcas: 1 derruba, 2 derruba em PC, 4 cancela em especial ou Super, 8 emenda em fracos, 16 tem Target Combo;
- magia: acaba = total, cancela = início e não há vantagem fixa.

A mesma conta refaz 78 das 82 linhas de Ryu, Guile, Mai, Ken e Juri que têm página equivalente.

Ficaram sem tempo, para o Treino não reprovar um acerto: os `623` do Arjun (a duração muda com a altura), as posturas
(`22HK`), o `5HK~[HP]` carregado, os golpes no ar, o fim do `5HP~HP~HK` e o `214PP` da Yasmine (a 2.0510 mudou o início, e a wiki ainda
mostra o total de antes).

## Dificuldade

Uma estrela para uma sequência com um especial; duas para Drive Rush, especial OD, Super ou ligação que pede tempo certo; três para rota
com duas ou mais extensões ou que gasta quase tudo. As fontes não dão a mesma nota para todos, então o critério é do app.

## Contra-ataque não pune

O Indomitable Defense (22HK) do Arjun aparecia como punição de 3 frames na tela de punições. Ele é uma postura: só bate
se o rival atacar. O mesmo já acontecia com o Sun Veil da Ingrid, o Scutum da Marisa e o Tundra Storm do Zangief. Os
seis comandos saem das punições (`COUNTERS` em `core/src/moves.rs`) e continuam na tabela de frames.

## Fora

Os combos e o dano recalculado não foram testados dentro do jogo depois do patch.
