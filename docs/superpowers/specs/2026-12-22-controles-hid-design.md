# DualSense, DualShock 4 e DirectInput em segundo plano

Item 16 do P3.

## O que muda

No Windows, a casca passa a ler também os controles que o XInput não enxerga, com o jogo em foco: DualShock 4,
DualSense (cabo e Bluetooth) e controles DirectInput genéricos.

## Regras

- Só leitura. O app abre o aparelho em modo compartilhado e lê os relatórios que ele já manda; nada é escrito nele, não
  há driver nem ViGEm.
- Continua uma thread só, que dorme (`park`) fora do Treino. Aparelhos novos são procurados a cada 1 s. Ao sair do
  Treino, todos são fechados.
- Um aparelho é consultado antes sem acesso de leitura; teclado, mouse e o resto nunca são abertos para ler.
- Controles XInput também aparecem como HID (`IG_` no caminho) e são pulados, para não contar duas vezes.
- O nome é o mesmo que o Chromium dá, para a interface mostrar um controle só.
- DualShock 4 e DualSense saem no mapeamento padrão. Num genérico, os botões seguem a ordem do aparelho e a pessoa
  calibra; o direcional e a alavanca principal já funcionam.
- A conversão dos relatórios é código comum, testado em qualquer sistema. O acesso ao aparelho só compila no Windows.

## Fora do escopo

Giroscópio, touchpad como alavanca, vibração, luz e gatilhos analógicos de controles genéricos.
