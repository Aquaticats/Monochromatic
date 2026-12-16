/**
 The four controls of this crate that mount a procfs of a PID namespace of their own, run on the rented machine itself.

 The gate's suite container cannot run them: the engine lays files over parts of the container's `/proc`, so the kernel
 refuses a procfs a user namespace mounts there
 (`a procfs of this PID namespace is mounted at /proc: Operation not permitted`,
 `doc/troubleshooting/a-procfs-of-its-own-is-refused-in-the-gates-container.md`). The project's answer is
 `doc/planning/cli-git-the-four-controls-the-gates-container-refuses-a-procfs-to-and-the-ways-to-run-them.md`, Option 1
 of its Question 1: the four run on the machine, outside the containers, as a named step of the gate, and the suite's
 image states that they ran there (`bin/native-test-containerfile.ts`,
 `CLI_GIT_PID_NAMESPACE_CONTROLS_RAN_ELSEWHERE`).

 The step runs after the preparation and before the suite's container starts, in the tree this call pushed, as the
 machine's ordinary unprivileged account: the controls are written for an account and not for root, and a control that
 proves a folder cannot be written reads a different world when it runs as root. Each control is one `cargo nextest` call
 with its own name as the only filter, which is how the four were measured passing on a machine of the gate's image
 (`machine-ubuntu-26-04-four-controls-1-the-signal-goes-to-the-pinned-process.out`, and the three beside it in that
 page's evidence folder). A control is counted as passed only when nextest's own `PASS` line names it exactly once and
 nothing failed, so a filter that matched a second test, a run that started nothing and a run whose test was skipped are
 all read as the failure they are.

 The step prints one line per control holding nextest's own `PASS` line, and one line naming the count it measured. That
 count is what `bin/native-rented-gate-summary.ts` prints as the gate's own verdict and what
 `bin/native-rented-gate.ts` reads to decide that the gate cannot be green.

 Unapproved and non-final: the owner declares completion.

 @module
 */

import {
  RENTED_ACCOUNT_HOME,
  RENTED_BTRFS_ROOT,
  RENTED_GIT_PREFIX,
  RENTED_MACHINE_ACCOUNT,
  RENTED_OPENSSH_PREFIX,
} from './native-rented-machine-prepare.ts';
import {
  RENTED_CRATE_DIR,
  RENTED_TARGET_DIR,
} from './native-rented-machine-command.ts';
import {
  runCommand,
} from './native-verification-process.ts';

//region The four controls, by name

/**
 One control the step runs: the target it belongs to, its own name, and the words that name its target to `cargo`.

 The library's target holds three of the four and the executable's holds the fourth, which is why each row names its own
 target words rather than one flag serving all four.
 */
export type PidNamespaceControl = {
  /**
   The `cargo nextest` words that select the target this control is compiled into.
   */
  readonly targetWords: readonly string[];
  /**
   The control's own name, exactly as nextest prints it and exactly as the suite's statement names it.
   */
  readonly control: string;
};

/**
 The library target's words, which three of the four are compiled into.
 */
const LIBRARY_TARGET_WORDS: readonly string[] = ['--lib'];

/**
 The executable's target's words, which the commit control is compiled into.
 */
const BINARY_TARGET_WORDS: readonly string[] = [
  '--test',
  'native_binary',
];

/**
 The four controls, in the order the step runs them.

 The names are the crate's own and are written here once: the statement the suite's image sets covers exactly these four
 (`package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/pid_namespace_controls_that_ran_elsewhere.rs`), and `bin/native-rented-gate-pid-namespace-controls.unit.test.ts`
 holds this list against the same four names the crate's controls answer to.
 */
export const PID_NAMESPACE_CONTROLS: readonly PidNamespaceControl[] = [
  {
    targetWords: LIBRARY_TARGET_WORDS,
    control: 'removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::blocker_end::tests::a_signal_goes_to_the_pinned_process_and_not_to_a_task_that_took_its_number',
  },
  {
    targetWords: LIBRARY_TARGET_WORDS,
    control: 'removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::blocker_end::tests::the_pin_names_the_process_and_not_its_number',
  },
  {
    targetWords: LIBRARY_TARGET_WORDS,
    control: 'running_the_real_git_program::clearing_leftover_reference_locks::clearing_all_stale_reference_locks::tests::a_writer_in_a_real_nested_namespace_is_not_judged_gone',
  },
  {
    targetWords: BINARY_TARGET_WORDS,
    control: 'service_commit::a_commit_from_a_pid_namespace_lands',
  },
];

//endregion The four controls, by name

//region What a run's own lines say

/**
 The start of the line the step writes for one control that passed, followed by nextest's own `PASS` line.

 A reader counts these lines, so the count and the evidence are one line each rather than a summary nobody can check.
 */
export const CONTROL_PASSED_MARK = 'PID NAMESPACE CONTROL PASSED:';

/**
 The start of the line the step writes for one control that did not pass, followed by the control's name and the reason.
 */
export const CONTROL_FAILED_MARK = 'PID NAMESPACE CONTROL FAILED:';

/**
 The start of the line the step writes once it has run all four, followed by `<count> of <four>`.

 This is the line the gate's verdict reads: a gate whose log holds no such line, or one whose count is below four, cannot
 read as green.
 */
export const CONTROLS_RAN_MARK = 'PID NAMESPACE CONTROLS RAN:';

/**
 The start of nextest's own line for a test that passed, which carries the test's name at its end.
 */
const NEXTEST_PASS_MARK = 'PASS [';

/**
 What the count line says when the step ran all four controls and every one passed.

 @param passed - how many controls the step measured as passed

 @returns the count line, as the gate's own verdict reads it

 @example
 ```ts
 controlsRanLineOf({ passed: 4 }); // 'PID NAMESPACE CONTROLS RAN: 4 of 4'
 ```
 */
export function controlsRanLineOf({ passed }: { readonly passed: number; }): string {
  return `${CONTROLS_RAN_MARK} ${String(passed,)} of ${String(PID_NAMESPACE_CONTROLS.length,)}`;
}

/**
 The count a run's own line states, or that the text holds no such line.

 The two are told apart by a `kind` rather than by a number that can also be nothing, because a count of zero and a line
 that was never written mean different things to the gate's verdict.
 */
export type StatedControlCount = {
  /**
   Marks a text whose count line states a number.
   */
  readonly kind: 'stated';
  /**
   The count the line states.
   */
  readonly count: number;
} | {
  /**
   Marks a text no count line of which states a number.
   */
  readonly kind: 'absent';
};

/**
 The count a run's count line holds, or that the text holds no count line.

 @param text - the gate's own log, or the step's own output

 @returns the count the line states, or that no line states one

 @example
 ```ts
 controlsRanCountOf({ text: 'PID NAMESPACE CONTROLS RAN: 4 of 4\n' }); // { kind: 'stated', count: 4 }
 ```
 */
export function controlsRanCountOf({ text }: { readonly text: string; }): StatedControlCount {
  /**
   Every line of the text, so the count line is found by its own words rather than by a pattern over the whole file.
   */
  const lines = text.split('\n',);
  /**
   The count line's own line, which is the last one written when a log holds more than one run of the step.
   */
  const stated = lines.filter(function states(line: string,): boolean {
    return line.includes(CONTROLS_RAN_MARK,);
  },)
    .at(-1,);
  if (stated === undefined)
    return { kind: 'absent', };
  /**
   What follows the mark: the count, the word `of` and the number of controls.
   */
  const words = stated.slice(stated.indexOf(CONTROLS_RAN_MARK,) + CONTROLS_RAN_MARK.length,)
    .trim()
    .split(' ',);
  /**
   The count the line names, which is its first word.
   */
  const [count = '',] = words;
  /**
   The count read as a number, which is `NaN` for a first word that is not one.
   */
  const number = Number(count,);
  if (!Number.isSafeInteger(number,))
    return { kind: 'absent', };
  return {
    kind: 'stated',
    count: number,
  };
}

//endregion What a run's own lines say

//region The words one control is run by

/**
 The environment every one of the four runs with, which is the environment the four everyday actions give their `cargo`
 line.

 The account's own home holds the toolchain, the tree and the build folder; the Git and the OpenSSH this machine built come
 first on the search path because the crate's fixtures ask for releases the distribution's own are too old for; the
 fixture root is the btrfs filesystem the preparation mounted, which the controls that make subvolumes ask for by name;
 and the build folder sits beside the tree rather than inside it, so replacing the tree costs the machine no build.

 @returns the words after `env` that name each variable

 @example
 ```ts
 stepEnvironmentWords(); // ['HOME=/home/ubuntu', 'CARGO_HOME=/home/ubuntu/.cargo', ...]
 ```
 */
export function stepEnvironmentWords(): readonly string[] {
  return [
    `HOME=${RENTED_ACCOUNT_HOME}`,
    `CARGO_HOME=${RENTED_ACCOUNT_HOME}/.cargo`,
    `RUSTUP_HOME=${RENTED_ACCOUNT_HOME}/.rustup`,
    `PATH=${RENTED_GIT_PREFIX}/bin:${RENTED_ACCOUNT_HOME}/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`,
    `CLI_GIT_OPENSSH_DIRECTORY=${RENTED_OPENSSH_PREFIX}`,
    `CLI_GIT_TEST_ROOT=${RENTED_BTRFS_ROOT}`,
    `CARGO_TARGET_DIR=${RENTED_TARGET_DIR}`,
  ];
}

/**
 The variable the suite's image sets to state that the four ran elsewhere.

 The step clears it for every child it starts, because a step that inherited it would let each control print the
 not-run line and pass, which is the one thing this step exists to prevent.
 */
export const RAN_ELSEWHERE_VARIABLE = 'CLI_GIT_PID_NAMESPACE_CONTROLS_RAN_ELSEWHERE';

/**
 The program a control is started by when the step itself runs as root: the machine's own `runuser`, which hands the
 command to the account the crate's controls are written for.

 The gate's program runs as root, because it starts the container engine, and the controls are written for an account: a
 control that proves a folder cannot be written reads another world as root. A step started as the account itself (a
 person running it by hand on the machine) has no `runuser` to make and runs `cargo` directly, which is the same world.
 */
export const ROOT_CONTROL_PROGRAM = 'runuser';

/**
 The program a control is started by when the step already runs as the machine's account.
 */
export const ACCOUNT_CONTROL_PROGRAM = 'env';

/**
 How long one control's call may take, which is a bound of its own rather than the gate's.

 Measured on 2026-12-02: the four calls together took 627 seconds of a fresh machine's time, most of it the crate's own
 cold build, so half an hour for one call is the bound the compile alone justifies.
 */
export const CONTROL_DEADLINE_MILLISECONDS = 1_800_000;

/**
 Whether this process is root, which is what decides whether a control is handed to the machine's account.

 @returns true when the process's own user number is zero

 @example
 ```ts
 runningAsRoot(); // false for the account the controls are written for
 ```
 */
export function runningAsRoot(): boolean {
  return process.getuid?.() === 0;
}

/**
 The program one control's call starts, and the words after its own name.

 The two travel together because the program decides whether the words begin with `runuser`'s own account arguments or
 with `env`'s first variable.
 */
export type ControlProgramWords = {
  /**
   The program to start, which is `runuser` for a step that runs as root and `env` for one that does not.
   */
  readonly program: string;
  /**
   The words after that program's own name, in the order it takes them.
   */
  readonly args: readonly string[];
};

/**
 The words one control is run by: the machine's account when this process is root, the environment above, and one `cargo
 nextest` call whose only filter is the control's own name.

 @param control - the control to run

 @param runAsRoot - whether this step runs as root and must hand the call to the account

 @returns the program and the argument list after its own name, in the order it takes them

 @example
 ```ts
 controlProgramWordsOf({ control: PID_NAMESPACE_CONTROLS[0], runAsRoot: true }); // { program: 'runuser', args: ['--user', 'ubuntu', '--', 'env', ...] }
 ```
 */
export function controlProgramWordsOf({
  control,
  runAsRoot,
}: {
  readonly control: PidNamespaceControl;
  readonly runAsRoot: boolean;
},): ControlProgramWords {
  /**
   The environment the call runs with: the statement cleared, then every variable the four everyday actions name, then
   the program itself.
   */
  const environmentWords: readonly string[] = [
    '--unset',
    RAN_ELSEWHERE_VARIABLE,
    ...stepEnvironmentWords(),
  ];
  /**
   The words of the call itself, which are the same in both shapes and start at `cargo`.
   */
  const callWords: readonly string[] = [
    'cargo',
    'nextest',
    'run',
    '--locked',
    '--offline',
    ...control.targetWords,
    '--features',
    'test-only-switches',
    control.control,
  ];
  if (runAsRoot) {
    return {
      program: ROOT_CONTROL_PROGRAM,
      args: [
        '--user',
        RENTED_MACHINE_ACCOUNT,
        '--',
        ACCOUNT_CONTROL_PROGRAM,
        ...environmentWords,
        ...callWords,
      ],
    };
  }
  return {
    program: ACCOUNT_CONTROL_PROGRAM,
    args: [
      ...environmentWords,
      ...callWords,
    ],
  };
}

//endregion The words one control is run by

//region Reading what one call of nextest answered

/**
 What one control's call of nextest proved.
 */
export type ControlOutcome = {
  /**
   The control's own name.
   */
  readonly control: string;
  /**
   Whether nextest's own line named this control as passed, exactly once, with nothing failed.
   */
  readonly passed: boolean;
  /**
   Nextest's own `PASS` line for the control, empty when no such line was printed.
   */
  readonly passLine: string;
  /**
   The reason the control did not pass, empty when it did.
   */
  readonly failedBecause: string;
};

/**
 The longest reason one failed control's line carries, which keeps a control's own line readable.
 */
const FAILED_CALL_REASON_LIMIT = 400;

/**
 How many of a failed call's own last lines a reader is given, which is enough for the sentence that says why.
 */
const FAILED_CALL_TAIL_LINES = 4;

/**
 How many of a failing control's own words a reader is given: the line naming where it panicked and the sentence under it.
 */
const FAILED_CALL_PANIC_LINES = 3;

/**
 The mark nextest prints in front of a failed test's own captured output.
 */
const CAPTURED_STDERR_MARK = 'stderr ───';

/**
 The mark nextest prints in front of its whole run's summary, which ends a failed test's own output.
 */
const SUMMARY_MARK = 'Summary [';

/**
 The words a line holds when it is where a control panicked, which is where its own reason stands.
 */
const PANICKED_MARK = 'panicked at';

/**
 The failing control's own words, as one line a reader can follow.

 A step that says only `the call exited 101: … Summary … error: test run failed` leaves the reason out: the reason is
 what the control itself printed before the runner summed the run up. Nextest puts a failed test's captured streams
 between its status line and the run's summary, and the panic's own line is where the control said what it found, so that
 line and the sentence under it are what this reads first. A call that printed no panic (a refused compile, a runner that
 never started a test) falls back to the last lines the call wrote.

 @param output - the call's two streams, as one text

 @returns the failing control's own words, or the call's last lines when it printed no panic, cut to one line's length

 @example
 ```ts
 const reason = theCallsOwnReason({ output: "thread 'a_module::tests::a_control' (7) panicked at src/a_tests.rs:225:10:\nsocket directory: Os { code: 13 … }\n" });
 ```
 */
export function theCallsOwnReason({ output }: { readonly output: string; }): string {
  /**
   Every line of the call's output, in the order it wrote them.
   */
  const lines = output.split('\n',);
  /**
   Where the control said it panicked, which is `-1` for a call that printed no panic at all.
   */
  const panickedAt = lines.findIndex(function panicked(line: string,): boolean {
    return line.includes(PANICKED_MARK,);
  },);
  /**
   Where the captured output ends, which is the run's summary when the call reached one.
   */
  const summaryAt = lines.findIndex(function summedUp(line: string,): boolean {
    return line.includes(SUMMARY_MARK,);
  },);
  /**
   The last line a failed test's own output can reach, which is the summary or the end of the call's output.
   */
  const ownOutputEnds = summaryAt === (-1) ? lines.length : summaryAt;
  /**
   The control's own words: its panic and the sentence under it, or the captured stream when it printed no panic.
   */
  const own = panickedAt === (-1)
    ? capturedSinceStderr({
      lines,
      ownOutputEnds,
    },)
    : lines.slice(
      panickedAt,
      panickedAt + FAILED_CALL_PANIC_LINES,
    );
  /**
   Those words with the empty lines and the runner's indent taken off.
   */
  const held = own.map(function trimmed(line: string,): string {
    return line.trim();
  },)
    .filter(function hasText(line: string,): boolean {
      return line.length > 0;
    },);
  if (held.length > 0) {
    /**
     The panic's own words as one line.
     */
    const said = held.join(' | ',);
    return said.slice(
      0,
      FAILED_CALL_REASON_LIMIT,
    );
  }
  /**
   The last lines the call wrote, for a call that printed neither a panic nor a captured stream.
   */
  const tail = lines.map(function trimmed(line: string,): string {
    return line.trim();
  },)
    .filter(function hasText(line: string,): boolean {
      return line.length > 0;
    },)
    .slice(-FAILED_CALL_TAIL_LINES,);
  if (tail.length === 0)
    return 'it printed nothing at all';
  /**
   Those last lines as one line, cut to the length a control's own line holds.
   */
  const said = tail.join(' | ',);
  return said.slice(
    0,
    FAILED_CALL_REASON_LIMIT,
  );
}

/**
 The lines a failing control's last captured stream holds, from the mark that opens it to the end of its own output.

 @param lines - the call's lines

 @param ownOutputEnds - the first line that is the run's summary rather than the control's own output

 @returns the lines of the last captured stream, or none when the call printed no such mark

@example
 ```ts
 const words = capturedSinceStderr({ lines: ['  stderr ───', '    refusal'], ownOutputEnds: 2 }); // ['    refusal']
 ```
 */
function capturedSinceStderr({
  lines,
  ownOutputEnds,
}: {
  readonly lines: readonly string[];
  readonly ownOutputEnds: number;
},): readonly string[] {
  /**
   Where the last captured stream opens, which is `-1` for a call that printed none.
   */
  const openedAt = lines.findIndex(function opens(line: string,): boolean {
    return line.includes(CAPTURED_STDERR_MARK,);
  },);
  if (openedAt === (-1))
    return [];
  return lines.slice(
    openedAt + 1,
    ownOutputEnds,
  );
}

/**
 What one call of nextest's output says about one control.

 A control counts as passed only when its output holds exactly one `PASS [` line in all and that line's own end is the
 control's name, and no line names a failure. A filter that also matched a neighbour printed two pass lines, a run that
 started nothing printed none, a test that was skipped printed `SKIP` rather than `PASS`, and a test that failed printed a
 line naming the failure: each of those is read as the failure it is rather than as a green one.

 @param control - the control's own name

 @param status - the status the call exited with

 @param output - the call's two streams, as one text

 @returns what the output proved, and why not when it proved nothing

 @example
 ```ts
 const outcome = outcomeOf({ control: PID_NAMESPACE_CONTROLS[1].control, status: 0, output: 'PASS [ 0.09s] (1/1) pkg a_module::tests::a_control\n' });
 ```
 */
export function outcomeOf({
  control,
  status,
  output,
}: {
  readonly control: string;
  readonly status: number;
  readonly output: string;
}): ControlOutcome {
  /**
   Every line of the output, so each answer is read from the line that holds it.
   */
  const lines = output.split('\n',);
  /**
   Every line nextest printed for a test that passed, which is one line per test that ran and passed.
   */
  const allPasses = lines.filter(function passedOne(line: string,): boolean {
    return line.includes(NEXTEST_PASS_MARK,);
  },);
  /**
   Whether any line names a failure, which nextest tags with its own words.
   */
  const failures = lines.filter(function failedSomething(line: string,): boolean {
    /**
     The line without the progress indent nextest prints in front of a status line.
     */
    const trimmed = line.trimStart();
    return trimmed.startsWith('FAIL [',)
      || trimmed.startsWith('TIMEOUT [',)
      || trimmed.startsWith('SIGABRT [',)
      || trimmed.startsWith('SIGKILL [',);
  },);
  /**
   The one pass line, which is this control's only when its own end is the control's name.
   */
  const [passLine = '',] = allPasses;
  if (status !== 0) {
    return {
      control,
      passed: false,
      passLine,
      failedBecause: `the call exited ${String(status,)}: ${theCallsOwnReason({ output, },)}`,
    };
  }
  if (failures.length > 0) {
    return {
      control,
      passed: false,
      passLine,
      failedBecause: `nextest named a failure: ${failures.join(' | ',)}`,
    };
  }
  if (allPasses.length !== 1) {
    return {
      control,
      passed: false,
      passLine,
      failedBecause: `nextest printed ${String(allPasses.length,)} pass lines, and exactly one proves that this control and no neighbour ran`,
    };
  }
  if (!passLine.trimEnd()
    .endsWith(control,)) {
    return {
      control,
      passed: false,
      passLine,
      failedBecause: 'the one test that ran is not this control',
    };
  }
  return {
    control,
    passed: true,
    passLine,
    failedBecause: '',
  };
}

//endregion Reading what one call of nextest answered

//region The step

/**
 The status the step ends with, and the lines it printed, which a caller reports and a control reads.

 The status is zero only when all four controls ran and passed.
 */
export type StepOutcome = {
  /**
   The status the step ends with: zero when all four passed, one otherwise.
   */
  readonly status: number;
  /**
   Every line the step printed, in the order it printed them.
   */
  readonly lines: readonly string[];
};

/**
 What one control's own call of nextest proved, run in the crate's folder as the account its program names.

 @param control - the control to run

 @param crateDirectory - the crate's folder inside the tree this call pushed

 @returns what the output proved, and why not when it proved nothing

 @example
 ```ts
 const outcome = await outcomeOfOneControl({ control: PID_NAMESPACE_CONTROLS[0], crateDirectory: '/work/cli' });
 ```
 */
async function outcomeOfOneControl({
  control,
  crateDirectory,
}: {
  readonly control: PidNamespaceControl;
  readonly crateDirectory: string;
},): Promise<ControlOutcome> {
  /**
   The program and the words this call takes, which hand the control to the account when this step is root.
   */
  const words = controlProgramWordsOf({
    control,
    runAsRoot: runningAsRoot(),
  },);
  /**
   What the call of nextest answered, with both streams read as one text.
   */
  const ran = await runCommand({
    command: words.program,
    args: words.args,
    capture: true,
    cwd: crateDirectory,
    allowFailure: true,
    deadlineMilliseconds: CONTROL_DEADLINE_MILLISECONDS,
  },);
  return outcomeOf({
    control: control.control,
    status: ran.status ?? 1,
    output: `${ran.stdout}${ran.stderr}`,
  },);
}

/**
 Run the four controls on this machine, outside any container, and answer the status they earned.

 Every line the step prints goes to this process's own standard output, which the gate's script stamps into the gate's
 log, so a gate's log holds nextest's own `PASS` line for each of the four and the count the step measured.

 @param crateDirectory - the crate's folder inside the tree this call pushed

 @returns the status the four earned, and the lines the step printed

 @example
 ```ts
 const outcome = await runThePidNamespaceControls({ crateDirectory: '/home/ubuntu/x/repository/package/git-policy/cli' });
 process.exitCode = outcome.status;
 ```
 */
export async function runThePidNamespaceControls({
  crateDirectory = RENTED_CRATE_DIR,
}: {
  readonly crateDirectory?: string;
} = {},): Promise<StepOutcome> {
  /**
   What each control's own call of nextest proved, in the order the step ran them.
   */
  const outcomes: ControlOutcome[] = [];
  /**
   Each control, one call of nextest at a time: the four compile against one build folder, so two at once would only wait
   on cargo's own lock, and a failure of the first is read before the second starts.
   */
  for (const control of PID_NAMESPACE_CONTROLS) {
    /**
     What this control's call of nextest answered, with both streams read as one text.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- the four share one build folder, so each call is read before the next starts
    const outcome = await outcomeOfOneControl({
      control,
      crateDirectory,
    },);
    outcomes.push(outcome,);
  }
  /**
   The controls that passed, which is the count the last line states.
   */
  const passing = outcomes.filter(function passedIt(outcome: ControlOutcome,): boolean {
    return outcome.passed;
  },);
  /**
   How many of the four passed, which is the count the step's last line states.
   */
  const passed = passing.length;
  /**
   Every line the step printed: one per control, then the count.
   */
  const lines: readonly string[] = [
    ...outcomes.map(function lineOf(outcome: ControlOutcome,): string {
      if (outcome.passed) {
        /**
         Nextest's own pass line without the indent it prints in front of it.
         */
        const said = outcome.passLine
          .trim();
        return `${CONTROL_PASSED_MARK} ${said}`;
      }
      return `${CONTROL_FAILED_MARK} ${outcome.control} (${outcome.failedBecause})`;
    },),
    controlsRanLineOf({ passed, },),
  ];
  for (const line of lines)
    console.log(line,);
  return {
    status: passed === PID_NAMESPACE_CONTROLS.length ? 0 : 1,
    lines,
  };
}

if (import.meta.main)
  process.exitCode = (await runThePidNamespaceControls({},)).status;
