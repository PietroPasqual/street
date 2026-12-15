# SF6 Guia

Aplicativo para PC de apoio ao **Street Fighter 6**: configurações de teclado, controle e hitbox,
guia dos 30 personagens (especiais, Super Arts, plano de jogo) e combos para treinar, com marcação
de progresso. Funciona offline.

> Projeto de fã, sem vínculo com a Capcom. Nenhuma arte do jogo é usada.

## Rodar

Requer Node.js 22+.

```bash
npm install
npm run app        # compila a interface e abre o aplicativo
npm run dev        # só a interface, no navegador (http://localhost:5173)
```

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
electron/main.cjs      processo principal (janela, segurança)
src/lib/               notação, filtros e progresso (lógica pura, testada)
src/data/              conteúdo
src/pages/             Início, Controles, Personagens, Personagem, Combos
src/components/        barra lateral, comandos como botões, linha de combo
```
