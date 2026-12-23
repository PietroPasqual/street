# Zona morta e teste de drift

Item 10 do P2.

## O que muda

A calibração do Treino ganha:

- **Zona morta da alavanca**, de 5% a 80% (padrão: 50%, onde as direções sempre contaram).
- **Testar o drift**: a pessoa solta a alavanca por 4 segundos. O app diz quanto ela se mexeu sozinha e, se passou da
  zona morta, oferece um valor que cobre.

## Regras

- Só lê o controle; nada é enviado a ele nem ao jogo.
- A zona morta é radial, por alavanca, e vale para a leitura da casca e a do navegador. Fica em
  `hitconfirm:zona-morta` e entra no backup.
- Durante o teste a casca recebe zona morta zero; ao fim, ou ao sair do Treino, volta a escolhida.
- Fora do Treino a leitura continua dormindo.
- Se a alavanca foi mexida durante o teste, o app pede para repetir em vez de sugerir um valor.
- Só a zona morta decide quando uma direção conta (pedido do dono do projeto em 23/12/2026: "deixa o ajuste da tela
  decidir"). Antes havia um limite fixo de 50% por cima dela. Quem já tinha escolhido um valor passa a ter exatamente ele.
- Direcional que chega como eixo não é alavanca: continua valendo a metade do curso.

## Limites

No Linux, a biblioteca `gilrs` aplica a zona morta do próprio controle antes: um drift menor que ela não aparece no
teste. No Windows (XInput) o valor chega cru.

## Fora do escopo

Zona morta por alavanca, curva de resposta e gatilhos.
