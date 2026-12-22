# Treino guiado: ritmo, trecho, mistura, Drive Rush, confirmação e versão nova

Pedido: os itens 5 a 10 da lista de melhorias. O app segue lendo só o teclado e o controle, nunca a tela do jogo.

## Decisões

**Direção no Drive Rush.** O cancelamento em Drive Rush pede neutro ou frente; segurar trás impede (anúncio da Capcom de
18/07/2023, pela Shacknews). MP+MK com trás não vale: "Trás segurado: o Drive Rush não sai". Sobre baixo há relatos, mas
nenhuma fonte oficial lida: o passo vale e recebe um aviso. A regra só vale quando o Drive Rush cancela um golpe; saindo do
Parry ou com dois toques para a frente, nada muda.

**Ritmo.** O tempo de cada golpe vem, nesta ordem: do acerto confirmado (F10); dos dados do jogo (wiki SuperCombo: duração
mais a pausa do impacto para quem espera o golpe acabar, início mais a pausa para cancelamento); do costume da pessoa; de um
valor aproximado, mostrado como tal. Uma linha do tempo mostra os golpes no lugar certo e, embaixo, os da pessoa. "Ouvir o
ritmo" (F3) toca um clique por golpe e acende o passo; "Mais devagar" toca na metade da velocidade.

**Trecho.** Dois golpes seguidos do combo, com o que vem antes quando ele é preciso (sequência, Drive Rush, golpe no ar).
Escolhe-se em "Trecho" ou no passo apontado como gargalo. Não entra no histórico do combo inteiro.

**Misturar.** Sorteia entre os combos sabidos do lutador: marcados como aprendidos ou com 10 seguidos em algum dia. Troca
depois de um acerto ou de dois erros seguidos, nunca repete o mesmo e precisa de pelo menos 2.

**Confirmação.** Feita no app, sem o jogo. A pessoa começa o combo; quando o primeiro golpe encostaria, aparece "Acertou" ou
"Defendeu", ao acaso. Acertou: terminar com o cancelamento. Defendeu: não apertar. Mostra a reação em frames. Sair antes de
100 ms do sinal não é reação. Só combos com um cancelamento depois do primeiro golpe.

**Versão nova.** Um workflow publica o instalador quando uma etiqueta `vX.Y.Z` igual à versão do app é enviada. O app desktop
consulta o GitHub uma vez por dia, sem mandar nenhum dado da pessoa, e mostra um link na barra lateral. Dá para desligar na
busca. Sem internet, nada aparece. Não baixa nem instala sozinho: isso exigiria uma chave de assinatura.

## Tarefas

- [x] Drive Rush
- [x] Ritmo
- [x] Trecho
- [x] Misturar
- [x] Confirmação
- [x] Versão nova
- [x] Testes, capturas, README e envio
