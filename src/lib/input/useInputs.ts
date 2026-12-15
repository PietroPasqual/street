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
  const sourceRef = useRef<KeyboardSource>('janela');
  onEventRef.current = onEvent;
  captureRef.current = capture;
  bindingsRef.current = bindings;

  const emitKey = (code: string, down: boolean, t: number) => {
    for (const control of controlsForKey(code, bindingsRef.current)) onEventRef.current({ t, control, down });
  };

  // Leitor global (Electron): só as teclas calibradas, e só enquanto esta tela está aberta.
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
        off = bridge.keyboard.onKey((code, down) => {
          if (!captureRef.current) emitKey(code, down, performance.now());
        });
        sourceRef.current = 'global';
        setKeyboard('global');
      })
      .catch(() => {
        // sem permissão ou módulo nativo ausente: segue com o teclado da janela
        sourceRef.current = 'janela';
        setKeyboard('janela');
      });
    return () => {
      cancelled = true;
      off?.();
      sourceRef.current = 'janela';
      void bridge.keyboard.stop();
    };
  }, [codes]);

  // Teclado da janela: calibração sempre passa por aqui; leitura só quando não há leitor global.
  useEffect(() => {
    const held = new Set<string>();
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
      if (sourceRef.current === 'global' || e.repeat || held.has(e.code)) return;
      held.add(e.code);
      emitKey(e.code, true, e.timeStamp || performance.now());
    };
    const onUp = (e: KeyboardEvent) => {
      if (controlsForKey(e.code, bindingsRef.current).length === 0) return;
      e.preventDefault();
      if (!held.delete(e.code) || sourceRef.current === 'global') return;
      emitKey(e.code, false, e.timeStamp || performance.now());
    };
    // perder o foco não pode deixar tecla "presa"
    const onBlur = () => {
      const t = performance.now();
      for (const code of held) emitKey(code, false, t);
      held.clear();
    };
    window.addEventListener('keydown', onDown, true);
    window.addEventListener('keyup', onUp, true);
    window.addEventListener('blur', onBlur);
    return () => {
      window.removeEventListener('keydown', onDown, true);
      window.removeEventListener('keyup', onUp, true);
      window.removeEventListener('blur', onBlur);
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
      const cap = captureRef.current;
      if (cap) {
        const b = padCapture(prevSnap, snap);
        prevSnap = snap;
        if (b) cap(b);
        prevControls = padControls(snap, bindingsRef.current);
        return;
      }
      prevSnap = snap;
      const next = padControls(snap, bindingsRef.current);
      for (const e of diffControls(prevControls, next, performance.now())) onEventRef.current(e);
      prevControls = next;
    }, PAD_POLL_MS);
    return () => window.clearInterval(timer);
  }, []);

  return { keyboard, pad };
}
