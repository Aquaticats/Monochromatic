/**
 What one whole rented gate answers: the status its call ends with, and the lines it prints for the three TypeScript
 checks started beside its suite.

 The defect these controls hold is one a real call met: on 2026-12-06 a whole gate on a rented machine printed
 `check test:unit: exit 1` and the call answered zero anyway, because the call counted the machine's own run and the four
 PID-namespace controls and printed the checks without counting them
 (`package/git-policy/cli/doc/the-gate-after-the-release-of-0.6.1-alpha.63-2026-12-06.md`). Its summary also printed
 `gate status: not shown by this run` for a run whose suite and Clippy had both finished.

 Two groups measure that. The first drives the call itself, `bin/native-rented-gate.ts`'s `main`, once, against the
 package's stand-in `mvm` (`bin/stand-in-mvm-for-tests.ts`), whose answer to a read of the machine's own file is the file
 the fixture holds of that base name: the gate's log, the checks' log, the samples, the timeline and the log the script
 streams are the case's own text, and no provider, no machine and no network is reached. One whole call costs the machine
 nothing and this host about twenty seconds, most of it the worktree's snapshot, so exactly one of them is driven here and
 the control that walks every check reaching a stand-in `mvm` gives it a minute.

 The second group measures each rule of the verdict and of the status line on its own, through the two functions the call
 reads them with: every arm a whole call would have to be started for, and each of them in a millisecond.

 The lines the fixtures hold are written the way the machine's own producers write them
 (`bin/native-rented-gate-script.ts`): `<the machine's epoch second> <the line>` for a log, one such line per check mark,
 `GATE-END=<status>` for the line the script stamps after the gate's program answered, and `DONE=<status>` for the status
 line the detached launcher appends to the log it streams. The epoch seconds here are made up, because they stand for no
 program's output: they are a clock, and the reader only orders lines by them.

 No claim about a real provider or a real machine rests on these cases. What they prove is what the call makes of the text
 a machine wrote.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import {
  writeFile,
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
  checksAnswerLinesOf,
  gateVerdictOf,
} from './native-rented-gate-verdict.ts';
import {
  gateStatusLineOf,
} from './native-rented-gate-summary.ts';
import {
  checkSourceNameOf,
  RENTED_GATE_CHECK_TASKS,
} from './native-rented-gate-script.ts';
import {
  createMvmStandIn,
  runAStandInDriver,
  type StandInAnswer,
} from './stand-in-mvm-for-tests.ts';

/**
 The round's own prefix a case gives its gate call, which is no constant of any source file.
 */
const CALL_PREFIX = 'zc-';

/**
 The machine a case's call names, which begins with {@link CALL_PREFIX}.
 */
const CALL_NAME = 'zc-r1';

/**
 The status `timeout` gives a command it stopped at its own bound, which is what a check the deadline ended answers.
 */
const STATUS_OF_A_COMMAND_TIMEOUT_STOPPED = 124;

/**
 The word the machine's own step line begins with, written by the producer that runs the four controls outside the
 containers (`bin/native-rented-gate-pid-namespace-controls.ts`, `CONTROLS_RAN_MARK`).
 */
const CONTROLS_RAN_LINE = 'PID NAMESPACE CONTROLS RAN: 4 of 4';

/**
 The mark the machine's script stamps after the gate's program answered, followed by the status it exited with
 (`GATE_END_MARK`, `bin/native-rented-gate-script.ts`).
 */
const GATE_END_MARK = 'GATE-END=';

/**
 The first epoch second a case's fixture log is stamped with, which stands for the machine's own clock and no program's
 output.
 */
const FIRST_STAMP_SECONDS = 1_796_091_000;

/**
 The kernel release the stand-in machine answers `uname --kernel-release` with, which the gate's own line prints.

 It is the release the catalogue's `Ubuntu 26.04` booted on 2026-12-02
 (`doc/the-gate-machines-image-and-what-its-kernel-answers-2026-12-02.md`), and no claim about a real machine rests on a
 case that reads it.
 */
const STAND_IN_KERNEL_RELEASE = '7.0.0-28-generic';

/**
 The deadline a case's call gives each check, which the call's own default is, and which a line for a check stopped at it
 names.
 */
const CHECKS_DEADLINE_SECONDS = 900;

/**
 One line of a fixture's log, stamped the way the machine's filter stamps it.

 @param line - the line the producer wrote

 @param secondsAfterTheFirst - how many seconds after {@link FIRST_STAMP_SECONDS} the machine wrote it

 @returns the line as the log holds it

 @example
 ```ts
 stamped({ line: 'stage suite: 946 s, status 0', secondsAfterTheFirst: 3 });
 ```
 */
function stamped({
  line,
  secondsAfterTheFirst,
}: {
  readonly line: string;
  readonly secondsAfterTheFirst: number;
},): string {
  return `${String(FIRST_STAMP_SECONDS + secondsAfterTheFirst,)} ${line}`;
}

/**
 What one check answered in a case: its status, or that it left no answer at all.
 */
type CheckStatus = number | typeof NO_ANSWER;

/**
 The word a case writes for a check that never answered, which is no status a producer could answer with.
 */
const NO_ANSWER = 'no-answer';

/**
 The checks' log of a run whose three checks answered the statuses a case gives, in the script's own order.

 @param statuses - what `test:unit`, `lint:types` and `lint:oxlint` answered, in that order; {@link NO_ANSWER} leaves that
   check's mark out, which is a check that left no answer

 @returns the log's whole text

 @example
 ```ts
 checksLogOf({ statuses: [0, 0, 0] });
 ```
 */
function checksLogOf({ statuses }: { readonly statuses: readonly CheckStatus[]; },): string {
  return [
    ...RENTED_GATE_CHECK_TASKS.flatMap(function answered(task: string, at: number,): readonly string[] {
      /**
       What this check answered, absent for a check the case leaves without an answer.
       */
      const status = statuses[at];
      if ((status === undefined) || (status === NO_ANSWER))
        return [];
      return [stamped({
        line: `CHECKS-END: ${checkSourceNameOf({ task, },)} ${String(status,)}`,
        secondsAfterTheFirst: 5,
      }),];
    },),
    '',
  ].join('\n',);
}

/**
 A gate's own log for a run that finished, whose own program answered the status the case gives.

 @param gateStatus - the status the gate's program ended with, which its end mark carries

 @param controlsRan - whether the log carries the four controls' count line

 @returns the log's whole text

 @example
 ```ts
 const log = gateLogOf({ gateStatus: 1, controlsRan: true });
 ```
 */
function gateLogOf({
  gateStatus,
  controlsRan,
}: {
  readonly gateStatus: number;
  readonly controlsRan: boolean;
},): string {
  return [
    ...(controlsRan
      ? [stamped({
        line: CONTROLS_RAN_LINE,
        secondsAfterTheFirst: 1,
      }),]
      : []),
    stamped({
      line: 'stage clippy: 62 s, status 0',
      secondsAfterTheFirst: 3,
    }),
    stamped({
      line: `${GATE_END_MARK}${String(gateStatus,)}`,
      secondsAfterTheFirst: 4,
    }),
    '',
  ].join('\n',);
}

/**
 The answers a case's stand-in gives for the calls a gate makes, in the order the call makes them.

 The three `mvm exec` answers are the two preparations' launchers and the machine's own `uname --kernel-release`; the
 queue's last answer repeats for any call after them, which is the gate script's own launcher. Every other read a call
 makes is answered from the fixture's own folder (`standInMachineFilesVariable`, `bin/stand-in-mvm-for-tests.ts`), so no
 case depends on the order those reads take.

 @returns the fixture's answers

 @example
 ```ts
 const answers = machineAnswersOf();
 ```
 */
function machineAnswersOf(): Readonly<Record<string, readonly StandInAnswer[]>> {
  return {
    list: [{ status: 0, stdout: '', },],
    push: [{ status: 0, },],
    exec: [
      { status: 0, },
      { status: 0, },
      {
        status: 0,
        stdout: `${STAND_IN_KERNEL_RELEASE}\n`,
      },
    ],
  };
}

/**
 The program the one case runs to make a whole gate call, as `mise run //package/git-policy/cli:native:rented:gate` makes
 it.
 */
const gateCallDriverProgram = `
const { main } = await import(process.env.RENTED_GATE_URL)
try {
  process.exitCode = await main({ argv: process.env.CALL_WORDS.split(' ') })
} catch (error) {
  process.stderr.write('refusal ' + String(error.name) + ': ' + String(error.message) + String.fromCharCode(10))
  process.exitCode = 1
}
`;

/**
 One whole gate's call whose own program, four controls and three checks all answered zero, against a machine whose own
 files this case writes.

 The four files are the machine's own records: the gate's own log, the checks' log, the samples, and the timeline of step
 marks. The log the script streams is not among them, because its name carries the call's own token, which a case cannot
 know; the stand-in answers a page of a log its folder holds none of with the status line a script that ended zero writes,
 which is what the launcher's own end answers here.

 @returns what the child wrote

 @example
 ```ts
 const call = await aGreenGateCall();
 ```
 */
async function aGreenGateCall({ step = 'gate' }: { readonly step?: 'gate' | 'checks'; } = {},): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  await using machine = await createMvmStandIn({ answers: machineAnswersOf(), },);
  /**
   The four files the machine holds, each with the name the call reads it by.
   */
  const files = [
    ['rented-gate.log', gateLogOf({
      gateStatus: 0,
      controlsRan: true,
    },),],
    ['rented-checks.log', checksLogOf({ statuses: [
      0,
      0,
      0,
    ], },),],
    ['rented-samples.txt', `${String(FIRST_STAMP_SECONDS + 1,)} 8166 \n`,],
    ['rented-timeline.log', `${String(FIRST_STAMP_SECONDS,)} gate-start\n${String(FIRST_STAMP_SECONDS + 4,)} gate-status\n`,],
  ] as const;
  await Promise.all(files.map(async function writeOne([name, text,]: readonly [string, string,],): Promise<void> {
    await writeFile(
      join(
        machine.machineFiles,
        name,
      ),
      text,
    );
  },),);
  return await runAStandInDriver({
    program: gateCallDriverProgram,
    standIn: machine,
    variables: {
      RENTED_GATE_URL: `file://${join(import.meta.dirname, 'native-rented-gate.ts',)}`,
      CALL_WORDS: `--prefix ${CALL_PREFIX} ${step} ${CALL_NAME}`,
    },
  },);
}

await describe({
  name: '',
  children: [
    //region One whole call, driven against a stand-in machine

    describe({
      name: 'a whole rented gate driven against a stand-in machine',
      children: [
        it({
          name: 'ends zero and prints every check at zero when the run, the four controls and the checks all passed',
          fn: async () => {
            const call = await aGreenGateCall();
            expect(call.status,).toBe(0,);
            for (const task of RENTED_GATE_CHECK_TASKS)
              expect(call.stdout,).toContain(`check ${checkSourceNameOf({ task, },)}: exit 0`,);
            // The end mark was read, so the run's status is printed as the status it carries.
            expect(call.stdout,).toContain('gate status: 0',);
            expect(call.stdout,).not.toContain('gate wall time: not shown by this run',);
          },
          // One call costs this host the worktree's snapshot, which is about twenty seconds; a minute is the bound the
          // control that starts every check reaching a stand-in `mvm` gives it.
          timeout: 90_000,
        },),
      ],
    },),

    //endregion One whole call, driven against a stand-in machine

    //region A checks call, which starts no gate

    describe({
      name: 'a checks call driven against a stand-in machine',
      children: [
        it({
          name: 'prints its three checks and no line of a gate\'s report, which is another run\'s on a used machine',
          fn: async () => {
            const call = await aGreenGateCall({ step: 'checks', },);
            expect(call.status,).toBe(0,);
            for (const task of RENTED_GATE_CHECK_TASKS)
              expect(call.stdout,).toContain(`check ${checkSourceNameOf({ task, },)}: exit 0`,);
            // The log, the samples and the timeline on that machine are the gate run's before this call, so this call
            // prints none of that run's lines: no stage, no wall time and no status.
            expect(call.stdout,).not.toContain('gate status:',);
            expect(call.stdout,).not.toContain('stage ');
            expect(call.stdout,).not.toContain('gate wall time:');
          },
          // The second whole call of this file costs the same snapshot as the first, and the sweep's bound is a minute.
          timeout: 90_000,
        },),
      ],
    },),

    //endregion A checks call, which starts no gate

    //region What each check answered

    describe({
      name: 'the three checks as the call prints them',
      children: [
        it({
          name: 'prints a check that answered zero as a pass, and counts it so',
          fn: async () => {
            const answers = checksAnswerLinesOf({
              checksText: checksLogOf({ statuses: [
                0,
                0,
                0,
              ], },),
              checksDeadlineSeconds: CHECKS_DEADLINE_SECONDS,
            },);
            expect(answers.lines,).toHaveLength(RENTED_GATE_CHECK_TASKS.length,);
            for (const task of RENTED_GATE_CHECK_TASKS)
              expect(answers.lines,).toContain(`check ${checkSourceNameOf({ task, },)}: exit 0`,);
            expect(answers.everyCheckPassed,).toBe(true,);
          },
        },),
        it({
          name: 'names a check that answered a status other than zero, and counts the gate red',
          fn: async () => {
            const answers = checksAnswerLinesOf({
              checksText: checksLogOf({ statuses: [
                1,
                0,
                0,
              ], },),
              checksDeadlineSeconds: CHECKS_DEADLINE_SECONDS,
            },);
            expect(answers.lines,).toContain('check test:unit: exit 1, so this gate is not green',);
            // The two checks that passed are printed as they answered, so a reader sees which one is red.
            expect(answers.lines,).toContain('check lint:types: exit 0',);
            expect(answers.everyCheckPassed,).toBe(false,);
          },
        },),
        it({
          name: 'names a check the deadline stopped, and the deadline, rather than only its status',
          fn: async () => {
            const answers = checksAnswerLinesOf({
              checksText: checksLogOf({ statuses: [
                STATUS_OF_A_COMMAND_TIMEOUT_STOPPED,
                0,
                0,
              ], },),
              checksDeadlineSeconds: CHECKS_DEADLINE_SECONDS,
            },);
            expect(answers.lines,).toContain(`check test:unit: exit ${String(STATUS_OF_A_COMMAND_TIMEOUT_STOPPED,)}, the status timeout gives a check it stopped at its ${String(CHECKS_DEADLINE_SECONDS,)} s deadline, so this gate is not green`,);
            expect(answers.everyCheckPassed,).toBe(false,);
          },
        },),
        it({
          name: 'names a check that left no answer, and counts it red rather than passed',
          fn: async () => {
            const answers = checksAnswerLinesOf({
              checksText: checksLogOf({ statuses: [
                NO_ANSWER,
                0,
                0,
              ], },),
              checksDeadlineSeconds: CHECKS_DEADLINE_SECONDS,
            },);
            expect(answers.lines,).toContain('check test:unit: left no answer in the checks\' log, so this gate is not green',);
            expect(answers.everyCheckPassed,).toBe(false,);
          },
        },),
        it({
          name: 'prints one line per check in the order the script starts them, whatever order the marks arrived in',
          fn: async () => {
            const answers = checksAnswerLinesOf({
              // The three run beside each other, so their marks reach the log in the machine's order and not the script's.
              checksText: [
                stamped({
                  line: 'CHECKS-END: lint:oxlint 0',
                  secondsAfterTheFirst: 5,
                }),
                stamped({
                  line: 'CHECKS-END: test:unit 2',
                  secondsAfterTheFirst: 6,
                }),
                stamped({
                  line: 'CHECKS-END: lint:types 0',
                  secondsAfterTheFirst: 7,
                }),
                '',
              ].join('\n',),
              checksDeadlineSeconds: CHECKS_DEADLINE_SECONDS,
            },);
            expect(answers.lines,).toEqual([
              'check test:unit: exit 2, so this gate is not green',
              'check lint:types: exit 0',
              'check lint:oxlint: exit 0',
            ],);
          },
        },),
      ],
    },),

    //endregion What each check answered

    //region One whole gate's status

    describe({
      name: 'one whole gate\'s status',
      children: [
        it({
          name: 'is zero only when the run, the four controls and the three checks all passed',
          fn: async () => {
            expect(gateVerdictOf({
              gateRunStatus: 0,
              controlsRan: true,
              checksPassed: true,
            },),).toBe(0,);
            expect(gateVerdictOf({
              gateRunStatus: 1,
              controlsRan: true,
              checksPassed: true,
            },),).toBe(1,);
            expect(gateVerdictOf({
              gateRunStatus: 0,
              controlsRan: false,
              checksPassed: true,
            },),).toBe(1,);
            expect(gateVerdictOf({
              gateRunStatus: 0,
              controlsRan: true,
              checksPassed: false,
            },),).toBe(1,);
          },
        },),
      ],
    },),

    //endregion One whole gate's status

    //region The status line

    describe({
      name: 'the status line a whole gate prints',
      children: [
        it({
          name: 'reads the status out of the end mark the machine stamped after its program answered',
          fn: async () => {
            expect(gateStatusLineOf({
              gateText: gateLogOf({
                gateStatus: 1,
                controlsRan: true,
              },),
              timelineText: `${String(FIRST_STAMP_SECONDS,)} gate-start\n`,
            },),).toBe('gate status: 1',);
          },
        },),
        it({
          name: 'says from the log what ended the run when the log holds no end mark',
          fn: async () => {
            expect(gateStatusLineOf({
              gateText: [
                stamped({
                  line: CONTROLS_RAN_LINE,
                  secondsAfterTheFirst: 1,
                }),
                stamped({
                  line: 'stage clippy: 62 s, status 0',
                  secondsAfterTheFirst: 3,
                }),
                '',
              ].join('\n',),
              timelineText: `${String(FIRST_STAMP_SECONDS,)} gate-start\n${String(FIRST_STAMP_SECONDS + 3,)} gate-status\n`,
            },),).toBe('gate status: not shown by this run, whose log holds no end mark: its last line is \'stage clippy: 62 s, status 0\', and the last step the machine marked is \'gate-status\'',);
          },
        },),
        it({
          name: 'names the last line alone when the timeline shows no step either',
          fn: async () => {
            expect(gateStatusLineOf({
              gateText: stamped({
                line: 'a line the machine wrote last',
                secondsAfterTheFirst: 2,
              },),
              timelineText: '',
            },),).toBe('gate status: not shown by this run, whose log holds no end mark: its last line is \'a line the machine wrote last\'',);
          },
        },),
        it({
          name: 'says only that this run shows no status when it holds no log at all',
          fn: async () => {
            expect(gateStatusLineOf({
              gateText: '',
              timelineText: '',
            },),).toBe('gate status: not shown by this run',);
          },
        },),
      ],
    },),

    //endregion The status line
  ],
},);
