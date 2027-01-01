/**
 The Windows crate-test check of `.github/workflows/push-checks.yml`: each crate the check chooser selected has its
 locked dependencies fetched and its tests run once with nextest, one crate after another, because some tests change
 shared settings of Windows.

 A crate is green only when nextest ended with status 0 and its summary line says that tests ran: a suite that runs no
 test fails. A red crate is named in an error annotation with the tests that did not pass, and is carried in the state
 token the record step takes, so the next push tests it again.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { join, } from 'node:path';

import {
  CARGO_PROGRAM,
  fetchLockedPackage,
  type CargoProgramAnswer,
  type CargoProgramRunner,
} from './cargo-fetch-locked-package.ts';
import {
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';

//region What the check runs

/**
 The words every crate's test run starts with: the locked dependencies, every test whatever fails first, and a failure
 for a run that finds no test.
 */
export const NEXTEST_ARGUMENTS: readonly string[] = [
  'nextest',
  'run',
  '--locked',
  '--no-fail-fast',
  '--no-tests=fail',
  '--color=never',
];

/**
 The settings a job adds below the crate's own nextest settings: the firewall tests that time how long Windows needs for
 a change of the firewall print what they measured also when they pass. No test of the other crates matches the filter.
 */
export const MEASURED_TIMES_NEXTEST_CONFIG = `[[profile.default.overrides]]
filter = 'test(/^firewall_windows::fast_removal_tests::/)'
success-output = 'immediate'
`;

/**
 The one command that switches every profile of the runner's firewall on. A hosted Windows runner may come with the
 firewall off, and Windows then refuses nothing, which two tests need it to do.
 */
const SWITCH_FIREWALL_ON: {
  readonly file: string;
  readonly args: readonly string[];
} = {
  file: 'powershell.exe',
  args: [
    '-NoProfile',
    '-NonInteractive',
    '-Command',
    'Set-NetFirewallProfile -All -Enabled True',
  ],
};

/**
 The programs that print the state of the runner's firewall: whether each profile is on, what it does with a connection no
 rule names, and whether the firewall's service runs.
 */
const FIREWALL_STATE_COMMANDS: readonly {
  readonly file: string;
  readonly args: readonly string[];
}[] = [
  {
    file: 'netsh.exe',
    args: [
      'advfirewall',
      'show',
      'allprofiles',
      'state',
    ],
  },
  {
    file: 'netsh.exe',
    args: [
      'advfirewall',
      'show',
      'allprofiles',
      'firewallpolicy',
    ],
  },
  {
    file: 'sc.exe',
    args: [
      'query',
      'mpssvc',
    ],
  },
];

//endregion What the check runs

//region Reading what nextest printed

/**
 The summary line of one nextest run and how many tests it says ran.
 */
export type NextestSummary = {
  /**
   The line, without its indentation.
   */
  readonly line: string;
  /**
   How many tests ran.
   */
  readonly ran: number;
};

/**
 How one summary line begins once its indentation is gone.
 */
const SUMMARY_LEAD = 'Summary [';

/**
 Every line of a program's output, without indentation and line endings.

 @param output - what the program printed

 @returns its lines

 @example
 ```ts
 trimmedLinesOf('  a\r\n  b'); // ['a', 'b']
 ```
 */
function trimmedLinesOf(output: string,): readonly string[] {
  return output.split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },);
}

/**
 The last summary line a nextest run printed, or nothing for a run that printed none, which is a run that did not get as
 far as its tests.

 @param output - what nextest printed

 @returns the line and the number of tests it says ran, or nothing

 @example
 ```ts
 nextestSummaryOf('     Summary [   0.027s] 2 tests run: 1 passed, 1 failed, 1 skipped');
 // { present: true, value: { line: 'Summary [   0.027s] 2 tests run: 1 passed, 1 failed, 1 skipped', ran: 2 } }
 ```
 */
export function nextestSummaryOf(output: string,): { readonly present: false; } | {
  readonly present: true;
  readonly value: NextestSummary;
} {
  /**
   The last line that opens as a summary does.
   */
  const line = trimmedLinesOf(output,)
    .findLast(function isSummary(candidate: string,): boolean {
      return candidate.startsWith(SUMMARY_LEAD,);
    },);
  if (line === undefined) return { present: false, };
  /**
   The words after the time, which open with the number of tests run, as `2` or as `2/5` for a run cut short.
   */
  const [count, noun, verb,] = line.slice(line.indexOf(']',) + 1,)
    .trim()
    .split(' ',);
  /**
   The number that ran, which stands before the slash of a run cut short.
   */
  const [ranText,] = (count ?? '').split('/',);
  /**
   How many ran.
   */
  const ran = Math.trunc(Number(ranText ?? '',),);
  if (Number.isNaN(ran,)
    || (!(noun ?? '').startsWith('test',))
    || (!(verb ?? '').startsWith('run',))) return { present: false, };
  return {
    present: true,
    value: {
      line,
      ran,
    },
  };
}

/**
 Whether one word is a status nextest writes before a test: capital letters, with the dashes and digits of its combined
 words.

 @param word - the text before the bracket of a line

 @returns whether it is a status

 @example
 ```ts
 isStatusText('FAIL'); // true
 isStatusText('error:'); // false
 ```
 */
function isStatusText(word: string,): boolean {
  if (word === '') return false;
  for (let at = 0; at < word.length; at += 1) {
    /**
     The character at this position.
     */
    const character = word.charAt(at,);
    /**
     Whether it is a capital letter or a digit.
     */
    const isCapitalOrDigit = ((character >= 'A') && (character <= 'Z')) || ((character >= '0') && (character <= '9'));
    if (!(isCapitalOrDigit || (character === '-')
      || (character === '+')
      || (character === ' '))) return false;
  }
  return true;
}

/**
 The tests that did not pass, as nextest lists them again after its summary line.

 @param output - what nextest printed

 @returns each one as `<status> <binary> <test>`, in the order listed

 @example
 ```ts
 notPassedTestsOf('Summary [1s] 1 test run: 0 passed\n  FAIL [ 0.0s] (1/1) crate tests::a'); // ['FAIL crate tests::a']
 ```
 */
export function notPassedTestsOf(output: string,): readonly string[] {
  /**
   The output's lines.
   */
  const lines = trimmedLinesOf(output,);
  /**
   Where the last summary line stands.
   */
  const summaryAt = lines.findLastIndex(function isSummary(candidate: string,): boolean {
    return candidate.startsWith(SUMMARY_LEAD,);
  },);
  if (summaryAt === (-1)) return [];
  return lines.slice(summaryAt + 1,)
    .flatMap(function testOf(line: string,): readonly string[] {
      /**
       Where the time's bracket opens and closes.
       */
      const opensAt = line.indexOf(' [',);
      /**
       Where the time's bracket closes.
       */
      const closesAt = line.indexOf(
        ']',
        opensAt,
      );
      if ((opensAt <= 0) || (closesAt === (-1))) return [];
      /**
       The status before the bracket.
       */
      const status = line.slice(
        0,
        opensAt,
      )
        .trim();
      if (!isStatusText(status,)) return [];
      /**
       The text after the time, with the position among the tests that may stand first.
       */
      const after = line.slice(closesAt + 1,)
        .trim();
      return [`${status} ${after.startsWith('(',) ? after.slice(after.indexOf(')',) + 1,)
        .trim() : after}`,];
    },);
}

//endregion Reading what nextest printed

//region Judging one crate

/**
 What became of one crate's tests.
 */
export type CrateOutcome = {
  /**
   The crate folder.
   */
  readonly folder: string;
  /**
   Why it is red, or an empty string for a pass.
   */
  readonly problem: string;
  /**
   The nextest summary line, or an empty string when the run printed none.
   */
  readonly summary: string;
  /**
   The tests that did not pass.
   */
  readonly notPassed: readonly string[];
};

/**
 Whether one crate's nextest run is green, and what it says when not.

 @param folder - the crate folder

 @param answer - what nextest printed and its status

 @returns the outcome

 @example
 ```ts
 crateOutcomeOf({ folder: 'package/a/core', answer: { status: 4, stdout: '', stderr: '' } });
 ```
 */
export function crateOutcomeOf({
  folder,
  answer,
}: {
  readonly folder: string;
  readonly answer: CargoProgramAnswer;
},): CrateOutcome {
  /**
   Both streams, because nextest writes its report to standard error.
   */
  const output = `${answer.stdout}\n${answer.stderr}`;
  /**
   The run's summary line, or nothing.
   */
  const summary = nextestSummaryOf(output,);
  /**
   What every outcome of this run holds.
   */
  const shared = {
    folder,
    summary: summary.present ? summary.value
      .line : '',
    notPassed: notPassedTestsOf(output,),
  };
  if (summary.present && (summary.value
    .ran
    === 0)) {
    return {
      ...shared,
      problem: `cargo nextest ran no test (status ${String(answer.status,)})`,
    };
  }
  if (answer.status !== 0) {
    return {
      ...shared,
      problem: summary.present
        ? `cargo nextest ended with status ${String(answer.status,)}`
        : `cargo nextest ended with status ${String(answer.status,)} and printed no summary, so the tests did not build or start`,
    };
  }
  return {
    ...shared,
    problem: summary.present ? '' : 'cargo nextest printed no summary line, so nothing says that a test ran',
  };
}

//endregion Judging one crate

//region Running the step

/**
 Prints the state of the runner's firewall. It only reads, and a program that fails is reported and does not fail the
 step.

 @param cwd - the checkout root

 @param run - what runs a program and prints what it wrote

 @param printError - where a failed read is reported

 @example
 ```ts
 await printFirewallState({ cwd, run });
 ```
 */
export async function printFirewallState({
  cwd,
  run,
  printError = sayOnStandardError,
}: {
  readonly cwd: string;
  readonly run: CargoProgramRunner;
  readonly printError?: (line: string,) => void;
},): Promise<void> {
  /* oxlint-disable eslint/no-await-in-loop -- their outputs print as they arrive, so they run one after another. */
  for (const {
    file,
    args,
  } of FIREWALL_STATE_COMMANDS) {
    /**
     What the program left.
     */
    const answer = await run({
      file,
      args,
      cwd,
    },);
    if (answer.status !== 0) printError(`::warning::${file} ${args.join(' ',)} ended with status ${String(answer.status,)}`,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

/**
 Switches the runner's firewall on, printing its state before and after. A switch that fails is reported and the tests run
 all the same, so their results still say what else is red.

 @param cwd - the checkout root

 @param run - what runs a program and prints what it wrote

 @param print - where the step's lines go

 @param printError - where the step's error lines go

 @example
 ```ts
 await switchFirewallOn({ cwd, run });
 ```
 */
export async function switchFirewallOn({
  cwd,
  run,
  print = say,
  printError = sayOnStandardError,
}: {
  readonly cwd: string;
  readonly run: CargoProgramRunner;
  readonly print?: (line: string,) => void;
  readonly printError?: (line: string,) => void;
},): Promise<void> {
  print('::group::the state of the runner\'s firewall before it is switched on',);
  await printFirewallState({
    cwd,
    run,
    printError,
  },);
  print('::endgroup::',);
  /**
   What switching it on left.
   */
  const switched = await run({
    ...SWITCH_FIREWALL_ON,
    cwd,
  },);
  if (switched.status !== 0) printError(`::error::The runner's firewall could not be switched on (status ${String(switched.status,)})`,);
  print('::group::the state of the runner\'s firewall before the tests',);
  await printFirewallState({
    cwd,
    run,
    printError,
  },);
  print('::endgroup::',);
}

/**
 Fetches and tests each selected crate, one after another.

 @param folders - the crate folders the check chooser selected

 @param cwd - the checkout root

 @param toolConfig - the file holding {@link MEASURED_TIMES_NEXTEST_CONFIG}

 @param run - what runs Cargo and prints what it wrote

 @param print - where the step's lines go

 @param printError - where the step's error lines go

 @returns what became of each crate

 @example
 ```ts
 await testWindowsCrates({ folders: ['package/windows-firewall/rule-core-rust'], cwd, toolConfig, run });
 ```
 */
export async function testWindowsCrates({
  folders,
  cwd,
  toolConfig,
  run,
  print = say,
  printError = sayOnStandardError,
}: {
  readonly folders: readonly string[];
  readonly cwd: string;
  readonly toolConfig: string;
  readonly run: CargoProgramRunner;
  readonly print?: (line: string,) => void;
  readonly printError?: (line: string,) => void;
},): Promise<readonly CrateOutcome[]> {
  /**
   What became of each crate.
   */
  const outcomes: CrateOutcome[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- tests of two of the crates change one audit setting of Windows, so the crates run one after another. */
  for (const [at, folder,] of folders.entries()) {
    print(`::group::${folder}: cargo nextest run (${String(at + 1,)} of ${String(folders.length,)})`,);
    /**
     What fetching the crate's locked dependencies left.
     */
    const fetched = await fetchLockedPackage({
      folder,
      cwd,
      run,
    },);
    /**
     What became of the crate.
     */
    const outcome: CrateOutcome = fetched.status === 0
      ? crateOutcomeOf({
        folder,
        answer: await run({
          file: CARGO_PROGRAM,
          args: [
            ...NEXTEST_ARGUMENTS,
            `--tool-config-file=windows-ci:${toolConfig}`,
          ],
          cwd: join(
            cwd,
            folder,
          ),
        },),
      },)
      : {
        folder,
        problem: `cargo fetch --locked ended with status ${String(fetched.status,)}, so it cannot be built`,
        summary: '',
        notPassed: [],
      };
    print('::endgroup::',);
    if (outcome.problem !== '') {
      printError(`::error::${folder} is red: ${outcome.problem}${outcome.notPassed
        .length
        === 0
        ? ''
        : `; not passed: ${outcome.notPassed
          .join(', ',)}`}`,);
    }
    outcomes.push(outcome,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return outcomes;
}

/**
 The run's last lines: each crate's nextest summary line, and why a red one is red.

 @param outcomes - what became of each crate

 @returns the lines

 @example
 ```ts
 outcomeSummaryLinesOf([{ folder: 'package/a/core', problem: '', summary: 'Summary [1s] 1 test run: 1 passed', notPassed: [] }]);
 ```
 */
export function outcomeSummaryLinesOf(outcomes: readonly CrateOutcome[],): readonly string[] {
  return outcomes.map(function lineOf(outcome: CrateOutcome,): string {
    return `${outcome.folder}: ${outcome.summary === '' ? 'no nextest summary' : outcome.summary}${outcome.problem === ''
      ? ''
      : ` (red: ${outcome.problem})`}`;
  },);
}

//endregion Running the step
