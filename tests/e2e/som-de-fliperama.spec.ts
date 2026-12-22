import { expect, test, type Page } from './fixtures';

type Win = { __contextos: number; __sons: number[] };

// Conta quantos AudioContext nascem e anota a duração de cada som tocado (o clique é o mais curto, o acorde o mais longo).
test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => {
    const w = window as unknown as Win & { AudioContext: typeof AudioContext };
    w.__contextos = 0;
    w.__sons = [];
    const Original = w.AudioContext;
    w.AudioContext = class extends Original {
      constructor(...a: ConstructorParameters<typeof AudioContext>) {
        super(...a);
        w.__contextos += 1;
      }
    };
    const start = AudioBufferSourceNode.prototype.start;
    AudioBufferSourceNode.prototype.start = function (this: AudioBufferSourceNode, ...a: number[]) {
      w.__sons.push(Math.round((this.buffer?.duration ?? 0) * 100) / 100);
      return start.apply(this, a as []);
    };
  });
});

const [CLIQUE, ACORDE, PULSO] = [0.03, 0.42, 0.24];
const sons = (page: Page) => page.evaluate(() => (window as unknown as Win).__sons);
const contextos = (page: Page) => page.evaluate(() => (window as unknown as Win).__contextos);

const abrir = async (page: Page) => {
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await page.getByLabel('Personagem').selectOption({ label: 'Ryu' });
  await page.getByRole('combobox', { name: 'Combo', exact: true }).selectOption({ label: 'Poke com Hadoken' });
};
const tentar = async (page: Page, soco = 'o') => {
  const k = page.keyboard;
  await k.down('s');
  await k.press('k');
  await page.waitForTimeout(80);
  await k.down('d');
  await k.up('s');
  await k.press(soco);
  await k.up('d');
  await expect(page.getByRole('status')).toContainText(soco === 'o' ? 'Acertou' : 'Errou');
};

test('sem ligar o som, nada toca e nenhum áudio é aberto', async ({ page }) => {
  await abrir(page);
  await tentar(page);
  await page.waitForTimeout(150);
  await tentar(page, 'j');
  await page.getByRole('button', { name: 'Zerar' }).click();
  expect(await sons(page)).toEqual([]);
  expect(await contextos(page)).toBe(0);
});

test('clique no passo certo, acorde ao fechar o combo e pulso grave no erro e ao zerar', async ({ page }) => {
  await abrir(page);
  await page.getByRole('button', { name: 'Som', exact: true }).click();
  expect(await sons(page)).toEqual([CLIQUE]);

  await tentar(page);
  await expect.poll(() => sons(page)).toEqual([CLIQUE, CLIQUE, ACORDE]);

  await page.waitForTimeout(150);
  await tentar(page, 'j');
  await expect.poll(() => sons(page)).toEqual([CLIQUE, CLIQUE, ACORDE, CLIQUE, PULSO]);

  await page.getByRole('button', { name: 'Zerar' }).click();
  await expect.poll(async () => (await sons(page)).at(-1)).toBe(PULSO);
  expect((await sons(page)).length).toBe(6);
});

test('é sempre o mesmo áudio, mesmo saindo e voltando ao Treino, e desligar cala tudo', async ({ page }) => {
  await abrir(page);
  await page.getByRole('button', { name: 'Som', exact: true }).click();
  await tentar(page);
  const nav = page.getByRole('navigation');
  await nav.getByRole('button', { name: 'Início', exact: true }).click();
  await nav.getByRole('button', { name: 'Treino', exact: true }).click();
  await page.getByRole('button', { name: 'Som', exact: true }).click();
  await tentar(page);
  expect(await contextos(page)).toBe(1);

  await page.getByRole('button', { name: 'Som', exact: true }).click();
  const antes = (await sons(page)).length;
  await page.waitForTimeout(150);
  await tentar(page);
  expect((await sons(page)).length).toBe(antes);
});
