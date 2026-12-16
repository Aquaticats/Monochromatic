#!/usr/bin/env node
/**
 Run the TypeScript checks of the packages a change touched, each in its own capped systemd scope, all at once, and print
 one line per check with its status and, when it failed, the lines that say why.

 A check that passed prints one line more, which only a real run can earn (`bin/native-check-ran-what-it-says.ts`): how
 many unit test files the package holds and how many suites reported `[PASS]`, or what the type checker reports about the
 files it read. A passing unit test run whose output reports no suite, or fewer suites than its package holds unit test
 files, is refused and the command exits 2, because a suite that is never awaited exits 0 having run nothing
 (`AGENTS.md`, rule `TRV`).

 This is what `native:ts-checks` runs, and it folds the coordinator's scratch script `~/temp/agent/gate/ts-checks.ts` into
 the package. That script named two packages, the wrapper and the mutation runner, because it was written for one
 integration branch; this command names the checks of this package by default and takes any other task name as a
 positional, so the same run serves any change.

 The caps each check's scope carries are sized from readings of these checks' own control groups, with the readings and
 their date beside each value (`bin/native-capped-scope-command.ts`); every check has a deadline, which the scratch script
 did not have. What a scope counted while the check ran is read and kept, so a check says when its own bound and not a
 failing test is what stopped it (`bin/native-check-scope-bound-lines.ts`).
 */
import {
  taskRunnerProgram,
} from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts/constants.ts';

import {
  cpuQuotaOption,
  deadlineMillisecondsOption,
  gateOptions,
  ioWeightOption,
  memoryMaxOption,
  numberOption,
  tasksMaxOption,
  textOption,
} from './native-gate-arguments.ts';
import {
  type ScopeCaps,
  checkFailedExitCode,
  checkScopeName,
  checkedScopeCaps,
  defaultCheckScopeCaps,
  runInCappedScope,
  runTokenOfScopes,
  type ScopeOutcome,
} from './native-capped-scope-command.ts';
import {
  type CheckAnswer,
  type NamedCheck,
  namedChecks,
  recordedCheckTasks,
  writeAnswersEnded,
  writeCheckAnswerFile,
} from './native-check-answers.ts';
import { commitLinesOf, } from './native-check-commit-line.ts';
import { boundLinesOf, } from './native-check-scope-bound-lines.ts';
import {
  NO_LEFTOVER_PROCESS,
  leftoverProcessesLine,
} from './native-check-scope-leftover-processes.ts';
import { ranWhatItSaysOf, } from './native-check-ran-what-it-says.ts';
import { NativeGateError } from './native-gate-error.ts';
import {
  printLine,
  runGateMain,
} from './native-gate-main.ts';
import { localStamp } from './native-gate-unit-name.ts';

/**
 Seconds one check is given when the caller names none.

 The three checks this command starts by default are the package's unit tests, its type check and its lint; one run of
 the two older members on this host on 2026-11-11 took 91 seconds (13:46:48 to 13:48:19, `mise run
 //package/git-policy/cli:native:ts-checks`), and one run of all three on 2026-11-30 took 126.1 s at the 800% quota
 (`bin/native-capped-scope-command.ts`), of which the unit suite was 126.1 s. Fifteen minutes is 7.1 times that and a
 check still running then is one that will not answer. `--deadline-seconds` overrides it.
 */
export const defaultCheckDeadlineSeconds = 900;

/**
 How many lines of a failing check's own failure lines are kept, which is the bound the scratch script had.
 */
const failureLineLimit = 12;

/**
 How many of a failing check's last lines are kept, the tail that names what a check was doing.
 */
const tailLineLimit = 12;

/**
 The lines that say why a check did not pass, as the scratch script recognised them: a failure, a type error, a test
 harness failure, or a line saying a test did not pass.
 */
const failureLineMarkers: readonly string[] = [
  'FAIL',
  'error TS',
  '✖',
  'not ok',
];

/**
 Option that names the checkout the checks run in.
 */
const worktreeOption = '--worktree';

/**
 Option that names how long one check may run.
 */
const deadlineOption = '--deadline-seconds';

/**
 Option that names the folder a gate's checks leave their answers in.

 It is absent when a person runs the checks by hand, and a run that names it writes one answer per check as that check
 ends and the record of how the run itself ended, so `native:gate:verdict` can read what it left
 (`bin/native-check-answers.ts`).
 */
const resultsDirectoryOption = '--results-directory';

/**
 How the command is called, printed by every refusal that reads the command line.
 */
const usage = 'usage: native:ts-checks [--worktree <path>] [--deadline-seconds <count>] [--results-directory <path>] [--unit-cpu-quota <value>] [--unit-memory-max <value>] [--unit-tasks-max <count>] [--unit-io-weight <weight>] [<task>...]';

/**
 The lines of a check's output that say why it did not pass.

 @param output - everything the check printed, on both streams

 @returns the failure lines and then the tail, at most twice {@link failureLineLimit} lines

 @example
 ```ts
 failureLinesOf({ output: 'error TS2322: Type string is not assignable\n' });
 ```
 */
export function failureLinesOf({ output }: { readonly output: string; }): readonly string[] {
  /**
   The output's lines.
   */
  const lines = output.split('\n');
  /**
   The lines that name a failure.
   */
  const failures = lines.filter(function namesFailure(line) {
    return failureLineMarkers.some(function carries(marker) {
      return line.includes(marker);
    });
  })
    .slice(
    0,
    failureLineLimit
    );
  return [
    ...failures,
    ...lines.slice(-tailLineLimit),
  ];
}

/**
 One check this command runs and what came of it.
 */
type CheckRun = {
  /**
   The task as the command line named it.
   */
  readonly task: string;
  /**
   The scope the check ran in.
   */
  readonly scope: string;
  /**
   How it ended.
   */
  readonly outcome: ScopeOutcome;
};

/**
 One check this run started, and what its result says.

 The answer is computed as the check ends rather than after every check has ended, so a check that answers in seconds is
 readable while the slowest of the three still runs.
 */
type CheckedAnswer = {
  /**
   The check and how it ended.
   */
  readonly check: CheckRun;
  /**
   What the check's result prints, and whether the run counts it as passed.
   */
  readonly result: CheckResult;
};

/**
 One check's result: the lines it prints, and whether the run counts it as passed.

 A check that exited zero can still be one this run does not count: its own output has to say what it ran, because a
 suite that is never awaited exits 0 having run nothing (`AGENTS.md`, rule `TRV`), and what that line is belongs to
 `bin/native-check-ran-what-it-says.ts`.
 */
export type CheckResult = {
  /**
   The lines the check prints, in order.
   */
  readonly lines: readonly string[];
  /**
   Whether the run counts this check as passed.
   */
  readonly passed: boolean;
};

/**
 The lines one check's result prints, and whether the run counts it as passed.

 A check's own failure lines are followed by the lines its scope's bounds earn
 (`bin/native-check-scope-bound-lines.ts`), so a person reads a bound and not a test as the cause of what went wrong,
 and never instead of the check's own account of it. A check that passed prints the line its own output earns: how many
 unit test files it covered and how many suites reported `[PASS]`, or the type checker's silence about what it read
 (`bin/native-check-ran-what-it-says.ts`). When that line cannot be earned the run does not count the check as passed,
 whatever its status was.

 @param check - the check and its outcome

 @param worktree - the folder the checks ran in, in or above which a task's own path and so its unit test file count is
 looked for

 @returns the status line, for a check that did not pass the lines that say why, the bound lines its scope earned, and
 whether the run counts the check as passed

 @example
 ```ts
 const result = await resultLinesOf({ check, worktree });
 ```
 */
export async function resultLinesOf({
  check,
  worktree,
}: {
  readonly check: CheckRun;
  readonly worktree: string;
},): Promise<CheckResult> {
  /**
   Whether the check passed, which a bound is reported beside and never for.
   */
  const passed = (!check.outcome
    .timedOut) && (check.outcome
      .status
      === 0);
  /**
   What the check's own scope counted, which says whether a bound and not a test failed it.
   */
  const boundLines = boundLinesOf({
    task: check.task,
    accounting: check.outcome
      .accounting,
    passed,
  });
  /**
   What the check left in its scope after its command ended, when it left anything.
   */
  const leftover = leftoverProcessesLine({
    task: check.task,
    processes: check.outcome
      .leftoverProcesses,
  },);
  /**
   That line when the check left a process, and nothing when it left none.
   */
  const leftoverLines = leftover === NO_LEFTOVER_PROCESS ? [] : [leftover,];
  if (check.outcome
    .timedOut)
    return {
      lines: [
        `${check.task}: stopped at its deadline, so the scope ${check.scope} was ended`,
        ...failureLinesOf({ output: `${check.outcome
          .stdout}\n${check.outcome
            .stderr}`, }),
        ...boundLines,
        ...leftoverLines,
      ],
      passed: false,
    };
  if (!passed)
    return {
      lines: [
        `${check.task}: exit ${String(check.outcome
          .status)}`,
        ...failureLinesOf({ output: `${check.outcome
          .stdout}\n${check.outcome
            .stderr}`, }),
        ...boundLines,
        ...leftoverLines,
      ],
      passed: false,
    };
  /**
   What the passing check's own output says it ran.
   */
  const ran = await ranWhatItSaysOf({
    task: check.task,
    output: `${check.outcome
      .stdout}\n${check.outcome
        .stderr}`,
    worktree,
  });
  return {
    lines: [
      `${check.task}: exit 0`,
      ...ran.lines,
      ...boundLines,
      ...leftoverLines,
    ],
    passed: !ran.refused,
  };
}

/**
 Reads the caps the caller asked for, check by check, so a refused value names its own option.

 @param options - the parsed command line

 @returns the caps, checked against what systemd can read

 @throws NativeGateError when a cap is not a value systemd reads

 @example
 ```ts
 checkCapsFromOptions({ options });
 ```
 */
function checkCapsFromOptions({ options }: { readonly options: ReturnType<typeof gateOptions>; }): ScopeCaps {
  return checkedScopeCaps({
    caps: {
      unitCpuQuota: textOption({
        options,
        name: cpuQuotaOption,
        fallback: defaultCheckScopeCaps.unitCpuQuota,
      }),
      unitMemoryMax: textOption({
        options,
        name: memoryMaxOption,
        fallback: defaultCheckScopeCaps.unitMemoryMax,
      }),
      unitTasksMax: numberOption({
        options,
        name: tasksMaxOption,
        fallback: defaultCheckScopeCaps.unitTasksMax,
      }),
      unitIoWeight: numberOption({
        options,
        name: ioWeightOption,
        fallback: defaultCheckScopeCaps.unitIoWeight,
      }),
    },
  });
}

/**
 Run every check at once and print one line per check, in the order the caller named them.

 @returns zero when every check passed, {@link checkFailedExitCode} when one did not or ran past its deadline

 @throws NativeGateError when the command line, a cap or the checkout cannot start a check

 @example
 ```ts
 process.exitCode = await runGateMain({ main });
 ```
 */
async function main(): Promise<number> {
  /**
   The command line, whose positionals are the tasks to run in place of this package's own.
   */
  const options = gateOptions({
    argv: process.argv
      .slice(2),
    knownOptions: [
      worktreeOption,
      deadlineOption,
      resultsDirectoryOption,
      cpuQuotaOption,
      memoryMaxOption,
      tasksMaxOption,
      ioWeightOption,
    ],
  });
  /**
   The checkout the checks run in.
   */
  const worktree = textOption({
    options,
    name: worktreeOption,
    fallback: process.cwd(),
  });
  /**
   How long one check may run.
   */
  const deadlineMilliseconds = deadlineMillisecondsOption({
    options,
    name: deadlineOption,
    fallbackSeconds: defaultCheckDeadlineSeconds,
  });
  /**
   The caps every check's scope carries.
   */
  const caps = checkCapsFromOptions({ options, });
  /**
   The tasks to run, which are this package's own when the caller names none.
   */
  const tasks = (options.positionals
    .length
    === 0) ? recordedCheckTasks : options.positionals;
  /**
   The folder this run leaves its answers in, which a gate's launcher names and a person running the checks by hand does
   not.
   */
  const resultsDirectory = options.values
    .get(resultsDirectoryOption);
  /**
   Each task with the label its scope and its answer file carry, which no two checks of one run share.
   */
  const named = namedChecks({ tasks, });
  /**
   The moment every scope name is stamped with, so the checks of one run are one run.
   */
  const moment = new Date();
  /**
   The identity this run puts in every scope name, so another run of the same checks in the same second asks the manager
   for names of its own instead of names this run holds.
   */
  const runToken = runTokenOfScopes();
  /**
   Every check this run started, with the answer it wrote, in the order the caller named them.
   */
  const checked = await Promise.all(named.map(async function checkOf(one): Promise<CheckedAnswer> {
    /**
     The scope this check runs in.
     */
    const scope = checkScopeName({
      label: one.label,
      stamp: localStamp({ moment, }),
      runToken,
    });
    /**
     The check and how it ended.
     */
    const check: CheckRun = {
      task: one.task,
      scope,
      outcome: await runInCappedScope({
        name: scope,
        caps,
        program: taskRunnerProgram,
        args: [
          'run',
          one.task,
        ],
        deadlineMilliseconds,
        workingDirectory: worktree,
      }),
    };
    /**
     What this check's result prints, and whether the run counts it as passed.
     */
    const result = await resultLinesOf({
      check,
      worktree,
    },);
    if (resultsDirectory !== undefined) {
      /**
       This check's answer, as the gate's verdict reads it.
       */
      const answer: CheckAnswer = {
        task: one.task,
        scope,
        passed: result.passed,
        lines: result.lines,
      };
      await writeCheckAnswerFile({
        directory: resultsDirectory,
        label: one.label,
        answer,
      });
    }
    return {
      check,
      result,
    };
  }));
  /**
   The line naming the checkout and the commit it points at, or why no commit could be read, printed so a log says what
   was checked.
   */
  const commitLines = await commitLinesOf({ worktree, });
  for (const line of commitLines)
    printLine(line);
  for (const answered of checked)
    for (const line of answered.result
      .lines)
      printLine(line);
  /**
   The status this run ends with: zero when every check answered passed.
   */
  const status = checked.every(function passed(answered) {
    return answered.result
      .passed;
  })
    ? 0
    : checkFailedExitCode;
  if (resultsDirectory !== undefined)
    await writeAnswersEnded({
      directory: resultsDirectory,
      status,
    });
  return status;
}

if (import.meta.main)
  process.exitCode = await runGateMain({ main, });
