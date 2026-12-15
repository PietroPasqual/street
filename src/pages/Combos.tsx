import { useState } from 'react';
import { allCombos, characters, getCharacter } from '../data/characters';
import { DIFFICULTY_LABEL, RESOURCE_LABEL, type Difficulty, type Resource } from '../data/types';
import { filterCombos } from '../lib/filters';
import { ComboRow } from '../components/ComboRow';
import { useApp } from '../state';

const COMBOS = allCombos();

export function Combos({ initialCharacter }: { initialCharacter?: string }) {
  const { learned } = useApp();
  const [characterId, setCharacterId] = useState(initialCharacter ?? '');
  const [difficulty, setDifficulty] = useState('');
  const [resource, setResource] = useState('');
  const [onlyPending, setOnlyPending] = useState(false);

  const shown = filterCombos(
    COMBOS,
    {
      characterId: characterId || undefined,
      difficulty: difficulty ? (Number(difficulty) as Difficulty) : undefined,
      resource: (resource || undefined) as Resource | undefined,
      onlyPending,
    },
    learned,
  );
  const reset = () => { setCharacterId(''); setDifficulty(''); setResource(''); setOnlyPending(false); };

  return (
    <div className="page">
      <header className="page__header">
        <h1>Combos</h1>
        <p className="page__lede">Filtre por personagem e pelo que o combo gasta. Marque os que você já executa com consistência.</p>
      </header>

      <form className="filters" onSubmit={(e) => e.preventDefault()}>
        <label>
          <span>Personagem</span>
          <select value={characterId} onChange={(e) => setCharacterId(e.target.value)}>
            <option value="">Todos</option>
            {characters.map((c) => <option key={c.id} value={c.id}>{c.name}</option>)}
          </select>
        </label>
        <label>
          <span>Dificuldade</span>
          <select value={difficulty} onChange={(e) => setDifficulty(e.target.value)}>
            <option value="">Todas</option>
            {([1, 2, 3] as Difficulty[]).map((d) => <option key={d} value={d}>{DIFFICULTY_LABEL[d]}</option>)}
          </select>
        </label>
        <label>
          <span>Recurso</span>
          <select value={resource} onChange={(e) => setResource(e.target.value)}>
            <option value="">Qualquer</option>
            {(Object.keys(RESOURCE_LABEL) as Resource[]).map((r) => <option key={r} value={r}>{RESOURCE_LABEL[r]}</option>)}
          </select>
        </label>
        <label className="check">
          <input type="checkbox" checked={onlyPending} onChange={(e) => setOnlyPending(e.target.checked)} />
          <span>Só os que faltam</span>
        </label>
      </form>

      <p className="count" aria-live="polite">{shown.length} {shown.length === 1 ? 'combo' : 'combos'}</p>

      {shown.length === 0 ? (
        <div className="empty">
          <p><strong>Nenhum combo encontrado</strong> com esses filtros.</p>
          <button type="button" className="link" onClick={reset}>Limpar filtros</button>
        </div>
      ) : (
        <ul className="combos">
          {shown.map((c) => <ComboRow key={c.id} combo={c} characterName={getCharacter(c.characterId)?.name} />)}
        </ul>
      )}
    </div>
  );
}
