import { expect, test, type Page } from './fixtures';
import { fimDoGolpe, poke, tocar, toque } from './teclas';

// A luta só grava: nada na tela nem no alto-falante enquanto se joga. O que saiu e o que quebrou vêm depois.

const TAMANHO = { width: 220, height: 36 };

type Janela = { __sons: number; __TAURI__: unknown };

/** Casca imitada (para haver janela compacta) e um contador de tudo o que a página manda tocar. */
const preparar = (page: Page) =>
  page.addInitScript(() => {
    const w = window as unknown as Janela;
    w.__sons = 0;
    const contar = AudioBufferSourceNode.prototype.start;
    AudioBufferSourceNode.prototype.start = function (...args) {
      w.__sons += 1;
      return contar.apply(this, args);
    };
    w.__TAURI__ = {
      core: { invoke: async (cmd: string) => (cmd === 'legacy_storage' ? { progress: null, bindings: null } : null) },
      event: { listen: async () => () => undefined },
    };
  });

const sons = (page: Page) => page.evaluate(() => (window as unknown as Janela).__sons);
const modo = (page: Page) => page.getByRole('group', { name: 'Modo da leitura' });
const revisao = (page: Page) => page.getByRole('region', { name: 'Revisão da luta' });
const momentos = (page: Page) => revisao(page).getByRole('list', { name: 'Momentos da luta' }).getByRole('listitem').filter({ has: page.getByRole('heading') });
const quadro = (page: Page) => page.getByRole('region', { name: 'Combo em treino' });
const encerrar = (page: Page) => quadro(page).getByRole('button', { name: 'Encerrar e revisar' });
const conta = (page: Page) => page.getByTestId('tally');

const treino = async (page: Page, combo = 'Poke com Hadoken', lutador = 'Ryu') => {
  await preparar(page);
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await page.getByLabel('Personagem').selectOption({ label: lutador });
  await page.getByRole('combobox', { name: 'Combo', exact: true }).selectOption({ label: combo });
};
const lutar = async (page: Page) => {
  await treino(page);
  await modo(page).getByRole('button', { name: 'Luta' }).click();
  await expect(quadro(page).getByRole('status')).toHaveText('Gravando a luta.');
};
/** Um erro do lado P2 (sem a diagonal) e um acerto do lado P1. */
const errarEAcertar = async (page: Page) => {
  await poke(page, { certo: false, frente: 'a' });
  await fimDoGolpe(page);
  await page.waitForTimeout(700);
  await poke(page);
};

test('na luta a janela compacta é um selo que só conta momentos: sem acerto, erro, motivo nem som', async ({ page }) => {
  await treino(page);
  // o som ligado no Treino não passa para a luta
  await quadro(page).getByRole('button', { name: 'Som' }).click();
  await poke(page);
  await expect(page.getByTestId('streak')).toContainText('1');
  // no Treino o som toca: o contador funciona, e o zero da luta quer dizer silêncio
  expect(await sons(page)).toBeGreaterThan(0);
  await modo(page).getByRole('button', { name: 'Luta' }).click();
  await expect(quadro(page).getByRole('button', { name: 'Som' })).toHaveCount(0);
  await page.getByRole('button', { name: 'Janela compacta' }).click();
  await page.setViewportSize(TAMANHO);
  await page.mouse.move(-5, -5);

  const hud = page.getByTestId('hud');
  const selo = page.getByTestId('hud-rec');
  await expect(selo).toHaveText('Gravando · 0 momentos');
  const pinta = () => selo.evaluate((el) => [getComputedStyle(el).color, getComputedStyle(el).backgroundColor, el.className].join('|'));
  const antes = await pinta();
  await page.evaluate(() => ((window as unknown as Janela).__sons = 0));

  // tudo o que passar pela janela durante a luta, mesmo por um instante
  await hud.evaluate((el) => {
    const w = window as unknown as { __visto: string[] };
    w.__visto = [];
    new MutationObserver(() => w.__visto.push(el.querySelector('.hud__plate')!.textContent!)).observe(el, { childList: true, subtree: true, characterData: true });
  });
  await errarEAcertar(page);
  await expect(selo).toHaveText('Gravando · 2 momentos');
  await page.waitForTimeout(500);
  const visto = await page.evaluate(() => (window as unknown as { __visto: string[] }).__visto);
  expect(visto.filter((t) => !/^Gravando · \d+ momentos?$/.test(t))).toEqual([]);
  expect(await pinta()).toBe(antes);
  expect(await sons(page)).toBe(0);
  await expect(hud.getByRole('status')).toHaveCount(0);
  await expect(hud.getByRole('alert')).toHaveCount(0);

  // e cabe: o texto inteiro, dentro da janela
  const cabe = await selo.evaluate((el) => el.scrollWidth <= el.clientWidth && el.getBoundingClientRect().height <= innerHeight);
  expect(cabe).toBe(true);
});

test('o quadro também não conta o que saiu, e as teclas de ritmo e lado ficam mudas', async ({ page }) => {
  await lutar(page);
  await errarEAcertar(page);
  await expect(conta(page)).toHaveText('2 momentos');
  await expect(quadro(page).getByRole('status')).toHaveText('Gravando a luta.');
  await expect(quadro(page)).toHaveClass(/board--idle/);
  await expect(quadro(page)).not.toContainText(/Certo|Errado|Faltou|Saiu/);
  await expect(page.getByRole('region', { name: 'Resumo da sessão' })).toHaveCount(0);
  await expect(page.getByRole('region', { name: 'Histórico deste combo' })).toHaveCount(0);
  await page.keyboard.press('F3');
  await expect(page.locator('.toast')).toHaveCount(0);
  expect(await sons(page)).toBe(0);
});

test('o ritmo que estava tocando cala quando a luta começa', async ({ page }) => {
  await treino(page, 'Leves em Dégagé', 'Manon');
  await page.evaluate(() => {
    const w = window as unknown as { __calados: number };
    w.__calados = 0;
    const parar = AudioBufferSourceNode.prototype.stop;
    AudioBufferSourceNode.prototype.stop = function (...args) {
      w.__calados += 1;
      return parar.apply(this, args);
    };
  });
  await page.keyboard.press('F3');
  await expect.poll(() => sons(page)).toBe(3);
  await page.keyboard.press('F6');
  await expect(quadro(page).getByRole('status')).toHaveText('Gravando a luta.');
  expect(await page.evaluate(() => (window as unknown as { __calados: number }).__calados)).toBe(3);
  await expect(quadro(page).locator('.step--lit')).toHaveCount(0);
});

test('encerrar abre a revisão com o que mais quebrou e um cartão por momento', async ({ page }) => {
  await lutar(page);
  await errarEAcertar(page);
  await expect(conta(page)).toHaveText('2 momentos');
  await encerrar(page).click();

  await expect(revisao(page)).toBeFocused();
  await expect(modo(page).getByRole('button', { name: 'Treino' })).toHaveAttribute('aria-pressed', 'true');
  await expect(revisao(page)).toContainText('1 acerto em 2 tentativas.');
  await expect(revisao(page)).toContainText('O passo 2 (236HP) saiu com o movimento errado no único erro.');
  await expect(momentos(page)).toHaveCount(2);
  const [erro, acerto] = [momentos(page).first(), momentos(page).last()];
  await expect(erro).toContainText('P2');
  await expect(erro).toContainText('faltou ↘ no movimento ↓↘→ (no lado P2)');
  await expect(erro.getByRole('list', { name: 'O que você apertou' }).getByRole('listitem')).toHaveCount(2);
  await expect(acerto).toContainText('Sequência fechada com comandos e tempo limpos no lado P1.');
  await expect(acerto.getByRole('button')).toHaveCount(0);

  await revisao(page).getByRole('button', { name: 'Fechar revisão' }).click();
  await expect(revisao(page)).toHaveCount(0);
});

test('o cartão abre o combo da luta no trecho e no lado em que ele quebrou', async ({ page }) => {
  await treino(page, 'Leves em Dégagé', 'Manon');
  await modo(page).getByRole('button', { name: 'Luta' }).click();
  // 2LK > 5LP > 214LK olhando para a esquerda, sem a diagonal do último
  await tocar(page, [
    [0, 's', true], ...toque(20, 'j'), [60, 's', false],
    ...toque(230, 'u'),
    [330, 's', true], [360, 's', false], [380, 'd', true], ...toque(400, 'j'), [450, 'd', false],
  ]);
  await expect(conta(page)).toHaveText('1 momento');
  await encerrar(page).click();
  await expect(momentos(page)).toContainText('Movimento errado no passo 3');
  await expect(quadro(page).locator('.board__side')).toContainText('P1');

  await momentos(page).getByRole('button', { name: 'Treinar só este trecho' }).click();
  await expect(page.getByLabel('Trecho').locator('option:checked')).toHaveText('Passos 2 e 3');
  await expect(quadro(page).locator('.board__side')).toContainText('P2');
  await expect(quadro(page).getByRole('list', { name: 'Passos do combo' }).getByRole('listitem')).toHaveCount(2);

  // o mesmo cartão, com outro lutador aberto: volta para o combo da luta, já no trecho
  await page.getByLabel('Personagem').selectOption({ label: 'Ken' });
  await momentos(page).getByRole('button', { name: 'Treinar só este trecho' }).click();
  await expect(page.getByLabel('Personagem')).toHaveValue('manon');
  await expect(page.getByLabel('Trecho').locator('option:checked')).toHaveText('Passos 2 e 3');

  const antes = await sons(page);
  await momentos(page).getByRole('button', { name: 'Ouvir o ritmo deste passo' }).click();
  await expect.poll(() => sons(page)).toBeGreaterThan(antes);
});

test('de um combo curto, o cartão volta ao combo inteiro, do lado do erro', async ({ page }) => {
  await lutar(page);
  await errarEAcertar(page);
  await expect(conta(page)).toHaveText('2 momentos');
  await encerrar(page).click();
  // enquanto a revisão espera, a pessoa abriu outro lutador
  await page.getByLabel('Personagem').selectOption({ label: 'Ken' });
  await momentos(page).first().getByRole('button', { name: 'Treinar este combo' }).click();
  await expect(page.getByLabel('Personagem')).toHaveValue('ryu');
  await expect(page.getByRole('combobox', { name: 'Combo', exact: true }).locator('option:checked')).toHaveText('Poke com Hadoken');
  await expect(quadro(page).locator('.board__side')).toContainText('P2');
});

test('sem momentos não há revisão, e sair do Treino no meio da luta não perde a gravação', async ({ page }) => {
  await lutar(page);
  await encerrar(page).click();
  await expect(page.locator('.toast')).toContainText('Nada para revisar');
  await expect(revisao(page)).toHaveCount(0);

  await modo(page).getByRole('button', { name: 'Luta' }).click();
  await poke(page);
  await expect(conta(page)).toHaveText('1 momento');
  await page.getByRole('navigation').getByRole('button', { name: 'Início' }).click();
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await expect(momentos(page)).toHaveCount(1);
});

test('durante a gravação o combo não troca; descartar libera', async ({ page }) => {
  await lutar(page);
  await poke(page);
  await expect(conta(page)).toHaveText('1 momento');
  await page.keyboard.press('F8');
  await expect(page.getByRole('combobox', { name: 'Combo', exact: true, includeHidden: true }).locator('option:checked')).toHaveText('Poke com Hadoken');
  await expect(page.locator('.training__pick')).toHaveAttribute('inert', '');
  await quadro(page).getByRole('button', { name: 'Descartar a gravação' }).click();
  await expect(conta(page)).toHaveText('0 momentos');
  await expect(page.locator('.training__pick')).not.toHaveAttribute('inert', '');
});

test('F6 na janela compacta encerra a gravação e a revisão espera no tamanho normal', async ({ page }) => {
  await lutar(page);
  await page.getByRole('button', { name: 'Janela compacta' }).click();
  await page.setViewportSize(TAMANHO);
  await poke(page);
  await expect(page.getByTestId('hud-rec')).toHaveText('Gravando · 1 momento');
  await page.keyboard.press('F6');
  await expect(page.getByTestId('hud')).toContainText('Revisão da luta pronta');
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.getByTestId('hud').hover();
  await page.getByRole('button', { name: 'Voltar ao tamanho normal' }).click();
  await expect(momentos(page)).toHaveCount(1);
});

test('a luta vai para o diário só quando a pessoa guarda, e dá para apagar', async ({ page }) => {
  await lutar(page);
  await errarEAcertar(page);
  await expect(conta(page)).toHaveText('2 momentos');
  await encerrar(page).click();
  const diario = page.getByRole('region', { name: 'Diário das lutas' });
  await expect(diario).toHaveCount(0);
  await revisao(page).getByLabel('Rival').selectOption({ label: 'Ken' });
  await revisao(page).getByRole('button', { name: 'Derrota' }).click();
  await revisao(page).getByRole('button', { name: 'Apertei com pressa' }).click();
  await revisao(page).getByRole('button', { name: 'Guardar no diário' }).click();
  await expect(revisao(page)).toContainText('Luta guardada no diário.');
  await expect(diario).toContainText('Derrota · contra Ken');

  await page.reload();
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await expect(diario).toContainText('Ryu: Poke com Hadoken. 1 acerto em 2 tentativas. Quebrou mais no passo 2.');
  await expect(diario).toContainText('Apertei com pressa');
  await diario.getByRole('button', { name: 'Apagar' }).click();
  await diario.getByRole('button', { name: 'Apagar mesmo?' }).click();
  await expect(diario).toHaveCount(0);
  await page.reload();
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await expect(diario).toHaveCount(0);
});
