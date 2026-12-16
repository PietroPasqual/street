// Processo principal do SF6 Guia: abre uma janela que carrega a interface já compilada (dist/).
const { app, BrowserWindow, ipcMain, shell } = require('electron');
const path = require('node:path');

let mainWindow = null;
let normalBounds = null;

// ---------- leitura global do teclado (só durante o Treino, só teclas calibradas) ----------

const keyboard = { hook: null, toDomCode: null, allowed: new Set(), held: new Set(), running: false };

function loadHook() {
  if (keyboard.hook) return;
  const { uIOhook } = require('uiohook-napi');
  keyboard.toDomCode = require('./keymap.cjs').toDomCode;
  const forward = (down) => (event) => {
    const code = keyboard.toDomCode(event.keycode);
    if (!code || !keyboard.allowed.has(code)) return;
    if (down === keyboard.held.has(code)) return; // ignora repetição automática
    if (down) keyboard.held.add(code);
    else keyboard.held.delete(code);
    // hora do evento no relógio comum (ms desde 1970): a interface converte para o seu performance.now()
    const at = performance.timeOrigin + performance.now();
    if (mainWindow && !mainWindow.isDestroyed()) mainWindow.webContents.send('keyboard:key', code, down, at);
  };
  uIOhook.on('keydown', forward(true));
  uIOhook.on('keyup', forward(false));
  keyboard.hook = uIOhook;
}

function stopKeyboard() {
  keyboard.allowed = new Set();
  keyboard.held.clear();
  if (keyboard.hook && keyboard.running) {
    try {
      keyboard.hook.stop();
    } catch {
      // já parado
    }
  }
  keyboard.running = false;
}

const MAX_CODES = 48;

const fromOurWindow = (event) => mainWindow && event.sender === mainWindow.webContents;

ipcMain.handle('keyboard:start', (event, codes) => {
  if (!fromOurWindow(event)) return { ok: false, error: 'origem desconhecida' };
  // só nomes de tecla (KeyA, Digit1, F2...) e poucos: a calibração nunca passa de algumas dezenas
  if (!Array.isArray(codes) || codes.length > MAX_CODES || !codes.every((c) => typeof c === 'string' && /^[A-Za-z0-9]{1,31}$/.test(c))) {
    return { ok: false, error: 'teclas inválidas' };
  }
  try {
    loadHook();
    keyboard.allowed = new Set(codes);
    if (!keyboard.running) {
      keyboard.hook.start();
      keyboard.running = true;
    }
    return { ok: true };
  } catch (err) {
    stopKeyboard();
    return { ok: false, error: String(err && err.message ? err.message : err) };
  }
});

ipcMain.handle('keyboard:stop', (event) => {
  if (fromOurWindow(event)) stopKeyboard();
});

function setCompact(win, on) {
  if (!win || win.isDestroyed()) return;
  if (on) {
    if (!normalBounds) normalBounds = win.getBounds();
    win.setMinimumSize(360, 220);
    win.setSize(620, 340);
    win.setAlwaysOnTop(true, 'screen-saver');
  } else {
    win.setAlwaysOnTop(false);
    win.setMinimumSize(720, 560);
    if (normalBounds) win.setBounds(normalBounds);
    normalBounds = null;
  }
}

// O Treino precisa ler o controle com o jogo em foco: só ele desliga a desaceleração de segundo plano.
ipcMain.handle('window:background', (event, on) => {
  if (fromOurWindow(event)) mainWindow.webContents.setBackgroundThrottling(!on);
});

ipcMain.handle('window:compact', (event, on) => {
  if (fromOurWindow(event)) setCompact(mainWindow, Boolean(on));
});

function createWindow() {
  const win = new BrowserWindow({
    width: 1280,
    height: 800,
    minWidth: 720,
    minHeight: 560,
    title: 'SF6 Guia',
    backgroundColor: '#16132a',
    autoHideMenuBar: true,
    show: false,
    webPreferences: {
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: true,
      preload: path.join(__dirname, 'preload.cjs'),
      // desacelera em segundo plano como um navegador; só a tela Treino pede para ficar acordada (window:background)
      backgroundThrottling: true,
    },
  });

  // Links externos abrem no navegador do sistema; o app nunca navega para fora.
  win.webContents.setWindowOpenHandler(({ url }) => {
    if (/^https?:\/\//.test(url)) shell.openExternal(url);
    return { action: 'deny' };
  });
  win.webContents.on('will-navigate', (event) => event.preventDefault());

  // Recarregar (Ctrl+R) ou a página cair não roda as limpezas da interface: desliga tudo aqui.
  const reset = () => {
    stopKeyboard();
    setCompact(win, false);
    win.webContents.setBackgroundThrottling(true);
  };
  win.webContents.on('did-start-loading', reset);
  win.webContents.on('render-process-gone', reset);

  win.once('ready-to-show', () => win.show());
  win.on('closed', () => {
    stopKeyboard();
    mainWindow = null;
  });
  mainWindow = win;
  win.loadFile(path.join(__dirname, '..', 'dist', 'index.html'));
}

app.whenReady().then(() => {
  createWindow();
  app.on('activate', () => {
    if (BrowserWindow.getAllWindows().length === 0) createWindow();
  });
});

app.on('will-quit', stopKeyboard);

app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') app.quit();
});
