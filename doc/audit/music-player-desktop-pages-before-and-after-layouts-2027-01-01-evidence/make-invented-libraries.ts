/**
 * Makes the invented libraries that `capture.ts` photographs.
 *
 * Every name is invented. The songs are short tones made by ffmpeg so that each
 * has a true peak the player measures, and no song is read from the disk of a
 * person or from the network. Running it again overwrites the same files.
 *
 * Usage: node make-invented-libraries.ts <fixtures-folder>
 */
import { spawnSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const fixturesRoot = process.argv[2];
if (fixturesRoot === undefined) {
  throw new Error('usage: make-invented-libraries.ts <fixtures-folder>');
}

interface Song {
  readonly relativePath: string;
  readonly durationSeconds: number;
  readonly volumeDb: number;
  readonly codec: 'flac' | 'wav';
  readonly tags: Readonly<Record<string, string>>;
}

interface Maker {
  readonly name: string;
  readonly songs: readonly Song[];
  readonly emptyFolder: string;
}

const normalSongs: Song[] = [
  {
    relativePath: 'Aster Vale/01 First Lantern.flac',
    durationSeconds: 15,
    volumeDb: 12.1,
    codec: 'flac',
    tags: {},
  },
  {
    relativePath: 'Aster Vale/02 Second Lantern.flac',
    durationSeconds: 3,
    volumeDb: 12.1,
    codec: 'flac',
    tags: {},
  },
  {
    relativePath: 'Aster Vale/03 Third Lantern.flac',
    durationSeconds: 3,
    volumeDb: 12.1,
    codec: 'flac',
    tags: {},
  },
  {
    relativePath: 'Aster Vale/Salt Garden/01 Salt Garden.flac',
    durationSeconds: 3,
    volumeDb: 12.1,
    codec: 'flac',
    tags: {},
  },
  {
    relativePath: 'Aster Vale/Salt Garden/02 Quiet Harbor.flac',
    durationSeconds: 3,
    volumeDb: 12.1,
    codec: 'flac',
    tags: {},
  },
  {
    relativePath: 'Broken Shelf/01 Damaged Lantern.wav',
    durationSeconds: 3,
    volumeDb: 12.1,
    codec: 'wav',
    tags: {},
  },
  {
    relativePath: 'Long Letters/A Paper Boat Carried Past The Sleeping Village At Dawn.flac',
    durationSeconds: 3,
    volumeDb: 12.1,
    codec: 'flac',
    tags: {},
  },
  {
    relativePath: 'Long Letters/Every Window In The Old Mill Sings A Different Quiet Song.flac',
    durationSeconds: 3,
    volumeDb: 12.1,
    codec: 'flac',
    tags: {},
  },
  {
    relativePath: 'Long Letters/The Lighthouse Keeps Every Unfinished Letter Beside The Harbor Wall.flac',
    durationSeconds: 3,
    volumeDb: 12.1,
    codec: 'flac',
    tags: {},
  },
  {
    relativePath: 'Many Facts/01 Many Facts.flac',
    durationSeconds: 3,
    volumeDb: 10.2,
    codec: 'flac',
    tags: {
      title: 'Many Facts',
      artist: 'Aster Vale',
      album: 'Field Notes',
      disc: '1',
      date: '2024-03-17',
      genre: 'Ambient Folk',
      composer: 'Marigold Quill',
      lyricist: 'Marigold Quill',
      label: 'Paper Lantern Records',
      copyright: 'Copyright 2024 Aster Vale',
      language: 'eng',
      mood: 'Quiet',
      tempo: '92',
      album_artist: 'Aster Vale',
      track: '1',
      key: 'C major',
      description:
        'Recorded in one take under the lantern room of the old harbour hall, mixed on a rainy evening, and left unedited so the room remains.',
    },
  },
  {
    relativePath: 'Moth & Marigold/01 Marigold Path.flac',
    durationSeconds: 3,
    volumeDb: 12.1,
    codec: 'flac',
    tags: {},
  },
  {
    relativePath: 'Quiet Tides/01 Quiet Water.flac',
    durationSeconds: 3,
    volumeDb: 12.1,
    codec: 'flac',
    tags: {},
  },
  {
    relativePath: 'Quiet Tides/02 Lantern On The Water.flac',
    durationSeconds: 3,
    volumeDb: 12.1,
    codec: 'flac',
    tags: {},
  },
  {
    relativePath: 'Velvet Atlas/01 Velvet Atlas.flac',
    durationSeconds: 3,
    volumeDb: 12.1,
    codec: 'flac',
    tags: {},
  },
  {
    relativePath: 'Velvet Atlas/02 Compass Rose.flac',
    durationSeconds: 3,
    volumeDb: 12.1,
    codec: 'flac',
    tags: {},
  },
];

const archiveSongs: Song[] = [
  {
    relativePath: 'Glass Rooms/01 Still Glass.wav',
    durationSeconds: 3,
    volumeDb: 12.1,
    codec: 'wav',
    tags: {},
  },
  {
    relativePath: 'Glass Rooms/02 Lamp In Glass.wav',
    durationSeconds: 3,
    volumeDb: 12.1,
    codec: 'wav',
    tags: {},
  },
];

const makers: Maker[] = [
  { name: 'normal', songs: normalSongs, emptyFolder: '' },
  { name: 'Empty Shelves', songs: [], emptyFolder: '' },
  { name: 'archive/A Quiet Archive', songs: archiveSongs, emptyFolder: '' },
];

function makeSong(
  libraryRoot: string,
  song: Song,
): void {
  const path = join(libraryRoot, song.relativePath);
  const slash = path.lastIndexOf('/');
  mkdirSync(path.slice(0, slash), { recursive: true });
  if (song.relativePath === 'Broken Shelf/01 Damaged Lantern.wav') {
    // File details of a song that cannot be read: a zero-byte file in an audio extension.
    writeFileSync(path, '');
    return;
  }
  const codecArguments =
    song.codec === 'flac'
      ? ['-c:a', 'flac', '-sample_fmt', 's32']
      : ['-c:a', 'pcm_s16le', '-sample_fmt', 's16'];
  const tagArguments: string[] = [];
  for (const [key, value] of Object.entries(song.tags)) {
    tagArguments.push('-metadata', `${key}=${value}`);
  }
  const result = spawnSync(
    'ffmpeg',
    [
      '-v',
      'error',
      '-y',
      '-f',
      'lavfi',
      '-i',
      `sine=frequency=220:duration=${String(song.durationSeconds)}`,
      '-af',
      `volume=${String(song.volumeDb)}dB`,
      '-ac',
      '1',
      '-ar',
      '48000',
      ...codecArguments,
      ...tagArguments,
      path,
    ],
    { encoding: 'utf8' },
  );
  if (result.status !== 0) {
    throw new Error(`ffmpeg could not write ${path}: ${result.stderr}`);
  }
}

mkdirSync(fixturesRoot, { recursive: true });
for (const maker of makers) {
  const libraryRoot = join(fixturesRoot, maker.name);
  mkdirSync(libraryRoot, { recursive: true });
  if (maker.emptyFolder !== '') {
    mkdirSync(join(libraryRoot, maker.emptyFolder), { recursive: true });
  }
  for (const song of maker.songs) {
    makeSong(libraryRoot, song);
  }
}
console.log(`made invented libraries in ${fixturesRoot}`);
