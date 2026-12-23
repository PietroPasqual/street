# Granblue Fantasy Versus: Rising e 2XKO no Hit Confirm

Aprovado em 23/12/2026: primeiro o Granblue, depois o 2XKO, cada um numa rodada própria.

## Intenção

Quem joga Granblue ou 2XKO deve ter no Hit Confirm o mesmo que quem joga Street Fighter 6, Tekken 8 ou Strive tem
hoje: guia de cada lutador, combos com progresso, guia de controles, quiz de nível e o Treino lendo os comandos.

## Objetivos (Granblue)

- Quarto cartão na escolha de jogo, com tema próprio, progresso e calibração separados.
- Os 43 lutadores com página de combos na Dustloop, com retrato, resumo, pontos fortes e fracos, golpes e plano de jogo.
- De 6 a 12 combos por lutador, do fácil ao difícil, com a versão conferida. Onde a wiki não tem o bastante, ficam
  menos, e o lutador entra numa lista de exceções no teste.
- Botões `L`, `M`, `H` e `U`, com filtro pelos recursos do jogo: Barra Skybound e Bravura (Raging Strike).
- Treino já lendo teclado, controle e hitbox na primeira versão.

## Fora do escopo

Tabela de frames e simulação (só no Street Fighter 6). O 2XKO tem documento próprio antes da rodada dele.

## Antiobjetivos

- Combos inventados: toda rota vem escrita na Dustloop. O que a wiki deixou em aberto (`X`, `...`, "or") só entra
  quando a própria página diz qual golpe serve.
- Mexer no progresso, nas chaves ou no conteúdo dos três jogos de hoje.

## Abordagens

1. **Pacote de conteúdo e leitor próprios, com o juiz do Tekken e do Strive (escolhida).** É como os outros jogos foram
   feitos: um pacote de dados, uma notação e um `Layout`. O que é só do Granblue fica num arquivo.
2. **Reaproveitar o leitor do Strive trocando o nome dos botões.** Menos código, mas o Triple Attack, o Raging Strike e
   os comandos simples não existem lá, e cada exceção pesaria nos dois jogos.
3. **Só o conteúdo agora e a leitura depois.** Foi o caminho do Tekken e do Strive. Descartada: o Treino sem leitura
   seria uma tela provisória.

## Decisões

- **Triple Attack:** a wiki escreve `c.HXX`. O app escreve `c.HHH`, e o Treino aceita L, M ou H nos dois últimos, como o
  jogo.
- **Raging Strike e Raging Chain:** `RS` e `RC` (M+H). `RS~RC` é um seguido do outro.
- **Comandos simples:** o jogo aceita `236H` ou direção + S + H. O Treino aceita os dois, seguindo a lista de cada
  lutador na wiki. O texto do combo fica no comando técnico, que dá 10% a mais fora de cancelamento.
- **Sem controle simplificado separado:** os comandos simples já fazem parte do controle normal. O modo Smart do jogo
  (80% do dano) aparece só no guia de controles.
- **Recurso do combo:** `RS` conta como Bravura, mesmo com a barra; sem `RS`, Ultimate Skill ou Skybound Art contam como
  Barra Skybound. O filtro mostra o recurso mais raro, que é a Bravura.
- **Dificuldade:** Very Easy e Easy = Fácil, Medium = Média, Hard e Very Hard = Difícil.
- **Versão:** a da linha na wiki. Combos conferidos antes da 2.61 dizem a versão deles na página do lutador.

## Fontes e arte

Dustloop (`GBVSR/<Nome>`, `/Combos` e `/Data`), pela API, com o texto reescrito em português. Retratos e rostos da mesma
wiki, © Cygames, em `ui/art/gbvsr`, nas regras dos outros jogos: sem fins comerciais, e saem se a dona pedir.

## Verificação

`core/tests/data.rs`, `games.rs`, `input_routes.rs`, `notation.rs`, `art.rs` e `theme.rs`, e `tests/e2e/granblue.spec.ts`.
