/**
 The one check that keeps two rounds off one file: no two briefs of a file name one file unless the later one waits for the earlier.

 Two rounds that change one file write it at the same time, and the second writes over what the first wrote. A brief that waits is
 started only after the round it waits for has merged (the section "Held batches" of `README.md`), so a later brief that names the
 earlier one in its `waits_for` is safe, and one that does not is refused.

 A file that fails this check writes nothing at all: the command that reads a file of briefs checks the whole file before it writes
 its first prompt.

 @module
 */

import { briefNamedInALine, } from './lines-a-refused-brief-gets.ts';
import type { Brief, } from './values-a-brief-carries.ts';

/**
 Reads the lines the briefs of a file get for naming one file without waiting for each other.

 @param briefs - the briefs of the file, in its order

 @param file - the file of briefs, which every line names

 @returns one line per file two briefs name and the later does not wait for the earlier

 @example
 ```ts
 const lines = problemsOfTwoBriefsOnOneFile({ briefs, file: 'b.json', });
 ```
 */
export function problemsOfTwoBriefsOnOneFile({
  briefs,
  file,
}: {
  readonly briefs: readonly Brief[];
  readonly file: string;
}): readonly string[] {
  /**
   The lines each later brief gets for a file it shares.
   */
  const problems: string[] = [];
  briefs.forEach(function checkOne(
    later,
    laterIndex,
  ) {
    briefs.slice(
      0,
      laterIndex,
    )
      .forEach(function checkAgainst(
        earlier,
        earlierIndex,
      ) {
        if (later.waitsFor
          .includes(earlier.name,)) {
          return;
        }
        for (const path of later.files) {
          if (!earlier.files
            .includes(path,)) {
            continue;
          }
          problems.push(
            `${file}: ${briefNamedInALine({
              index: laterIndex,
              name: later.name,
            },)} names ${path}, which ${briefNamedInALine({
              index: earlierIndex,
              name: earlier.name,
            },)} also names, and it does not wait for ${earlier.name}. The later round must wait for the earlier one, so two rounds stay off one file.`,
          );
        }
      },);
  },);
  return problems;
}
