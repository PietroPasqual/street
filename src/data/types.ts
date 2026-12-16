export type Difficulty = 1 | 2 | 3;
export type Resource = 'nenhum' | 'drive' | 'super';

export interface Move {
  name: string;
  input: string;
  note?: string;
}

export interface Combo {
  id: string;
  name: string;
  input: string;
  difficulty: Difficulty;
  resource: Resource;
  damage?: number;
  position?: 'qualquer' | 'canto' | 'meio';
  tip: string;
  review?: boolean;
}

export interface Character {
  id: string;
  name: string;
  archetype: string;
  difficulty: Difficulty;
  color: string;
  patch: string;
  release: 'Lançamento' | 'Ano 1' | 'Ano 2' | 'Ano 3';
  summary: string;
  strengths: string[];
  weaknesses: string[];
  specials: Move[];
  supers: Move[];
  keyMoves: Move[];
  gamePlan: string[];
  combos: Combo[];
  review?: boolean;
}

export interface DeviceGuide {
  id: 'teclado' | 'controle' | 'hitbox';
  name: string;
  intro: string;
  layout: { key: string; action: string }[];
  settings: { label: string; value: string; why: string }[];
  tips: string[];
}

export const DIFFICULTY_LABEL: Record<Difficulty, string> = { 1: 'Fácil', 2: 'Média', 3: 'Difícil' };
export const RESOURCE_LABEL: Record<Resource, string> = { nenhum: 'Sem recurso', drive: 'Barra Drive', super: 'Super Art' };
