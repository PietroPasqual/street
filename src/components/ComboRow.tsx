import type { Combo } from '../data/types';
import { DIFFICULTY_LABEL, RESOURCE_LABEL } from '../data/types';
import { useApp } from '../state';
import { InputString } from './InputString';

export function ComboRow({ combo, characterName }: { combo: Combo; characterName?: string }) {
  const { learned, toggle, go } = useApp();
  const done = learned.has(combo.id);
  return (
    <li className={done ? 'combo combo--done' : 'combo'}>
      <div className="combo__head">
        <h3 className="combo__name">
          {characterName && <span className="combo__char">{characterName}</span>}
          {combo.name}
        </h3>
        <div className="combo__actions">
          <button type="button" className="btn btn--secondary btn--small" onClick={() => go('treino', combo.id)}>Treinar</button>
          <button type="button" className="btn btn--secondary btn--learn btn--small" aria-pressed={done} onClick={() => toggle(combo.id)}>
            {done ? 'Aprendido' : 'Marcar como aprendido'}
          </button>
        </div>
      </div>
      <InputString input={combo.input} />
      <p className="combo__meta">
        <span className={`diff diff--${combo.difficulty}`}>{DIFFICULTY_LABEL[combo.difficulty]}</span>
        <span>{RESOURCE_LABEL[combo.resource]}</span>
        {combo.damage !== undefined && <span>{combo.damage} de dano</span>}
        {combo.position === 'canto' && <span>Só no canto</span>}
        {combo.review && <span className="review">Revisar no Training Mode</span>}
      </p>
      <p className="combo__tip">{combo.tip}</p>
    </li>
  );
}
