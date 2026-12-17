// Teste do app desktop de verdade (casca Tauri + interface), por WebDriver contra o tauri-driver.
// Uso: cargo build -p sf6-guia --release --features tauri/custom-protocol
//      xvfb-run -a node tests/desktop/desktop.mjs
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
const pressed = (text) =>
  run('return [...document.querySelectorAll("button")].find((b) => b.textContent.trim() === arguments[0])?.getAttribute("aria-pressed")', text);
const rect = () => call('GET', s('/window/rect'));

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

  await test('janela compacta em faixa, e sair volta ao tamanho de antes', async () => {
    const before = await rect();
    await press('Janela compacta');
    await until('cartão 620×340', async () => (await rect()).width === 620);
    await press('Faixa');
    await until('faixa 720×140', async () => {
      const r = await rect();
      return r.width === 720 && r.height === 140;
    });
    await press('Sair');
    await until('tamanho de antes', async () => (await rect()).width === before.width);
    assert.equal((await rect()).height, before.height);
  });

  await test('cliques passam, e Ctrl+Shift+H os devolve', async () => {
    await press('Janela compacta');
    await press('Cliques passam');
    await until('ligado', async () => (await pressed('Cliques passam')) === 'true');
    await sleep(300);
    assert.equal(await run('return document.querySelector(".hud__error")?.textContent ?? null'), null);
    let xdotool = true;
    try {
      execFileSync('xdotool', ['key', '--clearmodifiers', 'ctrl+shift+h']);
    } catch {
      xdotool = false;
    }
    if (xdotool) {
      await until('atalho devolveu', async () => (await pressed('Cliques passam')) === 'false');
    } else {
      console.log('     (sem xdotool: o atalho não foi apertado)');
    }
    await press('Sair');
  });
} finally {
  if (session) await call('DELETE', `/session/${session}`).catch(() => {});
  driver.kill();
}

const failed = results.filter(([r]) => r !== 'ok').length;
console.log(`\n${results.length - failed} ok, ${failed} falharam`);
process.exit(failed ? 1 : 0);
