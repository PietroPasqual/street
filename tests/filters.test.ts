import { describe, expect, it } from 'vitest';
import { filterCombos } from '../src/lib/filters';
import type { ComboWithCharacter } from '../src/data/characters';

const c = (id: string, characterId: string, difficulty: 1 | 2 | 3, resource: 'nenhum' | 'drive' | 'super'): ComboWithCharacter =>
  ({ id, characterId, difficulty, resource, name: id, input: '5LP', tip: 'x' });

const list = [c('a', 'ryu', 1, 'nenhum'), c('b', 'ryu', 2, 'drive'), c('d', 'ken', 1, 'super'), c('e', 'ken', 3, 'nenhum')];

describe('filterCombos', () => {
  it('sem filtro devolve tudo', () => {
    expect(filterCombos(list, {}).map((x) => x.id)).toEqual(['a', 'b', 'd', 'e']);
  });
  it('filtra por personagem', () => {
    expect(filterCombos(list, { characterId: 'ken' }).map((x) => x.id)).toEqual(['d', 'e']);
  });
  it('combina personagem, dificuldade e recurso', () => {
    expect(filterCombos(list, { characterId: 'ryu', difficulty: 2, resource: 'drive' }).map((x) => x.id)).toEqual(['b']);
  });
  it('onlyPending esconde os combos aprendidos', () => {
    expect(filterCombos(list, { onlyPending: true }, new Set(['a', 'd'])).map((x) => x.id)).toEqual(['b', 'e']);
  });
  it('devolve lista vazia quando nada combina', () => {
    expect(filterCombos(list, { characterId: 'ryu', resource: 'super' })).toEqual([]);
  });
});
