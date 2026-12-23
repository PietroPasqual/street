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

## Dificuldade

Uma estrela para uma sequência com um especial; duas para Drive Rush, especial OD, Super ou ligação que pede tempo certo; três para rota
com duas ou mais extensões ou que gasta quase tudo. As fontes não dão a mesma nota para todos, então o critério é do app.

## Contra-ataque não pune

O Indomitable Defense (22HK) do Arjun aparecia como punição de 3 frames na tela de punições. Ele é uma postura: só bate
se o rival atacar. O mesmo já acontecia com o Sun Veil da Ingrid, o Scutum da Marisa e o Tundra Storm do Zangief. Os
seis comandos saem das punições (`COUNTERS` em `core/src/moves.rs`) e continuam na tabela de frames.

## Fora

Os combos e o dano recalculado não foram testados dentro do jogo depois do patch.
