# Hit Confirm

**Hit Confirm** é um aplicativo para PC de apoio ao **Street Fighter 6**, ao **Tekken 8** e ao **Guilty Gear -Strive-**:
configurações de teclado, controle e hitbox, guia dos personagens (especiais, supers, plano de jogo) e
combos para treinar, com marcação de progresso, e uma tela de **Treino** que lê o seu teclado, controle
ou hitbox enquanto você joga e mostra onde o combo quebrou (por enquanto, só no Street Fighter 6).
Funciona offline; a internet só serve para o aviso de versão nova, que dá para desligar.

> Projeto de fã, gratuito e sem vínculo com a Capcom, a Bandai Namco ou a Arc System Works. Os retratos e rostos dos
> lutadores do Street Fighter 6 (em `ui/art/sf6`) são arte oficial, © CAPCOM, obtida na wiki SuperCombo e
> usada sem fins comerciais; se a Capcom pedir, elas saem do projeto. Os retratos e rostos dos lutadores do
> Guilty Gear -Strive- (em `ui/art/ggst`) são arte oficial, © ARC SYSTEM WORKS, obtida na wiki Dustloop e
> usada sem fins comerciais; se a dona pedir, elas saem do projeto. Os retratos e rostos dos lutadores do
> Tekken 8 (em `ui/art/tekken8`) são arte oficial, © Bandai Namco Entertainment Inc., obtida no site oficial
> do jogo (tk8.tekken-official.jp) e usada sem fins comerciais; se a dona pedir, elas saem do projeto.
> Todo o resto do visual é próprio. O nome vem do termo dos
> jogos de luta para "confirmar que o golpe acertou antes de completar o combo", que é o que o Treino ajuda a praticar.

## Escolha de jogo e quiz de nível

Na primeira abertura o app pergunta qual jogo você joga: **Street Fighter 6**, **Tekken 8** ou
**Guilty Gear -Strive-**. Depois vêm três
perguntas rápidas que dão o seu nível (Iniciante, Intermediário ou Avançado). O nível só muda a fileira
de lutadores sugeridos no Início ("Para o seu nível"); nada fica escondido. Dá para pular o quiz, refazê-lo
ou trocar de jogo pelo menu. A escolha fica salva em `hitconfirm:jogo` e o nível junto do progresso.

## Botões padrão e próximas atualizações

A tela **Controles** mostra as teclas e os botões de fábrica de cada jogo. No teclado vêm as teclas padrão
(no SF6, as do Clássico). No controle cada linha traz o botão do Xbox e, depois da barra, o do PlayStation
(por exemplo, `RB / R1`). No SF6 as dicas também trazem o padrão do Moderno; no Strive, os atalhos de Dash e
Roman Cancel aparecem como ajuste sugerido, porque não vêm de fábrica.

O Início de cada jogo tem um quadro **Próximas atualizações** com os anúncios oficiais (lutadores, temporadas e
patches) e a data em que foram conferidos; o botão "Ver novidades e o que muda nos combos" abre a lista completa
e avisa que um patch pode mudar dano, frames e rotas. Os textos ficam em `upcoming`, no `devices.json` de cada jogo.

## Setas e meias-luas

O menu tem **Mostrar comandos em: Setas ou Números**. Nas setas, um movimento inteiro vira um desenho só:
meia-lua (`236`, `214`), meia-volta (`41236`, `63214`), Shoryuken (`623`, `421`) e giro (`360`, `720`). O `qcf`
e o `hcb` do Tekken também aparecem desenhados. `236236` mostra duas meias-luas, e direções soltas (`22`,
carga `[4]6`) continuam em setas. Passar o mouse mostra o nome do movimento.

## Escada de combos

Cada lutador, nos três jogos, tem uma escada de 6 a 12 combos que sobe de **Fácil** a **Difícil**, com pelo
menos dois de cada degrau (Fácil, Média e Difícil). São 305 combos no Street Fighter 6, tirados da wiki
SuperCombo, 483 no Tekken 8, da Wavu Wiki, e 367 no Strive, da Dustloop. A meta é chegar a uns 12 por
lutador (quatro de cada degrau); quando a página da wiki não tem mais rotas completas, o lutador fica com o
que ela tem. No SF6 e no Strive o grau segue a marcação da wiki; onde a página marca menos de dois combos como
difíceis (Manon, Dee Jay, Dhalsim, A.K.I., Alex, Asuka, Queen Dizzy) o lutador fica com o que a wiki tem. A Wavu
não marca dificuldade, então no Tekken o grau é escolha nossa, pelo tamanho e pela execução da rota (Kunimitsu
tem um só combo difícil). Na página do
lutador a escada aparece em ordem.

Todo combo também diz **quando usar**: uma etiqueta de situação (Confirmação, Punição, Anti-aéreo,
Counter Hit, Canto, Pulando ou, no Tekken, Parede) e uma frase curta, como "Quando o c.S pega um botão do rival". A lista de
Combos filtra por situação, e a dica do card fica só com a execução.

## Tekken 8

O Tekken 8 tem o mesmo guia, adaptado ao jogo:

- **43 lutadores** com resumo, pontos fortes e fracos, Heat Engagers, Rage Art e Heat Smash, golpes-chave e
  plano de jogo.
- **483 combos**, tirados das páginas de combos da [Wavu Wiki](https://wavu.wiki/t/Main_Page) e reescritos em
  português. Cada lutador mostra o mês da página da Wavu em que os combos foram conferidos. A página do Panda
  na Wavu tem um combo só; como os dois dividem o moveset, o Panda usa as rotas do Kuma.
- Notação do Tekken: direções em letras (`df`, `b`, `uf`), botões 1 e 2 (socos) e 3 e 4 (chutes) com cores
  próprias, direção em maiúscula para segurar (`F`, `B`) e `:` para golpes de frame exato (`df+1:4`). As
  posturas e mecânicas (`FC.`, `WS`, `T!`, `H.`, `ZEN.`, `EWGF`…) estão no glossário.
- Filtro de combos por **Heat** e pela situação **Parede**; guias de teclado, controle e hitbox com 1, 2, 3 e 4.
- O progresso fica em `hitconfirm:progress:tekken8`.
- O **Treino** do Tekken, como o do Strive, só mostra o combo escolhido em tamanho grande por enquanto.

## Guilty Gear -Strive-

O Strive tem o mesmo guia do SF6, com o conteúdo dele:

- **35 lutadores** com resumo, pontos fortes e fracos, especiais, Overdrives, golpes-chave e plano de jogo.
- **367 combos**, todos tirados das tabelas de combos da wiki [Dustloop](https://www.dustloop.com/wiki/index.php?title=GGST)
  e reescritos em português; combos com Burst (Wild Assault, BRC) ficam de fora. Referência atualizada para a
  **Ver. 2.04 (Battle 5.04, 11/12/2026)**; cada lutador mostra a versão em que os combos foram conferidos.
- Botões do Strive (P, K, S, H e D) com cores próprias, filtro de combos por **Tensão** e guias de teclado,
  controle e hitbox com a comparação entre **Clássico** e **NEXUS** (controle simplificado da Ver. 2.04).
- O menu lateral alterna todos os combos entre **Clássico** e o modo simplificado do jogo (**Moderno** no SF6,
  **NEXUS** no Strive).
- O progresso de cada jogo fica separado (`sf6guia:progress` e `hitconfirm:progress:ggst`); a preferência entre
  setas e números passa para o jogo novo na primeira vez.
- O **Treino** do Strive, por enquanto, só mostra o combo escolhido em tamanho grande; a leitura dos comandos
  chega numa próxima versão. Use o Training Mode do jogo.

## Busca, notas e avisos

- **Ctrl+K** abre a busca em qualquer tela com menu: lutadores, golpes, combos por mecânica (Drive Rush, Punish
  Counter, Tornado, Roman Cancel…), telas, ajustes e troca de jogo, tudo pelo teclado. A mecânica escolhida vira o
  filtro **Mecânica** da tela Combos. Se o Ctrl estiver calibrado para o jogo, no Treino ele continua sendo golpe.
- A gaveta **Notas e legenda** guarda as suas notas de cada lutador e explica as siglas do combo na tela. Ela abre
  ao lado do Treino sem parar a leitura; em janela estreita, passa por cima. **Esc** fecha.
- Copiar um combo ou marcá-lo como aprendido mostra um aviso no canto, que some sozinho.

## Visual

Identidade própria, "Arena 2.0": transmissão de torneio com placar de fliperama. Cada jogo tem o seu tema: ciano e
âmbar no Street Fighter 6, violeta e ouro no Tekken 8, carmesim e laranja no Strive. A página do lutador é um palco
com o retrato oficial, o elenco lembra uma tela de seleção de personagem e cada combo é uma fita de teclas na cor do
botão, com um desenho diferente para cancelar, linkar e emendar. As cores ficam todas em `ui/styles/tokens.css`, e
`core/tests/theme.rs` calcula o contraste do texto nos três temas.

O movimento fica no que está sendo treinado: um feixe corre no passo da vez, os contadores rolam e a barra P1 ↔ P2
acende a cada acerto. Depois de 3 segundos sem comando o feixe para. Com o movimento reduzido do sistema, ou com
**Desempenho máximo** ligado (na busca ou em Calibrar teclas e botões), nada se mexe.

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
   (o padrão é o mesmo do teclado do SF6 no Clássico: W A S D, U I O socos, J K L chutes; o Espaço também vale como cima).
4. Faça o combo no Training Mode. Cada passo acende verde ou vermelho, com o motivo do erro
   (direção faltando, botão errado, demora entre golpes). Com 10 acertos seguidos, o app oferece
   marcar o combo como aprendido.

A janela compacta tem dois modos, trocados no botão **Treino / Luta** ou com **F6**:
- **Treino** (560 × 110): o passo da vez ampliado, os seguintes, quantos seguidos e uma linha com o motivo do erro.
- **Luta** (360 × 44): o combo e a conta, como "3 de 5". Golpe solto não conta: a tentativa só vale quando você passa
  do primeiro golpe. O lado da tela sai dos seus comandos, sem F2. O resultado fica aceso por 2 segundos.

Os botões da janela só aparecem com o mouse em cima, e qualquer outra parte dela serve para arrastar. Cada modo reabre
onde você o deixou. A transparência e o **Desempenho máximo** ficam em Calibrar teclas e botões.

| Tecla | O que faz |
|---|---|
| F2 | Troca o lado da tela (só no Treino) |
| F3 | Ouvir o ritmo do combo |
| F4 | Pausa a leitura |
| F6 | Treino / Luta |
| F7 | Esconde a janela compacta, sem parar a leitura |
| F8 | Próximo combo |
| F9 | Zera a conta |
| F10 | Pegou no jogo: o tempo da última tentativa passa a valer, mesmo que o app tenha reprovado |
| H, Y | Drive Parry (MP+MK) e Drive Impact (HP+HK) num botão só |

Todas podem ser recalibradas, também para um botão do controle. O jogo recebe o mesmo aperto, então escolha para os
atalhos um botão que não faça nada nele.

### Treinar por situação

No Treino, **Situação** deixa na lista só os combos de punição, canto, anti-aéreo e assim por diante. No Street Fighter 6,
**Como deixar o jogo para treinar** diz as opções do Modo de Treinamento para o combo aberto, em duas partes: primeiro a
execução, com o boneco parado, e depois a decisão, com o boneco variando. Os nomes em português vêm do
[manual da Capcom](https://game.capcom.com/manual/SF6/pt-br/ps5/page/8/6). O manual não descreve as opções do boneco: essas
vêm de guias da comunidade ([1](https://note.com/pinogane/n/n651caa6c902e?hl=en),
[2](https://note.com/rokujokazuma/n/nfc9210d3577e?hl=en),
[3](https://clip.dor.gg/en/blog/street-fighter-6-training-mode)) e aparecem com o nome em inglês entre aspas.

O **Resumo da sessão** compara o acerto dos dois lados da tela e mostra, passo a passo, onde o combo quebra. Com três
tentativas num passo ele já aponta o **gargalo**, com o lado: "Passo 2: 33% de acerto no lado P2". "Zerar" ou trocar
de combo começa outra conta.

### Ouvir e ver o ritmo

A linha **Ritmo**, embaixo dos passos, mostra em que momento cada golpe cai, e a linha **Você**, os seus. Antes de tentar,
cada passo diz quantos frames esperar: "ritmo 31f". **Ouvir o ritmo** (F3) toca um clique por golpe e acende o passo;
**Mais devagar** toca na metade da velocidade. O som do ritmo não depende do botão **Som**.

Os tempos vêm de um acerto que você confirmou com F10 ou, sem ele, dos dados de frames da
[SuperCombo](https://wiki.supercombo.gg/w/Street_Fighter_6) (dezembro de 2026, em `core/data/sf6/frames.json`). Marca
tracejada é aproximada: a wiki não tem o número ou a rota depende de um pulo, de uma corrida ou de um atraso.

### Um trecho, combos misturados e confirmação

- **Trecho** repete só dois golpes do combo (ou um pouco mais, quando eles dependem do anterior). O passo apontado como
  gargalo ganha o botão **Treinar só este trecho**. Não conta no histórico do combo.
- **Misturar os que já sei** sorteia entre os combos do lutador marcados como aprendidos ou com 10 seguidos em algum dia. Troca
  a cada acerto ou a cada dois erros seguidos; F8 sorteia outro. Misturar costuma ajudar a fixar em estudos de laboratório; o
  efeito em jogo de luta é incerto.
- **Confirmação** treina a decisão, sem o jogo: comece o combo e, quando o primeiro golpe encostaria, aparece **Acertou**
  (termine) ou **Defendeu** (segure), ao acaso. O app mede a sua reação em frames. Ele sorteia porque não vê a tela: com o
  jogo, use o boneco com defesa aleatória, como explica o guia de cada combo.

### Cedo, tarde e histórico

No Street Fighter 6, o app refaz cada tentativa por dentro com os tempos dos golpes no jogo, para o erro daqui ser o erro de
lá. Nada disso aparece na tela, só o resultado:

- **Cedo demais** (mais de 4 frames antes de o golpe anterior acabar), o jogo ignora o aperto, e o app também: dá para
  apertar de novo. Se nada mais vier, o motivo é "Cedo: 7f antes, o jogo ignora".
- **Tarde demais**, o golpe sai mas o rival já se defende: "Tarde: 8f depois, não pega mais". Num cancelamento:
  "Tarde: 4f depois, não cancela".
- **Na beirada**, vale, com o aviso "No limite: no jogo pode não sair".
- Esbarrar num botão no meio de um golpe que não emenda em nada não quebra o combo.

Counter Hit, Punish Counter e Drive Rush entram na conta. Ela não opina sobre atraso com o rival no ar, depois de Super ou
Drive Impact, com pulo ou corrida no meio, nem quando a wiki não tem o número. Se o app reprovar um combo que você viu pegar,
aperte **Pegou no jogo** (F10): aquele tempo passa a valer.

Onde não há esses números, o app compara com o seu próprio ritmo, a partir de 5 acertos, e avisa a partir de 5 frames de
diferença: "Passo 2 cedo: 7f antes do seu costume". Depois de um acerto confirmado com F10, a comparação é com ele, em
qualquer combo. Isso é só um aviso: a tentativa continua valendo.

O **Histórico deste combo** guarda por dia os acertos do Treino e da Luta e a melhor série, e "Zerar" não o apaga. Combos
parados há uma semana ou mais aparecem no Início, em **Para revisar**. Tudo fica só neste computador e entra no backup.

O botão **Som** liga três sons curtos: clique no passo certo, acorde no combo fechado e um grave no erro.

Para conferir a leitura num olhar, o **painel ao vivo** embaixo do combo acende a alavanca e os botões que
estão apertados, mesmo com a leitura pausada. Cada golpe certo mostra os frames desde o anterior e, ao lado,
os do seu último acerto, para você ver se adiantou ou atrasou.

Como o juiz lê:
- Num golpe de dois botões (`PP`, `KK`), espera até 30 ms pelo segundo antes de julgar.
- Cada movimento vale para um golpe só: um `236` já usado, mesmo na tentativa anterior, não serve para o seguinte.
- Se você erra e já recomeça do primeiro golpe, a tentativa quebrada conta e a nova é lida desde o começo.
- Depois de especial, pulo, Drive Impact ou Super, dá mais tempo para o próximo golpe, por causa da animação.
- Cancelar um golpe tem o limite do próprio golpe. Sem esse número, 24 frames no fraco, 30 no médio e 36 no forte.
- Cancelar um golpe em Drive Rush pede neutro ou frente: com trás segurado, o passo falha
  ([anúncio de julho de 2023](https://www.shacknews.com/article/136299/street-fighter-6-sf6-rashid-update-drive-rush-cancel)).
  Com baixo segurado o passo vale e recebe um aviso, porque não achamos fonte oficial sobre isso.
- Um golpe lento, como o 6HK do Zangief, dá mais tempo para o seguinte: o limite só corre depois que ele acaba.
- Drive Rush (depois do Parry ou cancelando um golpe), Drive Impact, Super e golpe no ar contam em qualquer ponto do
  combo. Sem um deles, a tentativa falha: "Faltou o Drive Rush".
- Golpe de carga diz quanto você segurou: "Carga curta em ←: 20 de 45 frames."
- Cima e baixo juntos dão neutro, como no SF6. Dá para trocar para "Cima vence" na calibração.

O que ele lê e o que não lê:
- Lê só o **seu** dispositivo, nunca a memória do jogo. Não sabe se o golpe acertou o rival.
- O teclado é lido mesmo com o jogo em foco, mas **só na tela de Treino e só as teclas calibradas**.
  Ao sair da tela, a leitura desliga. Antivírus podem estranhar esse tipo de leitura de teclado.
- Controles e hitboxes do tipo XInput (Xbox e compatíveis) são lidos mesmo com o jogo em foco.
  Outros controles (DualShock, DualSense) são lidos pela API de gamepad da janela.
- Condições da luta (Counter Hit, Punish Counter) e direções soltas, como uma corrida, aparecem tracejadas como
  "não verificado". O aviso no canto do passo explica o motivo.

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

As imagens do instalador ficam em `src-tauri/instalador`: `lateral.bmp` (164 × 314, boas-vindas e conclusão), `topo.bmp`
(150 × 57, telas do meio) e o ícone do desinstalador.

Cada push no GitHub também roda os testes e gera o `.exe` em **Actions → Testes e build Windows → Artifacts**.

### Publicar uma versão

1. Mude a versão em `Cargo.toml` e em `src-tauri/tauri.conf.json`: as duas têm de ser iguais.
2. Com tudo na `main`, abra no GitHub **Actions → Publicar versão → Run workflow**, deixe a `main` escolhida e confirme.
   Pelo terminal dá no mesmo enviar a etiqueta: `git tag v0.3.0 && git push origin v0.3.0`.

O workflow **Publicar versão** confere o número da versão, roda os testes, gera o instalador e cria a versão em **Releases**.

O app instalado consulta essa página no GitHub uma vez por dia, sem enviar nada sobre você além do que toda conexão mostra (o
endereço de IP). Havendo versão mais nova, um link aparece no menu. Ele não baixa nem instala nada sozinho. Para desligar,
procure "aviso de versão nova" na busca (Ctrl+K).

## Testes

```bash
cargo test --workspace                          # núcleo (dados, juiz, calibração) e casca desktop
npm install && xvfb-run -a npx playwright test  # interface no navegador (Playwright)
cargo build -p sf6-guia --release --features tauri/custom-protocol
xvfb-run -a node tests/desktop/desktop.mjs      # o app desktop de verdade (precisa do tauri-driver)
```
