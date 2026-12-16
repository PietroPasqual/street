# SF6 Guia

Aplicativo para PC de apoio ao **Street Fighter 6**: configurações de teclado, controle e hitbox,
guia dos 30 personagens (especiais, Super Arts, plano de jogo) e combos para treinar, com marcação
de progresso, e uma tela de **Treino** que lê o seu teclado, controle ou hitbox enquanto você joga
e mostra onde o combo quebrou. Funciona offline.

> Projeto de fã, sem vínculo com a Capcom. Nenhuma arte do jogo é usada.

## Rodar

Requer Node.js 22+.

```bash
npm install
npm run app        # compila a interface e abre o aplicativo
npm run dev        # só a interface, no navegador (http://localhost:5173)
```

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
e **F4** pausa a leitura. Os dois podem ser recalibrados.

O que ele lê e o que não lê:
- Lê só o **seu** dispositivo, nunca a memória do jogo. Não sabe se o golpe acertou o rival.
- O teclado é lido mesmo com o jogo em foco, mas **só na tela de Treino e só as teclas calibradas**.
  Ao sair da tela, a leitura desliga. Antivírus podem estranhar esse tipo de leitura de teclado.
- Controles e hitboxes que aparecem como controle (XInput) são lidos pela API de gamepad da janela.
- Passos como Drive Rush, Drive Impact, Super Arts e golpes no ar aparecem tracejados como
  "não verificado": o app não consegue julgar esses com segurança.

## Gerar o instalador do Windows

```bash
npm run dist:win   # cria release/SF6 Guia Setup x.y.z.exe e a versão portátil
```

O executável não é assinado, então o Windows SmartScreen pode avisar na primeira execução
("Mais informações" → "Executar assim mesmo").

Cada push no GitHub também roda os testes e gera o `.exe` em **Actions → Testes e build Windows → Artifacts**.

## Testes

```bash
npm test                                         # lógica e integridade dos dados (Vitest)
npm run test:e2e                                 # interface e app desktop (Playwright)
xvfb-run -a npx playwright test                  # no Linux sem tela
```

## Editar o conteúdo

Todo o conteúdo fica em `src/data/`, em TypeScript tipado: um erro de digitação aparece no `npm test`.

| Arquivo | O que tem |
|---|---|
| `src/data/characters/launch.ts` | 18 personagens de lançamento |
| `src/data/characters/dlc.ts` | Anos 1, 2 e 3 |
| `src/data/devices.ts` | Guias de teclado, controle e hitbox, Clássico x Moderno e glossário |

Comandos usam a notação numérica (`236P`, `[4]6P`, `360P`). Separadores de combo:
`>` cancelamento, `,` link, `~` encadeamento. Marque com `review: true` o que ainda não foi
conferido no Training Mode, e a interface mostra um aviso.

## Fontes

Nomes de golpes, comandos e combos foram conferidos na [wiki SuperCombo](https://wiki.supercombo.gg/w/Street_Fighter_6)
(dez/2026). Textos de estratégia são próprios. Dano e frames mudam com patches: confira no Training Mode.

## Estrutura

```
electron/main.cjs      processo principal (janela, segurança, leitor global de teclado)
electron/preload.cjs   ponte mínima para a tela de Treino
src/lib/               notação, filtros e progresso (lógica pura, testada)
src/lib/input/         leitura de inputs: direção, histórico, juiz do combo, calibração
src/data/              conteúdo
src/pages/             Início, Controles, Personagens, Personagem, Combos, Treino
src/components/        barra lateral, comandos como botões, linha de combo
```
