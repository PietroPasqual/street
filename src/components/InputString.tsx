import { tokenize, type Token } from '../lib/notation';
import { useApp } from '../state';

function buttonClass(value: string): string {
  const kind = value.endsWith('K') ? 'kick' : 'punch';
  const strength = value.length === 2 && value[0] !== value[1] ? value[0].toLowerCase() : 'any';
  return `cap cap--btn cap--${kind} cap--${strength}`;
}

const ANGLE: Record<string, number> = { '6': 0, '3': 45, '2': 90, '1': 135, '4': 180, '7': 225, '8': 270, '9': 315 };

function Arrow({ digit }: { digit: string }) {
  return (
    <svg className="arrow" viewBox="0 0 24 24" aria-hidden="true" style={{ transform: `rotate(${ANGLE[digit]}deg)` }}>
      <path d="M3 12h15M12 5l7 7-7 7" fill="none" stroke="currentColor" strokeWidth="3.2" strokeLinecap="round" strokeLinejoin="round" />
    </svg>
  );
}

/** Setas desenhadas: os glifos de seta variam de fonte para fonte. */
function Direction({ value, arrow }: { value: string; arrow: string }) {
  if (value === '360' || value === '720') return <span className="cap cap--dir">{arrow}</span>;
  return (
    <span className="cap cap--dir">
      <span className="sr">{arrow}</span>
      {[...value].map((ch, i) =>
        ANGLE[ch] !== undefined ? <Arrow key={i} digit={ch} /> : ch === '5' ? null : <span key={i} aria-hidden="true">{ch}</span>,
      )}
    </span>
  );
}

function renderToken(t: Token, i: number, numpad: boolean) {
  switch (t.kind) {
    case 'dir': {
      if (!t.arrow) return null;
      return numpad ? <span key={i} className="cap cap--dir">{t.value}</span> : <Direction key={i} value={t.value} arrow={t.arrow} />;
    }
    case 'button':
      return <span key={i} className={buttonClass(t.value)}>{t.value}</span>;
    case 'sep':
      return <span key={i} className="sep">{t.value}</span>;
    default:
      return <span key={i} className="word">{t.value}</span>;
  }
}

/** Mostra um comando como botões de fliperama: socos em magenta, chutes em ciano. */
export function InputString({ input, large = false }: { input: string; large?: boolean }) {
  const { progress } = useApp();
  const numpad = progress.notation === 'numpad';
  return <span className={large ? 'input input--large' : 'input'}>{tokenize(input).map((t, i) => renderToken(t, i, numpad))}</span>;
}
