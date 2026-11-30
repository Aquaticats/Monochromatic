/**
 The checks this package runs, the name each carries, and the answer each leaves beside the gate it belongs to.

 A batch's gate is started on `main`'s tip by `native:gate:main-tip`, and since the owner's answer of 2026-11-30 the
 same command starts this package's three TypeScript checks beside it
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`, "Where the
 wrapper package's TypeScript checks start"). The checks take about a minute where the gate takes the better part of an
 hour, so nothing waits for them: each leaves its answer in a folder derived from the gate's own log path, and
 `native:gate:verdict` prints those answers with the gate's.

 Nothing here reads the newest folder. The folder's name is the gate's own unit name, which carries the commit the gate
 was moved to (`gateLabelOnMainTip` writes `<worktree stem>-on-<sha>`), so a run of the checks that belongs to another
 gate, or to another commit, lies in another folder and is never read as this gate's answer.

 A record is written as a file of its own and moved into place, so a reader sees a record as it stood before or as it
 stands after one write, and never a half-written one.
 */
import { randomUUID, } from 'node:crypto';
import {
  mkdir,
  readFile,
  rename,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { NativeGateError, } from './native-gate-error.ts';
import { isMissingPathError, } from './native-gate-paths.ts';

//region The checks this package runs

/**
 The checks this package runs when nothing names others: its own unit tests, its own type check and its own lint.

 They are the three the owner's answer of 2026-11-30 names, in the order a person reads them: the suite that shows the
 code runs, the type checker, then the lint.
 */
export const recordedCheckTasks: readonly string[] = [
  '//package/git-policy/cli:test:unit',
  '//package/git-policy/cli:lint:types',
  '//package/git-policy/cli:lint:oxlint',
];

/**
 Characters a label keeps: lowercase letters and digits, with hyphens between the words.
 */
const labelCharacters = 'abcdefghijklmnopqrstuvwxyz0123456789';

/**
 Longest label a scope name or an answer file name carries.

 A task name longer than this is cut, which keeps two long task names of one package apart by their own words rather than
 by a counter.
 */
const labelLimit = 48;

/**
 Schema version every record this module writes carries, so a reader of a later shape can tell the two apart.
 */
export const checkAnswersSchemaVersion = 1;

/**
 One character of a label: what it is, or a hyphen when the task name spells it another way.

 @param character - the character to read

 @returns the character, lowercased, or a hyphen

 @example
 ```ts
 labelCharacter({ character: '/' });
 ```
 */
function labelCharacter({ character }: { readonly character: string; }): string {
  /**
   The character in the case a unit name is written in.
   */
  const lowered = character.toLowerCase();
  return labelCharacters.includes(lowered) ? lowered : '-';
}

/**
 The label one task's scope and answer file carry: the task name in lowercase with every other character a hyphen.

 @param task - the task as it is written on the command line

 @returns the label, never empty and never longer than {@link labelLimit}

 @throws NativeGateError when the task name holds nothing a label can be made of

 @example
 ```ts
 scopeLabelOfTask({ task: '//package/git-policy/cli:test:unit' });
 ```
 */
export function scopeLabelOfTask({ task }: { readonly task: string; }): string {
  /**
   The label's characters, with a run of unusable ones written once.
   */
  const characters: string[] = [];
  for (const character of task) {
    /**
     What this character is in a label.
     */
    const written = labelCharacter({ character, });
    // A separator is written only between two words, so no label starts or ends with one.
    if ((written === '-') && ((characters.length === 0) || (characters.at(-1) === '-')))
      continue;
    characters.push(written);
  }
  while (characters.at(-1) === '-')
    characters.pop();
  /**
   The label, cut to the length a unit name leaves for it.
   */
  const label = characters.slice(
    0,
    labelLimit,
  )
    .join('');
  if (label === '')
    throw new NativeGateError(`the task "${task}" holds nothing a scope name can be made of, so the check cannot be named.`);
  return label;
}

/**
 One check this run starts: the task as the command line named it, and the label its answer file carries.

 The label is what {@link scopeLabelOfTask} makes of the task, and a second task that writes the same label gets its
 position appended: two task names longer than the label limit, or two spellings that differ only in case, would
 otherwise write one answer file and the second check's answer would replace the first.
 */
export type NamedCheck = {
  /**
   The task as the command line named it.
   */
  readonly task: string;
  /**
   The label its answer file carries, unique among the checks of one run.
   */
  readonly label: string;
};

/**
 Pairs every task with the label its answer file carries, made unique within the run.

 @param tasks - the tasks the caller named, or this package's own

 @returns one entry per task, in the order the caller named them

 @example
 ```ts
 namedChecks({ tasks: ['//package/a:b', '//package/a:b'] });
 ```
 */
export function namedChecks({ tasks }: { readonly tasks: readonly string[]; }): readonly NamedCheck[] {
  /**
   How often each label has been used so far, which is what a repeat is numbered from.
   */
  const used = new Map<string, number>();
  return tasks.map(function named(task) {
    /**
     The label the task's own words make.
     */
    const label = scopeLabelOfTask({ task, });
    /**
     How often this label has been used, this task included.
     */
    const count = (used.get(label) ?? 0) + 1;
    used.set(
      label,
      count,
    );
    return {
      task,
      label: count === 1 ? label : `${label}-${String(count)}`,
    };
  });
}

//endregion The checks this package runs

//region Where one gate's answers lie

/**
 What a gate's log file ends with, which its answers' folder and its checks' log replace.
 */
const gateLogSuffix = '.log';

/**
 What a gate's answers' folder and its checks' log add to the gate's own name.
 */
export const answersDirectorySuffix = '-ts-checks';

/**
 Name of the record that says a gate's checks were started, and by which run.
 */
export const startedAnswerFileName = 'started.json';

/**
 Name of the record that says how the run of a gate's checks ended.
 */
export const endedAnswerFileName = 'ended.json';

/**
 The gate log's path without the suffix a log file carries.

 @param logPath - the gate's log path

 @returns the path the gate's answers' folder and its checks' log are named after

 @example
 ```ts
 withoutLogSuffix({ logPath: '/l/gpc-gate-a.log' });
 ```
 */
function withoutLogSuffix({ logPath }: { readonly logPath: string; }): string {
  return logPath.endsWith(gateLogSuffix) ? logPath.slice(
    0,
    -gateLogSuffix.length
  ) : logPath;
}

/**
 The folder one gate's checks leave their answers in, derived from the gate's own log path.

 The gate's log is `<log folder>/<gate unit>.log`, and the gate unit carries the commit the gate was moved to, so the
 folder names the gate and the commit rather than the moment the answer was written.

 @param logPath - the gate's log path

 @returns the absolute path of the folder the checks' answers lie in

 @example
 ```ts
 answersDirectoryOf({ logPath: '/l/gpc-gate-a-on-abc-20261130T101500-0500.log' });
 ```
 */
export function answersDirectoryOf({ logPath }: { readonly logPath: string; }): string {
  return `${withoutLogSuffix({ logPath, })}${answersDirectorySuffix}`;
}

/**
 The log the run of one gate's checks writes, beside the gate's own log.

 @param logPath - the gate's log path

 @returns the absolute path of the checks' log file

 @example
 ```ts
 checksLogPathOf({ logPath: '/l/gpc-gate-a-20261130T101500-0500.log' });
 ```
 */
export function checksLogPathOf({ logPath }: { readonly logPath: string; }): string {
  return `${answersDirectoryOf({ logPath, })}${gateLogSuffix}`;
}

/**
 The unit one gate's checks run as, which is the gate's own unit name and the suffix its answers' folder carries.

 @param gateUnit - the gate unit's name, without its `.service` suffix

 @returns the checks unit's name, without its `.service` suffix

 @example
 ```ts
 checksUnitNameOf({ gateUnit: 'gpc-gate-a-20261130T101500-0500' });
 ```
 */
export function checksUnitNameOf({ gateUnit }: { readonly gateUnit: string; }): string {
  return `${gateUnit}${answersDirectorySuffix}`;
}

/**
 The file one check's answer lies in.

 @param label - the label {@link namedChecks} gave the check

 @returns the file's name inside the gate's answers' folder

 @example
 ```ts
 answerFileNameOf({ label: 'package-git-policy-cli-test-unit' });
 ```
 */
export function answerFileNameOf({ label }: { readonly label: string; }): string {
  return `${label}.json`;
}

//endregion Where one gate's answers lie

//region What one check's answer says

/**
 One check's answer: whether the run counts it as passed, and the lines that say what it printed.

 The lines are the ones `native:ts-checks` prints under the check's status line, so a failing check's answer carries the
 failing file or the first errors the check itself named.
 */
export type CheckAnswer = {
  /**
   The task as the run named it.
   */
  readonly task: string;
  /**
   The scope the check ran in, so an answer names the unit whose bound might have stopped it.
   */
  readonly scope: string;
  /**
   Whether the run counts the check as passed.
   */
  readonly passed: boolean;
  /**
   The lines the check's result prints.
   */
  readonly lines: readonly string[];
};

/**
 How a run of a gate's checks ended: with a status, or not at all yet.
 */
export type AnswersEnd =
  | {
    /**
     Marks a run that has not ended.
     */
    readonly kind: 'running';
  }
    | {
    /**
     Marks a run that ended.
     */
      readonly kind: 'ended';
    /**
     The status `native:ts-checks` ended with.
     */
      readonly status: number;
    };

/**
 What one gate's checks left behind: nothing at all, or the run that started and every answer it has written since.
 */
export type GateCheckAnswers =
  | {
    /**
     Marks a gate beside which no checks were started.
     */
    readonly kind: 'not-started';
  }
    | {
    /**
     Marks a gate whose checks were started.
     */
      readonly kind: 'started';
    /**
     The gate unit the answers belong to.
     */
      readonly gate: string;
    /**
     The unit the checks run as.
     */
      readonly unit: string;
    /**
     The commit the gate was moved to, which the answers were written on.
     */
      readonly commit: string;
    /**
     The worktree the checks ran in.
     */
      readonly worktree: string;
    /**
     The checks the run started, in the order it started them.
     */
      readonly checks: readonly NamedCheck[];
    /**
     How the run ended, which is that it has not ended while it still works.
     */
      readonly end: AnswersEnd;
    /**
     The answers written so far, by the task each belongs to.
     */
      readonly answers: ReadonlyMap<string, CheckAnswer>;
    };


//endregion What one check's answer says

//region Writing one gate's answers

/**
 Writes one record into a gate's answers' folder, moving it into place so a reader never sees a half-written one.

 @param directory - the gate's answers' folder

 @param fileName - the record's name inside it

 @param record - what the record holds

 @throws NativeGateError when the folder or the record cannot be written

 @example
 ```ts
 await writeRecord({ directory, fileName: startedAnswerFileName, record: { schemaVersion: 1 } });
 ```
 */
async function writeRecord({
  directory,
  fileName,
  record,
}: {
  readonly directory: string;
  readonly fileName: string;
  readonly record: Readonly<Record<string, unknown>>;
}): Promise<void> {
  await mkdir(
    directory,
    { recursive: true, },
  );
  /**
   The file this write produces before it is moved into place, which only this writer uses.
   */
  const partial = join(
    directory,
    `${fileName}.${String(process.pid)}.${randomUUID()}.partial`,
  );
  await writeFile(
    partial,
    `${JSON.stringify(
      record,
      null,
      2,
    )}\n`,
    'utf8',
  );
  await rename(
    partial,
    join(
      directory,
      fileName,
    ),
  );
}

/**
 Writes the record that says a gate's checks were started, and by which run.

 The launcher writes this before it starts the checks, so an answer never lies in a folder no record ties to a gate: a
 folder the gate reader finds without this record is one it says nothing was started for.

 @param directory - the gate's answers' folder, from {@link answersDirectoryOf}

 @param gate - the gate unit the answers belong to

 @param unit - the unit the checks run as

 @param commit - the commit the gate was moved to

 @param worktree - the worktree the checks run in

 @param checks - the checks the run starts, from {@link namedChecks}

 @example
 ```ts
 await writeAnswersStarted({ directory, gate, unit, commit, worktree, checks });
 ```
 */
export async function writeAnswersStarted({
  directory,
  gate,
  unit,
  commit,
  worktree,
  checks,
}: {
  readonly directory: string;
  readonly gate: string;
  readonly unit: string;
  readonly commit: string;
  readonly worktree: string;
  readonly checks: readonly NamedCheck[];
}): Promise<void> {
  await writeRecord({
    directory,
    fileName: startedAnswerFileName,
    record: {
      schemaVersion: checkAnswersSchemaVersion,
      gate,
      unit,
      commit,
      worktree,
      checks,
    },
  });
}

/**
 Writes one check's answer as the check ends.

 @param directory - the gate's answers' folder

 @param label - the label {@link namedChecks} gave the check

 @param answer - what the check's result says

 @example
 ```ts
 await writeCheckAnswerFile({ directory, label, answer });
 ```
 */
export async function writeCheckAnswerFile({
  directory,
  label,
  answer,
}: {
  readonly directory: string;
  readonly label: string;
  readonly answer: CheckAnswer;
}): Promise<void> {
  await writeRecord({
    directory,
    fileName: answerFileNameOf({ label, }),
    record: {
      schemaVersion: checkAnswersSchemaVersion,
      ...answer,
    },
  });
}

/**
 Writes the record of how the run of a gate's checks ended.

 A check that has no answer while the run ended is one the run never answered for, which is how a run killed by its
 bound is told from one still working.

 @param directory - the gate's answers' folder

 @param status - the status `native:ts-checks` ended with

 @example
 ```ts
 await writeAnswersEnded({ directory, status: 2 });
 ```
 */
export async function writeAnswersEnded({
  directory,
  status,
}: {
  readonly directory: string;
  readonly status: number;
}): Promise<void> {
  await writeRecord({
    directory,
    fileName: endedAnswerFileName,
    record: {
      schemaVersion: checkAnswersSchemaVersion,
      status,
    },
  });
}

//endregion Writing one gate's answers
