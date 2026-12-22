# Visual "fliperama de rua à noite" — design

> **Histórico.** Descreve uma versão anterior do app, em Electron, React e TypeScript. O app de hoje é todo em Rust (Leptos na
> interface, Tauri 2 na casca) e atende Street Fighter 6, Tekken 8 e Guilty Gear -Strive-. Para o estado atual, veja o `README.md`.


## Intenção
O app funciona, mas o visual está chapado e sem graça (roxo escuro liso, um único destaque amarelo, caixas planas iguais).
O usuário quer mais personalidade, **sempre pensando no uso**: o app continua sendo consultado rápido e aberto ao lado
do jogo durante o treino.

## Metas
- Tema "fliperama de rua à noite": asfalto escuro com textura sutil e brilho neon nos cantos.
- Painéis e cards com cantos chanfrados (como barras de vida de jogo de luta) e profundidade (sombra, borda luminosa).
- Botões dos comandos com volume, como botões de fliperama reais (LP, MK…), mantendo cores soco/chute.
- **Início**: o ↓↘→ + P acende em sequência; abaixo, o progresso do jogador (combos aprendidos, último personagem visto) e os atalhos.
- **Personagens**: cards maiores com faixa diagonal na cor do lutador e progresso de combos de cada um.
  **Página do lutador**: banner grande na cor dele com o nome enorme.
- **Treino**: placar estilo jogo de luta; "Acertou!" entra com animação curta; barra enche até os 10 seguidos.

## Não-metas
- Mudar navegação, conteúdo ou o que cada tela faz.
- Arte, foto, sprite ou logo da Capcom (projeto de fã): o estilo vem de cor, tipografia, forma e movimento.

## Anti-metas (seria fracasso mesmo funcionando)
- Ficar mais difícil de ler ou de achar as coisas.
- Contraste abaixo do atual (texto mantém WCAG AA).
- Animação que distrai durante o treino ou pisca sem ser o resultado da tentativa.
- Janela compacta poluída.

## Restrições
- Animações curtas (≤ 250 ms nas interações; a sequência do ↓↘→ P do Início pode ser um laço lento) e desligadas com
  `prefers-reduced-motion`.
- Textos e posições da navegação continuam onde estão; tamanhos de texto iguais ou maiores.
- Offline, sem novas dependências pesadas; CSP atual (`style-src 'self' 'unsafe-inline'`, `img-src 'self' data:`).
- Os testes e2e existentes seguem passando (eles usam papéis e nomes acessíveis, não classes).

## Abordagens
1. **Reestilizar com CSS e pequenos ajustes de componentes** (escolhida): tokens novos em `styles.css`, texturas por
   gradiente/SVG inline em data URI, `clip-path` para chanfros, animações CSS. Zero dependências novas, cabe na CSP.
2. Biblioteca de animação (ex.: Framer Motion): transições mais ricas, mas dependência a mais para efeitos que CSS resolve.
3. Fundo animado em canvas/WebGL: mais impacto, mas custa CPU com o jogo aberto e distrai — contra o "pensando no uso".

## Decidido
- Tema, metas e regras de uso acima, aprovados pelo usuário ("Pode seguir com o fliperama de rua à noite").
- Progresso no Início: combos aprendidos (total e por personagem) e último personagem visto (novo dado salvo localmente).

## Para quem implementa
Paleta exata, intensidade do neon, formato dos chanfros, tipografia de apoio e como desenhar o banner do lutador sem arte.
