#!/usr/bin/env node
/**
 The package's command: `library`, `capture`, `capture-android` or `avif`, run through Pants as the package's own
 tasks do.

 Each command's code is imported only when that command is asked for, so the message naming the words, an unknown
 word and a refused option load none of it. The logger is shared by every call; its entry loads the four default
 sinks (console, file and the two web storages) with their helpers.

 @example
 ```ts
 // pants --no-pantsd run //package/music-player/readme-gallery:capture.android
 ```

 @packageDocumentation
 */

import { parseArgs, } from 'node:util';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import { pathExists, } from '@monochromatic-dev/music-player-desktop-e2e/ts/files.ts';
import { CheckFailureError, } from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';

import {
  missingPrograms,
  PROGRAMS,
} from './programs.ts';
import { galleryPaths, } from './gallery-paths.ts';
import { join, } from 'node:path';

/**
 Exit status of a command that could not do its work.
 */
const FAILURE_EXIT = 1;

/**
 The commands this program runs.
 */
const COMMANDS = [
  'library',
  'capture',
  'capture-android',
  'avif',
] as const;

/**
 One command of this program.
 */
type Command = typeof COMMANDS[number];

/**
 Tells whether a word names a command.

 @param word - the first command-line word

 @returns whether it is one of the commands

 @example
 ```ts
 isCommand('library',); // true
 ```
 */
function isCommand(word: string,): word is Command {
  return (COMMANDS as readonly string[]).includes(word,);
}

/**
 Runs one command and reports what it needs when a program is missing.

 @param command - which command

 @param only - a session label or image name to narrow the command to, or the empty string

 @throws CheckFailureError when a program the command needs is missing

 @example
 ```ts
 await runCommandByName({ command: 'library', only: '', },);
 ```
 */
async function runCommandByName(
  {
    command,
    only,
  }: {
    readonly command: Command;
    readonly only: string;
  },
): Promise<void> {
  /**
   Tagged logger naming the command.
   */
  const rl = tagged({
    tag: runCommandByName.name,
    l: logger,
  },);
  if (command === 'capture') {
    /**
     The desktop capture command's runner, imported only when the capture command is asked for; it sets up the private
     environment before checking or starting any program.
     */
    const { runCapture, } = await import('./capture-command.ts');
    await runCapture({ only, },);
    return;
  }
  /**
   The programs each command other than the desktop capture runs, named before the command starts rather than when it
   fails.
   */
  const programsByCommand: Readonly<Record<Exclude<Command, 'capture'>, readonly string[]>> = {
    library: [PROGRAMS.ffmpeg,],
    'capture-android': [
      PROGRAMS.magick,
      PROGRAMS.adb,
      PROGRAMS.monochromaticLint,
    ],
    avif: [
      PROGRAMS.avifenc,
      PROGRAMS.avifdec,
      PROGRAMS.ssimulacra2,
      PROGRAMS.magick,
      PROGRAMS.monochromaticLint,
    ],
  };
  /**
   The programs this command runs.
   */
  const needed = programsByCommand[command];
  /**
   The programs this machine cannot start.
   */
  const missing = await missingPrograms(needed,);
  if (missing.length > 0)
    throw new CheckFailureError(
      `this machine cannot start ${missing.join(', ',)}. ${  {
        avif: `Install ${PROGRAMS.ssimulacra2} and ${PROGRAMS.monochromaticLint} with "pants --no-pantsd run //:chromapm.install" `
          + '(the lock\'s "cargo:ssimulacra2_rs" row and the linter\'s own row) and the encoder and decoder with the '
          + 'system libavif package.',
        'capture-android': 'Install ImageMagick with the system package manager, the Android SDK with '
          + `"pants --no-pantsd export-codegen //:prepare.android", and ${PROGRAMS.monochromaticLint} with "pants --no-pantsd run //:chromapm.install".`,
        library: 'Install ffmpeg with the system package manager.',
      }[command]}`,
    );

  if (command === 'library') {
    /**
     The library command's runner, imported only when the library command is asked for.
     */
    const { runLibrary, } = await import('./library.ts');
    await runLibrary();
    return;
  }
  if (command === 'capture-android') {
    /**
     The Android capture command's runner, imported only when the capture-android command is asked for.
     */
    const { runAndroidCapture, } = await import('./android/capture-command.ts');
    await runAndroidCapture({ only, },);
    return;
  }
  /**
   The AVIF command's runner, imported only when the AVIF command is asked for.
   */
  const { runAvif, } = await import('./avif-run.ts');
  await runAvif({ only, },);
}

/**
 The program's entry point: reads the command and its options, runs it, and reports what is missing.

 @param argv - the command-line words after the program's own name

 @returns the exit status

 @example
 ```ts
 process.exitCode = await main({ argv: ['capture', '--only', 'narrow-light'], },);
 ```
 */
export async function main({ argv, }: { readonly argv: readonly string[] },): Promise<number> {
  /**
   Tagged logger naming the program.
   */
  const rl = tagged({
    tag: main.name,
    l: logger,
  },);
  try {
    /**
     The options the program takes.
     */
    const {
      positionals,
      values,
    } = parseArgs({
      allowPositionals: true,
      args: [...argv,],
      options: { only: { type: 'string', }, },
    },);
    /**
     The command word, which every call must carry.
     */
    const [word,] = positionals;
    if ((word === undefined) || (!isCommand(word,)))
      throw new CheckFailureError(
        `the first word must be one of ${COMMANDS.join(', ',)}; it was ${word ?? 'nothing'}`,
      );
    /**
     What the command is narrowed to, which the capture and AVIF commands take.
     */
    const only = values.only ?? '';
    /**
     The paths the commands use.
     */
    const paths = galleryPaths();
    /**
     Whether the record the command reads is there.
     */
    const recordIsThere = await pathExists(paths.capturesRecord,);
    if (commandNeedsCaptureRecord(word,) && (!recordIsThere))
      throw new CheckFailureError(
        `${paths.capturesRecord} is not there; run the capture before the AVIF search`,
      );
    if (word === 'avif') {
      /**
       The AVIF command's missing-image check and the two directory names it reads, imported only when that command
       is asked for.
       */
      const [
        {
          missingAndroidCaptures,
          missingCaptures,
        },
        { PNG_DIRECTORY, },
        { ANDROID_PNG_DIRECTORY, },
      ] = await Promise.all([
        import('./missing.ts'),
        import('./capture-run.ts'),
        import('./android/paths.ts'),
      ],);
      /**
       The promised PNGs of each half that are missing, which make the search report a hole instead of a settings
       answer.
       */
      const missing = [
        ...await missingCaptures(join(
          paths.buildRoot,
          PNG_DIRECTORY,
        ),),
        ...await missingAndroidCaptures(join(
          paths.buildRoot,
          ANDROID_PNG_DIRECTORY,
        ),),
      ];
      if (missing.length > 0)
        rl.warn(`the capture is missing ${String(missing.length,)} of the promised images: ${missing.join(', ',)}`,);
    }
    await runCommandByName({
      command: word,
      only,
    },);
    return 0;
  }
  catch (error: unknown) {
    rl.error(caughtValueText(error,),);
    return FAILURE_EXIT;
  }
}

/**
 Tells whether a command reads the record the capture writes.

 @param command - which command

 @returns whether the command needs the capture to have run

 @example
 ```ts
 commandNeedsCaptureRecord('avif',); // true
 ```
 */
export function commandNeedsCaptureRecord(command: Command,): boolean {
  return command === 'avif';
}

process.exitCode = await main({ argv: process.argv
  .slice(2,), },);
