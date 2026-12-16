/**
 Guards that every package declaring `lint:detekt` reaches that task from its own `lint` task, which is how the root
 `mise run lint` aggregate enforces the monorepo KDoc rule: the root lint fans out to each package's `lint` and does
 not list `lint:detekt` itself, so a package whose `lint` skips detekt lets undocumented Kotlin pass the aggregate.
 Both declarations are read, the `mise.toml` one the local aggregate runs and the `task.ts` one CI's task runner reads.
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

//region Fixtures

/**
 One task declared by `mise tasks --json` or by a package `task.ts`.
 */
type DeclaredTask = {
  readonly depends?: readonly string[];
  readonly run?: unknown;
  readonly extends?: string;
};

/**
 One package that declares a `lint:detekt` task, with its repository path and task file.
 */
type KotlinPackage = {
  readonly packagePath: string;
  readonly taskFilePath: string;
};

/**
 Repository root, from this file's location inside `package/monorepo-task/core-exec/src`.
 */
const REPOSITORY_ROOT = join(import.meta.dirname, '..', '..', '..', '..',);

/**
 Suffix that names a package's KDoc scan task.
 */
const DETEKT_TASK_SUFFIX = ':lint:detekt';

/**
 Suffix that names the package lint task the root aggregate fans out to.
 */
const LINT_TASK_SUFFIX = ':lint';

/**
 Milliseconds per second for the `mise` bound.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Seconds `mise tasks --json` may take; it answers the whole graph in about a second warm.
 */
const MISE_ANSWER_SECONDS = 120;

/**
 `execFile` with a promise result, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program without a shell and waits for it to end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 Collects the task references a declaration makes: its `depends`, and any `{ tasks: [...] }` step in its `run`.
 */
function taskReferencesOf(declaration: DeclaredTask,): string[] {
  /** Every referenced local suffix or absolute `//` task name this declaration names. */
  const references: string[] = [...(declaration.depends ?? []),];
  const visit = (value: unknown,): void => {
    if (Array.isArray(value,)) {
      for (const item of value) visit(item,);
      return;
    }
    if (value === null) return;
    if ((typeof value) !== 'object') return;
    const record = value as Record<string, unknown>;
    if (Array.isArray(record.tasks,)) {
      for (const referencedTask of record.tasks) {
        if ((typeof referencedTask) === 'string') references.push(referencedTask,);
      }
      return;
    }
    for (const child of Object.values(record,)) visit(child,);
  };
  visit(declaration.run,);
  return references;
}

/**
 Resolves a task reference relative to the package that declared it.
 */
function absoluteTaskName(fromName: string, reference: string,): string {
  if (reference.startsWith('//',)) return reference;
  if (!fromName.startsWith('//',)) return reference;
  /** The package prefix before the task suffix, from the first colon of a `//package/...` task name. */
  const colon = fromName.indexOf(':',);
  return `${fromName.slice(0, colon,)}:${reference}`;
}

/**
 Whether a task reaches a named descendant through its declared references.

 @param tasksByName - every task the listing holds
 @param startName - the task whose references are walked
 @param targetName - the task that must be reached
 */
function reaches({
  tasksByName,
  startName,
  targetName,
}: {
  readonly tasksByName: ReadonlyMap<string, DeclaredTask>;
  readonly startName: string;
  readonly targetName: string;
},): boolean {
  /** Visited tasks stop cycles and repeated edges. */
  const visited = new Set<string>();
  /** Pending references, starting with the start task's own. */
  const pending = [startName,];
  while (pending.length > 0) {
    const current = pending.pop();
    if ((current === undefined) || visited.has(current,)) continue;
    if (current === targetName) return true;
    visited.add(current,);
    const declaration = tasksByName.get(current,);
    if (declaration === undefined) continue;
    for (const reference of taskReferencesOf(declaration,))
      pending.push(absoluteTaskName(current, reference,),);
  }
  return false;
}

/**
 Reads the full mise task listing and indexes it by task name.
 */
async function miseTasksByName(): Promise<ReadonlyMap<string, DeclaredTask>> {
  /** The mise executable on PATH, as the repository's task tests resolve it. */
  const mise = await resolveMise();
  /** The listing's JSON output. */
  const ended = await execFileAsync(mise, [
    'tasks',
    '--all',
    '--hidden',
    '--json',
  ], {
    cwd: REPOSITORY_ROOT,
    encoding: 'utf8',
    killSignal: 'SIGKILL',
    maxBuffer: 64 * 1_024 * 1_024,
    timeout: MISE_ANSWER_SECONDS * MILLISECONDS_PER_SECOND,
  },);
  const listing = JSON.parse(ended.stdout,) as readonly (DeclaredTask & { readonly name: string })[];
  return new Map(listing.map((task,) => [task.name, task,]),);
}

/**
 Loads one package's `task.ts` declarations.
 */
async function loadTaskFile(taskFilePath: string,): Promise<ReadonlyMap<string, DeclaredTask>> {
  const loaded: unknown = await import(pathToFileURL(taskFilePath,).href,);
  const defined = (loaded as { readonly default: Record<string, DeclaredTask> }).default;
  return new Map(Object.entries(defined,),);
}

//endregion Fixtures

/**
 The task listing the package guards read once.
 */
const tasksByName = await miseTasksByName();

/**
 Repository-relative paths of every package declaring `lint:detekt` in its mise tasks.
 */
const kotlinPackages: readonly KotlinPackage[] = [...tasksByName.keys(),]
  .filter((name,) => name.startsWith('//package/',) && name.endsWith(DETEKT_TASK_SUFFIX,),)
  .map((name,) => {
    const packagePath = name.slice(2, (-DETEKT_TASK_SUFFIX.length),);
    return {
      packagePath,
      taskFilePath: join(REPOSITORY_ROOT, packagePath, 'task.ts',),
    };
  },)
  .toSorted((left, right,) => (left.packagePath < right.packagePath ? (-1) : 1),);

/**
 Every package's `task.ts` declarations, by package path.
 */
const taskFileDeclarations = new Map<string, ReadonlyMap<string, DeclaredTask>>(
  await Promise.all(kotlinPackages.map(async (kotlinPackage,) => {
    /** The package's own task.ts declarations, loaded once for the cases below. */
    const declarations = await loadTaskFile(kotlinPackage.taskFilePath,);
    return [kotlinPackage.packagePath, declarations,] as const;
  },),),
);

/**
 Paths of every package's `mise.toml`, so the listing is checked against the files on disk.
 */
const packageMiseFiles = await Array.fromAsync(glob('package/*/*/mise.toml', { cwd: REPOSITORY_ROOT, },),);

await describe({
  name: 'each package that declares lint:detekt reaches it from its own lint task',
  children: [
    it({
      name: 'finds the Kotlin packages declaring lint:detekt, so this guard is not vacuous',
      fn: async () => {
        expect(kotlinPackages.length,).toBeGreaterThan(0,);
        expect(packageMiseFiles.length,).toBeGreaterThan(0,);
      },
    },),
    ...kotlinPackages.flatMap((kotlinPackage,) => {
      const miseLintName = `//${kotlinPackage.packagePath}${LINT_TASK_SUFFIX}`;
      const miseDetektName = `//${kotlinPackage.packagePath}${DETEKT_TASK_SUFFIX}`;
      const localLintName = 'lint';
      const localDetektName = `lint:detekt`;
      return [
        it({
          name: `${kotlinPackage.packagePath} runs lint:detekt from its mise lint task`,
          fn: async () => {
            expect(reaches({
              tasksByName,
              startName: miseLintName,
              targetName: miseDetektName,
            },),).toBe(true,);
          },
        },),
        it({
          name: `${kotlinPackage.packagePath} runs lint:detekt from its task.ts lint task`,
          fn: async () => {
            /** The package's own task.ts declarations. */
            const declarations = taskFileDeclarations.get(kotlinPackage.packagePath,);
            expect(declarations,).toBeDefined();
            expect(declarations?.has(localDetektName,),).toBe(true,);
            expect(reaches({
              tasksByName: declarations ?? new Map(),
              startName: localLintName,
              targetName: localDetektName,
            },),).toBe(true,);
          },
        },),
      ];
    },),
  ],
},);
