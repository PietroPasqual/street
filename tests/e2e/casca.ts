import type { Page } from '@playwright/test';

// A casca desktop é imitada: cada comando fica anotado em __calls, e os eventos dela ("window:shape",
// "hud:click-through") podem ser disparados pelo teste.
type Call = [string, Record<string, unknown> | undefined];
type Win = { __calls: Call[]; __respostas: Record<string, unknown>; __emit: (ev: string, payload: unknown) => void; __TAURI__: unknown };

/** Como a janela está quando o app abre. */
export type Forma = { maximized: boolean; fullscreen: boolean };

/** `respostas` diz o que cada comando devolve; `{ erro }` faz o comando falhar com esse texto. Os outros devolvem `null`. */
export const desktop = (page: Page, respostas: Record<string, unknown> = {}) =>
  page.addInitScript((respostas) => {
    const w = window as unknown as Win;
    const listeners: Record<string, ((e: { payload: unknown }) => void)[]> = {};
    w.__calls = [];
    w.__respostas = respostas;
    w.__emit = (ev, payload) => (listeners[ev] ?? []).forEach((cb) => cb({ payload }));
    w.__TAURI__ = {
      core: {
        invoke: async (cmd: string, args: Record<string, unknown>) => {
          w.__calls.push([cmd, args]);
          if (cmd === 'legacy_storage') return { progress: null, bindings: null };
          const r = w.__respostas[cmd] as { erro?: string } | undefined;
          if (r?.erro) throw r.erro;
          return r ?? null;
        },
      },
      event: {
        listen: async (ev: string, cb: (e: { payload: unknown }) => void) => {
          (listeners[ev] ??= []).push(cb);
          return () => (listeners[ev] = listeners[ev].filter((x) => x !== cb));
        },
      },
    };
  }, respostas);

/** Muda o que um comando devolve, com o app já aberto. */
export const responder = (page: Page, cmd: string, resposta: unknown) =>
  page.evaluate(([cmd, resposta]) => ((window as unknown as Win).__respostas[cmd as string] = resposta), [cmd, resposta] as const);

/** Os argumentos de cada chamada de um comando, na ordem. */
export const calls = (page: Page, cmd: string) =>
  page.evaluate((cmd) => (window as unknown as Win).__calls.filter(([c]) => c === cmd).map(([, a]) => a), cmd);

export const emitir = (page: Page, ev: string, payload: unknown) =>
  page.evaluate(([ev, payload]) => (window as unknown as Win).__emit(ev as string, payload), [ev, payload] as const);
