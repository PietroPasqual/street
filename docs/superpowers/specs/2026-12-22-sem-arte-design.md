# Modo sem arte oficial

Item 18 do P3.

## O que muda

- **No app:** `Ctrl+K` > "Mostrar iniciais no lugar dos retratos". Vale para todas as telas e entra no backup.
- **Na compilação:** `ui/Trunk.sem-arte.toml` gera a interface sem `ui/art/`, e `src-tauri/tauri.sem-arte.conf.json`, o
  instalador. Nessa forma as iniciais são a única opção.

## Regras

- As iniciais ("SB", "RY") usam a letra de título e a cor `--fighter`. Na escolha de jogo aparece a sigla do jogo.
- São decorativas, como os retratos: o nome está sempre em texto ao lado.
- Com as iniciais ligadas, nenhuma imagem de `art/` é pedida.
- `ui/sem-arte.html` é a mesma página sem a cópia da arte; um teste confere as duas.

## Fora do escopo

Desenhar retratos próprios.
