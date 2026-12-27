/* oxlint-disable eslint/no-magic-numbers -- PNG format bytes, colour channels and ReplayGain arithmetic are the
   format's own constants, not settings. */
/**
 The tags every invented gallery song carries for the File details dialog, plus the short lyric and the embedded cover
 of the one song whose details the gallery shows.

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

import { deflateSync, } from 'node:zlib';

/**
 The one song whose details the gallery shows: the playing track, `03 Paper Lanterns` of `Aster Vale/Salt Garden`.
 */
export const FEATURED_TRACK_RELATIVE_PATH = 'Aster Vale/Salt Garden/03 Paper Lanterns.flac';

/**
 Width and height in pixels of the plain invented cover picture embedded in the featured song.
 */
export const COVER_SIZE_PX = 256;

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
 titleWithoutNumber('03 Paper Lanterns'); // 'Paper Lanterns'
 ```
 */
export function titleWithoutNumber(title: string,): string {
  /**
   Where the space after a two-digit track number sits, or -1 when the title has none.
   */
  const space = title.indexOf(' ',);
  if (space !== 2)
    return title;
  /**
   Character codes of the two leading digits.
   */
  const first = title.charCodeAt(0,);
  /**
   Second leading character code.
   */
  const second = title.charCodeAt(1,);
  if ((first < 48) || (first > 57) || (second < 48) || (second > 57))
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
): { readonly album: string; readonly artist: string } {
  if (entry.folderSegments.length === 0)
    return { album: INVENTED_LOOSE_ALBUM, artist: INVENTED_LOOSE_ARTIST };
  return {
    album: entry.folderSegments.at(-1,) ?? INVENTED_LOOSE_ALBUM,
    artist: entry.folderSegments[0] ?? INVENTED_LOOSE_ARTIST,
  };
}

/**
 The web address of one entry, under the example origin.

 @param entry - the gallery entry

 @returns the invented address

 @example
 ```ts
 addressOf(entry); // 'https://example.org/invented/Aster%20Vale/Salt%20Garden/Paper%20Lanterns'
 ```
 */
export function addressOf(
  entry: { readonly folderSegments: readonly string[]; readonly title: string },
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
 isrcOf({ ...entry, catalogueIndex: 0 }); // 'XX-000-24-00001'
 ```
 */
export function isrcOf(entry: { readonly catalogueIndex: number },): string {
  /**
   Five-digit sequence within the invented catalogue.
   */
  const sequence = String(entry.catalogueIndex + 1,)
    .padStart(5, '0',);
  return `${INVENTED_ISRC_COUNTRY}-${INVENTED_ISRC_REGISTRANT}-${INVENTED_ISRC_YEAR}-${sequence}`;
}

/**
 Converts a decibel value to a linear peak, clamped below full scale.

 @param db - peak in decibels

 @returns linear peak with six decimals

 @example
 ```ts
 linearPeak(-6); // '0.501187'
 ```
 */
function linearPeak(db: number,): string {
  /**
   Linear amplitude of the decibel value, capped one step below full scale.
   */
  const peak = Math.min(0.999999, 10 ** (db / 20),);
  return peak.toFixed(6,);
}

/**
 The ReplayGain fields of one entry, derived from its true peak so they agree with the tone.

 @param entry - the gallery entry

 @returns the four written fields

 @example
 ```ts
 replayGainOf({ truePeakDb: -3.5 }); // { trackGain: '-8.50 dB', ... }
 ```
 */
export function replayGainOf(entry: { readonly truePeakDb: number },): ReplayGainFields {
  return {
    albumGain: `${(entry.truePeakDb - 6.5).toFixed(2,)} dB`,
    albumPeak: linearPeak(Math.min(0, entry.truePeakDb + 1.4),),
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
 tagFields(entry).some(function isTitle(field) { return field.key === 'TITLE'; });
 ```
 */
export function tagFields(
  entry: {
    readonly catalogueIndex: number;
    readonly folderSegments: readonly string[];
    readonly relativePath: string;
    readonly title: string;
    readonly trackNumber: number;
    readonly trackTotal: number;
    readonly truePeakDb: number;
  },
): readonly TagField[] {
  /**
   The artist and album the entry's folder path gives it.
   */
  const { album, artist, } = artistAndAlbum(entry,);
  /**
   The displayed title without its album track number.
   */
  const title = titleWithoutNumber(entry.title,);
  /**
   ReplayGain values derived from the waveform's true peak.
   */
  const gain = replayGainOf(entry,);
  /**
   The base fields every song carries.
   */
  const fields: TagField[] = [
    { key: 'TITLE', value: title, },
    { key: 'ARTIST', value: artist, },
    { key: 'ALBUM', value: album, },
    { key: 'ALBUMARTIST', value: artist, },
    { key: 'TRACKNUMBER', value: String(entry.trackNumber,), },
    { key: 'TRACKTOTAL', value: String(entry.trackTotal,), },
    { key: 'DISCNUMBER', value: '1', },
    { key: 'DISCTOTAL', value: '1', },
    { key: 'DATE', value: INVENTED_DATE, },
    { key: 'GENRE', value: INVENTED_GENRE, },
    { key: 'COMPOSER', value: artist, },
    { key: 'LABEL', value: INVENTED_LABEL, },
    { key: 'COMMENT', value: INVENTED_COMMENT, },
    { key: 'URL', value: addressOf(entry,), },
    { key: 'ISRC', value: isrcOf(entry,), },
    { key: 'REPLAYGAIN_TRACK_GAIN', value: gain.trackGain, },
    { key: 'REPLAYGAIN_TRACK_PEAK', value: gain.trackPeak, },
    { key: 'REPLAYGAIN_ALBUM_GAIN', value: gain.albumGain, },
    { key: 'REPLAYGAIN_ALBUM_PEAK', value: gain.albumPeak, },
  ];
  if (!isFeaturedEntry(entry,))
    return fields;
  return [
    ...fields,
    { key: 'TITLESORT', value: title, },
    { key: 'ARTISTSORT', value: artist, },
    { key: 'ALBUMSORT', value: album, },
    { key: 'LYRICIST', value: artist, },
    { key: 'COPYRIGHT', value: INVENTED_COMMENT, },
    { key: 'LANGUAGE', value: 'English', },
    { key: 'MOOD', value: 'Quiet', },
    { key: 'LYRICS', value: FEATURED_LYRICS_LINES.join('\n',), },
    { key: 'CHAPTER001', value: '00:00:00.000', },
    { key: 'CHAPTER001NAME', value: 'First lantern', },
    { key: 'CHAPTER002', value: '00:01:30.000', },
    { key: 'CHAPTER002NAME', value: 'Harbor lights', },
    { key: 'CHAPTER003', value: '00:03:00.000', },
    { key: 'CHAPTER003NAME', value: 'Blue tide', },
  ];
}

/**
 How many bits one byte holds.
 */
const BYTE_BITS = 8;

/**
 Largest value of one byte.
 */
const BYTE_MASK = 0xFF;

/**
 The CRC-32 polynomial reflected, used by PNG chunks.
 */
const CRC_POLYNOMIAL = 0xEDB88320;

/**
 The starting value of a CRC-32 checksum.
 */
const CRC_INITIAL = 0xFFFFFFFF;

/**
 Length in bytes of a PNG chunk's length, type and CRC fields outside its data.
 */
const PNG_CHUNK_OVERHEAD = 12;

/**
 Number of bytes in one RGB pixel.
 */
const RGB_CHANNELS = 3;

/**
 Filter byte at the start of each PNG scanline.
 */
const PNG_FILTER_NONE = 0;

/**
 Byte value of a chunk length or CRC, big-endian.
 */
const PNG_LENGTH_BYTES = 4;

/**
 Bytes of the PNG signature.
 */
const PNG_SIGNATURE = [
  0x89,
  0x50,
  0x4E,
  0x47,
  0x0D,
  0x0A,
  0x1A,
  0x0A,
] as const;

/**
 The plain invented cover's background colour, the gallery's own default accent.
 */
const COVER_BACKGROUND = [
  0x4E,
  0x5E,
  0x8B,
] as const;

/**
 The plain invented cover's inner square colour, a pale lantern-like paper tone.
 */
const COVER_PAPER = [
  0xF4,
  0xE8,
  0xCC,
] as const;

/**
 One lantern square's inset from the cover edge, in pixels.
 */
const COVER_PAPER_INSET = 64;

/**
 The CRC-32 lookup table for PNG chunks.
 */
const CRC_TABLE = (() => {
  /**
   Table of 256 reflected CRC-32 values.
   */
  const table = new Uint32Array(256,);
  for (let index = 0; index < BYTE_MASK + 1; index += 1) {
    let value = index;
    for (let bit = 0; bit < BYTE_BITS; bit += 1) {
      value = (value & 1) !== 0 ? (CRC_POLYNOMIAL ^ (value >>> 1)) : (value >>> 1);
    }
    table[index] = value >>> 0;
  }
  return table;
},);

/**
 CRC-32 of a byte string, as PNG chunks store.

 @param bytes - bytes to checksum

 @returns the checksum

 @example
 ```ts
 crc32(new TextEncoder().encode('IEND'));
 ```
 */
function crc32(bytes: Uint8Array,): number {
  let crc = CRC_INITIAL;
  for (const byte of bytes) {
    /**
     The table entry the current byte selects.
     */
    const entry = CRC_TABLE[(crc ^ byte) & BYTE_MASK] ?? 0;
    crc = entry ^ (crc >>> BYTE_BITS);
  }
  return (crc ^ CRC_INITIAL) >>> 0;
}

/**
 Writes one PNG chunk: length, type, data and CRC.

 @param type - four-character chunk type

 @param data - chunk payload

 @returns the encoded chunk

 @example
 ```ts
 chunk('IEND', new Uint8Array());
 ```
 */
function pngChunk(type: string, data: Uint8Array,): Uint8Array {
  /**
   Four-byte type tag.
   */
  const typeBytes = new TextEncoder()
    .encode(type,);
  /**
   The finished chunk.
   */
  const out = new Uint8Array(PNG_CHUNK_OVERHEAD + data.length,);
  /**
   Big-endian writer for length and CRC.
   */
  const view = new DataView(out.buffer,);
  view.setUint32(0, data.length,);
  out.set(typeBytes, PNG_LENGTH_BYTES,);
  out.set(data, PNG_LENGTH_BYTES + PNG_LENGTH_BYTES,);
  view.setUint32(
    PNG_LENGTH_BYTES + PNG_LENGTH_BYTES + data.length,
    crc32(out.subarray(PNG_LENGTH_BYTES, PNG_LENGTH_BYTES + PNG_LENGTH_BYTES + data.length,),),
  );
  return out;
}

/**
 Concatenates byte arrays in order.

 @param pieces - byte arrays to join

 @returns one byte array holding each piece in turn

 @example
 ```ts
 joinBytes([new Uint8Array([1]), new Uint8Array([2])]);
 ```
 */
function joinBytes(pieces: readonly Uint8Array[],): Uint8Array {
  /**
   Total byte count of the joined array.
   */
  const total = pieces.reduce(function sumOf(length, piece,) {
    return length + piece.length;
  }, 0,);
  /**
   The joined array.
   */
  const out = new Uint8Array(total,);
  let offset = 0;
  for (const piece of pieces) {
    out.set(piece, offset,);
    offset += piece.length;
  }
  return out;
}

/**
 A plain invented PNG cover picture: a pale square on the gallery's indigo background.

 @returns the PNG file bytes

 @example
 ```ts
 coverPngBytes().subarray(0, 4); // the PNG signature
 ```
 */
export function coverPngBytes(): Uint8Array {
  /**
   Bytes in one unfiltered RGB scanline: the filter byte and the pixels.
   */
  const scanlineLength = 1 + (COVER_SIZE_PX * RGB_CHANNELS);
  /**
   Raw unfiltered scanlines of the picture.
   */
  const raw = new Uint8Array(scanlineLength * COVER_SIZE_PX,);
  for (let y = 0; y < COVER_SIZE_PX; y += 1) {
    /**
     Offset of this scanline's filter byte.
     */
    const row = y * scanlineLength;
    raw[row] = PNG_FILTER_NONE;
    for (let x = 0; x < COVER_SIZE_PX; x += 1) {
      /**
       Whether the pixel falls inside the inset paper square.
       */
      const inside = (x >= COVER_PAPER_INSET) && (x < COVER_SIZE_PX - COVER_PAPER_INSET)
        && (y >= COVER_PAPER_INSET) && (y < COVER_SIZE_PX - COVER_PAPER_INSET);
      /**
       RGB channels of the pixel.
       */
      const colour = inside ? COVER_PAPER : COVER_BACKGROUND;
      /**
       Offset of the pixel's red channel.
       */
      const pixel = row + 1 + (x * RGB_CHANNELS);
      raw[pixel] = colour[0] ?? 0;
      raw[pixel + 1] = colour[1] ?? 0;
      raw[pixel + 2] = colour[2] ?? 0;
    }
  }
  /**
   Big-endian PNG header: width, height, bit depth 8, RGB colour type 2, and no interlace.
   */
  const header = new Uint8Array(13,);
  /**
   Big-endian writer for the header fields.
   */
  const headerView = new DataView(header.buffer,);
  headerView.setUint32(0, COVER_SIZE_PX,);
  headerView.setUint32(4, COVER_SIZE_PX,);
  header[8] = 8;
  header[9] = 2;
  header[10] = 0;
  header[11] = 0;
  header[12] = 0;
  return joinBytes([
    new Uint8Array(PNG_SIGNATURE,),
    pngChunk('IHDR', header,),
    pngChunk('IDAT', new Uint8Array(deflateSync(raw,),),),
    pngChunk('IEND', new Uint8Array(),),
  ],);
}

/**
 Builds the `ffmpeg` metadata arguments for one entry's fields.

 @param entry - the gallery entry

 @returns `-metadata` arguments in the order the fields are listed

 @example
 ```ts
 metadataArguments(entry).slice(0, 2); // ['-metadata', 'TITLE=Open Window']
 ```
 */
export function metadataArguments(
  entry: Parameters<typeof tagFields>[0],
): readonly string[] {
  return tagFields(entry,)
    .flatMap(function argumentsOf(field,) {
      return [
        '-metadata',
        `${field.key}=${field.value}`,
      ];
    },);
}
