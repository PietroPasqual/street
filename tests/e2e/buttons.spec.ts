import { expect, test, type Locator, type Page } from './fixtures';
import { folga } from './placa';

const nav = (page: Page, name: string) => page.getByRole('navigation').getByRole('button', { name, exact: true }).click();
const css = (l: Locator, prop: string) => l.evaluate((el, p) => getComputedStyle(el).getPropertyValue(p), prop);
// a placa colorida do botão é o ::before inclinado
const plate = (l: Locator, prop: string) => l.evaluate((el, p) => getComputedStyle(el, '::before').getPropertyValue(p), prop);

async function fresh(page: Page) {
  await page.goto('/');
  await page.evaluate(() => localStorage.clear());
  await page.goto('/');
}

async function openTraining(page: Page) {
  await nav(page, 'Treino');
  await page.getByLabel('Personagem').selectOption({ label: 'Ryu' });
  await page.getByRole('combobox', { name: 'Combo', exact: true }).selectOption({ label: 'Poke com Hadoken' });
}

// botão do sistema novo: placa diagonal (o ::before inclinado), sem base 3D embaixo
async function expectNewButton(b: Locator) {
  await expect(b).toHaveClass(/\bbtn\b/);
  expect(await css(b, 'background-image')).toBe('none');
  const m = (await plate(b, 'transform')).match(/^matrix\(([^)]+)\)$/);
  expect(m, 'a placa deveria estar inclinada').not.toBeNull();
  const [a, , c] = m![1].split(',').map(Number);
  expect(a).toBe(1);
  expect(Math.abs(c)).toBeGreaterThan(0.15);
  // nenhuma sombra externa deslocada para baixo (a "base" dos botões antigos)
  const outerDrop = (await plate(b, 'box-shadow'))
    .split(/,(?![^(]*\))/)
    .filter((l) => !l.includes('inset'))
    .some((l) => parseFloat(l.replace(/rgba?\([^)]*\)/, '').trim().split(/\s+/)[1]) > 0);
  expect(outerDrop).toBe(false);
}

test('botões de ação são do sistema novo', async ({ page }) => {
  await fresh(page);
  await nav(page, 'Combos');
  await page.getByLabel('Personagem').selectOption({ label: 'Ryu' });
  await expectNewButton(page.getByRole('button', { name: 'Treinar', exact: true }).first());
  await expectNewButton(page.getByRole('button', { name: 'Marcar como aprendido' }).first());
  await openTraining(page);
  await expectNewButton(page.getByRole('button', { name: 'Estou do lado direito' }));
  await expectNewButton(page.getByRole('button', { name: 'Pausar leitura' }));
});

test('ligado muda de cor', async ({ page }) => {
  await fresh(page);
  await openTraining(page);
  const pause = page.getByRole('button', { name: 'Pausar leitura' });
  await pause.click();
  await page.mouse.move(0, 0);
  await expect(pause).toHaveAttribute('aria-pressed', 'true');
  expect(await plate(pause, 'background-color')).not.toBe(await plate(page.getByRole('button', { name: 'Estou do lado direito' }), 'background-color'));
});

test('continuar é o principal', async ({ page }) => {
  await fresh(page);
  await nav(page, 'Personagens');
  await page.getByRole('button', { name: /^Ryu/ }).click();
  await nav(page, 'Início');
  await expect(page.getByRole('button', { name: 'Continuar com Ryu' })).toHaveClass(/\bbtn--primary\b/);
});

test('hover clareia e movimento reduzido não encolhe ao apertar', async ({ page }) => {
  await fresh(page);
  await nav(page, 'Combos');
  const b = page.getByRole('button', { name: 'Marcar como aprendido' }).first();
  const rest = await plate(b, 'background-color');
  await b.hover();
  await expect.poll(() => plate(b, 'background-color')).not.toBe(rest);
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.mouse.down();
  expect(await css(b, 'transform')).toBe('none');
  await page.mouse.up();
});

test('alto contraste mantém borda dos botões', async ({ page }) => {
  await page.emulateMedia({ forcedColors: 'active' });
  await fresh(page);
  await nav(page, 'Combos');
  expect(await css(page.getByRole('button', { name: 'Treinar', exact: true }).first(), 'border-top-style')).not.toBe('none');
});

test('teclas sem degradê e com base', async ({ page }) => {
  await fresh(page);
  await nav(page, 'Combos');
  await page.getByLabel('Personagem').selectOption({ label: 'Ryu' });
  const bad = await page.locator('.cap').evaluateAll((els) =>
    els
      .map((el) => getComputedStyle(el))
      .filter((s) => s.backgroundImage !== 'none' || !s.boxShadow.includes('0px 4px 0px')).length,
  );
  expect(bad).toBe(0);
});

test('força do golpe distinguível pelo fundo', async ({ page }) => {
  await fresh(page);
  await nav(page, 'Combos');
  const bg = (sel: string) => css(page.locator(sel).first(), 'background-color');
  const [l, m, h] = [await bg('.cap--l.cap--punch'), await bg('.cap--m.cap--punch'), await bg('.cap--h.cap--punch')];
  expect(new Set([l, m, h]).size).toBe(3);
});

test('aperto mais novo afunda no histórico', async ({ page }) => {
  await fresh(page);
  await openTraining(page);
  await page.keyboard.press('u');
  const row = page.getByRole('list', { name: 'Seus inputs' }).getByRole('listitem').first();
  await expect(row).toHaveClass(/\blog__row--new\b/);
  const cap = row.locator('.cap').first();
  expect(await css(cap, 'animation-name')).toBe('press');
  expect(parseFloat(await css(cap, 'animation-duration'))).toBeLessThanOrEqual(0.15);
  await page.emulateMedia({ reducedMotion: 'reduce' });
  expect(await css(cap, 'animation-name')).toBe('none');
});

test('clique devagar na borda de cima do botão não se perde', async ({ page }) => {
  await fresh(page);
  await openTraining(page);
  const pause = page.getByRole('button', { name: 'Pausar leitura' });
  const box = (await pause.boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + 1);
  await page.mouse.down();
  await page.waitForTimeout(150);
  await page.mouse.up();
  await expect(pause).toHaveAttribute('aria-pressed', 'true');
});

test('o P grande do início tem a mesma base das setas', async ({ page }) => {
  await page.goto('/');
  expect(await css(page.locator('.input--large .cap--btn').first(), 'box-shadow')).toContain('0px 7px 0px');
});

test('com movimento reduzido o botão ainda mostra que foi apertado', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await fresh(page);
  await nav(page, 'Combos');
  const b = page.getByRole('button', { name: 'Treinar', exact: true }).first();
  await b.hover();
  const before = await plate(b, 'background-color');
  await page.mouse.down();
  const held = await plate(b, 'background-color');
  await page.mouse.up();
  expect(held).not.toBe(before);
});

test('treinar é claro e diferente do marcar', async ({ page }) => {
  await fresh(page);
  await nav(page, 'Combos');
  const go = page.getByRole('button', { name: 'Treinar', exact: true }).first();
  await expect(go).toHaveClass(/\bbtn--go\b/);
  expect(await plate(go, 'background-color')).not.toBe(await plate(page.getByRole('button', { name: 'Marcar como aprendido' }).first(), 'background-color'));
});

test('o principal brilha', async ({ page }) => {
  await fresh(page);
  await nav(page, 'Personagens');
  await page.getByRole('button', { name: /^Ryu/ }).click();
  await nav(page, 'Início');
  // a última camada é o brilho: no principal ela tem desfoque; nos outros botões é uma sombra vazia
  const blur = (shadow: string) => parseFloat(shadow.split(/,(?![^(]*\))/).at(-1)!.replace(/rgba?\([^)]*\)/, '').trim().split(/\s+/)[2]);
  await page.mouse.move(0, 0);
  expect(blur(await plate(page.getByRole('button', { name: 'Continuar com Ryu' }), 'box-shadow'))).toBeGreaterThan(0);
  await nav(page, 'Combos');
  await page.mouse.move(0, 0);
  expect(blur(await plate(page.getByRole('button', { name: 'Treinar', exact: true }).first(), 'box-shadow'))).toBe(0);
});

test('teclas maiores', async ({ page }) => {
  await fresh(page);
  await nav(page, 'Combos');
  await page.getByLabel('Personagem').selectOption({ label: 'Ryu' });
  for (const sel of ['.cap--btn', '.cap--dir']) {
    expect((await page.locator(sel).first().boundingBox())!.height).toBeGreaterThanOrEqual(38);
  }
});

test('laço do início sem filter', async ({ page }) => {
  await page.goto('/');
  const text = await page.evaluate(() => {
    for (const sheet of [...document.styleSheets]) {
      for (const rule of [...sheet.cssRules]) if (rule instanceof CSSKeyframesRule && rule.name === 'light') return rule.cssText;
    }
    return '';
  });
  expect(text).toContain('light');
  expect(text).not.toContain('filter');
});

test('aperto que começa logo acima do botão, na área de clique, não se perde', async ({ page }) => {
  await fresh(page);
  await openTraining(page);
  const pause = page.getByRole('button', { name: 'Pausar leitura' });
  const box = (await pause.boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y - 5);
  await page.mouse.down();
  await page.waitForTimeout(150);
  await page.mouse.up();
  await expect(pause).toHaveAttribute('aria-pressed', 'true');
});

test('cada aperto novo ganha a própria linha no histórico, e mexer a direção não a recria', async ({ page }) => {
  await fresh(page);
  await openTraining(page);
  const first = () => page.getByRole('list', { name: 'Seus inputs' }).getByRole('listitem').first();
  await page.keyboard.press('u');
  await expect(first()).toContainText('LP');
  const lp = await first().elementHandle();
  // direção sem botão: a linha do LP continua a mesma (a animação de aperto não repete)
  await page.keyboard.down('s');
  await page.keyboard.up('s');
  await page.waitForTimeout(50);
  expect(await lp!.evaluate((n) => n.isConnected && n === n.parentElement!.firstElementChild)).toBe(true);
  // aperto novo: linha nova no topo (a animação toca nela), e a do LP deixa de ser a nova
  await page.keyboard.press('i');
  await expect(first()).toContainText('MP');
  expect(await lp!.evaluate((n) => n === n.parentElement!.firstElementChild)).toBe(false);
  expect(await lp!.evaluate((n) => n.classList.contains('log__row--new'))).toBe(false);
  await expect(first()).toHaveClass(/\blog__row--new\b/);
});

test('as chaves do treino mostram o atalho, e a tecla acende quando ligada', async ({ page }) => {
  await fresh(page);
  await openTraining(page);
  const side = page.getByRole('button', { name: 'Estou do lado direito' });
  const pause = page.getByRole('button', { name: 'Pausar leitura' });
  await expect(side.locator('.btn__key')).toHaveText('F2');
  await expect(pause.locator('.btn__key')).toHaveText('F4');
  const key = pause.locator('.btn__key');
  const off = await plate(key, 'background-color');
  await page.keyboard.press('F4');
  await expect(pause).toHaveAttribute('aria-pressed', 'true');
  await expect.poll(() => plate(key, 'background-color')).not.toBe(off);
  // a dica solta embaixo saiu: o atalho já está no botão
  await expect(page.getByText('Atalho para trocar de lado')).toHaveCount(0);
});

test('foco pelo teclado aparece em volta da placa', async ({ page }) => {
  await fresh(page);
  await nav(page, 'Combos');
  const go = page.getByRole('button', { name: 'Treinar', exact: true }).first();
  const rest = await plate(go, 'box-shadow');
  await go.focus();
  await page.keyboard.press('Shift+Tab');
  await page.keyboard.press('Tab');
  await expect(go).toBeFocused();
  await expect.poll(() => plate(go, 'box-shadow')).not.toBe(rest);
  await expect.poll(() => plate(go, 'box-shadow')).toContain('0px 0px 0px 4px');
});

for (const [w, h] of [[720, 560], [1280, 800]]) {
  test(`a placa acesa de Setas/Números cobre o texto com folga e desliza até a opção escolhida (${w}x${h})`, async ({ page }) => {
    await page.setViewportSize({ width: w, height: h });
    await page.goto('/');
    const chave = page.getByRole('complementary').getByRole('group', { name: 'Mostrar comandos em' });
    const acesa = () =>
      chave.locator('.segmented').first().evaluate((c) => {
        const placa = getComputedStyle(c, '::after');
        return new DOMMatrix(placa.transform).e / parseFloat(placa.width);
      });
    for (const [i, nome] of ['Setas', 'Números', 'Botões'].entries()) {
      const botao = chave.getByRole('button', { name: nome, exact: true });
      await botao.click();
      await expect(botao).toHaveAttribute('aria-pressed', 'true');
      await expect.poll(acesa).toBeCloseTo(i, 1);
      expect((await folga(botao))[0].sobra, nome).toBeGreaterThanOrEqual(3);
    }
    // as opções têm a mesma largura: a placa preenche o lugar de qualquer uma
    const larguras = await chave.locator('.segmented').first().getByRole('button').evaluateAll((bs) => bs.map((b) => Math.round(b.getBoundingClientRect().width)));
    expect(new Set(larguras).size).toBe(1);
  });
}
