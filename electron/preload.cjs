// Ponte mínima e segura entre a interface e o processo principal (contextIsolation + sandbox).
const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('sf6', {
  keyboard: {
    /** Liga a leitura global, repassando só as teclas calibradas. */
    start: (codes) => ipcRenderer.invoke('keyboard:start', codes),
    stop: () => ipcRenderer.invoke('keyboard:stop'),
    onKey: (cb) => {
      const handler = (_event, code, down) => cb(code, down);
      ipcRenderer.on('keyboard:key', handler);
      return () => ipcRenderer.removeListener('keyboard:key', handler);
    },
  },
  /** Janela pequena e sempre por cima do jogo. */
  setCompact: (on) => ipcRenderer.invoke('window:compact', on),
});
