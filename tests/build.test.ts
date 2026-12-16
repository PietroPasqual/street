import { describe, expect, it } from 'vitest';
import { char, m } from '../src/data/characters/build';

const base = {
  id: 'teste', name: 'Teste', archetype: 'x', difficulty: 1 as const, color: '#000', release: 'Ano 1' as const,
  summary: 's', strengths: [], weaknesses: [], specials: [m('A', '236P')], supers: [], keyMoves: [], gamePlan: ['g'],
};

describe('ids de combo', () => {
  it('não mudam quando a ordem dos combos muda', () => {
    const a = char({ ...base, combos: [['Leves', '5LP', 1, 'nenhum', undefined, 't'], ['Fortes', '5HP', 1, 'nenhum', undefined, 't']] });
    const b = char({ ...base, combos: [['Fortes', '5HP', 1, 'nenhum', undefined, 't'], ['Leves', '5LP', 1, 'nenhum', undefined, 't']] });
    const idOf = (c: typeof a, name: string) => c.combos.find((x) => x.name === name)!.id;
    expect(idOf(a, 'Leves')).toBe(idOf(b, 'Leves'));
    expect(idOf(a, 'Fortes')).toBe(idOf(b, 'Fortes'));
  });

  it('gera ids legíveis a partir do nome', () => {
    const c = char({ ...base, combos: [['Confirmação leve', '5LP', 1, 'nenhum', undefined, 't']] });
    expect(c.combos[0].id).toBe('teste-confirmacao-leve');
  });
});
