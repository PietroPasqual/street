import { expect, test, type Locator, type Page } from './fixtures';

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
};

const modo = (page: Page, nome: 'Treino' | 'Luta') =>
  page.getByRole('group', { name: 'Modo da leitura' }).last().getByRole('button', { name: nome }).click();

const TAMANHO = { Treino: { width: 560, height: 110 }, Luta: { width: 360, height: 44 } };

const compactar = async (page: Page, nome: 'Treino' | 'Luta' = 'Treino') => {
  await abrir(page);
  if (nome === 'Luta') await modo(page, nome);
  await page.getByRole('button', { name: 'Janela compacta' }).click();
  await page.setViewportSize(TAMANHO[nome]);
  await expect(hud(page)).toBeVisible();
};

const poke = async (page: Page, { certo = true, frente = 'd', espera = 80 } = {}) => {
  const k = page.keyboard;
  await k.down('s');
  await k.press('k');
  await page.waitForTimeout(espera);
  if (!certo) await k.up('s');
  await k.down(frente);
  if (certo) await k.up('s');
  await k.press('o');
  await k.up(frente);
};

const hud = (page: Page) => page.getByTestId('hud');
const barra = (page: Page) => page.getByRole('toolbar', { name: 'Opções da janela compacta' });

const prefs = async (page: Page) => JSON.parse((await page.evaluate(() => localStorage.getItem('hitconfirm:hud'))) ?? '{}');
const dentro = async (page: Page, alvo: Locator) => {
  const { width, height } = page.viewportSize()!;
  const b = (await alvo.boundingBox())!;
  expect(b.x).toBeGreaterThanOrEqual(0);
  expect(b.y).toBeGreaterThanOrEqual(0);
  expect(b.x + b.width).toBeLessThanOrEqual(width);
  expect(b.y + b.height).toBeLessThanOrEqual(height);
};

test('cada modo pede a janela do tamanho dele, e o modo fica guardado', async ({ page }) => {
  await compactar(page);
  await expect.poll(async () => (await calls(page, 'set_compact')).at(-1)).toEqual({ on: true, mode: 'train', at: null });
  await barra(page).getByRole('button', { name: 'Luta' }).click();
  await expect.poll(async () => (await calls(page, 'set_compact')).at(-1)).toEqual({ on: true, mode: 'fight', at: null });
  expect((await prefs(page)).mode).toBe('fight');

  await barra(page).getByRole('button', { name: 'Voltar ao tamanho normal' }).click();
  await expect.poll(async () => (await calls(page, 'set_compact')).at(-1)).toEqual({ on: false, mode: 'fight', at: null });
  await expect(page.locator('html')).not.toHaveClass(/compact/);
  await expect(page.getByTestId('tally')).toBeVisible();
});

test('no Treino, passo, conta e motivo cabem na janela e nada muda de lugar', async ({ page }) => {
  await compactar(page);
  const passos = hud(page).getByRole('list', { name: 'Passos do combo' }).getByRole('listitem');
  const linha = hud(page).getByRole('status');
  await expect(linha).toHaveText('Poke com Hadoken');
  const antes = await linha.boundingBox();
  for (const alvo of [passos.first(), passos.last(), page.getByTestId('hud-streak'), linha]) await dentro(page, alvo);

  await poke(page);
  await expect(linha).toHaveText('Acertou!');
  await expect(page.getByTestId('hud-streak')).toHaveText('1');
  await page.waitForTimeout(200);
  await poke(page, { certo: false });
  await expect(linha).toContainText('Faltou ↘ no movimento');
  await expect(passos.nth(1)).toHaveAttribute('data-status', 'fail');
  await expect(page.getByTestId('hud-streak')).toHaveText('0');
  const depois = await linha.boundingBox();
  expect([depois?.x, depois?.y]).toEqual([antes?.x, antes?.y]);
});

test('um golpe tarde demais aparece em frames, curto', async ({ page }) => {
  await compactar(page);
  await poke(page, { espera: 650 });
  await expect(hud(page).getByRole('status')).toHaveText(/^Tarde: \d+f depois, não cancela$/);
});

test('na Luta, um golpe solto não conta, o acerto conta dos dois lados e o aviso some sozinho', async ({ page }) => {
  await compactar(page, 'Luta');
  const conta = page.getByTestId('hud-tally');
  const agora = hud(page).getByRole('status');
  await expect(conta).toHaveText('0');
  await dentro(page, conta);

  const k = page.keyboard;
  await k.down('s');
  for (let i = 0; i < 3; i++) {
    await k.press('k');
    await page.waitForTimeout(120);
  }
  await k.up('s');
  await page.waitForTimeout(1200);
  await expect(conta).toHaveText('0');

  await poke(page);
  await expect(agora).toHaveText('Saiu');
  await expect(conta).toHaveText('1 de 1');
  await page.waitForTimeout(700);
  // olhando para a esquerda, sem avisar o app
  await poke(page, { frente: 'a' });
  await expect(conta).toHaveText('2 de 2');
  await expect(hud(page).getByRole('list', { name: 'Passos do combo' })).toBeVisible({ timeout: 4000 });
});

test('combo comprido termina em "…" em vez de um passo cortado', async ({ page }) => {
  await abrir(page);
  await page.getByRole('combobox', { name: 'Combo', exact: true }).selectOption({ label: 'Nível 3 no canto' });
  await page.getByRole('button', { name: 'Janela compacta' }).click();
  await page.setViewportSize(TAMANHO.Treino);
  await expect(hud(page).locator('.hud__more')).toHaveClass(/hud__more--on/);
  await dentro(page, hud(page).locator('.hud__more'));
});

test('os botões só aparecem com o mouse em cima ou pelo teclado', async ({ page }) => {
  await compactar(page);
  await page.mouse.move(-5, -5);
  await expect(barra(page)).toHaveCSS('opacity', '0');
  await page.mouse.move(60, 60);
  await expect(barra(page)).toHaveCSS('opacity', '1');
  for (const b of await barra(page).getByRole('button').all()) await dentro(page, b);
  await page.mouse.move(-5, -5);
  await barra(page).getByRole('button', { name: /^Zerar/ }).focus();
  await expect(barra(page)).toHaveCSS('opacity', '1');
  // na janela da Luta, a menor, todos cabem também
  await barra(page).getByRole('button', { name: 'Luta' }).click();
  await page.setViewportSize(TAMANHO.Luta);
  for (const b of await barra(page).getByRole('button').all()) await dentro(page, b);
});

test('atalhos trocam o modo, o combo e a conta sem mouse', async ({ page }) => {
  await compactar(page);
  const linha = hud(page).getByRole('status');
  await poke(page);
  await expect(page.getByTestId('hud-streak')).toHaveText('1');
  await page.keyboard.press('F9');
  await expect(page.getByTestId('hud-streak')).toHaveText('0');
  await page.keyboard.press('F8');
  await expect(linha).not.toHaveText('Poke com Hadoken');
  await page.keyboard.press('F6');
  await expect(page.getByTestId('hud-tally')).toBeVisible();
  await page.keyboard.press('F6');
  await expect(page.getByTestId('hud-streak')).toBeVisible();
});

test('F7 esconde a janela, deixa os cliques com o jogo e continua lendo', async ({ page }) => {
  await compactar(page);
  await page.keyboard.press('F7');
  await expect(hud(page)).toBeHidden();
  await expect.poll(async () => (await calls(page, 'set_click_through')).at(-1)).toEqual({ on: true });
  await poke(page);
  await page.keyboard.press('F7');
  await expect(hud(page)).toBeVisible();
  await expect(page.getByTestId('hud-streak')).toHaveText('1');
  await expect.poll(async () => (await calls(page, 'set_click_through')).at(-1)).toEqual({ on: false });
});

test('arrastar move a janela, e cada modo reabre onde foi deixado', async ({ page }) => {
  await compactar(page);
  await page.mouse.move(40, 90);
  await page.mouse.down();
  await page.mouse.up();
  await expect.poll(async () => (await calls(page, 'drag_compact')).length).toBe(1);
  // um botão é clique, não arrasto
  await barra(page).getByRole('button', { name: 'Som' }).click();
  expect((await calls(page, 'drag_compact')).length).toBe(1);

  await page.evaluate(() => (window as unknown as Win).__emit('hud:moved', { x: 700, y: 40 }));
  await page.keyboard.press('F6');
  await expect.poll(async () => (await calls(page, 'set_compact')).at(-1)).toEqual({ on: true, mode: 'fight', at: null });
  await page.keyboard.press('F6');
  await expect.poll(async () => (await calls(page, 'set_compact')).at(-1)).toEqual({ on: true, mode: 'train', at: { x: 700, y: 40 } });
});

test('cliques passam para o jogo e o atalho global os devolve', async ({ page }) => {
  await compactar(page);
  const cliques = barra(page).getByRole('button', { name: /^Cliques passam/ });
  await cliques.click();
  await expect(cliques).toHaveAttribute('aria-pressed', 'true');
  // sem poder clicar, a pessoa precisa ver como voltar
  await expect(hud(page)).toContainText('Ctrl+Shift+H devolve os cliques');
  await expect.poll(async () => (await calls(page, 'set_click_through')).at(-1)).toEqual({ on: true });
  await page.evaluate(() => (window as unknown as Win).__emit('hud:click-through', false));
  await expect(cliques).toHaveAttribute('aria-pressed', 'false');
});

test('se o atalho não puder ser reservado, os cliques continuam na janela', async ({ page }) => {
  await compactar(page);
  await page.evaluate(() => ((window as unknown as Win).__refuse = true));
  const cliques = barra(page).getByRole('button', { name: /^Cliques passam/ });
  await cliques.click();
  await expect(hud(page).getByRole('alert')).toContainText('Não deu para reservar o atalho');
  await expect(cliques).toHaveAttribute('aria-pressed', 'false');
});

test('o fundo da janela compacta se ajusta na calibração e não mexe no resto do app', async ({ page }) => {
  await abrir(page);
  await page.getByText('Calibrar teclas e botões').click();
  const fundo = page.getByRole('slider', { name: 'Fundo da janela compacta' });
  await expect(fundo).toHaveValue('92');
  await fundo.fill('80');
  await expect(page.locator('.look__value')).toHaveText('80%');
  await page.getByRole('button', { name: 'Janela compacta', exact: true }).click();
  await page.setViewportSize(TAMANHO.Treino);
  await expect(page.locator('html')).toHaveCSS('--hud-alpha', '0.80');
  expect(await hud(page).locator('.hud__plate').evaluate((el) => getComputedStyle(el).backgroundColor)).toMatch(/0\.8\)$/);
  await barra(page).getByRole('button', { name: 'Voltar ao tamanho normal' }).click();
  await expect(page.locator('html')).not.toHaveClass(/compact/);
  expect(await page.locator('html').evaluate((el) => el.style.getPropertyValue('--hud-alpha'))).toBe('');
});

test('por cima do jogo nada se anima nem desfoca', async ({ page }) => {
  await compactar(page);
  const mexendo = await hud(page).evaluate((el) =>
    [el, ...el.querySelectorAll('*')].filter((x) => {
      const c = getComputedStyle(x);
      return c.backdropFilter !== 'none' || c.animationIterationCount === 'infinite' && c.animationName !== 'none';
    }).length,
  );
  expect(mexendo).toBe(0);
});

test('Desempenho máximo desliga feixe e brilhos no app todo e fica guardado', async ({ page }) => {
  await abrir(page);
  await page.getByText('Calibrar teclas e botões').click();
  const calmo = page.getByRole('button', { name: 'Desempenho máximo' });
  const animacao = () => page.locator('.step--beam').first().evaluate((el) => getComputedStyle(el, '::before').animationName);
  expect(await animacao()).toBe('beam');
  await calmo.click();
  await expect(calmo).toHaveAttribute('aria-pressed', 'true');
  await expect(page.locator('html')).toHaveAttribute('data-fx', 'off');
  expect(await animacao()).toBe('none');
  await expect(page.locator('.step--beam').first()).toHaveCSS('box-shadow', 'none');
  expect((await prefs(page)).calm).toBe(true);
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
  await expect(page.locator('html')).toHaveCSS('--hud-alpha', '0.85');
  await expect.poll(async () => (await calls(page, 'set_compact')).at(-1)).toEqual({ on: true, mode: 'train', at: null });
});
