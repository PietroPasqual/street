# Escada de combos e "quando usar" — desenho

## Intenção

O usuário pediu "mais combos indo de simples a avançados e dando ideias de como aplicá-los", nos dois jogos, começando pelo SF6.
Leitura (confirmada): o app vira um caminho de evolução — o jogador domina os fáceis, sobe para os médios e difíceis, e sabe **em que momento da luta** cada combo entra.

Hoje:
- SF6: 59 combos (25 Fácil, 33 Média, 1 Difícil); Lily sem nenhum, 8 lutadores com um só.
- Strive: 139 combos, 133 marcados Fácil, nenhum Difícil (o mapeamento da dificuldade da Dustloop achatou tudo em 1).
- Cada combo tem uma linha `tip` que mistura execução e aplicação; não há situação de uso nem filtro por ela.

## Objetivos

1. **Escada por lutador**: todo lutador dos dois jogos tem pelo menos 2 combos Fácil, 2 Média e 2 Difícil (no máximo 9 no total; *decisão minha*: 9 e não 8 para caber quem já tem 5, como o Sol).
2. **Quando usar**: todo combo tem uma **situação** (etiqueta) e uma frase **"Quando usar"**.
3. Na tela: etiqueta e frase no card do combo; filtro **Situação** na página Combos; combos do lutador em ordem Fácil → Média → Difícil.

## Não objetivos

- Leitura de comandos do Strive no Treino (rodada própria, depois).
- Vídeos e frame data.
- Combos com Burst (WA/BRC) no Strive — continuam fora, como na rodada do Strive.

*Decisão minha*: combos que gastam várias barras Drive, SA2/SA3 ou a Tensão inteira **entram** quando a wiki lista — é deles que saem os difíceis.
- Mudar o visual do app.

## Anti-objetivos

- **Nada inventado**: todo combo vem da SuperCombo (SF6) ou da Dustloop (Strive), como os atuais. A frase "Quando usar" é nossa, mas tem que bater com a nota/posição/arranque da wiki.
- **Não perder progresso**: combos atuais mantêm o id (`lutador-slug(nome)`) e nenhum é removido. Podem mudar dificuldade, situação, frase e dica; *decisão minha*: o comando e o dano também podem ser corrigidos para a rota atual da wiki quando for o mesmo combo (mesmo arranque e mesma ideia), porque o id vem do nome.
- Nenhuma notação que o glossário do jogo não explique (o teste do Strive já cobra isso; o SF6 ganha o mesmo teste).

## Regras

**Dificuldade** (rótulo da wiki → app): Very Easy / Easy → Fácil (1); Medium → Média (2); Hard / Very Hard → Difícil (3). Combos atuais são regraduados pela wiki quando ela tiver o mesmo combo; senão ficam como estão.

**Situação** — enum único para os dois jogos, rótulos em português:
| valor | rótulo | quando |
|---|---|---|
| `confirmacao` | Confirmação | golpe da pressão que acertou (leves, poke) |
| `punicao` | Punição | rival errou ou teve golpe inseguro bloqueado (arranque pesado, Punish Counter) |
| `anti_aereo` | Anti-aéreo | começa acertando quem pulou |
| `counter` | Counter Hit | arranque que pede Counter/Punish Counter/CH |
| `canto` | Canto | só funciona com o rival no canto |
| `pulo` | Pulando | começa com golpe no ar (jump-in) |

*Decisões minhas*: são 6 valores (o `pulo` entrou porque as wikis e os combos atuais têm muitos arranques no ar). Punish Counter conta como **Punição**; Counter Hit é o acerto no meio do golpe do rival (frame trap). Drive Impact e Perfect Parry contam como Punição. Arremessos e meaties não entram na escada.

Cada combo tem exatamente uma situação: a que define o arranque (canto vence as outras quando a wiki restringe ao canto).

**Recurso**: SF6 — Drive > 0 → Barra Drive, Super > 0 → Super Art (Super vence); Strive — RC ou Overdrive → Tensão. Igual ao que já existe.

**Frase "Quando usar"**: uma frase curta, prática, em português, no máximo ~120 caracteres. Ex.: "Depois de bloquear um Shoryuken, ou quando o rival aperta botão pesado de longe."
A `tip` continua, agora só para execução ("aperte o Hadoken logo depois da rasteira").

## Abordagens consideradas

1. **Escrever os combos à mão a partir da memória** — rápido, mas fere o anti-objetivo "nada inventado". Descartada.
2. **Extrair das wikis com os scripts que já existem (Dustloop) e um novo para a SuperCombo, curar e escrever as frases** — escolhida: mesmo caminho do Strive, combos verificáveis, dificuldade vem pronta da wiki.
3. **Mostrar a wiki dentro do app** — fere "Tudo offline" e o visual. Descartada.

## O "como" já decidido

- Dados: `core/data/sf6/characters.json` e `core/data/ggst/characters.json` ganham, por combo, `situation` e `when`.
- Core: `Combo` ganha `situation: Situation` e `when: String`; `ComboFilter` ganha `situation: Option<Situation>`; rótulo via `situation_label`.
- UI: card do combo mostra a etiqueta e "Quando usar: …"; Combos ganha o select "Situação" (Qualquer + 6); página do lutador ordena por dificuldade (estável).
- Ordem: primeiro o modelo + UI (com os combos atuais preenchidos), depois o SF6 lutador a lutador, depois o Strive.
- Scripts de extração e caches ficam no scratchpad (conteúdo baixado é não confiável), User-Agent genérico "hit-confirm-art/1.0".
- Testes: escada 2/2/2 e máximo 9 por lutador; todo combo com situação e frase; ids atuais preservados; glossário cobre a notação nos dois jogos; e2e do filtro Situação e da ordem na página do lutador; rolagem continua passando.

## Deixado para quem constrói

- Qual combo da wiki entra em cada degrau (preferir os mais citados, do arranque mais comum, sem notas de "patch antigo").
- Redação exata das frases.
- Se a wiki não tiver 2 combos difíceis para algum lutador: registrar como decisão e completar com o próximo nível disponível.
