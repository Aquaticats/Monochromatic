//! Make an invented folder of valid WAV files for a window probe.
//!
//! What:
//! writes twelve short base tone files and links them under invented one-line and two-line names,
//! with one long tone, in one folder named `Moss and Ember`, the way the audit harness's library is built.
//! Why:
//! a real folder opened through the engine needs files on disk that decode,
//! and hard links keep a hundred thousand of them small.

import {
  existsSync,
  linkSync,
  mkdirSync,
  writeFileSync,
} from 'node:fs';
import { join } from 'node:path';

const SHORT_TITLES = [
  'Slow Tide',
  'Paper Kite',
  'Lanterns at Dusk',
  'Harbour Lights',
  'Tin Roof Rain',
  'Orchard Morning',
  'Ferry Crossing',
  'Kite Over the Fields',
];
const LONG_TITLES = [
  'The Long Road Home from the Harbour at Night, Passing Every Lantern and Every Quiet Pier (Remastered Edition)',
  'A Paper Kite Above the Orchard Where the Ferry Leaves and the Lanterns Are Still Lit at Dusk (Anniversary Edition)',
];
const FOLDER = 'Moss and Ember';

function makeToneWav(seconds: number): Buffer {
  const rate = 8000;
  const samples = Math.round(rate * seconds);
  const dataBytes = samples * 2;
  const bytes = Buffer.alloc(44 + dataBytes);
  bytes.write('RIFF', 0);
  bytes.writeUInt32LE(36 + dataBytes, 4);
  bytes.write('WAVEfmt ', 8);
  bytes.writeUInt32LE(16, 16);
  bytes.writeUInt16LE(1, 20);
  bytes.writeUInt16LE(1, 22);
  bytes.writeUInt32LE(rate, 24);
  bytes.writeUInt32LE(rate * 2, 28);
  bytes.writeUInt16LE(2, 32);
  bytes.writeUInt16LE(16, 34);
  bytes.write('data', 36);
  bytes.writeUInt32LE(dataBytes, 40);
  for (let n = 0; n < samples; n++) {
    const sample = Math.round(Math.sin((2 * Math.PI * 440 * n) / rate) * 4000);
    bytes.writeInt16LE(sample, 44 + n * 2);
  }
  return bytes;
}

function main(): void {
  const [root, songsText] = process.argv.slice(2);
  if (!root || !songsText) {
    console.error('usage: make-invented-wav-folder.ts ROOT SONGS');
    process.exit(2);
  }
  const songs = Number(songsText);
  const folder = join(root, FOLDER);
  const marker = join(root, `.made-${songs}`);
  if (existsSync(marker)) {
    console.log(`already made: ${folder}`);
    return;
  }
  mkdirSync(folder, { recursive: true });
  const baseDir = `${root}-tone-files`;
  mkdirSync(baseDir, { recursive: true });
  const baseLong = join(baseDir, 'tone-long.wav');
  writeFileSync(baseLong, makeToneWav(60));
  const baseShorts: string[] = [];
  for (let copy = 0; copy < 12; copy++) {
    const path = join(baseDir, `tone-short-${copy}.wav`);
    writeFileSync(path, makeToneWav(0.05));
    baseShorts.push(path);
  }
  const titles = [...SHORT_TITLES, ...LONG_TITLES];
  for (let index = 0; index < songs; index++) {
    const title = titles[index % titles.length];
    const name = `${title} ${String(index + 1).padStart(6, '0')}.wav`;
    // File 000010 is the first row in walk order (A Paper Kite...) and plays a long tone.
    const source = index === 9 ? baseLong : baseShorts[Math.floor(index / 10000) % baseShorts.length];
    linkSync(source, join(folder, name));
  }
  writeFileSync(marker, `made ${songs}\n`);
  console.log(`made ${songs} links in ${folder}`);
}

main();
