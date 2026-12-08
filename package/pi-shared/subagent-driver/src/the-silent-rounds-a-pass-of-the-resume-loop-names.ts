/**
 The running rounds one pass of the resume loop names: each one whose feed has not been written for more than forty-five minutes,
 named once in the file the caller gave, and never again.

 The file is the loop's own record and its format is the script's, so a round the file already names is never named again however
 many passes see its silence. The time is the caller's own clock reading, never a round figure.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  nameASilentRound,
  roundIsNamedIn,
  silentRoundLineOf,
  silentRoundsFileTextOf,
  silentRoundsOf,
} from './a-pass-of-the-resume-loop.ts';
import type { PassSettings, } from './the-commands-a-pass-of-the-resume-loop-starts.ts';
import { isoSecondsOf, } from './the-clock-a-reading-carries.ts';

//region The rounds whose feed fell silent

/**
 Names every running round whose feed has been silent for more than the loop's mark in the caller's file, one line each and never
 twice.

 The file is read once a pass and the rounds named there are read from it, so a round the file already names is never named again
 however many passes see its silence. A file that cannot be written is one line and the next round is still named: one folder that
 refuses a write must not keep every other silent round from being recorded.

 @param settings - the commands, the folders and the lines of this pass

 @example
 ```ts
 await nameTheSilentRounds({ settings },);
 ```
 */
export async function nameTheSilentRounds({ settings, }: { readonly settings: PassSettings },): Promise<void> {
  /**
   What the service manager and the runs folder answered.
   */
  const read = await silentRoundsOf({
    run: settings.run,
    runsFolder: settings.runsFolder,
    now: Date.now,
  },);
  if (read.said !== undefined) {
    settings.write(`${isoSecondsOf(new Date(),)} ${read.said}, so this pass names the silent round(s) it could read and no other`,);
  }
  /**
   The file's own record of the rounds already named.
   */
  const named = await silentRoundsFileTextOf({ file: settings.silentRoundsFile, },);
  /* oxlint-disable eslint/no-await-in-loop -- one round is named, then the next, and each append must land before this pass
     says the line, so the file never holds a round this pass has not recorded; the rounds are a handful and the wait is a write. */
  for (const round of read.rounds) {
    if (roundIsNamedIn({
      text: named,
      name: round.name,
    },)) {
      continue;
    }
    /**
     The line this round is named by.
     */
    const line = silentRoundLineOf({
      at: new Date(),
      silenceSeconds: round.silenceSeconds,
      name: round.name,
    },);
    try {
      await nameASilentRound({
        file: settings.silentRoundsFile,
        line,
      },);
    }
    catch (error) {
      settings.write(`${isoSecondsOf(new Date(),)} the silent round ${round.name} could not be named in ${settings.silentRoundsFile} (${caughtValueText(error,)})`,);
      continue;
    }
    settings.write(line,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

//endregion The rounds whose feed fell silent
