import { useState } from 'react';
import { characters } from '../data/characters';
import { DIFFICULTY_LABEL } from '../data/types';
import { useApp } from '../state';

const normalize = (s: string) => s.normalize('NFD').replace(/[̀-ͯ.\s-]/g, '').toLowerCase();

export function Characters() {
  const { go, learned } = useApp();
  const [query, setQuery] = useState('');
  const q = normalize(query);
  const shown = characters.filter((c) => !q || normalize(c.name).includes(q) || normalize(c.archetype).includes(q));

  return (
    <div className="page">
      <header className="page__header">
        <h1>Personagens</h1>
        <p className="page__lede">Escolha um lutador para ver golpes especiais, Super Arts, plano de jogo e combos.</p>
      </header>
      <label className="search">
        <span>Buscar personagem</span>
        <input type="search" value={query} onChange={(e) => setQuery(e.target.value)} placeholder="Nome ou estilo, ex.: agarrador" />
      </label>
      {shown.length === 0 && <p className="empty">Nenhum personagem com “{query}”. Tente o nome ou um estilo, como zoneador.</p>}
      <ul className="roster" aria-label="Elenco">
        {shown.map((c) => (
          <li key={c.id}>
            <button type="button" className="tile" style={{ '--accent': c.color } as React.CSSProperties} onClick={() => go('personagem', c.id)}>
              <span className="tile__name">{c.name}</span>
              <span className="tile__arch">{c.archetype}</span>
              <span className="tile__meta">
                <span className={`diff diff--${c.difficulty}`}>{DIFFICULTY_LABEL[c.difficulty]}</span>
                <span>{c.release}</span>
              </span>
              {c.combos.length > 0 && <TileProgress done={c.combos.filter((x) => learned.has(x.id)).length} total={c.combos.length} />}
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}

function TileProgress({ done, total }: { done: number; total: number }) {
  return (
    <span className="tile__progress">
      <span className="tile__meter" aria-hidden="true">
        <span style={{ width: `${(done / total) * 100}%` }} />
      </span>
      <span>{done}/{total} combos</span>
    </span>
  );
}
