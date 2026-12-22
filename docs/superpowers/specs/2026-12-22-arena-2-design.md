# Hit Confirm — Redesign Visual "Arena 2.0"

> **Histórico.** Este documento orientou o visual, mas os trechos de código e as listas de arquivos dele não valem mais. O app vigente
> é Leptos/Rust com 3 jogos (Street Fighter 6, Tekken 8 e Guilty Gear -Strive-): as cores ficam em `ui/styles/tokens.css` e os
> componentes em `ui/src/components/`. Não use os exemplos daqui como base; para o estado atual, veja o `README.md`.


Documento de direção de arte, UX e especificação técnica para transformar o visual do **Hit Confirm** (desktop Tauri / WebView2 para *Street Fighter 6* e *Guilty Gear Strive*) em uma interface chamativa, memorável e com presença de **broadcast de torneio + HUD de arcade**, mantendo leveza real em jogo (`720×560`, DPI alto e overlay flutuante `F2`/`F4`).

---

## 1. Conceito Central: De "Lista Estilizada" para "Arena 2.0"

A identidade atual do Hit Confirm já tem boas sementes (cortes diagonais `clip-path`, placas `skewX` e retratos `.webp`), mas ainda se comporta visualmente como uma lista de texto com moldura escura. Para gerar impacto imediato na primeira abertura, o redesign **Arena 2.0** se apoia em quatro pilares:

1. **Atmosfera Camaleônica por Jogo (`data-game="sf6"` vs `data-game="ggst"`)**: trocar de jogo não muda apenas os dados — muda a iluminação, a paleta de energia, o acabamento das placas e o clima da interface inteira.
2. **Palco do Lutador com Presença Cinematográfica**: o retrato `.webp` deixa de ser uma miniatura tímida e assume protagonismo com recorte diagonal, aura de cor do personagem, tipografia gigante em marca d'água e faixa sutil de vidro canelado (*fluted glass*).
3. **Combos como HUD de Fliperama**: cada sequência vira uma fita tática de botões físicos iluminados, conectores de *link/cancel* legíveis em fração de segundo e barra dual **P1 ↔ P2** inspirada em barras de vida/tensão.
4. **Impacto Visual com Disciplina de FPS**: efeitos chamativos (*Border Beam*, *Liquid Metal*, *RollingNumber*, *Hit Confirm flash*) concentram-se nos momentos ativos de treino e pausam automaticamente em *idle* ou no overlay in-game para proteger a GPU do WebView2.

---

## 2. Identidade Visual Dual (SF6 vs GGST)

Definir dois temas completos via atributo `data-game` no `<html>` (carregado de forma síncrona no `<head>` para zero FOUC), usando canais `*-rgb` para transparências consistentes e `--on-accent` auditado em WCAG AA (`>= 4.5:1`).

| Token | Modo SF6 ("Metro City Broadcast") | Modo GGST ("Heavy Day Industrial") | Papel na Interface |
| :--- | :--- | :--- | :--- |
| `--bg-canvas` | `#080A0F` | `#0B0809` | Fundo profundo da arena |
| `--bg-surface` | `#111520` | `#161113` | Cards de combo e painéis |
| `--bg-elevated` | `#1A2030` | `#22191C` | Modais, Command Palette, Drawers |
| `--accent` | `#00E5FF` (Ciano Drive) | `#FF2A3C` (Carmesim Slash) | Foco principal, passo ativo, CTAs |
| `--accent-2` | `#FFB800` (Âmbar Impact) | `#FF7A00` (Laranja Tension) | Destaques metálicos, selo Dominado |
| `--accent-3` | `#FF2E93` (Magenta Overdrive) | `#E8DFD8` (Osso / Aço) | Super Arts, Overdrives e alertas |
| `--on-accent` | `#061318` | `#FFF7F7` | Texto de alto contraste sobre cor cheia |
| `--hero-glow` | Halo radial ciano + âmbar | Halo radial carmesim + brasa | Iluminação focal atrás do lutador |

### Tokens de Botões de Ataque (Leitura Instantânea)

Em vez de badges genéricos da mesma cor, cada botão recebe sua cor de arcade com anel especular e texto de contraste garantido:

- **Street Fighter 6**: `LP/LK` em azul-ciano (`#38BDF8`), `MP/MK` em âmbar (`#FBBF24`), `HP/HK` em carmesim (`#F43F5E`), `Drive Rush / Parry` em esmeralda neon (`#10B981`), `Super Art` em gradiente dourado-magenta.
- **Guilty Gear Strive**: `P` em magenta-rosa (`#EC4899`), `K` em azul (`#3B82F6`), `S` em esmeralda (`#22C55E`), `H` em vermelho-fogo (`#EF4444`), `D` em laranja (`#F97316`).
- **Passos não-verificados (Drive Rush / Super Arts)**: mantêm contorno tracejado, mas ganham ícone de aviso discreto e tooltip/drawer explicativo para o jogador entender imediatamente por que aquele passo é opcional na validação.

---

## 3. As 6 Transformações Visuais de Maior Impacto

### 3.1. Tela de Seleção de Lutadores estilo "Character Select" Vivo
- **Grid responsivo com `@container`** (adaptando automaticamente de `720×560` até monitores ultrawide sem quebrar em DPI 125%/150%).
- **Cards diagonais com `.webp` em alta presença**: retrato preenchendo o card com gradiente escuro na base para o nome do lutador em caixa alta e contador de combos dominados (`8/14`).
- **Spring Hover com Falloff (`transitions.dev`)**: ao passar o mouse sobre um lutador (entre os 35 do GGST ou o elenco do SF6), o card focado salta `translateY(-4px) scale(1.03)` com borda acesa na cor do jogo, enquanto os vizinhos recuam suavemente para `opacity: 0.72` — recriando a sensação física de uma tela de seleção de personagem.

### 3.2. Stage Banner Cinematográfico do Lutador
No topo da página do personagem, substituir o cabeçalho simples por um **Palco Hero**:
- **Watermark tipográfica gigante** atrás do retrato (nome do personagem em display condensado com `opacity: 0.05` e contorno fino).
- **Retrato `.webp` em recorte `clip-path` diagonal** com halo focal luminoso e uma **faixa sutil de vidro canelado (*fluted glass*)** em CSS puro (`repeating-linear-gradient`) criando profundidade editorial de torneio.
- **Eyebrow Pill de contexto** (`SF6 · CLÁSSICO · 14 COMBOS`) + barra de domínio do lutador + controles segmentados em **Liquid Metal** (`Setas / Números`, `Clássico / Moderno`, `Notas Pessoais`).

### 3.3. Fita de Combo como HUD de Fliperama
- Cada golpe da sequência é renderizado como uma **tecla física iluminada** (brilho superior `inset 0 1px 0 rgba(255,255,255,0.28)` + sombra curta de botão arcade).
- Conectores visuais diferenciados entre *Link* (`>`), *Cancel* (`»`) e *Delay/Hold* para leitura rápida de relance.
- **Scroll-area edge fades (`mask-image`)** nas extremidades de combos extensos em janelas estreitas (`720×560`), eliminando barras de rolagem rudes e indicando visualmente que a sequência continua.
- Botão **Copiar Combo** com feedback em **Toast Stack empilhado** (estilo *Bencho*).

### 3.4. Modo Treino & Movements Drill com "Hitstop Visual"
É aqui que o app precisa brilhar de verdade:
- **Border Beam no Passo Ativo (`Libraries.dev`)**: usando `@property --beam-angle` e `conic-gradient`, um feixe luminoso percorre a borda da placa do passo que deve ser executado agora. Ao acertar o input, o passo acende em esmeralda e o feixe salta para o próximo comando.
- **Barra Dual P1 ↔ P2 (`5 de cada lado`)**: inspirada em barras de tensão de jogos de luta — 5 segmentos iluminados à esquerda (P1) e 5 à direita (P2) convergindo para um emblema central que explode num brilho metálico quando o combo atinge **10/10 (DOMINADO)**.
- **RollingNumber (`Bencho` + `affectUI`)**: os contadores de **Streak**, **Acertos P1/P2**, **Tempo (ms)** e **Pontuação do Quiz** usam rolo vertical por dígito com `tabular-nums`, dando sensação mecânica e tátil a cada acerto.
- **SVG Path-Draw (`transitions.dev`)**: checkmarks de combos concluídos desenham o traço vetorial com `stroke-dashoffset` ao finalizar a série.
- **Micro-sons Arcade (Web Audio Singleton)**: corrige o leak de `AudioContext` em `play_beep()` usando uma única instância compartilhada com 3 timbres sutis — clique seco de botão Sanwa (passo certo), acorde curto de confirmação (combo fechado) e pulso grave suave (erro/reset), sempre respeitando o toggle de som.

### 3.5. Diagnóstico Visual de Treino (EvilCharts em SVG Puro)
Sem adicionar bibliotecas pesadas de gráficos, incluir dois micro-gráficos vetoriais animados no painel de resumo da sessão / Movements drill:
- **Espelho P1 vs P2**: barras horizontais opostas comparando taxa de acerto e consistência na esquerda vs. direita.
- **Mapa de Gargalo por Passo**: mini-barras coloridas (esmeralda → âmbar → carmesim) abaixo de cada comando do combo, revelando instantaneamente em qual passo o jogador mais erra (por exemplo: *"Passo 4 (`236K`): 42% de acerto no lado P2"*).

### 3.6. Navegação Instantânea (`CommandPalette` + `DetailDrawer`)
- **`CommandPalette` (`Ctrl+K`)**: busca unificada para saltar direto para qualquer lutador, filtrar combos por mecânica (`Drive Rush`, `Corner`, `Punish Counter`, `Wall Break`) ou alternar `SF6 ↔ GGST`, `Clássico ↔ Moderno` e `Setas ↔ Números` sem tirar a mão do teclado.
- **`DetailDrawer` deslizante**: abre pela direita para editar **Notas Pessoais do Lutador** e consultar a legenda de notação/passos tracejados sem sair da tela de treino.

---

## 4. Modo Overlay Flutuante (`F2`/`F4`) — Blindagem de Performance WebView2

Um visual chamativo não pode derrubar FPS enquanto o *Street Fighter 6* ou o *Guilty Gear Strive* rodam em tela cheia. O modo overlay aplica regras estritas de orçamento de GPU:

- **Zero `backdrop-filter: blur()` no overlay**: usa superfície escura semitransparente sólida (`rgba(9, 11, 16, 0.92)`) com borda nítida de `1.5px` na cor do jogo — legível sobre qualquer cenário claro ou explosão de Super Art, com custo mínimo de composição.
- **Pausa automática em Idle**: qualquer animação contínua (*Border Beam*, glow pulsante) entra em `animation-play-state: paused` após 3 segundos sem input de controle/teclado, zerando o consumo de GPU em repouso.
- **Layout HUD Horizontal Compacto**: exibe apenas o **Passo Atual em escala ampliada**, os **próximos 2 passos**, o **indicador de lado (P1/P2)** e o **RollingNumber** da série `5 de cada lado`.
- **Guarda `prefers-reduced-motion` + Modo Baixo Consumo**: um toggle opcional *"Desempenho máximo"* desliga todos os efeitos de luz e mantém apenas o contraste cirúrgico de HUD.

---

## 5. Arquitetura Modular de CSS e Componentes

Para manter o código limpo e evitar folhas monolíticas difíceis de manter, organizar a camada visual do frontend em módulos claros:

| Arquivo | Conteúdo |
| :--- | :--- |
| `src/styles/tokens.css` | Tokens compartilhados, escada de 4 superfícies, temas `data-game="sf6"` e `data-game="ggst"`, cores de botões e canais `*-rgb`. |
| `src/styles/arena-layout.css` | App shell, Stage Banner diagonal, grid de lutadores com `@container` e regras para `720×560` + DPI alto. |
| `src/styles/combo-hud.css` | Fita de combo estilo fliperama, botões iluminados, conectores *link/cancel*, barra dual P1/P2 e modo Overlay (`F2`/`F4`). |
| `src/styles/signature.css` | *Border Beam*, *Liquid Metal*, *fluted glass*, *spring falloff*, *SVG path-draw*, *scroll edge fades* e guardas `idle` / `reduced-motion`. |
| `src/components/RollingNumber.tsx` | Contador vertical por dígito (`tabular-nums`) para Streak, `5 de cada lado` e Quiz. |
| `src/components/StepAccuracyChart.tsx` | Gráfico SVG puro (estilo *EvilCharts*) de consistência P1 vs P2 e gargalo por passo. |
| `src/components/CommandPalette.tsx` | Paleta global `Ctrl+K` para lutadores, golpes e toggles rápidos. |
| `src/components/DetailDrawer.tsx` | Painel lateral deslizante para notas pessoais e legenda de notação. |
| `src/utils/arcadeAudio.ts` | Singleton `AudioContext` sem leak para micro-sons táteis de treino. |

---

## 6. Roadmap de Implementação em 3 Fases

1. **Fase 1 — Impacto Imediato (Identidade + Palco + HUD de Combo)**
   - Implementar `tokens.css` dual (`sf6` / `ggst`) com script anti-FOUC no `<head>`.
   - Criar o **Stage Banner** com recorte diagonal `.webp`, halo focal, watermark e *fluted glass*.
   - Redesenhar a fita de combos com botões arcade coloridos, conectores distintos e *scroll edge fades*.
   - Aplicar `@container` na grade de lutadores e nos cards de combo para blindar `720×560`.

2. **Fase 2 — Sensação Tátil de Treino (Motion + Overlay + Áudio)**
   - Ativar **Border Beam** no passo ativo do Treino/Movements com pausa automática em *idle*.
   - Implementar a barra dual **P1 ↔ P2 (`5 de cada lado`)** com `RollingNumber` e checkmark `SVG path-draw`.
   - Aplicar o modo **HUD Compacto** no overlay `F2`/`F4` (sem blur pesado).
   - Substituir `play_beep()` pelo singleton `arcadeAudio.ts` (corrigindo o leak de `AudioContext`).

3. **Fase 3 — Poder e Diagnóstico (Navegação + Gráficos + Polish)**
   - Adicionar `CommandPalette` (`Ctrl+K`), `DetailDrawer` (notas pessoais + legenda) e `Toast Stack`.
   - Implementar `StepAccuracyChart.tsx` (espelho P1 vs P2 + mapa de gargalo por passo).
   - Aplicar *Spring Falloff* na grade de personagens e *Liquid Metal* nas placas `skewX` principais.

---

## 7. Checklist de Validação Visual e Performance

- [ ] Alternar entre `SF6` e `GGST` transforma toda a paleta e atmosfera sem piscar tela (zero FOUC).
- [ ] Todos os botões de ataque (`LP..HK` e `P/K/S/H/D`) e badges tracejados passam contraste WCAG AA nos dois temas.
- [ ] Janela mínima `720×560` (incluindo escala Windows 125% e 150%) exibe o Stage Banner, a fita de combo e o modo Treino sem corte ou scroll horizontal quebrado.
- [ ] Overlay flutuante (`F2`/`F4`) roda sem `backdrop-filter: blur()` e pausa animações em *idle* (> 3s sem input), mantendo uso de GPU próximo de zero durante partidas.
- [ ] `AudioContext` é instanciado uma única vez (sem leak) e respeita o botão de silenciar.
- [ ] `prefers-reduced-motion: reduce` desativa *Border Beam*, rolo de dígitos e transições de mola mantendo toda a clareza visual.

---

## 8. Adaptações ao código do Hit Confirm

As seções 1 a 7 são o documento do dono do projeto, sem mudança. Esta seção registra onde o app é diferente
do que o documento supõe e o que foi decidido em cada caso.

### Onde o documento e o app divergem

- **O app é Rust/Leptos, não React.** Cada módulo `.tsx`/`.ts` da seção 5 vira um arquivo Rust com o mesmo papel:
  `ui/src/components/{rolling_number,step_accuracy_chart,command_palette,detail_drawer,toasts}.rs` e
  `ui/src/arcade_audio.rs`. O CSS fica em `ui/styles/`. As bibliotecas citadas (transitions.dev, Libraries.dev,
  Bencho, affectUI, EvilCharts) servem de referência de comportamento; nada é instalado.
- **O app tem um terceiro jogo.** O Tekken 8 ganha tema próprio, "Mishima Electric": fundo `#090810`, superfície
  `#131120`, elevada `#1D1A2F`, acento violeta elétrico `#9D7BFF`, ouro `#FFC23D`, vermelho do Rage `#FF4B5C`.
  Os botões 1, 2, 3 e 4 usam rosa, esmeralda, azul e vermelho, na ordem dos símbolos do controle do PlayStation.
- **`F2` e `F4` não abrem o overlay.** `F2` troca o lado e `F4` pausa a leitura. O overlay é o botão "Janela
  compacta", em cartão ou faixa. Os atalhos continuam como estão.
- **A leitura de comandos só existe no SF6.** Feixe, barra P1 ↔ P2, gráficos e sons vivem no Treino do SF6. O Treino
  do Tekken e do Strive recebe a fita de combo, a gaveta e os avisos.
- **O `AudioContext` já era único.** O vazamento foi corrigido antes deste redesign. Faltavam os três timbres.
- **O quiz não tem pontuação na tela.** São três perguntas de 0 a 2 pontos que viram um nível. O número que rola
  mostra os pontos somados (`0 a 6`).

### Decisões

- **Texto sobre o carmesim do Strive.** `#FFF7F7` sobre `#FF2A3C` dá 3,52:1 e reprova na regra de 4,5:1 do próprio
  documento. O `--accent` continua `#FF2A3C` em bordas, foco e brilho; as áreas com texto em cima usam
  `--accent-fill` `#D91A2E` (4,81:1). Nos outros dois jogos os dois tokens são iguais.
- **Texto escuro nas teclas de ataque.** Branco reprova em todas as cores do documento (de 1,67:1 a 3,76:1); o texto
  escuro passa em todas (a partir de 5,19:1).
- **Soco e chute dividem a cor da força no SF6.** O que os separa é o texto da tecla e a forma: soco redondo, chute
  com cantos retos.
- **Conectores por jogo.** A anotação da comunidade usa `>` para cancelamento no SF6 e no Strive e para "próximo
  golpe" no Tekken. O desenho segue o documento (`>` link, `»` cancelamento) e cada marca diz o significado em
  texto. O botão Copiar continua copiando a anotação da comunidade.

| Marca na anotação | SF6 e Strive | Tekken 8 |
| :--- | :--- | :--- |
| `>` | cancelamento, desenhado `»` | próximo golpe, desenhado `>` |
| `,` | link, desenhado `>` | mesma sequência, traço curto |
| `~` | encadeamento, elo | emendado, elo |
| `:` | não existe | frame exato, losango |
| `dl.` | atraso, relógio | atraso, relógio |
| `[x]` ou direção maiúscula | segurar, barra embaixo da tecla | segurar, barra embaixo da tecla |

- **Opacidade da janela compacta.** Fundo `rgb(9 11 16)`, 92% por padrão, de 1 em 1, entre 75% e 100%. Quem já
  escolheu um valor continua com ele.
- **`--accent` agora é do jogo.** A cor do lutador passa a se chamar `--fighter`.
- **Mecânicas na paleta.** O filtro escolhido pela paleta aparece também na tela Combos, no campo "Mecânica", para
  nunca haver filtro escondido.
- **Barra P1 ↔ P2.** Os segmentos acendem das duas pontas para o emblema do meio, como barras de vida ao contrário.
- **Repouso em toda janela.** O feixe para depois de 3 segundos sem comando também na janela normal, não só na
  compacta. "Desempenho máximo" vale no app todo e fica salvo com os ajustes da janela compacta.
- **Tempo da tentativa.** É a soma dos intervalos entre os golpes, em milissegundos.
- **Gargalo.** Só é apontado com pelo menos 3 tentativas no passo, daquele lado. Menos que isso é acaso. Empate fica
  com o passo que vem antes, e passo tracejado não entra na conta.
- **Gaveta.** A partir de 1280 px de largura ela abre uma coluna e o Treino encolhe; abaixo disso passa por cima. No
  Treino ela abre com o foco no título, para os golpes não caírem no campo de notas. As notas são escritas só nela; a
  página do lutador mostra o que está guardado.
- **Legenda.** Começa pelas siglas do combo na tela. No Tekken só aparecem as posturas do próprio lutador.
- **Ctrl+K.** Não abre na escolha de jogo, no quiz nem na janela compacta. Durante a calibração a tecla é da
  calibração, e um Ctrl calibrado como controle do jogo ganha da busca.
- **Mecânicas por jogo.** Cada jogo tem a própria lista: Drive Rush e Punish Counter não existem no Tekken nem no
  Strive.
- **Metal líquido.** O brilho atravessa a placa uma vez quando o ponteiro chega. No Strive ele é escuro, porque um
  brilho claro apagaria o texto claro sobre o carmesim.
