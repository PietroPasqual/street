# SF6 Guia — aplicativo desktop de apoio ao Street Fighter 6

> **Histórico.** Descreve uma versão anterior do app, em Electron, React e TypeScript. O app de hoje é todo em Rust (Leptos na
> interface, Tauri 2 na casca) e atende Street Fighter 6, Tekken 8 e Guilty Gear -Strive-. Para o estado atual, veja o `README.md`.


## Intenção
Ajudar jogadores de Street Fighter 6 (principalmente iniciantes e intermediários) a evoluir:
configurar bem o controle, entender cada personagem e treinar combos. Aplicativo para PC
(Windows como alvo principal), conteúdo mantido pelo dono do projeto em arquivos versionados.

## Objetivos
- **Configurações** por tipo de controle: teclado, controle (gamepad/arcade stick) e hitbox (leverless).
  Layout de botões recomendado (diagrama próprio), SOCD, Clássico x Moderno, dicas práticas.
- **Personagens**: grade com o elenco (base + Anos 1–3). Página de cada um: arquétipo, dificuldade,
  pontos fortes/fracos, golpes especiais com comando, 3 golpes-chave, plano de jogo.
- **Combos**: lista filtrável por personagem, dificuldade e recurso (sem recurso, Drive, Super).
  Comando exibido em setas ou notação numérica (alternável), dano aproximado e dica de execução.
  Marcar "já consigo fazer" — salvo localmente.
- Funciona offline.

## Não-objetivos (fase 1)
- Contas, envio de conteúdo pela comunidade, sincronização na nuvem.
- Frame data completo de todos os golpes.
- Leitura de inputs do controle em tempo real / treino interativo.

## Anti-objetivos
- Usar arte, sprites, vídeos ou logos da Capcom. Todo visual é próprio (ícones, diagramas, notação).
- Conteúdo errado apresentado como certo: entradas não conferidas ficam marcadas "revisar no Training Mode".

## Restrições
- Conteúdo em JSON tipado no repositório, fácil de editar sem tocar na interface.
- Valores de dano/frames mudam com patches: cada personagem guarda a versão do jogo de referência.

## Abordagens consideradas
1. **Electron + React + TypeScript + Vite** (escolhida). Ecossistema web completo, empacota para
   Windows com electron-builder, a interface pode ser testada no navegador. Instalador maior (~80 MB).
2. **Tauri + React**: binário pequeno, mas exige Rust + WebView2 e não compila para Windows a partir
   deste ambiente Linux com facilidade.
3. **App nativo (C#/WPF)**: experiência Windows nativa, mas sem reaproveitar nada de web e sem
   teste fácil fora do Windows.
O usuário pediu app para PC e deixou a tecnologia comigo; Electron foi escolha minha.

## Decisões do usuário
- Jogo: Street Fighter 6. Plataforma: aplicativo para PC, não site.
- Conteúdo escrito/mantido pelo dono (sem comunidade na fase 1).

## Decisões minhas (a revisar)
- Tema escuro inspirado em fliperama, tipografia forte, cores de acento por personagem.
- Persistência local via `localStorage` do renderer (combos dominados, preferência de notação).
- Navegação por barra lateral: Início, Configurações, Personagens, Combos.
- Elenco do Ano 3 com conteúdo básico marcado "revisar".

## Deixado para quem implementa
- Estrutura interna de componentes, estilo exato, scripts de build.
