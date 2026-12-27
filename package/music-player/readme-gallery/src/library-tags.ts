/* oxlint-disable eslint/no-magic-numbers -- ReplayGain arithmetic uses the format's own constants. */
/**
 The tags every invented gallery song carries for the File details dialog, plus the short lyric of the one song whose
 details the gallery shows.

 Everything here is invented: the label is fictional, the web address uses `example.org`, the ISRC uses the
 placeholder `XX` country code, and the ReplayGain levels are derived from the true peak the tone already has. The
 texts fit the invented names the list shows, so File details has something to show in every ordered group without
 making a real claim about any recording.

 @example
 ```ts
 import { tagFields, } from './library-tags.ts';

 tagFields(entry).map(function keyOf(field) { return field.key; });
 ```

 @packageDocumentation
 */

/**
 The one song whose details the gallery shows: the playing track, `03 Paper Lanterns` of `Aster Vale/Salt Garden`.
 */
export const FEATURED_TRACK_RELATIVE_PATH = 'Aster Vale/Salt Garden/03 Paper Lanterns.flac';

/**
 The fictional record label written into every song's Label tag.
 */
export const INVENTED_LABEL = 'Example Lane Recordings';

/**
 The genre written into every song's Genre tag.
 */
export const INVENTED_GENRE = 'Ambient Folk';

/**
 The date written into every song's Date tag: one invented release date for the whole gallery.
 */
export const INVENTED_DATE = '2024-06-14';

/**
 The artist and album the loose root files carry, since no folder names them.
 */
export const INVENTED_LOOSE_ARTIST = 'Open Road';

/**
 The album the loose root files carry, since no folder names one.
 */
export const INVENTED_LOOSE_ALBUM = 'Loose Leaves';

/**
 The comment every song carries, saying plainly that it is an invented gallery tone.
 */
export const INVENTED_COMMENT = 'Invented for the README picture gallery; no real recording.';

/**
 The origin the invented web addresses use, reserved for examples by RFC 2606.
 */
export const INVENTED_ORIGIN = 'https://example.org';

/**
 The placeholder country code of every invented ISRC, so no number belongs to a real recording.
 */
export const INVENTED_ISRC_COUNTRY = 'XX';

/**
 The placeholder registrant code of every invented ISRC.
 */
export const INVENTED_ISRC_REGISTRANT = '000';

/**
 The two-digit year of every invented ISRC.
 */
export const INVENTED_ISRC_YEAR = '24';

/**
 The four lines of the featured song's invented lyric.
 */
export const FEATURED_LYRICS_LINES = [
  'Paper lanterns over the salt garden,',
  'Each one carries a name I never knew,',
  'The tide reads them out to the harbor,',
  'And the night folds them back into blue.',
] as const;

/**
 One key and value written into the song's FLAC Vorbis comment block.
 */
export type TagField = {
  readonly key: string;
  readonly value: string;
};

/**
 The fields of one ordered ReplayGain tuple: track and album gain in decibels, and their linear peaks.
 */
export type ReplayGainFields = {
  readonly albumGain: string;
  readonly albumPeak: string;
  readonly trackGain: string;
  readonly trackPeak: string;
};

/**
 One entry the tag writers read.
 */
export type TaggableEntry = {
  readonly catalogueIndex: number;
  readonly folderSegments: readonly string[];
  readonly relativePath: string;
  readonly title: string;
  readonly trackNumber: number;
  readonly trackTotal: number;
  readonly truePeakDb: number;
};

/**
 Tells whether an entry is the one song whose details the gallery shows.

 @param entry - the gallery entry

 @returns whether it is the featured song

 @example
 ```ts
 isFeaturedEntry({ ...entry, relativePath: FEATURED_TRACK_RELATIVE_PATH });
 ```
 */
export function isFeaturedEntry(entry: { readonly relativePath: string },): boolean {
  return entry.relativePath === FEATURED_TRACK_RELATIVE_PATH;
}

/**
 Removes the leading album track number from a displayed title, keeping loose titles untouched.

 @param title - title as the file name holds it

 @returns the title a tag should carry

 @example
 ```ts
 titleWithoutNumber('03 Paper Lanterns');
 ```
 */
export function titleWithoutNumber(title: string,): string {
  /**
   Where the space after a two-digit track number sits.
   */
  const space = title.indexOf(' ',);
  if (space !== 2)
    return title;
  /**
   Code point of the first leading character.
   */
  const first = title.codePointAt(0,) ?? 0;
  /**
   Code point of the second leading character.
   */
  const second = title.codePointAt(1,) ?? 0;
  if ((first < 48) || (first > 57)
    || (second < 48)
    || (second > 57))
    return title;
  return title.slice(space + 1,);
}

/**
 The artist and album an entry's folder path gives it, or the loose-root names when it sits at the root.

 @param entry - the gallery entry

 @returns the artist and album names

 @example
 ```ts
 artistAndAlbum({ ...entry, folderSegments: ['Aster Vale', 'Salt Garden'] });
 ```
 */
export function artistAndAlbum(
  entry: { readonly folderSegments: readonly string[] },
): {
  readonly album: string;
  readonly artist: string
} {
  if (entry.folderSegments
    .length
    === 0)
    return {
      album: INVENTED_LOOSE_ALBUM,
      artist: INVENTED_LOOSE_ARTIST
    };
  return {
    album: entry.folderSegments
      .at(-1,)
      ?? INVENTED_LOOSE_ALBUM,
    artist: entry.folderSegments[0] ?? INVENTED_LOOSE_ARTIST,
  };
}

/**
 The web address of one entry, under the example origin.

 @param entry - the gallery entry

 @returns the invented address

 @example
 ```ts
 addressOf(entry);
 ```
 */
export function addressOf(
  entry: {
    readonly folderSegments: readonly string[];
    readonly title: string
  },
): string {
  /**
   Encoded pieces of the address path: folder names then the title without its number.
   */
  const pieces = [
    ...entry.folderSegments,
    titleWithoutNumber(entry.title,),
  ].map(function encodePiece(piece,) {
    return encodeURIComponent(piece,);
  },);
  return `${INVENTED_ORIGIN}/invented/${pieces.join('/',)}`;
}

/**
 The invented ISRC of one entry, from its position in the library.

 @param entry - the gallery entry

 @returns the formatted ISRC

 @example
 ```ts
 isrcOf({ ...entry, catalogueIndex: 0 });
 ```
 */
export function isrcOf(entry: { readonly catalogueIndex: number },): string {
  /**
   Five-digit sequence within the invented catalogue.
   */
  const sequence = String(entry.catalogueIndex + 1,)
    .padStart(
    5,
    '0',
    );
  return `${INVENTED_ISRC_COUNTRY}-${INVENTED_ISRC_REGISTRANT}-${INVENTED_ISRC_YEAR}-${sequence}`;
}

/**
 Converts a decibel value to a linear peak, clamped below full scale.

 @param db - peak in decibels

 @returns linear peak with six decimals
 */
function linearPeak(db: number,): string {
  /**
   Linear amplitude of the decibel value, capped one step below full scale.
   */
  const peak = Math.min(
    0.999999,
    10 ** (db / 20),
  );
  return peak.toFixed(6,);
}

/**
 The ReplayGain fields of one entry, derived from its true peak so they agree with the tone.

 @param entry - the gallery entry

 @returns the four written fields

 @example
 ```ts
 replayGainOf({ truePeakDb: -3.5 });
 ```
 */
export function replayGainOf(entry: { readonly truePeakDb: number },): ReplayGainFields {
  return {
    albumGain: `${(entry.truePeakDb - 6.5).toFixed(2,)} dB`,
    albumPeak: linearPeak(Math.min(
      0,
      entry.truePeakDb + 1.4
    ),),
    trackGain: `${(entry.truePeakDb - 5).toFixed(2,)} dB`,
    trackPeak: linearPeak(entry.truePeakDb,),
  };
}

/**
 Every tag field one entry carries, in the order the Vorbis comment block writes them.

 @param entry - the gallery entry

 @returns the fields

 @example
 ```ts
 tagFields(entry);
 ```
 */
export function tagFields(entry: TaggableEntry,): readonly TagField[] {
  /**
   The artist and album the entry's folder path gives it.
   */
  const {
    album,
    artist,
  } = artistAndAlbum(entry,);
  /**
   The displayed title without its album track number.
   */
  const title = titleWithoutNumber(entry.title,);
  /**
   ReplayGain values derived from the waveform's true peak.
   */
  const gain = replayGainOf(entry,);
  /**
   Base fields every song carries, as key and value pairs.
   */
  const base: readonly (readonly [
    string,
    string
  ])[] = [
    [
      'TITLE',
      title
    ],
    [
      'ARTIST',
      artist
    ],
    [
      'ALBUM',
      album
    ],
    [
      'ALBUMARTIST',
      artist
    ],
    [
      'TRACKNUMBER',
      String(entry.trackNumber,)
    ],
    [
      'TRACKTOTAL',
      String(entry.trackTotal,)
    ],
    [
      'DISCNUMBER',
      '1'
    ],
    [
      'DISCTOTAL',
      '1'
    ],
    [
      'DATE',
      INVENTED_DATE
    ],
    [
      'GENRE',
      INVENTED_GENRE
    ],
    [
      'COMPOSER',
      artist
    ],
    [
      'LABEL',
      INVENTED_LABEL
    ],
    [
      'COMMENT',
      INVENTED_COMMENT
    ],
    [
      'URL',
      addressOf(entry,)
    ],
    [
      'ISRC',
      isrcOf(entry,)
    ],
    [
      'REPLAYGAIN_TRACK_GAIN',
      gain.trackGain
    ],
    [
      'REPLAYGAIN_TRACK_PEAK',
      gain.trackPeak
    ],
    [
      'REPLAYGAIN_ALBUM_GAIN',
      gain.albumGain
    ],
    [
      'REPLAYGAIN_ALBUM_PEAK',
      gain.albumPeak
    ],
  ];
  /**
   Extra fields the featured song carries beyond the base set.
   */
  const featured: readonly (readonly [
    string,
    string
  ])[] = [
    [
      'TITLESORT',
      title
    ],
    [
      'ARTISTSORT',
      artist
    ],
    [
      'ALBUMSORT',
      album
    ],
    [
      'LYRICIST',
      artist
    ],
    [
      'COPYRIGHT',
      INVENTED_COMMENT
    ],
    [
      'LANGUAGE',
      'English'
    ],
    [
      'MOOD',
      'Quiet'
    ],
    [
      'LYRICS',
      FEATURED_LYRICS_LINES.join('\n',)
    ],
    [
      'CHAPTER001',
      '00:00:00.000'
    ],
    [
      'CHAPTER001NAME',
      'First lantern'
    ],
    [
      'CHAPTER002',
      '00:01:30.000'
    ],
    [
      'CHAPTER002NAME',
      'Harbor lights'
    ],
    [
      'CHAPTER003',
      '00:03:00.000'
    ],
    [
      'CHAPTER003NAME',
      'Blue tide'
    ],
  ];
  /**
   The fields this entry writes.
   */
  const rows = isFeaturedEntry(entry,) ? [
    ...base,
    ...featured,
  ] : base;
  return rows.map(function toField([key, value,],): TagField {
    return {
      key,
      value,
    };
  },);
}

/**
 Builds the `ffmpeg` metadata arguments for one entry's fields.

 @param entry - the gallery entry

 @returns `-metadata` arguments in the order the fields are listed

 @example
 ```ts
 metadataArguments(entry);
 ```
 */
export function metadataArguments(entry: TaggableEntry,): readonly string[] {
  return tagFields(entry,)
    .flatMap(function argumentsOf(field,) {
      return [
        '-metadata',
        `${field.key}=${field.value}`,
      ];
    },);
}
