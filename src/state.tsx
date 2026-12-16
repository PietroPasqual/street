import { createContext, useContext } from 'react';
import type { NotationMode, Progress } from './lib/progress';

export type PageId = 'inicio' | 'controles' | 'personagens' | 'personagem' | 'combos' | 'treino';

export interface AppState {
  progress: Progress;
  learned: Set<string>;
  setNotation: (mode: NotationMode) => void;
  toggle: (comboId: string) => void;
  /** `target` é o id do personagem (página do personagem/combos) ou do combo (treino). */
  go: (page: PageId, target?: string) => void;
}

export const AppContext = createContext<AppState | null>(null);

export function useApp(): AppState {
  const ctx = useContext(AppContext);
  if (!ctx) throw new Error('useApp fora do AppContext');
  return ctx;
}
