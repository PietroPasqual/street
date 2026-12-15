import { useApp, type PageId } from '../state';

const ITEMS: Array<{ id: PageId; label: string }> = [
  { id: 'inicio', label: 'Início' },
  { id: 'controles', label: 'Controles' },
  { id: 'personagens', label: 'Personagens' },
  { id: 'combos', label: 'Combos' },
  { id: 'treino', label: 'Treino' },
];

export function Sidebar({ current }: { current: PageId }) {
  const { go, progress, setNotation } = useApp();
  const active = current === 'personagem' ? 'personagens' : current;
  return (
    <aside className="sidebar">
      <div className="brand">
        <span className="brand__mark">SF6</span>
        <span className="brand__name">Guia</span>
      </div>
      <nav aria-label="Seções">
        {ITEMS.map((item) => (
          <button
            key={item.id}
            type="button"
            className="nav__item"
            aria-current={active === item.id ? 'page' : undefined}
            onClick={() => go(item.id)}
          >
            {item.label}
          </button>
        ))}
      </nav>
      <div className="notation" role="group" aria-labelledby="notation-label">
        <span id="notation-label" className="notation__label">Mostrar comandos em</span>
        <div className="segmented">
          <button type="button" aria-pressed={progress.notation === 'arrows'} onClick={() => setNotation('arrows')}>Setas</button>
          <button type="button" aria-pressed={progress.notation === 'numpad'} onClick={() => setNotation('numpad')}>Números</button>
        </div>
      </div>
      <p className="sidebar__foot">Conteúdo de referência: Street Fighter 6, Temporada 3. Confira no Training Mode.</p>
    </aside>
  );
}
