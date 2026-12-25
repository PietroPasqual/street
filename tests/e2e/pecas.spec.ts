import { expect, test as semJogo, type Page } from '@playwright/test';
import { test } from './fixtures';
import { folga } from './placa';

// Toda peça do app é desenhada por ele, por cima do elemento de verdade: nenhum botão, lista, caixa ou dica do sistema.
const tela = (page: Page, nome: string) => page.getByRole('navigation').getByRole('button', { name: nome, exact: true });
const dica = (page: Page) => page.getByRole('tooltip');

for (const jogo of ['sf6', 'tekken8', 'ggst', 'gbvsr', '2xko', 'bbcf']) {
  semJogo(`nenhuma tela mostra controle nem dica do sistema (${jogo})`, async ({ page }) => {
    await page.addInitScript((jogo) => localStorage.setItem('hitconfirm:jogo', jogo), jogo);
    await page.goto('/');
    await expect(page.getByRole('navigation')).toBeVisible();
    const doSistema = () =>
      page.evaluate(() => {
        const controles = [...document.querySelectorAll('button, input, select, textarea')].filter((e) => getComputedStyle(e).appearance === 'auto');
        const marcadores = [...document.querySelectorAll('summary')].filter((e) => getComputedStyle(e).display === 'list-item' && getComputedStyle(e).listStyleType !== 'none');
        return [...controles, ...marcadores, ...document.querySelectorAll('[title]')].map((e) => e.outerHTML.slice(0, 120));
      });
    const telas = await page.getByRole('navigation').getByRole('button').evaluateAll((bs) => bs.map((b) => b.querySelector('.nav__label')!.textContent!));
    for (const nome of telas) {
      await tela(page, nome).click();
      await expect(page.locator('main .page, main .home')).toBeVisible();
      expect(await doSistema(), nome).toEqual([]);
    }
    await tela(page, 'Personagens').click();
    await page.locator('.tile').first().click();
    await expect(page.locator('.detail__banner')).toBeVisible();
    expect(await doSistema(), 'lutador').toEqual([]);
    await page.getByRole('button', { name: 'Backup' }).click();
    expect(await doSistema(), 'backup').toEqual([]);
  });
}

test('a dica aparece quando o ponteiro para na peça e some quando ele sai', async ({ page }) => {
  await page.goto('/');
  await expect(dica(page)).toBeHidden();
  await tela(page, 'Combos').hover();
  await expect(dica(page)).toBeHidden();
  await expect(dica(page)).toHaveText('Atalho: 4');
  // com uma dica já aberta, a da peça ao lado vem na hora
  await tela(page, 'Treino').hover();
  await expect(dica(page)).toHaveText('Atalho: 5', { timeout: 200 });
  await page.mouse.move(700, 5);
  await expect(dica(page)).toBeHidden();
  // quem aperta já sabe o que é
  await tela(page, 'Combos').hover();
  await expect(dica(page)).toBeVisible();
  await page.mouse.down();
  await expect(dica(page)).toBeHidden();
  await page.mouse.up();
});

test('pelo teclado a dica vem com o foco, é lida junto com o nome e Esc a fecha', async ({ page }) => {
  await page.goto('/');
  await tela(page, 'Início').focus();
  await page.keyboard.press('Tab');
  await expect(tela(page, 'Controles')).toBeFocused();
  await expect(dica(page)).toHaveText('Atalho: 2');
  await expect(tela(page, 'Controles')).toHaveAccessibleDescription('Atalho: 2');
  await page.keyboard.press('Escape');
  await expect(dica(page)).toBeHidden();
});

for (const [w, h] of [[720, 560], [1280, 800]]) {
  test(`a dica nunca sai da janela (${w}x${h})`, async ({ page }) => {
    await page.setViewportSize({ width: w, height: h });
    await page.goto('/');
    await tela(page, 'Treino').click();
    const pecas = page.locator('main [data-tip]:not([data-tip=""]):visible');
    for (let i = 0; i < Math.min(await pecas.count(), 14); i++) {
      await pecas.nth(i).hover({ force: true });
      await expect(dica(page)).toBeVisible();
      const b = (await dica(page).boundingBox())!;
      expect(b.x).toBeGreaterThanOrEqual(0);
      expect(b.y).toBeGreaterThanOrEqual(0);
      expect(b.x + b.width).toBeLessThanOrEqual(w);
      expect(b.y + b.height).toBeLessThanOrEqual(h);
    }
  });
}

test('a lista aberta é do app: cabe na janela, não tapa o próprio campo e obedece ao teclado', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto('/');
  await tela(page, 'Combos').click();
  for (const nome of ['Personagem', 'Situação']) {
    const campo = page.getByRole('combobox', { name: nome, exact: true });
    await campo.click();
    const opcoes = campo.locator('option');
    await expect(opcoes.first()).toBeVisible();
    const [a, b, c] = [await campo.boundingBox(), await opcoes.first().boundingBox(), await opcoes.nth(1).boundingBox()].map((x) => x!);
    expect(b.y).toBeGreaterThanOrEqual(a.y + a.height);
    for (const r of [b, c]) {
      expect(r.x).toBeGreaterThanOrEqual(0);
      expect(r.x + r.width).toBeLessThanOrEqual(1280);
    }
    const [escolhida, outra] = await opcoes.evaluateAll((os) => os.slice(0, 2).map((o) => getComputedStyle(o, '::before').backgroundColor));
    expect(escolhida).not.toBe(outra);
    await page.keyboard.press('Escape');
    await expect(opcoes.first()).toBeHidden();
  }
  const situacao = page.getByRole('combobox', { name: 'Situação', exact: true });
  const antes = await situacao.inputValue();
  await situacao.focus();
  await page.keyboard.press('Enter');
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Enter');
  await expect(situacao).not.toHaveValue(antes);
});

test('o número sobe e desce pelos botões e pelas setas, sem passar dos limites', async ({ page }) => {
  await page.goto('/');
  await tela(page, 'Frames').click();
  await page.getByRole('tab', { name: 'O que pune' }).click();
  const campo = page.getByLabel('Ou quanto ele ficou negativo');
  await campo.fill('4');
  await page.getByRole('button', { name: 'Um a mais' }).click();
  await expect(campo).toHaveValue('5');
  await page.getByRole('button', { name: 'Um a menos' }).click();
  await page.getByRole('button', { name: 'Um a menos' }).click();
  await expect(campo).toHaveValue('3');
  await campo.press('ArrowUp');
  await expect(campo).toHaveValue('4');
  await campo.fill('0');
  await campo.press('ArrowDown');
  await expect(campo).toHaveValue('0');
  await campo.fill('150');
  await page.getByRole('button', { name: 'Um a mais' }).click();
  await expect(campo).toHaveValue('150');
  // vazio, os botões partem do número do golpe escolhido na lista
  await campo.fill('');
  const daLista = Number(await campo.getAttribute('placeholder'));
  await campo.press('ArrowUp');
  await expect(campo).toHaveValue(String(daLista + 1));
});

test('o campo de comando sugere os golpes do lutador, e escolher é opcional', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByRole('navigation')).toBeVisible();
  await page.keyboard.press('Control+k');
  await page.getByRole('combobox', { name: 'Buscar em tudo' }).fill('fichas de matchup');
  await page.getByRole('option', { name: 'Fichas de matchup' }).first().click();
  await page.getByLabel('Você joga de').selectOption('ryu');
  await page.getByRole('combobox', { name: 'Contra', exact: true }).selectOption('ken');
  const campo = page.getByRole('combobox', { name: 'Sua resposta' });
  const opcoes = page.getByRole('listbox', { name: 'Golpes' }).getByRole('option');
  await campo.click();
  await campo.pressSequentially('shoryuken');
  await expect(campo).toHaveAttribute('aria-expanded', 'true');
  await expect(opcoes.first()).toContainText('Shoryuken');
  await page.keyboard.press('ArrowDown');
  await expect(opcoes.first()).toHaveAttribute('aria-selected', 'true');
  await expect(campo).toHaveAttribute('aria-activedescendant', (await opcoes.first().getAttribute('id'))!);
  await page.keyboard.press('Enter');
  await expect(campo).toHaveValue(/^623/);
  await expect(campo).toHaveAttribute('aria-expanded', 'false');
  await expect(page.locator('.sheet__answers li')).toHaveCount(0);

  // clicar também vale, Esc fecha a lista sem fechar mais nada, e o que está escrito fica
  await campo.fill('hadoken');
  await opcoes.first().click();
  await expect(campo).toHaveValue(/^236/);
  await campo.fill('2');
  await expect(opcoes.first()).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(opcoes.first()).toBeHidden();
  await expect(campo).toHaveValue('2');
  await campo.fill('5HP');
  await page.getByLabel('Quando (se quiser)').click();
  await expect(campo).toHaveValue('5HP');
});

test('a janela de diálogo prende o app atrás dela e devolve o foco a quem a abriu', async ({ page }) => {
  await page.goto('/');
  const abre = page.getByRole('button', { name: 'Backup' });
  const janela = page.getByRole('dialog', { name: 'Backup' });
  await abre.click();
  await expect(janela).toBeVisible();
  for (let i = 0; i < 6; i++) {
    await page.keyboard.press('Tab');
    expect(await page.evaluate(() => document.activeElement?.closest('.shell') ?? null)).toBeNull();
  }
  await page.keyboard.press('Escape');
  await expect(janela).toHaveCount(0);
  await expect(abre).toBeFocused();
  await abre.click();
  await page.locator('.veil').click({ position: { x: 5, y: 5 } });
  await expect(janela).toHaveCount(0);
});

for (const jogo of ['sf6', 'tekken8', 'ggst', 'gbvsr', '2xko', 'bbcf']) {
  semJogo(`nenhum nome é cortado na lista de lutadores nem no exemplo de um campo (${jogo})`, async ({ page }) => {
    await page.addInitScript((jogo) => localStorage.setItem('hitconfirm:jogo', jogo), jogo);
    for (const [width, height] of [[720, 560], [1280, 800], [1920, 1040]]) {
      await page.setViewportSize({ width, height });
      await page.goto('/');
      await tela(page, 'Combos').click();
      const lutadores = page.getByRole('combobox', { name: 'Personagem', exact: true });
      await lutadores.click();
      await expect(lutadores.locator('option').first()).toBeVisible();
      const cortados = await lutadores.locator('option').evaluateAll((os) => os.filter((o) => o.scrollWidth > o.clientWidth).map((o) => o.textContent));
      expect(cortados, `${width}x${height}`).toEqual([]);
      await page.keyboard.press('Escape');
      for (const nome of ['Combos', 'Personagens']) {
        await tela(page, nome).click();
        const exemplos = page.locator('main input[placeholder]:visible');
        await expect(exemplos.first()).toBeVisible();
        const semLugar = await exemplos.evaluateAll((campos: HTMLInputElement[]) =>
          campos
            .filter((c) => {
              const s = getComputedStyle(c);
              const letra = document.createElement('canvas').getContext('2d')!;
              letra.font = `${s.fontWeight} ${s.fontSize} ${s.fontFamily}`;
              return letra.measureText(c.placeholder).width > c.clientWidth - parseFloat(s.paddingLeft) - parseFloat(s.paddingRight);
            })
            .map((c) => c.placeholder),
        );
        expect(semLugar, `${nome} (${width}x${height})`).toEqual([]);
      }
    }
  });

  semJogo(`toda opção cabe no campo fechado, antes da seta (${jogo})`, async ({ page }) => {
    await page.addInitScript((jogo) => localStorage.setItem('hitconfirm:jogo', jogo), jogo);
    await page.goto('/');
    const larguras = [720, 901, 1280, 1536, 1920];
    const cabem = async (onde: string) => {
      for (const width of larguras) {
        await page.setViewportSize({ width, height: 800 });
        const cortadas = await page.locator('main select:visible').evaluateAll((listas: HTMLSelectElement[]) =>
          listas.flatMap((l) => {
            const s = getComputedStyle(l);
            if (s.whiteSpace !== 'nowrap') return [];
            const letra = document.createElement('canvas').getContext('2d')!;
            letra.font = `${s.fontWeight} ${s.fontSize} ${s.fontFamily}`;
            const seta = 2.3 * parseFloat(getComputedStyle(document.documentElement).fontSize);
            const lugar = l.clientWidth - parseFloat(s.paddingLeft) - seta;
            return [...l.options].map((o) => o.textContent!.trim()).filter((nome) => letra.measureText(nome).width > lugar);
          }),
        );
        expect(cortadas, `${onde} em ${width}px`).toEqual([]);
      }
    };
    await tela(page, 'Combos').click();
    await cabem('Combos');
    await tela(page, 'Treino').click();
    await cabem('Treino');
    const lutador = page.getByRole('combobox', { name: 'Personagem', exact: true });
    for (const id of await lutador.locator('option').evaluateAll((os: HTMLOptionElement[]) => os.map((o) => o.value))) {
      await lutador.selectOption(id);
      const maior = await page.locator('.training__combo select').evaluate((l: HTMLSelectElement) => {
        const letra = document.createElement('canvas').getContext('2d')!;
        letra.font = getComputedStyle(l).font;
        return Math.max(...[...l.options].map((o) => letra.measureText(o.textContent!.trim()).width));
      });
      expect(maior, `nome de combo comprido demais em ${id}`).toBeLessThan(280);
    }
    const menor: number[] = [];
    for (const width of larguras) {
      await page.setViewportSize({ width, height: 800 });
      menor.push(await page.locator('.training__combo select').evaluate((l) => l.clientWidth - 49));
    }
    expect(Math.min(...menor), 'lugar do nome no campo Combo').toBeGreaterThanOrEqual(jogo === 'tekken8' ? 235 : 280);
    if (jogo === 'sf6') {
      await tela(page, 'Frames').click();
      for (const aba of ['O que pune', 'Okizeme']) {
        await page.getByRole('main').getByText(aba, { exact: true }).first().click();
        await cabem(aba);
        // o golpe mais comprido quebra em duas linhas, sem sair do campo
        const golpe = page.locator('.lab__chosen select');
        const maior = await golpe.evaluate((l: HTMLSelectElement) => [...l.options].sort((a, b) => b.textContent!.length - a.textContent!.length)[0].value);
        await golpe.selectOption(maior);
        for (const width of larguras) {
          await page.setViewportSize({ width, height: 800 });
          expect(await golpe.evaluate((l) => [l.scrollWidth <= l.clientWidth, l.scrollHeight <= l.clientHeight]), `${aba} em ${width}px`).toEqual([true, true]);
        }
      }
    }
  });

  semJogo(`o texto fica dentro da placa inclinada de cada peça (${jogo})`, async ({ page }) => {
    await page.addInitScript((jogo) => localStorage.setItem('hitconfirm:jogo', jogo), jogo);
    for (const [width, height] of [[720, 560], [1280, 800]]) {
      await page.setViewportSize({ width, height });
      await page.goto('/');
      for (const nome of ['Combos', 'Controles', 'Treino']) {
        await tela(page, nome).click();
        await expect(page.locator('main .page')).toBeVisible();
        for (const { texto, sobra } of await folga(page.locator('.btn:visible, .segmented > button:visible, kbd:visible'))) {
          expect(sobra, `${texto} em ${nome} (${width}x${height})`).toBeGreaterThanOrEqual(3);
        }
      }
    }
  });
}
