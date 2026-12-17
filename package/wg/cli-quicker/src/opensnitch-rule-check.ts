/**
 Reads the daemon's rules directory and prints what OpenSnitch would answer for each target.

 Nothing is written to the rules directory,
 no password is asked for,
 and no program named by a target is run.

 @module
 */

import { realpath, } from 'node:fs/promises';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  answerSubject,
  buildRuleSet,
} from './opensnitch-rule-answer.ts';
import {
  type CheckOutcome,
  formatCheckOutcome,
} from './opensnitch-rule-check-text.ts';
import {
  commandLineWords,
  resolveProgramSubject,
} from './opensnitch-program-subject.ts';
import { readRuleDirectory, } from './opensnitch-toolchain-rule-directory.ts';

/**
 Module logger for the rule check command.
 */
const l = tagged({ tag: 'opensnitch-rule-check', },);

/**
 What a check run reports back.
 */
export type RuleCheckResult = {
  /**
   Outcome of each target in command-line order.
   */
  readonly outcomes: readonly CheckOutcome[];

  /**
   Whether every target was allowed by a rule.
   */
  readonly allAllowed: boolean;
};

/**
 Prints one line to standard output.

 @param line - Line without a newline.

 @example
 ```ts
 writeStdoutLine('allow\t/usr/bin/curl\tallow-curl\tsimple process.path');
 ```
 */
function writeStdoutLine(line: string,): void {
  process.stdout
    .write(`${line}\n`,);
}

/**
 Distinct home directory spellings,
 the configured one and its real path when it exists.

 @param home - Configured home directory.

 @returns Home spellings shown as `~` in the output.

 @example
 ```ts
 await homeSpellings({ home: '/home/me' });
 ```
 */
async function homeSpellings({ home, }: { readonly home: string; },): Promise<readonly string[]> {
  try {
    return [
      home,
      await realpath(home,),
    ];
  }
  catch (error) {
    l.debug(`cannot resolve home ${home}: ${String(error,)}`,);
    return [home,];
  }
}

/**
 Evaluates one program target.

 @param target - Program word and what follows it on a command line.

 @param subjectInputs - Rule set, search path, working directory, and home spellings.

 @returns Outcome of that target.

 @example
 ```ts
 await evaluateTarget({ target: { word: '/usr/bin/curl' }, subjectInputs });
 ```
 */
async function evaluateTarget(
  {
    target,
    subjectInputs,
  }: {
    readonly target: {
      readonly word: string;
      readonly argumentsAfter?: readonly string[];
      readonly showCommandLine: boolean;
    };
    readonly subjectInputs: {
      readonly ruleSet: ReturnType<typeof buildRuleSet>;
      readonly searchPath?: string;
      readonly cwd?: string;
      readonly homes: readonly string[];
    };
  },
): Promise<CheckOutcome> {
  /**
   Resolved subject, unknown subject, or unresolved word.
   */
  const resolution = await resolveProgramSubject({
    word: target.word,
    ...(target.argumentsAfter === undefined ? {} : { argumentsAfter: target.argumentsAfter, }),
    ...(subjectInputs.searchPath === undefined ? {} : { searchPath: subjectInputs.searchPath, }),
    ...(subjectInputs.cwd === undefined ? {} : { cwd: subjectInputs.cwd, }),
  },);
  if (resolution.kind === 'unresolved')
    return {
      verdict: 'unresolved',
      target: resolution.display,
      detail: resolution.reason,
    };
  if (resolution.kind === 'not known')
    return {
      verdict: 'not known',
      target: resolution.displayPath,
      detail: resolution.reason,
    };
  /**
   What the rules answer for the resolved program.
   */
  const answer = answerSubject({
    ruleSet: subjectInputs.ruleSet,
    subject: {
      processPath: resolution.processPath,
      commandLine: resolution.commandLine,
    },
  },);
  /**
   Target text shown in the line,
   naming the command line when the caller gave one.
   */
  const shownTarget = target.showCommandLine
    ? `${resolution.processPath} [${resolution.commandLine}]`
    : resolution.processPath;
  return {
    verdict: answer.verdict,
    target: shownTarget,
    ...(answer.rule === undefined ? {} : { ruleName: answer.rule
      .displayName, }),
    detail: answer.description ?? answer.reason
      ?? '',
  };
}

/**
 Reads the daemon's rules,
 answers each program and each command line,
 and prints one line per target.

 @param rulesDirectory - Daemon rules directory to read.

 @param programs - Program names or paths to resolve and answer.

 @param commandLines - Command lines to answer, each split on whitespace as the daemon reads `/proc/<pid>/cmdline`.

 @param home - Home directory shown as `~` in the output.

 @param searchPath - `PATH` value used to resolve bare program names.

 @param cwd - Working directory relative paths resolve against.

 @param write - Line sink, defaulting to standard output.

 @returns Each outcome and whether every target was allowed.

 @example
 ```ts
 await checkOpenSnitchRules({ rulesDirectory: '/etc/opensnitchd/rules', programs: ['/usr/bin/scp'], commandLines: [], home: '/home/me' });
 ```
 */
export async function checkOpenSnitchRules(
  {
    rulesDirectory,
    programs,
    commandLines,
    home,
    searchPath,
    cwd,
    write = writeStdoutLine,
  }: {
    readonly rulesDirectory: string;
    readonly programs: readonly string[];
    readonly commandLines: readonly string[];
    readonly home: string;
    readonly searchPath?: string;
    readonly cwd?: string;
    readonly write?: (line: string,) => void;
  },
): Promise<RuleCheckResult> {
  /**
   Home directory spellings shown as `~`.
   */
  const homes = await homeSpellings({ home, },);
  /**
   Rule files as the daemon stores them.
   */
  const entries = await readRuleDirectory({ rulesDirectory, },);
  /**
   Enabled rules in the daemon's walk order.
   */
  const ruleSet = buildRuleSet({ entries, },);
  /**
   Inputs shared by every target.
   */
  const subjectInputs = {
    ruleSet,
    homes,
    ...(searchPath === undefined ? {} : { searchPath, }),
    ...(cwd === undefined ? {} : { cwd, }),
  };
  /**
   Program targets followed by command line targets,
   each with its words after the program word.
   */
  const targets: readonly {
    readonly word: string;
    readonly argumentsAfter?: readonly string[];
    readonly showCommandLine: boolean;
  }[] = [
    ...programs.map(function programTarget(program,): {
      readonly word: string;
      readonly showCommandLine: boolean;
    } {
      return {
        word: program,
        showCommandLine: false,
      };
    },),
    ...commandLines.map(function commandLineTarget(commandLine,): {
      readonly word: string;
      readonly argumentsAfter: readonly string[];
      readonly showCommandLine: boolean;
    } {
      /**
       Words of the command line as the daemon reads them.
       */
      const words = commandLineWords({ text: commandLine, },);
      return {
        word: words[0] ?? '',
        argumentsAfter: words.slice(1,),
        showCommandLine: true,
      };
    },),
  ];
  /**
   Outcome of each target in the order given.
   */
  const outcomes = await Promise.all(targets.map(function evaluateOne(target,): Promise<CheckOutcome> {
    return evaluateTarget({
      target,
      subjectInputs,
    },);
  },),);
  for (const outcome of outcomes) {
    write(formatCheckOutcome({
      outcome,
      homes,
    },),);
  }
  return {
    outcomes,
    allAllowed: outcomes.every(function isAllowed(outcome,): boolean {
      return outcome.verdict === 'allow';
    },),
  };
}
