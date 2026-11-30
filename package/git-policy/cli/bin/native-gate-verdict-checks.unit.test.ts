import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  answersDirectoryOf,
  checksUnitNameOf,
  namedChecks,
  recordedCheckTasks,
  writeAnswersEnded,
  writeAnswersStarted,
  writeCheckAnswerFile,
} from './native-check-answers.ts';
import { readGateCheckAnswers, } from './native-check-answers-reading.ts';
import { noChecksStartedSentence, } from './native-gate-check-lines.ts';
import { runGateCommand, } from './native-gate-run.ts';
import { gateExitStatusMarker, } from './native-gate-unit.ts';
import {
  type GateStandIn,
  createGateScratchDirectory,
  createGateStandIn,
} from './stand-in-gate-programs-for-tests.ts';

/**
 Path of the command under test, which runs as TypeScript.
 */
const verdictPath = join(
  import.meta.dirname,
  'native-gate-verdict.ts',
);

/**
 The gate unit a test's answers belong to, named as `native:gate:main-tip` names one.
 */
const gateUnit = 'gpc-gate-under-test-on-0123456789-20261130T101500-0500';

/**
 The commit that gate was moved to, which the checks beside it ran on.
 */
const gateCommit = '0123456789';

/**
 The gate unit another commit's gate ran as, whose answers lie in the same log folder.
 */
const otherGateUnit = 'gpc-gate-under-test-on-fedcba9876-20261130T110000-0500';

/**
 The commit that other gate was moved to.
 */
const otherGateCommit = 'fedcba9876';

/**
 Milliseconds the command under test is given, which a finished log answers at once.
 */
const testDeadlineMilliseconds = 60_000;

/**
 A gate log that ended clean, as the unit writes it: nextest's summary and then the exit-status line.

 @returns the log's text
 */
function passingGateLog(): string {
  return [
    '     Summary [ 1000.412s] 2 tests run: 2 passed',
    `${gateExitStatusMarker}0`,
    '',
  ].join('\n');
}

/**
 What a failing check's answer holds, as `native:ts-checks` prints a failing type check.

 The lines are the stand-in `mise` of `native-ts-checks.unit.test.ts`, built from the shape the type checker and the test
 harness print, and no reading of a real run stands behind them: the answers of the three checks at this tree are read
 from the command itself, in the report of the round that added this file.
 */
const failingTypeCheckLines: readonly string[] = [
  '//package/git-policy/cli:lint:types: exit 2',
  'error TS2322: Type string is not assignable to type number.',
];

/**
 Writes one gate's finished log into the folder the answers lie in.

 @param folder - the folder the log is written in

 @param unit - the gate the log belongs to

 @returns the log's path
 */
async function writeGateLog({
  folder,
  unit,
}: {
  readonly folder: string;
  readonly unit: string;
}): Promise<string> {
  /**
   The log's path.
   */
  const path = join(
    folder,
    `${unit}.log`
  );
  await writeFile(
    path,
    passingGateLog(),
  );
  return path;
}

/**
 Writes the start record and one answer for every check a run starts.

 @param options - the gate, where its answers go, and the answers to write by task

 @returns nothing
 */
async function writeAnswers({
  logPath,
  gate,
  commit,
  unit,
  answers,
  ended,
}: {
  readonly logPath: string;
  readonly gate: string;
  readonly commit: string;
  readonly unit: string;
  readonly answers: readonly {
    readonly task: string;
    readonly passed: boolean;
    readonly lines: readonly string[];
  }[];
  readonly ended?: number;
},): Promise<void> {
  /**
   The folder the answers go in, derived from the gate's own log path.
   */
  const directory = answersDirectoryOf({ logPath, });
  /**
   The checks the run starts, which are this package's own three.
   */
  const checks = namedChecks({ tasks: recordedCheckTasks, });
  await writeAnswersStarted({
    directory,
    gate,
    unit,
    commit,
    worktree: '/w',
    checks,
  });
  await Promise.all(answers.map(async function writeOne(answer) {
    /**
     The check this answer belongs to, which is where its file name comes from.
     */
    const check = checks.find(function isTask(named) {
      return named.task === answer.task;
    });
    if (check === undefined)
      throw new Error(`the test named a check no run starts: ${answer.task}`);
    await writeCheckAnswerFile({
      directory,
      label: check.label,
      answer: {
        task: answer.task,
        scope: `gpc-check-${check.label}-20261130T101500-0500-token`,
        passed: answer.passed,
        lines: answer.lines,
      },
    });
  },));
  if (ended !== undefined)
    await writeAnswersEnded({
      directory,
      status: ended,
    });
}

/**
 Run the command under test.

 @param args - arguments after the script path

 @param standIn - the fixture whose stand-in `systemctl` answers the unit-state question

 @returns how the command ended, with its output
 */
async function verdict({
  args,
  standIn,
}: {
  readonly args: readonly string[];
  readonly standIn: GateStandIn;
}) {
  return await runGateCommand({
    program: process.execPath,
    args: [
      verdictPath,
      ...args,
    ],
    deadlineMilliseconds: testDeadlineMilliseconds,
    environment: standIn.environment,
  });
}

await describe({
  name: 'the checks a gate\'s verdict prints beside its own answer',
  children: [
    it({
      name: 'prints the gate\'s own verdict and every check\'s pass, and exits zero only then',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'git-policy-gate-verdict-checks-', });
        await using standIn = await createGateStandIn();
        /**
         This gate's log.
         */
        const logPath = await writeGateLog({
          folder: scratch.path,
          unit: gateUnit,
        });
        await writeAnswers({
          logPath,
          gate: gateUnit,
          commit: gateCommit,
          unit: checksUnitNameOf({ gateUnit, }),
          ended: 0,
          answers: recordedCheckTasks.map(function passed(task) {
            return {
              task,
              passed: true,
              lines: [`${task}: exit 0`],
            };
          }),
        });
        /**
         How the command ended.
         */
        const printed = await verdict({
          args: [logPath, '60',],
          standIn,
        });
        expect(printed.status,).toBe(0,);
        expect(printed.stdout,).toContain(`${gateExitStatusMarker}0`,);
        expect(printed.stdout,).toContain(`the TypeScript checks started beside ${gateUnit}, run as ${checksUnitNameOf({ gateUnit, })} on ${gateCommit}:`,);
        for (const task of recordedCheckTasks)
          expect(printed.stdout,).toContain(`${task}: passed`,);
      },
    }),
    it({
      name: 'prints which check failed with the lines that say why, and exits 2',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'git-policy-gate-verdict-checks-', });
        await using standIn = await createGateStandIn();
        /**
         This gate's log.
         */
        const logPath = await writeGateLog({
          folder: scratch.path,
          unit: gateUnit,
        });
        await writeAnswers({
          logPath,
          gate: gateUnit,
          commit: gateCommit,
          unit: checksUnitNameOf({ gateUnit, }),
          ended: 2,
          answers: [
            {
              task: '//package/git-policy/cli:test:unit',
              passed: true,
              lines: ['//package/git-policy/cli:test:unit: exit 0'],
            },
            {
              task: '//package/git-policy/cli:lint:types',
              passed: false,
              lines: failingTypeCheckLines,
            },
            {
              task: '//package/git-policy/cli:lint:oxlint',
              passed: true,
              lines: ['//package/git-policy/cli:lint:oxlint: exit 0'],
            },
          ],
        });
        /**
         How the command ended.
         */
        const printed = await verdict({
          args: [logPath, '60',],
          standIn,
        });
        // A gate that passed its own run is not green while a check beside it is red, which is the whole point of the
        // exit status this control pins.
        expect(printed.stdout,).toContain(`${gateExitStatusMarker}0`,);
        expect(printed.status,).toBe(2,);
        expect(printed.stdout,).toContain('//package/git-policy/cli:test:unit: passed',);
        expect(printed.stdout,).toContain('//package/git-policy/cli:lint:types: failed',);
        expect(printed.stdout,).toContain('error TS2322: Type string is not assignable to type number.',);
        expect(printed.stdout,).toContain('//package/git-policy/cli:lint:oxlint: passed',);
      },
    }),
    it({
      name: 'says a check with no answer is still running while its unit works, and exits 2',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'git-policy-gate-verdict-checks-', });
        await using standIn = await createGateStandIn({ unitState: 'active', });
        /**
         This gate's log.
         */
        const logPath = await writeGateLog({
          folder: scratch.path,
          unit: gateUnit,
        });
        await writeAnswers({
          logPath,
          gate: gateUnit,
          commit: gateCommit,
          unit: checksUnitNameOf({ gateUnit, }),
          answers: [
            {
              task: '//package/git-policy/cli:test:unit',
              passed: true,
              lines: ['//package/git-policy/cli:test:unit: exit 0'],
            },
            {
              task: '//package/git-policy/cli:lint:types',
              passed: true,
              lines: ['//package/git-policy/cli:lint:types: exit 0'],
            },
          ],
        });
        /**
         How the command ended.
         */
        const printed = await verdict({
          args: [logPath, '60',],
          standIn,
        });
        expect(printed.status,).toBe(2,);
        expect(printed.stdout,).toContain('//package/git-policy/cli:lint:oxlint: still running',);
        expect(printed.stdout,).toContain('//package/git-policy/cli:test:unit: passed',);
      },
    }),
    it({
      name: 'says the run ended without an answer for a check when its unit is gone, and exits 2',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'git-policy-gate-verdict-checks-', });
        await using standIn = await createGateStandIn({ unitState: 'failed', });
        /**
         This gate's log.
         */
        const logPath = await writeGateLog({
          folder: scratch.path,
          unit: gateUnit,
        });
        await writeAnswers({
          logPath,
          gate: gateUnit,
          commit: gateCommit,
          unit: checksUnitNameOf({ gateUnit, }),
          ended: 2,
          answers: [],
        });
        /**
         How the command ended.
         */
        const printed = await verdict({
          args: [logPath, '60',],
          standIn,
        });
        expect(printed.status,).toBe(2,);
        expect(printed.stdout,).toContain(`//package/git-policy/cli:test:unit: the run ${checksUnitNameOf({ gateUnit, })} ended with status 2 and left no answer for it`,);
      },
    }),
    it({
      name: 'says the run ended without an answer for a check when its end record is there, whatever the manager says',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'git-policy-gate-verdict-checks-', });
        await using standIn = await createGateStandIn({ unitState: 'active', });
        /**
         This gate's log.
         */
        const logPath = await writeGateLog({
          folder: scratch.path,
          unit: gateUnit,
        });
        await writeAnswers({
          logPath,
          gate: gateUnit,
          commit: gateCommit,
          unit: checksUnitNameOf({ gateUnit, }),
          ended: 2,
          answers: [],
        });
        /**
         How the command ended.
         */
        const printed = await verdict({
          args: [logPath, '60',],
          standIn,
        });
        expect(printed.status,).toBe(2,);
        // The run's own last word is read before the manager's answer: a unit that wrote its end record has ended.
        expect(printed.stdout,).toContain(`//package/git-policy/cli:test:unit: the run ${checksUnitNameOf({ gateUnit, })} ended with status 2 and left no answer for it`,);
        expect(printed.stdout,).not.toContain('still running',);
      },
    }),
    it({
      name: 'says a gate nothing started checks beside had none, and never reads that as green',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'git-policy-gate-verdict-checks-', });
        await using standIn = await createGateStandIn();
        /**
         A gate started by hand, which nothing started checks beside.
         */
        const logPath = await writeGateLog({
          folder: scratch.path,
          unit: gateUnit,
        });
        /**
         How the command ended.
         */
        const printed = await verdict({
          args: [logPath, '60',],
          standIn,
        });
        expect(printed.stdout,).toContain(`${gateExitStatusMarker}0`,);
        expect(printed.status,).toBe(2,);
        expect(printed.stdout,).toContain(noChecksStartedSentence,);
        for (const task of recordedCheckTasks)
          expect(printed.stdout,).toContain(`${task}: was not started`,);
      },
    }),
    it({
      name: 'never reads the answers a newer gate of another commit wrote beside it as this gate\'s',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'git-policy-gate-verdict-checks-', });
        await using standIn = await createGateStandIn();
        /**
         This gate's log, which has no answers beside it.
         */
        const logPath = await writeGateLog({
          folder: scratch.path,
          unit: gateUnit,
        });
        /**
         The other commit's gate, whose answers are written second and are all green.
         */
        const otherLogPath = await writeGateLog({
          folder: scratch.path,
          unit: otherGateUnit,
        });
        await writeAnswers({
          logPath: otherLogPath,
          gate: otherGateUnit,
          commit: otherGateCommit,
          unit: checksUnitNameOf({ gateUnit: otherGateUnit, }),
          ended: 0,
          answers: recordedCheckTasks.map(function passed(task) {
            return {
              task,
              passed: true,
              lines: [`${task}: exit 0`],
            };
          }),
        });
        // The other gate's answers are there, so a reader that took the newest folder would find three passes.
        expect((await readGateCheckAnswers({ logPath: otherLogPath, })).kind,).toBe('started',);
        /**
         How the command ended.
         */
        const printed = await verdict({
          args: [logPath, '60',],
          standIn,
        });
        expect(printed.status,).toBe(2,);
        expect(printed.stdout,).toContain(noChecksStartedSentence,);
        expect(printed.stdout,).not.toContain(otherGateUnit,);
        for (const task of recordedCheckTasks)
          expect(printed.stdout,).toContain(`${task}: was not started`,);
      },
    }),
  ],
});
