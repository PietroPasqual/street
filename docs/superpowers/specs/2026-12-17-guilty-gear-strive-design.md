# Guilty Gear -Strive- no Hit Confirm (rodada 1: conteúdo)

## Intenção

Quem joga Guilty Gear -Strive- (GGST) deve ter no Hit Confirm o mesmo que quem joga Street Fighter 6 tem hoje:
guia de cada lutador, combos com marcação de progresso, guia de controles e o quiz de nível. O pedido foi
"fazer com o Guilty Gear o que foi feito com o Street Fighter", com a arte oficial, em duas rodadas:

- **Rodada 1 (este documento):** o Strive abre na escolha de jogo e tem elenco, combos, controles, nível e a
  notação própria. O Treino mostra o combo, sem ler os comandos.
- **Rodada 2 (outro documento):** o Treino lê teclado, controle e hitbox com as regras do Strive.

## Objetivos

- O cartão do Strive na escolha de jogo abre (deixa de ser "em breve"). Tekken 8 continua "em breve".
- Elenco completo do Strive com retrato e rosto oficiais, resumo, pontos fortes e fracos, golpes especiais,
  Overdrives, golpes-chave, plano de jogo e combos.
- Combos com progresso, filtros e quiz de nível separados por jogo: aprender um combo do Strive não mexe no SF6.
- Comandos na notação do Strive: botões P, K, S, H, D; prefixos `c.`, `f.`, `j.`, `jc`, `dl.`; mecânicas RC
  (e YRC, PRC, RRC, BRC), FD, WA, DS, `66` (dash). Setas ou números, como no SF6.
- Guia de controles do Strive: teclado, controle/arcade stick e hitbox, com ajustes e dicas, e glossário.
- Textos que hoje dizem "Street Fighter 6", "Super Arts" ou "Clássico ou Moderno" passam a seguir o jogo escolhido.
- Nenhuma página rola além do conteúdo. O defeito da rolagem dupla foi corrigido antes desta rodada
  (texto para leitor de tela esticando a janela); as verificações passam a valer também para o Strive, para a
  página de cada lutador (sobra depois do conteúdo) e para as telas de escolha de jogo e de quiz.

## Fora do escopo (rodada 1)

- Leitura de comandos no Treino do Strive (rodada 2). Calibração de teclas/botões continua só do SF6.
- Dados de frame, hitboxes, vídeos.
- Conteúdo de Tekken 8.

## Antiobjetivos

- Combos inventados. Todo combo vem da página de combos da Dustloop do lutador (conferido na versão indicada lá);
  o que não der para conferir vai marcado como "Revisar no Training Mode" (campo `review`).
- Quebrar o SF6: progresso, nível, calibração e tudo que já funciona no SF6 continuam iguais, nas mesmas chaves.
- Misturar os jogos: lutador, combo ou guia de um jogo aparecendo no outro.

## Fontes e arte

- Conteúdo: wiki Dustloop (dustloop.com/w/GGST), lida pela API do MediaWiki. Golpes especiais e Overdrives
  vêm das seções "Special Moves" e "Overdrives" de cada página; pontos fortes e fracos partem do "ReasonsToPick";
  combos partem das tabelas `GGST-ComboTableRow` (combo, posição, dano, dificuldade, notas, versão conferida).
  Todo texto é reescrito em português do Brasil, no tom do app, sem copiar parágrafos.
- Arte: `GGST_<Nome>_Portrait.png` e `GGST_<Nome>_Icon.png` da Dustloop, convertidos para WebP como no SF6
  (retrato ≤520 px, q70; rosto 160 px, q82). README credita © ARC SYSTEM WORKS, uso sem fins comerciais, e diz
  que sai do projeto se a dona pedir — igual ao crédito da Capcom.
- Elenco: todos os lutadores jogáveis com página de combos na Dustloop (35 em dez/2026: A.B.A, Anji Mito,
  Asuka R, Axl Low, Baiken, Bedman?, Bridget, Chipp Zanuff, Elphelt Valentine, Faust, Giovanna, Goldlewis
  Dickinson, Happy Chaos, I-No, Jack-O', Jam Kuradoberi, Johnny, Ky Kiske, Leo Whitefang, Lucy, May, Millia Rage,
  Nagoriyuki, Potemkin, Queen Dizzy, Ragna the Bloodedge, Ramlethal Valentine, Robo-Ky, Sin Kiske, Slayer,
  Sol Badguy, Testament, Unika, Venom, Zato-1).

## Abordagens consideradas

1. **Conteúdo por jogo, escolhido pelo jogo atual (escolhida).** O núcleo guarda um pacote de conteúdo por jogo
   (personagens, combos, guias, notação); a interface pede o pacote do jogo escolhido. Um jogo novo é só um
   pacote novo. Custa trocar as chamadas diretas de hoje por chamadas ao pacote do jogo.
2. **Juntar tudo numa lista só, com um campo "jogo".** Menos mudança na estrutura, mas cada filtro, busca e
   contagem precisaria lembrar de filtrar por jogo; fácil vazar lutador de um jogo no outro.
3. **Um app separado para o Strive.** Isola tudo, mas duplica o app e perde a escolha de jogo que acabou de
   ser feita.

## Como funciona (decidido)

- **Escolha de jogo:** `ggst` passa a `available: true`; o cartão usa o retrato do Sol Badguy. A contagem
  "N lutadores, combos e treino" é do próprio jogo.
- **Conteúdo por jogo no núcleo:** cada jogo tem seus arquivos (`core/data/<jogo>/characters.json` e
  `devices.json`); o SF6 continua com o conteúdo atual. O pacote do jogo dá personagens, busca por id, combos,
  guias, rótulos de recurso e de Super/Overdrive e as regras de notação.
- **Recurso dos combos:** SF6 continua Sem recurso / Barra Drive / Super Art. Strive usa Sem recurso / Tensão
  (Roman Cancel ou Overdrive, que gastam a barra de Tensão). Os filtros mostram só os recursos do jogo.
  *Escolha nossa:* combos que gastam Burst (Wild Assault, BRC) ficam fora da seleção — são poucos, são para
  quem já domina o básico, e um terceiro recurso só para eles complicaria o filtro.
- **Notação:** cada jogo tem seu conjunto de botões e mecânicas. O mesmo texto de combo do SF6 continua saindo
  igual; no Strive, `c.S`, `2H`, `j.D`, `236S`, `632146H`, `RC`, `66` viram setas/botões certos.
- **Progresso por jogo:** SF6 continua em `sf6guia:progress`; Strive em `hitconfirm:progress:ggst`. O nível
  do quiz fica no progresso de cada jogo, então escolher o Strive pela primeira vez faz o quiz do Strive.
  "Trocar jogo" troca o progresso em uso; nada de um jogo se perde ao ir para o outro.
  *Escolha nossa:* a preferência setas/números fica no progresso de cada jogo; o progresso novo de um jogo
  começa com a preferência que estava em uso, para quem escolheu números no SF6 já abrir o Strive em números.
- **Arte por jogo:** `ui/art/<jogo>/portraits/<id>.webp` e `ui/art/<jogo>/icons/<id>.webp` (o SF6 muda para
  `ui/art/sf6/...`). O teste de arte confere os dois jogos: cada lutador tem retrato e rosto, sem sobras, WebP,
  dentro dos limites de tamanho.
- **Textos por jogo:** rodapé do menu ("Conteúdo de referência: <jogo>, <versão>. Confira no Training Mode."),
  título "Super Arts"/"Overdrives", "Clássico ou Moderno?" só no SF6 (*escolha nossa:* o Strive não tem
  esquema simplificado de controles, então a seção não aparece nele; os guias de teclado, controle e hitbox
  já cobrem a comparação), legenda da tabela de especiais e a frase da lista de personagens.
- **Treino no Strive (rodada 1):** escolhe o combo e mostra os comandos grandes, com uma frase curta dizendo
  que a leitura dos comandos do Strive chega na próxima versão. Atalhos e calibração do SF6 não aparecem.
- **Conteúdo de cada lutador do Strive:** mesmo formato do SF6. Entre 2 e 4 combos por lutador, ao menos um
  fácil sem recurso; dificuldade 1/2/3 a partir de Very Easy–Easy / Medium / Hard–Very Hard da Dustloop;
  `difficulty` do lutador a partir da avaliação da comunidade (marcada como escolha nossa). `patch` = versão
  conferida na Dustloop.

## Deixado para quem constrói

- Texto exato de resumo, pontos fortes/fracos, plano de jogo e dicas de combo (português, tom do app).
- Cor de cada lutador do Strive (cor do traje principal; contraste AA com texto branco no cartão).
- Os dois combos finais de cada lutador entre os da Dustloop, seguindo as regras acima.
- Ajustes e dicas do guia de controles do Strive.
