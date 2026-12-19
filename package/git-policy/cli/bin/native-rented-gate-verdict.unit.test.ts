/**
 What one whole rented gate answers: the status its call ends with, and the lines it prints for the three TypeScript
 checks started beside its suite.

 The defect these controls hold is one a real call met: on 2026-12-06 a whole gate on a rented machine printed
 `check test.unit: exit 1` and the call answered zero anyway, because the call counted the machine's own run and the four
 PID-namespace controls and printed the checks without counting them
 (`package/git-policy/cli/doc/the-gate-after-the-release-of-0.6.1-alpha.63-2026-12-06.md`). Its summary also printed
 `gate status: not shown by this run` for a run whose suite and Clippy had both finished.

 Two kinds of case measure that. One whole call is driven through `main` against the package's stand-in `mvm`, with the
 machine's own files handed over by `bin/stand-in-mvm-gate-call-for-tests.ts`: that call is the green one, and the two
 exit rules this round mends have files of their own (`a-whole-gate-whose-test-unit-check-exits-1-ends-non-zero` and
 `a-checks-call-whose-script-passed-a-mark-that-did-not`), because one call costs this host the worktree's snapshot and
 the control that starts every check reaching a stand-in `mvm` gives each file a minute.

 Every other rule is measured in a millisecond through the functions the call reads them with: `checksAnswerLinesOf` and
 `gateVerdictOf` in `bin/native-rented-gate-verdict.ts`, and `gateStatusLineOf` in `bin/native-rented-gate-summary.ts`.

 No claim about a real provider or a real machine rests on these cases. What they prove is what the call makes of the text
 a machine wrote.

 Unapproved and non-final: the owner declares completion.

 @module
 */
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
  notRunControlLinesFromLinesOf,
  notRunControlLinesOf,
} from './native-rented-gate-summary.ts';
import {
  checkSourceNameOf,
  RENTED_GATE_CHECK_TASKS,
} from './native-rented-gate-script.ts';
import {
  checksLogOf,
  gateLogOf,
  NO_ANSWER,
  runARentedGateCall,
  stamped,
} from './stand-in-mvm-gate-call-for-tests.ts';

/**
 The status `timeout` gives a command it stopped at its own bound, which is what a check the deadline ended answers.
 */
const STATUS_OF_A_COMMAND_TIMEOUT_STOPPED = 124;

/**
 The deadline a case's call gives each check, which the call's own default is, and which a line for a check stopped at it
 names.
 */
const CHECKS_DEADLINE_SECONDS = 900;

/**
 The word the machine's own step line begins with, written by the producer that runs the four controls outside the
 containers (`bin/native-rented-gate-pid-namespace-controls.ts`, `CONTROLS_RAN_MARK`).
 */
const CONTROLS_RAN_LINE = 'PID NAMESPACE CONTROLS RAN: 4 of 4';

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
            const call = await runARentedGateCall({
              step: 'gate',
              gateLog: gateLogOf({
                gateStatus: 0,
                controlsRan: true,
              },),
              checksLog: checksLogOf({ statuses: [
                0,
                0,
                0,
              ], },),
            },);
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
            const call = await runARentedGateCall({
              step: 'checks',
              gateLog: '',
              checksLog: checksLogOf({ statuses: [
                0,
                0,
                0,
              ], },),
            },);
            expect(call.status,).toBe(0,);
            for (const task of RENTED_GATE_CHECK_TASKS)
              expect(call.stdout,).toContain(`check ${checkSourceNameOf({ task, },)}: exit 0`,);
            // The log, the samples and the timeline on that machine are the gate run's before this call, so this call
            // prints none of that run's lines: no stage, no wall time and no status.
            expect(call.stdout,).not.toContain('gate status:',);
            expect(call.stdout,).not.toContain('stage ',);
            expect(call.stdout,).not.toContain('gate wall time:',);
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
            expect(answers.lines,).toContain('check test.unit: exit 1, so this gate is not green',);
            // The two checks that passed are printed as they answered, so a reader sees which one is red.
            expect(answers.lines,).toContain('check lint.types: exit 0',);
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
            expect(answers.lines,).toContain(`check test.unit: exit ${String(STATUS_OF_A_COMMAND_TIMEOUT_STOPPED,)}, the status timeout gives a check it stopped at its ${String(CHECKS_DEADLINE_SECONDS,)} s deadline, so this gate is not green`,);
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
            expect(answers.lines,).toContain('check test.unit: left no answer in the checks\' log, so this gate is not green',);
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
                  line: 'CHECKS-END: lint.oxlint 0',
                  secondsAfterTheFirst: 5,
                }),
                stamped({
                  line: 'CHECKS-END: test.unit 2',
                  secondsAfterTheFirst: 6,
                }),
                stamped({
                  line: 'CHECKS-END: lint.types 0',
                  secondsAfterTheFirst: 7,
                }),
                '',
              ].join('\n',),
              checksDeadlineSeconds: CHECKS_DEADLINE_SECONDS,
            },);
            expect(answers.lines,).toEqual([
              'check test.unit: exit 2, so this gate is not green',
              'check lint.types: exit 0',
              'check lint.oxlint: exit 0',
            ],);
          },
        },),
      ],
    },),

    //endregion What each check answered

    //region One whole gate's status

    describe({
      name: 'the controls a gate log names as not run',
      children: [
        it({
          name: 'names each control as not run, leaves out the four that ran on the machine, and counts none as passed',
          fn: async () => {
            /**
             A gate log holding one btrfs line, one zfs line, a repeated btrfs line, and one PID-namespace line that says
             the control ran elsewhere.
             */
            const gateText = [
              stamped({
                line: '    BTRFS CONTROL NOT RUN: a_module::tests::a_control (fixture root is on ext4; the host task native:test:host:btrfs covers it)',
                secondsAfterTheFirst: 1,
              }),
              stamped({
                line: '    PID NAMESPACE CONTROL NOT RUN: a_module::tests::a_control (it ran at the machine itself)',
                secondsAfterTheFirst: 2,
              }),
              stamped({
                line: '    ZFS CONTROL NOT RUN: b_module::tests::b_control (fixture root is on ext4; the guest fixture runs it)',
                secondsAfterTheFirst: 3,
              }),
              stamped({
                line: '    BTRFS CONTROL NOT RUN: a_module::tests::a_control (fixture root is on ext4; the host task native:test:host:btrfs covers it)',
                secondsAfterTheFirst: 4,
              }),
              '',
            ].join('\n',);
            expect(notRunControlLinesOf({ gateText, },),).toEqual([
              'not run: BTRFS CONTROL NOT RUN: a_module::tests::a_control',
              'not run: ZFS CONTROL NOT RUN: b_module::tests::b_control',
              'not run: 2 controls this run\'s log names as not run, none of them counted as passed',
            ],);
          },
        }),
        it({
          name: 'names the controls an unstamped run log holds and counts them',
          fn: async () => {
            expect(notRunControlLinesFromLinesOf({
              lines: [
                '    ZFS CONTROL NOT RUN: a_module::tests::a_control (fixture root is on btrfs)',
                '    ZFS CONTROL NOT RUN: a_module::tests::a_control (fixture root is on btrfs)',
                '    BTRFS CONTROL NOT RUN: b_module::tests::b_control (fixture root is on tmpfs)',
              ],
            },),).toEqual([
              'not run: ZFS CONTROL NOT RUN: a_module::tests::a_control',
              'not run: BTRFS CONTROL NOT RUN: b_module::tests::b_control',
              'not run: 2 controls this run\'s log names as not run, none of them counted as passed',
            ],);
          },
        }),
        it({
          name: 'names no line when the log names no control as not run, so a gate that ran everything carries no not-run line',
          fn: async () => {
            expect(notRunControlLinesOf({
              gateText: gateLogOf({
                gateStatus: 0,
                controlsRan: true,
              },),
            },),).toEqual([],);
          },
        }),
      ],
    },),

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
              timelineText: `${stamped({
                line: 'gate-start',
                secondsAfterTheFirst: 0,
              },)}\n`,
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
              timelineText: `${stamped({
                line: 'gate-start',
                secondsAfterTheFirst: 0,
              },)}\n${stamped({
                line: 'gate-status',
                secondsAfterTheFirst: 3,
              },)}\n`,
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
