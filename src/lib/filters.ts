import type { ComboWithCharacter } from '../data/characters';
import type { Difficulty, Resource } from '../data/types';

export interface ComboFilter {
  characterId?: string;
  difficulty?: Difficulty;
  resource?: Resource;
  onlyPending?: boolean;
}

export function filterCombos(combos: ComboWithCharacter[], f: ComboFilter, learned: Set<string> = new Set()): ComboWithCharacter[] {
  return combos.filter(
    (c) =>
      (!f.characterId || c.characterId === f.characterId) &&
      (!f.difficulty || c.difficulty === f.difficulty) &&
      (!f.resource || c.resource === f.resource) &&
      (!f.onlyPending || !learned.has(c.id)),
  );
}
