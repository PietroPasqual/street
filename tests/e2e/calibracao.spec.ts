import { expect, test, type Page } from './fixtures';

const open = async (page: Page) => {
  await page.addInitScript(() => {
    const w = window as unknown as { __pads: unknown[] };
    w.__pads = [];
    navigator.getGamepads = () => w.__pads as Gamepad[];
  });
  await page.goto('/');
  await page.evaluate(() => localStorage.clear());
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await page.getByText('Calibrar teclas e botões').click();
};

const pad = (pressed: number[] = [], axes = [0, 0, 0, 0]) => ({
  id: 'Hitbox de teste', index: 0, connected: true, mapping: 'standard', timestamp: 0,
  buttons: Array.from({ length: 17 }, (_, i) => ({ pressed: pressed.includes(i), touched: false, value: pressed.includes(i) ? 1 : 0 })),
  axes,
});
const setPad = (page: Page, p: unknown) =>
  page.evaluate((p) => {
    (window as unknown as { __pads: unknown[] }).__pads = [p];
    window.dispatchEvent(new Event('gamepadconnected'));
  }, p);

test('o monitor mostra a tecla e o botão que chegam, e se veio do D-pad ou do analógico', async ({ page }) => {
  await open(page);
  const monitor = page.getByTestId('monitor');
  await expect(monitor).toContainText('nada ainda');
  // tecla sem uso no Treino também aparece
  await page.keyboard.press('q');
  await expect(monitor).toHaveText('Detectado: Teclado — Q');

  await setPad(page, pad());
  await setPad(page, pad([13]));
  await expect(monitor).toHaveText('Detectado: Hitbox de teste — botão 13 (D-pad ↓)');
  await setPad(page, pad([], [-0.98, 0, 0, 0]));
  await expect(monitor).toHaveText('Detectado: Hitbox de teste — eixo 0: -0.98 (analógico)');
});

test('usar uma tecla de outro controle avisa e dá para desfazer', async ({ page }) => {
  await open(page);
  await page.getByRole('button', { name: 'Trocar HP' }).click();
  await page.keyboard.press('s');
  await expect(page.getByTestId('binding-HP')).toContainText('S');
  const aviso = page.locator('.calibrate__notice');
  await expect(aviso).toContainText('S era de Baixo; agora é de HP. Baixo ficou sem tecla.');

  await aviso.getByRole('button', { name: 'Desfazer' }).click();
  await expect(aviso).toHaveCount(0);
  await expect(page.getByTestId('binding-HP')).not.toContainText('S');
  await expect(page.getByTestId('binding-down')).toContainText('S');
  // o desfazer também fica salvo
  await page.reload();
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await page.getByText('Calibrar teclas e botões').click();
  await expect(page.getByTestId('binding-down')).toContainText('S');
});

test('restaurar o padrão pode ser desfeito', async ({ page }) => {
  await open(page);
  await page.getByRole('button', { name: 'Trocar HP' }).click();
  await page.keyboard.press('z');
  await expect(page.locator('.calibrate__notice')).toHaveCount(0);
  await page.getByRole('button', { name: 'Restaurar o padrão' }).click();
  await expect(page.getByTestId('binding-HP')).not.toContainText('Z');
  await page.locator('.calibrate__notice').getByRole('button', { name: 'Desfazer' }).click();
  await expect(page.getByTestId('binding-HP')).toContainText('Z');
});

test('sair do Treino antes de o aviso vencer não derruba o app', async ({ page }) => {
  const erros: string[] = [];
  page.on('pageerror', (e) => erros.push(e.message));
  page.on('console', (m) => m.type() === 'error' && erros.push(m.text()));
  // os 10 s do aviso passam em meio segundo
  await page.addInitScript(() => {
    const espera = window.setTimeout.bind(window);
    window.setTimeout = ((f: TimerHandler, ms?: number) => espera(f, ms === 10_000 ? 500 : ms)) as typeof window.setTimeout;
  });
  await open(page);
  await page.getByRole('button', { name: 'Trocar HP' }).click();
  await page.keyboard.press('s');
  await expect(page.locator('.calibrate__notice')).toBeVisible();
  await page.getByRole('navigation').getByRole('button', { name: 'Início', exact: true }).click();
  await expect(page.locator('.calibrate__notice')).toHaveCount(0);
  await page.waitForTimeout(700);
  await page.getByRole('navigation').getByRole('button', { name: 'Combos', exact: true }).click();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Combos');
  expect(erros).toEqual([]);
});

test('teste de drift: mede a alavanca solta e oferece a zona morta que cobre', async ({ page }) => {
  await open(page);
  const painel = page.locator('.calibrate__stick');
  const zona = painel.getByLabel('Zona morta da alavanca');
  await expect(zona).toHaveValue('50');
  await zona.fill('15');
  await setPad(page, pad([], [0.24, 0, 0, 0]));
  await painel.getByRole('button', { name: 'Testar o drift' }).click();
  await expect(painel.locator('.calibrate__drift')).toContainText('Solte a alavanca');
  await expect(painel.locator('.calibrate__drift')).toContainText('Drift de 24%, acima da zona morta de 15%', { timeout: 8000 });
  await painel.getByRole('button', { name: 'Usar 30%' }).click();
  await expect(zona).toHaveValue('30');
  await expect(painel.locator('.calibrate__drift')).toContainText('coberto');
  expect(await page.evaluate(() => localStorage.getItem('hitconfirm:zona-morta'))).toBe('{"deadzone":0.3}');
});

test('a zona morta grande segura uma alavanca presa', async ({ page }) => {
  await open(page);
  const monitor = page.getByTestId('monitor');
  await page.getByLabel('Zona morta da alavanca').fill('70');
  await setPad(page, pad([], [0.6, 0, 0, 0]));
  await setPad(page, pad([3], [0.6, 0, 0, 0]));
  await expect(monitor).toContainText('botão 3');
  await setPad(page, pad([], [0.9, 0, 0, 0]));
  await expect(monitor).toContainText('eixo 0: +0.90');
});

test('a zona morta decide sozinha quando a direção conta', async ({ page }) => {
  await open(page);
  const monitor = page.getByTestId('monitor');
  const zona = page.getByLabel('Zona morta da alavanca');
  // de fábrica, só depois da metade do curso
  await setPad(page, pad([], [0.3, 0, 0, 0]));
  await setPad(page, pad([3], [0.3, 0, 0, 0]));
  await expect(monitor).toContainText('botão 3');
  await setPad(page, pad());
  await zona.fill('20');
  await setPad(page, pad([], [0.3, 0, 0, 0]));
  await expect(monitor).toContainText('eixo 0: +0.30');
});

test('no app desktop, a casca recebe a zona morta, e zero só durante o teste', async ({ page }) => {
  await page.addInitScript(() => {
    const w = window as unknown as { __TAURI__: unknown; __zones: number[] };
    w.__zones = [];
    w.__TAURI__ = {
      core: {
        invoke: async (cmd: string, args: { value: number }) => {
          if (cmd === 'pads_set_deadzone') w.__zones.push(args.value);
          return cmd === 'legacy_storage' ? { progress: null, bindings: null } : null;
        },
      },
      event: { listen: async () => () => undefined },
    };
  });
  await open(page);
  const painel = page.locator('.calibrate__stick');
  await painel.getByRole('button', { name: 'Testar o drift' }).click();
  await expect(painel.locator('.calibrate__drift')).toContainText('Nenhuma alavanca respondeu', { timeout: 8000 });
  expect(await page.evaluate(() => (window as unknown as { __zones: number[] }).__zones)).toEqual([0.5, 0, 0.5]);
});

test('sair do Treino no meio do teste de drift não derruba o app', async ({ page }) => {
  const erros: string[] = [];
  page.on('pageerror', (e) => erros.push(e.message));
  page.on('console', (m) => m.type() === 'error' && erros.push(m.text()));
  await open(page);
  await setPad(page, pad([], [0.24, 0, 0, 0]));
  await page.getByRole('button', { name: 'Testar o drift' }).click();
  await page.waitForTimeout(800);
  await page.getByRole('navigation').getByRole('button', { name: 'Início', exact: true }).click();
  await page.waitForTimeout(4500);
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await page.getByText('Calibrar teclas e botões').click();
  await expect(page.getByRole('button', { name: 'Testar o drift' })).toBeVisible();
  expect(erros).toEqual([]);
});
