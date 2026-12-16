/**
 * Notação numérica (numpad) usada pela comunidade de jogos de luta,
 * vista do lado esquerdo da tela: 6 = frente, 4 = trás, 2 = baixo, 5 = neutro.
 */
export type Token =
  | { kind: 'dir'; value: string; arrow: string }
  | { kind: 'button'; value: string }
  | { kind: 'sep'; value: string }
  | { kind: 'text'; value: string };

const ARROWS: Record<string, string> = {
  '1': '↙', '2': '↓', '3': '↘', '4': '←', '5': '', '6': '→', '7': '↖', '8': '↑', '9': '↗',
};

const RULES: Array<[RegExp, (m: string) => Token]> = [
  [/^(?:>|xx|~|,)/, (m) => ({ kind: 'sep', value: m })],
  [/^(?:SA[1-3]|CA|DRC|DR|DI|DP|OD|PC|TC|j\.)/, (m) => ({ kind: 'text', value: m })],
  [/^(?:360|720)/, (m) => ({ kind: 'dir', value: m, arrow: `${m}°` })],
  [/^(?:\[[1-9]\])?[1-9]+/, (m) => ({ kind: 'dir', value: m, arrow: dirToArrow(m) })],
  [/^(?:LP|MP|HP|LK|MK|HK|PPP|KKK|PP|KK|P|K)/, (m) => ({ kind: 'button', value: m })],
  [/^[A-Za-zÀ-ú.]+|^[^\s]/, (m) => ({ kind: 'text', value: m })],
];

function dirToArrow(dir: string): string {
  return dir.replace(/[1-9]/g, (d) => ARROWS[d]);
}

export function tokenize(input: string): Token[] {
  const tokens: Token[] = [];
  let rest = input.trim();
  while (rest.length > 0) {
    let matched = false;
    for (const [re, make] of RULES) {
      const m = re.exec(rest);
      if (m) {
        tokens.push(make(m[0]));
        rest = rest.slice(m[0].length).trimStart();
        matched = true;
        break;
      }
    }
    if (!matched) rest = rest.slice(1).trimStart();
  }
  return tokens;
}

/** Converte a notação numérica em setas legíveis, ex.: "236HP" → "↓↘→ HP". */
export function toArrows(input: string): string {
  const parts: string[] = [];
  let glue = false;
  for (const t of tokenize(input)) {
    const text = t.kind === 'dir' ? t.arrow : t.value;
    if (text === '') continue;
    if (glue && parts.length > 0) parts[parts.length - 1] += text;
    else parts.push(text);
    glue = t.kind === 'text' && t.value.endsWith('.');
  }
  return parts.join(' ');
}
