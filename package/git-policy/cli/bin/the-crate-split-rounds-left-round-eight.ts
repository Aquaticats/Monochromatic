/**
 Round 8 of the crate split, `refactor/git-policy-cli-split-byte-tests`: debt ledger item 12, the copied byte tests.

 The round ends when the crate's one-line byte tests are calls of one shared file, and the plan decided two things that a
 count of files cannot hold on its own
 (`doc/planning/cli-git-source-layout-target-tree.md`, section "Round 8, the byte tests: three decisions taken ahead of its
 brief"):

 - "the program's files call the shared tests, and a site in a lifted library keeps its own line";
 - "The two published names `is_slash` stay published, each as one line that calls the shared test, because taking a name
   out of the published list is a change of the release's surface that this item does not ask for."

 So a declaration of one of the eight names counts against this round's done unless it is one of three kinds, and the line
 says how many of each kind it found:

 - the one shared file, which declares at least the four bodies (`*byte == 0`, `b'\n'`, `b'/'`, `b' '`);
 - a published name's one line: the release publishes the function, its module path and name are a line of
   `source_guard/items_nameable_from_outside_release.txt`, and its body is exactly one expression that calls a function of
   the shared file with the declaration's own argument;
 - a library's own copy: the placement gives the file a library the plan lifts, which after its lift cannot call a file of
   the program.

 Everything else counts, by file. A published name with a body of its own counts, and so does a one-line call of a function
 the release does not publish. A site in a lifted library keeps its own line, because the plan's section "What the split's
 command reads once a library has left the crate" says round 8 does not follow the files into the lifted packages.

 The reading is the crate's own. A declaration inside a comment or a text literal is a declaration to it, as it is to the
 count this round has always taken, and it answers no call, so such text cannot hide a copy.

 The three kinds, and why each is excused, are in
 `package/git-policy/cli/doc/the-round-8-line-the-three-kinds-of-declaration-it-excuses-2026-12-08.md`.
 */

import { firstFew, } from './the-crate-split-rounds-left-lines.ts';

import type {
  CrateSources,
  RoundReading,
} from './the-crate-split-rounds-left-reading.ts';

import {
  byteTestReadingOf,
  publishedClause,
  libraryClause,
  sharedClause,
} from './the-crate-split-rounds-left-round-eight-the-byte-test-reading.ts';

/**
 The line round 8 answers for one tree.

 @param root - repository root the reason names a file against

 @param sources - the crate's sources, read once for every predicate

 @returns the reading, done when the one shared file holds the tests and no other declaration counts against it

 @example
 ```ts
 const reading = await roundEight({ root: '/repo', sources });
 ```
 */
export async function roundEight({
  root,
  sources,
}: {
  readonly root: string;
  readonly sources: CrateSources;
},): Promise<RoundReading> {
  /**
   What the crate's declarations are, sorted into the kinds of excuse.
   */
  const reading = await byteTestReadingOf({
    root,
    sources,
  },);
  /**
   Whether every declaration is one of the three kinds, and the shared home stands.
   */
  const done = (reading.shared !== undefined) && (reading.counting
    .length
    === 0);
  /**
   The files the declarations that count stand in, each named once.
   */
  const countingFiles = [...new Set(reading.counting
    .map(function fileOf(one) {
      return one.file;
    },),),];
  /**
   The clauses the line prints after the count of declarations, each refusal among them.
   */
  const clauses = [
    sharedClause({ reading, },),
    publishedClause({ excused: reading.published, },),
    libraryClause({ excused: reading.library, },),
    ...(reading.publishedProblem === undefined
      ? []
      : [`the list of published names could not be read: ${reading.publishedProblem}`]),
    ...(reading.liftedProblem === undefined
      ? []
      : [`the placement data could not be read: ${reading.liftedProblem}`]),
  ];
  return {
    number: 8,
    round: 'split-byte-tests',
    done,
    read: {
      count: sources.sources
        .length,
      noun: 'source files',
    },
    reason: done
      ? clauses.join('; ',)
      : `${
        String(reading.declarations,)
      } declarations of a byte test stand in ${String(reading.files,)} files; ${clauses.join('; ',)}; ${
        String(reading.counting
          .length,)
      } count against done, in ${String(countingFiles.length,)} ${
        countingFiles.length === 1 ? 'file' : 'files'
      }: ${firstFew(countingFiles,)}`,
  };
}

//endregion The line one reading prints
