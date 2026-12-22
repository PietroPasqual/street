import { expect, test, type Page } from './fixtures';
import { tocar, toque } from './teclas';

const CHAVE = 'hitconfirm:historico';
/** O mesmo dia que o app conta: dias desde 1970 no fuso do computador. */
const hoje = () => Math.floor((Date.now() - new Date().getTimezoneOffset() * 60_000) / 86_400_000);

/** 6HP, 3MP > PP: o 3MP espera o 6HP acabar; o Lariat cancela o 3MP. */
const COMBO = 'zangief-headbutt-em-lariat';

/** Semeia o histórico antes de o app abrir. */
const semear = async (page: Page, combos: unknown) => {
  await page.goto('/');
  await page.evaluate(([k, v]) => localStorage.setItem(k, v), [CHAVE, JSON.stringify({ combos })]);
  await page.goto('/');
};

const abrirTreino = async (page: Page, lutador: string, combo: string) => {
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await page.getByLabel('Personagem').selectOption({ label: lutador });
  await page.getByRole('combobox', { name: 'Combo', exact: true }).selectOption({ label: combo });
};

const passos = (page: Page) => page.getByRole('list', { name: 'Passos do combo' }).getByRole('listitem');
const historico = (page: Page) => page.getByRole('region', { name: 'Histórico deste combo' });
const salvo = (page: Page) => page.evaluate((k) => JSON.parse(localStorage.getItem(k) ?? 'null'), CHAVE);

/** O 6HP acaba em 46 frames e o rival fica preso até 54: o 3MP pega de 42 a 47. */
const CERTO = 740;

/** Faz o combo com `espera` ms entre os dois primeiros golpes; sem `lariat`, para no segundo. */
const headbutt = (page: Page, espera: number, lariat = true) =>
  tocar(page, [
    [0, 'd', true],
    ...toque(20, 'o'),
    [60, 's', true],
    ...toque(20 + espera, 'i'),
    [60 + espera, 's', false],
    [65 + espera, 'd', false],
    ...(lariat ? [...toque(260 + espera, 'u'), ...toque(262 + espera, 'i')].sort((a, b) => a[0] - b[0]) : []),
  ]);

const confirmado = (ms: number) => ({ [COMBO]: { days: [], hits: [], confirmed: [null, ms, 150] } });

test('golpe apertado cedo avisa no passo e na frase, mas o combo continua certo', async ({ page }) => {
  await semear(page, confirmado(900));
  await abrirTreino(page, 'Zangief', 'Headbutt em Lariat');
  await headbutt(page, CERTO);
  await expect(page.getByRole('status').first()).toHaveText(/^Acertou! Passo 2 cedo: \d+f antes do tempo confirmado\.$/);
  await expect(passos(page).nth(1)).toContainText(/Cedo: \d+f antes do tempo confirmado/);
  await expect(passos(page).nth(1)).toContainText('seu tempo 54f');
  await expect(passos(page).nth(1)).toHaveAttribute('data-status', 'ok');
  // cancelamento não tem cedo
  await expect(passos(page).nth(2)).not.toContainText('Cedo');
  await expect(page.getByTestId('streak')).toHaveText('1');
});

test('golpe tarde avisa; no ritmo, nada aparece', async ({ page }) => {
  await semear(page, confirmado(150));
  await abrirTreino(page, 'Zangief', 'Headbutt em Lariat');
  await headbutt(page, 500);
  await expect(page.getByRole('status').first()).toContainText(/^Acertou! Passo 2 tarde/);

  // a referência passa a ser este acerto: repetir no mesmo ritmo não avisa
  await page.keyboard.press('F10');
  await expect(passos(page).nth(1)).not.toContainText('Tarde');
});

test('cedo demais o jogo ignora: o app também, e dá para apertar de novo na hora certa', async ({ page }) => {
  await semear(page, {});
  await abrirTreino(page, 'Zangief', 'Headbutt em Lariat');
  await headbutt(page, 200);
  const status = page.getByRole('status').first();
  await expect(status).toHaveText(/^Errou: Cedo: \d+f antes, o jogo ignora$/);
  await expect(passos(page).nth(1)).toHaveAttribute('data-status', 'fail');

  await tocar(page, [
    [0, 'd', true],
    ...toque(20, 'o'),
    [60, 's', true],
    ...toque(300, 'i'),
    ...toque(20 + CERTO, 'i'),
    [60 + CERTO, 's', false],
    [65 + CERTO, 'd', false],
    [260 + CERTO, 'u', true],
    [262 + CERTO, 'i', true],
    [285 + CERTO, 'u', false],
    [287 + CERTO, 'i', false],
  ]);
  await expect(status).toHaveText('Acertou!');
});

test('se o app reprovou e pegou no jogo, "Pegou no jogo" faz aquele tempo valer', async ({ page }) => {
  await semear(page, {});
  await abrirTreino(page, 'Zangief', 'Headbutt em Lariat');
  await expect(page.getByTestId('ritmo')).toContainText('conferidos com os tempos de cada golpe no jogo');
  await headbutt(page, 1000, false);
  await expect(page.getByRole('status').first()).toHaveText(/^Errou: /);
  await headbutt(page, 860);
  await expect(page.getByRole('status').first()).toHaveText(/^Errou: Tarde: \d+f depois, não pega mais$/);
  await page.keyboard.press('F10');
  await expect(page.locator('.toasts')).toContainText('O passo 2 agora vale nesse tempo.');
  await expect(page.getByTestId('ritmo')).toContainText('1 passo vale pelo tempo que você viu pegar no jogo');
  await headbutt(page, 850);
  await expect(page.getByRole('status').first()).toHaveText('Acertou!');

  // guardar o tempo não conta a mesma tentativa de novo
  await expect(page.locator('.board__stats')).toHaveText('1/3 (33%)');

  await page.getByRole('button', { name: 'Voltar aos tempos do jogo' }).click();
  await expect(page.getByTestId('ritmo')).toContainText('conferidos com os tempos de cada golpe no jogo');
});

test('"Pegou no jogo" pede uma tentativa antes, guarda o tempo do acerto e dá para voltar atrás', async ({ page }) => {
  await semear(page, {});
  await abrirTreino(page, 'Zangief', 'Headbutt em Lariat');
  await page.keyboard.press('F10');
  await expect(page.locator('.toasts')).toContainText('Acerte o combo primeiro');

  await headbutt(page, CERTO);
  await expect(page.getByRole('status').first()).toHaveText('Acertou!');
  await page.getByRole('button', { name: 'Pegou no jogo' }).click();
  await expect(page.locator('.toasts')).toContainText('Tempo guardado');
  await expect(page.getByTestId('ritmo')).toContainText('acerto que você confirmou');
  expect((await salvo(page)).combos[COMBO].confirmed[1]).toBeGreaterThan(690);

  await page.getByRole('button', { name: 'Voltar ao meu costume' }).click();
  await expect(page.getByTestId('ritmo')).toContainText('conferidos com os tempos de cada golpe no jogo');
});

test('combo sem ligação não oferece "Pegou no jogo"', async ({ page }) => {
  await semear(page, {});
  await abrirTreino(page, 'Ryu', 'Poke com Hadoken');
  await expect(historico(page)).toBeVisible();
  await expect(page.getByRole('button', { name: 'Pegou no jogo' })).toHaveCount(0);
  await expect(page.getByTestId('ritmo')).toHaveCount(0);
});

test('o histórico fica salvo, sobrevive ao Zerar e a reabrir o app, e separa a luta', async ({ page }) => {
  await semear(page, {});
  await abrirTreino(page, 'Zangief', 'Headbutt em Lariat');
  await headbutt(page, CERTO);
  await expect(historico(page)).toContainText('Hoje: 1 acerto em 1 tentativa (100%).');
  await page.keyboard.press('F9');
  await expect(historico(page)).toContainText('Hoje: 1 acerto em 1 tentativa');

  await page.keyboard.press('F6');
  await headbutt(page, CERTO);
  await expect(page.getByTestId('tally')).toHaveText('1 momento');
  await page.keyboard.press('F6');
  await expect(historico(page)).toContainText('Na luta: 1 acerto em 1 tentativa.');
  await expect(historico(page)).toContainText('Hoje: 1 acerto em 1 tentativa (100%).');

  await page.goto('/');
  await abrirTreino(page, 'Zangief', 'Headbutt em Lariat');
  await expect(historico(page)).toContainText('Hoje: 1 acerto em 1 tentativa');
  const dias = (await salvo(page)).combos[COMBO].days;
  expect(dias).toEqual([{ day: hoje(), train: { attempts: 1, hits: 1 }, fight: { attempts: 1, hits: 1 }, best: 1 }]);
});

test('mostra um dia por coluna, compara com os anteriores e traz a tabela', async ({ page }) => {
  const dia = (n: number, hits: number, attempts: number) => ({ day: hoje() - n, train: { attempts, hits }, best: 2 });
  await semear(page, { [COMBO]: { days: [dia(9, 2, 10), dia(3, 6, 10), dia(0, 8, 10)], hits: [] } });
  await abrirTreino(page, 'Zangief', 'Headbutt em Lariat');
  await expect(historico(page)).toContainText('Hoje: 8 acertos em 10 tentativas (80%). Nos 2 dias de treino anteriores, 40%.');
  await expect(page.getByRole('list', { name: 'Acerto por dia de treino' }).getByRole('listitem')).toHaveCount(3);
  await historico(page).getByText('Ver dia a dia').click();
  await expect(historico(page).getByRole('row')).toHaveCount(4);
  await expect(historico(page).getByRole('row').nth(1)).toContainText('8/10 (80%)');
});

test('"Para revisar" lista o que ficou parado e abre o Treino no combo', async ({ page }) => {
  const parado = (n: number) => ({ days: [{ day: hoje() - n, train: { attempts: 10, hits: 7 }, best: 3 }] });
  await semear(page, { [COMBO]: parado(9), 'ryu-poke-com-hadoken': parado(2), 'nao-existe': parado(30) });
  const lista = page.getByRole('list', { name: 'Para revisar' }).getByRole('listitem');
  await expect(lista).toHaveCount(1);
  await expect(lista).toContainText('Zangief, parado há 9 dias. 70% de acerto até aqui.');
  await lista.getByRole('button').click();
  await expect(page.getByRole('combobox', { name: 'Combo', exact: true })).toHaveValue(COMBO);
});

test('sem nada parado, o Início não mostra a lista, e um histórico estragado não atrapalha', async ({ page }) => {
  await page.goto('/');
  await page.evaluate((k) => localStorage.setItem(k, '{"combos":{"a":7}'), CHAVE);
  await page.goto('/');
  await expect(page.getByRole('heading', { name: 'Treine o que importa.' })).toBeVisible();
  await expect(page.getByRole('list', { name: 'Para revisar' })).toHaveCount(0);
});

test('na janela compacta o aviso cabe na linha, e o botão confirma o tempo', async ({ page }) => {
  // a janela compacta só existe no app desktop
  await page.addInitScript(() => {
    (window as unknown as { __TAURI__: unknown }).__TAURI__ = {
      core: { invoke: async (cmd: string) => (cmd === 'legacy_storage' ? { progress: null, bindings: null } : null) },
      event: { listen: async () => () => {} },
    };
  });
  await semear(page, confirmado(900));
  await abrirTreino(page, 'Zangief', 'Headbutt em Lariat');
  await page.getByRole('button', { name: 'Janela compacta' }).click();
  await page.setViewportSize({ width: 560, height: 110 });
  const linha = page.getByTestId('hud').getByRole('status');
  await headbutt(page, CERTO);
  await expect(linha).toHaveText(/^Acertou! Passo 2 cedo: \d+f antes do tempo confirmado$/);
  expect(await linha.evaluate((el) => el.scrollWidth <= el.clientWidth)).toBe(true);

  await page.getByTestId('hud').hover();
  await page.getByRole('button', { name: 'Pegou no jogo (F10)' }).click();
  await expect(linha).toHaveText('Tempo guardado');
  // a barra de botões continua inteira dentro da janela
  const barra = await page.getByRole('toolbar', { name: 'Opções da janela compacta' }).boundingBox();
  expect(barra!.x).toBeGreaterThanOrEqual(0);
});
