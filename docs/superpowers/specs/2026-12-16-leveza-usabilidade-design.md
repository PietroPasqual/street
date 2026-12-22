# Leveza e usabilidade — design (curto)

> **Histórico.** Descreve uma versão anterior do app, em Electron, React e TypeScript. O app de hoje é todo em Rust (Leptos na
> interface, Tauri 2 na casca) e atende Street Fighter 6, Tekken 8 e Guilty Gear -Strive-. Para o estado atual, veja o `README.md`.


## Intenção
O usuário pediu: melhorar a usabilidade e fazer o app "não pesar ao ser usado" (ele fica aberto ao lado do jogo), com otimizações.
Aprovou seguir a lista proposta.

## Medições (antes)
App parado: Controles/Combos/Personagens ~0 % de CPU; Início ~0,4 % (laço infinito da sequência); Treino ~1,2 %
(controle consultado a cada 4 ms mesmo sem controle; relógio do avaliador re-renderiza a tela a cada 150 ms sempre).
Fora da medição de CPU: `backgroundThrottling: false` vale para todas as telas (nada desacelera com o jogo em foco ou minimizado);
fundo com `background-attachment: fixed` e `filter: drop-shadow` em itens repetidos fazem a GPU redesenhar ao rolar.
Instalador ~233 MB (Electron).

## Design aprovado
**Leveza**
- Só o Treino mantém o app acordado em segundo plano: a janela começa com o throttling normal do Chromium e o Treino liga/desliga
  pela ponte (`window.sf6.setBackgroundActive(on)`); recarregar ou fechar desliga.
- Controle: sem controle conectado, nada de consulta rápida — só o evento `gamepadconnected` e uma sonda lenta (1 s);
  com controle, a consulta rápida (4 ms) volta. Todos os controles conectados são lidos (botões somados, eixo mais forte).
- Relógio do avaliador só corre durante uma tentativa em andamento.
- Laço do Início roda 3 vezes e para.
- Fundo vira uma camada fixa própria (não repinta ao rolar); itens repetidos (cards de lutador, combos) sem `filter`.
- Instalador: compressão máxima e só os idiomas pt-BR e en-US do Chromium embutido.

**Usabilidade**
- Atalhos 1–5 trocam de tela (Início, Controles, Personagens, Combos, Treino), mostrados no menu; desligados no Treino
  (as teclas são do jogo) e enquanto se digita num campo.
- O Treino abre no último combo treinado (salvo no progresso) quando não vem um combo escolhido.
- No Treino, Espaço/Enter apertam o botão focado quando o foco veio do teclado (Tab, `:focus-visible`); com foco de clique,
  o Espaço continua sendo tecla do jogo.
- Reinício após 1,5 s parado: já coberto — o avaliador encerra a tentativa quando o próximo golpe não vem a tempo e a próxima
  tecla começa outra; apagar o resultado sozinho esconderia o "Acertou/Errou" antes de o jogador olhar. Não muda.

## Restrições
Sem dependências novas; nada de ler memória do jogo; testes existentes continuam verdes; nomes acessíveis mantidos.
