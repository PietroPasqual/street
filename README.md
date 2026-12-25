# Hit Confirm

Aplicativo desktop gratuito e offline de apoio para **Street Fighter 6**, **Tekken 8**, **Guilty Gear -Strive-**, **Granblue Fantasy Versus: Rising**, **2XKO** e **BlazBlue: Central Fiction**: guias de personagens, escada de combos com marcação de progresso, referências de controle e uma tela de **Treino** com leitura em tempo real de teclado, controle ou hitbox enquanto você joga.

> **Aviso de projeto independente de fã:** o Hit Confirm é um projeto gratuito, sem fins comerciais e sem vínculo, patrocínio ou endosso da Capcom, da Bandai Namco Entertainment, da Arc System Works, da Cygames ou da Riot Games. Todas as marcas e personagens pertencem aos seus respectivos titulares. Os retratos e ícones em `ui/art/` são imagens oficiais obtidas nas wikis da comunidade (SuperCombo, Dustloop e 2XKO Wiki) e no site oficial do Tekken 8 apenas para fins informativos e sem fins lucrativos; caso qualquer detentor de direitos solicite, os arquivos serão removidos imediatamente (o app já tem uma [forma sem arte oficial](#forma-sem-arte-oficial)). Todo o código, a identidade visual e a interface são próprios. O nome vem do termo dos jogos de luta para *confirmar que o golpe acertou antes de completar o combo*.

## Visão geral por jogo

| Jogo | Elenco e combos | Modo simplificado | Treino com leitura de inputs | Referência de dados |
| :--- | :--- | :--- | :--- | :--- |
| **Street Fighter 6** | 32 lutadores · 329 combos | Clássico e Moderno | Sim (teclado, XInput, Gamepad, simulação de frames e janela compacta) | Temporada 4 (SuperCombo, dez/2026) |
| **Tekken 8** | 43 lutadores · 483 combos | Padrão Tekken (`1 2 3 4`) | Sim (os mesmos aparelhos, com just frames; sem simulação de frames) | Wavu Wiki (versão por lutador) |
| **Guilty Gear -Strive-** | 35 lutadores · 369 combos | Clássico e NEXUS | Sim (gatlings, especiais e Roman Cancel; sem simulação de frames) | Ver. 2.04 / Battle 5.04 (Dustloop; NEXUS pela lista oficial de comandos) |
| **Granblue Fantasy Versus: Rising** | 43 lutadores · 463 combos | Só um controle: o Treino aceita o comando técnico e o simples (Skill + direção) | Sim (Triple Attack, especiais e Raging Strike; sem simulação de frames) | Dustloop (versão por lutador) |
| **2XKO** | 18 campeões · 197 combos, só do próprio campeão (sem parceiro) | Só um controle: o jogo já não tem meia-lua | Sim (especiais com direção, Supers, golpe segurado e super pulo; sem simulação de frames) | 2XKO Wiki (data da página de cada campeão) |
| **BlazBlue: Central Fiction** | 36 lutadores · 325 combos | Só o controle técnico (o Stylish Mode fica de fora) | Sim (especiais, Rapid Cancel, Crush Trigger e Overdrive; sem simulação de frames) | Dustloop (data da página de cada lutador) |

## Começo rápido

1. **Escolha o jogo e o seu nível:** na primeira abertura, selecione Street Fighter 6, Tekken 8, Guilty Gear -Strive-, Granblue Fantasy Versus: Rising, 2XKO ou BlazBlue: Central Fiction e responda (ou pule) as 3 perguntas rápidas de nível (*Iniciante*, *Intermediário* ou *Avançado*). O nível apenas ajusta a fileira *"Para o seu nível"* no Início, sem esconder conteúdo.
2. **Configure o jogo em janela sem bordas** (no SF6: *Opções → Gráficos → Modo de exibição*) para permitir que a janela compacta fique por cima do jogo.
3. **Abra o Treino:** escolha um lutador e um combo, clique em **Calibrar teclas e botões** para espelhar exatamente o que você usa no jogo e ative a **Janela compacta**.
4. **Pratique em tempo real:** cada passo acende em verde ou vermelho com o motivo exato da falha (direção faltando, botão errado, carga curta, cedo ou tarde demais). Ao fechar 10 acertos seguidos, o app oferece marcar o combo como aprendido.

## Recursos principais

### Escada de combos e situações

- **Progressão estruturada:** cada lutador nos seis jogos possui de 6 a 12 combos organizados de **Fácil** a **Difícil** (meta de 4 por degrau quando a wiki possui rotas completas). No Tekken 8, o Panda compartilha as rotas do Kuma por dividirem o moveset. No Granblue, dez lutadores têm zero ou um combo **Difícil**, porque a wiki não traz mais do que isso; nos combos em que ela não diz a dificuldade (ou só descreve a ligação no texto do golpe), o nível é uma estimativa nossa. No 2XKO, nove campeões têm zero ou um combo **Difícil** pelo mesmo motivo, e a Senna tem só um **Médio**; algumas rotas não têm dano na wiki, e o app deixa o número de fora. No BlazBlue, a Taokaka e a Izanami têm um só combo **Fácil**, a Litchi tem um **Difícil** e o Terumi não tem nenhum; onde a wiki não marca a dificuldade, ela é uma estimativa nossa, e 116 rotas estão sem dano porque a wiki não o informa.
- **Filtro por situação:** todo combo indica quando usar (*Confirmação*, *Punição*, *Anti-aéreo*, *Counter Hit*, *Canto*, *Pulando* ou *Parede* no Tekken) com uma frase curta de contexto e dica separada de execução.
- **Notação flexível:** o menu alterna entre **Setas**, **Números** e **Botões** (os botões do Xbox, do PlayStation ou do teclado no lugar das siglas, seguindo a calibração do Treino). No modo Setas, movimentos completos viram um símbolo único — meia-lua (`236`, `214`), meia-volta (`41236`, `63214`), Shoryuken (`623`, `421`), giro (`360`, `720`) e comandos `qcf`/`hcb` do Tekken — com o nome do movimento ao passar o mouse.
- **Botões padrão e próximas atualizações:** a tela **Controles** traz os padrões de fábrica para teclado, controle (Xbox / PlayStation, ex.: `RB / R1`) e hitbox, com as listas do Moderno (SF6) e do NEXUS (Strive) e as ações de mais de um botão (Drive Rush, Drive Reversal, Roman Cancel, Burst, agarrões). O quadro **Próximas atualizações** no Início resume anúncios oficiais de temporadas e patches (em `upcoming`, no `devices.json` de cada jogo).

### Frames, punição e quiz (Street Fighter 6)

- **Tabela de golpes:** início, ativo, recuperação e vantagem de cada golpe, com o que mudou no último patch destacado ao lado do valor antigo.
- **O que pune:** escolha o golpe do rival, ou digite a desvantagem, e veja os golpes e combos que chegam a tempo.
- **Okizeme:** a partir da vantagem da queda, o que fazer para o próximo golpe já estar ativo quando o rival levanta.
- **Plus, Safe ou Punível?:** um quiz de um golpe por vez, com a explicação na resposta.

Os números vêm da wiki [SuperCombo](https://wiki.supercombo.gg) e vão dentro do app: nada é consultado durante o uso.

### Fichas de matchup, replays e os seus combos

- **Fichas de matchup:** lembretes para reler antes da luta, a sua resposta a cada golpe do rival e replays (código do CFN ou link do YouTube com o momento). Abrem com `Ctrl+K` (*"contra ken"*) ou pela página do lutador. É você quem escolhe o rival: o app não olha o jogo.
- **Meus combos:** na página do lutador, escreva as suas rotas, treine e troque com outras pessoas num arquivo JSON. O app confere cada combo do arquivo antes de aceitar.

### Janela, busca rápida, notas e visual Arena 2.0

- **Janela própria e tela cheia:** no app desktop, a barra da janela é o placar de uma luta. O nome da tela fica onde o jogo põe o relógio, e a vida do P2 cai a cada combo que você aprende. Arraste para mover, dê dois cliques para maximizar e use **`F11`** (ou o botão) para a tela cheia, onde a barra volta quando o mouse encosta no topo. Na primeira vez o app abre maximizado; depois, como você o deixou.
- **Telas que preenchem a janela:** em janela larga, Combos, Treino, a página do lutador, Controles e Fichas se dividem em colunas; em 1440p e 4K, tudo cresce junto.
- **Peças próprias:** botões, listas, caixas de marcar, controles deslizantes, dicas, barras de rolagem e diálogos são desenhados pelo app (`ui/styles/controls.css` e `ui/styles/window.css`), por cima do elemento de verdade, então o teclado e o leitor de tela continuam funcionando. O que está escolhido acende na cor do jogo.
- **Paleta de comandos (`Ctrl+K`):** busca instantânea por lutadores, golpes, mecânicas (*Drive Rush*, *Punish Counter*, *Tornado*, *Roman Cancel*), telas, ajustes e troca de jogo sem tirar a mão do teclado. No Treino, se o `Ctrl` estiver calibrado como botão de jogo, ele continua funcionando como golpe.
- **Gaveta de notas e legenda:** guarda notas pessoais por lutador e explica as siglas do combo aberto sem interromper a leitura do Treino (`Esc` fecha).
- **Identidade Arena 2.0:** temas dedicados por jogo (ciano/âmbar no SF6, violeta/ouro no Tekken 8, carmesim/laranja no Strive, ouro claro/azul no Granblue, limão/roxo no 2XKO, azul/carmim no BlazBlue) em `ui/styles/tokens.css`, com contraste, tamanhos de letra e cantos verificados automaticamente por `core/tests/theme.rs` e suporte a alto contraste do Windows (`forced-colors`).
- **Disciplina de GPU:** animações contínuas pausam após 3 segundos sem comando (`idle`) e podem ser desativadas completamente via **Desempenho máximo** ou pela preferência de movimento reduzido do sistema.

## Treino com leitura de inputs

### Janela compacta, cliques passam e atalhos

A janela compacta fica sempre por cima do jogo sem roubar foco, revela os botões de controle apenas ao passar o mouse e reabre na última posição salva para cada modo:

- **Treino (`560 × 110`):** passo atual ampliado, próximos passos, sequência de acertos e linha com o motivo do erro.
- **Luta (`220 × 36`):** um selo parado, `Gravando · 3 momentos`. Durante a luta o app só grava os seus comandos: sem som, sem dica e sem dizer o que saiu ou quebrou. Golpes soltos não contam (um momento só vale ao passar do primeiro golpe) e o lado P1/P2 é detectado automaticamente pelos seus comandos.
- **Cliques passam para o jogo:** permite clicar através da janela compacta direto no jogo atrás dela. Só ativa depois que o sistema reserva o atalho global `Ctrl+Shift+H` para devolver os cliques à janela com segurança.

| Atalho | Ação |
| :--- | :--- |
| `F2` | Troca o lado da tela P1 / P2 (apenas no modo Treino) |
| `F3` | Ouve o ritmo do combo, em cliques no tempo dos golpes (apenas no modo Treino) |
| `F4` | Pausa ou retoma a leitura de inputs |
| `F6` | Alterna entre **Treino** e **Luta**; ao sair da Luta, a revisão fica pronta |
| `F7` | Esconde a janela compacta sem parar a leitura |
| `F8` | Próximo combo (ou sorteia outro no modo Misturar); parado enquanto há momentos gravados na Luta |
| `F9` | Zera a conta da sessão atual ou, na Luta, descarta a gravação (não apaga o histórico diário) |
| `F10` | **Pegou no jogo:** aceita e salva o tempo da última tentativa |
| `F11` | Entra e sai da tela cheia, em qualquer tela (não vale na janela compacta) |
| `Ctrl+Shift+H` | Devolve os cliques à janela compacta quando *Cliques passam* está ligado (atalho global fixo) |
| `H`, `Y` | No SF6: Drive Parry (`MP+MK`) e Drive Impact (`HP+HK`) |
| `P`, `Ç` | No Tekken 8: Heat (`2+3`) e Rage Art |

Com exceção de `F11` e `Ctrl+Shift+H`, todos os atalhos podem ser recalibrados para teclado ou controle. Como o jogo também recebe o aperto, prefira teclas ou botões sem função durante a partida.

### Revisão da luta e diário

**Encerrar e revisar** (ou `F6`) para a gravação e abre a **Revisão da luta** no Treino:

- **O que mais quebrou:** quantos combos saíram e o passo que mais falhou, com o motivo.
- **Um cartão por momento:** o tempo da gravação, o lado da tela, o que você apertou (com os frames entre os golpes), o que aconteceu e como corrigir. **Treinar só este trecho** abre o combo no trecho e no lado em que ele quebrou, e **Ouvir o ritmo deste passo** toca os cliques.
- **Diário das lutas:** se quiser, anote o rival, o resultado e o que aconteceu, e guarde. Ficam as 100 lutas mais novas.

A gravação é de um combo por vez: para trocar, encerre ou descarte (`F9`). A revisão guarda os 120 momentos mais novos e some quando o app fecha; só o diário e o histórico ficam salvos. O app lê os seus comandos, não a tela: ele não sabe se o golpe acertou o rival.

### Ferramentas de prática

- **Guia de configuração do Training Mode:** no SF6, **Como deixar o jogo para treinar** mostra os ajustes do Modo de Treinamento em duas etapas (execução com boneco parado e decisão com defesa aleatória), usando os nomes oficiais em português do [manual da Capcom](https://game.capcom.com/manual/SF6/pt-br/ps5/page/8/6) e referências da comunidade para opções de boneco.
- **Resumo da sessão e gargalo:** compara acerto entre P1 e P2 e aponta automaticamente o passo onde o combo mais quebra a partir de 3 tentativas (ex.: *"Passo 2: 33% de acerto no lado P2"*).
- **Ritmo e metrônomo (`F3`):** exibe as linhas **Ritmo** e **Você** com espera estimada em frames (`frames.json` da SuperCombo ou seu último acerto confirmado com `F10`) e modo **Mais devagar** (metade da velocidade).
- **Trecho, Misturar e Confirmação:** **Trecho** isola 2 golpes (incluindo o passo gargalo) sem afetar o histórico; **Misturar os que já sei** alterna combos aprendidos; **Confirmação** treina a reação (*Acertou* vs. *Defendeu*) medindo seu tempo de resposta em frames.
- **Zona morta e teste de drift:** na calibração, meça se a alavanca se mexe sozinha e ajuste a zona morta de 5% a 80%. Só ela decide quanto a alavanca precisa andar para a direção contar (de fábrica, 50%).
- **Histórico e revisão:** salva acertos diários de Treino e Luta e destaca combos parados há 7 dias ou mais em **Para revisar** no Início. Tudo fica armazenado localmente e entra no arquivo de backup.

### Como o juiz e a simulação funcionam

- **Simulação frame a frame (só no SF6):** usa `core/data/sf6/frames.json` (buffer de 4 frames, Counter Hit, Punish Counter e Drive Rush) para diferenciar **Cedo demais** (*o jogo ignora e permite apertar de novo*), **Tarde demais** (*o rival defende ou a janela de cancelamento fechou*) e **Na beirada** (*passa com aviso*). O golpe acerta um **rival invisível**, que fica parado e só se mexe quando apanha: apertar antes de o golpe anterior acabar, emendar direto um golpe com espera (`dl.`) ou chegar depois de ele levantar reprova; com ele caindo, passa com aviso. A distância nunca reprova. Onde não há frame data confirmado (ar, após Super, pulo ou corrida), só reprova o que com certeza saiu cedo e compara com o seu próprio ritmo após 5 acertos.
- **Fidelidade aos comandos (SF6):** janela de `30 ms` para botões simultâneos (`PP`, `KK`), filtro de *double-tap* (`120 ms`), consumo único de movimentos (`236` já usado não vale para o golpe seguinte), atalhos de Shoryuken (`323`/`636`, `121`/`414`), medição de tempo de carga por lutador, regra de Drive Rush Cancel (falha com trás segurado; aviso com baixo segurado) e **SOCD Neutral** (padrão SF6/CPT: cima + baixo = neutro, alterável para *Cima vence* na calibração).
- **Tekken 8:** confere o botão exato (`1+2` é outro golpe), a direção no aperto, `ws`/`iws`/`wr`/`ss` e os movimentos. Os *just frames* são medidos quando a [Wavu Wiki](https://wavu.wiki) dá uma janela que os comandos mostram: o elétrico (`df` e `2` no mesmo frame), `df+3:4`, `OTG.d+4:1`, `FC.df+1:4`, `f:b+2` e `f,f,F:2+4`. Nos outros o app confere a ordem e avisa.
- **Guilty Gear -Strive-:** confere gatlings, especiais, Overdrives (com os atalhos `6246` e `426`), sequências (`5HH`), a ordem dos golpes de carga e o Roman Cancel (três botões de ataque, sem o `D`). Cima + baixo = cima, como no jogo.
- **Granblue Fantasy Versus: Rising:** confere o Triple Attack (no segundo e no terceiro golpe `L`, `M` e `H` valem igual), especiais, Skybound Arts, sequências (`214M~M`) e o Raging Strike (`M+H`). Cada especial vale pelo movimento ou pelo comando simples do lutador, e a corrida pode sair no botão de Dash.
- **2XKO:** confere a direção de cada especial, os Supers (`S1` ou `S2` com `L`, `M` ou `H`), o Ultimate (`S1+S2`), o agarrão (`M+H`), as continuações (`5S1~S1`), o super pulo (baixo e cima) e se o golpe segurado (`2[S1]`) não foi só um toque.
- **BlazBlue: Central Fiction:** confere especiais, Distortion Drives, sequências (`214A~214D`), o Rapid Cancel (`A+B+C`), o Crush Trigger (`A+B`, e se o carregado `[CT]` não foi só um toque), o Overdrive e o Exceed Accel (`A+B+C+D`), o agarrão (`B+C`) e o pulo alto. No teclado, `J`, `K`, `L` e `U` são sugestão do app: a tabela de fábrica do PC não foi encontrada, então calibre com as teclas que você usa no jogo.
- **Cedo ou tarde no Tekken, no Strive, no Granblue, no 2XKO e no BlazBlue:** o app não tem os frames destes jogos; fora dos just frames, o tempo é comparado só com o seu próprio ritmo, depois de 5 acertos ou do `F10`.
- **Painel ao vivo e áudio opcional:** exibe a alavanca e os botões pressionados em tempo real com os frames desde o golpe anterior; o botão **Som** ativa três timbres curtos via Web Audio API (passo certo, combo fechado e erro). No modo Luta nada toca.

## Fair play, privacidade e limites técnicos

- **100% externo ao jogo:** o Hit Confirm **nunca** lê a memória do jogo, **nunca** modifica arquivos do jogo, **nunca** injeta DLLs e **nunca** envia comandos ou macros para o jogo. Ele apenas observa os eventos do seu próprio teclado ou controle, exatamente como um overlay de input display.
- **Leitura global restrita:** no desktop, o hook de teclado só fica ativo enquanto você está na tela de **Treino** e filtra exclusivamente as teclas calibradas. Ao sair da tela (ou recarregar com `F5`), o leitor desliga. (Antivírus podem gerar falso positivo em executáveis não assinados com captura global de teclado.)
- **Offline por padrão:** nenhuma telemetria é enviada. A única conexão opcional é uma consulta diária à API pública do GitHub Releases para avisar sobre novas versões — sem download automático e desativável via `Ctrl+K` (*"aviso de versão nova"*).
- **Limitações conhecidas:**
  - **Tekken 8, Guilty Gear -Strive-, Granblue Fantasy Versus: Rising, 2XKO e BlazBlue: Central Fiction:** corridas, pulos, posturas soltas, quanto tempo um golpe é segurado e o tempo de carga do Strive e do Granblue não são conferidos. As recargas do Granblue também não: o app não sabe se um especial já voltou. No 2XKO, o app vê se o botão foi segurado, mas não se foi pelo tempo certo, nem se o Limit Strike, a barra ou a lanterna estavam prontos; e os combos com o parceiro ficam de fora. No BlazBlue, o app não sabe se há Heat, Overdrive ou recurso do lutador guardado (como a Magatama do Hakumen). **Confirmação** não existe no Tekken, porque a notação não diz o que cancela.
  - **DualSense, DualShock 4 e DirectInput no Windows:** lidos em segundo plano pelos relatórios HID do próprio controle, só leitura, sem driver. Num controle genérico, os botões seguem a ordem do aparelho: calibre antes de usar. Se um programa como o HidHide esconde o controle, o app também não o vê.
  - **Condições de partida:** estados internos do jogo (Counter Hit, Punish Counter, distância) aparecem tracejados como *"não verificado"*, pois o app não lê a memória do jogo.

## Dados salvos, backup e migração do SF6 Guia

Quem usava a versão anterior (**SF6 Guia**, em Electron ou Rust) mantém automaticamente os combos aprendidos e a calibração na primeira abertura. Todos os dados ficam no `localStorage` local:

| Chave | Conteúdo | Entra no backup? |
| :--- | :--- | :--- |
| `hitconfirm:jogo` | Jogo selecionado | Sim |
| `sf6guia:progress` | Progresso, nível, notas e preferências do SF6 | Sim |
| `hitconfirm:progress:tekken8` | Progresso, nível e notas do Tekken 8 | Sim |
| `hitconfirm:progress:ggst` | Progresso, nível e notas do Guilty Gear -Strive- | Sim |
| `hitconfirm:progress:gbvsr` | Progresso, nível e notas do Granblue Fantasy Versus: Rising | Sim |
| `hitconfirm:progress:2xko` | Progresso, nível e notas do 2XKO | Sim |
| `hitconfirm:progress:bbcf` | Progresso, nível e notas do BlazBlue: Central Fiction | Sim |
| `hitconfirm:historico` | Histórico diário de Treino e Luta + tempos confirmados (`F10`) | Sim |
| `hitconfirm:diario` | Diário das lutas (as 100 mais novas) | Sim |
| `sf6guia:bindings` | Calibração de teclas, botões e atalhos do SF6 | Sim |
| `hitconfirm:bindings:tekken8`, `hitconfirm:bindings:ggst`, `hitconfirm:bindings:gbvsr`, `hitconfirm:bindings:2xko`, `hitconfirm:bindings:bbcf` | A calibração dos outros jogos | Sim |
| `hitconfirm:hud` | Modo, opacidade, desempenho máximo, iniciais no lugar dos retratos e posição da janela compacta | Sim |
| `hitconfirm:socd`, `hitconfirm:socd:tekken8`, `hitconfirm:socd:ggst`, `hitconfirm:socd:gbvsr`, `hitconfirm:socd:2xko`, `hitconfirm:socd:bbcf` | Regra SOCD escolhida em cada jogo (`neutral` ou `up`) | Sim |
| `hitconfirm:fichas` | Fichas de matchup: lembretes, respostas e replays | Sim |
| `hitconfirm:combos` | Os combos que você escreveu ou importou | Sim |
| `hitconfirm:zona-morta` | Zona morta da alavanca | Sim |
| `hitconfirm:versao` | Preferência e última data de checagem de nova versão | Não |
| `sf6guia:importado` | Marca interna de migração concluída do Electron | Não |

> Ao desinstalar o **SF6 Guia** antigo em Rust nas configurações do Windows, **não marque "apagar os dados do aplicativo"**, pois ele compartilha o mesmo diretório de dados (`br.sf6guia.app`) com o Hit Confirm.

## Arquitetura e desenvolvimento

Todo o projeto é escrito em Rust:

- `core/` (`sf6-core`) — dados dos jogos (`core/data/`), notação, filtros, progresso, backup, simulação (`sim.rs`), juiz do SF6 (`judge.rs`), dos outros jogos (`route.rs`, com os parsers em `tekken.rs`, `strive.rs`, `granblue.rs`, `xko.rs` e `blazblue.rs` e os botões em `layout.rs`), modo Luta (`fight.rs`), revisão (`review.rs`), diário (`diary.rs`), frame data (`moves.rs`, `quiz.rs`), fichas (`sheets.rs`) e combos próprios (`own_combos.rs`), sem dependência de interface.
- `ui/` (`sf6-ui`) — frontend em [Leptos](https://leptos.dev) compilado para WebAssembly via [Trunk](https://trunkrs.dev).
- `src-tauri/` (`sf6-guia`) — casca desktop em [Tauri 2](https://tauri.app) (WebView2 no Windows / WebKitGTK no Linux), captura global de teclado (`WH_KEYBOARD_LL` no Windows, `rdev` no Linux/macOS), leitura de controles (`XInput` e HID no Windows, `gilrs` no resto), a janela sem a barra do sistema (`window.rs`, com a posição guardada em `placement.rs`) e janela compacta.

> **Nota sobre nomes internos:** os pacotes `sf6-core`, `sf6-ui`, `sf6-guia` e o identificador `br.sf6guia.app` em `src-tauri/tauri.conf.json` mantêm o prefixo original de propósito para preservar o diretório de dados e a migração automática de quem instalou o antigo *SF6 Guia*.

### Rodar localmente

Requer Rust estável com alvo `wasm32-unknown-unknown`, Trunk e Tauri CLI:

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk tauri-cli --locked
cargo tauri dev                              # abre o aplicativo desktop
trunk serve --config ui/Trunk.toml           # apenas a interface no navegador (http://localhost:1420)
```

No Linux (Ubuntu/Debian), instale antes as dependências do WebKitGTK e periféricos (incluindo `libevdev-dev` para leitura de controles):

```bash
sudo apt-get install -y libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev libudev-dev libxtst-dev libevdev-dev
```

### Forma sem arte oficial

No app, `Ctrl+K` > **Mostrar iniciais no lugar dos retratos** troca toda a arte oficial pelas iniciais na cor do lutador. Para gerar um instalador que nem leva os arquivos de `ui/art/`:

```bash
cargo tauri build --config src-tauri/tauri.sem-arte.conf.json
trunk build --release --config ui/Trunk.sem-arte.toml   # só a interface
```

### Testes

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p sf6-ui --target wasm32-unknown-unknown -- -D warnings
cargo test --workspace                          # núcleo, aparência dos temas e casca desktop
npm ci && xvfb-run -a npx playwright test       # interface no navegador (Playwright)
cargo build -p sf6-guia --release --features tauri/custom-protocol
xvfb-run -a sh -c 'openbox & node tests/desktop/desktop.mjs'   # app desktop real (requer tauri-driver e openbox)
```

### Dados da wiki

`tools/golpes.py` baixa as páginas de frame data da SuperCombo e gera `core/data/sf6/moves.json`, comparando com a versão anterior ao patch. Só roda quando alguém quer atualizar os dados; o app não o usa.

### Build e publicação (Windows)

```bash
cargo tauri build   # gera target/release/bundle/nsis/Hit Confirm_x.y.z_x64-setup.exe
```

O instalador NSIS não possui assinatura digital paga, então o Windows SmartScreen pode exibir um aviso na primeira execução (*Mais informações → Executar assim mesmo*). Se o Windows não tiver o WebView2, o instalador baixa.

As imagens do instalador ficam em `src-tauri/instalador`: `lateral.bmp` (164 × 314, boas-vindas e conclusão), `topo.bmp` (150 × 57, telas do meio) e o ícone do desinstalador. Cada push no GitHub também roda os testes e gera o `.exe` em **Actions → Testes e build Windows → Artifacts**.

Para publicar uma nova versão:

1. Atualize `version` para o mesmo número em `Cargo.toml` e `src-tauri/tauri.conf.json`.
2. Com tudo na branch `main`, execute **Actions → Publicar versão → Run workflow** no GitHub (ou envie a tag com o mesmo número: `git tag vX.Y.Z && git push origin vX.Y.Z`). O workflow valida a paridade das versões, roda os testes, gera o instalador e cria a Release automaticamente.
