import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { NativeGateError, } from './native-gate-error.ts';
import {
  answerFileNameOf,
  answersDirectoryOf,
  checkAnswersSchemaVersion,
  checksLogPathOf,
  checksUnitNameOf,
  endedAnswerFileName,
  namedChecks,
  recordedCheckTasks,
  scopeLabelOfTask,
  startedAnswerFileName,
  writeAnswersEnded,
  writeAnswersStarted,
  writeCheckAnswerFile,
} from './native-check-answers.ts';
import { readGateCheckAnswers, } from './native-check-answers-reading.ts';
import { createGateScratchDirectory, } from './stand-in-gate-programs-for-tests.ts';

/**
 The gate a test's answers belong to, named as `native:gate:main-tip` names one: the worktree's stem, the commit the gate
 was moved to, and the moment the unit started.
 */
const gateUnit = 'gpc-gate-under-test-on-0123456789-20261130T101500-0500';

/**
 The commit the gate above was moved to, as `git rev-parse --short=10` prints it.
 */
const gateCommit = '0123456789';

/**
 The gate unit another test's check run belongs to, which is a newer run of the same worktree at another commit.

 It is the answer a reader must never take for this gate's, however much newer its folder is.
 */
const otherGateUnit = 'gpc-gate-under-test-on-fedcba9876-20261130T110000-0500';

/**
 The commit that other gate was moved to.
 */
const otherGateCommit = 'fedcba9876';

/**
 The tasks a fixture run starts, which are this package's own when nothing names others.
 */
const fixtureTasks: readonly string[] = [
  '//package/a:test:unit',
  '//package/a:lint:types',
];

/**
 What one read answered: that it refused, with the words of the refusal, or that it read.
 */
type Refusal =
  | {
    /**
     Marks a read that refused.
     */
    readonly kind: 'refused';
    /**
     What the refusal says.
     */
    readonly message: string;
  }
    | {
    /**
     Marks a read that answered.
     */
      readonly kind: 'answered';
    };

/**
 Reads one record and answers the refusal, when the read refused.

 @param read - the read to make

 @returns the refusal's words, or that the read answered

 @example
 ```ts
 await refusalOf({ read: async () => await readGateCheckAnswers({ logPath }) });
 ```
 */
async function refusalOf({ read }: { readonly read: () => Promise<unknown>; }): Promise<Refusal> {
  try {
    await read();
    return { kind: 'answered', };
  }
  catch (error) {
    return {
      kind: 'refused',
      message: error instanceof NativeGateError ? error.message : String(error),
    };
  }
}

await describe({
  name: '',
  children: [
    describe({
      name: scopeLabelOfTask.name,
      children: [
        it({
          name: 'names a label after the task, in the characters a unit name and a file name hold',
          fn: async () => {
            expect(scopeLabelOfTask({ task: '//package/git-policy/cli:test:unit', }),).toBe('package-git-policy-cli-test-unit',);
          },
        }),
        it({
          name: 'writes a run of unusable characters once, so a label holds no empty word',
          fn: async () => {
            expect(scopeLabelOfTask({ task: '//a::b', }),).toBe('a-b',);
          },
        }),
        it({
          name: 'refuses a task whose name holds nothing a label can be made of',
          fn: async () => {
            expect(() => {
              scopeLabelOfTask({ task: '///', });
            },).toThrow(NativeGateError,);
          },
        }),
      ],
    }),
    describe({
      name: namedChecks.name,
      children: [
        it({
          name: 'gives every task of the run a label of its own, numbering a repeat',
          fn: async () => {
            expect(namedChecks({ tasks: ['//a:b', '//a:b', '//a:c',], }),).toEqual([
              {
                task: '//a:b',
                label: 'a-b',
              },
              {
                task: '//a:b',
                label: 'a-b-2',
              },
              {
                task: '//a:c',
                label: 'a-c',
              },
            ],);
          },
        }),
        it({
          name: 'names this package\'s own three checks when nothing names others, the lint last',
          fn: async () => {
            expect(namedChecks({ tasks: recordedCheckTasks, })
              .map(function taskOf(check) {
                return check.task;
              }),).toEqual([
                '//package/git-policy/cli:test:unit',
                '//package/git-policy/cli:lint:types',
                '//package/git-policy/cli:lint:oxlint',
              ],);
          },
        }),
      ],
    }),
    describe({
      name: 'the folder one gate\'s answers lie in',
      children: [
        it({
          name: 'is named after the gate\'s own log file, so an answer folder names the gate and the commit',
          fn: async () => {
            /**
             The gate's log path, as the launcher writes it.
             */
            const logPath = `/l/${gateUnit}.log`;
            expect(answersDirectoryOf({ logPath, }),).toBe(`/l/${gateUnit}-ts-checks`,);
            expect(checksLogPathOf({ logPath, }),).toBe(`/l/${gateUnit}-ts-checks.log`,);
          },
        }),
        it({
          name: 'is named after a log path that carries no .log suffix as it stands',
          fn: async () => {
            expect(answersDirectoryOf({ logPath: '/l/gate', }),).toBe('/l/gate-ts-checks',);
            expect(checksLogPathOf({ logPath: '/l/gate', }),).toBe('/l/gate-ts-checks.log',);
          },
        }),
        it({
          name: 'names the checks\' unit after the gate\'s own unit',
          fn: async () => {
            expect(checksUnitNameOf({ gateUnit, }),).toBe(`${gateUnit}-ts-checks`,);
            expect(answerFileNameOf({ label: 'package-a-test-unit', }),).toBe('package-a-test-unit.json',);
          },
        }),
      ],
    }),
    describe({
      name: readGateCheckAnswers.name,
      children: [
        it({
          name: 'says nothing was started when the gate\'s own folder holds no record',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'git-policy-check-answers-', });
            expect(await readGateCheckAnswers({ logPath: join(
              scratch.path,
              `${gateUnit}.log`
            ), }),).toEqual({ kind: 'not-started', },);
          },
        }),
        it({
          name: 'reads back the run it was given, with the checks it started and no answer yet',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'git-policy-check-answers-', });
            /**
             The gate's log path, whose folder the answers are written beside.
             */
            const logPath = join(
              scratch.path,
              `${gateUnit}.log`
            );
            /**
             The folder the answers go in.
             */
            const directory = answersDirectoryOf({ logPath, });
            await writeAnswersStarted({
              directory,
              gate: gateUnit,
              unit: checksUnitNameOf({ gateUnit, }),
              commit: gateCommit,
              worktree: '/w',
              checks: namedChecks({ tasks: fixtureTasks, }),
            });
            /**
             What the reader finds.
             */
            const read = await readGateCheckAnswers({ logPath, });
            expect(read.kind,).toBe('started',);
            if (read.kind !== 'started')
              return;
            expect(read.gate,).toBe(gateUnit,);
            expect(read.unit,).toBe(`${gateUnit}-ts-checks`,);
            expect(read.commit,).toBe(gateCommit,);
            expect(read.worktree,).toBe('/w',);
            expect(read.checks.map(function taskOf(check) {
              return check.task;
            }),).toEqual(fixtureTasks,);
            expect(read.end,).toEqual({ kind: 'running', },);
            expect(read.answers.size,).toBe(0,);
          },
        }),
        it({
          name: 'reads each check\'s answer as it stood when the check ended, and the status the run ended with',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'git-policy-check-answers-', });
            /**
             The gate's log path.
             */
            const logPath = join(
              scratch.path,
              `${gateUnit}.log`
            );
            /**
             The folder the answers go in.
             */
            const directory = answersDirectoryOf({ logPath, });
            /**
             The checks the run starts, which are the ones their answers are named after.
             */
            const checks = namedChecks({ tasks: fixtureTasks, });
            await writeAnswersStarted({
              directory,
              gate: gateUnit,
              unit: checksUnitNameOf({ gateUnit, }),
              commit: gateCommit,
              worktree: '/w',
              checks,
            });
            await writeCheckAnswerFile({
              directory,
              label: checks[0]?.label ?? '',
              answer: {
                task: fixtureTasks[0] ?? '',
                scope: 'gpc-check-a-20261130T101500-0500-token',
                passed: true,
                lines: ['//package/a:test:unit: exit 0', '3 unit test files, 3 suites reported PASS',],
              },
            });
            await writeCheckAnswerFile({
              directory,
              label: checks[1]?.label ?? '',
              answer: {
                task: fixtureTasks[1] ?? '',
                scope: 'gpc-check-b-20261130T101500-0500-token',
                passed: false,
                lines: ['//package/a:lint:types: exit 2', 'error TS2322: Type string is not assignable',],
              },
            });
            await writeAnswersEnded({
              directory,
              status: 2,
            });
            /**
             What the reader finds.
             */
            const read = await readGateCheckAnswers({ logPath, });
            expect(read.kind,).toBe('started',);
            if (read.kind !== 'started')
              return;
            expect(read.end,).toEqual({
              kind: 'ended',
              status: 2,
            },);
            expect(read.answers.get(fixtureTasks[0] ?? ''),).toEqual({
              task: fixtureTasks[0],
              scope: 'gpc-check-a-20261130T101500-0500-token',
              passed: true,
              lines: ['//package/a:test:unit: exit 0', '3 unit test files, 3 suites reported PASS',],
            },);
            expect(read.answers.get(fixtureTasks[1] ?? '')?.passed,).toBe(false,);
          },
        }),
        it({
          name: 'reads this gate\'s answers and never the newer answers of another commit beside them',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'git-policy-check-answers-', });
            /**
             This gate's log path.
             */
            const logPath = join(
              scratch.path,
              `${gateUnit}.log`
            );
            /**
             Another gate's log path, whose commit is another one and whose folder is written second.
             */
            const otherLogPath = join(
              scratch.path,
              `${otherGateUnit}.log`
            );
            await writeAnswersStarted({
              directory: answersDirectoryOf({ logPath, }),
              gate: gateUnit,
              unit: checksUnitNameOf({ gateUnit, }),
              commit: gateCommit,
              worktree: '/w',
              checks: namedChecks({ tasks: fixtureTasks, }),
            });
            await writeAnswersStarted({
              directory: answersDirectoryOf({ logPath: otherLogPath, }),
              gate: otherGateUnit,
              unit: checksUnitNameOf({ gateUnit: otherGateUnit, }),
              commit: otherGateCommit,
              worktree: '/w',
              checks: namedChecks({ tasks: fixtureTasks, }),
            });
            /**
             What the reader finds, asked for this gate.
             */
            const read = await readGateCheckAnswers({ logPath, });
            expect(read.kind,).toBe('started',);
            if (read.kind !== 'started')
              return;
            expect(read.gate,).toBe(gateUnit,);
            expect(read.commit,).toBe(gateCommit,);
          },
        }),
        it({
          name: 'refuses a start record that is there and is no JSON object, naming the file',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'git-policy-check-answers-', });
            /**
             The gate's log path.
             */
            const logPath = join(
              scratch.path,
              `${gateUnit}.log`
            );
            /**
             The folder the answers go in.
             */
            const directory = answersDirectoryOf({ logPath, });
            await writeAnswersStarted({
              directory,
              gate: gateUnit,
              unit: checksUnitNameOf({ gateUnit, }),
              commit: gateCommit,
              worktree: '/w',
              checks: namedChecks({ tasks: fixtureTasks, }),
            });
            await writeFile(
              join(
                directory,
                startedAnswerFileName
              ),
              'not a record\n',
            );
            /**
             What the read refused with.
             */
            let caught: unknown;
            try {
              await readGateCheckAnswers({ logPath, });
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(NativeGateError,);
            expect((caught as Error).message,).toContain(startedAnswerFileName,);
          },
        }),
        it({
          name: 'refuses a record with no schema version of this record\'s shape, and reads one that has it',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'git-policy-check-answers-', });
            /**
             The gate's log path.
             */
            const logPath = join(
              scratch.path,
              `${gateUnit}.log`
            );
            /**
             The folder the answers go in.
             */
            const directory = answersDirectoryOf({ logPath, });
            await writeAnswersStarted({
              directory,
              gate: gateUnit,
              unit: checksUnitNameOf({ gateUnit, }),
              commit: gateCommit,
              worktree: '/w',
              checks: namedChecks({ tasks: fixtureTasks, }),
            });
            /**
             The record as it was written, which carries this module's own schema version.
             */
            const written = JSON.parse(await readFile(
              join(
                directory,
                startedAnswerFileName
              ),
              'utf8',
            )) as Readonly<Record<string, unknown>>;
            expect(written.schemaVersion,).toBe(checkAnswersSchemaVersion,);
          },
        }),
      ],
    }),
    describe({
      name: 'a record this cannot read is refused, and the refusal names the file',
      children: [
        it({
          name: 'refuses a start record with no gate, no unit or no list of checks',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'git-policy-check-answers-', });
            /**
             Every record this control writes, the field it leaves out, and the gate it is written for.

             Each case has a folder of its own, so the cases are written and read at once and none overwrites another.
             */
            const cases = [
              {
                unit: 'gpc-gate-no-gate',
                record: {
                  schemaVersion: 1,
                  unit: 'gpc-gate-no-gate-ts-checks',
                  commit: gateCommit,
                  worktree: '/w',
                  checks: [],
                },
                field: 'gate',
              },
              {
                unit: 'gpc-gate-no-unit',
                record: {
                  schemaVersion: 1,
                  gate: 'gpc-gate-no-unit',
                  commit: gateCommit,
                  worktree: '/w',
                  checks: [],
                },
                field: 'unit',
              },
              {
                unit: 'gpc-gate-no-checks',
                record: {
                  schemaVersion: 1,
                  gate: 'gpc-gate-no-checks',
                  unit: 'gpc-gate-no-checks-ts-checks',
                  commit: gateCommit,
                  worktree: '/w',
                },
                field: 'list of checks',
              },
            ];
            await Promise.all(cases.map(async function refusesCase(one) {
              /**
               This case's gate log path, whose folder its record is written beside.
               */
              const logPath = join(
                scratch.path,
                `${one.unit}.log`
              );
              /**
               The folder this case's record goes in.
               */
              const directory = answersDirectoryOf({ logPath, });
              await mkdir(
                directory,
                { recursive: true, }
              );
              await writeFile(
                join(
                  directory,
                  startedAnswerFileName
                ),
                `${JSON.stringify(
                  one.record,
                  null,
                  2,
                )}\n`,
              );
              /**
               What this case's read refused with.
               */
              const refusal = await refusalOf({ read: async () => await readGateCheckAnswers({ logPath, }), });
              expect(refusal.kind,).toBe('refused',);
              if (refusal.kind !== 'refused')
                return;
              expect(refusal.message,).toContain(startedAnswerFileName,);
              expect(refusal.message,).toContain(one.field,);
            },));
          },
        }),
        it({
          name: 'refuses an answer with no true or false in "passed" and one whose lines are no list',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'git-policy-check-answers-', });
            /**
             Every answer this control writes, what its refusal names, and the gate it is written for.

             Each case has a folder of its own, so the cases are written and read at once.
             */
            const cases = [
              {
                unit: 'gpc-gate-no-passed',
                record: {
                  schemaVersion: 1,
                  task: fixtureTasks[0],
                  scope: 'gpc-check-a',
                  lines: [],
                },
                names: 'passed',
              },
              {
                unit: 'gpc-gate-lines-no-list',
                record: {
                  schemaVersion: 1,
                  task: fixtureTasks[0],
                  scope: 'gpc-check-a',
                  passed: true,
                  lines: 'one line',
                },
                names: 'lines',
              },
            ];
            await Promise.all(cases.map(async function refusesCase(one) {
              /**
               This case's gate log path.
               */
              const logPath = join(
                scratch.path,
                `${one.unit}.log`
              );
              /**
               The folder this case's records go in.
               */
              const directory = answersDirectoryOf({ logPath, });
              /**
               The checks the record names, whose labels name the answer files.
               */
              const checks = namedChecks({ tasks: fixtureTasks, });
              await writeAnswersStarted({
                directory,
                gate: one.unit,
                unit: checksUnitNameOf({ gateUnit: one.unit, }),
                commit: gateCommit,
                worktree: '/w',
                checks,
              });
              await writeFile(
                join(
                  directory,
                  answerFileNameOf({ label: checks[0]?.label ?? '', })
                ),
                `${JSON.stringify(
                  one.record,
                  null,
                  2,
                )}\n`,
              );
              /**
               What this case's read refused with.
               */
              const refusal = await refusalOf({ read: async () => await readGateCheckAnswers({ logPath, }), });
              expect(refusal.kind,).toBe('refused',);
              if (refusal.kind !== 'refused')
                return;
              expect(refusal.message,).toContain(one.names,);
            },));
          },
        }),
        it({
          name: 'refuses an end record with no whole-number status',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'git-policy-check-answers-', });
            /**
             The gate's log path.
             */
            const logPath = join(
              scratch.path,
              `${gateUnit}.log`
            );
            /**
             The folder the answers go in.
             */
            const directory = answersDirectoryOf({ logPath, });
            await writeAnswersStarted({
              directory,
              gate: gateUnit,
              unit: checksUnitNameOf({ gateUnit, }),
              commit: gateCommit,
              worktree: '/w',
              checks: namedChecks({ tasks: fixtureTasks, }),
            });
            await writeFile(
              join(
                directory,
                endedAnswerFileName
              ),
              '{"schemaVersion":1,"status":"two"}\n',
            );
            /**
             What the read refused with.
             */
            let caught: unknown;
            try {
              await readGateCheckAnswers({ logPath, });
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(NativeGateError,);
            expect((caught as Error).message,).toContain(endedAnswerFileName,);
          },
        }),
      ],
    }),
  ],
});
