/**
 The site-publish workflow's sparse checkouts against the folders the site needs.

 Since 2026-12-06 every job of `.github/workflows/site-publish.yml` but `build` checks out only the folders it reads,
 with a blob-less partial clone (the owner: "Sparse checkouts (Recommended)"): on a trial branch's dry runs the then
 separate `version` job's checkout took 4 s and 6 s instead of 55 s, and the `sweep` job's 2 s and 6 s instead of 29 s.
 `build`, which has held both since the owner's "Merge them (Recommended)" the same day, keeps its whole checkout,
 because in a blob-less clone its Git LFS pull took 287 s instead of about 1 s.

 A folder missing from a list fails that job's install, so this suite computes what each list must hold and compares:
 the site package and every workspace package it reaches through `workspace:` dependencies (the walk reproduced
 `pnpm --filter '@monochromatic-dev/ssg-aquati.cat...' list` exactly on 2026-12-06), plus the folders the setup
 steps read outside that walk, each named with the failure that showed it.

 The readers scan strings rather than use regular expressions, as `no-restricted-syntax/no-regex` asks.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path/posix';
import { fileURLToPath, } from 'node:url';

//region Where things live

/**
 The repository root, four folders above this suite.
 */
const REPOSITORY_FOLDER = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The workflow whose checkouts this suite reads.
 */
const WORKFLOW_PATH = join(
  REPOSITORY_FOLDER,
  '.github',
  'workflows',
  'site-publish.yml',
);

/**
 The folder every workspace package sits two levels under, as `pnpm-workspace.yaml`'s `package/*\/*` glob says.
 */
const WORKSPACE_FOLDER = 'package';

/**
 The packages the publish installs, which the workflow's `install-filter` names with `...` after each.
 */
const INSTALLED_PACKAGES = [
  '@monochromatic-dev/ssg-aquati.cat',
  '@monochromatic-dev/ssg-aquati.cat-fastly-serve',
] as const;

/**
 Folders the setup steps read outside the site's dependencies, each with what showed it.
 */
const SETUP_FOLDERS = [
  // The workflow itself and the two setup actions it runs.
  '.github',
  // pnpm's patchedDependencies; without it the install stopped on ERR_PNPM_PATCH_NOT_FOUND (trial run 47647000450).
  'patches',
  // .pnpmfile.mjs links js-yaml and sax to a stub here; without it ERR_PNPM_LOCAL_SUBDEP_NOT_ALLOWED (run 47647684844).
  'package/pnpm-override',
  // repo-tools-setup runs package/monorepo-task/core-exec/src/repo-tools-setup.ts, and pants-setup runs
  // package/monorepo-task/core-exec/src/pants-setup.ts; both run before an install and load the shared download
  // retry policy from its package source.
  'package/download-retry/core',
  'package/github-actions-step/core',
  'package/pants-task-invocation/core',
  'package/monorepo-task/core-exec',
] as const;

/**
 The job that keeps its whole checkout.
 */
const WHOLE_CHECKOUT_JOB = 'build';

/**
 The job that checks out only what it reads (the owner, 2026-12-06: "Check out only what it reads (Recommended)").
 */
const NARROW_CHECKOUT_JOB = 'release';

/**
 The folders {@link NARROW_CHECKOUT_JOB} reads: the pinned Node setup action and the folder of the programs the job runs,
 the setup action's and the release step's; cone mode keeps `chromapm.lock.json` with every file at the root.
 */
const NARROW_CHECKOUT_FOLDERS = [
  '.github/actions/pants-setup',
  'package/download-retry/core',
  'package/github-actions-step/core',
  'package/pants-task-invocation/core',
  'package/monorepo-task/core-exec/src',
] as const;

/**
 The partial-clone filter of every sparse job.
 */
const BLOBLESS_FILTER = 'filter: blob:none';

/**
 The line that opens a checkout step's sparse list.
 */
const SPARSE_OPENING = 'sparse-checkout: |';

/**
 The text that marks a checkout step.
 */
const CHECKOUT_USES = 'uses: actions/checkout@';

//endregion Where things live

//region Readers

/**
 One checkout step as this suite reads it.
 */
type CheckoutStep = {
  /**
   The job the step belongs to.
   */
  readonly job: string;
  /**
   The step's `with:` lines, trimmed.
   */
  readonly withLines: readonly string[];
  /**
   The folders of its sparse list, empty when it has none.
   */
  readonly sparseFolders: readonly string[];
};

/**
 The parts of a workspace package's manifest the walk reads.
 */
type WorkspaceManifest = {
  /**
   Runtime dependencies.
   */
  readonly dependencies?: Readonly<Record<string, string>>;
  /**
   Development dependencies, which `pnpm --filter <name>...` installs too.
   */
  readonly devDependencies?: Readonly<Record<string, string>>;
  /**
   Optional dependencies.
   */
  readonly optionalDependencies?: Readonly<Record<string, string>>;
};

/**
 Count the spaces a line starts with.

 @param line - one line of the workflow

 @returns how many leading spaces it has
 */
function indentOf(line: string,): number {
  return line.length - line.trimStart().length;
}

/**
 Read every checkout step of the workflow with its job, its `with:` lines and its sparse list.

 @param lines - the workflow's lines

 @returns one entry per checkout step, in file order
 */
function checkoutSteps(lines: readonly string[],): readonly CheckoutStep[] {
  /**
   The steps found so far.
   */
  const steps: CheckoutStep[] = [];
  /**
   The job the scan is inside, read from each two-space key under `jobs:`.
   */
  let job = '';
  for (const [position, line,] of lines.entries()) {
    if ((indentOf(line,) === 2) && line.trimEnd().endsWith(':',) && (!line.trimStart().startsWith('#',)))
      job = line.trim().slice(0, -1,);
    if (!line.includes(CHECKOUT_USES,))
      continue;
    /**
     The step's own indentation, whose deeper lines are its body.
     */
    const stepIndent = indentOf(line,);
    /**
     The lines after `uses:` that belong to this step.
     */
    const body: string[] = [];
    for (const next of lines.slice(position + 1,)) {
      if ((next.trim() !== '') && (indentOf(next,) <= stepIndent) && (!next.trimStart().startsWith('with:',)))
        break;
      body.push(next,);
    }
    /**
     The trimmed lines of the step's body, comments and blank lines left out.
     */
    const withLines = body
      .map(function trimmed(bodyLine: string,) {
        return bodyLine.trim();
      },)
      .filter(function isSetting(bodyLine: string,) {
        return (bodyLine !== '') && (!bodyLine.startsWith('#',));
      },);
    /**
     Where the sparse list opens in the body, or -1.
     */
    const opening = body.findIndex(function opensSparseList(bodyLine: string,) {
      return bodyLine.trim() === SPARSE_OPENING;
    },);
    /**
     The sparse list's own lines, deeper than its opening line.
     */
    const sparseFolders: string[] = [];
    if (opening !== (-1)) {
      /**
       The opening line's indentation.
       */
      const openingIndent = indentOf(body[opening] ?? '',);
      for (const listLine of body.slice(opening + 1,)) {
        if ((listLine.trim() === '') || (indentOf(listLine,) <= openingIndent))
          break;
        sparseFolders.push(listLine.trim(),);
      }
    }
    steps.push({
      job,
      withLines,
      sparseFolders,
    },);
  }
  return steps;
}

/**
 Read a folder's `package.json`, or nothing when the folder has none.

 @param folder - folder relative to the repository root

 @returns the manifest's text, or an empty string when there is no manifest

 @throws the read's own error for anything but a missing file
 */
async function manifestTextOf(folder: string,): Promise<string> {
  try {
    return await readFile(
      join(
        REPOSITORY_FOLDER,
        folder,
        'package.json',
      ),
      'utf8',
    );
  }
  catch (failure) {
    if (Error.isError(failure,) && ('code' in failure) && (failure.code === 'ENOENT'))
      return '';
    throw failure;
  }
}

/**
 Map every workspace package's name to its folder, reading `package/*\/*\/package.json`.

 @returns the folder of each package name, relative to the repository root
 */
async function packageFolders(): Promise<ReadonlyMap<string, string>> {
  /**
   The names found so far.
   */
  const folders = new Map<string, string>();
  /**
   The category folders under the workspace folder.
   */
  const categories = await readdir(
    join(
      REPOSITORY_FOLDER,
      WORKSPACE_FOLDER,
    ),
    { withFileTypes: true, },
  );
  for (const category of categories) {
    if (!category.isDirectory())
      continue;
    /**
     The package folders of this category.
     */
    // oxlint-disable-next-line no-await-in-loop -- one directory read per category, a few dozen in all
    const members = await readdir(
      join(
        REPOSITORY_FOLDER,
        WORKSPACE_FOLDER,
        category.name,
      ),
      { withFileTypes: true, },
    );
    for (const member of members) {
      if (!member.isDirectory())
        continue;
      /**
       The folder, relative to the repository root.
       */
      const folder = join(
        WORKSPACE_FOLDER,
        category.name,
        member.name,
      );
      /**
       The manifest's text, or an empty string when the folder holds none.
       */
      // oxlint-disable-next-line no-await-in-loop -- one small read per folder, read in order so the map is stable
      const text = await manifestTextOf(folder,);
      if (text === '')
        continue;
      /**
       The manifest's name, when it has one.
       */
      const { name, } = JSON.parse(text,) as { readonly name?: string };
      if (name !== undefined)
        folders.set(
          name,
          folder,
        );
    }
  }
  return folders;
}

/**
 The folders of the installed packages and every workspace package they reach through `workspace:` dependencies.

 @param folders - folder of each workspace package name

 @returns the reached folders, relative to the repository root
 */
async function dependencyFolders(folders: ReadonlyMap<string, string>,): Promise<ReadonlySet<string>> {
  /**
   Names already walked.
   */
  const walked = new Set<string>();
  /**
   Names still to walk.
   */
  const pending: string[] = [...INSTALLED_PACKAGES,];
  /**
   The folders reached.
   */
  const reached = new Set<string>();
  for (let name = pending.pop(); name !== undefined; name = pending.pop()) {
    if (walked.has(name,))
      continue;
    walked.add(name,);
    /**
     The package's folder, when it is a workspace package.
     */
    const folder = folders.get(name,);
    if (folder === undefined)
      continue;
    /**
     The package's manifest.
     */
    // oxlint-disable-next-line no-await-in-loop -- the walk reads each manifest to learn what to read next
    const manifest = JSON.parse(await readFile(
      join(
        REPOSITORY_FOLDER,
        folder,
        'package.json',
      ),
      'utf8',
    ),) as WorkspaceManifest;
    reached.add(folder,);
    for (const section of [manifest.dependencies, manifest.devDependencies, manifest.optionalDependencies,]) {
      for (const [dependency, specifier,] of Object.entries(section ?? {},)) {
        if (specifier.startsWith('workspace:',))
          pending.push(dependency,);
      }
    }
  }
  return reached;
}

//endregion Readers

await describe({
  name: 'the site-publish workflow\'s sparse checkouts',
  children: [
    it({
      name: 'check out the site, its workspace dependencies and the setup folders in every job but build, which stays whole, and release, which takes only what it reads',
      fn: async () => {
        /**
         The workflow's lines.
         */
        const lines = (await readFile(
          WORKFLOW_PATH,
          'utf8',
        )).split('\n',);
        /**
         Every checkout step.
         */
        const steps = checkoutSteps(lines,);
        /**
         The folders every sparse list must hold, sorted.
         */
        const expected = [
          ...await dependencyFolders(await packageFolders(),),
          ...SETUP_FOLDERS,
        ].toSorted();
        expect(steps.length > 1,).toBe(true,);
        expect(expected.includes('package/ssg/aquati.cat',),).toBe(true,);
        for (const step of steps) {
          if (step.job === WHOLE_CHECKOUT_JOB) {
            expect({ job: step.job, sparse: step.sparseFolders, },).toStrictEqual({ job: step.job, sparse: [], },);
            expect(step.withLines.some(function isFilter(withLine: string,) {
              return withLine.startsWith('filter:',);
            },),).toBe(false,);
            continue;
          }
          expect({ job: step.job, sparse: step.sparseFolders.toSorted(), },).toStrictEqual({
            job: step.job,
            sparse: step.job === NARROW_CHECKOUT_JOB ? [...NARROW_CHECKOUT_FOLDERS,].toSorted() : expected,
          },);
          expect({ job: step.job, filter: step.withLines.includes(BLOBLESS_FILTER,), },)
            .toStrictEqual({ job: step.job, filter: true, },);
        }
      },
    },),
  ],
},);
