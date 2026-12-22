# Botões vivos — design (curto)

> **Histórico.** Descreve uma versão anterior do app, em Electron, React e TypeScript. O app de hoje é todo em Rust (Leptos na
> interface, Tauri 2 na casca) e atende Street Fighter 6, Tekken 8 e Guilty Gear -Strive-. Para o estado atual, veja o `README.md`.


## Intenção
O usuário achou os botões "feios, sem graça e com vibe de site dos anos 2000". Vale para os dois tipos:
- **teclas dos comandos** (setas e LP/MP/HP/LK/MK/HK, inclusive o ↓↘→ P grande do Início): degradê de vidro e cúpula com reflexo = estética web 2.0;
- **botões de ação** (Continuar, Treinar, Marcar como aprendido, Estou do lado direito, Pausar leitura, Janela compacta, Setas/Números): pílulas de contorno fino, quase sem resposta ao clique.

Objetivo: um sistema de botão próprio, vivo e moderno, que combine com o tema "fliperama de rua à noite" sem atrapalhar o uso.

## Referências (pesquisa)
Apps atuais (Linear, Raycast, Discord, Duolingo, clientes de jogo) e listas de tendência 2026: cor chapada com fio de luz no topo
em vez de degradê de vidro; botão que afunda numa base grossa ao apertar; resposta visível e rápida ao hover/clique.

## Abordagens
1. **Botão com base que afunda (escolhida pelo usuário).** Cor chapada + base de 4 px mais escura; hover sobe 1 px e acende;
   apertar afunda na base. Remete a botão de fliperama físico, com resposta clara.
2. Vidro fosco/"liquid glass": moderno, mas lê mal sobre o fundo com textura e gasta GPU ao lado do jogo.
3. Só contorno neon: barato, mas continua "sem graça" e parecido com o que já existe.

## Design aprovado
**Botões de ação** — uma família `.btn` com três níveis:
- `--primary`: amarelo (`--sign`) com texto escuro; um por tela no máximo.
- `--secondary`: roxo do painel com borda viva; estado ligado (`aria-pressed=true`) vira a cor de destaque com texto escuro.
- `link`: continua só texto (Zerar, Limpar filtros, Voltar).
- Canto pouco arredondado (6 px), fonte display, base de 4 px escura (`box-shadow` sólido, sem desfoque);
  hover: sobe 1 px e clareia; `:active`: desce 3 px e a base some; transição ≤ 120 ms.
- O seletor Setas/Números segue a mesma linguagem (trilho escuro, opção ativa como botão primário).

**Teclas dos comandos** — sem degradê nem reflexo:
- seta: quadradinho claro chapado com base de 3 px;
- golpe: círculo chapado; força continua legível sem cor: leve = anel colorido em fundo escuro, médio = cor a 45 % com anel,
  pesado = cor cheia com letra escura; base de 3 px na cor escurecida.
- No Treino, o aperto mais recente no histórico "afunda" uma vez (≤ 150 ms), como se a tecla tivesse sido apertada.

## Restrições
- Contraste AA dos textos dos botões; foco visível; `prefers-reduced-motion` desliga deslocamentos e animações;
  `forced-colors` mantém bordas; nomes acessíveis inalterados (os e2e dependem deles); sem dependências novas.

## Fica com o construtor
Tons exatos das bases (escurecer a cor por `color-mix` com preto), tamanhos finos de padding.

## Rodada 2 — mais ousado (pedido do usuário depois de ver o antes/depois)
O usuário achou a primeira rodada parecida demais com o antes quando vista parada e pediu "mais ousado". Aprovado seguir as três
sugestões: teclas com cara de botão de controle de verdade, cor nos botões secundários e mais destaque no botão principal.

**Teclas dos comandos**
- Golpe = botão de fliperama visto de cima, chapado: aro externo escuro na cor do golpe + disco interno; maiores (2.4 rem) e base de 4 px.
  Leve = aro com miolo escuro; médio = miolo na cor a 55 %; pesado/qualquer = miolo na cor cheia, letra escura.
- Seta = tecla clara maior (2.4 rem de altura) com base de 4 px.
- Início: o laço do ↓↘→ P passa a "apertar" cada tecla (desce e volta), só com `transform`/`opacity` — some o brilho por
  `filter`, que custava CPU sem parar.

**Botões de ação**
- Maiores (fonte 1.15 rem, padding maior) e base de 5 px.
- `--primary` amarelo ganha brilho neon em volta (mais forte no hover): o principal da tela salta à vista.
- `--go` (novo): ciano chapado com letra escura, para a ação de ir treinar ("Treinar").
- `--learn` desligado: roxo com borda e base verdes; ligado: verde cheio.
- `--secondary` (toggles do Treino): roxo com borda viva; ligado = amarelo.

Restrições da primeira rodada continuam (AA, foco, movimento reduzido, alto contraste, nomes acessíveis, janela compacta 620×340).
