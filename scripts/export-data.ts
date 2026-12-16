// Descartável: converte os dados TS (com ids já calculados) para JSON lido pelo núcleo em Rust.
import { writeFileSync } from 'node:fs';
import { characters } from '../src/data/characters';
import { devices, controlTypes, glossary } from '../src/data/devices';

writeFileSync('core/data/characters.json', JSON.stringify(characters, null, 1) + '\n');
writeFileSync('core/data/devices.json', JSON.stringify({ devices, controlTypes, glossary }, null, 1) + '\n');
