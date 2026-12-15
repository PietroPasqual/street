export const BUTTONS = ['LP', 'MP', 'HP', 'LK', 'MK', 'HK'] as const;
export const DIRS = ['up', 'down', 'left', 'right'] as const;

export type Button = (typeof BUTTONS)[number];
export type Dir = (typeof DIRS)[number];
/** 'side' troca o lado da tela; 'pause' pausa a leitura. */
export type Control = Button | Dir | 'side' | 'pause';

export interface InputEvent {
  t: number;
  control: Control;
  down: boolean;
}

/** Um momento do histórico: direção numpad naquele instante e botões apertados juntos. */
export interface Entry {
  t: number;
  dir: number;
  press: Button[];
}

export const isButton = (c: Control): c is Button => (BUTTONS as readonly string[]).includes(c);
export const isDir = (c: Control): c is Dir => (DIRS as readonly string[]).includes(c);
