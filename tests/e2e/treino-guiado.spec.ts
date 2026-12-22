import { expect, test, type Page } from './fixtures';
import { tocar, toque } from './teclas';

const POKE = { label: 'Poke com Hadoken' }; // 2MK > 236HP
const HISTORICO = 'hitconfirm:historico';

const abrir = async (page: Page, combo: { label: string } | string = POKE, aprendidos: string[] = []) => {
  await page.addInitScript((learned) => {
    if (!localStorage.getItem('sf6guia:progress')) {
      localStorage.setItem('sf6guia:progress', JSON.stringify({ learned, notation: 'arrows', level: 'iniciante' }));
    }
  }, aprendidos);
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await page.getByLabel('Personagem').selectOption({ label: 'Ryu' });
  await escolher(page, combo);
};
const escolher = (page: Page, combo: { label: string } | string) =>
  page.getByRole('combobox', { name: 'Combo', exact: true }).selectOption(combo);
const sortear = (page: Page, valor: number) => page.evaluate((v) => void (Math.random = () => v), valor);

const status = (page: Page) => page.getByRole('status').first();
const passos = (page: Page) => page.getByRole('list', { name: 'Passos do combo' }).getByRole('listitem');
const ritmo = (page: Page) => page.getByRole('region', { name: 'Ritmo do combo' });

const golpe = async (page: Page) => {
  await page.keyboard.down('s');
  await page.keyboard.press('k');
  await page.keyboard.up('s');
};
const hadoken = async (page: Page) => {
  const k = page.keyboard;
  await k.down('s');
  await k.down('d');
  await k.up('s');
  await k.press('o');
  await k.up('d');
};
const poke = async (page: Page, espera = 150) => {
  await golpe(page);
  await page.waitForTimeout(espera);
  await hadoken(page);
};

test.describe('ritmo', () => {
  test('mostra quanto esperar, marca os golpes da pessoa e acende o passo ao tocar', async ({ page }) => {
    await abrir(page);
    await expect(passos(page).nth(1)).toContainText('ritmo 17f');
    await expect(ritmo(page).getByRole('list', { name: 'Ritmo' }).getByRole('listitem')).toHaveCount(2);
    await expect(ritmo(page)).toContainText('Tempos dos dados do jogo.');
    await expect(ritmo(page).getByRole('list', { name: 'Você' }).getByRole('listitem')).toHaveCount(0);

    await ritmo(page).getByRole('button', { name: 'Mais devagar' }).click();
    // cada passo fica aceso por um instante: anota a ordem em que acendem
    await page.evaluate(() => {
      const w = window as unknown as { __acesos: number[] };
      w.__acesos = [];
      const lista = [...document.querySelectorAll('.steps .step')];
      new MutationObserver((m) => {
        for (const { target } of m) {
          const i = lista.indexOf(target as Element);
          if ((target as Element).classList.contains('step--lit') && w.__acesos.at(-1) !== i) w.__acesos.push(i);
        }
      }).observe(document.querySelector('.steps')!, { subtree: true, attributeFilter: ['class'] });
    });
    await page.keyboard.press('F3');
    await expect.poll(() => page.evaluate(() => (window as unknown as { __acesos: number[] }).__acesos)).toEqual([0, 1]);
    await expect(page.locator('.step--lit')).toHaveCount(0);

    await poke(page);
    await expect(status(page)).toContainText('Acertou');
    await expect(ritmo(page).getByRole('list', { name: 'Você' }).getByRole('listitem')).toHaveCount(2);
  });

  test('os cliques são marcados no relógio do som, na distância certa', async ({ page }) => {
    await page.addInitScript(() => {
      const w = window as unknown as { __cliques: number[] };
      w.__cliques = [];
      const start = AudioBufferSourceNode.prototype.start;
      AudioBufferSourceNode.prototype.start = function (this: AudioBufferSourceNode, ...a: [number?]) {
        w.__cliques.push((a[0] ?? 0) - this.context.currentTime);
        return start.apply(this, a);
      };
    });
    await abrir(page);
    const distancia = async () => {
      await page.evaluate(() => void ((window as unknown as { __cliques: number[] }).__cliques = []));
      await ritmo(page).getByRole('button', { name: 'Ouvir o ritmo' }).click();
      const c = await page.evaluate(() => (window as unknown as { __cliques: number[] }).__cliques);
      expect(c).toHaveLength(2);
      return c[1] - c[0];
    };
    expect(await distancia()).toBeCloseTo(17 / 60, 1);
    await ritmo(page).getByRole('button', { name: 'Mais devagar' }).click();
    expect(await distancia()).toBeCloseTo(34 / 60, 1);
  });

  test('movimento avulso não tem ritmo', async ({ page }) => {
    await abrir(page);
    await page.getByRole('button', { name: 'Movimentos' }).click();
    await expect(ritmo(page)).toHaveCount(0);
  });
});

test.describe('trecho', () => {
  const LONGO = 'ryu-punicao-maxima-no-canto';

  test('treina só os passos escolhidos, com os números do combo e sem mexer no histórico', async ({ page }) => {
    await abrir(page, LONGO);
    const total = await passos(page).count();
    await page.getByLabel('Trecho').selectOption({ label: 'Passos 10 e 11' });
    await expect(passos(page)).toHaveCount(2);
    await expect(status(page)).toHaveText('Faça só os passos 10 e 11.');
    await expect(ritmo(page).getByRole('list', { name: 'Ritmo' })).toContainText('10');

    await golpe(page); // errado de propósito: nada começa pelo 2MK
    await page.keyboard.press('F9');
    expect(await page.evaluate((k) => localStorage.getItem(k), HISTORICO)).toBeNull();

    await page.getByLabel('Trecho').selectOption({ label: 'Combo inteiro' });
    await expect(passos(page)).toHaveCount(total);
  });

  test('o gargalo oferece treinar só o trecho dele', async ({ page }) => {
    await abrir(page, 'ryu-punicao-media'); // 5MP, 2MP > 623HP
    for (let i = 0; i < 3; i++) {
      await page.keyboard.press('i');
      await page.waitForTimeout(200);
      await page.keyboard.press('l');
      await expect(page.locator('.board__stats')).toHaveText(`0/${i + 1} (0%)`);
      await page.waitForTimeout(100);
    }
    await page.getByRole('button', { name: 'Treinar só este trecho' }).click();
    await expect(status(page)).toHaveText('Faça só os passos 1 e 2.');
    await expect(passos(page)).toHaveCount(2);
    await expect(page.getByTestId('streak')).toHaveText('0');
  });

  test('trocar de combo volta ao combo inteiro', async ({ page }) => {
    await abrir(page, LONGO);
    await page.getByLabel('Trecho').selectOption({ label: 'Passos 10 e 11' });
    await escolher(page, POKE);
    await expect(passos(page)).toHaveCount(2);
    await expect(status(page)).toHaveText('Faça o combo.');
    // de dois golpes, não há trecho menor
    await expect(page.getByLabel('Trecho')).toHaveCount(0);
    await escolher(page, LONGO);
    await expect(page.getByLabel('Trecho')).toHaveValue('');
  });
});

test.describe('combos misturados', () => {
  const DOIS = ['ryu-poke-com-hadoken', 'ryu-punicao-maxima-no-canto'];

  test('com menos de dois combos sabidos, explica e não liga', async ({ page }) => {
    await abrir(page, POKE, DOIS.slice(0, 1));
    const botao = page.getByRole('button', { name: 'Misturar os que já sei' });
    await botao.click();
    await expect(page.getByText(/Marque pelo menos 2 combos/)).toBeVisible();
    await expect(botao).toHaveAttribute('aria-pressed', 'false');
  });

  test('troca depois do acerto e a sequência continua', async ({ page }) => {
    await abrir(page, POKE, DOIS);
    await page.getByRole('button', { name: 'Misturar os que já sei' }).click();
    await poke(page);
    await expect(page.getByTestId('streak')).toHaveText('1');
    await expect(status(page)).toHaveText('Acertou! Agora: Punição máxima no canto');
    await expect(page.getByTestId('streak')).toHaveText('1');
    // F8 sorteia outro, e o sorteio nunca repete
    await page.keyboard.press('F8');
    await expect(status(page)).toHaveText('Agora: Poke com Hadoken');
  });
});

test.describe('confirmação', () => {
  const comecar = async (page: Page, sorteio: number) => {
    await abrir(page);
    await sortear(page, sorteio);
    await page.getByRole('button', { name: 'Confirmação' }).click();
    await escolher(page, POKE);
  };
  const placar = (page: Page) => page.getByTestId('score').getByRole('definition');

  test('acertou: terminar conta e mede a reação', async ({ page }) => {
    await comecar(page, 0.1);
    await expect(page.getByText(/há cerca de \d+f para decidir\. É pouco para reagir/)).toBeVisible();
    // o sinal vem em 8 frames, e o 2MK aceita cancelar até 21
    const feito = tocar(page, [
      [0, 's', true],
      ...toque(20, 'k'),
      [280, 'd', true],
      [295, 's', false],
      ...toque(315, 'o'),
      [350, 'd', false],
    ]);
    await expect(page.getByTestId('call')).toContainText('Acertou');
    await feito;
    await expect(status(page)).toHaveText(/^Confirmou! Reação de \d+f$/);
    await expect(placar(page).nth(0)).toHaveText('1 de 1');
    await expect(placar(page).nth(2)).toHaveText(/^\d+f$/);
    expect(await page.evaluate((k) => localStorage.getItem(k), HISTORICO)).toBeNull();
  });

  test('defendeu: segurar é o certo, soltar é o erro', async ({ page }) => {
    await comecar(page, 0.9);
    await golpe(page);
    await expect(page.getByTestId('call')).toContainText('Defendeu');
    await expect(status(page)).toHaveText('Segurou bem: estava defendido');
    await expect(passos(page).nth(1)).toHaveAttribute('data-status', 'ok');
    await expect(placar(page).nth(1)).toHaveText('1 de 1');
    await expect(page.getByTestId('streak')).toHaveText('1');

    await page.waitForTimeout(200);
    await golpe(page);
    await expect(status(page)).toHaveText('Defendeu: segure!');
    await page.waitForTimeout(130);
    await hadoken(page);
    await expect(status(page)).toHaveText('Soltou na defesa: era para segurar');
    await expect(passos(page).nth(1)).toHaveAttribute('data-status', 'fail');
    await expect(placar(page).nth(1)).toHaveText('1 de 2');
    await expect(page.getByTestId('streak')).toHaveText('0');
  });

  test('só entram combos com um cancelamento para decidir', async ({ page }) => {
    await abrir(page);
    const opcoes = page.getByRole('combobox', { name: 'Combo', exact: true }).getByRole('option');
    const todos = await opcoes.count();
    await page.getByRole('button', { name: 'Confirmação' }).click();
    await expect.poll(() => opcoes.count()).toBeLessThan(todos);
    expect(await opcoes.count()).toBeGreaterThan(0);
  });
});

test.describe('direção no Drive Rush que corta um golpe', () => {
  // 5HP > DRC, ...
  const rush = async (page: Page, direcao: string) => {
    const k = page.keyboard;
    await k.press('o');
    await k.down(direcao);
    await page.waitForTimeout(150);
    await k.down('i');
    await k.down('k');
    await k.up('i');
    await k.up('k');
    await page.waitForTimeout(60);
    await k.up(direcao);
  };

  test('com trás segurado não sai, e o app diz por quê', async ({ page }) => {
    await abrir(page, 'ryu-nivel-3-no-canto');
    await rush(page, 'a');
    await expect(passos(page).nth(1)).toHaveAttribute('data-status', 'fail');
    await expect(passos(page).nth(1)).toContainText('Trás segurado: o Drive Rush não sai.');
  });

  test('com baixo segurado vale, com um aviso', async ({ page }) => {
    await abrir(page, 'ryu-nivel-3-no-canto');
    await rush(page, 's');
    await expect(passos(page).nth(1)).toHaveAttribute('data-status', 'ok');
    await expect(passos(page).nth(1)).toContainText('Baixo segurado: no jogo pode não sair');
  });
});
