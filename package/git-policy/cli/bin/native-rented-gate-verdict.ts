/**
 What one rented gate's call answers: the status its whole run earned, and one line for each of the three TypeScript
 checks started beside it.

 A rented gate is more than the gate's own program. The call starts the package's three checks beside the suite
 (`bin/native-rented-gate-script.ts`, `checksStartLinesOf`), and the four controls of a PID namespace run on the machine
 outside the containers (`bin/native-rented-gate-pid-namespace-controls.ts`). The owner's answer of 2026-11-30 makes the
 checks part of a gate's answer: "the command that reads the gate's verdict prints their answer too and exits nonzero if
 any is red" (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "Where the wrapper package's TypeScript checks start"). A call of 2026-12-06 printed `check test:unit: exit 1` and
 answered zero anyway, which is the defect this module exists for.

 Each check's answer is the mark its own subshell writes when it ends: `<the machine's epoch second> CHECKS-END: <the
 task's name without its package prefix> <the status it ended with>`. That mark is the only place a rented machine keeps
 the three answers, because the checks are started as their tasks' own lines rather than through `native:ts-checks`: a
 machine reached over SSH has no user manager for the scopes that command puts each check in.

 A mark says nothing only when a check never wrote one, which is a check the machine ended before it answered, so a
 missing mark is never read as a pass.

 Unapproved and non-final: the owner declares completion.

 @module
 */

import {
  timedLinesOf,
} from './native-rented-gate-log-lines.ts';
import {
  CHECK_END_MARK,
  checkSourceNameOf,
  RENTED_GATE_CHECK_TASKS,
} from './native-rented-gate-script.ts';

//region Reading the marks one run's checks wrote

/**
 One check's own answer, as its mark spells it: the task's name without its package prefix, and the status it ended with.

 The status is absent for a mark whose line held nothing after the name, which is no answer this package's script writes
 and is read as an answer no status can be taken from.
 */
type CheckMark = {
  /**
   The check's name, as its mark carries it.
   */
  readonly name: string;
  /**
   The status the check ended with, absent when the mark names none.
   */
  readonly status?: string;
};

/**
 The character a decimal digit starts at, which is where a status word's scan begins.
 */
const DIGIT_ZERO = '0';

/**
 The character a decimal digit ends at.
 */
const DIGIT_NINE = '9';

/**
 Whether a word is a whole number, which is what the mark of an answer carries.

 The scan is a walk over the word's own characters rather than a pattern: a status is short and has no structure to
 describe.

 @param word - the candidate status

 @returns whether the word holds at least one character and every one of them is a decimal digit

 @example
 ```ts
 isStatusWord({ word: '124' }); // true
 isStatusWord({ word: '' }); // false
 ```
 */
function isStatusWord({ word, }: { readonly word: string; },): boolean {
  if (word.length === 0)
    return false;
  for (const character of word) {
    if ((character < DIGIT_ZERO) || (character > DIGIT_NINE))
      return false;
  }
  return true;
}

/**
 Every answer one run's checks left in their log, in the order the machine wrote them.

 A check that ran twice into one log answers twice, and the last answer is the one this reader keeps: the log is
 truncated when a run starts, so two marks of one name are one check that was started again and ended later.

 @param checksText - the checks' own log, as the machine wrote it

 @returns one mark per answer, with the marks of one name in the order they were written

 @example
 ```ts
 const marks = checkMarksOf({ checksText: '1796091000 CHECKS-END: test:unit 1\n' });
 ```
 */
function checkMarksOf({ checksText, }: { readonly checksText: string; },): readonly CheckMark[] {
  return timedLinesOf({ text: checksText, },)
    .filter(function carriesAMark(line,): boolean {
      /**
       The line's own text, which is what the mark is looked for in.
       */
      const { text, } = line;
      return text.includes(CHECK_END_MARK,);
    },)
    .map(function answerOf(line,): CheckMark {
      /**
       The line's own text, which holds the mark and the answer after it.
       */
      const { text, } = line;
      /**
       Where the mark stands in that line.
       */
      const markAt = text.indexOf(CHECK_END_MARK,);
      /**
       What follows the mark, which is the check's own name and the status it ended with.
       */
      const afterMark = text.slice(markAt + CHECK_END_MARK.length,)
        .trim()
        .split(' ',);
      /**
       The check's own name, which is the first word after the mark.
       */
      const [name = '',] = afterMark;
      /**
       The status the check ended with, which is the second word after the mark.
       */
      const [status,] = afterMark.slice(1,);
      return {
        name,
        ...(status === undefined ? {} : { status, }),
      };
    },)
    .filter(function namedACheck(mark,): boolean {
      return mark.name !== '';
    },);
}

//endregion Reading the marks one run's checks wrote

//region What one check answered

/**
 The status `timeout` gives a command it stopped at its own bound, which is how a check the call's deadline ended is
 told from one that answered a status of its own.
 */
const STATUS_OF_A_COMMAND_TIMEOUT_STOPPED = '124';

/**
 The sentence every line of a check that is not green ends with, so a reader of the call's output sees what the line
 means for the gate rather than only what the check answered.
 */
const NOT_GREEN_SUFFIX = ', so this gate is not green';

/**
 One check's answer as the call prints it, and whether the gate counts it as passed.
 */
type AnswerLine = {
  /**
   The line the call prints for this check.
   */
  readonly line: string;
  /**
   Whether the gate counts this check as passed.
   */
  readonly passed: boolean;
};

/**
 One check's answer, as the call prints it, and whether the gate counts it as passed.

 @param name - the check's name, as its mark carries it

 @param status - the status the check ended with, absent when it left no answer with a status

 @param checksDeadlineSeconds - the deadline the check was given, which names what a stop at it means

 @returns the line to print and whether the check passed

 @example
 ```ts
 answerLineOf({ name: 'test:unit', status: '1', checksDeadlineSeconds: 900 });
 ```
 */
function answerLineOf({
  name,
  status,
  checksDeadlineSeconds,
}: {
  readonly name: string;
  readonly status?: string;
  readonly checksDeadlineSeconds: number;
},): AnswerLine {
  if (status === undefined)
    return {
      line: `check ${name}: left no answer in the checks' log${NOT_GREEN_SUFFIX}`,
      passed: false,
    };
  if (!isStatusWord({ word: status, },))
    return {
      line: `check ${name}: the checks' log names no status for it ("${status}")${NOT_GREEN_SUFFIX}`,
      passed: false,
    };
  if (status === '0')
    return {
      line: `check ${name}: exit 0`,
      passed: true,
    };
  if (status === STATUS_OF_A_COMMAND_TIMEOUT_STOPPED)
    return {
      line: `check ${name}: exit ${status}, the status timeout gives a check it stopped at its ${String(checksDeadlineSeconds,)} s deadline${NOT_GREEN_SUFFIX}`,
      passed: false,
    };
  return {
    line: `check ${name}: exit ${status}${NOT_GREEN_SUFFIX}`,
    passed: false,
  };
}

/**
 Every check's answer as the call prints it, and whether all three passed.
 */
type ChecksAnswerLines = {
  /**
   The line the call prints for each check, in the order the script starts them.
   */
  readonly lines: readonly string[];
  /**
   Whether all three checks answered a status of zero.
   */
  readonly everyCheckPassed: boolean;
};

/**
 Every check's answer as the call prints it, and whether all three passed.

 The three tasks are printed in the order the script starts them, and a task the log holds no mark for is printed as one
 that left no answer: a run whose check died before it answered is not a run that passed.

 @param checksText - the checks' own log, as the machine wrote it

 @param checksDeadlineSeconds - the deadline every check was given, which a stop at it is named by

 @returns one line per check, and whether all three answered zero

 @example
 ```ts
 const answers = checksAnswerLinesOf({ checksText, checksDeadlineSeconds: 900 });
 if (!answers.everyCheckPassed) process.exitCode = 1;
 ```
 */
export function checksAnswerLinesOf({
  checksText,
  checksDeadlineSeconds,
}: {
  readonly checksText: string;
  readonly checksDeadlineSeconds: number;
},): ChecksAnswerLines {
  /**
   Every mark the run's checks wrote, which each check's own answer is read from.
   */
  const marks = checkMarksOf({ checksText, },);
  /**
   One answer per task the script starts, in the order it starts them.
   */
  const answers = RENTED_GATE_CHECK_TASKS.map(function answerOfOne(task,): AnswerLine {
    /**
     The name the check's mark carries, which is the task's name without its package prefix.
     */
    const name = checkSourceNameOf({ task, },);
    /**
     The answer of the check that wrote this name last, absent when it wrote none.
     */
    const mark = marks.findLast(function namesTheCheck(candidate,): boolean {
      return candidate.name === name;
    },);
    return answerLineOf({
      name,
      ...(mark?.status === undefined ? {} : { status: mark.status, }),
      checksDeadlineSeconds,
    },);
  },);
  return {
    lines: answers.map(function lineOf(answer,): string {
      return answer.line;
    },),
    everyCheckPassed: answers.every(function passed(answer,): boolean {
      return answer.passed;
    },),
  };
}

//endregion What one check answered

//region What one whole gate answered

/**
 The status one whole gate's call ends with.

 A rented gate is green only when all three of its parts are: the gate's own program, which ran the base image, the
 compile, the suite and Clippy; the four controls of a PID namespace, which its suite's container cannot run and which
 the machine therefore runs outside the containers; and the package's three TypeScript checks, which run beside it.

 @param gateRunStatus - the status the gate's own program exited with

 @param controlsRan - whether the machine's log states that all four PID-namespace controls ran and passed

 @param checksPassed - whether all three TypeScript checks answered zero

 @returns zero for a green gate, one for anything else

 @example
 ```ts
 const status = gateVerdictOf({ gateRunStatus: 0, controlsRan: true, checksPassed: false }); // 1
 ```
 */
export function gateVerdictOf({
  gateRunStatus,
  controlsRan,
  checksPassed,
}: {
  readonly gateRunStatus: number;
  readonly controlsRan: boolean;
  readonly checksPassed: boolean;
},): number {
  if (gateRunStatus !== 0)
    return 1;
  if (!controlsRan)
    return 1;
  if (!checksPassed)
    return 1;
  return 0;
}

//endregion What one whole gate answered
