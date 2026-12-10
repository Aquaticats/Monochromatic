/**
 Which arm of the removal-lineage driver prints which line, the command line that runs the arms of one binary, and the
 refusal a pulled log earns when an arm's lines are missing.

 One nextest invocation runs six library arms and a second runs the refusal arm beside them, and each arm is one test
 whose own lines are its account of itself. A log can lack those lines for four different reasons, and nextest's status
 line for the arm says which one: the arm ran and failed, the arm ran and passed without its output reaching the log, the
 arm was skipped, or nextest reported nothing about the arm at all because the run stopped before it. A refusal that
 named the first reason for the last sent a round looking for a failing assertion in an arm that never started (issue
 6710, where the destruction arm's failure cancelled the lineage arm and four others reported nothing), so the refusal
 names the arm and what nextest said about it.

 The name carries `-fixture` because this package's end-to-end harness gives that name to a module a driver and its
 controls both read (`commit-shape-trace-fixture.ts`), and its unit test must reach this file's readings: it holds no
 stand-in for another program and nothing a reader would mistake for shipped behaviour.
 */
import {
  shellQuote,
} from '../bin/mvm-guest-command-line.ts';
import {
  GuestDriverError,
} from '../bin/mvm-guest-error.ts';
import {
  failingTag,
  passingTag,
  statusNamesOf,
} from '../bin/native-release-host-control-requirements.ts';

//region The arms

/**
 The package whose binary nextest prints each arm under.
 */
const PACKAGE = 'monochromatic-git-policy-cli';

/**
 The word nextest prints in front of the status line of a test its own filterset left out.
 */
const SKIPPED_TAG = 'SKIP';

/**
 What nextest's own status lines say one arm did.
 */
export type ArmOutcome = 'passed' | 'failed' | 'skipped' | 'unreported';

/**
 The binary one arm is one test of: the library's own, or the `native_binary` test target's.
 */
export type RemovalLineageBinary = 'lib' | 'native_binary';

/**
 One test the lineage driver runs: the binary it is a test of, its own name as nextest prints it, and the lines it prints
 when it performed what it is named for.
 */
export type RemovalLineageArm = {
  /**
   The binary the arm is one test of.
   */
  readonly binary: RemovalLineageBinary;
  /**
   The arm's name as nextest prints it, which is its module path and its function.
   */
  readonly test: string;
  /**
   The lines the arm prints, one per claim it makes.
   */
  readonly lines: readonly string[];
};

/**
 One nextest status tag, and what a line carrying it says the test did.
 */
type StatusTag = {
  /**
   The tag, as nextest prints it in front of a status line.
   */
  readonly tag: string;
  /**
   What that tag says about the test it names.
   */
  readonly outcome: ArmOutcome;
};

/**
 Every tag nextest puts in front of a test's own status line, in the order a line is read.
 */
const STATUS_TAGS: readonly StatusTag[] = [
  {
    tag: passingTag,
    outcome: 'passed',
  },
  {
    tag: failingTag,
    outcome: 'failed',
  },
  {
    tag: SKIPPED_TAG,
    outcome: 'skipped',
  },
];

/**
 The seven arms, in the order the run performs them, each with the lines its own code prints.

 The names are the module paths and functions the crate's own test sources declare; the filterset below is built from them
 rather than written beside them, so a renamed arm moves in one place.
 */
export const REMOVAL_LINEAGE_ARMS: readonly RemovalLineageArm[] = [
  {
    binary: 'lib',
    test: 'removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_guest_arm_tests::the_removal_lineage_guest_arms',
    lines: [
      'REMOVAL healthy=entered',
      'REMOVAL promoted=refused',
      'REMOVAL reverse-promotion=proved',
      'REMOVAL bookmark-live=passed',
      'REMOVAL bookmark-stale=refused',
      'REMOVAL bookmark-count=one-refused',
      'REMOVAL bookmark-count=two-passed',
      'REMOVAL grants=lineage-changing-absent',
      'REMOVAL replacement=refused',
      'REMOVAL done',
    ],
  },
  {
    binary: 'lib',
    test: 'removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_resume_guest_arm_tests::the_removal_resume_guest_arms',
    lines: [
      'RESUME fresh=entered',
      'RESUME bookmark-nothing-explains=',
      'RESUME no-force=refused',
      'RESUME one-force=refused',
      'RESUME two-forces=adopted',
      'RESUME done',
    ],
  },
  {
    binary: 'lib',
    test: 'removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_destruction_guest_arm_tests::the_removal_destruction_guest_arms',
    lines: [
      'DESTRUCTION healthy=destroyed',
      'DESTRUCTION look=refused',
      'DESTRUCTION first-check=refused',
      'DESTRUCTION head-check=refused',
      'DESTRUCTION replacement=refused',
      'DESTRUCTION done',
    ],
  },
  {
    binary: 'lib',
    test: 'removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_guest_arm_tests::the_removal_completion_guest_arms',
    lines: [
      'COMPLETION mounted=refused',
      'COMPLETION healthy=destroyed',
      'COMPLETION blocked=origin',
      'COMPLETION resume=finished',
      'COMPLETION done',
    ],
  },
  {
    binary: 'lib',
    test: 'removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_cancel_command_guest_arm_tests::the_cancel_command_guest_arms',
    lines: [
      'CANCEL destroyed=',
      'CANCEL already-cancelled=reported',
      'CANCEL done',
    ],
  },
  {
    binary: 'lib',
    test: 'removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::pass_guest_arm_tests::the_removal_finish_pass_guest_arms',
    lines: [
      'FINISH left=head-gone',
      'FINISH settled=registration',
      'FINISH done',
    ],
  },
  {
    binary: 'native_binary',
    test: 'zfs_removal_refusal_guest::zfs_removal_refusal_guest',
    lines: [
      'REMOVAL-ARMS unmounted-clone=refused force=none clone=stands plan=nothing',
      'REMOVAL-ARMS promoted=refused force=one refusal=the-clone-cannot-be-proved inherited-tuple=measured',
      'REMOVAL-ARMS reverse-promotion=restored-lineage',
      'REMOVAL-ARMS bookmark-stale=refused force=one refusal=bookmarks-refused',
      'REMOVAL-ARMS whole-removal=done clone=gone snapshots=gone records=gone unmount=the-handler',
      'REMOVAL-ARMS done',
    ],
  },
];

/**
 The nextest binary ID one arm is printed under.

 @param binary - the binary whose ID is asked for

 @returns the binary ID, as nextest's own status line prints it

 @example
 ```ts
 suiteOf({ binary: 'native_binary' }); // 'monochromatic-git-policy-cli::native_binary'
 ```
 */
function suiteOf({ binary, }: { readonly binary: RemovalLineageBinary; },): string {
  return binary === 'lib' ? PACKAGE : `${ PACKAGE }::${ binary }`;
}

/**
 The word nextest's filterset matches one arm by: the function's own name, which is the arm's printed name without its
 module path.

 @param test - the arm's printed name

 @returns the last segment of that name

 @example
 ```ts
 filtersetWordOf({ test: 'a::b::an_arm' }); // 'an_arm'
 ```
 */
function filtersetWordOf({ test, }: { readonly test: string; },): string {
  return test.slice(
    test.lastIndexOf('::',) + 2,
  );
}

/**
 The filterset one binary's arms are selected by.

 @param binary - the binary whose arms the run performs

 @returns one `test(<word>)` per arm of that binary, joined by the operator nextest reads as "or"

 @example
 ```ts
 filtersetOf({ binary: 'native_binary' }); // 'test(zfs_removal_refusal_guest)'
 ```
 */
export function filtersetOf({ binary, }: { readonly binary: RemovalLineageBinary; },): string {
  /**
   The words of that binary's arms, in the table's order.
   */
  const words: string[] = [];
  for (const arm of REMOVAL_LINEAGE_ARMS) {
    if (arm.binary === binary)
      words.push(`test(${ filtersetWordOf(arm,) })`,);
  }
  return words.join(' | ',);
}

/**
 The nextest command line that runs one binary's arms.

 Three of its words are why the driver can read each arm's own answer: `--no-capture` keeps every arm's printed lines in
 the log, `--no-fail-fast` runs every arm whatever the ones before it did, and `--status-level pass` prints one status
 line per arm, which is what a refusal reads an arm's lines against (issue 6710).

 @param binary - the binary whose arms the command runs

 @returns the command line, ready for a shell to run

 @example
 ```ts
 armCommandLine({ binary: 'lib' }); // 'cargo nextest run ... --no-fail-fast --status-level pass --filterset "test(...) | ..."'
 ```
 */
export function armCommandLine({ binary, }: { readonly binary: RemovalLineageBinary; },): string {
  /**
   The words that select the target, which differ between the library and the test target.
   */
  const target: string = binary === 'lib'
    ? '--lib --run-ignored all'
    : '--test native_binary';
  return `cargo nextest run --release --locked --features test-only-switches ${ target } --no-capture --no-fail-fast --status-level pass --filterset ${ shellQuote(filtersetOf({ binary, }),) }`;
}

/**
 Every line every arm prints, in the order the arms print them, which is what the guest's own script greps for.

 @returns one entry per line of every arm

 @example
 ```ts
 expectedMarkers(); // ['REMOVAL healthy=entered', ..., 'REMOVAL-ARMS done']
 ```
 */
export function expectedMarkers(): readonly string[] {
  /**
   One line per claim, in the table's order.
   */
  const lines: string[] = [];
  for (const arm of REMOVAL_LINEAGE_ARMS) {
    for (const line of arm.lines)
      lines.push(line,);
  }
  return lines;
}

//endregion The arms

//region The reading

/**
 The status nextest printed for one arm, which is the answer a refusal gives about it.

 @param log - the whole log the guest wrote, both nextest runs included

 @param arm - the arm whose status is asked for

 @returns what nextest printed about that arm, or `unreported` when it printed nothing

 @example
 ```ts
 armOutcomeIn({ log, arm }); // 'failed'
 ```
 */
export function armOutcomeIn({
  log,
  arm,
}: {
  readonly log: string;
  readonly arm: RemovalLineageArm;
},): ArmOutcome {
  /**
   The suite nextest prints the arm under.
   */
  const suite: string = suiteOf(arm,);
  for (const line of log.split('\n',)) {
    for (const statusTag of STATUS_TAGS) {
      /**
       The test this line's tag names, absent when the line carries no such tag.
       */
      const named = statusNamesOf({
        line,
        tag: statusTag.tag,
      },)
        .at(0,);
      if (named === undefined)
        continue;
      if ((named.suite === suite) && (named.test === arm.test))
        return statusTag.outcome;
    }
  }
  return 'unreported';
}

/**
 The lines of one arm a log does not hold.

 @param log - the whole log the guest wrote

 @param arm - the arm whose lines are read

 @returns the arm's lines the log lacks, in the arm's own order

 @example
 ```ts
 absentLinesOf({ log, arm }); // ['REMOVAL done']
 ```
 */
function absentLinesOf({
  log,
  arm,
}: {
  readonly log: string;
  readonly arm: RemovalLineageArm;
},): readonly string[] {
  /**
   The arm's lines the log does not hold.
   */
  const absent: string[] = [];
  for (const line of arm.lines) {
    if (!log.includes(line,))
      absent.push(line,);
  }
  return absent;
}

/**
 What nextest said one arm did, as the subject of a refusal's sentence.

 @param outcome - what nextest printed about the arm

 @param test - the arm's printed name

 @returns the clause, without a full stop

 @example
 ```ts
 saidOf({ outcome: 'unreported', test: 'an_arm' }); // 'nextest never reported the arm an_arm'
 ```
 */
function saidOf({
  outcome,
  test,
}: {
  readonly outcome: ArmOutcome;
  readonly test: string;
},): string {
  if (outcome === 'unreported')
    return `nextest never reported the arm ${ test }`;
  if (outcome === 'passed')
    return `the arm ${ test } passed in nextest`;
  if (outcome === 'failed')
    return `the arm ${ test } failed in nextest`;
  return `the arm ${ test } was skipped in nextest`;
}

/**
 The sentence a refusal gives for one arm: what nextest said about it, how many of its lines the log holds, the lines it
 lacks, and, for an arm nextest never reported, the word whose absence is the usual cause.

 @param arm - the arm the sentence is about

 @param outcome - what nextest printed about it

 @param absent - the lines of that arm the log does not hold, in the arm's own order

 @returns one sentence, ending with a full stop when it carries the remedy

 @example
 ```ts
 sentenceOf({ arm, outcome: 'failed', absent: ['REMOVAL done'] });
 ```
 */
function sentenceOf({
  arm,
  outcome,
  absent,
}: {
  readonly arm: RemovalLineageArm;
  readonly outcome: ArmOutcome;
  readonly absent: readonly string[];
},): string {
  /**
   What nextest said the arm did.
   */
  const said: string = saidOf({
    outcome,
    test: arm.test,
  },);
  /**
   The arm's own lines, read apart from the arm so no chain of three steps stands on one line.
   */
  const { lines, } = arm;
  /**
   How many lines the arm owes, which is what tells a log that lost the arm's output from one holding part of it.
   */
  const owed: number = lines.length;
  /**
   How many of those lines the log holds.
   */
  const held: number = owed - absent.length;
  if (absent.length === 0)
    return said;
  /**
   What a run that stopped at a failing arm left out, which is the one remedy a person reading the refusal has.
   */
  const remedy: string = outcome === 'unreported'
    ? '. A run that stops at a failing arm reports nothing about the arms after it: nextest warns that tests were not run and names --no-fail-fast, and each arm command of this driver carries that word.'
    : '';
  return `${ said }, and the log holds ${ held } of its ${ owed } lines: ${ absent.join(', ') }${ remedy }`;
}

/**
 One arm's answer, gathered before the refusal decides whether to say it.
 */
type ArmFinding = {
  /**
   The arm the finding is about.
   */
  readonly arm: RemovalLineageArm;
  /**
   What nextest printed about it.
   */
  readonly outcome: ArmOutcome;
  /**
   The lines of that arm the log does not hold.
   */
  readonly absent: readonly string[];
};

/**
 Refuse a pulled log that does not hold what every arm prints, naming each arm, what nextest said about it, and the lines
 it did not see.

 @param log - the whole log the guest wrote, both nextest runs included

 @throws GuestDriverError naming every arm whose lines are missing or whose own run failed, and why a missing line fails

 @example
 ```ts
 requireTheArmsLines({ log: pulled });
 ```
 */
export function requireTheArmsLines({ log, }: { readonly log: string; },): void {
  /**
   What the refusal says about each arm worth saying something about.
   */
  const sentences: string[] = [];
  for (const arm of REMOVAL_LINEAGE_ARMS) {
    /**
     The lines of this arm the log does not hold.
     */
    const absent: readonly string[] = absentLinesOf({
      log,
      arm,
    },);
    /**
     What nextest printed about this arm.
     */
    const outcome: ArmOutcome = armOutcomeIn({
      log,
      arm,
    },);
    /**
     Whether this arm's own run failed, which is a finding however many of its lines the log holds.
     */
    const failed: boolean = outcome === 'failed';
    /**
     Whether the log holds every line the arm prints.
     */
    const printedEveryLine: boolean = absent.length === 0;
    if (printedEveryLine && (!failed))
      continue;
    sentences.push(sentenceOf({
      arm,
      outcome,
      absent,
    },),);
  }
  if (sentences.length === 0)
    return;
  throw new GuestDriverError(
    `the pulled arm log does not hold what its arms print: ${ sentences.join('; ') }; the guest ran the arm without performing it`,
  );
}

//endregion The reading
