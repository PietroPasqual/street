# Hit Confirm

**Hit Confirm** é um aplicativo para PC de apoio ao **Street Fighter 6** e ao **Guilty Gear -Strive-**:
configurações de teclado, controle e hitbox, guia dos personagens (especiais, supers, plano de jogo) e
combos para treinar, com marcação de progresso, e uma tela de **Treino** que lê o seu teclado, controle
ou hitbox enquanto você joga e mostra onde o combo quebrou (por enquanto, só no Street Fighter 6).
Funciona offline.

> Projeto de fã, gratuito e sem vínculo com a Capcom ou com a Arc System Works. Os retratos e rostos dos
> lutadores do Street Fighter 6 (em `ui/art/sf6`) são arte oficial, © CAPCOM, obtida na wiki SuperCombo e
> usada sem fins comerciais; se a Capcom pedir, elas saem do projeto. Os retratos e rostos dos lutadores do
> Guilty Gear -Strive- (em `ui/art/ggst`) são arte oficial, © ARC SYSTEM WORKS, obtida na wiki Dustloop e
> usada sem fins comerciais; se a dona pedir, elas saem do projeto. Todo o resto do visual é próprio. O nome vem do termo dos
> jogos de luta para "confirmar que o golpe acertou antes de completar o combo", que é o que o Treino ajuda a praticar.

## Escolha de jogo e quiz de nível

Na primeira abertura o app pergunta qual jogo você joga: **Street Fighter 6** ou **Guilty Gear -Strive-**;
**Tekken 8** aparece como "em breve" (só o nome, sem arte). Depois vêm três
perguntas rápidas que dão o seu nível (Iniciante, Intermediário ou Avançado). O nível só muda a fileira
de lutadores sugeridos no Início ("Para o seu nível"); nada fica escondido. Dá para pular o quiz, refazê-lo
ou trocar de jogo pelo menu. A escolha fica salva em `hitconfirm:jogo` e o nível junto do progresso.

## Escada de combos

Cada lutador, nos dois jogos, tem uma escada de 6 a 9 combos que sobe de **Fácil** a **Difícil**, com pelo
menos dois de cada degrau (Fácil, Média e Difícil). São 201 combos no Street Fighter 6, tirados da wiki
SuperCombo, e 274 no Strive, da Dustloop. O grau segue a marcação da wiki; onde a página marca menos de dois
combos como difíceis (Manon, Dee Jay, Dhalsim, A.K.I., Alex, Asuka, Queen Dizzy) o lutador fica com o que a
wiki tem. Na página do lutador a escada aparece em ordem.

Todo combo também diz **quando usar**: uma etiqueta de situação (Confirmação, Punição, Anti-aéreo,
Counter Hit, Canto ou Pulando) e uma frase curta, como "Quando o c.S pega um botão do rival". A lista de
Combos filtra por situação, e a dica do card fica só com a execução.

## Guilty Gear -Strive-

O Strive tem o mesmo guia do SF6, com o conteúdo dele:

- **35 lutadores** com resumo, pontos fortes e fracos, especiais, Overdrives, golpes-chave e plano de jogo.
- **274 combos**, todos tirados das tabelas de combos da wiki [Dustloop](https://www.dustloop.com/wiki/index.php?title=GGST)
  e reescritos em português; combos com Burst (Wild Assault, BRC) ficam de fora. Referência atualizada para a
  **Ver. 2.04 (Battle 5.04, 11/12/2026)**.
- Botões do Strive (P, K, S, H e D) com cores próprias, filtro de combos por **Tensão** e guias de teclado,
  controle e hitbox com a comparação entre **Clássico** e **NEXUS** (controle simplificado da Ver. 2.04).
- O menu lateral alterna todos os combos entre **Clássico** e o modo simplificado do jogo (**Moderno** no SF6,
  **NEXUS** no Strive).
- O progresso de cada jogo fica separado (`sf6guia:progress` e `hitconfirm:progress:ggst`); a preferência entre
  setas e números passa para o jogo novo na primeira vez.
- O **Treino** do Strive, por enquanto, só mostra o combo escolhido em tamanho grande; a leitura dos comandos
  chega numa próxima versão. Use o Training Mode do jogo.

## Visual

Identidade própria, "Arena": a estrutura limpa do app do Xbox para PC com a linguagem dos jogos de
luta atuais, sem copiar a arte de nenhum: a dupla rival magenta (P1) e ciano (P2), cortes na diagonal,
retícula de quadrinho nas capas dos lutadores, letra gigante nos títulos e um respingo de tinta quando
o combo sai. Tudo o que é clicável é uma placa inclinada com um filete colorido na ponta. Cada lutador
aparece com o retrato oficial na página dele, no destaque do início e nos cartões, e com o rosto no elenco
e na lista de combos.

## Como é feito

Tudo em Rust:

- `core/`: dados (personagens, combos, guias), notação, filtros, progresso salvo e a leitura dos
  inputs (histórico, direções, juiz do combo, calibração). Sem dependência de interface.
- `ui/`: a interface, em [Leptos](https://leptos.dev), compilada para WebAssembly com
  [Trunk](https://trunkrs.dev).
- `src-tauri/`: a casca desktop em [Tauri 2](https://tauri.app). Usa o WebView do sistema
  (WebView2 no Windows) em vez de levar um navegador inteiro, e lê teclado e controle com o jogo
  em foco.

## Rodar

Requer Rust estável com o alvo `wasm32-unknown-unknown`, o Trunk e o Tauri CLI:

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk tauri-cli --locked
cargo tauri dev                              # abre o aplicativo
trunk serve --config ui/Trunk.toml          # só a interface, no navegador (http://localhost:1420)
```

No Linux, instale antes as bibliotecas do WebKitGTK
(`libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev libudev-dev libxtst-dev`).

## Treino com leitura de inputs

1. Abra o SF6 em **janela sem bordas** (Opções → Gráficos → Modo de exibição), assim o app
   pode ficar por cima do jogo.
2. No app, vá em **Treino**, escolha personagem e combo e clique em **Janela compacta**.
3. Em **Calibrar teclas e botões**, deixe as mesmas teclas que você usa no jogo
   (o padrão segue o guia de teclado do app: W/Espaço A S D, U I O socos, J K L chutes).
4. Faça o combo no Training Mode. Cada passo acende verde ou vermelho, com o motivo do erro
   (direção faltando, botão errado, demora entre golpes). Com 10 acertos seguidos, o app oferece
   marcar o combo como aprendido.

Atalhos: **F2** troca o lado da tela (o combo é sempre lido com o personagem olhando para a frente)
e **F4** pausa a leitura. A tecla aparece dentro do próprio botão e acende quando ele está ligado.
Os dois podem ser recalibrados.

O que ele lê e o que não lê:
- Lê só o **seu** dispositivo, nunca a memória do jogo. Não sabe se o golpe acertou o rival.
- O teclado é lido mesmo com o jogo em foco, mas **só na tela de Treino e só as teclas calibradas**.
  Ao sair da tela, a leitura desliga. Antivírus podem estranhar esse tipo de leitura de teclado.
- Controles e hitboxes do tipo XInput (Xbox e compatíveis) são lidos mesmo com o jogo em foco.
  Outros controles (DualShock, DualSense) são lidos pela API de gamepad da janela.
- Passos como Drive Rush, Drive Impact, Super Arts e golpes no ar aparecem tracejados como
  "não verificado": o app não consegue julgar esses com segurança.

## Vindo da versão anterior

O app se chamava **SF6 Guia**. Quem usava a versão em Electron não perde nada: na primeira abertura,
o app traz os combos marcados como aprendidos e a calibração de teclas e botões. Quem instalou a versão
em Rust ainda com o nome antigo mantém tudo também (os dados ficam no mesmo lugar). Em ambos os casos,
a versão antiga aparece com o nome "SF6 Guia" em Configurações → Aplicativos e pode ser desinstalada
depois de abrir o Hit Confirm uma vez.

> Ao desinstalar o "SF6 Guia" em Rust, **não marque "apagar os dados do aplicativo"**: são os mesmos
> dados que o Hit Confirm usa (progresso e calibração).

## Gerar o instalador do Windows

```bash
cargo tauri build   # cria target/release/bundle/nsis/Hit Confirm_x.y.z_x64-setup.exe
```

O executável não é assinado, então o Windows SmartScreen pode avisar na primeira execução
("Mais informações" → "Executar assim mesmo"). Se o Windows não tiver o WebView2 (o 10 antigo),
o instalador baixa.

Cada push no GitHub também roda os testes e gera o `.exe` em **Actions → Testes e build Windows → Artifacts**.

## Testes

```bash
cargo test --workspace                          # núcleo (dados, juiz, calibração) e casca desktop
npm install && xvfb-run -a npx playwright test  # interface no navegador (Playwright)
cargo build -p sf6-guia --release --features tauri/custom-protocol
xvfb-run -a node tests/desktop/desktop.mjs      # o app desktop de verdade (precisa do tauri-driver)
```
