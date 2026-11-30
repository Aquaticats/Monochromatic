/**
 The steps a plugin package declares it runs before it bundles, read out of the task graph mise answers for that package, and the
 running of them before the refresh calls the bundler itself.

 A package's bundle can import a file its own build writes: `package/pi-plugin/rate-limit-fallback/src/index.ts` imports
 `./pi-fallback-limits.generated.ts`, `package/pi-plugin/neuralwatt` imports the modules `generate:pi-default-limits` and the listing
 core's `generate:listing-recording` write, and `package/pi-plugin/qwen-token-plan-individual` imports the listing core's
 `src/generated/pi-owned-model-facts.generated.ts`. Every one of those files is ignored by Git, so a checkout that has never built the
 package holds none, and a bundler called on the package's own `rolldown.node.config.ts` with nothing beside it fails on an import it
 cannot resolve (issue 6792).

 Which tasks those are is the package's to declare and this refresh's to read, never a list of package names kept here: mise already
 holds the answer, in each package's `mise.toml`, and `mise tasks --hidden --json` gives it back resolved against the templates the
 package extends.

 What is read is the `depends` of two tasks, in this order:

 - `build`, because mise runs a task's `depends` before anything else it runs, and a step a package hangs there runs before its bundle
   too (`package/pi-plugin/rate-limit-fallback` declares `generate:pi-fallback-limits` there);
 - `build:js:node`, the task whose own `run` is the bundler command this refresh repeats, so its `depends` are exactly what the
   package says must be there first (`package/pi-plugin/neuralwatt` declares both of its steps there).

 A step declared anywhere else is one this module cannot see: `mise run` inside a `run` list of another task (`build:js`, for one) is
 mise's own ordering, and reading it would mean reading shell words for the task names in them. A package that writes a file for its
 bundle declares it as a `depends` of `build:js:node`, and the refresh runs it.

 Each step is run through mise, which owns the task, its own dependencies, its shell and its environment; a step's name is handed to
 `mise run` whole, so a task of another package (`//package/agent-harness-shared/neuralwatt-listing:generate:listing-recording`) is run
 exactly as the package declared it. That puts one mise process in front of each step, which measured 1.8 to 2.8 s a step on 2026-11-30,
 against 7.6 to 7.7 s for a declaring package's whole `build` through three nested `mise run` tasks
 (`./building-every-pi-plugin-that-owes-a-build.ts`).

 @module
 */

import { join, } from 'node:path';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import type { PiPluginBuiltFile, } from './built-files-of-the-pi-plugins.ts';
import type { RunCommand, } from './run-command.ts';
import { isRecord, } from './read-pi-fields.ts';
import { complaintAndStatusOf, } from './the-complaint-of-a-failed-command.ts';

//region Constants

/**
 The program that owns this repository's tasks, which is asked what a package declares and is given each step to run.
 */
export const MISE_PROGRAM = 'mise';

/**
 The words that make mise print every task its own configuration and the package's declare, resolved, as JSON.
 */
const TASK_LISTING_WORDS: readonly string[] = [
  'tasks',
  '--hidden',
  '--json',
];

/**
 The words that make mise run one task, which every step this module runs is given after them.

 `--raw` gives the step's own streams to the step instead of reading them line by line and printing each with the task's name in front
 of it, and `--quiet` drops mise's own echo of the command it runs; what is left on a step's standard error is the step's own words
 followed by mise's one line saying the task failed, and a line carrying the step's name carries the reason the step gave for it.
 */
const RUN_TASK_WORDS: readonly string[] = [
  'run',
  '--raw',
  '--quiet',
];

/**
 The task whose `run` is the bundler command the refresh repeats, so its `depends` are the steps the package says must be there first.
 */
export const BUNDLING_TASK_NAME = 'build:js:node';

/**
 The task a package's whole build is, whose `depends` mise runs before the bundle too.
 */
export const BUILD_TASK_NAME = 'build';

/**
 The file a package declares its tasks in, which a listing entry names as its source and a package is named by.
 */
const TASK_FILE_NAME = 'mise.toml';

/**
 Seconds mise may take to list one package's tasks. It answered in 0.15 to 0.16 s from a plugin package's folder on 2026-11-30, so a
 listing that is still coming back after half a minute is one that will not.
 */
const TASKS_READ_SECONDS = 30;

/**
 Seconds one declared step may take. The four steps this repository's three packages declare ran in 1.8 to 2.8 s each, one at a time,
 on 2026-11-30, and the slowest of them reads a provider's live listing, so a step still running after two minutes is one that will not
 end.
 */
const STEP_SECONDS = 120;

//endregion Constants

//region What a package declares

/**
 The steps a package declares before it bundles, or why no reader could say which they are.
 */
export type DeclaredSteps =
  | {
    /**
     The task names the package declares, in the order mise runs them, with no name twice.
     */
    readonly steps: readonly string[]
  }
    | {
      /**
       Why the steps could not be read, in the words a line carries to a person.
       */
      readonly problem: string
    };

/**
 One entry of the task listing, as this module reads it: what mise calls the task, which configuration file declared it, and what it
 depends on.
 */
type ListedTask = {
  /**
   The task's name, which mise spells `//<folder below the checkout>:<task>` in a monorepo and `<task>` in a checkout that is its own
   root.
   */
  readonly name: string;

  /**
   The configuration file the task was declared in, which is how a package's own declaration is told from a template's.
   */
  readonly source?: string;

  /**
   What mise runs before the task, each entry a task name.
   */
  readonly depends?: readonly unknown[];
};

/**
 What the listing text parsed to, or why it is not one.
 */
type TaskListing =
  | {
    readonly tasks: readonly ListedTask[]
  }
    | { readonly problem: string };

/**
 What a text parsed to, which is either a value or the complaint of a text that is not JSON at all.
 */
type ParsedText =
  | {
    readonly ok: true;
    readonly value: unknown
  }
    | {
      readonly ok: false;
      readonly reason: string
    };

/**
 Parses a text that may be no JSON at all.

 @param text - what mise printed

 @returns the value, or why the text is not JSON

 @example
 ```ts
 const read = parseText({ text: answered.stdout, });
 ```
 */
function parseText({ text, }: { readonly text: string },): ParsedText {
  try {
    return {
      ok: true,
      value: JSON.parse(text,) as unknown,
    };
  }
  catch (error) {
    // A listing that is not JSON is a package whose steps this cannot name, and the reason is what the caller tells a reader.
    return {
      ok: false,
      reason: String(error,),
    };
  }
}

/**
 Reads mise's task listing out of the text it printed, keeping the entries this module reads fields from.

 A listing this cannot read is a package whose steps this cannot name, which is answered as a problem rather than as a package that
 declares none: a bundle built without the step its package declares is the fault this module exists to end.

 @param text - what `mise tasks --hidden --json` printed

 @returns every task the listing holds, or why the text is not a listing

 @example
 ```ts
 const listing = readTaskListing({ text: answered.stdout, });
 ```
 */
function readTaskListing({ text, }: { readonly text: string },): TaskListing {
  /**
   What the text parsed to, which is a value or the complaint of a text that is not JSON at all.
   */
  const read = parseText({ text, },);
  if (!read.ok) {
    return { problem: `what it printed is not JSON: ${read.reason}`, };
  }
  /**
   What the text holds, which is a list of tasks when mise printed one.
   */
  const parsed = read.value;
  if (!Array.isArray(parsed,)) {
    return { problem: 'what it printed is not a list of tasks', };
  }
  /**
   The entries of the listing, read as values of no stated kind so nothing they hold is trusted.
   */
  const entries: readonly unknown[] = parsed;
  return { tasks: entries.flatMap(function listed(task: unknown,): readonly ListedTask[] {
    if (!isRecord(task,)) {
      return [];
    }
    /**
     The fields this module reads of one entry: the task's name, the configuration file that declared it, and what it depends on.
     */
    const {
      name,
      source,
      depends,
    } = task;
    if ((typeof name) !== 'string') {
      return [];
    }
    return [{
      name,
      ...((typeof source) === 'string' ? { source } : {}),
      ...(Array.isArray(depends,) ? { depends } : {}),
    },];
  },), };
}

/**
 Reads the steps one task of one package declares.

 The task is looked up among the entries the package's own `mise.toml` declared, so a task of that name from a template or from
 another package is never read as this package's declaration.

 @param listing - every task mise listed

 @param plugin - the package whose declaration is read

 @param taskName - the task whose `depends` are the steps

 @returns the task names it depends on, in the order mise runs them, or why one of them is not a name this can hand to mise

 @example
 ```ts
 const steps = stepsOfOneTask({ listing, plugin, taskName: BUNDLING_TASK_NAME, });
 ```
 */
function stepsOfOneTask({
  listing,
  plugin,
  taskName,
}: {
  readonly listing: readonly ListedTask[];
  readonly plugin: PiPluginBuiltFile;
  readonly taskName: string;
},): DeclaredSteps {
  /**
   The file this package declares its tasks in, which every entry read here names as its source.
   */
  const taskFile = join(
    plugin.folder,
    TASK_FILE_NAME,
  );
  /**
   The name mise gives the task of this package, which a monorepo spells with the package's folder in front of it.
   */
  const scopedName = `//${plugin.name}:${taskName}`;
  /**
   The task, when this package declares one of that name at all.
   */
  const task = listing.find(function isThisPackagesTask(listed: ListedTask,): boolean {
    return (listed.source === taskFile) && ((listed.name === scopedName) || (listed.name === taskName));
  },);
  if (task === undefined) {
    return { steps: [], };
  }
  /**
   What the task depends on, which is nothing when the entry holds no list.
   */
  const depends = task.depends ?? [];
  /**
   The dependency spelled as anything but a task name, which this cannot hand to mise as one step.
   */
  const unreadable = depends.find(function isNotATaskName(entry: unknown,): boolean {
    return (typeof entry) !== 'string';
  },);
  if (unreadable !== undefined) {
    return { problem: `the ${taskName} task of ${plugin.name} declares a step this refresh cannot run: ${JSON.stringify(unreadable,)}`, };
  }
  return {
    steps: depends.filter(function isATaskName(entry: unknown,): entry is string {
      return (typeof entry) === 'string';
    },),
  };
}

/**
 Reads every step a package declares before it bundles, in the order mise runs them.

 @param run - how a command is run

 @param plugin - the package whose declaration is read

 @returns the steps it declares, with no name twice, or why they could not be read

 @example
 ```ts
 const declared = await stepsDeclaredBeforeTheBundle({ run, plugin, });
 ```
 */
export async function stepsDeclaredBeforeTheBundle({
  run,
  plugin,
}: {
  readonly run: RunCommand;
  readonly plugin: PiPluginBuiltFile;
},): Promise<DeclaredSteps> {
  /**
   What mise answered about the task graph the package takes part in.
   */
  const answered = await run({
    command: MISE_PROGRAM,
    words: TASK_LISTING_WORDS,
    folder: plugin.folder,
    timeoutMilliseconds: TASKS_READ_SECONDS * MILLISECONDS_PER_SECOND,
  },);
  if (answered.problem !== undefined) {
    return {
      problem: `could not ask ${MISE_PROGRAM} what ${plugin.name} runs before it bundles: ${answered.problem}`,
    };
  }
  if (answered.status !== 0) {
    return {
      problem: `could not ask ${MISE_PROGRAM} what ${plugin.name} runs before it bundles: ${complaintAndStatusOf({ answered, },)}`,
    };
  }
  /**
   The listing mise printed, or why it is not one.
   */
  const listing = readTaskListing({ text: answered.stdout, },);
  if ('problem' in listing) {
    return {
      problem: `could not read the tasks ${MISE_PROGRAM} listed for ${plugin.name}: ${listing.problem}`,
    };
  }
  /**
   The task names read so far, which is what keeps a name declared in both places from being run twice.
   */
  const seen: Set<string> = new Set<string>();
  /**
   Every step this package declares, in the order mise runs them.
   */
  const steps: string[] = [];
  for (const taskName of [
    BUILD_TASK_NAME,
    BUNDLING_TASK_NAME,
  ]) {
    /**
     What that task of this package declares, or why it could not be read.
     */
    const declared = stepsOfOneTask({
      listing: listing.tasks,
      plugin,
      taskName,
    },);
    if ('problem' in declared) {
      return { problem: declared.problem, };
    }
    for (const step of declared.steps) {
      if (seen.has(step,)) {
        continue;
      }
      seen.add(step,);
      steps.push(step,);
    }
  }
  return { steps, };
}

//endregion What a package declares

//region Running what a package declares

/**
 Runs one step a package declares, answering what a person is told when it did not end at 0.

 @param run - how a command is run

 @param plugin - the package whose step this is

 @param step - the task name the package declared

 @returns why the step did not end at 0, or nothing when it did

 @example
 ```ts
 const reason = await runOneDeclaredStep({ run, plugin, step: 'generate:pi-fallback-limits', });
 ```
 */
async function runOneDeclaredStep({
  run,
  plugin,
  step,
}: {
  readonly run: RunCommand;
  readonly plugin: PiPluginBuiltFile;
  readonly step: string;
},): Promise<string> {
  /**
   What mise answered when asked to run the step, in the package's own folder so a step named without a package resolves there.
   */
  const answered = await run({
    command: MISE_PROGRAM,
    words: [
      ...RUN_TASK_WORDS,
      step,
    ],
    folder: plugin.folder,
    timeoutMilliseconds: STEP_SECONDS * MILLISECONDS_PER_SECOND,
  },);
  if (answered.killedByItsOwnBound === true) {
    return `the step "${step}" of ${plugin.name} did not end within ${String(STEP_SECONDS,)} s, so it was stopped`;
  }
  if (answered.problem !== undefined) {
    return `the step "${step}" of ${plugin.name} could not be run: ${answered.problem}`;
  }
  if (answered.status !== 0) {
    return `the step "${step}" of ${plugin.name} failed: ${complaintAndStatusOf({ answered, },)}`;
  }
  return '';
}

/**
 Runs every step a package declares before it bundles, in the order mise runs them, and stops at the first that does not end at 0.

 @param run - how a command is run

 @param plugin - the package whose steps are run

 @returns why a step did not end at 0, or nothing when every step the package declares ran

 @example
 ```ts
 const reason = await runTheStepsDeclaredBeforeTheBundle({ run, plugin, });
 ```
 */
export async function runTheStepsDeclaredBeforeTheBundle({
  run,
  plugin,
}: {
  readonly run: RunCommand;
  readonly plugin: PiPluginBuiltFile;
},): Promise<string> {
  /**
   What the package declares, or why it could not be read.
   */
  const declared = await stepsDeclaredBeforeTheBundle({
    run,
    plugin,
  },);
  if ('problem' in declared) {
    return declared.problem;
  }
  for (const step of declared.steps) {
    /* oxlint-disable eslint/no-await-in-loop -- one step, then the next, in the order the package declared them: a later step reads what an earlier one wrote, so a promise per step would run them at once; see doc/lint/sequential-awaits.md */
    /**
     Why that step did not end at 0, which is empty when it did.
     */
    const reason = await runOneDeclaredStep({
      run,
      plugin,
      step,
    },);
    /* oxlint-enable eslint/no-await-in-loop */
    if (reason.length > 0) {
      return reason;
    }
  }
  return '';
}

//endregion Running what a package declares
