/**
 The control names, marks and program words of the PID-namespace controls.
 */

import {
  RENTED_ACCOUNT_HOME,
  RENTED_BTRFS_ROOT,
  RENTED_GIT_PREFIX,
  RENTED_MACHINE_ACCOUNT,
  RENTED_OPENSSH_PREFIX,
} from './native-rented-machine-prepare.ts';
import { RENTED_TARGET_DIR, } from './native-rented-machine-command.ts';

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
export const NEXTEST_PASS_MARK = 'PASS [';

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
