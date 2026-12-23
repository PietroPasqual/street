# Janela própria, peças próprias e tela preenchida

## O pedido

> Valida as aparências para deixar a aparência toda coerente e deixar tudo ser único, sem ser coisas pré-criadas como botões, e faça
> a tela ser completinha e, caso não esteja full screen, ele tenha algo próprio como o Hydra Launcher ou da Steam ou o seu ou o ChatGPT.

Depois, com uma foto do menu (o item da tela atual e as chaves "Mostrar comandos em" e "Combos no controle"):

> Pode melhorar isso também, principalmente quando está selecionado, setas e tudo mais, porque fica muito feio.

Como ele foi entendido, em cinco partes:

1. Conferir a aparência inteira e deixar tudo na mesma linguagem.
2. Nenhuma peça de fábrica: botão, lista, caixa de marcar, controle deslizante, barra de rolagem, dica, setinha de abrir, menu do botão
   direito.
3. A tela aproveita a janela inteira, e existe tela cheia de verdade.
4. Fora da tela cheia, a janela tem barra própria, no lugar da do Windows.
5. O que está escolhido, no menu e nas chaves, precisa de outro desenho.

## O que a conferência achou

- Em 1920×1040 as telas param em 1184 px: quase um terço da janela fica vazio em Início, Combos, Treino, Lutador, Controles, Frames e
  Fichas. A escolha de jogo e o quiz flutuam no meio do nada. Só Personagens preenche.
- Peças de fábrica à vista: todas as listas abertas, as caixas de marcar cinza, os controles deslizantes, o contador do número de
  frames, a sugestão de golpes das fichas, a setinha dos blocos que abrem, as dicas amarelas do sistema (29 no código), as barras de
  rolagem, o menu do botão direito, a barra do Windows e 34 botões com cara de link de site.
- A letra do texto é a do Windows (Segoe UI). A que vem com o app, a Atkinson Hyperlegible, nunca aparece.
- Os três diálogos têm três molduras. "Fechar" é botão num e link no outro. Há 13 raios de canto e 35 tamanhos de letra soltos.
- Em 720×560 o menu gasta três linhas, e a primeira só tem a marca e a lupa.
- O item da tela atual é uma placa menor que a palavra, com um filete serrilhado. As chaves são placas inclinadas dentro de uma caixa
  de canto redondo, com opções de larguras diferentes, e "Botões" encosta na borda.

## A linguagem

A identidade "Arena 2.0" fica: cores, placas inclinadas, letra de jogo e a barra P1 → P2 de cada jogo. O que muda é que ela passa a
valer para tudo, com três formas e um sinal:

| Forma | Quer dizer | Onde |
|---|---|---|
| Placa inclinada | dá para apertar | botão, menu, abas, opção, caixa de marcar, botão da janela, puxador |
| Bandeja de canto cortado | dá para preencher | campo de texto, lista fechada, notas |
| Cartão de canto cortado | só mostra | diálogo, painel, lista aberta |
| Placa cheia na cor do jogo | está escolhido | tela atual, opção da chave, aba, item da lista, caixa marcada |

Na chave, a bandeja tem o mesmo corte da placa e as opções têm a mesma largura, então a placa acesa preenche o lugar dela sem sobra e
desliza de uma opção para a outra. No menu, a placa acesa fica atrás do desenho da tela, e a luz dela escorre por trás do nome. O filete
que fica nos botões tem a borda desfeita em 1px, para não sair serrilhado. As setas são sempre as desenhadas pelo app, nunca as da letra.

Elemento marcante, um só: **a barra da janela é o placar da luta**. A barra de vida do P1 vem da esquerda, a do P2 da direita, e no meio,
onde o jogo de luta põe o relógio, fica o nome da tela. As duas se apagam quando a janela perde o foco. Só serve para este app.

## Janela

- Sem a barra do sistema. A interface desenha a barra: marca, placar com a tela atual, tela cheia, minimizar, maximizar e fechar.
- Arrastar pela barra move a janela e encaixa nas bordas; dois cliques maximizam. As bordas continuam esticando a janela.
- **F11** ou o botão entram e saem da tela cheia. Nela a barra some e volta quando o ponteiro encosta no topo ou quando o foco do teclado
  chega nela.
- Na primeira abertura a janela enche a tela, com a barra de tarefas à vista. Depois ela abre como a pessoa a deixou, sempre dentro de um
  monitor ligado.
- O mínimo passa a 720×600: os 40 px a mais são os da barra, e o conteúdo continua com 720×560.
- A janela compacta segue sem barra. Ela sai da tela cheia para abrir e a devolve ao fechar.
- Um diálogo aberto não trava a barra: dá para mover e fechar a janela com ele na frente.
- No navegador não há barra.

## Peças

O elemento de verdade fica por baixo e é desenhado por inteiro. Teclado, leitor de tela e testes continuam funcionando sem código novo.

- **Lista:** campo e lista aberta próprios. A de lutadores abre em colunas com os retratos, como uma tela de seleção.
- **Caixa de marcar:** placa inclinada que acende e desenha o visto.
- **Controle deslizante:** trilho em gomos, como a barra de especial, com puxador em placa.
- **Número:** botões de menos e mais nos lados.
- **Sugestões das fichas:** lista própria com o nome e o comando.
- **Blocos que abrem:** seta própria que gira, e o conteúdo se abre.
- **Dica:** uma placa só para o app todo, que aparece com o ponteiro e com o foco do teclado. A janela compacta é menor que a dica:
  nela quem mostra é o sistema, por fora da janela.
- **Rolagem:** fina e inclinada nas cores do jogo.
- **Botão de texto:** o filete e o texto, com a placa ao passar o ponteiro. Sai o sublinhado.
- **Botão direito:** o menu do navegador só aparece em campo de texto e em texto selecionado.
- **Diálogos:** uma moldura só para backup, novidades e busca, com o mesmo "Fechar". Eles travam o app atrás deles, mas não a barra da
  janela.

## Letras, cantos e tamanhos

- Atkinson Hyperlegible, que já vem no app, no texto, e Big Shoulders Display na letra de jogo. Fica igual em qualquer computador.
- Uma escala de tamanhos e um raio por papel e por jogo, em `tokens.css`. Um teste recusa tamanho ou raio solto.

## Telas

As larguras fixas saem. Cada tela distribui o que tem:

- **Início:** o destaque cresce com a janela e os cartões dividem a linha.
- **Combos:** cartões em duas colunas a partir da largura em que os dois cabem.
- **Treino:** o quadro de um lado e a leitura ao vivo do outro.
- **Lutador:** palco na largura toda; embaixo, o guia de um lado e os combos do outro.
- **Controles, Frames e Fichas:** blocos em colunas, tabelas na largura toda.
- **Escolha de jogo:** os três jogos ocupam a janela.
- **Quiz:** centralizado na altura, maior em janela grande.

Acima de 1920 px de largura o tamanho base cresce junto com a janela, até 22 px.

## Caminhos considerados

**Barra da janela.** (a) Pintar a do Windows de escuro: barato, mas continua sendo a do Windows. (b) Desenhar a nossa e tirar a do
sistema: foi o escolhido. (c) Abrir sempre em tela cheia: esconde o relógio e o jogo, e sair dela ainda precisaria de uma barra.

**Peças.** (a) Trocar cada controle por um feito do zero: dá controle total, mas refaz o teclado e o leitor de tela de cada lista. (b) Manter o
elemento e desenhar por cima: foi o escolhido. A lista aberta depende do WebView2 de 2025 em diante, que se atualiza sozinho no Windows;
sem ele, o campo continua o nosso e só a lista aberta é a do sistema. (c) Uma biblioteca de componentes: é o contrário do pedido.

**Preencher.** (a) Ampliar tudo com a janela: enche, mas mostra o mesmo tanto. (b) Redistribuir em colunas e só ampliar acima de 1920 px: foi o
escolhido.

## Fica fora

- Trocar as cores ou a letra de jogo.
- O menu de encaixe do Windows 11 ao parar no botão de maximizar: ele só existe no botão do próprio Windows. Win+Z e arrastar para a borda
  continuam.
- Barra própria no macOS.
