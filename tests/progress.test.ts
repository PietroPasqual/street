import { describe, expect, it } from 'vitest';
import { DEFAULT_PROGRESS, loadProgress, saveProgress, toggleLearned, withLastCharacter, PROGRESS_KEY } from '../src/lib/progress';

const store = (value: string | null) => ({ getItem: () => value });

describe('loadProgress', () => {
  it('usa o padrão quando não há nada salvo', () => {
    expect(loadProgress(store(null))).toEqual({ learned: [], notation: 'arrows' });
  });
  it('usa o padrão com JSON corrompido', () => {
    expect(loadProgress(store('{{'))).toEqual(DEFAULT_PROGRESS);
  });
  it('usa o padrão com campos de tipo errado', () => {
    expect(loadProgress(store('{"learned":5,"notation":"x"}'))).toEqual(DEFAULT_PROGRESS);
  });
  it('lê um progresso válido', () => {
    expect(loadProgress(store('{"learned":["ryu-1"],"notation":"numpad"}'))).toEqual({ learned: ['ryu-1'], notation: 'numpad' });
  });
  it('não quebra se o storage lançar erro', () => {
    expect(loadProgress({ getItem: () => { throw new Error('bloqueado'); } })).toEqual(DEFAULT_PROGRESS);
  });
});

describe('saveProgress', () => {
  it('grava na chave do app', () => {
    const saved: Record<string, string> = {};
    saveProgress({ setItem: (k, v) => { saved[k] = v; } }, { learned: ['a'], notation: 'numpad' });
    expect(JSON.parse(saved[PROGRESS_KEY])).toEqual({ learned: ['a'], notation: 'numpad' });
  });
});

describe('toggleLearned', () => {
  it('adiciona e remove sem duplicar', () => {
    const p1 = toggleLearned(DEFAULT_PROGRESS, 'ryu-1');
    expect(p1.learned).toEqual(['ryu-1']);
    expect(toggleLearned(p1, 'ryu-1').learned).toEqual([]);
    expect(DEFAULT_PROGRESS.learned).toEqual([]);
  });
});

describe('último personagem visto', () => {
  it('lê lastCharacter válido', () => {
    expect(loadProgress(store('{"learned":[],"notation":"arrows","lastCharacter":"ryu"}'))).toEqual({ learned: [], notation: 'arrows', lastCharacter: 'ryu' });
  });
  it('ignora lastCharacter de tipo errado, mantendo o resto', () => {
    expect(loadProgress(store('{"learned":["a"],"notation":"numpad","lastCharacter":5}'))).toEqual({ learned: ['a'], notation: 'numpad' });
  });
  it('withLastCharacter troca só o último personagem', () => {
    expect(withLastCharacter({ learned: ['a'], notation: 'numpad', lastCharacter: 'ken' }, 'ryu')).toEqual({ learned: ['a'], notation: 'numpad', lastCharacter: 'ryu' });
  });
});
