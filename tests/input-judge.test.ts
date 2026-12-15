import { describe, expect, it } from 'vitest';
import { parseCombo } from '../src/lib/input/combo';
import { judge } from '../src/lib/input/judge';
import type { Button, Entry } from '../src/lib/input/types';

const d = (t: number, dir: number): Entry => ({ t, dir, press: [] });
const p = (t: number, dir: number, ...press: Button[]): Entry => ({ t, dir, press });

describe('parseCombo', () => {
  it('cria um passo por golpe', () => {
    expect(parseCombo('2LK ~ 2LP > 214LK').map((s) => s.label)).toEqual(['2LK', '2LP', '214LK']);
  });
  it('marca mecânicas como não verificáveis', () => {
    const steps = parseCombo('5MP > DR 5HP');
    expect(steps.map((s) => [s.label, s.verifiable])).toEqual([['5MP', true], ['DR', false], ['5HP', true]]);
  });
  it('golpe aéreo não é verificável', () => {
    expect(parseCombo('j.HP, 5HK')[0]).toMatchObject({ label: 'j.HP', verifiable: false });
  });
});

describe('judge', () => {
  const hadoken = parseCombo('2MK > 236HP');

  it('aprova o combo feito certo', () => {
    const v = judge(hadoken, [d(0, 2), p(10, 2, 'MK'), d(60, 3), d(90, 6), p(110, 6, 'HP')]);
    expect(v.steps.map((s) => s.status)).toEqual(['ok', 'ok']);
    expect(v.success).toBe(true);
    expect(v.done).toBe(true);
  });

  it('aponta a diagonal que faltou', () => {
    const v = judge(hadoken, [d(0, 2), p(10, 2, 'MK'), d(90, 6), p(110, 6, 'HP')]);
    expect(v.steps[1].status).toBe('fail');
    expect(v.steps[1].reason).toContain('↘');
    expect(v.success).toBe(false);
  });

  it('aponta o botão errado', () => {
    const v = judge(hadoken, [d(0, 2), p(10, 2, 'MK'), d(60, 3), d(90, 6), p(110, 6, 'MP')]);
    expect(v.steps[1]).toEqual({ status: 'fail', reason: 'Botão errado: esperado HP, veio MP.' });
  });

  it('reprova quando demora demais entre golpes', () => {
    const v = judge(hadoken, [d(0, 2), p(10, 2, 'MK'), d(900, 3), d(950, 6), p(1010, 6, 'HP')]);
    expect(v.steps[1].status).toBe('fail');
    expect(v.steps[1].reason).toMatch(/Demorou/);
  });

  it('reprova por demora quando o próximo golpe não vem', () => {
    const v = judge(hadoken, [d(0, 2), p(10, 2, 'MK')], 1200);
    expect(v.steps[1].status).toBe('fail');
    expect(v.done).toBe(true);
  });

  it('deixa pendente enquanto o combo está em andamento', () => {
    const v = judge(hadoken, [d(0, 2), p(10, 2, 'MK')], 300);
    expect(v.steps.map((s) => s.status)).toEqual(['ok', 'pending']);
    expect(v.done).toBe(false);
  });

  it('aceita rasteira com diagonal para baixo', () => {
    const v = judge(parseCombo('2MK'), [d(0, 1), p(10, 1, 'MK')]);
    expect(v.success).toBe(true);
  });

  it('valida carga', () => {
    const boom = parseCombo('[4]6P');
    expect(judge(boom, [d(0, 4), d(700, 6), p(720, 6, 'LP')]).success).toBe(true);
    const curto = judge(boom, [d(0, 4), d(200, 6), p(220, 6, 'LP')]);
    expect(curto.steps[0].status).toBe('fail');
    expect(curto.steps[0].reason).toMatch(/Carga curta/);
  });

  it('exige dois socos para PP', () => {
    const lariat = parseCombo('PP');
    expect(judge(lariat, [p(0, 5, 'LP', 'MP')]).success).toBe(true);
    expect(judge(lariat, [p(0, 5, 'LP')]).success).toBe(false);
  });

  it('pula passos não verificáveis e segue avaliando', () => {
    const v = judge(parseCombo('5MP > DR 5HP'), [p(0, 5, 'MP'), p(80, 5, 'MP', 'MK'), d(100, 6), d(180, 5), p(300, 5, 'HP')]);
    expect(v.steps.map((s) => s.status)).toEqual(['ok', 'skip', 'ok']);
    expect(v.success).toBe(true);
  });

  it('ignora apertos soltos antes do primeiro golpe e começa nova tentativa', () => {
    const v = judge(hadoken, [p(0, 5, 'LP'), d(100, 2), p(110, 2, 'MK'), d(160, 3), d(190, 6), p(210, 6, 'HP')]);
    expect(v.success).toBe(true);
  });

  it('avalia giro de 360', () => {
    const spd = parseCombo('360P');
    expect(judge(spd, [d(0, 6), d(40, 2), d(80, 4), d(120, 8), p(150, 8, 'LP')]).success).toBe(true);
    expect(judge(spd, [d(0, 6), d(40, 2), p(60, 2, 'LP')]).success).toBe(false);
  });
});

describe('combos do app', () => {
  it('todo combo tem ao menos um passo verificável', async () => {
    const { allCombos } = await import('../src/data/characters');
    for (const c of allCombos()) {
      expect(parseCombo(c.input).some((s) => s.verifiable), c.id).toBe(true);
    }
  });
});

// Sequências reais de teclado passando pelo gravador (SOCD incluso), como na tela de Treino.
import { Recorder } from '../src/lib/input/recorder';
import type { Control } from '../src/lib/input/types';

/** Cada item: [ms desde o anterior, tecla, 'down' | 'up']. */
function play(seq: Array<[number, Control, 'down' | 'up']>, facingRight = true): Entry[] {
  const r = new Recorder(facingRight);
  let t = 1000;
  for (const [dt, control, kind] of seq) {
    t += dt;
    r.feed({ t, control, down: kind === 'down' });
  }
  return r.entries();
}

describe('judge com o teclado de verdade', () => {
  const dp = parseCombo('5MP, 2MP > 623HP');
  const tail = (...rest: Array<[number, Control, 'down' | 'up']>) =>
    play([[0, 'MP', 'down'], [10, 'MP', 'up'], [150, 'down', 'down'], [20, 'MP', 'down'], [10, 'MP', 'up'], [20, 'down', 'up'], ...rest]);

  it('aceita o Shoryuken 6,3,6,3 (frente, diagonal, frente, diagonal)', () => {
    const e = tail([10, 'right', 'down'], [20, 'down', 'down'], [20, 'down', 'up'], [20, 'down', 'down'], [10, 'HP', 'down']);
    expect(judge(dp, e).steps.map((s) => s.status)).toEqual(['ok', 'ok', 'ok']);
  });

  it('aceita o atalho 3,2,3 do Shoryuken saindo agachado', () => {
    const e = play([
      [0, 'MP', 'down'], [10, 'MP', 'up'], [150, 'down', 'down'], [20, 'MP', 'down'], [10, 'MP', 'up'],
      [20, 'right', 'down'], [20, 'right', 'up'], [20, 'right', 'down'], [10, 'HP', 'down'],
    ]);
    expect(judge(dp, e).steps.map((s) => s.status)).toEqual(['ok', 'ok', 'ok']);
  });

  it('ainda recusa o Shoryuken sem a frente nem a diagonal', () => {
    const e = tail([10, 'down', 'down'], [20, 'down', 'up'], [10, 'HP', 'down']);
    expect(judge(dp, e).steps[2].status).toBe('fail');
  });

  it('a carga para baixo solta na diagonal para cima também vale', () => {
    const steps = parseCombo('2LK 2LP > [2]8LK');
    const e = play([
      [0, 'left', 'down'], [0, 'down', 'down'], [10, 'LK', 'down'], [10, 'LK', 'up'], [200, 'LP', 'down'], [10, 'LP', 'up'],
      [500, 'down', 'up'], [5, 'up', 'down'], [10, 'LK', 'down'],
    ]);
    expect(judge(steps, e).steps.map((s) => s.status)).toEqual(['ok', 'ok', 'ok']);
  });

  it('agarrão (LP+LK) não abre tentativa de combo que começa em LP', () => {
    const steps = parseCombo('2LP, 2LP > 214HK');
    const e = play([[0, 'LP', 'down'], [5, 'LK', 'down']]);
    expect(judge(steps, e, 5000).startedAt).toBeUndefined();
  });

  it('LP e MP juntos com uma mudança de direção no meio ainda contam como PP', () => {
    const steps = parseCombo('2MP > 236PP');
    const e = play([
      [0, 'down', 'down'], [10, 'MP', 'down'], [60, 'right', 'down'], [30, 'down', 'up'],
      [10, 'LP', 'down'], [10, 'right', 'up'], [20, 'MP', 'down'],
    ]);
    expect(judge(steps, e).steps.map((s) => s.status)).toEqual(['ok', 'ok']);
  });
});

describe('passos não verificados', () => {
  it('Super Art por comando (236236) aparece como não verificado', () => {
    expect(parseCombo('6HP > 236236P')[1]).toMatchObject({ label: '236236P', verifiable: false });
  });

  it('o 22 continua exato', () => {
    const steps = parseCombo('22K');
    expect(judge(steps, [d(0, 1), d(30, 2), p(50, 2, 'MK')]).steps[0].status).toBe('fail');
  });

  it('depois do Drive Rush, o botão errado mostra o motivo certo', () => {
    const steps = parseCombo('2MK > DR 5HP');
    const v = judge(steps, [d(0, 2), p(10, 2, 'MK'), d(30, 5), p(40, 5, 'MP', 'MK'), p(300, 5, 'MP')], 3000);
    expect(v.steps[2]).toMatchObject({ status: 'fail' });
    expect(v.steps[2].reason).toContain('Botão errado');
  });

  it('o MP+MK do Drive Rush Cancel não conta como o golpe seguinte', () => {
    const steps = parseCombo('2MK > DRC 5MP > 236HP');
    const v = judge(steps, [
      d(0, 2), p(10, 2, 'MK'), d(30, 5), p(40, 5, 'MP', 'MK'), p(300, 5, 'MP'),
      d(400, 2), d(430, 3), d(460, 6), p(480, 6, 'HP'),
    ]);
    expect(v.steps.map((s) => s.status)).toEqual(['ok', 'skip', 'ok', 'ok']);
  });
});

it('depois do Drive Rush, um passo genérico P não é confundido com o MP+MK', () => {
  const steps = parseCombo('2MK > DR 236P');
  const v = judge(steps, [d(0, 2), p(10, 2, 'MK'), d(30, 5), p(40, 5, 'MP', 'MK'), d(300, 2), d(330, 3), d(360, 6), p(380, 6, 'LP')]);
  expect(v.steps.map((s) => s.status)).toEqual(['ok', 'skip', 'ok']);
});
