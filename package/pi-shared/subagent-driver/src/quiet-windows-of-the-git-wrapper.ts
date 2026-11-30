/**
 The two quiet windows the Git policy wrapper ends a silent Git step after, the variable that changes them, and which of the two a
 step of an add runs under.

 The owner chose a bound on silence for a slow `git worktree add` on 2026-11-29,
 "Bound on silence (Recommended)",
 in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "How a slow `git worktree add` is judged: a bound on silence".
 The option's own words are the requirement: "the launcher ends an add only after it has shown no sign of work for a window,
 reading the progress lines the wrapper already prints.
 It is the rule the wrapper applies to every Git process it starts:
 60 seconds of silence for a quick step,
 300 for a bulk one."
 So the figures are the wrapper's and not this package's:
 each is quoted from `package/git-policy/cli/src/native/push/child_class.rs`,
 and `quiet-windows-of-the-git-wrapper.unit.test.ts` reads that file and the wrapper's README and fails when either would differ
 from what this module holds.
 A launcher that guessed a window of its own would end an add the wrapper's own rule keeps.

 @module
 */

//region Constants

/**
 The variable the wrapper reads to give every Git step one window of the person's own, quoted from `child_class.rs`
 (`CHILD_WAIT_VARIABLE`).
 A window this module holds is what the wrapper uses when the variable is absent or unusable,
 and a value the variable carries reaches the add's bound too,
 because the wrapper's window is then that value.

 The wrapper's README states it as "How long one Git process that the wrapper starts for itself may show no sign of work before it
 is ended",
 and names it in every notice of a child it waits for.
 */
export const QUIET_WINDOW_VARIABLE = 'CLI_GIT_CHILD_WAIT_SECONDS';

/**
 How long a quick query step may show no sign of work before the wrapper ends it, in seconds:
 `PLUMBING_QUIET_WINDOW` of `package/git-policy/cli/src/native/push/child_class.rs`,
 which the wrapper's README states as "default `60` for a quick query step and `300` for a bulk step".
 */
export const QUICK_STEP_QUIET_SECONDS = 60;

/**
 How long a bulk step may show no sign of work before the wrapper ends it, in seconds:
 `OBJECT_QUIET_WINDOW` of the same file.
 */
export const BULK_STEP_QUIET_SECONDS = 300;

/**
 The Git subcommands the wrapper counts as a quick query step, quoted from `PLUMBING_SUBCOMMANDS` of the same file:
 a step is a query only when its subcommand is named here,
 and every other step,
 a step with no subcommand included,
 gets the longer window.
 */
export const QUICK_STEP_SUBCOMMANDS: ReadonlySet<string> = new Set<string>([
  'rev-parse',
  'rev-list',
  'symbolic-ref',
  'for-each-ref',
  'ls-tree',
  'cat-file',
  'diff-tree',
  'merge-base',
  'write-tree',
  'update-ref',
  'config',
  'remote',
  'version',
]);

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The first character a digit can be.
 */
const FIRST_DIGIT = '0';

/**
 The last character a digit can be.
 */
const LAST_DIGIT = '9';

//endregion Constants

//region Which window holds

/**
 The kind of Git step a moment of an add belongs to, which decides its quiet window.
 Both labels are the wrapper's own (`ChildClass::label`),
 so a notice this package quotes and a refusal it writes say the same thing.
 */
export type GitStepClass = 'quick-query' | 'bulk';

/**
 The two windows one add is bounded by, in milliseconds, both from the wrapper.
 */
export type QuietWindows = {
  /**
   How long a step the wrapper counts as a quick query step may show no sign of work.
   */
  readonly quickMilliseconds: number;

  /**
   How long any other step may show no sign of work.
   */
  readonly bulkMilliseconds: number;
};

/**
 A value the wrapper's variable carries that names no window, as a symbol so no figure can be mistaken for it.
 */
export const NO_WINDOW_SECONDS: unique symbol = Symbol('this account may name no quiet window in seconds',);

/**
 Reads a whole number of seconds from a value the wrapper's variable carries.

 The wrapper keeps its default for a missing, zero, negative, fractional or malformed value
 (`ChildClass::limit_from` over `positive_seconds`),
 so a value is read the same way here rather than ending an add on a window the wrapper does not use.

 @param value - what the variable carries, or nothing when it is not set

 @returns the seconds it names, or {@link NO_WINDOW_SECONDS} when it names no positive whole number of them

 @example
 ```ts
 const seconds = positiveSecondsIn({ value: '600', });
 ```
 */
function positiveSecondsIn({ value, }: { readonly value?: string },): number | typeof NO_WINDOW_SECONDS {
  if ((value === undefined) || (value === '')) {
    return NO_WINDOW_SECONDS;
  }
  for (const character of value) {
    if ((character < FIRST_DIGIT) || (character > LAST_DIGIT)) {
      return NO_WINDOW_SECONDS;
    }
  }
  /**
   The figure itself.
   */
  const seconds = Number(value,);
  // Zero is not a window the wrapper takes, and a figure past what a clock holds is no figure this bound can use either.
  if ((seconds <= 0) || (!Number.isSafeInteger(seconds,))) {
    return NO_WINDOW_SECONDS;
  }
  return seconds;
}

/**
 Says which kind of step a Git run is, by the rule the wrapper's `class_of` applies:
 a query only when its subcommand is one of `PLUMBING_SUBCOMMANDS`,
 and a bulk step for every other name and for no name at all.

 @param subcommand - the Git subcommand the run names, or nothing when no subcommand can be read from it

 @returns the kind of step the wrapper gives that run

 @example
 ```ts
 const kind = classOfAGitRun({ subcommand: 'ls-files', });
 ```
 */
export function classOfAGitRun({ subcommand, }: { readonly subcommand?: string },): GitStepClass {
  // An add's own work is no Git run at all, and the wrapper gives a step it does not know the longer window: killing such a step
  // early is the failure the owner's answer exists to prevent.
  if (subcommand === undefined) {
    return 'bulk';
  }
  return QUICK_STEP_SUBCOMMANDS.has(subcommand,) ? 'quick-query' : 'bulk';
}

/**
 The window that holds for a step of an add.

 @param stepClass - the kind of step the add says it is in

 @param windows - the wrapper's two windows

 @returns how long that step may show no sign of work, in milliseconds

 @example
 ```ts
 const window = quietWindowMillisecondsOf({ stepClass: 'bulk', windows: quietWindowsOf({ environment: {}, }), });
 ```
 */
export function quietWindowMillisecondsOf({
  stepClass,
  windows,
}: {
  readonly stepClass: GitStepClass;
  readonly windows: QuietWindows;
},): number {
  return (stepClass === 'quick-query') ? windows.quickMilliseconds : windows.bulkMilliseconds;
}

/**
 The wrapper's two windows as this process runs them:
 the variable's value for both when it carries a positive whole number of seconds,
 and the wrapper's own figure for each otherwise.

 @param environment - the environment the add's own `git` inherits, which is this driver's

 @returns the two windows, in milliseconds

 @example
 ```ts
 const windows = quietWindowsOf({ environment: { CLI_GIT_CHILD_WAIT_SECONDS: '600', }, });
 ```
 */
export function quietWindowsOf({
  environment,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): QuietWindows {
  /**
   What the variable carries, when it carries anything.
   */
  const carried = environment[QUIET_WINDOW_VARIABLE];
  /**
   The seconds it names, which are {@link NO_WINDOW_SECONDS} when it names any and nothing when it carries nothing.
   */
  const named = (carried === undefined) ? NO_WINDOW_SECONDS : positiveSecondsIn({ value: carried, },);
  if ((typeof named) === 'number') {
    /**
     The one window given to both kinds of step, which is what the wrapper does with the variable.
     */
    const shared = named * MILLISECONDS_PER_SECOND;
    return {
      quickMilliseconds: shared,
      bulkMilliseconds: shared,
    };
  }
  return {
    quickMilliseconds: QUICK_STEP_QUIET_SECONDS * MILLISECONDS_PER_SECOND,
    bulkMilliseconds: BULK_STEP_QUIET_SECONDS * MILLISECONDS_PER_SECOND,
  };
}

/**
 How a step's kind is said to a reader, in the wrapper's own words: "a quick query step" or "a bulk step".

 @param stepClass - the kind of step

 @returns the words a person reads

 @example
 ```ts
 const words = classWordsOf({ stepClass: 'bulk', });
 ```
 */
export function classWordsOf({ stepClass, }: { readonly stepClass: GitStepClass },): string {
  return (stepClass === 'quick-query') ? 'a quick query step' : 'a bulk step';
}

//endregion Which window holds
