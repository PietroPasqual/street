import { describe, expect, it } from 'vitest';
import { allCombos, characters, getCharacter } from '../src/data/characters';
import { devices, controlTypes, glossary } from '../src/data/devices';
import { tokenize } from '../src/lib/notation';

const LAUNCH = [
  'ryu', 'ken', 'chun-li', 'guile', 'luke', 'jamie', 'kimberly', 'juri', 'manon',
  'marisa', 'jp', 'zangief', 'dee-jay', 'cammy', 'lily', 'e-honda', 'blanka', 'dhalsim',
];

describe('elenco', () => {
  it('contém os 18 personagens de lançamento', () => {
    const ids = characters.map((c) => c.id);
    for (const id of LAUNCH) expect(ids).toContain(id);
  });

  it('tem ids únicos', () => {
    const ids = characters.map((c) => c.id);
    expect(new Set(ids).size).toBe(ids.length);
  });

  it('todo personagem tem patch, resumo e ao menos um especial', () => {
    for (const c of characters) {
      expect(c.patch, c.id).toBeTruthy();
      expect(c.summary, c.id).toBeTruthy();
      expect(c.specials.length, c.id).toBeGreaterThan(0);
      expect(c.gamePlan.length, c.id).toBeGreaterThan(0);
    }
  });

  it('getCharacter encontra por id e devolve undefined para id inexistente', () => {
    expect(getCharacter('ryu')?.name).toBe('Ryu');
    expect(getCharacter('nao-existe')).toBeUndefined();
  });
});

describe('combos', () => {
  it('têm ids únicos no app inteiro', () => {
    const ids = allCombos().map((c) => c.id);
    expect(new Set(ids).size).toBe(ids.length);
  });

  it('apontam para personagens existentes', () => {
    for (const c of allCombos()) expect(getCharacter(c.characterId), c.id).toBeDefined();
  });

  it('têm comando legível e dica', () => {
    for (const c of allCombos()) {
      expect(tokenize(c.input).length, c.id).toBeGreaterThan(0);
      expect(c.tip, c.id).toBeTruthy();
    }
  });

  it('todos os comandos de especiais e golpes-chave são legíveis', () => {
    for (const ch of characters) {
      for (const m of [...ch.specials, ...ch.keyMoves]) {
        expect(tokenize(m.input).length, `${ch.id}: ${m.name}`).toBeGreaterThan(0);
      }
    }
  });
});

describe('guias de controle', () => {
  it('cobre teclado, controle e hitbox', () => {
    expect(devices.map((d) => d.id)).toEqual(['teclado', 'controle', 'hitbox']);
  });

  it('cada guia tem layout, ajustes e dicas', () => {
    for (const d of devices) {
      expect(d.layout.length, d.id).toBeGreaterThan(0);
      expect(d.settings.length, d.id).toBeGreaterThan(0);
      expect(d.tips.length, d.id).toBeGreaterThan(0);
    }
  });

  it('explica os tipos de controle e a notação', () => {
    expect(controlTypes.length).toBe(2);
    expect(glossary.length).toBeGreaterThan(0);
  });
});
