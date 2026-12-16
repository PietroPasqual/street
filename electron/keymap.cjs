// Traduz os códigos de tecla do uiohook-napi para os nomes usados pelo navegador (KeyboardEvent.code),
// para que a calibração feita na janela valha também para a leitura global.
const { UiohookKey } = require('uiohook-napi');

const SPECIAL = {
  Ctrl: 'ControlLeft', CtrlRight: 'ControlRight', Alt: 'AltLeft', AltRight: 'AltRight',
  Shift: 'ShiftLeft', ShiftRight: 'ShiftRight', Meta: 'MetaLeft', MetaRight: 'MetaRight',
  // NumLock desligado: o hook dá outro nome, o navegador mantém a posição física
  NumpadEnd: 'Numpad1', NumpadArrowDown: 'Numpad2', NumpadPageDown: 'Numpad3', NumpadArrowLeft: 'Numpad4',
  NumpadArrowRight: 'Numpad6', NumpadHome: 'Numpad7', NumpadArrowUp: 'Numpad8', NumpadPageUp: 'Numpad9',
  NumpadInsert: 'Numpad0', NumpadDelete: 'NumpadDecimal',
};

function domName(name) {
  if (/^[A-Z]$/.test(name)) return `Key${name}`;
  if (/^[0-9]$/.test(name)) return `Digit${name}`;
  return SPECIAL[name] ?? name;
}

const byCode = new Map(Object.entries(UiohookKey).map(([name, code]) => [code, domName(name)]));

function toDomCode(keycode) {
  return byCode.get(keycode) ?? null;
}

module.exports = { toDomCode, KEYCODES: UiohookKey };
