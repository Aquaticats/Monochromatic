/**
 What one whole rented gate answers: the status its call ends with, and the lines it prints for the three TypeScript
 checks started beside its suite.

 The defect these controls hold is one a real call met: on 2026-12-06 a whole gate on a rented machine printed
 `check test:unit: exit 1` and the call answered zero anyway, because the call counted the machine's own run and the four
 PID-namespace controls and printed the checks without counting them
 (`package/git-policy/cli/doc/the-gate-after-the-release-of-0.6.1-alpha.63-2026-12-06.md`). Its summary also printed
 `gate status: not shown by this run` for a run whose suite and Clippy had both finished.

 Each case drives the call itself, `bin/native-rented-gate.ts`'s `main`, against the package's stand-in `mvm`
 (`bin/stand-in-mvm-for-tests.ts`), whose answer to a read of the machine's own file is the file the fixture holds of that
 base name: the gate's log, the checks' log, the samples, the timeline and the log the script streams are the case's own
 text, and no provider, no machine and no network is reached.

 The lines those files must hold are written the way the machine's own producers write them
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
  createMvmStandIn,
  runAStandInDriver,
  type MvmStandIn,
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
 The first epoch second a case's fixture log is stamped with, which stands for the machine's own clock and no program's
 output.
 */
const FIRST_STAMP_SECONDS = 1_796_091_000;

/**
 The log the gate's own script streams, which is where the follower reads the status the script exited with
 (`bin/native-rented-gate-run.ts`, `GATE_STREAM_LOG`).
 */
const STREAM_LOG_NAME = 'rented-gate-stream.log';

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
 One check's own answer, written the way the script's own subshell writes it.

 @param name - the check's name, which is its task without the package prefix

 @param status - the status the check ended with

 @param secondsAfterTheFirst - how many seconds after {@link FIRST_STAMP_SECONDS} the check ended

 @returns the line as the checks' log holds it

 @example
 ```ts
 checkMark({ name: 'test:unit', status: 1, secondsAfterTheFirst: 4 });
 ```
 */
function checkMark({
  name,
  status,
  secondsAfterTheFirst,
}: {
  readonly name: string;
  readonly status: number;
  readonly secondsAfterTheFirst: number;
},): string {
  return stamped({
    line: `CHECKS-END: ${name} ${String(status,)}`,
    secondsAfterTheFirst,
  },);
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

 @param statuses - the status `test:unit`, `lint:types` and `lint:oxlint` answered, in that order; a status of `null`
 leaves that check's mark out, which is a check that left no answer

 @returns the log's whole text

 @example
 ```ts
 checksLogOf({ statuses: [0, 0, 0] });
 ```
 */
function checksLogOf({ statuses }: { readonly statuses: readonly CheckStatus[]; },): string {
  /**
   The checks the script starts, in the order it starts them, which is the order the statuses are given in.
   */
  const names = [
    'test:unit',
    'lint:types',
    'lint:oxlint',
  ];
  return [
    ...names.flatMap(function answered(name: string, at: number,): readonly string[] {
      /**
       The status this check answered, absent for a check the case leaves without an answer.
       */
      const status = statuses[at];
      if ((status === undefined) || (status === NO_ANSWER))
        return [];
      return [checkMark({
        name,
        status,
        secondsAfterTheFirst: 5,
      }),];
    },),
    '',
  ].join('\n',);
}

/**
 The checks' log of a run in which all three checks answered zero, which every case not about a red check uses.
 */
const GREEN_CHECKS_LOG = checksLogOf({ statuses: [
  0,
  0,
  0,
], },);

/**
 A gate's own log for a run that finished, whose own program answered the status the case gives.

 The log's four lines are the machine's own shapes: the step line of the four controls, one stage line from the gate's
 program, one from Clippy, and the end mark the script stamps after its program answered.

 @param gateStatus - the status the gate's program ended with, which its end mark carries

 @returns the log's whole text

 @example
 ```ts
 const log = finishedGateLogOf({ gateStatus: 1 });
 ```
 */
function finishedGateLogOf({ gateStatus }: { readonly gateStatus: number; },): string {
  return [
    stamped({
      line: CONTROLS_RAN_LINE,
      secondsAfterTheFirst: 1,
    }),
    stamped({
      line: `stage suite: 946 s, status ${gateStatus === 0 ? '0' : '100'}`,
      secondsAfterTheFirst: 2,
    }),
    stamped({
      line: 'stage clippy: 62 s, status 0',
      secondsAfterTheFirst: 3,
    }),
    stamped({
      line: `GATE-END=${String(gateStatus,)}`,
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
 The program a case runs to make one whole gate call, as `mise run //package/git-policy/cli:native:rented:gate` makes it.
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
 One case's whole call against a machine whose own files the case writes.

 @param step - the step the call names, which is `gate` for a whole gate and `checks` for the checks alone

 @param scriptStatus - the status the machine's own script ended with, which the status line of the log it streams carries

 @param gateLog - the gate's own log, as the machine wrote it; empty for a call that ran no gate

 @param checksLog - the checks' own log, as the machine wrote it

 @returns what the child wrote

 @example
 ```ts
 const call = await aGateCallWith({ step: 'gate', scriptStatus: 0, gateLog, checksLog });
 ```
 */
async function aGateCallWith({
  step,
  scriptStatus,
  gateLog,
  checksLog,
}: {
  readonly step: 'gate' | 'checks';
  readonly scriptStatus: number;
  readonly gateLog: string;
  readonly checksLog: string;
},): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  await using machine = await createMvmStandIn({ answers: machineAnswersOf(), },);
  await writeFile(
    join(
      machine.machineFiles,
      STREAM_LOG_NAME,
    ),
    `DONE=${String(scriptStatus,)}\n`,
  );
  await writeFile(
    join(
      machine.machineFiles,
      'rented-gate.log',
    ),
    gateLog,
  );
  await writeFile(
    join(
      machine.machineFiles,
      'rented-checks.log',
    ),
    checksLog,
  );
  await writeFile(
    join(
      machine.machineFiles,
      'rented-samples.txt',
    ),
    `${String(FIRST_STAMP_SECONDS + 1,)} 8166 \n`,
  );
  await writeFile(
    join(
      machine.machineFiles,
      'rented-timeline.log',
    ),
    `${String(FIRST_STAMP_SECONDS,)} gate-start\n${String(FIRST_STAMP_SECONDS + 4,)} gate-status\n`,
  );
  return await runAStandInDriver({
    program: gateCallDriverProgram,
    standIn: machine,
    variables: {
      RENTED_GATE_URL: `file://${join(import.meta.dirname, 'native-rented-gate.ts',)}`,
      CALL_WORDS: `--prefix ${CALL_PREFIX} ${step} ${CALL_NAME}`,
    },
  },);
}

/**
 One whole gate's call whose run, controls and checks all answered zero, which each case that changes one of them starts
 from.

 @returns what the child wrote

 @example
 ```ts
 const call = await aGreenGateCall();
 ```
 */
async function aGreenGateCall(): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  return await aGateCallWith({
    step: 'gate',
    scriptStatus: 0,
    gateLog: finishedGateLogOf({ gateStatus: 0, },),
    checksLog: GREEN_CHECKS_LOG,
  },);
}

await describe({
  name: '',
  children: [
    // Every case here drives one call whose step and launcher files land in the package's own log folder, under names of
    // the actions rather than of the cases, so the cases of one describe run one after another: two at once would write
    // each other's step file.
    describe({
      name: 'a whole rented gate whose three TypeScript checks answered',
      concurrency: 1,
      children: [
        it({
          name: 'ends zero when the run, the four controls and all three checks passed',
          fn: async () => {
            const call = await aGreenGateCall();
            expect(call.status,).toBe(0,);
            for (const name of [
              'test:unit',
              'lint:types',
              'lint:oxlint',
            ])
              expect(call.stdout,).toContain(`check ${name}: exit 0`,);
          },
        },),
        it({
          name: 'ends one and names the check when one check answered a status other than zero',
          fn: async () => {
            const call = await aGateCallWith({
              step: 'gate',
              scriptStatus: 0,
              gateLog: finishedGateLogOf({ gateStatus: 0, },),
              checksLog: checksLogOf({ statuses: [
                1,
                0,
                0,
              ], },),
            },);
            expect(call.status,).toBe(1,);
            expect(call.stdout,).toContain('check test:unit: exit 1, so this gate is not green',);
            // The two checks that passed are printed as they answered, so a reader sees which one is red.
            expect(call.stdout,).toContain('check lint:types: exit 0',);
            expect(call.stdout,).toContain('check lint:oxlint: exit 0',);
          },
        },),
        it({
          name: 'names a check the deadline stopped, and the deadline, rather than only its status',
          fn: async () => {
            const call = await aGateCallWith({
              step: 'gate',
              scriptStatus: 0,
              gateLog: finishedGateLogOf({ gateStatus: 0, },),
              checksLog: checksLogOf({ statuses: [
                STATUS_OF_A_COMMAND_TIMEOUT_STOPPED,
                0,
                0,
              ], },),
            },);
            expect(call.status,).toBe(1,);
            expect(call.stdout,).toContain(`check test:unit: exit ${String(STATUS_OF_A_COMMAND_TIMEOUT_STOPPED,)}, the status timeout gives a check it stopped at its ${String(CHECKS_DEADLINE_SECONDS,)} s deadline, so this gate is not green`,);
          },
        },),
        it({
          name: 'names a check that left no answer, and counts it red rather than passed',
          fn: async () => {
            const call = await aGateCallWith({
              step: 'gate',
              scriptStatus: 0,
              gateLog: finishedGateLogOf({ gateStatus: 0, },),
              checksLog: checksLogOf({ statuses: [
                NO_ANSWER,
                0,
                0,
              ], },),
            },);
            expect(call.status,).toBe(1,);
            expect(call.stdout,).toContain('check test:unit: left no answer in the checks\' log, so this gate is not green',);
          },
        },),
        it({
          name: 'ends one when the gate\'s own program was red, whatever the three checks answered',
          fn: async () => {
            const call = await aGateCallWith({
              step: 'gate',
              scriptStatus: 1,
              gateLog: finishedGateLogOf({ gateStatus: 1, },),
              checksLog: GREEN_CHECKS_LOG,
            },);
            expect(call.status,).toBe(1,);
            expect(call.stdout,).toContain('gate status: 1',);
          },
        },),
        it({
          name: 'ends one when the machine\'s log states no count of the four controls, whatever else passed',
          fn: async () => {
            const call = await aGateCallWith({
              step: 'gate',
              scriptStatus: 0,
              gateLog: stamped({
                line: 'GATE-END=0',
                secondsAfterTheFirst: 4,
              },),
              checksLog: GREEN_CHECKS_LOG,
            },);
            expect(call.status,).toBe(1,);
            expect(call.stdout,).toContain('pid-namespace controls: not shown by this run',);
          },
        },),
      ],
    },),
    describe({
      name: 'the status line a whole gate prints',
      concurrency: 1,
      children: [
        it({
          name: 'reads the status out of the end mark the machine stamped after its program answered',
          fn: async () => {
            const call = await aGreenGateCall();
            expect(call.stdout,).toContain('gate status: 0',);
            // The end mark was read, so the wall time it bounds is printed as a length rather than as not shown.
            expect(call.stdout,).not.toContain('gate wall time: not shown by this run',);
          },
        },),
        it({
          name: 'says from the log what ended the run when the log holds no end mark',
          fn: async () => {
            const call = await aGateCallWith({
              step: 'gate',
              scriptStatus: 0,
              gateLog: [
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
              checksLog: GREEN_CHECKS_LOG,
            },);
            expect(call.stdout,).toContain('gate status: not shown by this run, whose log holds no end mark: its last line is \'stage clippy: 62 s, status 0\', and the last step the machine marked is \'gate-status\'',);
          },
        },),
      ],
    },),
    describe({
      name: 'a checks call, which starts no gate',
      concurrency: 1,
      children: [
        it({
          name: 'names the one red check and ends one, as its script\'s own read-back did',
          fn: async () => {
            const call = await aGateCallWith({
              step: 'checks',
              scriptStatus: 1,
              gateLog: '',
              checksLog: checksLogOf({ statuses: [
                1,
                0,
                0,
              ], },),
            },);
            expect(call.stdout,).toContain('check test:unit: exit 1, so this gate is not green',);
            expect(call.status,).toBe(1,);
          },
        },),
        it({
          name: 'ends one when its script said zero and a mark this call read is not zero',
          fn: async () => {
            const call = await aGateCallWith({
              step: 'checks',
              scriptStatus: 0,
              gateLog: '',
              checksLog: checksLogOf({ statuses: [
                0,
                1,
                0,
              ], },),
            },);
            expect(call.status,).toBe(1,);
            expect(call.stdout,).toContain('check lint:types: exit 1, so this gate is not green',);
          },
        },),
        it({
          name: 'ends zero only when every check answered zero and its script answered zero',
          fn: async () => {
            const call = await aGateCallWith({
              step: 'checks',
              scriptStatus: 0,
              gateLog: '',
              checksLog: GREEN_CHECKS_LOG,
            },);
            expect(call.status,).toBe(0,);
            // A call that ran no gate reads no gate log, so its report says so rather than claiming a status.
            expect(call.stdout,).toContain('gate status: not shown by this run',);
          },
        },),
      ],
    },),
  ],
},);
