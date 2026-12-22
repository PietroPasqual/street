# Versões Moderno e NEXUS dos combos

As versões antigas saíam de uma regra geral (todo especial virava SP + direção) e davam o golpe errado em boa parte
dos combos. Agora cada golpe segue uma fonte.

## Fontes

- **Moderno (SF6):** a coluna "modern" da tabela de golpes de cada lutador na SuperCombo.
- **NEXUS (Strive):** a lista de comandos oficial de cada lutador em guiltygear.com (Ver. 2.04), que mostra o
  Clássico e o NEXUS lado a lado. Os Behemoth Typhoon do Goldlewis vêm da Dustloop. A tabela lida está em
  `core/tests/nexus-oficial.txt`.

## Regras

- Com mais de um jeito de fazer, vale o mais simples (`236HP` do Ryu é `SP`); a força que não tem atalho sai pelo
  comando (`236L`).
- Golpe que não existe no Moderno: o combo não ganha versão. O app mostra o Clássico e diz o que falta
  (`modern_missing`). Não trocamos por um golpe parecido, porque a troca pode não ligar.
- Nenhuma fonte diz o comando: o combo fica em `core/tests/modern-pendentes.txt`, também no Clássico com aviso.
- NEXUS: 5P é `4L`, 2P é `1L`, 5K é `5L`; S é M e H é H. O 6S do Ragna e o 6K do Happy Chaos são `3M`.

## Testes

`core/tests/data.rs` confere cada combo do Strive com a tabela oficial e cada combo do SF6 com a tabela de golpes.

## Fora

Confirmar as rotas jogando: a fonte garante o comando, não que o combo ligue com o tempo do SP.
