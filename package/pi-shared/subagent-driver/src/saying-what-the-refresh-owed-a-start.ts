/**
 The lines a start's refresh of the built Pi plugins owed a reader, printed as the refresh says them and kept beside the run, because a
 batch entry that succeeded keeps nothing of what its start printed.

 A start asks the refresh twice: once before it makes the worktree, and once just before its unit starts
 (`./start-pi-run-in-a-worktree.ts`). The lines of both answers belong to one run, so one of these collects them in order, prints each as
 it arrives, and writes what it has to `<run folder>/pi-plugins-refresh.txt` once the folder is the run's own.

 @module
 */

import {
  mkdir,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

//region Constants

/**
 The file, in a run's folder, that keeps every line the refresh owed a reader.
 */
export const PI_PLUGINS_REFRESH_FILE_NAME = 'pi-plugins-refresh.txt';

//endregion Constants

//region The lines of one start

/**
 The lines one start's refresh owed, which prints them as they arrive and writes them beside the run.
 */
export type RefreshLinesOfAStart = {
  /**
   Takes the lines of one answer, printing each and keeping it for the file.
   */
  readonly keep: (lines: readonly string[]) => void;

  /**
   Writes every line taken so far to the run folder, and removes a file an earlier attempt with the same folder left when this start
   owes none.
   */
  readonly writeTo: (runFolder: string) => Promise<void>;
};

/**
 Makes the collector of one start's refresh lines.

 @param report - where each line is printed as the refresh answers it

 @returns the collector, which prints on `keep` and writes on `writeTo`

 @example
 ```ts
 const refreshLines = refreshLinesOfAStart({ report: console.error, },);
 ```
 */
export function refreshLinesOfAStart({ report, }: {
  readonly report: (line: string) => void;
},): RefreshLinesOfAStart {
  /**
   Every line this start's refresh owed a reader, in the order it said them.
   */
  const lines: string[] = [];
  return {
    keep: function keep(input: readonly string[],): void {
      for (const line of input) {
        lines.push(line,);
        report(line,);
      }
    },
    writeTo: async function writeTo(runFolder: string,): Promise<void> {
      /**
       The file this run keeps the lines in.
       */
      const file = join(
        runFolder,
        PI_PLUGINS_REFRESH_FILE_NAME,
      );
      if (lines.length === 0) {
        await rm(
          file,
          { force: true, },
        );
        return;
      }
      await mkdir(
        runFolder,
        { recursive: true, },
      );
      await writeFile(
        file,
        `${lines.join('\n',)}\n`,
        'utf8',
      );
    },
  };
}

//endregion The lines of one start
