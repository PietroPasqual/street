import { useEffect, useMemo, useRef, useState } from 'react';
import { AppContext, type AppState, type PageId } from './state';
import { loadProgress, saveProgress, toggleLearned, type Progress } from './lib/progress';
import { Sidebar } from './components/Sidebar';
import { Home } from './pages/Home';
import { Controls } from './pages/Controls';
import { Characters } from './pages/Characters';
import { CharacterDetail } from './pages/CharacterDetail';
import { Combos } from './pages/Combos';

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
  const [characterId, setCharacterId] = useState<string | undefined>();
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
      go: (next, id) => {
        setPage(next);
        setCharacterId(id);
        mainRef.current?.scrollTo({ top: 0 });
        mainRef.current?.focus();
      },
    }),
    [progress],
  );

  return (
    <AppContext.Provider value={state}>
      <div className="shell">
        <Sidebar current={page} />
        <main className="main" ref={mainRef} tabIndex={-1}>
          {page === 'inicio' && <Home />}
          {page === 'controles' && <Controls />}
          {page === 'personagens' && <Characters />}
          {page === 'personagem' && characterId && <CharacterDetail id={characterId} />}
          {page === 'combos' && <Combos initialCharacter={characterId} />}
        </main>
      </div>
    </AppContext.Provider>
  );
}
