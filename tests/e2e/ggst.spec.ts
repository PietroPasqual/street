import { expect, test, type Page } from './fixtures-ggst';
import { test as limpo } from '@playwright/test';

const nav = (page: Page, name: string) => page.getByRole('navigation').getByRole('button', { name, exact: true }).click();
const trocarPara = async (page: Page, jogo: RegExp) => {
  await page.getByRole('button', { name: 'Trocar jogo' }).click();
  await page.getByRole('list', { name: 'Jogos' }).getByRole('button', { name: jogo }).click();
  const pular = page.getByRole('button', { name: 'Pular' });
  if (await pular.isVisible().catch(() => false)) await pular.click();
  await expect(page.getByRole('heading', { name: 'Treine o que importa.' })).toBeVisible();
};

limpo('escolher o Strive leva ao quiz e ao início do Strive', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('list', { name: 'Jogos' }).getByRole('button', { name: /Guilty Gear -Strive-/ }).click();
  await expect(page.getByText('Pergunta 1 de 3')).toBeVisible();
  await page.getByRole('button', { name: 'Pular' }).click();
  await expect(page.locator('.brand__tag')).toHaveText('para Guilty Gear -Strive-');
  await expect(page.locator('.sidebar__foot')).toContainText('Guilty Gear -Strive-');
  expect(await page.evaluate(() => localStorage.getItem('hitconfirm:jogo'))).toBe('ggst');
});

test('o elenco e a página do lutador são do Strive', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Personagens');
  await expect(page.getByRole('button', { name: /^Sol Badguy/ })).toBeVisible();
  await expect(page.getByRole('button', { name: /^Ryu/ })).toHaveCount(0);
  await page.getByRole('button', { name: /^Sol Badguy/ }).click();
  await expect(page.getByRole('heading', { name: 'Sol Badguy', level: 1 })).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Overdrives' })).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Super Arts' })).toHaveCount(0);
  await expect(page.locator('img.detail__portrait')).toHaveAttribute('src', /art\/ggst\/portraits\/sol\.webp/);
});

test('comandos do Strive mostram os botões do Strive', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Personagens');
  await page.getByRole('button', { name: /^Sol Badguy/ }).click();
  await expect(page.locator('.cap--slash').first()).toHaveText('S');
  await expect(page.locator('.cap--heavy').first()).toHaveText('H');
  await expect(page.locator('.cap--dust').first()).toHaveText('D');
});

test('filtros de combo usam Tensão', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Combos');
  const recurso = page.getByRole('combobox', { name: /Recurso/ });
  await expect(recurso.locator('option', { hasText: 'Tensão' })).toHaveCount(1);
  await expect(recurso.locator('option', { hasText: 'Barra Drive' })).toHaveCount(0);
});

test('progresso separado por jogo', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Combos');
  await page.getByRole('button', { name: 'Marcar como aprendido' }).first().click();
  await nav(page, 'Início');
  await expect(page.locator('.progress__count')).toHaveText(/^1 de \d+ combos aprendidos$/);
  await trocarPara(page, /Street Fighter 6/);
  await expect(page.locator('.progress__count')).toHaveText(/^0 de \d+ combos aprendidos$/);
  expect(await page.evaluate(() => localStorage.getItem('sf6guia:progress') ?? '')).not.toContain('sol-');
  await page.reload();
  await expect(page.locator('.progress__count')).toHaveText(/^0 de \d+ combos aprendidos$/);
  await trocarPara(page, /Guilty Gear -Strive-/);
  await expect(page.locator('.progress__count')).toHaveText(/^1 de \d+ combos aprendidos$/);
});

limpo('quem usa números no SF6 abre o Strive em números', async ({ page }) => {
  await page.addInitScript(() => {
    if (localStorage.getItem('hitconfirm:jogo') === null) {
      localStorage.setItem('hitconfirm:jogo', 'sf6');
      localStorage.setItem('sf6guia:progress', '{"learned":[],"notation":"numpad","level":"iniciante"}');
    }
  });
  await page.goto('/');
  await trocarPara(page, /Guilty Gear -Strive-/);
  await expect(page.getByRole('button', { name: 'Números' })).toHaveAttribute('aria-pressed', 'true');
});

test('último lutador de outro jogo não quebra o início nem o treino', async ({ page }) => {
  await page.addInitScript(() => {
    if (localStorage.getItem('hitconfirm:progress:ggst') === null)
      localStorage.setItem(
        'hitconfirm:progress:ggst',
        '{"learned":[],"notation":"arrows","lastCharacter":"ryu","lastCombo":"ryu-confirmacao-leve"}',
      );
  });
  await page.goto('/');
  await expect(page.getByRole('heading', { name: 'Treine o que importa.' })).toBeVisible();
  await expect(page.getByRole('button', { name: /^Continuar com/ })).toHaveCount(0);
  await nav(page, 'Treino');
  await expect(page.getByText(/chega na próxima versão/)).toBeVisible();
});

test('treino do Strive só mostra o combo', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Treino');
  await expect(page.getByText(/A leitura dos comandos do Guilty Gear -Strive- chega na próxima versão/)).toBeVisible();
  await expect(page.locator('.input .cap--btn').first()).toBeVisible();
  await expect(page.getByRole('button', { name: /Calibrar/ })).toHaveCount(0);
  await expect(page.getByRole('button', { name: /Estou do lado direito/ })).toHaveCount(0);
});

test('controles do Strive sem Clássico ou Moderno', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Controles');
  await expect(page.getByRole('heading', { name: 'Clássico ou Moderno?' })).toHaveCount(0);
  await expect(page.getByText('Hitbox (leverless)').first()).toBeVisible();
});

test('combos do Strive filtram por situação', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Combos');
  await expect(page.getByLabel('Situação')).toBeVisible();
  await expect(page.getByLabel('Situação').locator('option', { hasText: 'Counter Hit' })).toHaveCount(1);
});

test('a página do Sol sobe de Fácil a Difícil', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Personagens');
  await page.getByRole('button', { name: /^Sol Badguy/ }).click();
  const niveis = await page.locator('.combo .diff').allTextContents();
  expect(niveis.indexOf('Difícil')).toBeGreaterThan(niveis.lastIndexOf('Fácil'));
  expect(niveis.lastIndexOf('Fácil')).toBeGreaterThanOrEqual(0);
});

test('treino do Strive tem janela compacta por cima do jogo no app desktop', async ({ page }) => {
  await page.addInitScript(() => {
    const w = window as unknown as { __calls: [string, unknown][]; __TAURI__: unknown };
    w.__calls = [];
    w.__TAURI__ = {
      core: {
        invoke: async (cmd: string, args: unknown) => {
          w.__calls.push([cmd, args]);
          if (cmd === 'legacy_storage') return { progress: null, bindings: null };
          return null;
        },
      },
      event: { listen: async () => () => {} },
    };
  });
  const compacta = (on: boolean) =>
    page.evaluate((on) => (window as unknown as { __calls: [string, { on?: boolean }][] }).__calls.some(([c, a]) => c === 'set_compact' && a?.on === on), on);
  await page.goto('/');
  await nav(page, 'Treino');
  const botao = page.getByRole('button', { name: 'Janela compacta' });
  await botao.click();
  await expect(botao).toHaveAttribute('aria-pressed', 'true');
  await expect.poll(() => compacta(true)).toBe(true);
  await page.setViewportSize({ width: 620, height: 340 });
  await expect(page.locator('html')).toHaveClass(/compact/);
  await expect(page.locator('.sidebar')).toBeHidden();
  const combo = await page.locator('.preview .input').first().boundingBox();
  expect(combo && combo.y + combo.height).toBeLessThanOrEqual(340);
  // sair da janela compacta volta ao tamanho normal
  await botao.click();
  await expect.poll(() => compacta(false)).toBe(true);
  await expect(page.locator('html')).not.toHaveClass(/compact/);
});

test('no navegador o treino do Strive não oferece janela compacta', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Treino');
  await expect(page.getByText(/chega na próxima versão/)).toBeVisible();
  await expect(page.getByRole('button', { name: 'Janela compacta' })).toHaveCount(0);
});

test('início e controle do Guilty Gear -Strive-: novidades anunciadas e botões padrão', async ({ page }) => {
  await page.goto('/');
  const lista = page.getByRole('list', { name: 'Próximas atualizações do Guilty Gear -Strive-' });
  await expect(lista.getByText('Tipo de controle NEXUS')).toBeVisible();
  await page.getByRole('navigation').getByRole('button', { name: 'Controles', exact: true }).click();
  await page.getByRole('tab', { name: 'Controle e Arcade Stick' }).click();
  await expect(page.getByRole('heading', { name: 'Botões padrão do jogo' })).toBeVisible();
  await expect(page.getByText('RB / R1', { exact: true })).toBeVisible();
});
