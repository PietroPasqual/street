# Revisão dos combos do Strive e do patch 2.0510 do SF6

Data da conferência: 23/12/2026. O pedido: alguns combos do Guilty Gear não saíam no jogo, e faltava saber se o patch
do Street Fighter 6 mexeu em algum combo do guia.

## Guilty Gear -Strive- (Ver. 2.04)

Os 367 combos foram comparados com a lista oficial de comandos, as notas das versões 2.00 e 2.04 e as rotas da Dustloop.

| Causa | O que mudou no guia |
| --- | --- |
| Comando escrito numa abreviação que não existe no jogo | Sol: `623HH` → `623H~6H` (frente + H na subida) e `236KK` → `236K~K`; Bridget: `6246H` → `632146H` |
| Rota copiada sem o golpe do meio | Chipp: entre um 6H e outro vai c.S e depois 2K; Ragna: é f.S, não 5S |
| Rota de Counter Hit sem o `CH` | May (3), Anji, Ky e Jack-O |
| Clean Hit sem o `CL` | Sin, no Overdrive do canto |
| Rota que a 2.00 quebrou | Leo (5H não emenda mais no 214S; 6H não levanta no chão; sem Roman Cancel depois do Overdrive invencível), Anji (2H não levanta no chão), Zato (Wild Assault saiu), Sin (214S~S não quica mais), Happy Chaos (arma refeita) |
| Rota melhor ou mais nova na wiki | Dust carregado do Bedman e do Happy Chaos |

As rotas do Ky e da Jack-O repetiam outra do mesmo lutador e deram lugar a rotas novas. As três rotas do Leo que
terminam no 214[S] são o começo de rotas da Dustloop, cortadas antes dos golpes de costas; por isso ficam sem dano.

Tela Controles: o Wild Assault saiu; Burst é D + S ou D + H; Deflect Shield é trás + D + P ou K; entrou o Counter Blitz.

O que não deu para confirmar: rotas que a Dustloop testou antes da 2.00 e que nenhuma nota oficial contradiz ficaram como
estavam. O segundo chute do Sol no NEXUS (`SP~SP`) segue a regra das outras continuações; a lista oficial não o traz.

## Street Fighter 6 (2.0510, 17/12/2026)

- Nenhuma ligação dos combos do guia quebrou com o patch.
- Ken no Moderno trocou de comandos: SP = Jinrai médio, Auto+SP = Jinrai OD, 1SP/2SP/3SP = Hadoken, 5M = 5MP,
  5M~M = 5MP~HP, Auto+M = 2MP. O 5MK saiu do Moderno, então o target combo dele só sai no Clássico.
- Dano: o 214PP do Ryu ganhou 30% de scaling inicial (6704 → 5567) e o 214PP do Blanka ganhou 20% (4400 → 3600). São
  contas com as regras de scaling, não medições no jogo.
- Frames: `tools/golpes-oficial.json` guarda os valores da nota oficial que a wiki ainda não trocou. O `tools/golpes.py`
  usa cada um só enquanto a wiki mostra o velho, e avisa se ela mostrar um terceiro valor.

## O que segura isso

`core/tests/rotas.rs`: todo especial do Strive está na lista oficial de comandos; combo de Counter Hit diz `CH`; nenhum
lutador repete rota; nada do que a 2.00 tirou volta; a tela Controles ensina os comandos de hoje; e os comandos do Ken,
os danos e os frames da 2.0510.

## Fontes

- https://www.guiltygear.com/ggst/en/news/post-2851/ (2.00), post-5378 (2.04) e a lista de comandos em /ggst/en/character/
- https://www.dustloop.com/w/GGST (rotas e versão em que cada uma foi testada)
- https://www.eventhubs.com/news/2026/dec/16/street-fighter-6-patch-notes/ (texto oficial da 2.0510)
- https://wiki.supercombo.gg/w/Street_Fighter_6 (scaling e frames)
