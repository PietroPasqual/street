declare module '*.css';
declare module '@fontsource/*';

/** Ponte exposta pelo preload do Electron; ausente no navegador. */
interface Sf6Bridge {
  keyboard: {
    start(codes: string[]): Promise<{ ok: boolean; error?: string }>;
    stop(): Promise<void>;
    onKey(cb: (code: string, down: boolean, at: number) => void): () => void;
  };
  setCompact(on: boolean): Promise<void>;
  setBackgroundActive(on: boolean): Promise<void>;
}

interface Window {
  sf6?: Sf6Bridge;
}
