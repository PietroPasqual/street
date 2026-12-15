import type { DeviceGuide } from './types';

const SOCD = {
  label: 'SOCD (direções opostas)',
  value: 'Esquerda + Direita = neutro · Cima + Baixo = cima',
  why: 'É o padrão aceito em torneios. Modos em que "a última tecla vence" (como Snap Tap) costumam ser proibidos em competições.',
};

export const devices: DeviceGuide[] = [
  {
    id: 'teclado',
    name: 'Teclado',
    intro: 'Jogar no teclado é como usar um hitbox: cada direção é uma tecla. É preciso e barato, desde que o teclado aceite várias teclas ao mesmo tempo.',
    layout: [
      { key: 'A', action: 'Trás (←)' },
      { key: 'S', action: 'Baixo (↓)' },
      { key: 'D', action: 'Frente (→)' },
      { key: 'Espaço', action: 'Cima / pulo (↑) — com o polegar' },
      { key: 'U · I · O', action: 'LP · MP · HP' },
      { key: 'J · K · L', action: 'LK · MK · HK' },
      { key: 'P', action: 'Drive Impact (HP+HK)' },
      { key: 'Ç (ou ;)', action: 'Drive Parry (MP+MK)' },
    ],
    settings: [
      SOCD,
      { label: 'Rollover (NKRO)', value: 'N-key rollover ou anti-ghosting', why: 'Sem isso, apertar diagonal + dois botões pode não registrar.' },
      { label: 'Tipo de controle', value: 'Clássico (ou Moderno para começar)', why: 'Veja a comparação abaixo.' },
      { label: 'Pulo no espaço', value: 'Ligado', why: 'O polegar pula enquanto os outros dedos seguram trás/baixo para defender.' },
    ],
    tips: [
      'Shoryuken (623) no teclado: frente, baixo, e aperte frente+baixo juntos antes do soco.',
      'Meia-lua (236): baixo, baixo+frente, frente — role os dedos de S para D.',
      'Para defender agachado, segure A+S ao mesmo tempo.',
      'Configure as teclas dentro do jogo, não em programas externos, para evitar atraso.',
    ],
  },
  {
    id: 'controle',
    name: 'Controle e Arcade Stick',
    intro: 'Gamepad e arcade stick usam uma alavanca ou direcional. Prefira sempre o direcional digital (D-pad) no gamepad: ele é mais preciso que o analógico para comandos.',
    layout: [
      { key: '□ / X', action: 'LP' },
      { key: '△ / Y', action: 'MP' },
      { key: 'R1 / RB', action: 'HP' },
      { key: '× / A', action: 'LK' },
      { key: '○ / B', action: 'MK' },
      { key: 'R2 / RT', action: 'HK' },
      { key: 'L1 / LB', action: 'Drive Parry (MP+MK)' },
      { key: 'L2 / LT', action: 'Drive Impact (HP+HK)' },
    ],
    settings: [
      { label: 'Direcional', value: 'D-pad (digital)', why: 'Diagonais e meias-luas saem mais limpas que no analógico.' },
      { label: 'Atalhos de Drive', value: 'Parry e Impact em gatilhos/ombros', why: 'Apertar dois botões ao mesmo tempo no gamepad é desconfortável.' },
      { label: 'Vibração', value: 'Desligada', why: 'Não ajuda na leitura do jogo e pode atrapalhar inputs.' },
      { label: 'Arcade stick', value: 'Layout Vewlix: LP MP HP em cima, LK MK HK embaixo', why: 'É o padrão da maioria dos sticks e dos tutoriais.' },
    ],
    tips: [
      'No stick, segure a alavanca com a mão relaxada; força demais atrasa os comandos.',
      'Pratique meia-lua e Shoryuken no Training Mode com a exibição de inputs ligada.',
      'Para cargas ([4]6), segure trás até o personagem piscar e solte para frente.',
    ],
  },
  {
    id: 'hitbox',
    name: 'Hitbox (leverless)',
    intro: 'O hitbox troca a alavanca por botões. É o controle mais preciso e rápido, mas exige um período de adaptação.',
    layout: [
      { key: 'Anelar esquerdo', action: 'Trás (←)' },
      { key: 'Médio esquerdo', action: 'Baixo (↓)' },
      { key: 'Indicador esquerdo', action: 'Frente (→)' },
      { key: 'Polegar', action: 'Cima / pulo (↑)' },
      { key: 'Mão direita, fileira de cima', action: 'LP · MP · HP · Drive Parry' },
      { key: 'Mão direita, fileira de baixo', action: 'LK · MK · HK · Drive Impact' },
    ],
    settings: [
      SOCD,
      { label: 'Modo de entrada', value: 'D-pad / Hitbox (não analógico)', why: 'Garante que o console/PC leia direções digitais.' },
      { label: 'Botão de cima', value: 'Polegar esquerdo', why: 'Permite pular sem soltar as outras direções.' },
    ],
    tips: [
      'Shoryuken (623): frente, baixo, e aperte frente+baixo juntos com o botão.',
      'Cargas: segure o botão de trás ou baixo; a carga não se perde ao andar para trás.',
      'Comece com uma semana só no Training Mode: o cérebro precisa reaprender as direções.',
      'Dash: toque frente duas vezes com o indicador.',
    ],
  },
];

export const controlTypes = [
  {
    name: 'Clássico',
    summary: 'Seis botões (LP, MP, HP, LK, MK, HK) e comandos completos como 236P.',
    pros: ['Acesso a todos os golpes', 'Dano completo', 'Padrão dos guias e combos'],
    cons: ['Curva de aprendizado maior'],
  },
  {
    name: 'Moderno',
    summary: 'Botões Leve, Médio, Pesado, Especial (SP) e Assistência. Especiais saem com SP + direção.',
    pros: ['Especiais com um botão', 'Combos automáticos com Assistência', 'Ótimo para começar'],
    cons: ['Especiais feitos com SP causam menos dano (cerca de 20%)', 'Alguns golpes normais ficam inacessíveis'],
  },
];

export const glossary = [
  { term: '1–9 (numpad)', meaning: 'Direções como no teclado numérico, com o personagem virado para a direita: 6 = frente, 4 = trás, 2 = baixo, 8 = cima, 5 = neutro.' },
  { term: '236', meaning: 'Meia-lua para frente (↓↘→). Ex.: 236P = Hadoken.' },
  { term: '623', meaning: 'Movimento de Shoryuken (→↓↘).' },
  { term: '214', meaning: 'Meia-lua para trás (↓↙←).' },
  { term: '[4]6', meaning: 'Carga: segure trás e depois aperte frente.' },
  { term: '360 / 720', meaning: 'Giro completo (uma ou duas voltas) no direcional.' },
  { term: 'LP MP HP / LK MK HK', meaning: 'Soco e chute leve, médio e pesado.' },
  { term: 'PP / KK', meaning: 'Dois socos ou dois chutes juntos (versão OD de especiais, gasta Drive).' },
  { term: 'j.', meaning: 'Golpe feito no ar (pulando).' },
  { term: '>', meaning: 'Cancelamento: o golpe seguinte interrompe o anterior.' },
  { term: ',', meaning: 'Link: espere o golpe terminar e aperte o próximo no tempo certo.' },
  { term: '~', meaning: 'Encadeamento ou target combo: aperte em sequência rápida.' },
  { term: 'DR / DI / DP', meaning: 'Drive Rush, Drive Impact e Drive Parry.' },
  { term: 'SA1 / SA2 / SA3', meaning: 'Super Arts de nível 1, 2 e 3.' },
  { term: 'CH / PC', meaning: 'Counter Hit e Punish Counter: acertos que dão mais vantagem.' },
];
