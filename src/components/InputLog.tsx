import type { Entry } from '../lib/input/types';
import { InputString } from './InputString';

const SHOWN = 14;

/** Histórico dos últimos apertos, do mais novo para o mais antigo, com o tempo desde o anterior. */
export function InputLog({ entries }: { entries: Entry[] }) {
  const presses = entries.filter((e) => e.press.length > 0).slice(-SHOWN - 1);
  const rows = presses.map((e, i) => ({ e, gap: i > 0 ? Math.round(e.t - presses[i - 1].t) : null })).slice(-SHOWN).reverse();
  return (
    <section className="log" aria-labelledby="log-title">
      <h2 id="log-title" className="log__title">Seus inputs</h2>
      {rows.length === 0 && <p className="log__empty">Aperte qualquer botão de ataque para ver aqui.</p>}
      <ol className="log__list" aria-labelledby="log-title">
        {rows.map(({ e, gap }, i) => (
          <li key={e.t} className={i === 0 ? 'log__row log__row--new' : 'log__row'}>
            <span className="log__input">
              {e.dir === 5 ? <span className="cap cap--dir cap--neutral" aria-label="neutro">•</span> : <InputString input={String(e.dir)} />}
              {e.press.map((b) => <InputString key={b} input={b} />)}
            </span>
            <span className="log__gap">{gap === null ? '' : `+${gap} ms`}</span>
          </li>
        ))}
      </ol>
    </section>
  );
}
