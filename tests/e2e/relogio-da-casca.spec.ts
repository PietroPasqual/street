import { expect, test } from './fixtures';

// A casca conta o tempo do próprio zero e cada aviso demora a chegar: o intervalo entre dois golpes é o de lá.
test('o intervalo dos golpes vem do relógio da casca, não da hora em que o aviso chegou', async ({ page }) => {
  await page.addInitScript(() => {
    const listeners: Record<string, ((e: { payload: unknown }) => void)[]> = {};
    const w = window as unknown as { __emit: (ev: string, payload: unknown) => void; __TAURI__: unknown };
    w.__emit = (ev, payload) => (listeners[ev] ?? []).forEach((cb) => cb({ payload }));
    w.__TAURI__ = {
      core: {
        invoke: async (cmd: string) => {
          if (cmd === 'keyboard_start') return { ok: true, at: performance.now() - 5000 };
          return cmd === 'legacy_storage' ? { progress: null, bindings: null } : null;
        },
      },
      event: {
        listen: async (ev: string, cb: (e: { payload: unknown }) => void) => {
          (listeners[ev] ??= []).push(cb);
          return () => {};
        },
      },
    };
    // o jogo está em foco, e não o app
    document.hasFocus = () => false;
  });
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await expect(page.locator('.sources')).toContainText('lido em qualquer janela');

  await page.evaluate(async () => {
    const emit = (window as unknown as { __emit: (ev: string, p: unknown) => void }).__emit;
    const espera = (ms: number) => new Promise((ok) => setTimeout(ok, ms));
    const casca = () => performance.now() - 5000;
    await espera(300);
    const zero = casca();
    const tecla = (code: string, down: boolean, quando: number) => emit('keyboard:key', { code, down, at: zero + quando });
    tecla('KeyU', true, 0);
    // o segundo golpe foi 200 ms depois, mas o aviso atrasou bastante
    await espera(420);
    tecla('KeyU', false, 20);
    tecla('KeyI', true, 200);
    tecla('KeyI', false, 220);
  });
  await expect(page.locator('.log__gap').first()).toHaveText('+200 ms (12f)');
});
