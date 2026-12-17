import { expect, test, type Page } from './fixtures';
import { test as strive } from './fixtures-ggst';

const nav = (page: Page, name: string) => page.getByRole('navigation').getByRole('button', { name, exact: true }).click();
const comboSelect = (page: Page) => page.getByRole('combobox', { name: 'Combo', exact: true });
const escada = (page: Page) => page.getByRole('group', { name: 'Escada do lutador' });

const abrirTreinoRyu = async (page: Page, combo: string) => {
  await page.goto('/');
  await page.evaluate(() => localStorage.clear());
  await page.goto('/');
  await nav(page, 'Treino');
  await page.getByLabel('Personagem').selectOption({ label: 'Ryu' });
  await comboSelect(page).selectOption({ label: combo });
};

/** 2MK > 236HP olhando para a direita, no ritmo de uma pessoa (teclas padrão do navegador). */
async function pokeHadoken(page: Page) {
  const k = page.keyboard;
  await k.down('s');
  await k.press('k');
  await page.waitForTimeout(80);
  await k.down('d');
  await k.up('s');
  await k.press('o');
  await k.up('d');
}

test('setas andam pela escada do Ryu e param nas pontas', async ({ page }) => {
  await abrirTreinoRyu(page, 'Confirmação leve');
  const anterior = escada(page).getByRole('button', { name: 'Anterior' });
  const proximo = escada(page).getByRole('button', { name: 'Próximo' });
  await expect(anterior).toBeDisabled();
  await proximo.click();
  await expect(comboSelect(page)).toHaveValue('ryu-poke-com-hadoken');
  await expect(anterior).toBeEnabled();
  // trocar de combo zera a tentativa em andamento
  await pokeHadoken(page);
  await expect(page.getByTestId('streak')).toHaveText('1');
  await proximo.click();
  await expect(comboSelect(page)).toHaveValue('ryu-punicao-media');
  await expect(page.getByTestId('streak')).toHaveText('0');
  await anterior.click();
  await expect(comboSelect(page)).toHaveValue('ryu-poke-com-hadoken');

  await comboSelect(page).selectOption({ label: 'Punição máxima no canto' });
  await expect(proximo).toBeDisabled();
});

test('no 10/10, marcar e ir para o próximo segue a escada', async ({ page }) => {
  await abrirTreinoRyu(page, 'Poke com Hadoken');
  for (let i = 1; i <= 10; i++) {
    await pokeHadoken(page);
    await expect(page.getByTestId('streak')).toHaveText(String(i));
    await page.waitForTimeout(200);
  }
  await expect(page.getByRole('button', { name: 'Marcar como aprendido' })).toBeVisible();
  await page.getByRole('button', { name: 'Marcar e ir para o próximo' }).click();
  await expect(comboSelect(page)).toHaveValue('ryu-punicao-media');
  await expect(page.getByTestId('streak')).toHaveText('0');
  await expect
    .poll(() => page.evaluate(() => JSON.parse(localStorage.getItem('sf6guia:progress') ?? '{}').learned ?? []))
    .toContain('ryu-poke-com-hadoken');
});

strive('treino do Strive marca como aprendido e anda pela escada sem abrir a lista', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Treino');
  await page.getByLabel('Personagem').selectOption({ label: 'Sol Badguy' });
  await expect(page.locator('.preview__name')).toHaveText('Chute rápido');

  const aprendido = page.locator('.preview').getByRole('button', { name: /aprendido/i });
  await expect(aprendido).toHaveAttribute('aria-pressed', 'false');
  await aprendido.click();
  await expect(aprendido).toHaveAttribute('aria-pressed', 'true');
  await expect(aprendido).toHaveText('Aprendido');

  await escada(page).getByRole('button', { name: 'Próximo' }).click();
  await expect(page.locator('.preview__name')).toHaveText('Rasteira baixa');
  await expect(aprendido).toHaveAttribute('aria-pressed', 'false');
  await escada(page).getByRole('button', { name: 'Anterior' }).click();
  await expect(page.locator('.preview__name')).toHaveText('Chute rápido');
  await expect(aprendido).toHaveAttribute('aria-pressed', 'true');

  // o que foi marcado no Treino aparece na lista de combos
  await nav(page, 'Combos');
  await page.getByLabel('Personagem').selectOption({ label: 'Sol Badguy' });
  await expect(page.locator('.combo', { hasText: 'Chute rápido' }).getByRole('button', { name: 'Aprendido' })).toBeVisible();
});

test('limpar filtros fica à mão enquanto houver filtro, não só na lista vazia', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Combos');
  const limpar = page.getByRole('button', { name: 'Limpar filtros' });
  await expect(limpar).toHaveCount(0);
  const total = await page.locator('.count').innerText();

  await page.getByLabel('Dificuldade').selectOption({ label: 'Difícil' });
  await expect(limpar).toHaveCount(1);
  await expect(page.locator('.count')).not.toHaveText(total);
  await limpar.click();
  await expect(limpar).toHaveCount(0);
  await expect(page.getByLabel('Dificuldade')).toHaveValue('');
  await expect(page.locator('.count')).toHaveText(total);
});
