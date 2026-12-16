export type NotationMode = 'arrows' | 'numpad';

export interface Progress {
  learned: string[];
  notation: NotationMode;
  /** Último personagem aberto, para o "Continuar com…" do Início. */
  lastCharacter?: string;
}

export const PROGRESS_KEY = 'sf6guia:progress';
export const DEFAULT_PROGRESS: Progress = Object.freeze({ learned: [], notation: 'arrows' }) as Progress;

export function loadProgress(storage: Pick<Storage, 'getItem'>): Progress {
  try {
    const raw = storage.getItem(PROGRESS_KEY);
    if (!raw) return { ...DEFAULT_PROGRESS, learned: [] };
    const data: unknown = JSON.parse(raw);
    if (typeof data !== 'object' || data === null) return { ...DEFAULT_PROGRESS, learned: [] };
    const { learned, notation, lastCharacter } = data as Record<string, unknown>;
    if (!Array.isArray(learned) || !learned.every((x) => typeof x === 'string')) return { ...DEFAULT_PROGRESS, learned: [] };
    if (notation !== 'arrows' && notation !== 'numpad') return { ...DEFAULT_PROGRESS, learned: [] };
    // um último personagem estragado não pode apagar o progresso: só ele é descartado
    return typeof lastCharacter === 'string' && lastCharacter ? { learned, notation, lastCharacter } : { learned, notation };
  } catch {
    return { ...DEFAULT_PROGRESS, learned: [] };
  }
}

export function saveProgress(storage: Pick<Storage, 'setItem'>, p: Progress): void {
  try {
    storage.setItem(PROGRESS_KEY, JSON.stringify(p));
  } catch {
    // armazenamento cheio ou bloqueado: o progresso vale só nesta sessão
  }
}

export function toggleLearned(p: Progress, comboId: string): Progress {
  const learned = p.learned.includes(comboId) ? p.learned.filter((id) => id !== comboId) : [...p.learned, comboId];
  return { ...p, learned };
}

export function withLastCharacter(p: Progress, id: string): Progress {
  return { ...p, lastCharacter: id };
}
