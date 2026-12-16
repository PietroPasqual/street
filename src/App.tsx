import { useEffect, useMemo, useRef, useState } from 'react';
import { AppContext, NAV_ITEMS, type AppState, type PageId } from './state';
import { loadProgress, saveProgress, toggleLearned, withLastCharacter, withLastCombo, type Progress } from './lib/progress';
import { Sidebar } from './components/Sidebar';
import { Home } from './pages/Home';
import { Controls } from './pages/Controls';
import { Characters } from './pages/Characters';
import { CharacterDetail } from './pages/CharacterDetail';
import { Combos } from './pages/Combos';
import { Training } from './pages/Training';

function safeStorage(): Storage | null {
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}

export function App() {
  const storage = safeStorage();
  const [progress, setProgress] = useState<Progress>(() =>
    storage ? loadProgress(storage) : { learned: [], notation: 'arrows' },
  );
  const [page, setPage] = useState<PageId>('inicio');
  const [target, setTarget] = useState<string | undefined>();
  const mainRef = useRef<HTMLElement>(null);

  useEffect(() => {
    if (storage) saveProgress(storage, progress);
  }, [progress, storage]);

  const state = useMemo<AppState>(
    () => ({
      progress,
      learned: new Set(progress.learned),
      setNotation: (notation) => setProgress((p) => ({ ...p, notation })),
      toggle: (id) => setProgress((p) => toggleLearned(p, id)),
      setLastCombo: (id) => setProgress((p) => withLastCombo(p, id)),
      go: (next, id) => {
        if (next === 'personagem' && id) setProgress((p) => withLastCharacter(p, id));
        setPage(next);
        setTarget(id);
        mainRef.current?.scrollTo({ top: 0 });
        mainRef.current?.focus();
      },
    }),
    [progress],
  );

  // Atalhos 1–5 para as telas do menu. No Treino as teclas são do jogo; num campo, o número é texto.
  const { go } = state;
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.defaultPrevented || e.repeat || e.ctrlKey || e.altKey || e.metaKey || e.shiftKey || page === 'treino') return;
      const el = e.target as HTMLElement | null;
      if (el && (el.isContentEditable || el.closest('input, select, textarea'))) return;
      const n = Number(e.key);
      if (!Number.isInteger(n) || n < 1 || n > NAV_ITEMS.length) return;
      e.preventDefault();
      go(NAV_ITEMS[n - 1].id);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [page, go]);

  return (
    <AppContext.Provider value={state}>
      <div className="shell">
        <Sidebar current={page} />
        <main className="main" ref={mainRef} tabIndex={-1}>
          {page === 'inicio' && <Home />}
          {page === 'controles' && <Controls />}
          {page === 'personagens' && <Characters />}
          {page === 'personagem' && target && <CharacterDetail id={target} />}
          {page === 'combos' && <Combos initialCharacter={target} />}
          {page === 'treino' && <Training key={target ?? ''} initialCombo={target ?? progress.lastCombo} />}
        </main>
      </div>
    </AppContext.Provider>
  );
}
