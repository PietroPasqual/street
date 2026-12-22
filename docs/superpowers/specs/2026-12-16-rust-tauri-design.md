# SF6 Guia em Rust — design

> **Histórico.** É o plano da passagem de Electron e React para Rust, já feita. "O app hoje", neste texto, é a versão antiga. O app
> atual se chama Hit Confirm e atende três jogos: veja o `README.md`.


## Intenção

O usuário pediu: "refazer tudo em Rust", "tanto para otimizar quanto para poder ser rápido", "da maneira que achar que fique melhor".
O app hoje é Electron + React + TypeScript (~2.900 linhas + dados). O Electron leva um Chromium inteiro: instalador ~80 MB, muita RAM.
O objetivo é o mesmo app — mesmas telas, mesmo visual de fliperama, mesmo comportamento — escrito em Rust, menor e mais leve.

## Metas

- Toda a lógica e toda a interface em Rust:
  - núcleo puro (`core/`): notação, filtros, progresso, dados, leitor de inputs, juiz, ligações de teclas;
  - interface (`ui/`): Leptos (CSR) compilado para WebAssembly;
  - casca desktop (`src-tauri/`): Tauri 2, com teclado global, controle e janela compacta em Rust.
- Mesmo visual: o `styles.css` atual é reaproveitado sem mudar o desenho. As fontes viram arquivos locais.
- Mesmo comportamento: os testes atuais são a especificação.
  - Os testes de lógica (vitest) viram testes `cargo test` com os mesmos casos.
  - Os testes de tela (Playwright, navegador) continuam rodando contra a versão WebAssembly servida como site estático, sem mudar o que verificam.
- Mais leve: instalador de poucos MB, menos RAM, nenhum laço rodando parado.

## Não-metas

- Não muda conteúdo (personagens, combos, guias) nem textos.
- Não muda o desenho.
- Não lê a memória do jogo, nunca. Só o teclado e o controle do próprio jogador.
- Sem arte, sprites ou logos da Capcom.

## Anti-metas (falhou mesmo que funcione)

- Visual diferente do aprovado.
- Progresso salvo do jogador perdido: a chave `sf6guia:progress` e `sf6guia:bindings` no localStorage continuam iguais e no mesmo formato JSON.
- Treino que só lê o controle com o app em foco (o jogo fica em foco durante o treino).

## Abordagens consideradas

1. **Tauri + interface React** — só a casca em Rust. Leve, mas não é "tudo em Rust".
2. **Tauri + Leptos (escolhida)** — tudo em Rust, CSS reaproveitado, testes de tela reaproveitados. O WebView do sistema (WebView2 no Windows) desenha a tela.
3. **Rust puro (egui/Slint)** — o mais leve, mas o desenho teria de ser refeito e ficaria diferente. Fere a anti-meta do visual.

O usuário deixou a escolha comigo; eu recomendei a 2 e ele mandou seguir.

## Como fica

### Núcleo (`core/`, crate `sf6-core`)
- Porta 1:1 dos módulos TS: `notation`, `filters`, `progress`, `input::{types, direction, recorder, combo, judge, bindings}`, `keymap` (nome de tecla do hook → `KeyboardEvent.code`), `bridge` (validação da lista de teclas que a interface manda para o leitor global: até 48 nomes `^[A-Za-z0-9]{1,31}$`).
- Dados: os arquivos TS de personagens e guias viram `core/data/*.json` (convertidos uma vez por script), embutidos com `include_str!` e lidos com serde uma vez só.
- Sem dependência de navegador ou de Tauri: testável com `cargo test`.

### Interface (`ui/`, crate `sf6-ui`)
- Leptos 0.8 (CSR), compilado com Trunk.
- Mesmo HTML: classes, papéis ARIA, rótulos e `data-testid` iguais aos de hoje, porque o CSS e os testes de tela dependem deles.
- Mantém tudo o que a branch de leveza/usabilidade fez:
  - atalhos 1–5;
  - o Treino abre no último combo;
  - Espaço/Enter só apertam botão focado pelo Tab;
  - relógio só durante a tentativa;
  - controle consultado só com controle conectado;
  - vários controles somados.
- Fala com a casca por `window.__TAURI__` (`withGlobalTauri`). Sem a casca (navegador, testes), funciona só com o teclado da página e a API de gamepad do navegador, como hoje fora do Electron.

### Casca desktop (`src-tauri/`, crate `sf6-guia`)
- Janela 1280×800, mínimo 720×560, título "SF6 Guia", fundo `#16132a`.
- Comandos:
  - `keyboard_start(codes) -> {ok, error?}` e `keyboard_stop()`: leitor global com `rdev`. Só repassa as teclas pedidas, ignora repetição automática, manda o evento `keyboard:key {code, down, at}` (`at` em ms desde 1970).
  - `set_compact(on)`: 620×340, mínimo 360×220, sempre por cima. Ao sair, volta ao tamanho de antes.
  - `pads_start()` e `pads_stop()`: controle com `gilrs`, numa thread que dorme até chegar evento. Manda `pads {at, pads:[{name, buttons, axes}]}` só quando algo muda, no mapeamento padrão do navegador (botões 0–15, eixos 0–3, Y para baixo positivo).
- Recarregar a página (início de carregamento) desliga o leitor global, o controle e a janela compacta, como fazia o Electron.
- Permissões mínimas: só os comandos do app e ouvir eventos. CSP igual à de hoje.

### Controle no Windows
- O backend padrão do gilrs no Windows (Windows.Gaming.Input) só entrega input com uma janela do app em foco. Por isso a casca usa o backend **XInput**, que lê com o jogo em foco, mas só reconhece controles tipo Xbox.
- A interface continua lendo também pela API de gamepad do WebView, que reconhece DualShock/DualSense e outros, enquanto a janela está visível (por exemplo, na janela compacta por cima do jogo).
- As duas leituras são somadas (`merge_pads`, botão em qualquer uma conta). O mesmo controle visto pelas duas não gera evento dobrado, porque o diff é feito sobre o resultado somado.

### Testes
- `cargo test -p sf6-core`: todos os casos dos testes vitest de lógica, dados, progresso, tema (contraste lido do CSS) e keymap.
- Playwright (web): os specs atuais, com o servidor trocado para "Trunk build + servidor estático na porta 4173". O Node fica só como ferramenta de teste.
- Desktop: o spec do Electron é substituído por testes da casca. A lógica da casca (validação, estado da janela compacta, mapeamento de botões do gilrs, filtro de teclas e repetição) é testada em `cargo test`. Um teste de ponta a ponta liga o app de verdade sob Xvfb com `tauri-driver` (WebDriver) e confere título, navegação, ponte e janela compacta.
- O teste "só o Treino mantém o app acordado em segundo plano" sai: o Tauri não tem esse controle no Windows/Linux, e a nova casca não precisa dele. Teclado e controle chegam por eventos do Rust com a hora em que aconteceram, e a interface parada não tem nenhum timer rodando.

### Empacotamento
- `cargo tauri build`: NSIS no Windows, AppImage/deb no Linux.
- O workflow do GitHub Actions passa a rodar `cargo test` e a gerar o instalador Windows com Tauri.

### O que sai
- `src/` (React), `electron/`, `vite.config.ts`, `tsconfig.json`, os testes vitest e as dependências Electron/React/Vite.
- Só depois de os testes Rust e de tela passarem.

## Deixado para quem constrói

- Estrutura interna dos componentes Leptos, desde que o HTML final seja o mesmo.
- Como converter os dados TS para JSON (script descartável).
- Versões exatas das crates (as estáveis mais novas: Leptos 0.8, Tauri 2, gilrs 0.11, rdev 0.5).
