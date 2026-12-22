# Meus combos: escrever, exportar e importar

Item 13 do P2.

## O que muda

A página de cada lutador ganha **Meus combos**: escrever uma rota, mudar, apagar, exportar as do lutador num arquivo
JSON e importar o arquivo de alguém. O combo próprio aparece no Treino, depois dos do app, e na paleta.

## Regras

- Ficam em `hitconfirm:combos` e entram no backup. O id começa com `meu-`, que nenhum combo do app usa.
- O comando é conferido por `notation.rs` e `combo.rs`, com o motivo do erro em português enquanto se escreve.
  No SF6 e no Strive, digitar em minúsculas vale; no Tekken a maiúscula muda a direção, então não.
- A versão Moderno/NEXUS é opcional. Sem ela, o app diz que falta em vez de adivinhar.
- Combos próprios não entram na contagem "x de y" do lutador, no Início nem na tela Combos: esses números são do app.
- Apagar pede um segundo clique e tira o combo dos aprendidos e do histórico.
- Mudar os golpes esquece o ritmo da rota antiga (acertos e tempos confirmados); os dias de treino ficam.

## Arquivo importado

- Até 64 KB (conferido antes de ler) e 100 combos; no app cabem 200.
- Cada combo passa pela mesma conferência de quem escreve. O que não serve fica de fora com o motivo; o resto entra.
- Nome e dica são uma linha de texto, sem caracteres de controle ou de direção, e nunca viram HTML.
- O id do arquivo é ignorado. Um combo igual a outro que já existe não entra de novo.

## Fora do escopo

Lista pública de combos, link de compartilhamento e combos próprios na tela Combos.
