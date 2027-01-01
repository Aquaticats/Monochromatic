// Makes the two invented song libraries used by the installed-font start measurement.
// Every song and folder name is invented; the audio is an 8 kHz mono 16-bit 0.05 s tone.
import { existsSync, linkSync, mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const LATIN_TITLES = [
  'Paper Kite',
  'Slow Tide',
  'Lanterns at Dusk',
  'Harbour Lights',
  'Tin Roof Rain',
  'Orchard Morning',
  'Ferry Crossing',
  'Kite Over the Fields',
];

const OTHER_SCRIPT_TITLES = [
  '纸上的风筝',
  '紙の凧',
  'طائرة ورقية من الورق',
  '慢潮',
  '港の灯',
  'مد بطيء',
  '黄昏的灯笼',
  '夕暮れのランタン',
  'أضواء المرفأ عند الغروب',
];

const FOLDER = 'Moss and Ember';
const SONGS = 32;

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

function makeLibrary(root: string, label: string, titles: string[], base: string): void {
  const library = join(root, label);
  const folder = join(library, FOLDER);
  const marker = join(library, '.made');
  if (existsSync(marker)) return;
  mkdirSync(folder, { recursive: true });
  writeFileSync(base, makeToneWav(0.05));
  for (let index = 0; index < SONGS; index++) {
    const title = titles[index % titles.length];
    const name = `${title} ${String(index + 1).padStart(4, '0')}.wav`;
    linkSync(base, join(folder, name));
  }
  writeFileSync(marker, `made ${SONGS}\n`);
}

const root = process.argv[2];
if (!root) {
  console.error('usage: make-invented-libraries.ts DIR');
  process.exit(2);
}
mkdirSync(root, { recursive: true });
makeLibrary(root, 'latin-library', LATIN_TITLES, join(root, 'base-latin.wav'));
makeLibrary(root, 'other-script-library', OTHER_SCRIPT_TITLES, join(root, 'base-other.wav'));
