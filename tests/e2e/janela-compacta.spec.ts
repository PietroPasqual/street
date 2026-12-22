import { expect, test, type Page } from './fixtures';

// A casca desktop é imitada: cada comando fica anotado em __calls, e "hud:click-through" pode ser
// disparado pelo teste como se o atalho global tivesse sido apertado.
type Call = [string, Record<string, unknown> | undefined];
type Win = { __calls: Call[]; __emit: (ev: string, payload: unknown) => void; __refuse?: boolean; __TAURI__: unknown };

const desktop = (page: Page) =>
  page.addInitScript(() => {
    const w = window as unknown as Win;
    const listeners: Record<string, ((e: { payload: unknown }) => void)[]> = {};
    w.__calls = [];
    w.__emit = (ev, payload) => (listeners[ev] ?? []).forEach((cb) => cb({ payload }));
    w.__TAURI__ = {
      core: {
        invoke: async (cmd: string, args: Record<string, unknown>) => {
          w.__calls.push([cmd, args]);
          if (cmd === 'legacy_storage') return { progress: null, bindings: null };
          if (cmd === 'set_click_through' && args.on && w.__refuse) throw 'Não deu para reservar o atalho Ctrl+Shift+H.';
          return null;
        },
      },
      event: {
        listen: async (ev: string, cb: (e: { payload: unknown }) => void) => {
          (listeners[ev] ??= []).push(cb);
          return () => (listeners[ev] = listeners[ev].filter((x) => x !== cb));
        },
      },
    };
  });

const calls = (page: Page, cmd: string) =>
  page.evaluate((cmd) => (window as unknown as Win).__calls.filter(([c]) => c === cmd).map(([, a]) => a), cmd);

const abrir = async (page: Page) => {
  await desktop(page);
  await page.goto('/');
  await page.evaluate(() => localStorage.removeItem('hitconfirm:hud'));
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await page.getByLabel('Personagem').selectOption({ label: 'Ryu' });
  await page.getByRole('combobox', { name: 'Combo', exact: true }).selectOption({ label: 'Poke com Hadoken' });
  await page.getByRole('button', { name: 'Janela compacta' }).click();
};

const barra = (page: Page) => page.getByRole('toolbar', { name: 'Opções da janela compacta' });

test('a faixa pede uma janela baixa e larga e mostra só o essencial numa linha', async ({ page }) => {
  await abrir(page);
  await expect.poll(async () => (await calls(page, 'set_compact')).at(-1)).toEqual({ on: true, shape: 'card' });

  await barra(page).getByRole('button', { name: 'Faixa' }).click();
  await expect(barra(page).getByRole('button', { name: 'Faixa' })).toHaveAttribute('aria-pressed', 'true');
  await expect.poll(async () => (await calls(page, 'set_compact')).at(-1)).toEqual({ on: true, shape: 'strip' });
  await expect(page.locator('html')).toHaveClass(/compact--strip/);

  await page.setViewportSize({ width: 720, height: 140 });
  await expect(page.locator('.log')).toBeHidden();
  const status = await page.getByRole('status').filter({ hasText: /./ }).first().boundingBox();
  const passo = await page.getByRole('list', { name: 'Passos do combo' }).getByRole('listitem').first().boundingBox();
  const placar = await page.getByTestId('streak').boundingBox();
  for (const b of [status, passo, placar]) expect(b && b.y + b.height).toBeLessThanOrEqual(140);
  // numa linha: o passo fica ao lado do estado, não embaixo
  expect(Math.abs((passo?.y ?? 0) - (status?.y ?? 999))).toBeLessThan(30);

  // a escolha fica guardada para a próxima vez
  expect(JSON.parse((await page.evaluate(() => localStorage.getItem('hitconfirm:hud'))) ?? '{}').shape).toBe('strip');

  await barra(page).getByRole('button', { name: 'Sair' }).click();
  await expect.poll(async () => (await calls(page, 'set_compact')).at(-1)).toEqual({ on: false, shape: 'strip' });
  await expect(page.locator('html')).not.toHaveClass(/compact/);
});

test('no cartão a barra de opções não cobre o placar', async ({ page }) => {
  await abrir(page);
  for (const [w, h] of [[620, 340], [360, 220]]) {
    await page.setViewportSize({ width: w, height: h });
    const fundoDaBarra = (await barra(page).boundingBox())!;
    expect(fundoDaBarra.height).toBeLessThan(40);
    const status = (await page.locator('.board__status').boundingBox())!;
    expect(status.y).toBeGreaterThanOrEqual(fundoDaBarra.y + fundoDaBarra.height);
    await expect(barra(page).getByRole('button', { name: 'Sair' })).toBeInViewport();
  }
});

test('o fundo fica translúcido na medida escolhida, sem mexer no tamanho da janela', async ({ page }) => {
  await abrir(page);
  const fundo = barra(page).getByRole('slider', { name: 'Fundo' });
  // quase sólido desde o começo, e ajustável de um em um
  await expect(fundo).toHaveValue('92');
  await expect(fundo).toHaveAttribute('step', '1');
  await expect(page.locator('html')).toHaveCSS('--hud-alpha', '0.92');
  await expect.poll(async () => (await calls(page, 'set_compact')).length).toBeGreaterThan(0);
  const antes = (await calls(page, 'set_compact')).length;

  await fundo.fill('80');
  await expect(barra(page)).toContainText('80%');
  await expect(page.locator('html')).toHaveCSS('--hud-alpha', '0.80');
  const fundoDoPainel = await page.locator('.main').evaluate((el) => getComputedStyle(el).backgroundColor);
  expect(fundoDoPainel).toBe('rgba(9, 11, 16, 0.8)');
  expect((await calls(page, 'set_compact')).length).toBe(antes);

  // ao sair, o app volta a ser opaco
  await barra(page).getByRole('button', { name: 'Sair' }).click();
  await expect(page.locator('html')).not.toHaveClass(/compact/);
  expect(await page.locator('html').evaluate((el) => el.style.getPropertyValue('--hud-alpha'))).toBe('');
});

test('cliques passam para o jogo e o atalho global os devolve', async ({ page }) => {
  await abrir(page);
  const cliques = barra(page).getByRole('button', { name: 'Cliques passam' });
  await expect(barra(page)).not.toContainText('devolve os cliques');
  await cliques.click();
  await expect(cliques).toHaveAttribute('aria-pressed', 'true');
  // sem poder clicar, a pessoa precisa ver como voltar
  await expect(barra(page)).toContainText('Ctrl+Shift+H devolve os cliques');
  await expect.poll(async () => (await calls(page, 'set_click_through')).at(-1)).toEqual({ on: true });

  // a pessoa apertou Ctrl+Shift+H com o jogo em foco
  await page.evaluate(() => (window as unknown as Win).__emit('hud:click-through', false));
  await expect(cliques).toHaveAttribute('aria-pressed', 'false');
  await expect(barra(page)).not.toContainText('devolve os cliques');
});

test('se o atalho não puder ser reservado, os cliques continuam na janela', async ({ page }) => {
  await abrir(page);
  await page.evaluate(() => ((window as unknown as Win).__refuse = true));
  const cliques = barra(page).getByRole('button', { name: 'Cliques passam' });
  await cliques.click();
  await expect(barra(page).getByRole('alert')).toContainText('Não deu para reservar o atalho');
  await expect(cliques).toHaveAttribute('aria-pressed', 'false');
});

test('a faixa mostra o golpe da vez ampliado, os dois seguintes e o lado', async ({ page }) => {
  await abrir(page);
  // um combo com mais de três passos, para sobrar o que esconder
  await barra(page).getByRole('button', { name: 'Sair' }).click();
  const combos = page.getByRole('combobox', { name: 'Combo', exact: true });
  const passos = page.locator('.step');
  for (const nome of await combos.locator('option').allTextContents()) {
    await combos.selectOption({ label: nome });
    if ((await passos.count()) > 3) break;
  }
  expect(await passos.count()).toBeGreaterThan(3);
  await page.getByRole('button', { name: 'Janela compacta' }).click();
  await barra(page).getByRole('button', { name: 'Faixa' }).click();
  await page.setViewportSize({ width: 720, height: 140 });

  const vistos = await passos.evaluateAll((els) => els.map((el) => (el as HTMLElement).offsetParent !== null));
  expect(vistos.slice(0, 3)).toEqual([true, true, true]);
  expect(vistos.slice(3).some(Boolean)).toBe(false);
  const altura = async (i: number) => (await passos.nth(i).locator('.cap').first().boundingBox())!.height;
  expect(await altura(0)).toBeGreaterThan((await altura(1)) * 1.4);
  await expect(page.locator('.board__side')).toBeVisible();
  await expect(page.locator('.streakbar')).toBeHidden();
  await expect(page.locator('main')).toHaveCSS('scrollbar-gutter', 'auto');
  expect(await page.locator('main').evaluate((m) => m.scrollWidth <= m.clientWidth)).toBe(true);
});

test('em 5 de cada lado, a faixa troca a sequência pelo placar dos dois lados', async ({ page }) => {
  await abrir(page);
  await page.getByRole('button', { name: '5 de cada lado' }).click();
  await barra(page).getByRole('button', { name: 'Faixa' }).click();
  await page.setViewportSize({ width: 720, height: 140 });
  await expect(page.locator('.versus__side')).toHaveText(['P10', 'P20']);
  for (const lado of await page.locator('.versus__side').all()) await expect(lado).toBeVisible();
  await expect(page.getByTestId('streak')).toBeHidden();
});

test('nada de desfoque atrás, e um contorno nítido na cor do jogo', async ({ page }) => {
  await abrir(page);
  const main = page.locator('main');
  await expect(main).toHaveCSS('border-top-color', 'rgb(0, 229, 255)');
  await expect(main).toHaveCSS('border-top-style', 'solid');
  // o navegador arredonda 1,5 px para um número inteiro de pixels da tela, para a linha não borrar
  expect(await main.evaluate((el) => parseFloat(getComputedStyle(el).borderTopWidth))).toBeGreaterThanOrEqual(1);
  const desfoque = await page.evaluate(() => [...document.querySelectorAll('*')].filter((el) => getComputedStyle(el).backdropFilter !== 'none').length);
  expect(desfoque).toBe(0);
});

test('Desempenho máximo desliga feixe e brilhos no app todo e fica guardado', async ({ page }) => {
  await abrir(page);
  const calmo = barra(page).getByRole('button', { name: 'Desempenho máximo' });
  const animacao = () => page.locator('.step--beam').first().evaluate((el) => getComputedStyle(el, '::before').animationName);
  expect(await animacao()).toBe('beam');
  await expect(calmo).toHaveAttribute('aria-pressed', 'false');

  await calmo.click();
  await expect(calmo).toHaveAttribute('aria-pressed', 'true');
  await expect(page.locator('html')).toHaveAttribute('data-fx', 'off');
  expect(await animacao()).toBe('none');
  await expect(page.locator('.step--beam').first()).toHaveCSS('box-shadow', 'none');
  expect(JSON.parse((await page.evaluate(() => localStorage.getItem('hitconfirm:hud'))) ?? '{}').calm).toBe(true);

  await barra(page).getByRole('button', { name: 'Sair' }).click();
  await expect(page.locator('html')).toHaveAttribute('data-fx', 'off');
  await page.reload();
  await expect(page.locator('html')).toHaveAttribute('data-fx', 'off');
});

test('preferência da versão anterior continua valendo', async ({ page }) => {
  await desktop(page);
  await page.goto('/');
  await page.evaluate(() => localStorage.setItem('hitconfirm:hud', '{"shape":"strip","opacity":85}'));
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await page.getByRole('button', { name: 'Janela compacta' }).click();
  await expect(barra(page).getByRole('button', { name: 'Faixa' })).toHaveAttribute('aria-pressed', 'true');
  await expect(barra(page).getByRole('slider', { name: 'Fundo' })).toHaveValue('85');
  await expect(page.locator('html')).not.toHaveAttribute('data-fx');
});
