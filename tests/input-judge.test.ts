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
