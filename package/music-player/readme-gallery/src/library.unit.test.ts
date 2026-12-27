/**
 Tests for the invented gallery library: what its spec holds, the path each entry is written at, and the gain that
 reaches a track's own true peak.
 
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
  toneArguments,
  volumeFilter,
} from './library.ts';
import { titleWithoutNumber, } from './library-tags.ts';
import {
  FULL_SCALE_SINE_TRUE_PEAK_DB,
  SAMPLE_RATE,
  SHORTEST_NAME,
  SHORTEST_TRACK_TITLE,
  TRACK_EXTENSION,
} from './library-spec.data.ts';

await describe({
  name: '',
  children: [
    describe({
      name: galleryEntries.name,
      children: [
        it({
          name: 'writes every file under a path that ends in the track extension',
          fn: async () => {
            for (const entry of galleryEntries())
              expect(entry.relativePath.endsWith(`.${TRACK_EXTENSION}`,),).toBe(true,);
          },
        },),
        it({
          name: 'writes each file once',
          fn: async () => {
            const paths = galleryEntries()
              .map(function pathOf(entry,) {
                return entry.relativePath;
              },);
            expect(new Set(paths,).size,).toBe(paths.length,);
          },
        },),
        it({
          name: 'keeps artists across the Latin alphabet, so the letter list shows its letters',
          fn: async () => {
            const firstLetters = new Set(galleryEntries()
              .map(function artistOf(entry,) {
                return entry.relativePath.split('/',)[0] ?? '';
              },)
              .filter(function isLatin(name,): boolean {
                /**
                 First character of the name, which says whether the artist sorts into the Latin alphabet.
                 */
                const first = name.charAt(0,);
                return (first >= 'A') && (first <= 'Z');
              },)
              .map(function firstLetter(name,) {
                return name.charAt(0,);
              },),);
            expect(firstLetters.size,).toBeGreaterThanOrEqual(18,);
          },
        },),
        it({
          name: 'holds Japanese, Chinese and Korean folders and track titles',
          fn: async () => {
            const paths = galleryEntries()
              .map(function pathOf(entry,) {
                return entry.relativePath;
              },);
            expect(paths.some(function isJapanese(path,): boolean {
              return path.includes('青い港',);
            },),).toBe(true,);
            expect(paths.some(function isChinese(path,): boolean {
              return path.includes('月光小队',);
            },),).toBe(true,);
            expect(paths.some(function isKorean(path,): boolean {
              return path.includes('바다의 시간',);
            },),).toBe(true,);
          },
        },),
        it({
          name: 'holds a one-character folder and track and an extremely long pair',
          fn: async () => {
            const paths = galleryEntries()
              .map(function pathOf(entry,) {
                return entry.relativePath;
              },);
            expect(
              paths.filter(function isShortest(path,) {
                return path.startsWith(`${SHORTEST_NAME}/`,) && path.includes(SHORTEST_TRACK_TITLE,);
              },).length,
            ).toBe(1,);
            expect(paths.some(function isShortestName(path,) {
              return path === `${SHORTEST_NAME}/01 ${SHORTEST_TRACK_TITLE}.${TRACK_EXTENSION}`;
            },),).toBe(true,);
            const longest = paths.reduce(function longer(longestPath, path,) {
              return path.length > longestPath.length ? path : longestPath;
            },);
            expect(longest.split('/',)[0]?.length,).toBeGreaterThan(80,);
            expect(longest.split('/',)[1]?.length,).toBeGreaterThan(60,);
          },
        },),
        it({
          name: 'nests albums inside artists, so a folder holds folders',
          fn: async () => {
            const depths = new Set(galleryEntries()
              .map(function depthOf(entry,) {
                return entry.relativePath.split('/',).length;
              },),);
            expect(depths,).toContain(2,);
            expect(depths,).toContain(3,);
          },
        },),
        it({
          name: 'holds loose tracks at the root, at ordinary levels',
          fn: async () => {
            const loose = galleryEntries()
              .filter(function isLoose(entry,): boolean {
                return !entry.relativePath.includes('/',);
              },);
            expect(loose.length,).toBe(3,);
            for (const entry of loose)
              expect(entry.truePeakDb,).toBeGreaterThan(-9,);
          },
        },),
        it({
          name: 'varies durations and true peaks from track to track',
          fn: async () => {
            const entries = galleryEntries();
            expect(new Set(entries.map(function secondsOf(entry,) {
              return entry.seconds;
            },),).size,).toBeGreaterThan(30,);
            expect(new Set(entries.map(function peakOf(entry,) {
              return entry.truePeakDb;
            },),).size,).toBeGreaterThan(20,);
          },
        },),
        it({
          name: 'keeps every true peak below full scale and every track long enough to seek into',
          fn: async () => {
            for (const entry of galleryEntries()) {
              expect(entry.truePeakDb,).toBeLessThan(0,);
              expect(entry.seconds,).toBeGreaterThanOrEqual(90,);
            }
          },
        },),
        it({
          name: 'writes every tone at the library\'s own sample rate and frequency',
          fn: async () => {
            for (const entry of galleryEntries()) {
              expect(entry.frequency,).toBeGreaterThan(0,);
              expect(SAMPLE_RATE,).toBe(22_050,);
            }
          },
        },),
      ],
    },),
    describe({
      name: looseOnlyEntries.name,
      children: [
        it({
          name: 'puts every file at the root, so the Settings example track sits in no folder',
          fn: async () => {
            const entries = looseOnlyEntries();
            expect(entries.length,).toBeGreaterThanOrEqual(2,);
            for (const entry of entries)
              expect(entry.relativePath,).not.toContain('/',);
          },
        },),
      ],
    },),
    describe({
      name: volumeFilter.name,
      children: [
        it({
          name: 'gives a track the gain that lifts the source\'s own level to the track\'s true peak',
          fn: async () => {
            expect(volumeFilter({ truePeakDb: -1, },),)
              .toBe(`volume=${(-1 - FULL_SCALE_SINE_TRUE_PEAK_DB).toFixed(2,)}dB`,);
            expect(volumeFilter({ truePeakDb: -7, },),).toContain('volume=',);
          },
        },),
        it({
          name: 'lifts every track by the source level, which a real capture measured at -18.06 dBTP',
          fn: async () => {
            expect(FULL_SCALE_SINE_TRUE_PEAK_DB,).toBe(-18.06,);
            for (const entry of galleryEntries()) {
              const gain = Number(volumeFilter(entry,).replace('volume=', '',).replace('dB', '',),);
              expect(gain,).toBeCloseTo(entry.truePeakDb - FULL_SCALE_SINE_TRUE_PEAK_DB,);
            }
          },
        },),
      ],
    },),
    describe({
      name: toneArguments.name,
      children: [
        it({
          name: 'asks ffmpeg for a sine of the track\'s frequency, rate and length, filtered to its peak',
          fn: async () => {
            const [entry,] = galleryEntries();
            expect(entry,).toBeDefined();
            if (entry === undefined)
              return;
            const args = toneArguments({ entry, outputPath: '/out.flac', },);
            expect(args,).toContain(`sine=frequency=${String(entry.frequency,)}:sample_rate=${String(SAMPLE_RATE,)}:duration=${String(entry.seconds,)}`,);
            expect(args,).toContain(volumeFilter(entry,),);
            expect(args,).toContain('flac',);
            expect(args.at(-1,),).toBe('/out.flac',);
          },
        },),
        it({
          name: 'never prompts, so a run cannot wait on a question',
          fn: async () => {
            const [entry,] = galleryEntries();
            if (entry === undefined)
              return;
            expect(toneArguments({ entry, outputPath: '/out.flac', },),).toContain('-nostdin',);
          },
        },),
        it({
          name: 'writes the entry\'s invented tags into the file',
          fn: async () => {
            const [entry,] = galleryEntries();
            if (entry === undefined)
              return;
            const args = toneArguments({ entry, outputPath: '/out.flac', },);
            expect(args,).toContain('-metadata',);
            expect(args,).toContain(`TITLE=${titleWithoutNumber(entry.title,)}`,);
            expect(args,).toContain('LABEL=Example Lane Recordings',);
          },
        },),
        it({
          name: 'embeds a cover picture only when one is given',
          fn: async () => {
            const entries = galleryEntries();
            const featured = entries.find(function isFeatured(entry,) {
              return entry.relativePath === 'Aster Vale/Salt Garden/03 Paper Lanterns.flac';
            },);
            if (featured === undefined)
              return;
            const withPicture = toneArguments({ entry: featured, outputPath: '/out.flac', picturePath: '/cover.png', },);
            expect(withPicture,).toContain('/cover.png',);
            expect(withPicture,).toContain('attached_pic',);
            expect(withPicture,).toContain('0:a:0',);
            expect(withPicture,).toContain('1:v:0',);
            expect(withPicture.some(function isLyrics(argument,): boolean {
              return argument.startsWith('LYRICS=Paper lanterns over the salt garden,',);
            },),).toBe(true,);
            const withoutPicture = toneArguments({ entry: featured, outputPath: '/out.flac', },);
            expect(withoutPicture,).not.toContain('/cover.png',);
            expect(withoutPicture,).not.toContain('attached_pic',);
          },
        },),
      ],
    },),
  ],
},);
