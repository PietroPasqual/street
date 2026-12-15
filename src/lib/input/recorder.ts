import { numpad } from './direction';
import { isButton, isDir, type Button, type Dir, type Entry, type InputEvent } from './types';

export const SIMULTANEOUS_MS = 50;
const MAX_ENTRIES = 300;

/** Transforma eventos de tecla/botão em um histórico de direções e apertos. */
export class Recorder {
  private held = new Set<Dir>();
  private list: Entry[] = [];
  private lastDir = 5;

  constructor(private facingRight: boolean) {}

  setFacing(facingRight: boolean): void {
    this.facingRight = facingRight;
    this.lastDir = numpad(this.held, facingRight);
  }

  feed(e: InputEvent): void {
    if (isDir(e.control)) {
      if (e.down) this.held.add(e.control);
      else this.held.delete(e.control);
      const dir = numpad(this.held, this.facingRight);
      if (dir !== this.lastDir) {
        this.lastDir = dir;
        this.push({ t: e.t, dir, press: [] });
      }
      return;
    }
    if (!isButton(e.control) || !e.down) return;
    this.press(e.control, e.t);
  }

  entries(): Entry[] {
    return this.list.map((x) => ({ ...x, press: [...x.press] }));
  }

  reset(): void {
    this.list = [];
  }

  private press(button: Button, t: number): void {
    // junta com o último aperto, mesmo que a direção tenha mudado no meio (PP feito durante o movimento)
    let last: Entry | undefined;
    for (let i = this.list.length - 1; i >= 0 && !last; i--) if (this.list[i].press.length > 0) last = this.list[i];
    if (last && t - last.t <= SIMULTANEOUS_MS && !last.press.includes(button)) {
      last.press.push(button);
      return;
    }
    this.push({ t, dir: this.lastDir, press: [button] });
  }

  private push(entry: Entry): void {
    this.list.push(entry);
    if (this.list.length > MAX_ENTRIES) this.list.shift();
  }
}
