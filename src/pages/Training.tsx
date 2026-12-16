import { useEffect, useMemo, useRef, useState } from 'react';
import { characters } from '../data/characters';
import { InputLog } from '../components/InputLog';
import { InputString } from '../components/InputString';
import { useApp } from '../state';
import { parseCombo } from '../lib/input/combo';
import { judge, type StepStatus } from '../lib/input/judge';
import { Recorder } from '../lib/input/recorder';
import {
  CONTROLS, DEFAULT_BINDINGS, bindingLabel, loadBindings, saveBindings, setBinding, type Binding, type Bindings,
} from '../lib/input/bindings';
import { useInputs } from '../lib/input/useInputs';
import type { Control, Entry, InputEvent } from '../lib/input/types';

const GOAL = 10;
const TICK_MS = 150;

const WITH_COMBOS = characters.filter((c) => c.combos.length > 0);

const CONTROL_LABEL: Record<Control, string> = {
  up: 'Cima', down: 'Baixo', left: 'Esquerda', right: 'Direita',
  LP: 'LP', MP: 'MP', HP: 'HP', LK: 'LK', MK: 'MK', HK: 'HK',
  side: 'Trocar lado', pause: 'Pausar leitura',
};

const STATUS_TEXT: Record<StepStatus, string> = { pending: '', ok: 'Certo', fail: 'Errado', skip: 'Não verificado' };

function storage(): Storage | null {
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}

function findCombo(id?: string) {
  for (const c of WITH_COMBOS) {
    const combo = c.combos.find((x) => x.id === id);
    if (combo) return { characterId: c.id, comboId: combo.id };
  }
  const first = WITH_COMBOS[0];
  return { characterId: first.id, comboId: first.combos[0].id };
}

const shortcut = (b: Bindings, c: Control) => (b[c] ?? []).filter((x) => x.kind === 'key').map(bindingLabel)[0];

export function Training({ initialCombo }: { initialCombo?: string }) {
  const { learned, toggle, setLastCombo } = useApp();
  const [characterId, setCharacterId] = useState(() => findCombo(initialCombo).characterId);
  const [comboId, setComboId] = useState(() => findCombo(initialCombo).comboId);
  const [bindings, setBindings] = useState<Bindings>(() => {
    const s = storage();
    return s ? loadBindings(s) : DEFAULT_BINDINGS;
  });
  const [facingRight, setFacingRight] = useState(true);
  const [paused, setPaused] = useState(false);
  const [compact, setCompact] = useState(false);
  const [calibrating, setCalibrating] = useState<Control | null>(null);
  const [entries, setEntries] = useState<Entry[]>([]);
  const [now, setNow] = useState(() => performance.now());
  const [streak, setStreak] = useState(0);
  const recorder = useRef(new Recorder(true));
  const counted = useRef<number | undefined>(undefined);
  const pausedRef = useRef(paused);
  pausedRef.current = paused;

  const character = WITH_COMBOS.find((c) => c.id === characterId) ?? WITH_COMBOS[0];
  const combo = character.combos.find((c) => c.id === comboId) ?? character.combos[0];
  const steps = useMemo(() => parseCombo(combo.input), [combo.input]);
  const verdict = useMemo(() => judge(steps, entries, now), [steps, entries, now]);

  // da próxima vez, o Treino abre neste combo
  useEffect(() => setLastCombo(combo.id), [combo.id, setLastCombo]);

  const restart = () => {
    recorder.current.reset();
    counted.current = undefined;
    setEntries([]);
    setStreak(0);
  };

  const flipSide = () =>
    setFacingRight((f) => {
      recorder.current.setFacing(!f);
      return !f;
    });

  const onEvent = (e: InputEvent) => {
    if (e.control === 'pause') {
      if (e.down) setPaused((p) => !p);
      return;
    }
    if (e.control === 'side') {
      if (e.down) flipSide();
      return;
    }
    // pausado, direções continuam sendo acompanhadas (soltar ↓ na pausa não pode deixá-la presa)
    if (pausedRef.current && e.control !== 'up' && e.control !== 'down' && e.control !== 'left' && e.control !== 'right') return;
    recorder.current.feed(e);
    setEntries(recorder.current.entries());
    setNow(performance.now());
  };

  const capture = calibrating
    ? (b: Binding | null) => {
        if (b) {
          setBindings((prev) => {
            const next = setBinding(prev, calibrating, b);
            const s = storage();
            if (s) saveBindings(s, next);
            return next;
          });
        }
        setCalibrating(null);
      }
    : null;

  const { keyboard, pad } = useInputs({ bindings, onEvent, capture });

  // relógio para perceber quando o próximo golpe não veio a tempo — só durante uma tentativa em andamento
  const running = verdict.startedAt !== undefined && !verdict.done;
  useEffect(() => {
    if (!running) return;
    const timer = window.setInterval(() => setNow(performance.now()), TICK_MS);
    return () => window.clearInterval(timer);
  }, [running]);

  // cada tentativa terminada conta uma vez
  useEffect(() => {
    if (!verdict.done || verdict.startedAt === undefined || verdict.startedAt === counted.current) return;
    counted.current = verdict.startedAt;
    setStreak((s) => (verdict.success ? s + 1 : 0));
  }, [verdict]);

  // ao sair da tela, a janela volta ao tamanho normal
  useEffect(() => {
    const root = document.documentElement;
    root.classList.toggle('compact', compact);
    void window.sf6?.setCompact(compact);
  }, [compact]);
  useEffect(
    () => () => {
      document.documentElement.classList.remove('compact');
      void window.sf6?.setCompact(false);
    },
    [],
  );
  // só aqui o app fica acordado com o jogo em foco; nas outras telas ele desacelera em segundo plano
  useEffect(() => {
    void window.sf6?.setBackgroundActive?.(true);
    return () => void window.sf6?.setBackgroundActive?.(false);
  }, []);

  const restoreDefaults = () => {
    setBindings(DEFAULT_BINDINGS);
    const s = storage();
    if (s) saveBindings(s, DEFAULT_BINDINGS);
  };

  const firstFail = verdict.steps.find((s) => s.status === 'fail');
  const started = verdict.startedAt !== undefined;
  let status: string;
  if (paused) status = 'Leitura pausada.';
  else if (!started) status = 'Faça o combo.';
  else if (verdict.done && verdict.success) status = 'Acertou!';
  else if (verdict.done) status = `Errou: ${firstFail?.reason ?? 'tente de novo.'}`;
  else status = 'Continue…';
  const tone = paused ? 'paused' : verdict.done ? (verdict.success ? 'ok' : 'fail') : 'idle';

  const sideKey = shortcut(bindings, 'side');
  const pauseKey = shortcut(bindings, 'pause');
  const isLearned = learned.has(combo.id);

  return (
    <div className="page training">
      <header className="page__header training__header">
        <h1>Treino</h1>
        <p className="page__lede">
          Escolha um combo e faça no jogo. O app lê o seu teclado ou controle (não o jogo) e mostra onde o combo quebrou.
        </p>
      </header>

      <form className="filters training__pick" onSubmit={(e) => e.preventDefault()}>
        <label>
          <span>Personagem</span>
          <select
            value={character.id}
            onChange={(e) => {
              const next = WITH_COMBOS.find((c) => c.id === e.target.value) ?? WITH_COMBOS[0];
              setCharacterId(next.id);
              setComboId(next.combos[0].id);
              restart();
            }}
          >
            {WITH_COMBOS.map((c) => <option key={c.id} value={c.id}>{c.name}</option>)}
          </select>
        </label>
        <label>
          <span>Combo</span>
          <select
            value={combo.id}
            onChange={(e) => {
              setComboId(e.target.value);
              restart();
            }}
          >
            {character.combos.map((c) => <option key={c.id} value={c.id}>{c.name}</option>)}
          </select>
        </label>
      </form>

      <section className={`board board--${tone}`} aria-label="Combo em treino">
        <div className="board__top">
          {/* o texto troca dentro da mesma região viva; a chave reinicia só a animação de entrada */}
          <p role="status" className="board__status">
            <span key={`${verdict.startedAt ?? 'x'}-${verdict.done}-${paused}`} className="board__status-text">{status}</span>
          </p>
          <div className="board__streak">
            <p className="board__streak-count">
              <span className="board__streak-num" data-testid="streak">{streak}</span>
              <span className="board__streak-label">seguidos</span>
            </p>
            <div
              className="streakbar"
              role="progressbar"
              aria-label={`Rumo aos ${GOAL} seguidos`}
              aria-valuemin={0}
              aria-valuemax={GOAL}
              aria-valuenow={Math.min(streak, GOAL)}
            >
              {Array.from({ length: GOAL }, (_, i) => <span key={i} className={i < streak ? 'streakbar__seg streakbar__seg--on' : 'streakbar__seg'} />)}
            </div>
          </div>
        </div>

        <ol className="steps" aria-label="Passos do combo">
          {steps.map((s, i) => {
            const v = verdict.steps[i] ?? { status: 'pending' as const };
            return (
              <li key={i} className={`step step--${v.status}`} data-status={v.status}>
                <InputString input={s.label} />
                {STATUS_TEXT[v.status] && <span className="step__status">{STATUS_TEXT[v.status]}</span>}
                {v.reason && <span className="step__reason">{v.reason}</span>}
              </li>
            );
          })}
        </ol>

        {streak >= GOAL && (
          <p className="board__goal">
            {isLearned ? (
              <>{GOAL} seguidos. Esse combo já está marcado como aprendido.</>
            ) : (
              <>
                {GOAL} seguidos!{' '}
                <button type="button" className="btn btn--primary" onClick={() => toggle(combo.id)}>Marcar como aprendido</button>
              </>
            )}
          </p>
        )}

        <div className="board__actions">
          <button type="button" className="btn btn--secondary" aria-pressed={!facingRight} onClick={flipSide}>
            Estou do lado direito
          </button>
          <button type="button" className="btn btn--secondary" aria-pressed={paused} onClick={() => setPaused((p) => !p)}>
            Pausar leitura
          </button>
          {window.sf6 && (
            <button type="button" className="btn btn--secondary" aria-pressed={compact} onClick={() => setCompact((c) => !c)}>
              Janela compacta
            </button>
          )}
          <button type="button" className="link" onClick={restart}>Zerar</button>
        </div>
        <p className="board__hint">
          {sideKey && <>Atalho para trocar de lado: <kbd>{sideKey}</kbd>. </>}
          {pauseKey && <>Pausar: <kbd>{pauseKey}</kbd>.</>}
        </p>
      </section>

      <InputLog entries={entries} />

      <p className="sources">
        Teclado: {keyboard === 'global' ? 'lido em qualquer janela, inclusive com o jogo em foco' : 'só com esta janela em foco'}.{' '}
        Controle: {pad ? `conectado (${pad})` : 'nenhum detectado; aperte um botão dele para acordar'}.
      </p>

      <details className="calibrate">
        <summary>Calibrar teclas e botões</summary>
        <p className="calibrate__intro">
          Use as mesmas teclas que você configurou no jogo. Clique em Trocar e aperte a tecla ou o botão. Cada controle guarda uma
          tecla e um botão de controle.
        </p>
        {calibrating && (
          <p className="calibrate__wait" role="alert">
            Aperte a tecla ou o botão de {CONTROL_LABEL[calibrating]}. Esc cancela.
          </p>
        )}
        <table className="settings calibrate__table">
          <tbody>
            {CONTROLS.map((c) => (
              <tr key={c}>
                <th scope="row">{CONTROL_LABEL[c]}</th>
                <td data-testid={`binding-${c}`}>{(bindings[c] ?? []).map(bindingLabel).join(' · ') || 'Nada'}</td>
                <td>
                  <button
                    type="button"
                    className="link"
                    aria-label={`Trocar ${CONTROL_LABEL[c]}`}
                    aria-pressed={calibrating === c}
                    onClick={() => setCalibrating(c)}
                  >
                    Trocar
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
        <button type="button" className="link" onClick={restoreDefaults}>Restaurar o padrão</button>
      </details>
    </div>
  );
}
