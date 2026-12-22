# Treino e Luta: plano de implementação

**Objetivo:** janela compacta única com os modos Treino e Luta, e leitura que não aprova combo que o jogo derruba.

**Arquitetura:** as regras (tempos, fim de combo, tentativa de luta, lado, posição na tela) ficam em `core/`, sem
Windows e sem navegador. A casca (`src-tauri/`) só aplica tamanho, posição e foco. A interface (`ui/`) mostra.

**Especificação:** `docs/superpowers/specs/2026-12-22-treino-luta-design.md`

## Restrições

- Limites de cancelamento: fraco 24, médio 30, forte 36 frames, do aperto ao aperto. Na dúvida, o juiz aprova.
- Janela: Treino 560×110, Luta 360×44. Contraste 4,5:1. Nenhuma cor hex fora dos tokens.
- Teclas novas: F6 Treino/Luta, F7 esconder, F8 próximo combo, F9 zerar. Nenhum botão de controle por padrão.
- Commits do dono do repositório, sem coautoria. Testes não podem procurar texto com `\n` no CSS (Windows usa CRLF).

## Onde a pessoa pode se machucar

1. `2LP > 2LP` e outros normal → normal não são cancelamento: o limite novo não vale neles.
2. Golpe no ar depois de especial que já tira do chão (`623PP > j.PPP`) não tem direção para cima: não pode reprovar.
3. Segundo golpe de target combo (`5HK~HP > 236P`) tem janela própria: o limite novo não vale nele.
4. Quem já usa F6 a F9 em outra coisa não pode perder a tecla.
5. Preferência salva no formato antigo (`shape`) e monitor desligado: a janela abre à vista, no modo Treino.

## Tarefas

- [x] **1. Leitura** (`core/src/input/{combo,timing,judge}.rs`): `Step` ganha `link`, `late_after`, `charge` e `finish`;
  `parse_combo_for(&Character, &str)`; `Attempt` ganha `ended_at`, `hits`, `broke` e `closeness`; `short_reason(&str)`.
- [x] **2. Luta** (`core/src/input/fight.rs`, `core/src/session.rs`): `judge_fight(steps, entries, now) -> Fight`
  com as tentativas que contam e o lado de cada uma (`None` quando é igual dos dois lados); `Session` aceita sem lado.
- [x] **3. Atalhos** (`core/src/input/{types,bindings}.rs`): `Control::{Mode, Hide, Next, Reset}` e migração da calibração.
- [x] **4. Preferências e posição** (`core/src/hud.rs`): `Mode`, tamanho por modo, posição por modo e `place(...)`.
- [x] **5. Casca** (`src-tauri/src/{window,lib}.rs`): sem título, sem foco, arrastar, posição e aviso de movimento.
- [x] **6. Interface** (`ui/src/components/{compact_button,training_hud}.rs`, `ui/src/pages/training.rs`, CSS): a janela,
  o modo Luta e o resumo em contas separadas.
- [x] **7. Drive Rush, ar, Super e Drive Impact no meio do combo** (`core/src/input/{combo,judge}.rs`): `Loosely`, com
  teste que faz certo cada combo do app; controles `Parry` e `Impact`.
- [x] **8. Situações** (`core/src/{setup,filters}.rs`, `ui/src/components/setup_guide.rs`): `training_setup(combo, steps)`,
  `ladder(combos, situation)` e o filtro no Treino.
- [x] **9. Conferência**: testes, capturas nos tamanhos reais, README e envio da branch.

Cada tarefa termina com `cargo test -p sf6-core`, `cargo clippy` e `cargo fmt --check` limpos; as de interface, com
Playwright.
