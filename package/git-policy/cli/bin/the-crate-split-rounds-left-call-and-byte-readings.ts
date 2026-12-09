/**
 Round 4 of the crate split, read out of the crate's own code: the call shapes step 4 left.

 Round 8, the byte tests debt ledger item 12 counts, is read in `the-crate-split-rounds-left-round-eight.ts`.
 */
import {
  declaresAType,
  textOutsideItsCommentsAndLiterals,
  writesField,
  writesParameter,
} from './the-crate-split-rounds-left-code-scans.ts';
import { declarationOf, } from './the-crate-split-rounds-left-declarations-in-a-text.ts';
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
 The type the after-stop action is handed as, which the tree declares as the trait its caller builds.
 */
const AFTER_THE_STOP_TYPE = 'AfterTheStop';

/**
 The parameter or field the after-stop action is handed by, which is the name the tree gives it.
 */
const AFTER_THE_STOP_PARAMETER = 'after_the_stop';

/**
 The five shapes round 4 counts.

 The fifth change, the after-stop action a caller builds, is read as either of the two shapes the tree spells it by: the
 trait a caller builds its action as, and the parameter or field it hands that action in. It is no longer read as a shape
 with no name of its own: the tree names it, so a line that still read only the four names would read four of step 4's five
 changes.

 Either shape is enough, because the plan asks for one change and names neither spelling. Its sentence is "After-stop
 action: `ChildWatch::start_with_locks(waiting_for, pid, terms, locks)` and `watch_loop(... locks)` lose the `locks:
 LockLedger` parameter, and the line in `child_watch` that calls `LockLedger::before_start(command)` moves out. The watcher
 returns the `StopReport` it already has; the caller in `bounded_push` and `transaction_git` builds the `LockLedger` before
 the start and sweeps after the stop" (`doc/planning/cli-git-source-layout-target-tree.md`, lines 6495 to 6505), and the
 page that says where each step stands gives it as "The watcher takes the after-stop action its caller builds". Neither
 `AfterTheStop` nor `after_the_stop` stands anywhere in the plan, so a reading that demanded both would ask for a spelling
 the plan never states, and one that demanded either alone would choose between two spellings the plan leaves open.

 What this reading does not read is that the watcher's own signature lost its lock ledger and that its caller builds the
 ledger and sweeps after the stop, which is what the plan's sentence asks: a ledger parameter is a name the tree still
 holds in other files, so a reading of a name would answer about the program and not about the watcher. The line says so
 on every run, beside the spelling it accepted.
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
  {
    name: 'the after-stop action the caller builds',
    declaredBy: function afterTheStop(line): boolean {
      /**
       The declaration of the action's own type on this line, when the line declares one.
       */
      const found = declarationOf({
        code: line,
        name: AFTER_THE_STOP_TYPE,
      },);
      /**
       The declaration of the action's own type this line opens, when it declares one.
       */
      const declared = found.declaration;
      return (declared !== undefined) || writesParameter({
        line,
        name: AFTER_THE_STOP_PARAMETER,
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
      for (const line of linesOf({ text: textOutsideItsCommentsAndLiterals({ text, },), },)) {
        if (shape.declaredBy(line,))
          return false;
      }
    }
    return true;
  },);
  /**
   What the line says it reads and what it does not, which every run ends with.
   */
  const unread = 'it reads the after-stop action as either the trait or the parameter, and does not read that the '
    + 'watcher\'s signature lost its lock ledger or that its caller sweeps after the stop';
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
      ? `${String(CALL_SHAPES.length,)} call shapes are declared; ${unread}`
      : `${String(absent.length,)} of ${String(CALL_SHAPES.length,)} call shapes are absent: ${
        absent.map(function nameOf(shape) {
          return shape.name;
        },)
          .join(', ',)
      }; ${unread}`,
  };
}
