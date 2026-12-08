/**
 Round 4 of the crate split, read out of the crate's own code: the call shapes step 4 left.

 Round 8, the byte tests debt ledger item 12 counts, is read in `the-crate-split-rounds-left-round-eight.ts`.
 */
import {
  declaresAType,
  writesField,
  writesParameter,
} from './the-crate-split-rounds-left-code-scans.ts';
import {
  linesOf,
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
