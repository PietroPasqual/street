# Granblue Fantasy Versus: Rising — plano de implementação

> **Para quem executa:** use superpowers:executing-plans, tarefa por tarefa. Os passos usam `- [ ]`.

**Objetivo:** quarto jogo do Hit Confirm, com 43 lutadores, combos da Dustloop, guia de controles e Treino lendo comandos.

**Arquitetura:** pacote de dados em `core/data/gbvsr`, `notation::GBVSR`, `Layout::Granblue` com leitor próprio em
`core/src/input/granblue.rs` e o juiz de `route.rs`, que ganha comandos simples, Triple Attack e giro.

**Ferramentas:** Rust (`sf6-core`, `sf6-ui`), Trunk, Playwright.

**Desenho:** `docs/superpowers/specs/2026-12-23-granblue-e-2xko-design.md`

## Regras gerais

- Rotas só da Dustloop. Texto em português. Ids `{lutador}-{slug(nome)}`.
- Fácil = Very Easy/Easy, Média = Medium, Difícil = Hard/Very Hard. De 6 a 12 combos; menos só com exceção no teste.
- `RS` = Bravura; sem `RS`, golpe com `U` de Ultimate Skill ou `236236` = Barra Skybound.
- Nada muda no conteúdo, nas chaves e nos testes de conteúdo dos três jogos de hoje.
- Commits do dono do repositório, sem marca do Claude.

## Pontos de atenção

- Comando simples com a direção errada: diz qual direção faltou, não "botão errado".
- `c.HHH` com L ou M no segundo e no terceiro aperto: vale, como no jogo.
- Os dois botões do Raging Strike em frames diferentes: é um aperto só.
- Progresso salvo com o jogo `gbvsr` num app antigo: volta para a escolha de jogo, sem apagar nada.
- Lutador com menos de 6 combos: a página e o Treino abrem do mesmo jeito.

## Tarefa 1: leitura (notação, botões, leitor e juiz)

**Arquivos:** `core/src/{notation,data,mechanics,diary,rhythm,own_combos}.rs`,
`core/src/input/{layout,bindings,device,combo,route,granblue,mod}.rs`; testes `core/tests/{notation,input_routes,device}.rs`.

**Produz:** `notation::GBVSR`; `Resource::{Skybound, Bravery}` (ids `skybound`, `bravery`); `Layout::Granblue`;
`granblue::parse(fighter: Option<&str>, input: &str) -> Vec<Step>`; em `Need`, `simple: Option<Simple>` com
`Simple { dirs: &'static [u8], buttons: Vec<Button> }`; `Press::AnyOf(Vec<Button>)`.
Posições: LP=L, MP=M, HP=H, LK=U, MK=Skill, HK=Agarrão, Parry=atalho do Raging Strike.

- [x] Testes que falham: `c.HHH > 236H` pelo comando técnico e por S+H; `214H` do Gran com 2S+H e com 4S+H, e o do
  Lancelot só com 4S+H; `c.HLM`; `RS~RC`; `236236H` com S+Agarrão; `360H` da Ladiva; direção errada no comando simples.
- [x] Implementar e rodar `cargo test -p sf6-core --test input_routes --test notation --test device`.
- [x] Commit.

## Tarefa 2: conteúdo

**Arquivos:** `core/data/gbvsr/{characters,devices}.json`, `core/src/{data,games}.rs`, `core/tests/{data,games,rotas}.rs`.

**Produz:** `GAMES[3]` (`gbvsr`, `GBVSR`, capa `gran`, chave `hitconfirm:progress:gbvsr`, sem controle simplificado).

- [x] Testes que falham: elenco de 43 ids, escada com exceções, recurso certo por combo, glossário, ids únicos.
- [x] Escrever os 43 lutadores e o guia; `cargo test -p sf6-core` passa.
- [x] Commit.

## Tarefa 3: arte

**Arquivos:** `ui/art/gbvsr/{portraits,icons}/<id>.webp`, `core/tests/art.rs`. Retrato até 520 px de largura, q70, até
160 KB; rosto 160 px, q82, até 16 KB.

- [x] Incluir o jogo em `art.rs`, baixar, converter, conferir a folha de contato, commit.

## Tarefa 4: interface

**Arquivos:** `ui/theme.js`, `ui/styles/tokens.css`, os componentes que listam jogos ou `Layout`, `core/tests/theme.rs`.

- [x] Tema `[data-game='gbvsr']` com contraste AA; `cargo clippy` limpo nos dois alvos; build do Trunk; commit.

## Tarefa 5: e2e e README

**Arquivos:** `tests/e2e/{fixtures-gbvsr,granblue.spec}.ts`, os e2e que contam jogos, `README.md`.

- [x] Escolher o jogo, abrir um lutador, filtrar por Bravura, treinar um combo pelo teclado e recarregar.
- [x] Suíte inteira verde, telas conferidas, commit e push.
