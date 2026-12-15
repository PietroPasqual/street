import { useEffect, useRef, useState } from 'react';
import { controlsForKey, diffControls, keyCodes, padCapture, padControls, type Binding, type Bindings, type PadSnapshot } from './bindings';
import type { Control, InputEvent } from './types';

/** De onde vem o teclado: dos eventos da janela (precisa de foco) ou do leitor global do Electron. */
export type KeyboardSource = 'janela' | 'global';

const PAD_POLL_MS = 4;

interface Options {
  bindings: Bindings;
  onEvent: (e: InputEvent) => void;
  /** Na calibração: recebe a próxima tecla/botão (ou null se o jogador cancelar com Esc). */
  capture: ((b: Binding | null) => void) | null;
}

function firstPad(): Gamepad | null {
  const pads = typeof navigator.getGamepads === 'function' ? navigator.getGamepads() : [];
  for (const p of pads) if (p && p.connected) return p;
  return null;
}

function snapshot(p: Gamepad | null): PadSnapshot | null {
  if (!p) return null;
  return { buttons: p.buttons.map((b) => ({ pressed: b.pressed })), axes: [...p.axes] };
}

/**
 * Junta teclado e controle num fluxo único de eventos.
 * Fora do Electron (ou se o leitor global falhar), o teclado vem da própria página.
 */
export function useInputs({ bindings, onEvent, capture }: Options): { keyboard: KeyboardSource; pad: string | null } {
  const [keyboard, setKeyboard] = useState<KeyboardSource>('janela');
  const [pad, setPad] = useState<string | null>(null);
  const onEventRef = useRef(onEvent);
  const captureRef = useRef(capture);
  const bindingsRef = useRef(bindings);
  /** Teclas seguradas, venham da janela ou do leitor global: evita evento duplicado e tecla presa. */
  const held = useRef(new Set<string>());
  onEventRef.current = onEvent;
  captureRef.current = capture;
  bindingsRef.current = bindings;

  const emitKey = (code: string, down: boolean, t: number) => {
    for (const control of controlsForKey(code, bindingsRef.current)) onEventRef.current({ t, control, down });
  };
  const keyDown = (code: string, t: number) => {
    if (held.current.has(code)) return;
    held.current.add(code);
    emitKey(code, true, t);
  };
  const keyUp = (code: string, t: number) => {
    if (held.current.delete(code)) emitKey(code, false, t);
  };
  const releaseAll = () => {
    const t = performance.now();
    for (const code of held.current) emitKey(code, false, t);
    held.current.clear();
  };

  // Leitor global (Electron): só as teclas calibradas, e só enquanto esta tela está aberta.
  // Com a janela em foco, quem lê é a própria janela; o leitor cobre o tempo em que o jogo está em foco.
  const codes = keyCodes(bindings).sort().join(',');
  useEffect(() => {
    const bridge = window.sf6;
    if (!bridge) return;
    let cancelled = false;
    let off: (() => void) | undefined;
    bridge.keyboard
      .start(codes.split(','))
      .then((r) => {
        if (cancelled) return;
        if (!r.ok) throw new Error(r.error);
        off = bridge.keyboard.onKey((code, down, at) => {
          if (document.hasFocus()) return;
          // `at` vem do processo principal; sem ele, usa a hora de chegada
          const t = Number.isFinite(at) ? at - performance.timeOrigin : performance.now();
          if (!down) keyUp(code, t);
          else if (!captureRef.current) keyDown(code, t);
        });
        setKeyboard('global');
      })
      .catch(() => {
        // sem permissão ou módulo nativo ausente: segue com o teclado da janela
        setKeyboard('janela');
      });
    return () => {
      cancelled = true;
      off?.();
      setKeyboard('janela');
      void bridge.keyboard.stop();
    };
  }, [codes]);

  // Teclado da janela: calibração sempre passa por aqui.
  useEffect(() => {
    const onDown = (e: KeyboardEvent) => {
      const cap = captureRef.current;
      if (cap) {
        e.preventDefault();
        e.stopPropagation();
        if (!e.repeat) cap(e.code === 'Escape' ? null : { kind: 'key', code: e.code });
        return;
      }
      if (controlsForKey(e.code, bindingsRef.current).length === 0) return;
      // tecla de jogo: não deixa o Espaço apertar botões nem as letras mexerem em listas
      e.preventDefault();
      // a repetição automática só serve para recuperar uma tecla que já estava segurada ao ganhar foco
      keyDown(e.code, e.timeStamp || performance.now());
    };
    const onUp = (e: KeyboardEvent) => {
      if (controlsForKey(e.code, bindingsRef.current).length === 0) return;
      e.preventDefault();
      keyUp(e.code, e.timeStamp || performance.now());
    };
    // trocar de janela não pode deixar tecla "presa" (cada fonte só vê metade da história)
    window.addEventListener('keydown', onDown, true);
    window.addEventListener('keyup', onUp, true);
    window.addEventListener('blur', releaseAll);
    window.addEventListener('focus', releaseAll);
    return () => {
      window.removeEventListener('keydown', onDown, true);
      window.removeEventListener('keyup', onUp, true);
      window.removeEventListener('blur', releaseAll);
      window.removeEventListener('focus', releaseAll);
    };
  }, []);

  // Controle: a API de gamepad não tem eventos de botão, então consultamos em intervalos curtos.
  useEffect(() => {
    let prevControls = new Set<Control>();
    let prevSnap: PadSnapshot | null = null;
    let prevId: string | null = null;
    const timer = window.setInterval(() => {
      const p = firstPad();
      const id = p ? p.id : null;
      if (id !== prevId) {
        prevId = id;
        setPad(id);
      }
      const snap = snapshot(p);
      const next = padControls(snap, bindingsRef.current);
      const events = diffControls(prevControls, next, performance.now());
      const cap = captureRef.current;
      if (cap) {
        // calibrando: o novo botão vai para a calibração, mas soltar o que estava apertado ainda conta
        const b = padCapture(prevSnap, snap);
        prevSnap = snap;
        for (const e of events) if (!e.down) onEventRef.current(e);
        prevControls = new Set([...prevControls].filter((c) => next.has(c)));
        if (b) cap(b);
        return;
      }
      prevSnap = snap;
      for (const e of events) onEventRef.current(e);
      prevControls = next;
    }, PAD_POLL_MS);
    return () => window.clearInterval(timer);
  }, []);

  return { keyboard, pad };
}
