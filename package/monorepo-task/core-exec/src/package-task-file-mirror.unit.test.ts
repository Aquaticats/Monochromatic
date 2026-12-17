/**
 Holds every package's `task.ts` to the task list its `mise.toml` declares, so a task mise runs and the mise-free
 `task-run` loads cannot drift apart.

 The task file is the surface CI's task runner loads, while `mise.toml` stays the local source of truth. Both are read
 for every package that has the pair: every task both declare must reach the same task references and dependencies, a
 `test` task whose task file lists files must list the ones mise would run, and every plain command step mise declares
 must appear in the task file's plain command steps. Script bodies are ported by hand and are compared by the relations
 their declarations state, never by their text.
 */

import { execFile, } from 'node:child_process';
import { glob, } from 'node:fs/promises';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { resolveMise, } from './build-and-test-fixture.ts';

//region Shapes and names

/**
 One task declared by a package's `task.ts` or by mise's task listing.
 */
type DeclaredTask = {
  readonly depends?: readonly string[];
  readonly extends?: string;
  readonly run?: unknown;
};

/**
 One task entry in mise's JSON listing.
 */
type ListedTask = DeclaredTask & {
  readonly name: string;
};

/**
 The repository root, which holds the root task file and every package pair.
 */
const REPOSITORY_ROOT = join(import.meta.dirname, '..', '..', '..', '..',);

/**
 Glob selecting every package task file.
 */
const PACKAGE_TASK_FILE_GLOB = 'package/*/*/task.ts';

/**
 Suffix that turns a package task file path into its package path.
 */
const PACKAGE_TASK_FILE_SUFFIX = '/task.ts';

/**
 Text every mise fanout template body carries.
 */
const MISE_FANOUT_MARKER = '{{vars.fanout}}';

/**
 Glob the shared unit-test runner discovers.
 */
const UNIT_TEST_GLOB = '**/*.unit.test.ts';

/**
 Text in the shared unit-test template body that names its discovery glob.
 */
const UNIT_TEST_DISCOVERY_MARKER = `glob('${UNIT_TEST_GLOB}'`;

/**
 Text of the task reference whose files a task file may list explicitly instead.
 */
const MISE_RUN_UNIT_TEST = 'mise run test:unit';

/**
 Task name whose children run a package's tests.
 */
const TEST_TASK_NAME = 'test';

/**
 Prefix that names a test task in either task file.
 */
const TEST_TASK_PREFIX = 'test:';

/**
 Command prefix that names a task in mise's `run` list.
 */
const MISE_RUN_PREFIX = 'mise run ';

/**
 Command prefix that names a task in a `task.ts` `run` list.
 */
const TASK_RUN_PREFIX = 'task-run ';

/**
 Root task reference prefix mise uses.
 */
const ROOT_TASK_REFERENCE_PREFIX = '//:';

/**
 Absolute task reference prefix both runners use.
 */
const ABSOLUTE_TASK_REFERENCE_PREFIX = '//';

/**
 Absolute package task reference prefix whose package part stays in the reference.
 */
const PACKAGE_TASK_REFERENCE_PREFIX = '//package/';

/**
 Token mise substitutes for a package's own folder in command arguments.
 */
const CONFIG_ROOT_TOKEN = '{{config_root}}/';

/**
 Token a task body sees for the repository and package paths in command arguments.
 */
const PACKAGE_PATH_ENV_TOKEN = '$TASK_REPO_ROOT/$TASK_PACKAGE_PATH/';

/**
 File suffixes an explicit test command names.
 */
const TEST_ENTRY_SUFFIXES = [
  '.unit.test.ts',
  '.integration.test.ts',
  '.container-test.ts',
  '.test.ts',
] as const;

/**
 Folder both task runners skip while discovering tests.
 */
const NODE_MODULES_DIRECTORY = 'node_modules';

/**
 Marker that excludes a test file from the default unit run.
 */
const EXPENSIVE_TEST_MARKER = '.expensive.';

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Seconds mise may take to answer the whole task graph.
 */
const MISE_ANSWER_SECONDS = 120;

/**
 Largest stdout buffer the task listing is parsed from.
 */
const MISE_TASKS_MAX_BUFFER_BYTES = 64 * 1_024 * 1_024;

/**
 Marks a value that is not a plain command line.
 */
const NOT_A_PLAIN_COMMAND: unique symbol = Symbol('run step is not a plain command line',);

/**
 Marks a run declaration whose steps are script bodies rather than plain commands.
 */
const SCRIPT_RUN: unique symbol = Symbol('run declaration contains a script body',);

/**
 Marks a function body that calls no `runChildren`.
 */
const NO_RUN_CHILDREN_SUFFIX: unique symbol = Symbol('function calls no runChildren',);

/**
 `execFile` with a promise result, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program without a shell and waits for it to end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 One package's task file: its repository-relative package path and its declared tasks.
 */
type PackageTaskFile = {
  readonly packagePath: string;
  readonly tasks: Readonly<Record<string, DeclaredTask>>;
};

/**
 What one check read and which place it found a drift at.
 */
type DriftScan = {
  readonly checkedPairs: number;
  readonly problems: readonly string[];
};

//endregion Shapes and names

//region Reading the task definitions

/**
 Whether a value is a plain non-array object.

 @param value - value to narrow

 @returns true when the value can be read as a field map

 @example
 ```ts
 isRecord({ run: 'x' }) === true;
 ```
 */
function isRecord(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object') && (value !== null) && (!Array.isArray(value,));
}

/**
 The steps of one `run` value in either runner's shape.

 @param run - a run string, step object, function, or array of those

 @returns the steps in order, empty when the task declares no run

 @example
 ```ts
 stepsOf('node x.ts').length === 1;
 ```
 */
function stepsOf(run: unknown,): readonly unknown[] {
  if (run === undefined) return [];
  return Array.isArray(run,) ? run : [run,];
}

/**
 Every task of one package's `task.ts` default export.

 @param namespace - the module's namespace

 @returns each named task definition

 @example
 ```ts
 tasksOfModule({ default: { build: {} } });
 ```
 */
function tasksOfModule(namespace: unknown,): Readonly<Record<string, DeclaredTask>> {
  if (!isRecord(namespace,)) return {};
  const defaultExport = namespace.default;
  if (!isRecord(defaultExport,)) return {};
  return defaultExport as Readonly<Record<string, DeclaredTask>>;
}

/**
 Loads the root task file, which holds the templates package task files extend.

 @returns the root templates and root task names

 @example
 ```ts
 await rootTaskFile();
 ```
 */
async function rootTaskFile(): Promise<{
  readonly templates: Readonly<Record<string, DeclaredTask>>;
  readonly taskNames: ReadonlySet<string>;
}> {
  const loaded: unknown = await import(
    pathToFileURL(join(REPOSITORY_ROOT, 'task.ts',),).href,
  );
  if (!isRecord(loaded,)) return { templates: {}, taskNames: new Set(), };
  const root = loaded.default;
  if (!isRecord(root,)) return { templates: {}, taskNames: new Set(), };
  const templates = (isRecord(root.templates,))
    ? root.templates as Readonly<Record<string, DeclaredTask>>
    : {};
  const tasks = (isRecord(root.tasks,))
    ? root.tasks as Readonly<Record<string, DeclaredTask>>
    : {};
  return { templates, taskNames: new Set(Object.keys(tasks,),), };
}

/**
 Reads mise's resolved task listing.

 @returns every listed task by its full name

 @throws Error when mise cannot be run or its listing is not a JSON array

 @example
 ```ts
 (await miseListing()).size > 0;
 ```
 */
async function miseListing(): Promise<ReadonlyMap<string, ListedTask>> {
  const mise = await resolveMise();
  const ended = await execFileAsync(mise, [
    'tasks',
    '--all',
    '--hidden',
    '--json',
  ], {
    cwd: REPOSITORY_ROOT,
    encoding: 'utf8',
    killSignal: 'SIGKILL',
    maxBuffer: MISE_TASKS_MAX_BUFFER_BYTES,
    timeout: MISE_ANSWER_SECONDS * MILLISECONDS_PER_SECOND,
  },);
  const parsed: unknown = JSON.parse(ended.stdout,);
  if (!Array.isArray(parsed,)) throw new Error('mise tasks --json did not answer an array',);
  const listed = parsed as readonly ListedTask[];
  return new Map(listed.map((task,) => [task.name, task,],),);
}

/**
 Reads every package task file and its package path.

 @returns each package pair in package path order

 @example
 ```ts
 (await packageTaskFiles()).length > 0;
 ```
 */
async function packageTaskFiles(): Promise<readonly PackageTaskFile[]> {
  const paths = (await Array.fromAsync(glob(PACKAGE_TASK_FILE_GLOB, { cwd: REPOSITORY_ROOT, },),))
    .toSorted();
  return Promise.all(paths.map(async (path,) => {
    const loaded: unknown = await import(
      pathToFileURL(join(REPOSITORY_ROOT, path,),).href,
    );
    return {
      packagePath: path.slice(0, (-PACKAGE_TASK_FILE_SUFFIX.length),),
      tasks: tasksOfModule(loaded,),
    };
  },),);
}

//endregion Reading the task definitions

//region Comparing the two task lists

/**
 Immediate children of a fanout task name among one runner's task names.

 @param options - the names and the parent task name

 @returns sorted child task names

 @example
 ```ts
 directChildrenOf({ names: ['lint', 'lint:types'], parent: 'lint' }); // ['lint:types']
 ```
 */
function directChildrenOf({
  names,
  parent,
}: {
  readonly names: readonly string[];
  readonly parent: string;
},): readonly string[] {
  const prefix = `${parent}:`;
  return names
    .filter((name,) => (name.startsWith(prefix,))
      && (name.slice(prefix.length,).split(':',).length === 1))
    .toSorted();
}

/**
 Whether mise resolved a task to its fanout template body.

 @param task - one listed task

 @returns true when the body is the shared fanout body

 @example
 ```ts
 isMiseFanout({ name: '//package/a/b:build', run: ['{{vars.fanout}}'] }); // true
 ```
 */
function isMiseFanout(task: DeclaredTask,): boolean {
  const steps = stepsOf(task.run,);
  if (steps.length !== 1) return false;
  const [only] = steps;
  if (((typeof only) !== 'string')) return false;
  return only.includes(MISE_FANOUT_MARKER,);
}

/**
 Normalizes one task reference to the package-qualified spelling both sides share.

 @param options - package path, raw reference, whether it came from a run word, and root and package task names

 @returns a comparable task reference

 @example
 ```ts
 normalizeReference({ packagePath: 'package/a/b', reference: 'build', fromRunWord: false, rootTaskNames: new Set(), packageTaskNames: {} }); // 'package/a/b:build'
 ```
 */
function normalizeReference({
  packagePath,
  reference,
  fromRunWord,
  rootTaskNames,
  packageTaskNames,
}: {
  readonly packagePath: string;
  readonly reference: string;
  readonly fromRunWord: boolean;
  readonly rootTaskNames: ReadonlySet<string>;
  readonly packageTaskNames: Readonly<Record<string, unknown>>;
},): string {
  if (reference.startsWith(PACKAGE_TASK_REFERENCE_PREFIX,)) return reference;
  if (reference.startsWith(ROOT_TASK_REFERENCE_PREFIX,)) {
    return reference.slice(ROOT_TASK_REFERENCE_PREFIX.length,);
  }
  if (reference.startsWith(ABSOLUTE_TASK_REFERENCE_PREFIX,)) return reference;
  const packageHasIt = reference in packageTaskNames;
  if (fromRunWord && rootTaskNames.has(reference,) && (!packageHasIt)) return reference;
  return `${packagePath}:${reference}`;
}

/**
 One task reference as mise declares it, package-qualified.

 @param options - the package path and the raw reference

 @returns the normalized reference

 @example
 ```ts
 miseReference({ packagePath: 'package/a/b', reference: 'build' }); // 'package/a/b:build'
 ```
 */
function miseReference({
  packagePath,
  reference,
}: {
  readonly packagePath: string;
  readonly reference: string;
},): string {
  return normalizeReference({
    packagePath,
    reference,
    fromRunWord: false,
    rootTaskNames: new Set(),
    packageTaskNames: {},
  },);
}

/**
 The task references mise's declaration names: dependencies, a fanout's children, or plain task-step words.

 @param options - the listed task, its local name, its package sibling names and path

 @returns task references in declaration order

 @example
 ```ts
 miseTaskReferences({ task, localName: 'lint', miseLocalNames: ['lint:types'], packagePath: 'package/a/b' });
 ```
 */
function miseTaskReferences({
  task,
  localName,
  miseLocalNames,
  packagePath,
}: {
  readonly task: DeclaredTask;
  readonly localName: string;
  readonly miseLocalNames: readonly string[];
  readonly packagePath: string;
},): readonly string[] {
  const references = (task.depends ?? []).map(
    (reference,) => miseReference({ packagePath, reference, },),
  );
  if (isMiseFanout(task,)) {
    for (const child of directChildrenOf({ names: miseLocalNames, parent: localName, },)) {
      references.push(miseReference({ packagePath, reference: child, },),);
    }
    return references;
  }
  for (const step of stepsOf(task.run,)) {
    if (((typeof step) === 'string')) {
      const trimmed = step.trim();
      if ((!trimmed.includes('\n',)) && trimmed.startsWith(MISE_RUN_PREFIX,)) {
        const [word,] = trimmed.slice(MISE_RUN_PREFIX.length,).split(' ',);
        if ((word !== undefined) && (word !== '')) {
          references.push(miseReference({ packagePath, reference: word, },),);
        }
      }
      continue;
    }
    if (!isRecord(step,)) continue;
    const { tasks, } = step;
    if (!Array.isArray(tasks,)) continue;
    for (const reference of tasks) {
      if (((typeof reference) === 'string')) {
        references.push(miseReference({ packagePath, reference, },),);
      }
    }
  }
  return references;
}

/**
 The suffix a `task.ts` function body passes to `runChildren`, read without a regular expression.

 @param functionText - one function body's source text

 @returns the suffix, or the sentinel when the body calls no `runChildren`

 @example
 ```ts
 runChildrenSuffixIn("runChildren('lint:scripts')"); // 'lint:scripts'
 ```
 */
function runChildrenSuffixIn(functionText: string,): string | typeof NO_RUN_CHILDREN_SUFFIX {
  const marker = 'runChildren(';
  const start = functionText.indexOf(marker,);
  if (start === (-1)) return NO_RUN_CHILDREN_SUFFIX;
  const cursor = { at: start + marker.length, };
  while ((cursor.at < functionText.length)
    && ((functionText[cursor.at] === ' ') || (functionText[cursor.at] === '\n'))) cursor.at += 1;
  const quote = functionText[cursor.at];
  if (((typeof quote) !== 'string') || ((quote !== "'") && (quote !== '"'))) {
    return NO_RUN_CHILDREN_SUFFIX;
  }
  const end = functionText.indexOf(quote, cursor.at + 1,);
  if (end === (-1)) return NO_RUN_CHILDREN_SUFFIX;
  return functionText.slice(cursor.at + 1, end,);
}

/**
 The task references a package `task.ts` declaration really runs: its own and inherited dependencies, a fanout's
 children, `task-run` steps, and `runChildren` calls.

 @param options - the task, its local name, its sibling names, package path, root templates and root task names

 @returns task references in declaration order

 @example
 ```ts
 taskFileReferences({ task, localName: 'lint', taskNames: Object.keys(tasks), tasks, packagePath, rootTemplates, rootTaskNames });
 ```
 */
function taskFileReferences({
  task,
  localName,
  taskNames,
  tasks,
  packagePath,
  rootTemplates,
  rootTaskNames,
}: {
  readonly task: DeclaredTask;
  readonly localName: string;
  readonly taskNames: readonly string[];
  readonly tasks: Readonly<Record<string, DeclaredTask>>;
  readonly packagePath: string;
  readonly rootTemplates: Readonly<Record<string, DeclaredTask>>;
  readonly rootTaskNames: ReadonlySet<string>;
},): readonly string[] {
  const referenceOf = (reference: string, fromRunWord: boolean,) => normalizeReference({
    packagePath,
    reference,
    fromRunWord,
    rootTaskNames,
    packageTaskNames: tasks,
  },);
  const references = (task.depends ?? []).map(
    (reference,) => referenceOf(reference, false,),
  );
  const template = ((typeof task.extends) === 'string')
    ? rootTemplates[task.extends]
    : undefined;
  for (const dependency of template?.depends ?? []) {
    references.push(referenceOf(dependency, false,),);
  }
  for (const step of stepsOf(task.run,)) {
    if (((typeof step) === 'string')) {
      const trimmed = step.trim();
      let prefix = '';
      if (trimmed.startsWith(TASK_RUN_PREFIX,)) prefix = TASK_RUN_PREFIX;
      else if (trimmed.startsWith(MISE_RUN_PREFIX,)) prefix = MISE_RUN_PREFIX;
      if (prefix !== '') {
        const [word,] = trimmed.slice(prefix.length,).split(' ',);
        if ((word !== undefined) && (word !== '')) {
          references.push(referenceOf(word, true,),);
        }
      }
      continue;
    }
    if (((typeof step) === 'function')) {
      const suffix = runChildrenSuffixIn(String(step,),);
      if (suffix !== NO_RUN_CHILDREN_SUFFIX) {
        for (const child of directChildrenOf({ names: taskNames, parent: suffix, },)) {
          references.push(referenceOf(child, false,),);
        }
      }
    }
  }
  if ((task.run === undefined)
    && ((typeof task.extends) === 'string')
    && ((typeof template?.run) === 'function')) {
    for (const child of directChildrenOf({ names: taskNames, parent: localName, },)) {
      references.push(referenceOf(child, false,),);
    }
  }
  return references;
}

//endregion Comparing the two task lists

//region Comparing the steps and test files

/**
 Splits a command line into whitespace-separated words.

 @param text - one command line

 @returns its non-empty words in order

 @example
 ```ts
 wordsOf('node  src/a.ts'); // ['node', 'src/a.ts']
 ```
 */
function wordsOf(text: string,): readonly string[] {
  const words: string[] = [];
  const current = { text: '', };
  const flush = () => {
    if (current.text === '') return;
    words.push(current.text,);
    current.text = '';
  };
  for (const char of text) {
    if ((char === ' ') || (char === '\t') || (char === '\n') || (char === '\r')) {
      flush();
      continue;
    }
    current.text += char;
  }
  flush();
  return words;
}

/**
 Removes the quotes and trailing comma a command line may wrap a path in.

 @param token - one whitespace-separated token

 @returns the token without wrapping punctuation

 @example
 ```ts
 unwrappedToken("'src/a.ts',"); // 'src/a.ts'
 ```
 */
function unwrappedToken(token: string,): string {
  const openQuote = token.startsWith("'",) || token.startsWith('"',);
  const start = openQuote ? 1 : 0;
  const closed = token.endsWith("'",) || token.endsWith('"',) || token.endsWith(',',);
  const end = closed ? token.length - 1 : token.length;
  return start >= end ? '' : token.slice(start, end,);
}

/**
 Whether a step's string is a plain single-line command the guard can read as words.

 @param step - one run step

 @returns the string when it is a plain command, otherwise the sentinel

 @example
 ```ts
 plainCommandOf('cargo check --locked'); // 'cargo check --locked'
 ```
 */
function plainCommandOf(step: unknown,): string | typeof NOT_A_PLAIN_COMMAND {
  if (((typeof step) !== 'string')) return NOT_A_PLAIN_COMMAND;
  if (step.includes('\n',) || step.includes('{{vars.',)) return NOT_A_PLAIN_COMMAND;
  return step;
}

/**
 Test entry paths a run's plain command steps name.

 @param run - one task's run value

 @returns unique sorted test entry paths mentioned in its plain command steps

 @example
 ```ts
 testEntryFilesIn('node src/a.unit.test.ts'); // ['src/a.unit.test.ts']
 ```
 */
function testEntryFilesIn(run: unknown,): readonly string[] {
  const files = new Set<string>();
  for (const step of stepsOf(run,)) {
    const fromStep = plainCommandOf(step,);
    let text: string | typeof NOT_A_PLAIN_COMMAND = fromStep;
    if (fromStep === NOT_A_PLAIN_COMMAND) {
      const nestedRun = isRecord(step,) ? step.run : undefined;
      text = plainCommandOf(nestedRun,);
    }
    if (text === NOT_A_PLAIN_COMMAND) continue;
    for (const token of wordsOf(text,)) {
      const cleaned = unwrappedToken(token,);
      if ((!cleaned.includes('/',)) && (!cleaned.startsWith('.',))) continue;
      if (TEST_ENTRY_SUFFIXES.some((suffix,) => cleaned.endsWith(suffix,))) files.add(cleaned,);
    }
  }
  return [...files,].toSorted();
}

/**
 Whether a task file's run lists test entries as explicit plain node commands.

 @param run - one task's run value

 @returns true when the run is a plain command list naming test entry files

 @example
 ```ts
 listsTestEntriesExplicitly(['node src/a.unit.test.ts']); // true
 ```
 */
function listsTestEntriesExplicitly(run: unknown,): boolean {
  const steps = stepsOf(run,);
  if (steps.length === 0) return false;
  const plain = steps.map((step,) => plainCommandOf(step,),);
  if (plain.some((command,) => command === NOT_A_PLAIN_COMMAND,)) return false;
  const runsNode = plain.some((command,) => {
    if (command === NOT_A_PLAIN_COMMAND) return false;
    return command.trim().startsWith('node ',);
  },);
  if (!runsNode) return false;
  return testEntryFilesIn(steps,).length > 0;
}

/**
 Whether a mise task's resolved run is the shared unit-test discovery.

 @param task - one listed task

 @returns true when the task runs the repository's unit-test file discovery or references it

 @example
 ```ts
 miseDiscoversUnitTests({ name: 'x', run: ['mise run test:unit'] }); // true
 ```
 */
function miseDiscoversUnitTests(task: DeclaredTask,): boolean {
  return stepsOf(task.run,).some((step,) => {
    if (((typeof step) !== 'string')) return false;
    return step.includes(UNIT_TEST_DISCOVERY_MARKER,) || (step.trim() === MISE_RUN_UNIT_TEST);
  },);
}

/**
 The unit test files the shared runner discovers in one package.

 @param packagePath - repository-relative package path

 @returns sorted package-relative test file paths

 @example
 ```ts
 (await discoveredUnitTests('package/logger/core')).length > 0;
 ```
 */
async function discoveredUnitTests(packagePath: string,): Promise<readonly string[]> {
  const files: string[] = [];
  for await (const file of glob(UNIT_TEST_GLOB, {
    cwd: join(REPOSITORY_ROOT, packagePath,),
  },)) {
    if (file.includes(NODE_MODULES_DIRECTORY,) || file.includes(EXPENSIVE_TEST_MARKER,)) continue;
    files.push(file,);
  }
  return files.toSorted();
}

/**
 Normalizes a plain command's config-root and package-path tokens so mise's and task-run's spellings compare.

 @param command - one plain command line

 @returns the command with package-relative path tokens removed and spacing collapsed

 @example
 ```ts
 normalizeCommand('./gradlew -Pinput={{config_root}}/app'); // 'gradlew -Pinput=app'
 ```
 */
function normalizeCommand(command: string,): string {
  const withoutTokens = command
    .replaceAll(CONFIG_ROOT_TOKEN, '',)
    .replaceAll(PACKAGE_PATH_ENV_TOKEN, '',)
    .trim();
  const withoutDotSlash = withoutTokens.startsWith('./',)
    ? withoutTokens.slice('./'.length,)
    : withoutTokens;
  return wordsOf(withoutDotSlash,).join(' ',);
}

/**
 The literal non-task command steps of one run declaration, or the sentinel when the run is a script.

 @param run - the run value

 @returns normalized plain commands, or the sentinel for a script body

 @example
 ```ts
 literalStepsOf('cargo check'); // ['cargo check']
 ```
 */
function literalStepsOf(run: unknown,): readonly string[] | typeof SCRIPT_RUN {
  const steps = stepsOf(run,);
  if (steps.some((step,) => ((typeof step) === 'function'))) return SCRIPT_RUN;
  const literal: string[] = [];
  for (const step of steps) {
    if (((typeof step) === 'string')) {
      const plain = plainCommandOf(step,);
      if (plain === NOT_A_PLAIN_COMMAND) return SCRIPT_RUN;
      const trimmed = plain.trim();
      if (trimmed.startsWith(MISE_RUN_PREFIX,)) continue;
      if (trimmed.startsWith(TASK_RUN_PREFIX,)) continue;
      literal.push(normalizeCommand(trimmed,),);
      continue;
    }
    if (((typeof step) === 'object') && (step !== null) && Array.isArray((step as Record<string, unknown>).tasks,)) {
      continue;
    }
    return SCRIPT_RUN;
  }
  return literal;
}

/**
 The run a task file executes, resolving a root template when the task declares no run of its own.

 @param options - the task and the root templates

 @returns the effective run value, absent when neither declares one

 @example
 ```ts
 effectiveRunOf({ task, rootTemplates });
 ```
 */
function effectiveRunOf({
  task,
  rootTemplates,
}: {
  readonly task: DeclaredTask;
  readonly rootTemplates: Readonly<Record<string, DeclaredTask>>;
},): unknown {
  if (task.run !== undefined) return task.run;
  if (((typeof task.extends) === 'string')) return rootTemplates[task.extends]?.run;
  return undefined;
}

//endregion Comparing the steps and test files

//region Running the three scans

/**
 The shared root declarations loaded once for every case below.
 */
const root = await rootTaskFile();

/**
 mise's resolved task listing loaded once for every case below.
 */
const listing = await miseListing();

/**
 Every package task file and its package path.
 */
const packages = await packageTaskFiles();

/**
 One package's mise task names, by the package's repository path.
 */
const miseNamesByPackage = new Map<string, readonly string[]>();
for (const [name,] of listing) {
  if (!name.startsWith(PACKAGE_TASK_REFERENCE_PREFIX,)) continue;
  const separator = name.indexOf(':', ABSOLUTE_TASK_REFERENCE_PREFIX.length,);
  if (separator === (-1)) continue;
  const packagePath = name.slice(2, separator,);
  const localName = name.slice(separator + 1,);
  const names = miseNamesByPackage.get(packagePath,) ?? [];
  miseNamesByPackage.set(packagePath, [...names, localName,],);
}

/**
 Compares every shared task's task references between mise and `task.ts`.

 @returns how many shared pairs were read and every reference list that differs

 @example
 ```ts
 const scan = referenceDrift();
 ```
 */
function referenceDrift(): DriftScan {
  const problems: string[] = [];
  const pairs = { count: 0, };
  for (const { packagePath, tasks, } of packages) {
    const miseLocalNames = miseNamesByPackage.get(packagePath,) ?? [];
    const taskNames = Object.keys(tasks,);
    for (const localName of taskNames) {
      if (!miseLocalNames.includes(localName,)) {
        problems.push(`${packagePath}: task.ts declares ${localName}, which mise.toml does not`,);
      }
    }
    for (const localName of miseLocalNames) {
      const task = tasks[localName];
      if (task === undefined) continue;
      pairs.count += 1;
      const listed = listing.get(`//${packagePath}:${localName}`,);
      if (listed === undefined) continue;
      const miseReferences = [...miseTaskReferences({
        task: listed,
        localName,
        miseLocalNames,
        packagePath,
      },),];
      const taskReferences = taskFileReferences({
        task,
        localName,
        taskNames,
        tasks,
        packagePath,
        rootTemplates: root.templates,
        rootTaskNames: root.taskNames,
      },);
      const isTestTask = (localName === TEST_TASK_NAME) || localName.startsWith(TEST_TASK_PREFIX,);
      const listsExplicit = isTestTask
        && listsTestEntriesExplicitly(task.run,)
        && miseDiscoversUnitTests(listed,);
      if (listsExplicit) {
        const unitReference = `${packagePath}:test:unit`;
        const unitIndex = miseReferences.indexOf(unitReference,);
        if (unitIndex !== (-1)) miseReferences.splice(unitIndex, 1,);
      }
      const miseSorted = miseReferences.toSorted();
      const taskSorted = [...taskReferences,].toSorted();
      if (JSON.stringify(miseSorted,) !== JSON.stringify(taskSorted,)) {
        problems.push(
          `${packagePath}:${localName}: mise runs ${JSON.stringify(miseSorted,)} and task.ts runs ${JSON.stringify(taskSorted,)}`,
        );
      }
    }
  }
  return { checkedPairs: pairs.count, problems, };
}

/**
 Marks a scan case with no problem found.
 */
const NO_PROBLEM: unique symbol = Symbol('the two declarations agree',);

/**
 One explicit test file list case: the files task.ts names and the files mise would run.

 @param options - the package path, task name and the two file lists

 @returns the problem line, or nothing when the lists agree

 @example
 ```ts
 testFileProblem({ packagePath: 'package/a/b', localName: 'test', actual: ['a'], expected: ['a'] });
 ```
 */
function testFileProblem({
  packagePath,
  localName,
  actual,
  expected,
}: {
  readonly packagePath: string;
  readonly localName: string;
  readonly actual: readonly string[];
  readonly expected: readonly string[];
},): string | typeof NO_PROBLEM {
  if (JSON.stringify(actual,) === JSON.stringify(expected,)) return NO_PROBLEM;
  return `${packagePath}:${localName}: task.ts lists ${JSON.stringify(actual,)} and mise runs ${JSON.stringify(expected,)}`;
}

/**
 Whether a `task.ts` task's effective run is the shared unit-test discovery.

 @param options - the task and the root templates it may extend

 @returns true when the task discovers unit test files through the shared runner

 @example
 ```ts
 taskFileDiscoversUnitTests({ task: { extends: 'test:unit' }, rootTemplates }); // true
 ```
 */
function taskFileDiscoversUnitTests({
  task,
  rootTemplates,
}: {
  readonly task: DeclaredTask;
  readonly rootTemplates: Readonly<Record<string, DeclaredTask>>;
},): boolean {
  const run = effectiveRunOf({ task, rootTemplates, },);
  return stepsOf(run,).some((step,) => {
    if (((typeof step) !== 'string')) return false;
    return step.includes(UNIT_TEST_DISCOVERY_MARKER,);
  },);
}

/**
 Compares every test task's effective file list between mise and `task.ts`: an explicit list on either side against
 the files the other side would run.

 @returns how many test tasks were read and every list that differs

 @example
 ```ts
 const scan = await testFileDrift();
 ```
 */
async function testFileDrift(): Promise<DriftScan> {
  const problems: string[] = [];
  const pairs = { count: 0, };
  const cases: {
    readonly packagePath: string;
    readonly localName: string;
    readonly taskRun: unknown;
    readonly taskExplicit: boolean;
    readonly miseFiles: readonly string[];
  }[] = [];
  for (const { packagePath, tasks, } of packages) {
    const miseLocalNames = miseNamesByPackage.get(packagePath,) ?? [];
    for (const localName of miseLocalNames) {
      const isTestTask = (localName === TEST_TASK_NAME) || localName.startsWith(TEST_TASK_PREFIX,);
      if (!isTestTask) continue;
      const task = tasks[localName];
      if (task === undefined) continue;
      const listed = listing.get(`//${packagePath}:${localName}`,);
      if (listed === undefined) continue;
      const miseFiles = testEntryFilesIn(listed.run,);
      const miseDiscovers = miseDiscoversUnitTests(listed,);
      if ((miseFiles.length === 0) && (!miseDiscovers)) continue;
      const taskExplicit = listsTestEntriesExplicitly(task.run,);
      const taskDiscovers = taskFileDiscoversUnitTests({ task, rootTemplates: root.templates, },);
      if ((!taskExplicit) && (!taskDiscovers)) continue;
      pairs.count += 1;
      cases.push({ packagePath, localName, taskRun: task.run, taskExplicit, miseFiles, },);
    }
  }
  const discovered = await Promise.all(
    cases.map(async (entry,) => (((entry.miseFiles.length > 0) && entry.taskExplicit)
      ? []
      : await discoveredUnitTests(entry.packagePath,))),
  );
  for (const [index, entry,] of cases.entries()) {
    const discoveredFiles = discovered[index] ?? [];
    const expected = entry.miseFiles.length > 0 ? entry.miseFiles : discoveredFiles;
    const actual = entry.taskExplicit ? testEntryFilesIn(entry.taskRun,) : discoveredFiles;
    const problem = testFileProblem({
      packagePath: entry.packagePath,
      localName: entry.localName,
      actual,
      expected,
    },);
    if (problem !== NO_PROBLEM) problems.push(problem,);
  }
  return { checkedPairs: pairs.count, problems, };
}

/**
 Checks that every plain command step mise declares appears in the task file's plain command steps.

 @returns how many tasks with plain commands were read and every missing command

 @example
 ```ts
 const scan = literalStepDrift();
 ```
 */
function literalStepDrift(): DriftScan {
  const problems: string[] = [];
  const pairs = { count: 0, };
  for (const { packagePath, tasks, } of packages) {
    const miseLocalNames = miseNamesByPackage.get(packagePath,) ?? [];
    for (const localName of miseLocalNames) {
      const task = tasks[localName];
      if (task === undefined) continue;
      const listed = listing.get(`//${packagePath}:${localName}`,);
      if (listed === undefined) continue;
      if (isMiseFanout(listed,)) continue;
      const miseSteps = literalStepsOf(listed.run,);
      if ((miseSteps === SCRIPT_RUN) || (miseSteps.length === 0)) continue;
      const taskSteps = literalStepsOf(
        effectiveRunOf({ task, rootTemplates: root.templates, },),
      );
      if (taskSteps === SCRIPT_RUN) continue;
      pairs.count += 1;
      const missing = miseSteps.filter((step,) => !taskSteps.includes(step,),);
      if (missing.length > 0) {
        problems.push(
          `${packagePath}:${localName}: task.ts omits plain steps ${JSON.stringify(missing,)}`,
        );
      }
    }
  }
  return { checkedPairs: pairs.count, problems, };
}

/**
 The reference scan result.
 */
const references = referenceDrift();

/**
 The explicit test file scan result.
 */
const testFiles = await testFileDrift();

/**
 The plain command step scan result.
 */
const literals = literalStepDrift();

//endregion Running the three scans

await describe({
  name: 'package mise.toml and task.ts mirror',
  children: [
    it({
      name: 'finds the shared tasks and declarations it compares, so no check below is vacuous',
      fn: async () => {
        expect(packages.length,).toBeGreaterThan(0,);
        expect(references.checkedPairs,).toBeGreaterThan(0,);
        expect(testFiles.checkedPairs,).toBeGreaterThan(0,);
        expect(literals.checkedPairs,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'every shared task reaches the same task references in mise and task.ts',
      fn: async () => {
        expect(references.problems,).toEqual([],);
      },
    },),
    it({
      name: 'every explicit test file list matches the files mise runs',
      fn: async () => {
        expect(testFiles.problems,).toEqual([],);
      },
    },),
    it({
      name: 'every plain command step mise declares appears in the package task file',
      fn: async () => {
        expect(literals.problems,).toEqual([],);
      },
    },),
  ],
},);
