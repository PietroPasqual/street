// Teste do app desktop de verdade (casca Tauri + interface), por WebDriver contra o tauri-driver.
// Uso: cargo build -p sf6-guia --release --features tauri/custom-protocol
//      xvfb-run -a sh -c 'openbox & node tests/desktop/desktop.mjs'
// (sem um gerenciador de janelas, como o openbox, maximizar e tela cheia não são testados)
// (com o xdotool instalado, o teste também aperta o atalho global Ctrl+Shift+H)
import { execFileSync, spawn } from 'node:child_process';
import { cpSync, existsSync, mkdtempSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import path from 'node:path';
import assert from 'node:assert/strict';

const root = path.resolve(import.meta.dirname, '..', '..');
const app = path.join(root, 'target', 'release', process.platform === 'win32' ? 'sf6-guia.exe' : 'sf6-guia');
assert.ok(existsSync(app), `compile antes: ${app}`);

// Perfil limpo, e na pasta de configuração o localStorage que a versão em Electron deixou
// (gravado por um Electron de verdade: src-tauri/tests/fixtures/electron-localstorage).
const sandbox = mkdtempSync(path.join(tmpdir(), 'sf6guia-desktop-'));
process.env.XDG_DATA_HOME = path.join(sandbox, 'data');
process.env.XDG_CONFIG_HOME = path.join(sandbox, 'config');
cpSync(
  path.join(root, 'src-tauri', 'tests', 'fixtures', 'electron-localstorage'),
  path.join(sandbox, 'config', 'SF6 Guia', 'Local Storage', 'leveldb'),
  { recursive: true },
);

const driverBin = process.env.TAURI_DRIVER ?? path.join(homedir(), '.cargo', 'bin', 'tauri-driver');
const driver = spawn(driverBin, [], { stdio: ['ignore', 'inherit', 'inherit'] });
const base = 'http://127.0.0.1:4444';
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function call(method, url, body) {
  const res = await fetch(base + url, {
    method,
    headers: { 'content-type': 'application/json' },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  const json = await res.json();
  if (!res.ok) throw new Error(`${method} ${url}: ${JSON.stringify(json)}`);
  return json.value;
}

let session;
const s = (u) => `/session/${session}${u}`;
const run = (script, ...args) => call('POST', s('/execute/sync'), { script, args });
// invoke da casca, esperando a resposta
const invoke = (cmd, args) =>
  call('POST', s('/execute/async'), {
    script: 'const done = arguments[arguments.length - 1]; window.__TAURI__.core.invoke(arguments[0], arguments[1]).then(done, (e) => done({ invokeError: String(e) }));',
    args: [cmd, args ?? {}],
  });

async function until(what, fn, ms = 5000) {
  const end = Date.now() + ms;
  let last;
  while (Date.now() < end) {
    try {
      last = await fn();
      if (last) return last;
    } catch (e) {
      last = e;
    }
    await sleep(100);
  }
  throw new Error(`esperou demais: ${what} (último: ${last})`);
}

// Botão pelo texto exato, clicado por script (a janela pode estar sob xvfb, sem foco).
const press = (text) =>
  until(`botão ${text}`, () =>
    run('const b = [...document.querySelectorAll("button")].find((b) => b.textContent.trim() === arguments[0]); b?.click(); return !!b;', text),
  );
// Botão só de desenho, pelo começo do nome acessível.
const named = (name) =>
  until(`botão ${name}`, () =>
    run('const b = document.querySelector(`button[aria-label^="${arguments[0]}"]`); b?.click(); return !!b;', name),
  );
const rect = () => call('GET', s('/window/rect'));

// Os tamanhos da janela compacta (core/src/hud.rs).
const COMPACT = { train: [560, 110], fight: [220, 36] };
// Maximizar e tela cheia são pedidos ao gerenciador de janelas; o Xvfb sozinho não tem um.
const windowManager = (() => {
  if (process.platform === 'win32') return true;
  try {
    return execFileSync('xprop', ['-root', '_NET_SUPPORTING_WM_CHECK']).includes('window id');
  } catch {
    return false;
  }
})();

// Num perfil sem jogo escolhido o app abre no seletor de jogo (e depois pergunta o nível): escolhe SF6 e pula.
async function enter() {
  await until('interface carregada', () => run('return !!document.querySelector("nav button, .game-card, button")'), 15000);
  if (!(await run('return !!document.querySelector("nav button")'))) {
    await run('[...document.querySelectorAll("button")].find((b) => b.textContent.includes("Street Fighter 6"))?.click()');
    await until('menu', async () => {
      await run('[...document.querySelectorAll("button")].find((b) => b.textContent.trim() === "Pular")?.click()');
      return run('return !!document.querySelector("nav button")');
    });
  }
}

const results = [];
async function test(name, fn) {
  try {
    await fn();
    results.push(['ok', name]);
    console.log(`ok   ${name}`);
  } catch (e) {
    results.push(['FALHOU', name]);
    console.log(`FALHOU ${name}\n     ${e.message}`);
  }
}

try {
  await until('tauri-driver', async () => (await fetch(base + '/status')).ok, 10000);
  const created = await call('POST', '/session', {
    capabilities: { alwaysMatch: { browserName: 'wry', 'tauri:options': { application: app } } },
  });
  session = created.sessionId;
  await enter();

  await test('traz o progresso salvo pela versão em Electron', async () => {
    const text = await until('botão continuar', () => run('return document.querySelector(".continue")?.textContent'));
    assert.equal(text.trim(), 'Continuar com E. Honda');
    assert.match(await run('return document.querySelector(".progress__count").textContent'), /^1 de /);
  });

  await test('título e menu', async () => {
    assert.equal(await call('GET', s('/title')), 'Hit Confirm');
    assert.equal(await run('return document.querySelectorAll("nav button").length >= 5'), true);
  });

  await test('a ponte com a casca existe', async () => {
    assert.equal(await run('return typeof window.__TAURI__?.core?.invoke'), 'function');
  });

  await test('janela compacta fica pequena', async () => {
    await invoke('set_compact', { on: true });
    await until('largura < 700', async () => (await run('return window.innerWidth')) < 700);
  });

  await test('recarregar desliga a janela compacta', async () => {
    await call('POST', s('/refresh'), {});
    await until('interface de volta', () => run('return !!document.querySelector("nav button")'), 15000);
    await until('largura >= 700', async () => (await run('return window.innerWidth')) >= 700);
  });

  await test('teclas demais são recusadas', async () => {
    const codes = Array.from({ length: 200 }, (_, i) => `Key${i}`);
    const r = await invoke('keyboard_start', { codes });
    assert.equal(r.ok, false);
  });

  await test('o Treino mostra de onde vem o teclado', async () => {
    await run('[...document.querySelectorAll("nav button")].find((b) => b.textContent.includes("Treino")).click()');
    const text = await until('fonte do teclado', () => run('return document.querySelector(".sources")?.textContent'));
    assert.match(text, /Teclado: /);
    console.log(`     ${text.trim()}`);
  });

  await test('a janela não tem a barra do sistema, e a do app a maximiza, restaura e põe em tela cheia', async () => {
    const janela = () => invoke('window_shape');
    assert.equal(await run('return !!document.querySelector(".titlebar")'), true);
    if ((await janela()).maximized) await named('Restaurar');
    await until('janela solta', async () => !(await janela()).maximized);
    const before = await rect();
    if (!windowManager) return console.log('     (sem gerenciador de janelas: maximizar e tela cheia não foram testados)');
    await named('Maximizar');
    await until('maximizada', async () => (await janela()).maximized && (await rect()).width > before.width);
    await named('Restaurar');
    await until('restaurada', async () => (await rect()).width === before.width);
    await named('Tela cheia');
    await until('tela cheia', async () => (await janela()).fullscreen);
    assert.deepEqual(await run('return [window.innerWidth, window.innerHeight]'), await run('return [screen.width, screen.height]'));
    await named('Sair da tela cheia');
    await until('de volta', async () => !(await janela()).fullscreen && (await rect()).width === before.width);
  });

  await test('janela compacta no Treino e na Luta, e sair volta ao tamanho de antes', async () => {
    const before = await rect();
    const size = (w, h) => async () => {
      const r = await rect();
      return r.width === w && r.height === h;
    };
    await press('Janela compacta');
    await until('Treino', size(...COMPACT.train));
    await run('window.dispatchEvent(new KeyboardEvent("keydown", { code: "F6", key: "F6", bubbles: true }))');
    await until('Luta', size(...COMPACT.fight));
    await named('Voltar ao tamanho normal');
    await until('tamanho de antes', size(before.width, before.height));
  });

  await test('cliques passam, e Ctrl+Shift+H os devolve', async () => {
    const through = 'Cliques passam para o jogo';
    const on = () => run('return document.querySelector(`button[aria-label^="${arguments[0]}"]`)?.getAttribute("aria-pressed")', through);
    await press('Janela compacta');
    await named(through);
    await until('ligado', async () => (await on()) === 'true');
    await sleep(300);
    assert.equal(await run('return document.querySelector(".hud__note--error")?.textContent ?? null'), null);
    let xdotool = true;
    try {
      execFileSync('xdotool', ['key', '--clearmodifiers', 'ctrl+shift+h']);
    } catch {
      xdotool = false;
    }
    if (xdotool) {
      await until('atalho devolveu', async () => (await on()) === 'false');
    } else {
      console.log('     (sem xdotool: o atalho não foi apertado)');
    }
    await named('Voltar ao tamanho normal');
  });
} finally {
  if (session) await call('DELETE', `/session/${session}`).catch(() => {});
  driver.kill();
}

const failed = results.filter(([r]) => r !== 'ok').length;
console.log(`\n${results.length - failed} ok, ${failed} falharam`);
process.exit(failed ? 1 : 0);
