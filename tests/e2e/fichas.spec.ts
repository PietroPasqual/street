import { expect, test, type Page } from './fixtures';

const paleta = async (page: Page, busca: string, opcao: string) => {
  await expect(page.getByRole('navigation')).toBeVisible();
  await page.keyboard.press('Control+k');
  await page.getByRole('combobox', { name: 'Buscar em tudo' }).fill(busca);
  await page.getByRole('option', { name: opcao }).first().click();
};
const ficha = async (page: Page) => {
  await page.goto('/');
  await paleta(page, 'fichas de matchup', 'Fichas de matchup');
  await page.getByLabel('Você joga de').selectOption('ryu');
  await page.getByRole('combobox', { name: 'Contra', exact: true }).selectOption('ken');
  await expect(page.getByTestId('par')).toHaveText('Ryu contra Ken');
};

test('lembretes, respostas e replays ficam guardados por par', async ({ page }) => {
  await ficha(page);
  const lembrete = page.getByLabel('Novo lembrete');
  for (const t of ['Ele pula depois de defender', 'Punir o 2HK', '<b>Respirar</b>']) {
    await lembrete.fill(t);
    await page.keyboard.press('Enter');
    await expect(lembrete).toHaveValue('');
    await expect(lembrete).toBeFocused();
  }
  await expect(page.locator('.sheet__reminders li span')).toHaveText(['Ele pula depois de defender', 'Punir o 2HK', '<b>Respirar</b>']);

  await page.getByRole('combobox', { name: 'Golpe do rival', exact: true }).fill('236kk');
  await page.getByRole('combobox', { name: 'Sua resposta' }).fill('623XP');
  await page.getByRole('button', { name: 'Guardar resposta' }).click();
  await expect(page.getByRole('alert')).toContainText('Sua resposta: Não reconheço');
  await page.getByRole('combobox', { name: 'Sua resposta' }).fill('623HP');
  await page.getByLabel('Quando (se quiser)').fill('Na defesa');
  await page.getByRole('button', { name: 'Guardar resposta' }).click();
  await expect(page.getByRole('alert')).toHaveCount(0);
  const resposta = page.locator('.sheet__answers li');
  await expect(resposta).toHaveCount(1);
  await expect(resposta.locator('.cap--btn')).toHaveText(['KK', 'HP']);

  // outro par é outra ficha
  await page.getByRole('combobox', { name: 'Contra', exact: true }).selectOption('guile');
  await expect(page.locator('.sheet__reminders li')).toHaveCount(0);
  await expect(resposta).toHaveCount(0);

  await page.reload();
  await paleta(page, 'contra ken', 'Contra Ken');
  await expect(page.getByTestId('par')).toHaveText('Ryu contra Ken');
  await expect(page.locator('.sheet__reminders li')).toHaveCount(3);
  await page.getByRole('button', { name: 'Apagar o lembrete 1' }).click();
  await expect(page.locator('.sheet__reminders li span').first()).toHaveText('Punir o 2HK');
});

test('cinco lembretes é o limite', async ({ page }) => {
  await ficha(page);
  for (let i = 1; i <= 5; i++) {
    await page.getByLabel('Novo lembrete').fill(`Lembrete ${i}`);
    await page.keyboard.press('Enter');
    await expect(page.locator('.sheet__reminders li')).toHaveCount(i);
  }
  await expect(page.getByLabel('Novo lembrete')).toHaveCount(0);
  await expect(page.getByText('Cinco é o limite')).toBeVisible();
});

test('replay: só link https do YouTube ou código do CFN, sem vídeo dentro do app', async ({ page }) => {
  await ficha(page);
  const link = page.getByLabel('Código do CFN ou link do YouTube');
  const guardar = page.getByRole('button', { name: 'Guardar replay' });
  for (const ruim of ['http://youtu.be/dQw4w9WgXcQ', 'javascript:alert(1)', 'https://exemplo.com/watch?v=dQw4w9WgXcQ']) {
    await link.fill(ruim);
    await guardar.click();
    await expect(page.getByRole('alert')).toBeVisible();
    await expect(page.locator('.sheet__replays li')).toHaveCount(0);
  }
  await link.fill('https://youtu.be/dQw4w9WgXcQ?si=rastreio');
  // digitar números no campo não aciona os atalhos do menu
  await page.getByLabel('Momento').pressSequentially('04:12');
  await page.getByLabel('O que olhar').fill('Safejump no canto');
  await guardar.click();
  const a = page.getByRole('link', { name: 'Abrir no YouTube em 04:12' });
  await expect(a).toHaveAttribute('href', 'https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=252s');
  await expect(a).toHaveAttribute('rel', 'noopener noreferrer');
  await link.fill('abc123xyz');
  await guardar.click();
  await expect(page.locator('.sheet__code')).toHaveText('ABC123XYZ');
  await expect(page.locator('iframe, video')).toHaveCount(0);
});

test('no app desktop, o vídeo abre pela casca, só com o id e o momento', async ({ page }) => {
  await page.addInitScript(() => {
    const w = window as unknown as { __TAURI__: unknown; __calls: unknown[] };
    w.__calls = [];
    w.__TAURI__ = {
      core: {
        invoke: async (cmd: string, args: unknown) => {
          w.__calls.push([cmd, args]);
          return cmd === 'legacy_storage' ? { progress: null, bindings: null } : null;
        },
      },
      event: { listen: async () => () => undefined },
    };
  });
  await ficha(page);
  await page.getByLabel('Código do CFN ou link do YouTube').fill('https://youtu.be/dQw4w9WgXcQ?t=30');
  await page.getByRole('button', { name: 'Guardar replay' }).click();
  await page.getByRole('button', { name: 'Abrir no YouTube em 00:30' }).click();
  const calls = await page.evaluate(() => (window as unknown as { __calls: [string, unknown][] }).__calls);
  expect(calls.filter(([c]) => c === 'open_video')).toEqual([['open_video', { id: 'dQw4w9WgXcQ', at: 30 }]]);
});

test('a página do lutador leva às fichas dele, e o Tekken também tem', async ({ page }) => {
  await page.goto('/');
  await paleta(page, 'guile', 'Guile');
  await page.getByRole('button', { name: 'Vou enfrentar Guile' }).click();
  await expect(page.getByTestId('par')).toHaveText(/ contra Guile$/);
  await page.getByLabel('Novo lembrete').fill('Andar devagar');
  await page.keyboard.press('Enter');
  await page.getByRole('button', { name: 'Ver a página de Guile' }).click();
  await expect(page.locator('.sheet__links')).toContainText('contra Guile');

  await page.evaluate(() => localStorage.setItem('hitconfirm:jogo', 'tekken8'));
  await page.reload();
  await paleta(page, 'fichas', 'Fichas de matchup');
  await page.getByRole('combobox', { name: 'Golpe do rival', exact: true }).fill('df+2');
  await page.getByRole('combobox', { name: 'Sua resposta' }).fill('1, 2');
  await page.getByRole('button', { name: 'Guardar resposta' }).click();
  await expect(page.locator('.sheet__answers li')).toHaveCount(1);
  await expect(page.getByLabel('Link do YouTube')).toBeVisible();
});
