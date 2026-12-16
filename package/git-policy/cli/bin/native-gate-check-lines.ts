/**
 The lines one gate's verdict prints about the TypeScript checks started beside it, and whether they answered green.

 `native:gate:verdict` prints these after the gate's own verdict, because the owner's answer of 2026-11-30 makes the two
 one answer: "the command that reads the gate's verdict prints their answer too and exits nonzero if any is red"
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`, "Where the
 wrapper package's TypeScript checks start").

 A gate that nothing started checks beside, which is every gate started by hand or by a command older than this one, gets
 a line saying so and no line reads as green: a run nothing started is not a run that passed.
 */
import {
  type AnswersEnd,
  recordedCheckTasks,
} from './native-check-answers.ts';
import { readGateCheckAnswers, } from './native-check-answers-reading.ts';
import { userUnitStillRunning, } from './systemd-user-unit-running.ts';

/**
 The sentence a gate with no checks beside it prints before the line of every check it never started.

 It says what a reader might otherwise take as a defect of this command: a gate started another way has no checks, and
 the missing answer is the gate's own.
 */
export const noChecksStartedSentence = 'no TypeScript checks were started beside this gate, so their answer is missing: a gate started by hand, or by a command that does not start them, has none.';

/**
 What one gate's verdict prints about the checks beside it, and whether every one of them passed.
 */
export type CheckVerdictLines = {
  /**
   The lines to print, in order.
   */
  readonly lines: readonly string[];
  /**
   Whether every check answered passed, which a missing answer never is.
   */
  readonly everyCheckPassed: boolean;
};

/**
 Tells whether one unit of this account still runs.

 The answer is what tells a check that has not finished from one the run never answered for, so it is only asked when
 some answer is missing.

 @param unit - the unit's name, without its `.service` suffix

 @returns true while systemd reports the unit in a running state

 @example
 ```ts
 await runsChecksUnit('gpc-gate-a-20261130T101500-0500-ts-checks');
 ```
 */
async function runsChecksUnit(unit: string): Promise<boolean> {
  return await userUnitStillRunning({ unit, });
}

/**
 The line one check with no answer gets: that it still runs, that the run ended without answering for it, or that the run
 stopped and left nothing.

 @param check - the task with no answer

 @param unit - the unit the checks run as

 @param running - whether that unit still works

 @param end - how the run ended, which is that it has not ended while it still works

 @returns the line that says which of the three it is

 @example
 ```ts
 missingLineOf({ check: '//package/a:test:unit', unit: 'gpc-gate-a-ts-checks', running: true, end: { kind: 'running' } });
 ```
 */
function missingLineOf({
  check,
  unit,
  running,
  end,
}: {
  readonly check: string;
  readonly unit: string;
  readonly running: boolean;
  readonly end: AnswersEnd;
}): string {
  if (running)
    return `${check}: still running`;
  if (end.kind === 'ended')
    return `${check}: the run ${unit} ended with status ${String(end.status)} and left no answer for it`;
  return `${check}: the run ${unit} is no longer running and left no answer for it`;
}

/**
 The lines one gate's verdict prints about the checks started beside it.

 @param logPath - the gate's log path, which names the folder the answers lie in

 @param unitStillRunning - asks whether the checks' run still works, which a test replaces with a stand-in

 @returns the lines and whether every check answered passed

 @throws NativeGateError when a record of the answers cannot be read

 @example
 ```ts
 await checkVerdictLinesOf({ logPath: '/l/gpc-gate-a-20261130T101500-0500.log' });
 ```
 */
export async function checkVerdictLinesOf({
  logPath,
  unitStillRunning = runsChecksUnit,
}: {
  readonly logPath: string;
  readonly unitStillRunning?: (unit: string) => Promise<boolean>;
}): Promise<CheckVerdictLines> {
  /**
   What the checks beside this gate left behind.
   */
  const answers = await readGateCheckAnswers({ logPath, });
  if (answers.kind === 'not-started')
    return {
      lines: [
        noChecksStartedSentence,
        ...recordedCheckTasks.map(function neverStarted(task) {
          return `${task}: was not started`;
        }),
      ],
      everyCheckPassed: false,
    };
  /**
   Whether the run still works, which a check with no answer yet is told from one the run never answered for by.

   A run that wrote its end record has ended whatever the manager still reports for a moment, so it is asked only while
   the run has not said how it ended.
   */
  const running = (answers.answers
    .size
    < answers.checks
      .length) && (answers.end
        .kind
        === 'running')
    && (await unitStillRunning(answers.unit));
  /**
   The lines, which open with what they belong to: the gate's own unit and the commit its answers were written on.
   */
  const lines: string[] = [`the TypeScript checks started beside ${answers.gate}, run as ${answers.unit} on ${answers.commit}:`];
  for (const check of answers.checks) {
    /**
     What the check answered, when it answered.
     */
    const answer = answers.answers
      .get(check.task);
    if (answer === undefined) {
      lines.push(missingLineOf({
        check: check.task,
        unit: answers.unit,
        running,
        end: answers.end,
      }));
      continue;
    }
    lines.push(`${check.task}: ${answer.passed ? 'passed' : 'failed'}`);
    if (!answer.passed)
      lines.push(...answer.lines);
  }
  return {
    lines,
    everyCheckPassed: (answers.checks
      .length
      > 0)
      && answers.checks
        .every(function passed(check) {
          return answers.answers
            .get(check.task)
            ?.passed
            === true;
        }),
  };
}
