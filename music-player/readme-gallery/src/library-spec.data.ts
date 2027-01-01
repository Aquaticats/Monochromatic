/**
 The invented library the README gallery shows: every folder, every track title, and the duration and true peak each
 generated tone is written at.

 The library is data. The reader that writes the files is `library.ts`, and the tests read this module alone, so a
 reader can see what the gallery shows without running anything. Nothing here is a real library, artist or path: every
 name is invented for the gallery, as the capture rules require.

 What the data holds on purpose, each asked for by the owner on 2026-12-02:

 - artist folders spread across the alphabet, so the letter list of the app is shown whole,
 - Japanese, Chinese and Korean folders and track titles, which are drawn by Noto CJK,
 - a one-character folder with a one-character track, the shortest name a list row can hold,
 - an extremely long folder and track title, which every shape has to cut,
 - nested albums, so a folder holds other folders as well as tracks,
 - durations and true peaks that differ from track to track, so the deck and the peak column show variety,
 - loose tracks at the library root at ordinary levels, the two the Settings preview has shown since the first
   gallery.

 @example
 ```ts
 import { galleryEntries, } from './library-spec.ts';

 galleryEntries()[0].relativePath; // 'Aster Vale/Salt Garden/01 Open Window.flac'
 ```

 @packageDocumentation
 */

/**
 Samples per second of every generated tone. 22 050 Hz is the rate the first gallery's library used, and a mono tone
 at that rate is a few hundred kilobytes rather than a few megabytes.
 */
export const SAMPLE_RATE = 22_050;

/**
 Extension of every generated tone. FLAC is lossless, so the true peak the generator asks for is the peak the app
 measures.
 */
export const TRACK_EXTENSION = 'flac';

/**
 True peak the `sine` source writes at, in dBTP, which sizes every track's gain.

 Measured on 2026-12-03 from a real run: a track asked for -1.6 dBTP with a gain of -1.6 dB read -19.7 dBTP in the app's
 own peak column, which is -1.6 - 18.06. So `ffmpeg`'s `sine` source, with no amplitude given, writes a sine at an
 eighth of full scale, which is -18.06 dBFS: the gain that reaches a target true peak is the target minus this value.

 The brief for this round said a full-scale sine reads 0 dBTP and that the gain is therefore the target itself; the
 first capture of the gallery disproved it, and this constant is the measured value.
 */
export const FULL_SCALE_SINE_TRUE_PEAK_DB = -18.06;

/**
 Name of the folder the app opens as its library root. The first gallery's records and captions name it, and the app
 shows it in the header.
 */
export const LIBRARY_ROOT_NAME = 'Music';

/**
 The shortest folder and track name the app can be given: one character, so a list row shows a single glyph.
 */
export const SHORTEST_NAME = '7';

/**
 The shortest track title, beside the one-character folder.
 */
export const SHORTEST_TRACK_TITLE = 'Q';

/**
 The longest folder name: a collective whose invented name runs well past the width of every window shape.
 */
export const LONGEST_FOLDER_NAME
  = 'The Extraordinarily Long Name of a Collective That Keeps Going Well Past Any Sensible Width';

/**
 The longest track title, inside that folder: a row every shape has to cut or wrap.
 */
export const LONGEST_TRACK_TITLE
  = 'An Equally Unreasonably Long Track Title That Will Not Fit on One Line Anywhere';

/**
 One generated tone: the file name without its extension, how long it lasts, the true peak it is written at, and the
 tone's frequency.
 */
export type GalleryTrack = {
  /**
   Samples per second of the tone's sine, in hertz. Each track's own value, so the library is not one tone copied.
   */
  readonly frequency: number;
  /**
   How long the tone lasts, in whole seconds.
   */
  readonly seconds: number;
  /**
   Title as the app shows it: the file name without the extension.
   */
  readonly title: string;
  /**
   True peak the tone is written at, in dBTP; 0 would be full scale.
   */
  readonly truePeakDb: number;
};

/**
 One folder of the library: its path below the root, and the tracks it holds.
 */
export type GalleryFolder = {
  /**
   Tracks in the order the app lists them, numbered the way an album numbers its tracks.
   */
  readonly tracks: readonly GalleryTrack[];
  /**
   Folder path below the root, one segment per level. A folder inside a folder is an album inside an artist.
   */
  readonly segments: readonly string[];
};

/**
 One file of the library, with the path the writer creates it at.
 */
export type GalleryEntry = GalleryTrack & {
  /**
   Position of the file in the order the library is written, from zero, used to number its invented ISRC.
   */
  readonly catalogueIndex: number;
  /**
   Folder path below the root, one segment per level; empty for a loose track.
   */
  readonly folderSegments: readonly string[];
  /**
   Path of the file below the library root, ending in `.flac`.
   */
  readonly relativePath: string;
  /**
   Place of the track in its album or loose group, from one.
   */
  readonly trackNumber: number;
  /**
   How many tracks the track's album or loose group holds.
   */
  readonly trackTotal: number;
};

/**
 One row of an album as the table writes it: the title, the length in seconds, the true peak in dBTP and the frequency
 in hertz.
 */
export type AlbumRow = readonly [
  title: string,
  seconds: number,
  truePeakDb: number,
  frequency: number,
];

/**
 Builds one track of an album, whose title is numbered the way the app's list numbers an album.

 @param position - place of the track in its album, from one

 @param title - invented title

 @param seconds - how long the tone lasts

 @param truePeakDb - true peak the tone is written at

 @param frequency - the tone's frequency, in hertz

 @returns the track

 @example
 ```ts
 albumTrack({ position: 1, title: 'Open Window', seconds: 212, truePeakDb: -3.2, frequency: 170, },);
 ```
 */
function albumTrack(
  {
    position,
    title,
    seconds,
    truePeakDb,
    frequency,
  }: {
    readonly frequency: number;
    readonly position: number;
    readonly seconds: number;
    readonly title: string;
    readonly truePeakDb: number;
  },
): GalleryTrack {
  return {
    frequency,
    seconds,
    title: `${String(position,)
      .padStart(
        2,
        '0',
      )} ${title}`,
    truePeakDb,
  };
}

/**
 One album of one artist, with the tracks in playing order. Each row of `rows` is a title, a length in seconds, a true
 peak in dBTP and a frequency in hertz; `albumTrack` numbers the row.

 @param segments - folder path below the root

 @param rows - the album's tracks, in order

 @returns the folder

 @example
 ```ts
 folder({ segments: ['Fennel Row',], rows: [['Row Houses', 187, -2.1, 180],], },);
 ```
 */
function folder(
  {
    segments,
    rows,
  }: {
    readonly rows: readonly AlbumRow[];
    readonly segments: readonly string[];
  },
): GalleryFolder {
  return {
    segments,
    tracks: rows.map(function toTrack(
      [
        title,
        seconds,
        truePeakDb,
        frequency,
      ],
      index,
    ) {
      return albumTrack({
        position: index + 1,
        title,
        seconds,
        truePeakDb,
        frequency,
      },);
    },),
  };
}

/**
 A loose track at the library root, which the app lists beside the folders and the Settings preview reads.

 @param title - invented title

 @param seconds - how long the tone lasts

 @param truePeakDb - true peak the tone is written at, at an ordinary level

 @param frequency - the tone's frequency, in hertz

 @returns the track

 @example
 ```ts
 looseTrack({ title: 'Amber Hour', seconds: 205, truePeakDb: -1, frequency: 246, },);
 ```
 */
function looseTrack(
  {
    title,
    seconds,
    truePeakDb,
    frequency,
  }: {
    readonly frequency: number;
    readonly seconds: number;
    readonly title: string;
    readonly truePeakDb: number;
  },
): GalleryTrack {
  return {
    frequency,
    seconds,
    title,
    truePeakDb,
  };
}

/* oxlint-disable eslint/no-magic-numbers -- Each row is a track's own length in seconds, true peak in dBTP and
   frequency in hertz: they are the library's content, not settings, and no name would say more than the number. */
/**
 The folders of the gallery library, in the order the app's letter list meets them.

 The first artist holds two albums, so the list shows a folder that opens into folders; the last three hold the
 Japanese, Chinese and Korean names, which the app draws with Noto CJK and the letter rail files under their own
 scripts. Every other artist is one album, and the one-character and the extremely long names sit after the Latin
 alphabet, where the list has to survive them.
 */
export const GALLERY_FOLDERS: readonly GalleryFolder[] = [
  //region Two albums under one artist, the nested case
  folder({
    segments: [
      'Aster Vale',
      'Salt Garden',
    ],
    rows: [
      [
        'Open Window',
        212,
        -3.2,
        170,
      ],
      [
        'Salt Garden',
        244,
        -5.6,
        196,
      ],
      [
        'Paper Lanterns',
        243,
        -3.5,
        218,
      ],
      [
        'Low Tide Radio',
        187,
        -7.4,
        233,
      ],
      [
        'Seven Doors',
        265,
        -2.8,
        262,
      ],
      [
        'Slow Orbit',
        301,
        -6.1,
        290,
      ],
    ],
  },),
  folder({
    segments: [
      'Aster Vale',
      'Night Ferry',
    ],
    rows: [
      [
        'Harbor Clock',
        168,
        -4.4,
        176,
      ],
      [
        'Foghorn Waltz',
        232,
        -8.2,
        203,
      ],
      [
        'Last Crossing',
        259,
        -1.7,
        231,
      ],
    ],
  },),
  //endregion
  //region The Latin alphabet
  folder({
    segments: ['Brindle Moss',],
    rows: [
      [
        'Copper Rain',
        196,
        -6.8,
        187,
      ],
      [
        'Kettle Song',
        154,
        -2.4,
        214,
      ],
    ],
  },),
  folder({
    segments: ['Cobalt Orchard',],
    rows: [
      [
        'Blue Hour',
        228,
        -0.8,
        158,
      ],
      [
        'Orchard Wire',
        173,
        -4.1,
        181,
      ],
      [
        'Late Bloom',
        209,
        -8.7,
        207,
      ],
    ],
  },),
  folder({
    segments: ['Dune Lantern',],
    rows: [
      [
        'Sand Signal',
        264,
        -5.3,
        231,
      ],
      [
        'Lantern Keeper',
        199,
        -1.4,
        258,
      ],
    ],
  },),
  folder({
    segments: ['Ember Quay',],
    rows: [
      [
        'Quayside',
        148,
        -9.2,
        176,
      ],
      [
        'Ash Ladder',
        218,
        -3.9,
        199,
      ],
    ],
  },),
  folder({
    segments: ['Fennel Row',],
    rows: [
      [
        'Row Houses',
        187,
        -2.1,
        180,
      ],
    ],
  },),
  //region An album edition inside an artist, the three-level case
  folder({
    segments: [
      'Gilt Harbor',
      'Northern Lights Edition',
    ],
    rows: [
      [
        'Gilt',
        243,
        -4.8,
        196,
      ],
      [
        'Harbor Lights',
        211,
        -0.6,
        224,
      ],
      [
        'Drydock',
        178,
        -7.1,
        250,
      ],
    ],
  },),
  //endregion
  folder({
    segments: ['Hollow Pines',],
    rows: [
      [
        'Pine Static',
        293,
        -6.4,
        165,
      ],
      [
        'Hollow Bell',
        236,
        -2.7,
        190,
      ],
    ],
  },),
  folder({
    segments: ['Iris Ferry',],
    rows: [
      [
        'Ferry Crossing',
        163,
        -4.6,
        213,
      ],
    ],
  },),
  folder({
    segments: ['Kestrel Bay',],
    rows: [
      [
        'Kestrel',
        205,
        -8.1,
        174,
      ],
      [
        'Bay Window',
        184,
        -1.9,
        201,
      ],
      [
        'Undertow',
        251,
        -5.8,
        228,
      ],
    ],
  },),
  folder({
    segments: ['Lumen Drift',],
    rows: [
      [
        'Drift',
        334,
        -3.3,
        152,
      ],
    ],
  },),
  folder({
    segments: ['Marrow Lane',],
    rows: [
      [
        'Lane Change',
        176,
        -6.9,
        186,
      ],
      [
        'Marrow',
        219,
        -0.9,
        212,
      ],
    ],
  },),
  folder({
    segments: ['Opal Circuit',],
    rows: [
      [
        'Circuit Breaker',
        238,
        -4.2,
        239,
      ],
      [
        'Opaline',
        157,
        -7.8,
        266,
      ],
    ],
  },),
  folder({
    segments: ['Pale Meridian',],
    rows: [
      [
        'Meridian',
        271,
        -2.3,
        178,
      ],
      [
        'Pale Fire',
        189,
        -9,
        204,
      ],
    ],
  },),
  folder({
    segments: ['Russet Arcade',],
    rows: [
      [
        'Arcade Lights',
        202,
        -5.1,
        233,
      ],
    ],
  },),
  folder({
    segments: ['Saffron Wake',],
    rows: [
      [
        'Wake',
        144,
        -1.2,
        189,
      ],
      [
        'Saffron',
        231,
        -6.6,
        217,
      ],
      [
        'Morning Tide',
        268,
        -3.8,
        244,
      ],
    ],
  },),
  folder({
    segments: ['Velvet Signal',],
    rows: [
      [
        'Signal Lost',
        297,
        -7.7,
        161,
      ],
    ],
  },),
  folder({
    segments: ['Willow Engine',],
    rows: [
      [
        'Engine Room',
        213,
        -0.7,
        198,
      ],
      [
        'Willow',
        172,
        -4.9,
        225,
      ],
    ],
  },),
  folder({
    segments: ['Yarrow Fields',],
    rows: [
      [
        'Fields',
        256,
        -8.4,
        171,
      ],
    ],
  },),
  folder({
    segments: ['Zephyr Union',],
    rows: [
      [
        'Union Square',
        198,
        -2.6,
        236,
      ],
      [
        'Zephyr',
        224,
        -6.2,
        263,
      ],
    ],
  },),
  //endregion
  //region The names the list has to survive: Japanese, Chinese, Korean, one character, and one long name
  folder({
    segments: ['青い港',],
    rows: [
      [
        '夜明けの灯台',
        218,
        -3.1,
        220,
      ],
      [
        '港の風',
        246,
        -5.9,
        247,
      ],
      [
        '静かな波',
        193,
        -8.9,
        274,
      ],
    ],
  },),
  folder({
    segments: ['月光小队',],
    rows: [
      [
        '城市边缘',
        207,
        -2.2,
        208,
      ],
      [
        '雨后',
        235,
        -6.7,
        235,
      ],
    ],
  },),
  folder({
    segments: ['바다의 시간',],
    rows: [
      [
        '파도 소리',
        182,
        -4.3,
        192,
      ],
      [
        '새벽 정류장',
        261,
        -7.3,
        219,
      ],
    ],
  },),
  folder({
    segments: [SHORTEST_NAME,],
    rows: [
      [
        SHORTEST_TRACK_TITLE,
        138,
        -1.6,
        149,
      ],
    ],
  },),
  folder({
    segments: [LONGEST_FOLDER_NAME,],
    rows: [
      [
        LONGEST_TRACK_TITLE,
        242,
        -4.7,
        206,
      ],
      [
        'Short',
        165,
        -8.5,
        233,
      ],
    ],
  },),
  //endregion
];

/**
 The tracks that sit directly in the library root, beside the folders.

 `Amber Hour` and `Lantern Season` keep the titles and the peaks the first gallery's Settings preview captions name
 (-1.0 and -7.0 dBTP), and the Japanese one keeps a track at the root as well, so the root list holds CJK at both
 levels of the library.
 */
export const GALLERY_LOOSE_TRACKS: readonly GalleryTrack[] = [
  looseTrack({
    title: 'Amber Hour',
    seconds: 205,
    truePeakDb: -1,
    frequency: 246,
  },),
  looseTrack({
    title: 'Lantern Season',
    seconds: 248,
    truePeakDb: -7,
    frequency: 189,
  },),
  looseTrack({
    title: '夏の終わり',
    seconds: 186,
    truePeakDb: -2.2,
    frequency: 263,
  },),
];

/**
 The small library whose files are all loose: no folder anywhere, which is the state the Settings template editor has
 to describe when the example track sits in no folder (D137, "None for this track").
 */
export const LOOSE_ONLY_TRACKS: readonly GalleryTrack[] = [
  looseTrack({
    title: 'Alder Frost',
    seconds: 96,
    truePeakDb: -1.5,
    frequency: 233,
  },),
  looseTrack({
    title: 'Birch Static',
    seconds: 141,
    truePeakDb: -3.4,
    frequency: 259,
  },),
  looseTrack({
    title: 'Cinder Path',
    seconds: 118,
    truePeakDb: -6,
    frequency: 186,
  },),
  looseTrack({
    title: 'Dusk Mile',
    seconds: 127,
    truePeakDb: -2.7,
    frequency: 212,
  },),
];
/* oxlint-enable eslint/no-magic-numbers */
