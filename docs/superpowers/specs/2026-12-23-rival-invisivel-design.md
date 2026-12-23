# Rival invisível

Estado: pedido pelo dono do projeto em 23/12/2026 ("faz com que ele bata em um outro boneco, para que caso saia muito rápido
às vezes não dê certo"; "ele se mantém, só se move quando é acertado, e ao parar eles voltam para a mesma distância ou a
distância para realizar o golpe"). Continua a [simulação do combo](2026-12-22-simulacao-do-combo-design.md), só no SF6.

## Por quê

A simulação só olhava para quem bate. Acertar o comando bastava em vários casos em que, no jogo, o golpe não sairia ou
passaria no vazio: um especial apertado logo depois de outro, um golpe com espera (`dl.`) emendado direto, um aperto no meio
de um Super.

**Seria um fracasso se:** reprovasse um combo que pega no jogo, ou se o mesmo aperto ora valesse, ora não.

## O rival

Fica parado e só se mexe quando apanha. Depois os dois voltam à distância que o golpe pede, então **a distância nunca
reprova**. O que conta é o tempo e o estado dele: preso, caindo ou já de pé. Nada disso aparece na tela, só o motivo.

| O que acontece | O que o Treino faz |
|---|---|
| Especial depois de um que só corta em Super, antes de o primeiro acabar | Ignora: "Cedo: 36f antes, o jogo ignora" |
| Aperto no meio de um golpe de que só se sabe a duração mínima (golpe no ar, Super, alguns especiais) | Ignora: "Cedo: o golpe anterior ainda não acabou" |
| Golpe com `dl.` sem espera nenhuma | Erro: "Cedo: espere um pouco antes deste golpe" |
| O rival caiu e já se levantou | Erro: "Tarde: 5f depois, o rival já levantou" |
| O rival está caindo e o golpe saiu mais de 10 frames depois do possível, ou a menos de 4 de ele levantar | Vale, com o aviso "Rival caindo: no jogo pode não pegar" |

O que o jogo ignora pode ser apertado de novo. **Pegou no jogo** (F10) continua valendo mais que tudo isso.

## Dados

Dois sinais novos na última coluna de `core/data/sf6/frames.json`, lidos das páginas da SuperCombo:

- **32:** o golpe só cancela em Super.
- **64:** a wiki não dá o tempo exato. O segundo número é o menor fim possível: o menor total entre as versões do golpe ou,
  no ar, o começo mais a pausa do acerto. Serve só para reprovar o que com certeza saiu cedo.

## O que ela ainda não sabe

- A altura exata do rival e o tamanho da espera do `dl.`: a wiki não publica. Por isso só a espera zero reprova, e a demora
  com ele caindo só avisa.
- Golpe no ar: quando o pulo permite apertar.

## Garantias nos testes

`core/tests/simulation.rs`: todos os combos do app no ritmo ensinado continuam passando e nenhum recebe o aviso de rival
caindo; cada linha da tabela tem teste, com o lado que passa e o que não passa.
