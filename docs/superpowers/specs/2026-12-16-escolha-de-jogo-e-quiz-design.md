# Escolha de jogo e quiz de nível

Data: 2026-12-16. Aprovado na conversa ("Pode continuar").

## Intenção

O Hit Confirm deixa de ser "um guia de SF6" e vira um guia de jogos de luta. O SF6 foi o começo por ser
o mais simples; Tekken, Guilty Gear e outros entram depois. Ao abrir, a pessoa escolhe o jogo e responde
um quiz curto que descobre o nível dela, para o app recomendar por onde começar.

## Objetivos

- Tela "Escolha seu jogo": Street Fighter 6 disponível; Tekken 8 e Guilty Gear -Strive- como "em breve".
- Quiz de 3 perguntas, uma por tela, que dá Iniciante, Intermediário ou Avançado (dá para pular).
- O nível **recomenda, não esconde**: o início mostra lutadores e combos do nível; o resto do app fica igual.
- Dados organizados por jogo, para que um jogo novo seja só conteúdo novo.

## Fora do escopo

- Conteúdo, notação ou leitor de inputs de Tekken e Guilty Gear (os cartões "em breve" não abrem nada).
- Esconder ou travar conteúdo pelo nível.

## Anti-objetivos

- Perder o progresso de quem já usa o app (combos aprendidos, calibração, último lutador).
- Obrigar a refazer o quiz ou a escolha a cada abertura.
- Usar logo ou arte de Tekken ou Guilty Gear nos cartões "em breve" (só nome e cor).

## Abordagens consideradas

1. **Registro de jogos no núcleo + telas novas (escolhida).** O núcleo ganha a lista de jogos (id, nome,
   cor, disponível ou não); a interface ganha as telas de escolha e de quiz; o progresso ganha nível e
   jogo. Pouco código agora e o encaixe de um jogo novo já tem lugar.
2. **Notação e dados genéricos já agora** (modelo de botões por jogo, leitor de Tekken etc.). Prepara
   tudo, mas é muito trabalho sem nenhum jogo novo para validar. Descartada por enquanto.
3. **Só uma tela de abertura com cartões fixos.** Rápida, mas um jogo novo exigiria refazer a estrutura.
   Descartada.

## Como funciona

- **Primeira abertura** (sem jogo escolhido salvo): mostra "Escolha seu jogo". Clicar em SF6 abre o quiz.
  Quem já usava o app passa pela escolha uma vez e cai no SF6 com tudo intacto.
- **Quiz** (cada resposta vale 0, 1 ou 2; soma 0–1 Iniciante, 2–4 Intermediário, 5–6 Avançado):
  1. Há quanto tempo você joga jogos de luta? — Estou começando / Alguns meses / Anos
  2. Você já faz combos de 3 golpes ou mais? — Ainda não / No treino / Em partida
  3. Você já cancela um golpe num especial? — Não sei o que é / Às vezes / Sempre
  Ao final: "Seu nível: X" e o botão "Começar". "Pular" em qualquer pergunta vai para o início sem nível.
- **Efeito do nível no início:** a fileira "Bons para começar" vira "Para o seu nível" e mostra lutadores com
  combos na dificuldade do nível (1, 2 ou 3; se faltar, completa com a mais próxima). Sem nível, fica como hoje.
- **Menu lateral:** a frase "para Street Fighter 6" vem do jogo escolhido; no pé, o nível atual com
  "Refazer quiz" e o link "Trocar jogo".
- **Armazenamento:** o jogo escolhido fica numa chave própria, `hitconfirm:jogo` (vale para o app todo);
  o nível fica no progresso do jogo (campo novo `level`, opcional, então o progresso antigo abre igual e o
  nível pode ser diferente em cada jogo). Chaves `sf6guia:*` mantidas.
- **Pular** nunca apaga um nível já salvo (quem refaz o quiz e pula continua com o nível antigo).
- Nas telas de escolha e de quiz não há menu lateral, e os atalhos 1–5 ficam desligados.

## Decisões deixadas para quem implementa

- Texto exato de apoio nas telas, mantendo o tom do app.
- Visual das telas no estilo Arena (placas diagonais, cartões com corte), cores dos cartões "em breve".
