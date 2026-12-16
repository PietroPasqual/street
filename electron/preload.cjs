// Ponte mínima e segura entre a interface e o processo principal (contextIsolation + sandbox).
const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('sf6', {
  keyboard: {
    /** Liga a leitura global, repassando só as teclas calibradas. */
    start: (codes) => ipcRenderer.invoke('keyboard:start', codes),
    stop: () => ipcRenderer.invoke('keyboard:stop'),
    /** cb(code, down, at): `at` em ms desde 1970, no momento em que o processo principal viu a tecla. */
    onKey: (cb) => {
      const handler = (_event, code, down, at) => cb(code, down, at);
      ipcRenderer.on('keyboard:key', handler);
      return () => ipcRenderer.removeListener('keyboard:key', handler);
    },
  },
  /** Janela pequena e sempre por cima do jogo. */
  setCompact: (on) => ipcRenderer.invoke('window:compact', on),
  /** Mantém a leitura rodando com o jogo em foco (só o Treino liga). */
  setBackgroundActive: (on) => ipcRenderer.invoke('window:background', on),
});
