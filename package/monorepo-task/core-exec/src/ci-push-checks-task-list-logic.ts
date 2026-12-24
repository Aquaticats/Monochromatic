/**
 One check of `.github/workflows/push-checks.yml` whose work is several Pants tasks: the tasks the replaced workflow ran
 in its own steps, run one after another, each one starting whatever the tasks before it did.

 The plan gives each of these checks one step, because a check is one record: `logger-fuzz` runs the runtime build, the
 sidecar's type check, its bounded suite, the fuzz smoke and the coverage gate, and a failure in any of them is that
 check's failure. The runner runs a Linux step that names no shell as `bash -e`, which stops at the first failing line
 (`doc/troubleshooting/github-actions-implicit-bash-stops-at-the-first-failure.md`), so this program is the list: every
 line starts, each failure is named in the log, and the step ends with status 1 once they have all run.

 The entry beside this module, `ci-push-checks-check-tasks.ts`, reads `TASKS` one task line per line and ends the step
 with the list's status. A line is split on single spaces, so `//package/logger/core.fuzz:fuzz -- --budget 3000` runs
 that task with the budget it names.

 @module
 */

import {
  say,
  sayOnStandardError
} from './github-actions-step-support.ts';
import {
  PANTS_PROGRAM,
  pantsTaskInvocationOf,
} from './pants-task-invocation.ts';

//region The lines

/**
 The words that split one task line, which is what keeps this program's input a YAML string rather than an argv array.
 */
const WORD_SEPARATOR = ' ';

/**
 One task line, as the argument words the workflow gives.

 @param line - one line of `TASKS`

 @returns the words, without the empty ones a doubled space leaves

 @example
 ```ts
 wordsOf({ line: '//package/logger/core.fuzz:fuzz -- --budget 3000' });
 // ['//package/logger/core.fuzz:fuzz', '--', '--budget', '3000']
 ```
 */
export function wordsOf({ line, }: { readonly line: string; },): readonly string[] {
  return line.split(WORD_SEPARATOR,)
    .filter(function isWord(word: string,): boolean {
      return word !== '';
    },);
}

/**
 Every task line the variable names, in the order the workflow writes them.

 @param text - the `TASKS` value

 @returns each line's words, with blank lines left out

 @example
 ```ts
 taskLinesOf({ text: 'a\n\nb' }); // [['a'], ['b']]
 ```
 */
export function taskLinesOf({ text, }: { readonly text: string; },): readonly (readonly string[])[] {
  return text.split('\n',)
    .map(function trim(line: string,): string {
      return line.trim();
    },)
    .filter(function isTask(line: string,): boolean {
      return line !== '';
    },)
    .map(function words(line: string,): readonly string[] {
      return wordsOf({ line, },);
    },);
}

//endregion The lines

//region Repeating one

/**
 The characters a POSIX shell reads as themselves, so a word made of them alone needs no quotes.
 */
const PLAIN_SHELL_CHARACTERS: ReadonlySet<string> = new Set('ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_%+,./:=@-',);

/**
 Whether a POSIX shell reads a word back unchanged without quotes.

 @param word - the word as the program receives it

 @returns whether it holds only characters a shell reads as themselves, and at least one

 @example
 ```ts
 isPlainShellWord('--budget'); // true
 ```
 */
function isPlainShellWord(word: string,): boolean {
  if (word === '') return false;
  for (const character of word) {
    if (!PLAIN_SHELL_CHARACTERS.has(character,)) return false;
  }
  return true;
}

/**
 One word as a person pastes it into a POSIX shell.

 @param word - the word as the program receives it

 @returns the word, in single quotes when a shell would read it as anything else

 @example
 ```ts
 shellWordOf("it's"); // 'it'\\''s' inside single quotes
 ```
 */
function shellWordOf(word: string,): string {
  return isPlainShellWord(word,)
    ? word
    : `'${word.replaceAll(
      "'",
      String.raw`'\''`,
    )}'`;
}

/**
 The command line that runs one task line again at the repository root, as this program runs it.

 @param words - one task line's words, whose first is the task reference

 @returns the Pants command, led by the variables its forwarded flags become

 @example
 ```ts
 commandLineOfTask({ words: ['//package/logger/core.fuzz:fuzz', '--', '--budget', '3000'] });
 // 'usage_budget=3000 pants --no-pantsd export-codegen //package/logger/core.fuzz:fuzz'
 ```
 */
export function commandLineOfTask({ words, }: { readonly words: readonly string[]; },): string {
  /**
   The arguments and variables the task line needs.
   */
  const invocation = pantsTaskInvocationOf({ words, },);
  return [
    ...Object.entries(invocation.env,)
      .map(function assignmentOf([
        name,
        value,
      ]: readonly [
        string,
        string
      ],): string {
        return `${name}=${shellWordOf(value,)}`;
      },),
    PANTS_PROGRAM,
    ...invocation.args
      .map(shellWordOf,),
  ].join(' ',);
}

//endregion Repeating one

//region Running them

/**
 Runs every task line in the order given, whatever the ones before it did.

 @param tasks - each line's words

 @param cwd - the checkout

 @param runOneTask - what runs one line

 @returns the statuses, in the order the tasks ran

 @example
 ```ts
 const statuses = await runTasks({ tasks, cwd, runOneTask: runOne });
 ```
 */
export async function runTasks({
  tasks,
  cwd,
  runOneTask,
}: {
  readonly tasks: readonly (readonly string[])[];
  readonly cwd: string;
  readonly runOneTask: (request: {
    readonly words: readonly string[];
    readonly cwd: string;
  },) => Promise<number>;
},): Promise<readonly number[]> {
  /**
   What each task ended with, filled in as the list walks the tasks.
   */
  const statuses: number[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- the tasks are ordered: a later one must not start while an earlier one holds the same checkout's build outputs. */
  for (const words of tasks) {
    /**
     The status this task ended with.
     */
    const status = await runOneTask({
      words,
      cwd,
    },);
    statuses.push(status,);
    /**
     The task as the log names it, which is its first word.
     */
    const name = words.join(WORD_SEPARATOR,);
    if (status === 0) {
      say(`- passed: ${name}`,);
    }
    else {
      sayOnStandardError(`::error::${name} failed`,);
      say(`- failed: ${name}`,);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return statuses;
}

//endregion Running them

//region The step
