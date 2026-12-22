# Treino com leitura de inputs — design

> **Histórico.** Descreve uma versão anterior do app, em Electron, React e TypeScript. O app de hoje é todo em Rust (Leptos na
> interface, Tauri 2 na casca) e atende Street Fighter 6, Tekken 8 e Guilty Gear -Strive-. Para o estado atual, veja o `README.md`.


## Intenção
Mostrar ao jogador, enquanto ele joga SF6, o que ele apertou e onde o combo escolhido falhou.
Fonte dos inputs: o próprio controle do jogador (teclado, controle, hitbox), lido em paralelo ao jogo.
Nunca ler memória do jogo.

## Objetivos
- Tela **Treino**: escolher um combo do app e ver, ao vivo, seus inputs como botões de fliperama.
- Cada passo do combo fica verde/vermelho com o motivo do erro (direção faltando, botão errado, demora).
- Contador de acertos seguidos; com 10 seguidos, oferecer marcar o combo como aprendido.
- **Calibração**: "aperte o botão de LP"... para teclado, gamepad e hitbox; salva localmente.
- **Lado da tela**: botão e tecla de atalho calibrável para inverter frente/trás.
- **Pausar leitura**: botão e atalho.
- **Modo compacto**: a janela encolhe e fica sempre por cima do jogo (SF6 em janela sem bordas).

## Não-objetivos
- Saber se o golpe conectou no jogo. Julgar frames exatos de link.
- Ler memória/arquivos do jogo, injetar inputs, macros.
- Validar Drive Rush, Drive Impact e Super Arts por comando (passos com essas mecânicas ficam "não verificado").

## Anti-objetivos
- Ler teclas fora do treino ou teclas não calibradas (a leitura global só liga na tela de Treino e só repassa teclas mapeadas).

## Abordagens
1. **Gamepad pela API da janela + teclado por hook global (uiohook-napi)** — escolhida. Menos dependências nativas.
2. SDL nativo para gamepads + hook de teclado — mais compatível com sticks antigos, mais pontos de falha.
O usuário deixou a técnica comigo; escolhi a 1.

## Decisões
- Usuário: joga no teclado; quer suporte também a controle e hitbox. Aprovou o desenho acima.
- Minhas: SOCD do leitor = esquerda+direita neutro, cima+baixo cima; tolerâncias generosas
  (movimento em até ~250 ms antes do botão, próximo golpe em até ~900 ms, botões "juntos" em até ~50 ms,
  carga ≥ 600 ms); sem foco na janela, `backgroundThrottling: false`.
- Fora do Electron (navegador), o teclado vem dos eventos da própria página — o mesmo caminho serve de teste.

## Deixado para quem implementa
Estrutura interna dos módulos de input e da tela.
