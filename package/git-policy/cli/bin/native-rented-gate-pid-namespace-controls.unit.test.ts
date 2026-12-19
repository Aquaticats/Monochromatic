/**
 The step that runs the four PID-namespace controls on the machine, and the verdict line that reads its count.

 No claim about a real machine rests on this file: every case reads what a run's own text says, and the four names are held
 against the crate's own source so a rename in Rust fails here rather than leaving a step that filters for a test no binary
 holds. The place and the count are the two things a green gate rests on, and both are proved red as well as green.

 A source file it reads is found through the module that declares it, by that module's own name, so the crate's source
 split moves the file without turning this reading red.

 Unapproved and non-final: the owner declares completion.
 */
import {
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CONTROL_FAILED_MARK,
  CONTROL_PASSED_MARK,
  ACCOUNT_CONTROL_PROGRAM,
  CONTROLS_RAN_MARK,
  PID_NAMESPACE_CONTROLS,
  type PidNamespaceControl,
  RAN_ELSEWHERE_VARIABLE,
  controlProgramWordsOf,
  controlsRanCountOf,
  controlsRanLineOf,
  outcomeOf,
  stepEnvironmentWords,
  theCallsOwnReason,
} from './native-rented-gate-pid-namespace-controls.ts';
import { RENTED_ACCOUNT_HOME, } from './native-rented-machine-prepare.ts';
import { RENTED_TARGET_DIR, } from './native-rented-machine-command.ts';
import { rustSourceFileOfModule } from './rust-source-file-of-module.ts';
import {
  pidNamespaceControlLinesOf,
  pidNamespaceControlsRan,
} from './native-rented-gate-summary.ts';

/**
 This package's folder, found from this file so a case reads the sources beside it wherever it is started.
 */
const packageDirectory = join(
  import.meta.dirname,
  '..',
);

/**
 What:
  The Rust file that holds the four names the suite's statement covers, found through the module that declares them.
 Why:
  The statement is this package's own test support, because the library names no part of a program and the four names stand
  where the program reads them; the crate's source split moves the folder that holds it, so the file is read through the
  module's own name (`bin/rust-source-file-of-module.ts`).
 Read inside the case that needs it, not while this file loads, so a refusal is the failing case's own and a reader of the
 run's log sees which case it was.

 @returns the file's absolute path

 @throws RustModuleFileError when no file declares that module, or more than one does
 */
async function theStatementFile(): Promise<string> {
  return (await rustSourceFileOfModule({
    crateDirectory: packageDirectory,
    module: 'the_statements_of_the_run',
  },)).file;
}

/**
 The Containerfile module, which is where the suite's image states that the four ran elsewhere.
 */
const CONTAINERFILE_MODULE = join(
  packageDirectory,
  'bin',
  'native-test-containerfile.ts',
);

/**
 One nextest status line for a passing test, in the shape nextest prints it, with the control's own name at its end.

 @param control - the control the line names

 @returns the line

 @example
 ```ts
 passLineOf({ control: 'a_module::tests::a_control' }); // '        PASS [   0.091s] (1/1) monochromatic-git-policy-cli a_module::tests::a_control'
 ```
 */
function passLineOf({ control }: { readonly control: string; }): string {
  return `        PASS [   0.091s] (1/1) monochromatic-git-policy-cli ${control}`;
}

/**
 One row of {@link PID_NAMESPACE_CONTROLS}, by its place in the step's own order.

 A place outside the four is a defect of this file rather than a state a run meets, so it throws rather than answering a
 missing row.

 @param at - the row's place, counted from zero

 @returns the row at that place

 @example
 ```ts
 rowAt({ at: 0 }).control; // 'removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::blocker_end::tests::a_signal_goes_...'
 ```
 */
function rowAt({ at }: { readonly at: number; }): PidNamespaceControl {
  /**
   The row at that place, absent when the step holds fewer rows than the caller asked for.
   */
  const row = PID_NAMESPACE_CONTROLS[at];
  if (row === undefined)
    throw new Error(`the step runs a control at place ${String(at,)}`,);
  return row;
}

/**
 The one filter word a control's `cargo nextest` call carries, which is its own name.

 @param words - the whole argument list of one control's call

 @returns the last word, which nextest reads as the filter

 @example
 ```ts
 filterOf({ words: controlProgramWordsOf({ control: rowAt({ at: 0 }), runAsRoot: true }).args });
 ```
 */
function filterOf({ words }: { readonly words: readonly string[]; }): string {
  return words.at(-1,) ?? '';
}

await describe({
  name: '',
  children: [
    describe({
      name: 'the four controls this step runs',
      children: [
        it({
          name: 'runs exactly four, and every one of them by its own name',
          fn: async () => {
            expect(PID_NAMESPACE_CONTROLS,).toHaveLength(4,);
            for (const row of PID_NAMESPACE_CONTROLS)
              expect(filterOf({ words: controlProgramWordsOf({ control: row, runAsRoot: true, },).args, }),).toBe(row.control,);
          },
        },),
        it({
          name: 'names the four the crate\'s own statement covers, so a rename in Rust fails here',
          fn: async () => {
            /**
             The Rust file's own text, which holds each name once.
             */
            const rust = await readFile(
              await theStatementFile(),
              'utf8',
            );
            for (const { control, } of PID_NAMESPACE_CONTROLS)
              expect(rust,).toContain(`"${control}"`,);
          },
        },),
        it({
          name: 'runs one control in the executable\'s target and three in the library\'s',
          fn: async () => {
            /**
             Each control's target words, in the step's own order.
             */
            const targets = PID_NAMESPACE_CONTROLS.map(function target(row): string {
              return row.targetWords.join(' ',);
            },);
            expect(targets.filter(function isTheBinary(one: string,): boolean {
              return one === '--test native_binary';
            },),).toHaveLength(1,);
            expect(targets.filter(function isTheLibrary(one: string,): boolean {
              return one === '--lib';
            },),).toHaveLength(3,);
          },
        },),
      ],
    },),
    describe({
      name: 'the words one control is run by',
      children: [
        it({
          name: 'hands the call to the machine\'s ordinary account, never to root',
          fn: async () => {
            /**
             The call a step that is root makes, which is `runuser`'s own words with the account named in them.
             */
            const asRoot = controlProgramWordsOf({
              control: rowAt({ at: 0, },),
              runAsRoot: true,
            },);
            expect(asRoot.program,).toBe('runuser',);
            expect(asRoot.args.slice(
              0,
              4,
            ),).toEqual([
              '--user',
              'ubuntu',
              '--',
              ACCOUNT_CONTROL_PROGRAM,
            ],);
            /**
             The call a step that already is that account makes, which starts `env` itself and names no account at all.
             */
            const asTheAccount = controlProgramWordsOf({
              control: rowAt({ at: 0, },),
              runAsRoot: false,
            },);
            expect(asTheAccount.program,).toBe(ACCOUNT_CONTROL_PROGRAM,);
            expect(asTheAccount.args,).not.toContain('--user',);
            expect(asTheAccount.args,).not.toContain(ACCOUNT_CONTROL_PROGRAM,);
            // The program a root step hands the call to is named in its words, and its answer to `--unset` is env's own.
            /**
             The word just past `runuser`'s own `--`, which is the program the account runs.
             */
            const afterTheSeparator = asRoot.args.indexOf('--',) + 1;
            expect(asRoot.args[afterTheSeparator],).toBe(ACCOUNT_CONTROL_PROGRAM,);
            expect(asRoot.args,).toContain('cargo',);
          },
        },),
        it({
          name: 'clears the statement the suite\'s image sets, so a step cannot pass by inheriting it',
          fn: async () => {
            /**
             One control's whole call.
             */
            const words = controlProgramWordsOf({
              control: rowAt({ at: 1, },),
              runAsRoot: true,
            },).args;
            /**
             Where the variable's name stands in that call.
             */
            const at = words.indexOf(RAN_ELSEWHERE_VARIABLE,);
            expect(at,).toBeGreaterThan(-1,);
            expect(words[(at - 1)],).toBe('--unset',);
          },
        },),
        it({
          name: 'gives cargo the environment the four everyday actions give theirs',
          fn: async () => {
            /**
             The variables the step names, which every fixture of this crate asks for by name.
             */
            const named = stepEnvironmentWords();
            for (const variable of [
              `HOME=${RENTED_ACCOUNT_HOME}`,
              `CARGO_HOME=${RENTED_ACCOUNT_HOME}/.cargo`,
              'CLI_GIT_TEST_ROOT=',
              `CARGO_TARGET_DIR=${RENTED_TARGET_DIR}`,
            ]) {
              expect(named.some(function namesOne(entry: string,): boolean {
                return entry.startsWith(variable,);
              },),).toBe(true,);
            }
          },
        },),
        it({
          name: 'asks for the controls\' test-only switches, which every one of them needs',
          fn: async () => {
            /**
             One control's whole call.
             */
            const words = controlProgramWordsOf({
              control: rowAt({ at: 2, },),
              runAsRoot: true,
            },).args;
            /**
             Where the feature's own flag stands.
             */
            const at = words.indexOf('--features',);
            expect(at,).toBeGreaterThan(-1,);
            expect(words[(at + 1)],).toBe('test-only-switches',);
            expect(words,).toContain('--locked',);
            expect(words,).toContain('--offline',);
          },
        },),
      ],
    },),
    describe({
      name: 'what one call of nextest proves about one control',
      children: [
        it({
          name: 'counts a control passed on its own single PASS line and nothing else',
          fn: async () => {
            /**
             The control a case reads.
             */
            const { control, } = rowAt({ at: 1, },);
            expect(outcomeOf({
              control,
              status: 0,
              output: `${passLineOf({ control, },)}\n     Summary [ 0.4s] 1 test run: 1 passed\n`,
            },),).toEqual({
              control,
              passed: true,
              passLine: passLineOf({ control, },),
              failedBecause: '',
            },);
          },
        },),
        it({
          name: 'refuses a run whose filter matched a second test, however green it looks',
          fn: async () => {
            /**
             The control a case reads.
             */
            const { control, } = rowAt({ at: 0, },);
            /**
             What two passing tests read as, one of them the control and one a neighbour the filter also named.
             */
            const outcome = outcomeOf({
              control,
              status: 0,
              output: `${passLineOf({ control, },)}\n${passLineOf({ control: `${control}_beside_it`, },)}\n`,
            },);
            expect(outcome.passed,).toBe(false,);
            expect(outcome.failedBecause,).toContain('2 pass lines',);
          },
        },),
        it({
          name: 'refuses a run whose one pass line is another test, so a filter that drifted is never green',
          fn: async () => {
            /**
             The control a case reads.
             */
            const { control, } = rowAt({ at: 0, },);
            /**
             What a call reads as when its one passing test is a neighbour of the control.
             */
            const outcome = outcomeOf({
              control,
              status: 0,
              output: `${passLineOf({ control: `${control}_beside_it`, },)}\n`,
            },);
            expect(outcome.passed,).toBe(false,);
            expect(outcome.failedBecause,).toContain('is not this control',);
          },
        },),
        it({
          name: 'refuses a run that started nothing, which prints no PASS line at all',
          fn: async () => {
            /**
             The control a case reads.
             */
            const { control, } = rowAt({ at: 3, },);
            /**
             What nextest answers for a filter that matched no test.
             */
            const outcome = outcomeOf({
              control,
              status: 0,
              output: 'error: no tests to run\n',
            },);
            expect(outcome.passed,).toBe(false,);
            expect(outcome.failedBecause,).toContain('0 pass lines',);
          },
        },),
        it({
          name: 'refuses a failure beside a pass line, and a call that exited nonzero',
          fn: async () => {
            /**
             The control a case reads.
             */
            const { control, } = rowAt({ at: 2, },);
            /**
             What a suite that failed a neighbour of the control reads as.
             */
            const withFailure = outcomeOf({
              control,
              status: 0,
              output: `${passLineOf({ control, },)}\n        FAIL [   0.500s] (2/2) monochromatic-git-policy-cli a_module::tests::a_failing_control\n`,
            },);
            expect(withFailure.passed,).toBe(false,);
            expect(withFailure.failedBecause,).toContain('named a failure',);
            /**
             What a call that ended nonzero reads as, whatever it printed.
             */
            const exited = outcomeOf({
              control,
              status: 100,
              output: `${passLineOf({ control, },)}\n`,
            },);
            expect(exited.passed,).toBe(false,);
            expect(exited.failedBecause,).toContain('exited 100',);
          },
        },),
      ],
    },),
    describe({
      name: 'the count the step states and the verdict that reads it',
      children: [
        it({
          name: 'gives a failed call\'s own last words as the reason, never only the status',
          fn: async () => {
            expect(theCallsOwnReason({
              output: '   Compiling a\nrunuser: cannot set groups\n',
            },),).toBe('Compiling a | runuser: cannot set groups',);
            expect(theCallsOwnReason({ output: '\n\n', },),).toBe('it printed nothing at all',);
            /**
             A call that printed more than a control's own line holds is cut, so the line stays readable.
             */
            const long = theCallsOwnReason({ output: `${'x'.repeat(2_000)}\n`, },);
            expect(long.length,).toBeLessThanOrEqual(400,);
          },
        },),
        it({
          name: 'names the failing control\'s own panic, not only the runner\'s summary',
          fn: async () => {
            /**
             A failed control's output in the shape nextest prints it: its status line, the two captured streams, the
             separator, the summary and the runner's own error.
             */
            const captured = [
              '        FAIL [   1.321s] (1/1) monochromatic-git-policy-cli::native_binary service_commit::a_control',
              '  stdout ───',
              '',
              '    running 1 test',
              '    test service_commit::a_control ... FAILED',
              '',
              '  stderr ───',
              '    socket directory: Os { code: 13, kind: PermissionDenied, message: "Permission denied" }',
              '',
              "    thread 'service_commit::a_control' (32797) panicked at src/native/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_service_commit_tests.rs:225:10:",
              '    socket directory: Os { code: 13, kind: PermissionDenied, message: "Permission denied" }',
              '    note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace',
              '  Cancelling due to test failure',
              '────────────',
              '     Summary [   1.324s] 1 test run: 0 passed, 1 failed, 1460 skipped',
              '        FAIL [   1.321s] (1/1) monochromatic-git-policy-cli::native_binary service_commit::a_control',
              'error: test run failed',
            ].join('\n',);
            /**
             What the step would print as the reason.
             */
            const reason = theCallsOwnReason({ output: captured, },);
            expect(reason,).toContain('panicked at',);
            expect(reason,).toContain('socket directory',);
            expect(reason,).not.toContain('test run failed',);
          },
        },),
        it({
          name: 'states the count it measured, in a line the verdict finds',
          fn: async () => {
            expect(controlsRanLineOf({ passed: 4, },),).toBe(`${CONTROLS_RAN_MARK} 4 of 4`,);
            expect(controlsRanCountOf({ text: `${CONTROLS_RAN_MARK} 3 of 4\n`, },),).toEqual({
              kind: 'stated',
              count: 3,
            },);
            expect(controlsRanCountOf({ text: 'stage suite: 10 s, status 0\n', },),).toEqual({ kind: 'absent', },);
          },
        },),
        it({
          name: 'reads the last count line, so a log of two runs is read by the run that last stated one',
          fn: async () => {
            expect(controlsRanCountOf({
              text: `${CONTROLS_RAN_MARK} 1 of 4\n${CONTROLS_RAN_MARK} 4 of 4\n`,
            },),).toEqual({
              kind: 'stated',
              count: 4,
            },);
          },
        },),
        it({
          name: 'names a gate green on four of four and red on fewer or on no line at all',
          fn: async () => {
            /**
             A gate's log whose step stated all four passed.
             */
            const green = `${CONTROL_PASSED_MARK} PASS [ 0.051s] (1/1) pkg a\n${CONTROLS_RAN_MARK} 4 of 4\n`;
            expect(pidNamespaceControlsRan({ gateText: green, },),).toBe(true,);
            expect(pidNamespaceControlLinesOf({ gateText: green, },),).toEqual([
              'pid-namespace controls: 4 of 4 passed outside the containers on the machine, before the suite\'s container started',
            ],);
            /**
             A gate's log whose step stated three passed.
             */
            const three = pidNamespaceControlLinesOf({ gateText: `${CONTROL_FAILED_MARK} a_module::tests::a_control (the call exited 1)\n${CONTROLS_RAN_MARK} 3 of 4\n`, },);
            expect(pidNamespaceControlsRan({ gateText: `${CONTROLS_RAN_MARK} 3 of 4\n`, },),).toBe(false,);
            expect(three[0],).toContain('3 of 4',);
            expect(three[0],).toContain('not green',);
            /**
             A gate's log whose step never ran, which states no count at all.
             */
            const none = pidNamespaceControlLinesOf({ gateText: 'stage suite: 10 s, status 0\n', },);
            expect(pidNamespaceControlsRan({ gateText: '', },),).toBe(false,);
            expect(none[0],).toContain('not shown by this run',);
            expect(none[0],).toContain('not green',);
          },
        },),
      ],
    },),
    describe({
      name: 'the suite\'s image stating that the four ran elsewhere',
      children: [
        it({
          name: 'sets the one variable the statement reads, and no other run states it',
          fn: async () => {
            /**
             The Containerfile module's own text.
             */
            const image = await readFile(
              CONTAINERFILE_MODULE,
              'utf8',
            );
            expect(image,).toContain(`'${RAN_ELSEWHERE_VARIABLE}=1'`,);
            /**
             The image's environment lines, which are the words between the `environment: [` and the next `]`.
             */
            const named = image.split('\n',)
              .filter(function setsOne(line: string,): boolean {
                return line.trim()
                  .startsWith(`'CLI_GIT_`,);
              },);
            expect(named,).toHaveLength(4,);
          },
        },),
      ],
    },),
  ],
},);
