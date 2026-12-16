import { tokenize } from '../notation';

export interface Step {
  /** Como o passo aparece no combo, ex.: "236HP". */
  label: string;
  /** Parte direcional: "236", "[4]6", "360", "2" ou "" (sem direção exigida). */
  motion: string;
  /** Botão exigido: "HP", "P", "PP", "KKK"... ou "" quando não se aplica. */
  buttons: string;
  /** false para mecânicas que o leitor não consegue julgar (DR, DI, SA, golpes aéreos...). */
  verifiable: boolean;
}

/** Quebra um combo em passos, um por golpe ou mecânica. */
export function parseCombo(input: string): Step[] {
  const steps: Step[] = [];
  let motion = '';
  let air = false;
  for (const t of tokenize(input)) {
    if (t.kind === 'dir') {
      if (motion) steps.push({ label: motion, motion, buttons: '', verifiable: false });
      motion = t.value;
    } else if (t.kind === 'button') {
      // Super Arts por comando (236236, 214214) têm atalhos demais para julgar com segurança
      const superArt = /^\d{6,}$/.test(motion);
      steps.push({ label: `${air ? 'j.' : ''}${motion}${t.value}`, motion, buttons: t.value, verifiable: !air && !superArt });
      motion = '';
      air = false;
    } else if (t.kind === 'text') {
      if (t.value === 'j.') { air = true; continue; }
      steps.push({ label: t.value, motion: '', buttons: '', verifiable: false });
    }
  }
  if (motion) steps.push({ label: motion, motion, buttons: '', verifiable: false });
  return steps;
}
