# Janela compacta com Treino e Luta, e leitura mais fiel

Estado: aprovado pelo dono do projeto em 22/12/2026. Plano em `docs/superpowers/plans/2026-12-22-treino-luta.md`.
O modo Luta descrito aqui (360 × 44, conta e resultado aceso) foi trocado pela gravação muda com revisão depois:
`2026-12-22-revisao-pos-luta-design.md`.

## Por quê

A janela compacta é usada por cima do Street Fighter 6 em dois momentos: repetindo um combo no Training Mode e
durante as lutas. Hoje ela só serve ao primeiro, e mesmo nele ocupa espaço demais e aprova combos que o jogo derruba.

**Objetivo:** olhar de relance, sem tirar a mão do controle nem perder o jogo de vista, e confiar no que está escrito.

**Seria um fracasso se:** a janela roubasse o foco do jogo, acusasse erro em golpe solto durante a luta ou reprovasse
um combo que o jogo aceita. Na dúvida, o juiz aprova.

## Medições

- `2MK > 236HP` passa com 48 frames entre os golpes.
- 65 dos 305 combos do SF6 terminam num passo não lido: "Acertou!" sai antes do fim.
- Seis `2MK` soltos no meio de outros golpes e um combo certo viram 6 erros e 1 acerto.
- O cartão (620×340) cobre 10% de uma tela Full HD; a faixa (720×140), 5%, fora a barra de título do Windows.

## Caminhos considerados

1. **Botão Treino / Luta com atalho (escolhido).** Cada modo faz uma coisa bem feita. Custo: lembrar de trocar.
2. Troca automática pelo ritmo. Não exige nada, mas erra num treino ruim e mistura as contas.
3. Um modo só, sempre quieto. Mais simples, mas o treino perde o aviso imediato do primeiro erro.

## Parte 1: leitura (vale para os dois modos)

**Tempo de cancelamento.** Depois de um normal, o passo ligado por `>` tem limite próprio, do aperto do normal ao
aperto do golpe seguinte:

| Normal | Mediana de início + janela de cancelamento | Limite no app |
|---|---|---|
| Fraco | 17,5 frames | 24 frames |
| Médio | 22 frames | 30 frames |
| Forte | 27 frames | 36 frames |

As medianas vêm de 88 normais de dez lutadores na wiki SuperCombo. O limite fica acima delas de propósito. Mensagem:
"Tarde: 48f". Ligações por `,` e `~` e cancelamentos de especiais seguem com os limites de hoje. Normal com janela
maior que o limite na wiki entra numa lista de exceções.

**Fim do combo.** O combo só fecha depois do último comando que dá para ler. No fim do combo, passam a ser lidos:

- Super: o botão certo e ao menos uma meia-lua do movimento. `SA1`, `SA2` e `SA3` usam o comando do lutador; se houver
  mais de um com o mesmo nível, qualquer um vale.
- Golpe aéreo: o botão certo e uma direção para cima nos 60 frames anteriores.
- Drive Rush (`MP+MK`) e Drive Impact (`HP+HK`).

Movimento de Super incompleto nunca reprova sozinho; se o tempo acabar, a mensagem é "Faltou o SA3". No meio do
combo, esses passos seguem como hoje.

**Carga.** Tempo de carga e tempo para apertar depois de soltar passam a ser do golpe, com os valores da wiki (Guile:
45 frames de carga e 10 a 13 depois de soltar). Sem valor conhecido: 40 e 15.

## Parte 2: a janela

Uma janela só, no lugar do Cartão e da Faixa, com uma forma para cada modo:

```
Treino (560×110)   P1  3 seguidos   ✓ ↓MK   [ ↓↘→ HP ]   SA3
                                    Tarde: 48f

Luta (360×44)      ↓MK > ↓↘→HP                 3 de 4
```

- Sem barra de título do Windows. Arrasta-se por qualquer parte sem botão.
- Clicar nela não tira o foco do jogo.
- Posição salva para cada modo. Se o monitor sumir, volta para dentro da tela.
- Fundo só atrás das teclas e do texto; o resto é transparente. O contraste do texto continua em 4,5:1.
- O motivo do erro tem uma linha fixa e curta: nada muda de lugar quando ele aparece.
- Botões só com o mouse em cima: Treino / Luta, próximo combo, zerar, som, cliques passam, desempenho máximo e sair.
- Combo longo: mostra o passo anterior, o da vez e os dois seguintes.

A tela normal do Treino continua igual e ganha o mesmo botão Treino / Luta. O modo escolhido fica salvo.

## Parte 3: o modo Luta

- **O que conta como tentativa:** a que chegou ao segundo golpe certo, ou a que quebrou num aperto do botão certo com
  movimento ou tempo errado. Sem a segunda regra, combo de dois golpes nunca teria erro. Golpe solto não conta.
- **Lado automático:** na luta os lados trocam o tempo todo, e usar o F2 a cada pulo é inviável. O app lê os comandos
  nas duas orientações e fica com a que avançou mais. Se o combo é igual dos dois lados, conta sem lado.
- **Quieta:** a linha acende por 2 segundos quando o combo sai ("Saiu") ou quebra (motivo curto). Sem som por padrão.
- **Conta separada:** o Resumo da sessão mostra Treino e Luta em contas próprias. Só o Treino sugere marcar o combo
  como aprendido.
- "Saiu" quer dizer comandos certos. O app não sabe se o golpe pegou, e a janela não diz "Acertou" na luta.

## Atalhos

| Ação | Tecla | Controle |
|---|---|---|
| Trocar lado (só no Treino) | F2 | a calibrar |
| Pausar leitura | F4 | a calibrar |
| Treino / Luta | F6 | a calibrar |
| Esconder / mostrar | F7 | a calibrar |
| Próximo combo | F8 | a calibrar |
| Zerar | F9 | a calibrar |

- No controle não há padrão: todo botão já faz algo no jogo, e o jogo também recebe o aperto. A calibração avisa.
- Quem já tem calibração salva recebe as teclas novas, menos as que já usa em outra coisa.

## Restrições técnicas

- Tauri 2.13: `set_decorations(false)`, `set_focusable(false)` (no Windows, `WS_EX_NOACTIVATE`) e `start_dragging`.
- Esconder é deixar transparente e passar os cliques, não `hide()`: página oculta pode parar de receber controle.
- Regras de contagem, lado automático, tempos e posição ficam em `core/`, com testes, sem depender do Windows.
- O juiz usa um relógio só e continua sem ler nada do jogo.

## Acrescentado em 22/12/2026, a pedido do dono

- **Drive Rush, golpe aéreo, Super e Drive Impact contam em qualquer ponto do combo**, não só no fim. Quem usa um botão
  só para Drive Parry ou Drive Impact pode calibrá-lo (H e Y por padrão).
- **Treino por situação:** filtro de situação no Treino e um guia do Modo de Treinamento, deduzido do combo (situação,
  counter, barras que ele gasta), em `core/src/setup.rs`. Nome de opção sem fonte não vai entre aspas.
- A opacidade e o Desempenho máximo saíram da barra da janela para a calibração.

## Fora deste trabalho

Aviso de movimento lento; conflito entre `236` e `623`; leitura no
controle Moderno; troca automática de modo; leitura de comandos no Tekken 8 e no Strive.

## Como conferir

- Testes do juiz para cada medição acima, dos dois lados do limite.
- Playwright: os dois modos, atalhos, conta separada, linha de erro fixa e combo mais longo sem corte.
- Só no PC do dono, com o jogo aberto: foco ao clicar, posição ao reabrir, transparência, queda de FPS e DualSense.

## Decisões tomadas por quem escreveu

A troca do Cartão e da Faixa por uma janela só, os tamanhos, as teclas F6 a F9, os limites de 24, 30 e 36 frames, os 2
segundos aceso, o lado automático e a regra do botão certo.
