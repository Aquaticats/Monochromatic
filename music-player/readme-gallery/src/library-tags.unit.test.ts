/**
 Tests for the tags of the invented gallery songs: every song says what it is with invented facts, the featured song
 carries the four-line lyric and cover, and no tag names a real person, address or company.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  galleryEntries,
  looseOnlyEntries,
} from './library.ts';
import { COVER_SIZE_PX, coverPngBytes, } from './library-cover.ts';
import {
  addressOf,
  FEATURED_LYRICS_LINES,
  FEATURED_TRACK_RELATIVE_PATH,
  INVENTED_COMMENT,
  INVENTED_DATE,
  INVENTED_GENRE,
  INVENTED_ISRC_COUNTRY,
  INVENTED_LABEL,
  INVENTED_ORIGIN,
  isFeaturedEntry,
  isrcOf,
  metadataArguments,
  tagFields,
  titleWithoutNumber,
} from './library-tags.ts';

/**
 A field's value for a key, or an empty string when the entry has none.

 @param entry - the gallery entry

 @param key - tag key

 @returns the value or an empty string
 */
function fieldOf(
  entry: Parameters<typeof tagFields>[0],
  key: string,
): string {
  return tagFields(entry,)
    .find(function isKey(field,): boolean {
      return field.key === key;
    },)
    ?.value
    ?? '';
}

await describe({
  name: '',
  children: [
    describe({
      name: tagFields.name,
      children: [
        it({
          name: 'gives every gallery song the tags its invented name implies',
          fn: async () => {
            for (const entry of galleryEntries()) {
              expect(fieldOf(entry, 'TITLE',),).not.toBe('',);
              expect(fieldOf(entry, 'ARTIST',),).not.toBe('',);
              expect(fieldOf(entry, 'ALBUM',),).not.toBe('',);
              expect(fieldOf(entry, 'ALBUMARTIST',),).toBe(fieldOf(entry, 'ARTIST',),);
              expect(fieldOf(entry, 'TRACKNUMBER',),).not.toBe('',);
              expect(fieldOf(entry, 'TRACKTOTAL',),).not.toBe('',);
              expect(fieldOf(entry, 'DISCNUMBER',),).toBe('1',);
              expect(fieldOf(entry, 'DISCTOTAL',),).toBe('1',);
              expect(fieldOf(entry, 'DATE',),).toBe(INVENTED_DATE,);
              expect(fieldOf(entry, 'GENRE',),).toBe(INVENTED_GENRE,);
              expect(fieldOf(entry, 'COMPOSER',),).toBe(fieldOf(entry, 'ARTIST',),);
              expect(fieldOf(entry, 'LABEL',),).toBe(INVENTED_LABEL,);
              expect(fieldOf(entry, 'COMMENT',),).toBe(INVENTED_COMMENT,);
              expect(fieldOf(entry, 'URL',).startsWith(`${INVENTED_ORIGIN}/invented/`),).toBe(true,);
              expect(fieldOf(entry, 'ISRC',).startsWith(`${INVENTED_ISRC_COUNTRY}-`),).toBe(true,);
              expect(fieldOf(entry, 'REPLAYGAIN_TRACK_GAIN',).endsWith(' dB'),).toBe(true,);
              expect(fieldOf(entry, 'REPLAYGAIN_TRACK_PEAK',),).not.toBe('',);
              expect(fieldOf(entry, 'REPLAYGAIN_ALBUM_GAIN',).endsWith(' dB'),).toBe(true,);
              expect(fieldOf(entry, 'REPLAYGAIN_ALBUM_PEAK',),).not.toBe('',);
            }
          },
        },),
        it({
          name: 'writes the album track number of each numbered title into the Track tag',
          fn: async () => {
            for (const entry of galleryEntries()) {
              if (entry.folderSegments.length === 0)
                continue;
              expect(fieldOf(entry, 'TITLE',),).toBe(titleWithoutNumber(entry.title,),);
              expect(titleWithoutNumber(entry.title,).startsWith('0'),).toBe(false,);
              expect(titleWithoutNumber(entry.title,).startsWith('1'),).toBe(false,);
            }
          },
        },),
        it({
          name: 'numbers ISRCs uniquely across the library and keeps them invented',
          fn: async () => {
            const entries = galleryEntries();
            const numbers = entries.map(function isrcOfEntry(entry,) {
              return fieldOf(entry, 'ISRC',);
            },);
            expect(new Set(numbers,).size,).toBe(entries.length,);
            for (const number of numbers) {
              expect(number.startsWith('XX-000-24-'),).toBe(true,);
              expect(number.length,).toBe('XX-000-24-00001'.length,);
            }
          },
        },),
        it({
          name: 'puts every web address under example.org',
          fn: async () => {
            for (const entry of galleryEntries())
              expect(addressOf(entry,).startsWith('https://example.org/'),).toBe(true,);
          },
        },),
        it({
          name: 'gives the featured song the extra tags, four lyric lines and every folder song its own number',
          fn: async () => {
            const entries = galleryEntries();
            const featured = entries.find(function isFeatured(entry,): boolean {
              return isFeaturedEntry(entry,);
            },);
            expect(featured,).toBeDefined();
            if (featured === undefined)
              return;
            expect(featured.relativePath,).toBe(FEATURED_TRACK_RELATIVE_PATH,);
            expect(FEATURED_LYRICS_LINES.length,).toBe(4,);
            expect(fieldOf(featured, 'LYRICS',),).toBe(FEATURED_LYRICS_LINES.join('\n',),);
            expect(fieldOf(featured, 'TRACKNUMBER',),).toBe('3',);
            expect(fieldOf(featured, 'TRACKTOTAL',),).toBe('6',);
            for (const key of ['TITLESORT', 'ARTISTSORT', 'ALBUMSORT', 'LYRICIST', 'MOOD', 'CHAPTER001',]) {
              expect(fieldOf(featured, key,),).not.toBe('',);
            }
            for (const entry of entries) {
              if (isFeaturedEntry(entry,))
                continue;
              expect(fieldOf(entry, 'LYRICS',),).toBe('',);
              expect(fieldOf(entry, 'CHAPTER001',),).toBe('',);
            }
          },
        },),
        it({
          name: 'gives loose-only entries their own invented artist and album',
          fn: async () => {
            for (const entry of looseOnlyEntries()) {
              expect(fieldOf(entry, 'ARTIST',),).toBe('Open Road',);
              expect(fieldOf(entry, 'ALBUM',),).toBe('Loose Leaves',);
              expect(fieldOf(entry, 'TITLE',),).toBe(entry.title,);
            }
          },
        },),
        it({
          name: 'writes every field into ffmpeg metadata arguments in order',
          fn: async () => {
            const [entry,] = galleryEntries();
            if (entry === undefined)
              return;
            const args = metadataArguments(entry,);
            expect(args.slice(0, 2),).toEqual(['-metadata', `TITLE=${fieldOf(entry, 'TITLE',)}`,],);
            expect(args.length,).toBe(tagFields(entry,).length * 2,);
          },
        },),
      ],
    },),
    describe({
      name: coverPngBytes.name,
      children: [
        it({
          name: 'writes a square PNG signature, header and end chunk',
          fn: async () => {
            const png = await coverPngBytes();
            expect([...png.subarray(0, 8),],).toEqual([0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A,],);
            expect(COVER_SIZE_PX,).toBeGreaterThan(0,);
            const view = new DataView(png.buffer, png.byteOffset, png.byteLength);
            expect(view.getUint32(16,),).toBe(COVER_SIZE_PX,);
            expect(view.getUint32(20,),).toBe(COVER_SIZE_PX,);
            const endType = String.fromCodePoint(...png.subarray(-8, -4),);
            expect(endType,).toBe('IEND',);
          },
        },),
      ],
    },),
    describe({
      name: isrcOf.name,
      children: [
        it({
          name: 'pads the catalogue number to five digits',
          fn: async () => {
            expect(isrcOf({ catalogueIndex: 0, },),).toBe('XX-000-24-00001',);
            expect(isrcOf({ catalogueIndex: 61, },),).toBe('XX-000-24-00062',);
          },
        },),
      ],
    },),
  ],
},);
