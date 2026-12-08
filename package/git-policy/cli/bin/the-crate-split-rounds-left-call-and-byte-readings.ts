/**
 Rounds 4 and 8 of the crate split, read out of the crate's own code: the call shapes step 4 left, and the byte tests
 debt ledger item 12 counts a hundred definitions of.
 */
import { basename, } from 'node:path';

import {
  byteTestDeclarations,
  declaresAType,
  writesField,
  writesParameter,
} from './the-crate-split-rounds-left-code-scans.ts';
import {
  firstFew,
  linesOf,
  nameInTree,
} from './the-crate-split-rounds-left-lines.ts';
import type {
  CrateSources,
  RoundReading,
} from './the-crate-split-rounds-left-reading.ts';

/**
 One shape step 4's call changes left in the tree, read as the line that declares it.
 */
type CallShape = {
  /**
   What the line calls it, which a not-done reading names.
   */
  readonly name: string;
  /**
   Whether one line of the crate declares it.
   */
  readonly declaredBy: (line: string,) => boolean;
};

/**
 The four shapes round 4 counts.

 The fifth change, the after-stop action a caller builds, is a parameter shape with no name of its own in the tree; the
 reading's reason says so rather than letting a reader take it for a reading of all five.
 */
const CALL_SHAPES: readonly CallShape[] = [
  {
    name: 'Finished',
    declaredBy: function finished(line): boolean {
      return declaresAType({
        line,
        names: ['Finished',],
      },);
    },
  },
  {
    name: 'NextCommand',
    declaredBy: function nextCommand(line): boolean {
      return declaresAType({
        line,
        names: ['NextCommand',],
      },);
    },
  },
  {
    name: 'the settings and attributes paths',
    declaredBy: function paths(line): boolean {
      return writesParameter({
        line,
        name: 'system_attributes',
      },);
    },
  },
  {
    name: 'the step record on the Git context',
    declaredBy: function stepRecord(line): boolean {
      return writesField({
        line,
        field: 'step_record',
        type: 'CurrentStepRecord',
      },);
    },
  },
];

/**
 How many of those names one file must declare to be the shared home item 12 asks for: one test for each of the four
 bodies (`*byte == 0`, `b'\n'`, `b'/'`, `b' '`).
 */
const BYTE_TESTS = 4;

/**
 Round 4, `refactor/git-policy-cli-split-call-changes`: step 4's call changes.

 @param sources - the crate's sources, read once for every predicate

 @returns the reading, done when each named shape is declared in the crate's code

 @example
 ```ts
 const reading = roundFour({ sources });
 ```
 */
export function roundFour({
  sources,
}: {
  readonly sources: CrateSources;
},): RoundReading {
  /**
   The shapes no source file declares, which is what a not-done reading lists.
   */
  const absent = CALL_SHAPES.filter(function missing(shape) {
    for (const text of sources.texts
      .values()) {
      for (const line of linesOf({ text, },)) {
        if (shape.declaredBy(line,))
          return false;
      }
    }
    return true;
  },);
  return {
    number: 4,
    round: 'split-call-changes',
    done: absent.length === 0,
    read: {
      count: sources.sources
        .length,
      noun: 'source files',
    },
    reason: absent.length === 0
      ? `${String(CALL_SHAPES.length,)} call shapes are declared; the after-stop action is a parameter shape this `
        + 'reading cannot name'
      : `${String(absent.length,)} of ${String(CALL_SHAPES.length,)} call shapes are absent: ${
        absent.map(function nameOf(shape) {
          return shape.name;
        },)
          .join(', ',)
      }`,
  };
}

/**
 Round 8, `refactor/git-policy-cli-split-byte-tests`: debt ledger item 12, the copied byte tests.

 Done when exactly one file declares any of the eight names and that file declares at least the four bodies, which is the
 one shared home the item asks for. A copy left in a second file is a finding whether the shared home exists or not.

 @param root - repository root, which the reason names a file against

 @param sources - the crate's sources, read once for every predicate

 @returns the reading

 @example
 ```ts
 const reading = roundEight({ root: '/repo', sources });
 ```
 */
export function roundEight({
  root,
  sources,
}: {
  readonly root: string;
  readonly sources: CrateSources;
},): RoundReading {
  /**
   Each file that declares one of the names, and how many declarations it holds.
   */
  const declaring = new Map<string, number>();
  for (const [path, text] of sources.texts) {
    /**
     The declarations this file holds.
     */
    const here = byteTestDeclarations({ text, },);
    if (here > 0)
      declaring.set(
        path,
        here,
      );
  }
  /**
   The one file every declaration stands in, when there is exactly one such file.
   */
  const only = declaring.size === 1 ? [...declaring.entries(),][0] : undefined;
  /**
   Whether that single file is the shared home item 12 asks for.
   */
  const done = (only !== undefined) && ((only[1] ?? 0) >= BYTE_TESTS);
  /**
   How many declarations stand in the tree.
   */
  const declarations = [...declaring.values(),]
    .reduce(
    function added(
      total,
      count
    ) {
      return total + count;
    },
    0,
    );
  return {
    number: 8,
    round: 'split-byte-tests',
    done,
    read: {
      count: sources.sources
        .length,
      noun: 'source files',
    },
    reason: done && (only !== undefined)
      ? `${String(only[1] ?? 0,)} byte tests stand in one file, ${
        nameInTree({
          root,
          path: only[0],
        },)
      }`
      : `${String(declarations,)} declarations of a byte test stand in ${String(declaring.size,)} files, ${
        firstFew([...declaring.keys(),].map(function named(path) {
          return nameInTree({
            root,
            path,
          },);
        },),)
      }`,
  };
}

/**
 The folder a source file sits in, as the plan's placement data keys it.

 @param source - absolute path of the source

 @param sourceRoot - absolute path of the crate's `src` folder

 @returns the folder, with forward slashes, and an empty string for a file directly under `src`

 @example
 ```ts
 const folder = folderOf({ source: '/repo/package/git-policy/cli/src/native/lock/mod.rs', sourceRoot: '/repo/package/git-policy/cli/src' });
 ```
 */
export function folderOf({
  source,
  sourceRoot,
}: {
  readonly source: string;
  readonly sourceRoot: string;
},): string {
  /**
   The source's path under `src`.
   */
  const under = nameInTree({
    root: sourceRoot,
    path: source,
  },);
  /**
   Where the file's own name begins.
   */
  const cut = under.lastIndexOf('/',);
  return cut === (-1) ? '' : under.slice(
    0,
    cut,
  );
}

/**
 The module one source file declares: its own name without the extension.

 @param source - absolute path of the source

 @returns the module name

 @example
 ```ts
 const module = moduleOf({ source: '/repo/package/git-policy/cli/src/native/foundation/shared.rs' });
 ```
 */
export function moduleOf({ source, }: {
  readonly source: string;
},): string {
  return basename(source,)
    .replace(
    '.rs',
    '',
    );
}
