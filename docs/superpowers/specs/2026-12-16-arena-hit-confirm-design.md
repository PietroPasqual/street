# Arena + Hit Confirm — identidade própria

## Intenção
O app deixa de ser "SF6 Guia" com a cara do app do Xbox e ganha identidade própria, misturando a
linguagem visual dos jogos de luta atuais, sem copiar arte, logo ou marca de nenhum deles.

## Decidido com o usuário
- Direção **Arena**: a estrutura do app do Xbox (grafite, cartões arredondados, menu com ícones) continua.
- Nome **Hit Confirm** (o app segue dizendo que é "para Street Fighter 6").

## Abordagens consideradas
1. Pôster de luta (Guilty Gear + Fatal Fury): mais marcante, pesado para usar horas no Treino.
2. Calor (Tekken + SF6): energético, o laranja briga com as cores dos lutadores.
3. **Arena (escolhida)**: mistura de tudo sobre a base que o usuário já aprovou.

## O que muda
- **Cores da marca:** o verde sai; entra a dupla rival magenta (P1) × ciano (P2), as mesmas cores de soco e
  chute. Verde fica só como "deu certo" (semântico).
- **Corte diagonal** (Tekken/GG): capas dos cards, destaque do Início, traço do menu.
- **Retícula de quadrinho** (Fatal Fury): leve, só nas capas.
- **Letra gigante** (GG): títulos das telas e do destaque na letra de jogo.
- **Respingo de tinta** (SF6): só quando o combo sai no Treino.
- **Marca:** botão de fliperama cortado na diagonal, metade magenta e metade ciano, no menu e no ícone do app.
- Interface do dia a dia continua limpa: a personalidade fica nas capas, nos títulos e no acerto.

## Não-objetivos
- Não mudar telas, fluxos, dados, atalhos nem as chaves salvas (`sf6guia:*` continuam).
- Não mudar o identificador `br.sf6guia.app` (os dados salvos dependem dele).

## Restrições
- Texto AA (4,5:1) e nome nas capas 3:1 em todos os lutadores, conferido pelo teste de tema.
- Movimento reduzido desliga animações; alto contraste do Windows continua com bordas.

## Deixado para quem implementa
Tons exatos, tamanho da retícula, forma do respingo, desenho do ícone.
