# Aviso de cedo e histórico do treino

Estado: pedido pelo dono do projeto em 22/12/2026 ("Clássico, pode fazer o aviso de cedo e o histórico").

## Por quê

O app só acusa atraso. Um golpe apertado cedo demais não sai no jogo, mas aqui conta como certo, e quem treina não sabe
se errou para antes ou para depois. E a conta da sessão some ao trocar de combo ou fechar o app.

**Seria um fracasso se:** o aviso reprovasse um combo que pegou no jogo ou se vendesse como medida do jogo. O app não vê a
tela, então "cedo" é sempre em relação ao ritmo da própria pessoa.

## De onde vem o tempo certo

1. **Confirmado (vence):** a pessoa acerta o combo, vê que pegou e aperta "Pegou no jogo" (F10). Vale o tempo daquele acerto.
2. **Costume:** sem confirmação, a mediana dos últimos 20 acertos, a partir de 5. Se a pessoa sempre aperta cedo, o costume
   também é cedo; por isso o texto diz de qual dos dois o tempo veio.
3. Tabela de frames por golpe: descartada. Hitstop e Counter mudam a conta e um número errado reprovaria acertos.

A referência fica parada durante a tentativa: só muda quando a próxima começa.

## Quando avisa

- Só no Treino, e só em golpe ligado por vírgula: ele espera o anterior acabar. Em cancelamento (`>`) e sequência (`~`) o
  jogo guarda o comando, e apertar cedo não derruba. Fica de fora também o golpe logo depois de um Drive Rush.
- Com 5 frames ou mais de diferença: "Cedo: 7f antes do seu costume" ou "Tarde: 7f depois do tempo confirmado".
- É aviso, não erro: a tentativa continua certa e a série continua. Se o golpe seguinte não veio, o aviso acompanha o motivo.

São 414 golpes em 212 dos 305 combos.

## Histórico

- Por combo e por dia (data do computador): tentativas e acertos no Treino e na Luta, e a melhor série. Até 60 dias de
  treino por combo. "Zerar" não apaga o histórico. Exercícios de movimento ficam de fora.
- No Treino: acerto por dia de treino, os últimos 14, com a tabela dos números.
- No Início: "Para revisar", até 3 combos com 5 tentativas ou mais e parados há 7 dias ou mais; primeiro os mais treinados.
- Fica em `hitconfirm:historico`, só neste computador, e entra no backup. Registro estragado descarta só ele mesmo.

## Tarefas

- [x] Núcleo: `core/src/history.rs`, backup e o atalho `Control::Confirm`, com testes.
- [x] Treino: aviso no passo, na frase do quadro e na janela compacta; botão "Pegou no jogo"; painel do histórico.
- [x] Início: "Para revisar".
- [x] Testes de interface, capturas, README e envio.
