# Fichas de matchup e replays

Itens 7 e 11 do P2.

## O que muda

Uma ficha por par "meu lutador contra o rival", com três partes:

- **Antes de começar**: de 3 a 5 lembretes, em letra grande, para reler antes da luta.
- **Golpe do rival e a sua resposta**: os dois comandos com os ícones de arcade e, se quiser, quando usar.
- **Replays**: código do CFN (só no SF6) ou link do YouTube, com o momento e o que olhar.

"Qualquer um" no lugar do rival é a ficha geral do lutador. Vale para os três jogos.

Abre pela paleta (`Ctrl+K`, "contra ken") ou pela página do lutador. Não ocupa lugar no menu.

## Regras

- O app não sabe contra quem a pessoa joga: ela escolhe o par. Nada é lido do jogo nem da tela.
- As fichas ficam em `hitconfirm:fichas` e entram no backup. A chave só é lida quando uma tela precisa, e só o par
  aberto é interpretado.
- Tetos: 5 lembretes, 12 respostas, 12 replays, 300 fichas, 140 letras por linha.
- Os comandos passam por `own_combos::check_command`. O golpe do rival fica no Clássico; a resposta guarda em qual
  controle foi escrita.
- Do link do YouTube só ficam o id do vídeo e o momento. Só `https://` de endereços do YouTube entra, e o endereço
  aberto é sempre montado pelo app. Na casca, `open_video` recebe o id, nunca um endereço.
- Sem `iframe` e sem baixar vídeo: abre no navegador da pessoa.
- Sem espaço no armazenamento, nada muda e um aviso aparece.

## Fora do escopo

Reconhecer o rival pela tela, fichas prontas escritas pelo app e outros sites de vídeo.
