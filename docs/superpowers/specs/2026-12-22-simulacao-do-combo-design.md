# Simulação invisível do combo

Estado: pedido pelo dono do projeto em 22/12/2026 ("criar meio que mini simulações para o treino, os erros que ocorrem no
treino terem uma consistência e saberem quando ele deu errado de verdade; não precisa nem mostrar essa simulação").

## Por quê

O juiz usava limites iguais para todos os golpes: aprovava um link apertado cedo demais, que no jogo não sai, e um atrasado
que o rival já defenderia. A mesma falha ora contava, ora não.

**Seria um fracasso se:** reprovasse um combo que pega no jogo.

## Como funciona

`core/src/input/sim.rs` refaz a tentativa com os tempos de cada golpe (SuperCombo, em `core/data/sf6/frames.json`): quando o
golpe começa, quando acaba, até quando aceita cancelamento e quando o rival volta a se defender. Para cada aperto:

| O que aconteceria no jogo | O que o Treino faz |
|---|---|
| Mais de 4 frames antes de o golpe anterior acabar | Ignora, e dá para apertar de novo. Se nada mais vier: "Cedo: 7f antes, o jogo ignora" |
| Sai, mas o rival já se defende | Erro: "Tarde: 8f depois, não pega mais" |
| Passou da janela de cancelamento | Erro: "Tarde: 4f depois, não cancela" |
| Botão solto no meio de um golpe que não emenda | Ignora |
| Na beirada (cerca de 1 frame) | Vale, com o aviso "No limite: no jogo pode não sair" |

Counter Hit (+2), golpe depois de Drive Rush (+4) e Punish Counter mudam a conta.

## Quando ela não opina

- Sem o número na wiki, vale a regra antiga.
- Com o rival no ar, depois de Super e de Drive Impact não há atraso: a vantagem depende da altura. O que o rival
  invisível decide nesses casos está em `2026-12-23-rival-invisivel-design.md`.
- Com pulo, corrida ou caminhada no meio.
- Na Luta e num trecho do meio do combo, não se sabe se o primeiro golpe pegou em Counter: ele não gera atraso no seguinte.
- Se nem o aperto perfeito pegaria pela tabela, a tabela é que não descreve a situação.

## Quem manda é o jogo

Se a simulação reprovar e a pessoa viu pegar, **Pegou no jogo** (F10) guarda aquele tempo no passo e ele passa a valer.
"Voltar aos tempos do jogo" desfaz.

## Garantias nos testes

`core/tests/simulation.rs` faz os 305 combos do app no ritmo ensinado, com 1 frame de atraso em cada golpe e com os apertos
4 frames antes: nenhum pode ser reprovado. Os demais testes pegam os dois lados de cada limite.
