import { expect, test, type Page } from './fixtures';

// No navegador não há ponte Electron: o teclado vem dos eventos da página, com as teclas padrão
// (W/Espaço A S D para direções, U I O = LP MP HP, J K L = LK MK HK, F2 lado, F4 pausa).

const open = async (page: Page) => {
  await page.goto('/');
  await page.evaluate(() => localStorage.clear());
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await page.getByLabel('Personagem').selectOption({ label: 'Ryu' });
  await page.getByRole('combobox', { name: 'Combo', exact: true }).selectOption({ label: 'Poke com Hadoken' });
};

const steps = (page: Page) => page.getByRole('list', { name: 'Passos do combo' }).getByRole('listitem');

/** 2MK > 236HP olhando para a direita, com uma tecla de HP escolhível, no ritmo de uma pessoa. */
async function pokeHadoken(page: Page, hp = 'o', forward = 'd') {
  const k = page.keyboard;
  await k.down('s');
  await k.press('k');
  await page.waitForTimeout(80); // apertos a menos de 50 ms contam como simultâneos
  await k.down(forward);
  await k.up('s');
  await k.press(hp);
  await k.up(forward);
}

test('acerta o combo e conta a sequência', async ({ page }) => {
  await open(page);
  await expect(page.getByRole('status')).toContainText('Faça o combo');
  await pokeHadoken(page);
  await expect(page.getByRole('status')).toContainText('Acertou');
  await expect(page.getByTestId('streak')).toHaveText('1');
  const bar = page.getByRole('progressbar', { name: 'Rumo aos 10 seguidos' });
  await expect(bar).toHaveAttribute('aria-valuenow', '1');
  await expect(bar).toHaveAttribute('aria-valuemax', '10');
  await expect(steps(page).nth(0)).toHaveAttribute('data-status', 'ok');
  await expect(steps(page).nth(1)).toHaveAttribute('data-status', 'ok');
  await expect(page.getByRole('list', { name: 'Seus inputs' }).getByRole('listitem').first()).toBeVisible();

  await page.waitForTimeout(200);
  await pokeHadoken(page);
  await expect(page.getByTestId('streak')).toHaveText('2');
});

test('sem a diagonal, o passo 2 fica vermelho com o motivo', async ({ page }) => {
  await open(page);
  const k = page.keyboard;
  await k.down('s');
  await k.press('k');
  await page.waitForTimeout(80);
  await k.up('s');
  await k.down('d');
  await k.press('o');
  await k.up('d');
  await expect(steps(page).nth(1)).toHaveAttribute('data-status', 'fail');
  await expect(steps(page).nth(1)).toContainText('Faltou');
  await expect(page.getByRole('status')).toContainText('Errou');
  await expect(page.getByTestId('streak')).toHaveText('0');
  await expect(page.getByRole('progressbar', { name: 'Rumo aos 10 seguidos' })).toHaveAttribute('aria-valuenow', '0');
});

test('do lado direito, trás e frente se invertem', async ({ page }) => {
  await open(page);
  await page.getByRole('button', { name: 'Estou do lado direito' }).click();
  await expect(page.getByRole('button', { name: 'Estou do lado direito' })).toHaveAttribute('aria-pressed', 'true');
  await pokeHadoken(page, 'o', 'a');
  await expect(page.getByRole('status')).toContainText('Acertou');
});

test('calibra HP para a tecla Z e usa a nova tecla', async ({ page }) => {
  await open(page);
  await page.getByText('Calibrar teclas e botões').click();
  await page.getByRole('button', { name: 'Trocar HP' }).click();
  await expect(page.getByText('Aperte a tecla ou o botão de HP')).toBeVisible();
  await page.keyboard.press('z');
  await expect(page.getByTestId('binding-HP')).toContainText('Z');
  await pokeHadoken(page, 'z');
  await expect(page.getByRole('status')).toContainText('Acertou');

  // a calibração fica salva
  await page.reload();
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await page.getByText('Calibrar teclas e botões').click();
  await expect(page.getByTestId('binding-HP')).toContainText('Z');
});

test('pausar leitura ignora as teclas', async ({ page }) => {
  await open(page);
  await page.getByRole('button', { name: 'Pausar leitura' }).click();
  await pokeHadoken(page);
  await expect(page.getByRole('status')).toContainText('Leitura pausada');
  await expect(page.getByRole('list', { name: 'Seus inputs' }).getByRole('listitem')).toHaveCount(0);

  // o atalho (F4) volta a ler
  await page.keyboard.press('F4');
  await pokeHadoken(page);
  await expect(page.getByRole('status')).toContainText('Acertou');
});

test('soltar uma direção durante a pausa não a deixa presa', async ({ page }) => {
  await open(page);
  const k = page.keyboard;
  await k.down('s');
  await k.press('F4');
  await k.up('s');
  await k.press('F4');
  // 2MK pede ↓; um 5MK (em pé) agora tem de ser lido em pé
  await k.press('k');
  await expect(steps(page).nth(0)).toHaveAttribute('data-status', 'fail');
  await expect(steps(page).nth(0)).toContainText('Direção errada');
});

test('placar cabe na janela compacta', async ({ page }) => {
  await open(page);
  await page.setViewportSize({ width: 620, height: 340 });
  await page.evaluate(() => document.documentElement.classList.add('compact'));
  for (const el of [page.getByRole('status'), page.getByTestId('streak'), steps(page).first()]) {
    const box = await el.boundingBox();
    expect(box && box.y + box.height).toBeLessThanOrEqual(340);
  }
});

test('o botão Treinar da lista de combos abre o treino daquele combo', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Combos', exact: true }).click();
  await page.getByLabel('Personagem').selectOption({ label: 'Ryu' });
  await page.getByRole('listitem').filter({ hasText: 'Poke com Hadoken' }).getByRole('button', { name: 'Treinar' }).click();
  await expect(page.getByRole('combobox', { name: 'Combo', exact: true })).toHaveValue('ryu-poke-com-hadoken');
});

test('direções feitas na pausa não contam para o golpe depois dela', async ({ page }) => {
  await open(page);
  const k = page.keyboard;
  await k.down('s');
  await k.press('k'); // 2MK
  await k.up('s');
  await page.waitForTimeout(80);
  await k.press('F4'); // pausa
  await expect(page.getByRole('status')).toContainText('Leitura pausada');
  await k.down('s');
  await k.down('d');
  await k.up('s'); // ↓ ↘ → feitos na pausa
  await k.press('F4'); // volta a ler, ainda segurando →
  await k.press('o'); // HP
  await k.up('d');
  await expect(page.getByRole('status')).not.toContainText('Acertou');
  await expect(steps(page).nth(1)).not.toHaveAttribute('data-status', 'ok');
});
