/**
 Writing the invented gallery library to disk: one generated FLAC tone per entry of `library-spec.ts`.

 The tones are made by `ffmpeg`'s `sine` source, which is on every machine this repository's desktop runner already
 needs, and the gain that reaches a target true peak is the target itself, because a sine at full scale reads 0 dBTP
 (`FULL_SCALE_SINE_TRUE_PEAK_DB`). The writer prints nothing: `runLibrary` reports what it wrote.

 @example
 ```ts
 import { buildLibrary, } from './library.ts';
 import { galleryEntries, } from './library-spec.ts';

 const files = await buildLibrary({ root: '/work/library', entries: galleryEntries(), },);
 ```

 @packageDocumentation
 */

import {
  mkdir,
  unlink,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import { runCommand, } from '@monochromatic-dev/music-player-desktop-e2e/ts/command.ts';
import { CheckFailureError, } from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';

import {
  LIBRARY_DIRECTORY,
  LOOSE_LIBRARY_DIRECTORY,
} from './capture-run.ts';
import { galleryPaths, } from './gallery-paths.ts';
import {
  coverPngBytes,
  isFeaturedEntry,
  metadataArguments,
} from './library-tags.ts';
import {
  FULL_SCALE_SINE_TRUE_PEAK_DB,
  GALLERY_FOLDERS,
  GALLERY_LOOSE_TRACKS,
  type GalleryEntry,
  LOOSE_ONLY_TRACKS,
  SAMPLE_RATE,
  TRACK_EXTENSION,
} from './library-spec.data.ts';

/**
 Channels of every generated tone. One, because the gallery shows no stereo behaviour and a mono file is half the
 size on disk and in the app's decode.
 */
export const CHANNELS = 1;

/**
 Milliseconds after which one `ffmpeg` run is killed. The longest tone of the library is a few hundred seconds at
 22 050 Hz, which `ffmpeg` writes in well under a second on this machine; the bound is there for a stalled write, not
 for a slow tone.
 */
export const FFMPEG_TIMEOUT_MS = 120_000;

/**
 The programs the writer runs, by name or path. A test passes stand-ins here.
 */
export type LibraryTools = {
  /**
   The `ffmpeg` to run.
   */
  readonly ffmpeg: string;
};

/**
 The tools a run uses when it is given none.
 */
export const DEFAULT_LIBRARY_TOOLS: LibraryTools = { ffmpeg: 'ffmpeg', };

/**
 The filter that sets a tone's level: a `volume` filter in decibels.

 The gain is the target true peak minus the level the `sine` source writes at, which is -18.06 dBTP
 (`FULL_SCALE_SINE_TRUE_PEAK_DB`), so a track the gallery wants at -1.0 dBTP gets +17.06 dB. Measured on 2026-12-03: a
 gain of the target alone read 18.06 dB low in the app's peak column.

 @param entry - the track, whose target true peak is in dBTP

 @returns the filter expression

 @example
 ```ts
 volumeFilter({ truePeakDb: -1, },); // 'volume=-1dB'
 ```
 */
export function volumeFilter(entry: { readonly truePeakDb: number },): string {
  /**
   Gain that takes a full-scale sine to the entry's true peak.
   */
  const gainDb = entry.truePeakDb - FULL_SCALE_SINE_TRUE_PEAK_DB;
  return `volume=${String(gainDb,)}dB`;
}

/**
 The `ffmpeg` argument vector that writes one entry of the library.

 @param entry - the track to write, which holds its length, level and frequency

 @param outputPath - the file to write

 @returns the arguments, in order

 @example
 ```ts
 const args = toneArguments({ entry, outputPath: '/work/library/Amber Hour.flac', },);
 ```
 */
export function toneArguments(
  {
    entry,
    outputPath,
    picturePath,
  }: {
    readonly entry: GalleryEntry;
    readonly outputPath: string;
    readonly picturePath?: string;
  },
): readonly string[] {
  return [
    '-nostdin',
    '-v',
    'error',
    '-y',
    '-f',
    'lavfi',
    '-i',
    `sine=frequency=${String(entry.frequency,)}:sample_rate=${String(SAMPLE_RATE,)}:duration=${String(entry.seconds,)}`,
    ...picturePath === undefined
      ? []
      : [
        '-i',
        picturePath,
        '-map',
        '0:a:0',
        '-map',
        '1:v:0',
      ],
    '-af',
    volumeFilter(entry,),
    '-ac',
    String(CHANNELS,),
    ...metadataArguments(entry,),
    '-c:a',
    'flac',
    ...picturePath === undefined
      ? []
      : [
        '-c:v',
        'png',
        '-disposition:v:0',
        'attached_pic',
        '-metadata:s:v:0',
        'title=Front cover',
        '-metadata:s:v:0',
        'comment=Cover (front)',
        '-metadata:s:v:0',
        'mimetype=image/png',
      ],
    outputPath,
  ];
}

/**
 Writes every entry of a library below one root, creating each folder on the way.

 @param root - directory the library's root becomes; it is created when absent

 @param entries - the files to write, each with the path it belongs at below the root

 @param tools - the programs to run

 @returns the absolute paths written, in the order given

 @throws CheckFailureError when `ffmpeg` fails on a file, naming the file and what it printed

 @example
 ```ts
 const files = await buildLibrary({ root: '/work/library', entries: galleryEntries(), },);
 ```
 */
export async function buildLibrary(
  {
    root,
    entries,
    tools = DEFAULT_LIBRARY_TOOLS,
  }: {
    readonly entries: readonly GalleryEntry[];
    readonly root: string;
    readonly tools?: LibraryTools;
  },
): Promise<readonly string[]> {
  /**
   Tagged logger naming the writer.
   */
  const rl = tagged({
    tag: buildLibrary.name,
    l: logger,
  },);

  /**
   Absolute paths of the files written.
   */
  const written: string[] = [];
  /**
   Whether any entry needs the plain invented cover picture.
   */
  const needsCover = entries.some(isFeaturedEntry,);
  /**
   The cover file beside the library root, outside the folder the app reads as its library.
   */
  const coverPath = join(
    dirname(root,),
    `${basename(root,)}-cover.png`,
  );
  if (needsCover) {
    await mkdir(
      dirname(coverPath,),
      { recursive: true, },
    );
    await writeFile(
      coverPath,
      coverPngBytes(),
    );
  }
  try {
    for (const entry of entries) {
      /**
       The file this entry belongs at.
       */
      const outputPath = join(
        root,
        entry.relativePath,
      );
      // oxlint-disable-next-line eslint/no-await-in-loop -- one ffmpeg at a time keeps the run a single capped job
      await mkdir(
        dirname(outputPath,),
        { recursive: true, },
      );
      /**
       What the encoder printed and how it ended.
       */
      // oxlint-disable-next-line eslint/no-await-in-loop -- one ffmpeg at a time keeps the run a single capped job
      const result = await runCommand({
        command: tools.ffmpeg,
        args: toneArguments({
          entry,
          outputPath,
          ...needsCover && isFeaturedEntry(entry,) ? { picturePath: coverPath, } : {},
        },),
        timeoutMs: FFMPEG_TIMEOUT_MS,
      },);
      if (result.status !== 0)
        throw new CheckFailureError(
          `${tools.ffmpeg} failed with status ${String(result.status,)} on ${entry.relativePath}: ${result.stderr}`,
        );
      rl.debug(`wrote ${entry.relativePath}`,);
      written.push(outputPath,);
    }
  } finally {
    if (needsCover) {
      await unlink(coverPath,)
        .catch(function ignoreMissing(error: unknown,) {
          rl.debug(`cover cleanup left ${caughtValueText(error,)}`,);
        },);
    }
  }
  rl.info(`wrote ${String(written.length,)} tones below ${root}`,);
  return written;
}

/**
 Joins a folder path with a track title into the file's path below the library root.

 @param segments - folder path below the root, empty for a loose track

 @param title - track title

 @returns the relative path, ending in the track extension

 @example
 ```ts
 trackPath({ segments: ['Aster Vale',], title: '01 Open Window', },); // 'Aster Vale/01 Open Window.flac'
 ```
 */
export function trackPath(
  {
    segments,
    title,
  }: {
    readonly segments: readonly string[];
    readonly title: string;
  },
): string {
  return [
    ...segments,
    `${title}.${TRACK_EXTENSION}`,
  ].join('/',);
}

/**
 Every file of the gallery library: each folder's tracks, then the loose ones, in the order the writer creates them.

 @returns the entries, each with the path it is written at

 @example
 ```ts
 galleryEntries().filter(function isLoose(entry,) { return !entry.relativePath.includes('/'); },);
 ```
 */
export function galleryEntries(): readonly GalleryEntry[] {
  /**
   Tracks of the folders, each with its folder path and album position.
   */
  const inFolders = GALLERY_FOLDERS.flatMap(function entriesOf(folder,) {
    return folder.tracks
      .map(function entryOf(
        track,
        index,
      ) {
        return {
          ...track,
          folderSegments: folder.segments,
          relativePath: trackPath({
            segments: folder.segments,
            title: track.title,
          },),
          trackNumber: index + 1,
          trackTotal: folder.tracks.length,
        };
      },);
  },);

  /**
   Tracks at the root, numbered as one loose group.
   */
  const loose = GALLERY_LOOSE_TRACKS.map(function entryOf(
    track,
    index,
  ) {
    return {
      ...track,
      folderSegments: [],
      relativePath: trackPath({
        segments: [],
        title: track.title,
      },),
      trackNumber: index + 1,
      trackTotal: GALLERY_LOOSE_TRACKS.length,
    };
  },);

  return [
    ...inFolders,
    ...loose,
  ].map(function indexed(entry, index,) {
    return {
      ...entry,
      catalogueIndex: index,
    };
  },);
}

/**
 Every file of the loose-only library, all of them at its root.

 @returns the entries, each with the path it is written at

 @example
 ```ts
 looseOnlyEntries().every(function isLoose(entry,) { return !entry.relativePath.includes('/'); },); // true
 ```
 */
export function looseOnlyEntries(): readonly GalleryEntry[] {
  return LOOSE_ONLY_TRACKS.map(function entryOf(
    track,
    index,
  ) {
    return {
      ...track,
      catalogueIndex: index,
      folderSegments: [],
      relativePath: trackPath({
        segments: [],
        title: track.title,
      },),
      trackNumber: index + 1,
      trackTotal: LOOSE_ONLY_TRACKS.length,
    };
  },);
}

/**
 Writes the invented library: the gallery library and the loose-only library the template editor capture needs.

 @throws CheckFailureError when `ffmpeg` fails on a file

 @example
 ```ts
 await runLibrary();
 ```
 */
export async function runLibrary(): Promise<void> {
  /**
   Tagged logger naming the command.
   */
  const rl = tagged({
    tag: runLibrary.name,
    l: logger,
  },);
  /**
   The paths this command writes.
   */
  const paths = galleryPaths();
  /**
   The gallery library's files, written one at a time.
   */
  const gallery = await buildLibrary({
    entries: galleryEntries(),
    root: join(
      paths.scratchRoot,
      LIBRARY_DIRECTORY,
    ),
  },);
  /**
   The loose-only library's files.
   */
  const loose = await buildLibrary({
    entries: looseOnlyEntries(),
    root: join(
      paths.scratchRoot,
      LOOSE_LIBRARY_DIRECTORY,
    ),
  },);
  rl.info(`wrote ${String(gallery.length,)} gallery tones and ${String(loose.length,)} loose ones`,);
}
