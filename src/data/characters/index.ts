import type { Character, Combo } from '../types';
import { launch } from './launch';
import { dlc } from './dlc';

export const characters: Character[] = [...launch, ...dlc];

const byId = new Map(characters.map((c) => [c.id, c]));

export function getCharacter(id: string): Character | undefined {
  return byId.get(id);
}

export type ComboWithCharacter = Combo & { characterId: string };

export function allCombos(): ComboWithCharacter[] {
  return characters.flatMap((c) => c.combos.map((combo) => ({ ...combo, characterId: c.id })));
}
