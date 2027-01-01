/**
 Holds every job that starts `.github/actions/pants-setup` to a checkout that has the programs the action runs.

 The action's steps run TypeScript from `package/`, so a job with a sparse checkout that leaves that folder out ends its
 first step with a module that cannot be found. One job of `.github/workflows/site-publish.yml` checked out the action's
 folder alone, and only a real publish runs it. The folder is read from the action, so moving the programs moves the rule.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  copyFile,
  cp,
  glob,
  mkdir,
  readdir,
  readFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';
import { parse, } from 'yaml';

import { importedSpecifiers, } from '../dist/final/node/testing.mjs';

import { createStepFixture, } from './github-actions-step-fixture.ts';

//region What is read

const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

const SETUP_ACTION = './.github/actions/pants-setup';

type Step = {
  readonly uses?: string;
  readonly run?: string;
  readonly with?: {
    readonly 'repository'?: unknown;
    readonly 'path'?: unknown;
    readonly 'sparse-checkout'?: unknown;
  };
};

type Workflow = { readonly jobs?: Readonly<Record<string, { readonly steps?: readonly Step[]; }>>; };

type Action = { readonly runs?: { readonly steps?: readonly Step[]; }; };

/** Every file of one pattern, parsed, by the name a `uses:` or a message gives it. */
async function parsed<const Document,>(
  { pattern, nameOf, }: { readonly pattern: string; readonly nameOf: (path: string,) => string; },
): Promise<ReadonlyMap<string, Document>> {
  const paths = await Array.fromAsync(glob(
    pattern,
    { cwd: repositoryRoot, },
  ),);
  const entries = await Promise.all(paths.toSorted()
    .map(async function read(path,): Promise<readonly [string, Document,]> {
      const text = await readFile(
        join(repositoryRoot, path,),
        'utf8',
      );
      return [nameOf(path,), parse(text,) as Document,];
    },),);
  return new Map(entries,);
}

const workflows = await parsed<Workflow>({
  pattern: '.github/workflows/*.{yml,yaml}',
  nameOf: function asItself(path,) {
    return path;
  },
},);

const actions = await parsed<Action>({
  pattern: '.github/actions/*/action.{yml,yaml}',
  nameOf: function asUsed(path,) {
    return `./${dirname(path,)}`;
  },
},);

//endregion What is read

//region The rule

/** The folders of the TypeScript programs an action's steps run. */
function programsOf(action: Action,): readonly string[] {
  return (action.runs?.steps ?? []).flatMap(function ofStep(step,) {
    return (step.run ?? '').split(' ',)
      .map(function trimmed(word,) {
        return word.trim();
      },)
      .filter(function isProgram(word,) {
        return word.endsWith('.ts',);
      },);
  },);
}

/** The setup action and every composite action that reaches it, however many wrap one another. */
function startingActions(all: ReadonlyMap<string, Action>,): ReadonlySet<string> {
  const starting = new Set([SETUP_ACTION,],);
  // Each pass adds the actions that use one found before; a pass that adds nothing ends it.
  for (let before = 0; before !== starting.size;) {
    before = starting.size;
    for (const [name, action,] of all) {
      if ((action.runs?.steps ?? []).some(function usesOne(step,) {
        return starting.has(step.uses ?? '',);
      },))
        starting.add(name,);
    }
  }
  return starting;
}

/** Whether a step checks out this repository into the workspace itself, where a local action is read from. */
function checksOutTheWorkspace(step: Step,): boolean {
  return (step.uses ?? '').startsWith('actions/checkout@',)
    && (step.with?.repository === undefined)
    && (step.with?.path === undefined);
}

/** The folders of a checkout step's sparse list, none for a whole checkout. */
function sparseFoldersOf(step: Step,): readonly string[] {
  const list = step.with?.['sparse-checkout'];
  if ((typeof list) !== 'string')
    return [];
  return list.split('\n',)
    .map(function folderOf(line,) {
      let folder = line.trim();
      while (folder.startsWith('/',))
        folder = folder.slice(1,);
      while (folder.endsWith('/',) || folder.endsWith('*',))
        folder = folder.slice(0, -1,);
      return folder;
    },)
    .filter(function isFolder(folder,) {
      return folder !== '';
    },);
}

function holds({ folders, wanted, }: { readonly folders: readonly string[]; readonly wanted: string; },): boolean {
  return folders.some(function covers(folder,) {
    return (wanted === folder) || wanted.startsWith(`${folder}/`,);
  },);
}

/** Every start of the setup action, and what is wrong with the checkout it starts from. */
function starts(
  { workflowsRead, actionsRead, programFolders, }: {
    readonly workflowsRead: ReadonlyMap<string, Workflow>;
    readonly actionsRead: ReadonlyMap<string, Action>;
    readonly programFolders: readonly string[];
  },
): readonly { readonly job: string; readonly faults: readonly string[]; }[] {
  const starting = startingActions(actionsRead,);
  return [...workflowsRead,].flatMap(function ofWorkflow([path, workflow,],) {
    return Object.entries(workflow.jobs ?? {},)
      .flatMap(function ofJob([id, job,],) {
        const steps = job.steps ?? [];
        const first = steps.findIndex(function startsIt(step,) {
          return starting.has(step.uses ?? '',);
        },);
        if (first === (-1))
          return [];
        // A later checkout of the workspace replaces the sparse list of an earlier one.
        const checkout = steps.slice(0, first,)
          .findLast(checksOutTheWorkspace,);
        const name = `${path} job ${id}`;
        if (checkout === undefined)
          return [{ job: name, faults: ['no checkout before the action',], },];
        const folders = sparseFoldersOf(checkout,);
        const faults = folders.length === 0
          ? []
          : programFolders.filter(function isMissing(wanted,) {
            return !holds({ folders, wanted, },);
          },);
        return [{ job: name, faults, },];
      },);
  },);
}

function faulty(found: readonly { readonly job: string; readonly faults: readonly string[]; }[],) {
  return found.filter(function hasFault(start,) {
    return start.faults.length > 0;
  },);
}

//endregion The rule

const setupAction = actions.get(SETUP_ACTION,) ?? {};
const programs = programsOf(setupAction,);

/**
 Every file the action's programs load through relative imports.

 @param entries - the programs the action runs

 @returns the programs and every relative file they load

 @example
 ```ts
 await loadedFilesOf(['package/a/src/x.ts']);
 ```
 */
async function loadedFilesOf(entries: readonly string[],): Promise<readonly string[]> {
  /**
   Every file reached so far.
   */
  const reached = new Set(entries,);
  /**
   The files still to read.
   */
  const pending = [...entries,];
  while (pending.length > 0) {
    /**
     The file read now.
     */
    const current = pending.pop() ?? '';
    /**
     Its text.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- the queue follows imports from the file just read, so the next file is not known until this read finishes.
    const sourceText = await readFile(
      join(repositoryRoot, current,),
      'utf8',
    );
    for (const { specifier, } of importedSpecifiers({ sourceText, },)) {
      if (!specifier.startsWith('.',))
        continue;
      /**
       The repository-relative file the specifier names.
       */
      const target = join(dirname(current,), specifier,);
      if (reached.has(target,))
        continue;
      reached.add(target,);
      pending.push(target,);
    }
  }
  return [...reached,];
}

const loadedFiles = await loadedFilesOf(programs,);
const programFolders = [...new Set(loadedFiles.map(function folderOf(program,) {
  return dirname(program,);
},),),];

//region A job for the controls

const FOLDER = 'package/a/src';

function checkoutStep(sparse?: string, extra: NonNullable<Step['with']> = {},): Step {
  return {
    uses: 'actions/checkout@0000',
    with: { ...(sparse === undefined ? {} : { 'sparse-checkout': sparse, }), ...extra, },
  };
}

function faultsOf(
  { steps, actionsRead = new Map(), }: { readonly steps: readonly Step[]; readonly actionsRead?: ReadonlyMap<string, Action>; },
): readonly string[] {
  return starts({
    workflowsRead: new Map([['w.yml', { jobs: { job: { steps, }, }, },],],),
    actionsRead,
    programFolders: [FOLDER,],
  },)
    .flatMap(function itsFaults(start,) {
      return start.faults;
    },);
}

const START: Step = { uses: SETUP_ACTION, };
const WITHOUT = '.github/actions/pants-setup\n';

//endregion A job for the controls

await describe({
  name: 'every checkout before pants-setup holds its programs',
  children: [
    it({
      name: 'reads the programs from the action and finds jobs that start it, so the rule below cannot pass on nothing',
      fn: async () => {
        expect(programs.length,).toBeGreaterThan(0,);
        expect(starts({ workflowsRead: workflows, actionsRead: actions, programFolders, },).length,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'every job of every workflow that starts the action has the program folder in its checkout',
      fn: async () => {
        const found = starts({ workflowsRead: workflows, actionsRead: actions, programFolders, },);
        expect(faulty(found,),).toStrictEqual([],);
      },
    },),
    it({
      name: 'reports a sparse checkout without the folder, and a job with no checkout',
      fn: async () => {
        expect(faultsOf({ steps: [checkoutStep(WITHOUT,), START,], },),).toStrictEqual([FOLDER,],);
        expect(faultsOf({ steps: [checkoutStep('package/a/srcs\npackage/a/src/deeper',), START,], },),).toStrictEqual([FOLDER,],);
        expect(faultsOf({ steps: [START,], },),).toStrictEqual(['no checkout before the action',],);
      },
    },),
    it({
      name: 'accepts a whole checkout, the folder itself and a folder above it',
      fn: async () => {
        for (const sparse of [undefined, `${WITHOUT}${FOLDER}`, `/${FOLDER}/`, 'package/a', 'package/**',]) {
          expect({ sparse, faults: faultsOf({ steps: [checkoutStep(sparse,), START,], },), },).toStrictEqual({ sparse, faults: [], },);
        }
      },
    },),
    it({
      name: 'counts the last checkout of the workspace before the action, not one of another repository or folder',
      fn: async () => {
        expect(faultsOf({ steps: [checkoutStep(), checkoutStep(WITHOUT,), START,], },),).toStrictEqual([FOLDER,],);
        expect(faultsOf({ steps: [checkoutStep(WITHOUT,), checkoutStep(), START,], },),).toStrictEqual([],);
        for (const elsewhere of [{ repository: 'a/b', }, { path: 'other', },]) {
          expect(faultsOf({ steps: [checkoutStep(WITHOUT,), checkoutStep(undefined, elsewhere,), START,], },),).toStrictEqual([FOLDER,],);
        }
      },
    },),
    it({
      name: 'follows composite actions that reach the setup action',
      fn: async () => {
        const actionsRead = new Map<string, Action>([
          ['./.github/actions/outer', { runs: { steps: [{ uses: './.github/actions/inner', },], }, },],
          ['./.github/actions/inner', { runs: { steps: [START,], }, },],
        ],);
        const steps = [checkoutStep(WITHOUT,), { uses: './.github/actions/outer', },];
        expect(faultsOf({ steps, actionsRead, },),).toStrictEqual([FOLDER,],);
      },
    },),
    it({
      name: 'the action\'s program runs from a checkout that holds the program folders and, as cone mode does, the files above them',
      fn: async () => {
        await using fixture = await createStepFixture();
        const [program,] = programs;
        // Cone mode: the whole folders, and the files directly in each folder above them up to the root.
        const above = [...new Set(programFolders.flatMap(function prefixesOf(folder,) {
          return folder.split('/',)
            .map(function prefix(_part, index, parts,) {
              return parts.slice(0, index,)
                .join('/',);
            },);
        },),),];
        await Promise.all(programFolders.map(async function copyFolder(folder,) {
          await mkdir(
            join(fixture.checkout, folder,),
            { recursive: true, },
          );
          await cp(
            join(repositoryRoot, folder,),
            join(fixture.checkout, folder,),
            { recursive: true, },
          );
        },),);
        await Promise.all(above.map(async function filesOf(parent,) {
          const entries = await readdir(
            join(repositoryRoot, parent,),
            { withFileTypes: true, },
          );
          await Promise.all(entries.filter(function isFile(entry,) {
            return entry.isFile();
          },)
            .map(async function copy(entry,) {
              await copyFile(
                join(repositoryRoot, parent, entry.name,),
                join(fixture.checkout, parent, entry.name,),
              );
            },),);
        },),);
        // Loading the program loads every module of every step, so an import from elsewhere would fail here.
        const run = await fixture.run({
          command: [process.execPath, join(fixture.checkout, program ?? '',), 'versions',],
          env: { NODE_VERSION_INPUT: '', PNPM_VERSION_INPUT: '', },
        },);
        expect({ status: run.status, stderr: run.stderr, },).toStrictEqual({ status: 0, stderr: '', },);
        expect(run.githubOutput,).toContain('node-version=',);
      },
    },),
  ],
},);
