# Revisão pós-luta e diário

Estado: pedido pelo dono do projeto em 22/12/2026, no documento mestre (item 5 do P1). Só no Street Fighter 6, o único jogo com
leitura de comandos.

## Por quê

No meio de uma luta ninguém lê o motivo de um erro, e um app que acende, toca ou dá dica enquanto se joga parece ajuda ao vivo.
A Luta passa a só gravar; o que aprender com ela vem depois.

## Durante a luta

- A janela compacta tem 220 × 36 e mostra `Gravando · N momentos`. Nada pisca, toca ou muda de cor quando um combo sai ou quebra.
- O quadro diz o mesmo. Som, ritmo (F3), lado (F2), resumo da sessão e histórico ficam de fora.
- Um momento é uma tentativa que passou do primeiro golpe. O lado sai dos comandos.
- A gravação é de um combo só: o seletor e o F8 travam enquanto houver momentos. F9 descarta e começa outra.

## Depois

- Encerrar, F6, o botão Treino ou sair da tela param a gravação. Sem momentos, não há revisão, e a anterior continua lá.
- A revisão tem a conta, o passo que mais quebrou e um cartão por momento: o que você fez, como corrigir e os apertos.
- O cartão abre o combo da luta no trecho e no lado do erro, ou toca o ritmo daquele passo.
- Ficam os 120 momentos mais novos, só na memória. A conta é da luta inteira.
- O diário só guarda o que a pessoa mandar: rival, resultado e marcas prontas, sem texto livre. São as 100 lutas mais novas, em
  `hitconfirm:diario`, dentro do backup.

## O que o app não afirma

Ele lê os comandos, nunca a tela nem a memória do jogo. Por isso o cartão de acerto fala de comandos e tempo limpos, não de combo
confirmado, e o conselho de confirmar o golpe só aparece em combo com cancelamento.

## Onde fica

`core/src/input/fight.rs` (tentativas, lado e causa), `core/src/review.rs` (momentos, cartões e resumo), `core/src/diary.rs`,
`ui/src/components/fight_review.rs` e `ui/src/pages/training/mod.rs`. Testes: `core/tests/{review,diary,input_fight}.rs` e
`tests/e2e/treino-luta.spec.ts`.
