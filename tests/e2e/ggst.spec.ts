import { expect, test, type Page } from './fixtures-ggst';
import { test as limpo } from '@playwright/test';
import { tocar, toque } from './teclas';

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
  await expect(page.getByTestId('live')).toBeVisible();
});

test('treino do Strive lê gatling, especial e Roman Cancel', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Treino');
  await expect(page.getByTestId('live').locator('[data-button]')).toHaveText(['P', 'K', 'S', 'H', 'D']);
  await page.getByRole('button', { name: 'Movimentos' }).click();
  // W/A/S/D; J U I O L = P K S H D
  await tocar(page, [
    [0, 's', true],
    [40, 'd', true],
    [80, 's', false],
    ...toque(110, 'j'),
    [160, 'd', false],
  ]);
  await expect(page.locator('.board__status')).toHaveText('Acertou!');
  await page.getByLabel('Movimento').selectOption({ label: 'Roman Cancel (5H > RC)' });
  await tocar(page, [...toque(0, 'o'), ...toque(200, 'j'), ...toque(202, 'u'), ...toque(204, 'i')]);
  await expect(page.locator('.board__status')).toHaveText('Acertou!');
  await expect(page.locator('.steps .step[data-status="ok"]')).toHaveCount(2);
});

test('no Strive cima vence baixo, e a escolha não muda a do Street Fighter 6', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Treino');
  await page.getByText('Calibrar teclas e botões').click();
  const regra = page.getByLabel('Cima e baixo apertados juntos');
  await expect(regra).toHaveValue('up');
  await regra.selectOption('neutral');
  const chaves = await page.evaluate(() => [localStorage.getItem('hitconfirm:socd:ggst'), localStorage.getItem('hitconfirm:socd')]);
  expect(chaves).toEqual(['neutral', null]);
  await expect(page.getByRole('row', { name: /Roman Cancel \(P\+K\+S\)/ })).toContainText('Nada');
});

test('a luta do Strive só grava e a revisão fala os botões do Strive', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Treino');
  await page.getByLabel('Personagem').selectOption({ label: 'Sol Badguy' });
  await page.getByRole('combobox', { name: 'Combo', exact: true }).selectOption({ label: 'Chute rápido' });
  await page.getByRole('group', { name: 'Modo da leitura' }).getByRole('button', { name: 'Luta' }).click();
  // 5K > 6S > 214S, mas no fim veio 214H
  await tocar(page, [
    ...toque(0, 'u'),
    [100, 'd', true],
    ...toque(200, 'i'),
    [240, 'd', false],
    [260, 's', true],
    [300, 'a', true],
    [340, 's', false],
    ...toque(380, 'o'),
    [420, 'a', false],
  ]);
  await page.waitForTimeout(700);
  await expect(page.locator('.board__status')).toHaveText('Gravando a luta.');
  await page.getByRole('button', { name: 'Encerrar e revisar' }).click();
  const revisao = page.getByRole('region', { name: 'Revisão da luta' });
  await expect(revisao).toContainText('veio H no lugar de S');
  await expect(revisao).not.toContainText(/\b[LMH][PK]\b/);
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
  await expect.poll(() => compacta(true)).toBe(true);
  await page.setViewportSize({ width: 560, height: 110 });
  await expect(page.locator('html')).toHaveClass(/compact/);
  await expect(page.locator('.sidebar')).toBeHidden();
  const combo = await page.getByTestId('hud').locator('.input').first().boundingBox();
  expect(combo && combo.y + combo.height).toBeLessThanOrEqual(110);
  await page.getByRole('button', { name: 'Voltar ao tamanho normal' }).click();
  await expect.poll(() => compacta(false)).toBe(true);
  await expect(page.locator('html')).not.toHaveClass(/compact/);
});

test('no navegador o treino do Strive não oferece janela compacta', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Treino');
  await expect(page.getByTestId('live')).toBeVisible();
  await expect(page.getByRole('button', { name: 'Janela compacta' })).toHaveCount(0);
});

test('início e controle do Guilty Gear -Strive-: novidades anunciadas e botões padrão', async ({ page }) => {
  await page.goto('/');
  const lista = page.getByRole('list', { name: 'Próximas atualizações do Guilty Gear -Strive-' });
  await expect(lista.getByText('Tipo de controle NEXUS')).toBeVisible();
  await page.getByRole('navigation').getByRole('button', { name: 'Controles', exact: true }).click();
  await page.getByRole('tab', { name: 'Controle e Arcade Stick' }).click();
  await expect(page.getByRole('heading', { name: 'Botões padrão do jogo' })).toBeVisible();
  await expect(page.locator('.keymap').first().getByText('RB / R1', { exact: true })).toBeVisible();
});
