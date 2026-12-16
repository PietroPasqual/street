import { useEffect, useRef, useState } from 'react';
import { controlsForKey, diffControls, keyCodes, mergePads, padCapture, padControls, type Binding, type Bindings, type PadSnapshot } from './bindings';
import type { Control, InputEvent } from './types';

/** De onde vem o teclado: dos eventos da janela (precisa de foco) ou do leitor global do Electron. */
export type KeyboardSource = 'janela' | 'global';

const PAD_POLL_MS = 4;
/** Sem controle conectado, só uma olhada de vez em quando (o evento gamepadconnected costuma avisar antes). */
const PAD_PROBE_MS = 1000;

interface Options {
  bindings: Bindings;
  onEvent: (e: InputEvent) => void;
  /** Na calibração: recebe a próxima tecla/botão (ou null se o jogador cancelar com Esc). */
  capture: ((b: Binding | null) => void) | null;
}

const isButtonKey = (code: string) => code === 'Space' || code === 'Enter' || code === 'NumpadEnter';

const focusedButton = () => document.activeElement instanceof HTMLButtonElement;

function connectedPads(): Gamepad[] {
  const pads = typeof navigator.getGamepads === 'function' ? navigator.getGamepads() : [];
  return [...pads].filter((p): p is Gamepad => p !== null && p.connected);
}

function snapshot(p: Gamepad): PadSnapshot {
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
    // Foco trazido pelo Tab (e não por clique)? O :focus-visible não serve: o Chromium o liga
    // em qualquer tecla, até num botão que foi clicado.
    let tabbed = false;
    const onPointer = () => {
      tabbed = false;
    };
    const onDown = (e: KeyboardEvent) => {
      if (e.key === 'Tab') tabbed = true;
      const cap = captureRef.current;
      if (cap) {
        e.preventDefault();
        e.stopPropagation();
        if (!e.repeat) cap(e.code === 'Escape' ? null : { kind: 'key', code: e.code });
        return;
      }
      if (controlsForKey(e.code, bindingsRef.current).length === 0) return;
      // Espaço/Enter num botão focado pelo teclado (Tab): aperta o botão. Com foco de clique, continua tecla do jogo.
      if (!held.current.has(e.code) && isButtonKey(e.code) && tabbed && focusedButton()) return;
      // tecla de jogo: não deixa o Espaço apertar botões nem as letras mexerem em listas
      e.preventDefault();
      // a repetição automática só serve para recuperar uma tecla que já estava segurada ao ganhar foco
      keyDown(e.code, e.timeStamp || performance.now());
    };
    const onUp = (e: KeyboardEvent) => {
      if (controlsForKey(e.code, bindingsRef.current).length === 0) return;
      // não virou tecla do jogo ao descer (apertou um botão focado): o navegador termina o clique
      if (!held.current.has(e.code)) return;
      e.preventDefault();
      keyUp(e.code, e.timeStamp || performance.now());
    };
    // trocar de janela não pode deixar tecla "presa" (cada fonte só vê metade da história)
    window.addEventListener('pointerdown', onPointer, true);
    window.addEventListener('keydown', onDown, true);
    window.addEventListener('keyup', onUp, true);
    window.addEventListener('blur', releaseAll);
    window.addEventListener('focus', releaseAll);
    return () => {
      window.removeEventListener('pointerdown', onPointer, true);
      window.removeEventListener('keydown', onDown, true);
      window.removeEventListener('keyup', onUp, true);
      window.removeEventListener('blur', releaseAll);
      window.removeEventListener('focus', releaseAll);
    };
  }, []);

  // Controle: a API de gamepad não tem eventos de botão, então consultamos em intervalos curtos —
  // mas só enquanto há controle conectado. Sem controle, a tela fica parada (evento + olhada a cada 1 s).
  // Todos os controles conectados contam, como se fossem um só.
  useEffect(() => {
    let prevControls = new Set<Control>();
    let prevSnap: PadSnapshot | null = null;
    let prevName: string | null = null;
    let fast: number | undefined;
    let slow: number | undefined;

    const startSlow = () => {
      if (fast !== undefined) window.clearInterval(fast);
      fast = undefined;
      if (slow === undefined) slow = window.setInterval(probe, PAD_PROBE_MS);
    };
    const startFast = () => {
      if (slow !== undefined) window.clearInterval(slow);
      slow = undefined;
      if (fast === undefined) fast = window.setInterval(read, PAD_POLL_MS);
    };

    function read() {
      const pads = connectedPads();
      const name = pads.length > 0 ? pads.map((p) => p.id).join(' + ') : null;
      if (name !== prevName) {
        prevName = name;
        setPad(name);
      }
      const snap = mergePads(pads.map(snapshot));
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
      } else {
        prevSnap = snap;
        for (const e of events) onEventRef.current(e);
        prevControls = next;
      }
      // o último controle saiu (o que estava apertado já foi solto acima): volta a ficar parado
      if (pads.length === 0) startSlow();
    }
    function probe() {
      if (connectedPads().length > 0) {
        startFast();
        read();
      }
    }

    window.addEventListener('gamepadconnected', probe);
    window.addEventListener('gamepaddisconnected', read);
    if (connectedPads().length > 0) startFast();
    else startSlow();
    return () => {
      window.removeEventListener('gamepadconnected', probe);
      window.removeEventListener('gamepaddisconnected', read);
      if (fast !== undefined) window.clearInterval(fast);
      if (slow !== undefined) window.clearInterval(slow);
    };
  }, []);

  return { keyboard, pad };
}
