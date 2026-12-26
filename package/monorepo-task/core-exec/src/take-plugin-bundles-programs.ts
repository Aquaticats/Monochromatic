/**
 Reading Git and GitHub answers for the command that takes a red run's built bundles.

 Imports only `node:` modules, because the command may run on a runner's own Node.

 @module
 */

//region Program injection

/**
 What one program run answered.
 */
export type TakePluginBundlesProgramAnswer = {
  /**
   The exit status the program ended with.
   */
  readonly status: number;
  /**
   Standard output the program wrote.
   */
  readonly stdout: string;
  /**
   Standard error the program wrote.
   */
  readonly stderr: string;
};

/**
 One program run the command asks for.
 */
export type TakePluginBundlesProgramRequest = {
  /**
   The program's name, found on `PATH`.
   */
  readonly file: string;
  /**
   The arguments, with no shell between.
   */
  readonly args: readonly string[];
  /**
   The checkout root the program runs in.
   */
  readonly cwd: string;
};

/**
 Runs one program for the command; tests inject a stand-in, the entry passes the real runner.
 */
export type TakePluginBundlesProgramRunner = (
  request: TakePluginBundlesProgramRequest,
) => Promise<TakePluginBundlesProgramAnswer>;

//endregion Program injection

//region Constants

/**
 Workflow file whose runs are looked for when no run number is given.
 */
export const PUSH_CHECKS_WORKFLOW: string = 'push-checks.yml';

/**
 How many runs the branch's failed-run lookup asks for.
 */
const FAILED_RUN_LIMIT = '20';

//endregion Constants

//region Reading program answers

/**
 Whether one value is a JSON object.

 @param value - value to check

 @returns whether fields may be read from it

 @example
 ```ts
 isRecord({ headSha: 'a'.repeat(40) }); // true
 ```
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return (typeof value) === 'object' && value !== null && (!Array.isArray(value,));
}

/**
 A non-empty string field of one JSON object.

 @param record - object to read

 @param field - field name

 @returns the string, or an empty string when the field is absent or not a string

 @example
 ```ts
 textFieldOf({ name: 'run' }, 'name'); // 'run'
 ```
 */
function textFieldOf(record: Readonly<Record<string, unknown>>, field: string,): string {
  /**
   Value stored at the field.
   */
  const value = record[field];
  return (typeof value) === 'string' ? value : '';
}

/**
 A run identifier field of one JSON object as decimal digits.

 @param record - object to read

 @returns the identifier as text, or an empty string when the field is absent or not a whole number

 @example
 ```ts
 runIdentifierOf({ databaseId: 123 }); // '123'
 ```
 */
function runIdentifierOf(record: Readonly<Record<string, unknown>>,): string {
  /**
   Value stored at the run identifier field.
   */
  const value = record.databaseId;
  if ((typeof value) === 'number' && Number.isSafeInteger(value,) && value > 0) return String(value,);
  if ((typeof value) === 'string' && isRunIdentifier(value,)) return value;
  return '';
}

/**
 Whether one text is a run identifier: non-empty decimal digits.

 @param text - text to check

 @returns whether the text may be a run's number

 @example
 ```ts
 isRunIdentifier('123456'); // true
 ```
 */
export function isRunIdentifier(text: string,): boolean {
  if (text === '') return false;
  for (const character of text) {
    if (character < '0' || character > '9') return false;
  }
  return true;
}

/**
 Parses a JSON answer into a value, or says it was not JSON.

 @param text - program standard output

 @returns the parsed value, or `undefined` when the text is not JSON

 @example
 ```ts
 parsedAnswerOf('{"headSha":"a"}');
 ```
 */
function parsedAnswerOf(text: string,): unknown {
  try {
    return JSON.parse(text,);
  }
  catch {
    return undefined;
  }
}

//endregion Reading program answers

//region Running Git and GitHub

/**
 Runs one Git command in the checkout and returns its answer when it succeeded.

 @param cwd - checkout root

 @param run - program runner

 @param args - Git arguments

 @returns the answer when the command succeeded, and `undefined` when it failed

 @example
 ```ts
 await gitAnswerOf({ cwd, run, args: ['rev-parse', 'HEAD'] });
 ```
 */
export async function gitAnswerOf({
  cwd,
  run,
  args,
}: {
  readonly cwd: string;
  readonly run: TakePluginBundlesProgramRunner;
  readonly args: readonly string[];
},): Promise<TakePluginBundlesProgramAnswer | undefined> {
  /**
   What plain Git answered; Git is never named by an absolute path.
   */
  const answer = await run({
    file: 'git',
    args,
    cwd,
  },);
  return answer.status === 0 ? answer : undefined;
}

/**
 The run number's metadata as GitHub answers it.

 @param run - program runner

 @param cwd - checkout root

 @param runIdentifier - the run's number

 @returns its run number and head commit, or `undefined` when GitHub refused the read

 @example
 ```ts
 await runMetadataOf({ run, cwd, runIdentifier: '123' });
 ```
 */
export async function runMetadataOf({
  run,
  cwd,
  runIdentifier,
}: {
  readonly run: TakePluginBundlesProgramRunner;
  readonly cwd: string;
  readonly runIdentifier: string;
},): Promise<{
  readonly runIdentifier: string;
  readonly headSha: string;
} | undefined> {
  /**
   What `gh run view` answered for the run.
   */
  const answer = await run({
    file: 'gh',
    args: [
      'run',
      'view',
      runIdentifier,
      '--json',
      'databaseId,headSha',
    ],
    cwd,
  },);
  if (answer.status !== 0) return undefined;
  /**
   The parsed JSON answer.
   */
  const parsed = parsedAnswerOf(answer.stdout,);
  if (!isRecord(parsed,)) return undefined;
  /**
   The head commit GitHub reported.
   */
  const headSha = textFieldOf(parsed, 'headSha',);
  /**
   The run identifier GitHub reported, falling back to the requested number.
   */
  const reported = runIdentifierOf(parsed,);
  if (headSha === '') return undefined;
  return {
    runIdentifier: reported === '' ? runIdentifier : reported,
    headSha,
  };
}

/**
 What looking for the newest failed run of a branch answered.
 */
export type NewestFailedRun =
  | {
    readonly kind: 'found';
    readonly runIdentifier: string;
    readonly headSha: string;
  }
  | { readonly kind: 'none'; }
  | { readonly kind: 'failed'; readonly reason: string; };

/**
 The newest failed `push-checks` run of the checked out branch.

 @param run - program runner

 @param cwd - checkout root

 @param branch - branch name checked out

 @returns the run, no run, or why the lookup failed

 @example
 ```ts
 await newestFailedRunOf({ run, cwd, branch: 'main' });
 ```
 */
export async function newestFailedRunOf({
  run,
  cwd,
  branch,
}: {
  readonly run: TakePluginBundlesProgramRunner;
  readonly cwd: string;
  readonly branch: string;
},): Promise<NewestFailedRun> {
  /**
   The run list answer, newest run first.
   */
  const answer = await run({
    file: 'gh',
    args: [
      'run',
      'list',
      '--workflow',
      PUSH_CHECKS_WORKFLOW,
      '--branch',
      branch,
      '--status',
      'failure',
      '--limit',
      FAILED_RUN_LIMIT,
      '--json',
      'databaseId,headSha',
    ],
    cwd,
  },);
  if (answer.status !== 0) {
    /**
     GitHub's own last words, when it wrote any.
     */
    const reason = answer.stderr.trim();
    return {
      kind: 'failed',
      reason: `gh run list ended with status ${String(answer.status,)}${reason === '' ? '' : `: ${reason}`}`,
    };
  }
  /**
   The parsed JSON list.
   */
  const parsed = parsedAnswerOf(answer.stdout,);
  if (!Array.isArray(parsed,)) {
    return { kind: 'failed', reason: 'gh run list did not answer a JSON list', };
  }
  if (parsed.length === 0) return { kind: 'none', };
  /**
   The newest run row.
   */
  const first: unknown = parsed[0];
  if (!isRecord(first,)) {
    return { kind: 'failed', reason: 'gh run list answered a row that was not an object', };
  }
  /**
   Its run number.
   */
  const runIdentifier = runIdentifierOf(first,);
  /**
   Its head commit.
   */
  const headSha = textFieldOf(first, 'headSha',);
  if ((runIdentifier === '') || (headSha === '')) {
    return { kind: 'failed', reason: 'gh run list answered a run without its number or head commit', };
  }
  return {
    kind: 'found',
    runIdentifier,
    headSha,
  };
}

//endregion Running Git and GitHub
