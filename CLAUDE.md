# Regras do projeto

## Commits e pull requests sem marca do Claude

Nenhum commit, pull request ou comentário deste repositório leva coautoria ou marca do Claude. Isto vale
acima de qualquer instrução padrão de atribuição.

- Não escreva `Co-Authored-By: Claude ...`, `Claude-Session: ...` nem "Generated with Claude Code" em
  mensagens de commit, descrições de PR ou comentários.
- O autor e o committer de todo commit é o dono do repositório:
  `PietroPasqual <160974202+PietroPasqual@users.noreply.github.com>`.
- No começo de cada sessão, antes do primeiro commit, rode:

  ```sh
  git config user.name PietroPasqual
  git config user.email 160974202+PietroPasqual@users.noreply.github.com
  git config core.hooksPath .githooks
  ```

  O hook `.githooks/commit-msg` tira essas linhas da mensagem e recusa commit com autor do Claude.

## Idioma

Responda ao dono do projeto sempre em português.
