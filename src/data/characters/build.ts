import type { Character, Combo, Difficulty, Move, Resource } from '../types';

export const PATCH = 'Temporada 3 (2026)';

export const m = (name: string, input: string, note?: string): Move => (note ? { name, input, note } : { name, input });

type ComboSpec = [name: string, input: string, difficulty: Difficulty, resource: Resource, damage: number | undefined, tip: string, extra?: Partial<Combo>];

export function char(c: Omit<Character, 'combos' | 'patch'> & { patch?: string; combos?: ComboSpec[] }): Character {
  const combos = (c.combos ?? []).map(([name, input, difficulty, resource, damage, tip, extra], i): Combo => ({
    id: `${c.id}-${i + 1}`,
    name,
    input,
    difficulty,
    resource,
    ...(damage !== undefined ? { damage } : {}),
    tip,
    ...extra,
  }));
  return { ...c, patch: c.patch ?? PATCH, combos };
}
