/**
 Every path each replaced workflow watched still selects the check that replaces it, and every file the
 `catalog-specifiers` action runs is one `catalog-specifiers` reads.

 The plan replaced nine workflows, and one of them is a check's only reason to run for a path no package holds, so a path
 a workflow watched and the catalogue forgot would stop a check in silence. The lists stood in the workflows until
 2026-12-06, when the one push-checks workflow replaced them and this file stopped reading them out of the deleted files;
 they are carried here instead, one entry per line the workflow held, and a test cannot copy them from a file that no
 longer exists. What the pin still does is what it always did: probe each entry against the catalogue's own coverage.

 The pin covers the list every replaced workflow held, not one event's copy of it: a workflow that listed its paths under
 both `push` and `pull_request` listed the same entries twice.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { readFileSync, } from 'node:fs';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  CHECK_CATALOGUE,
  coverageOf,
  type DependencyGraph,
  type PushCheck,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region The workflows the plan replaces, and the checks they become

/**
 The repository root, which a test file does not run from: a test file runs from its package folder.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 What a string search answers when it finds nothing.
 */
const NOT_FOUND = -1;

/**
 The folder every replaced workflow sits in.
 */
const WORKFLOW_FOLDER = '.github/workflows/';

/**
 One replaced workflow, and what the plan does with the paths it watches.

 `checks` names the checks that replace the workflow: exactly one for most of them, and both jobs of `env-local-json` for
 the workflow that runs two. An empty list is the plan's own reading, and says why: `advisory-core` watched every push and
 every pull request, so its checks are the drift checks the plan starts at every head, which no path list can express.
 */
type ReplacedWorkflow = {
  /**
   The workflow's file name.
   */
  readonly file: string;
  /**
   The checks one of its watched paths must select.
   */
  readonly checks: readonly string[];
  /**
   Whether the workflow watched every push, which is why the list below is empty on purpose.
   */
  readonly watchesEveryPush: boolean;
  /**
   Every path the workflow's own `paths:` list held, and nothing for a workflow that watched every push.

   The entry that named the workflow's own file is `.github/workflows/push-checks.yml` now: the file that decides what
   this check runs is the one workflow, and a change to any workflow file selects every check through the shared inputs.
   */
  readonly watched: readonly string[];
};

/**
 The nine workflows the plan replaces, with the checks each one becomes.
 */
const REPLACED_WORKFLOWS: readonly ReplacedWorkflow[] = [
  { file: 'forbidden-strings.yml', checks: ['forbidden-strings',], watchesEveryPush: true, watched: [], },
  { file: 'catalog-specifiers.yml', checks: ['catalog-specifiers',], watchesEveryPush: true, watched: [], },
  {
    file: 'advisory-core.yml',
    checks: ['forbidden-strings', 'lint', 'rust-frozen-lockfile',],
    watchesEveryPush: true,
    watched: [],
  },
  {
    file: 'logger-fuzz.yml',
    checks: ['logger-fuzz',],
    watchesEveryPush: false,
    watched: [
      'package/logger/core/**',
      'package/logger/core.fuzz/**',
      'doc/decision/logger-fuzzing.md',
      '.github/workflows/push-checks.yml',
    ],
  },
  {
    file: 'toml-edit-fuzz.yml',
    checks: ['toml-edit-fuzz',],
    watchesEveryPush: false,
    watched: [
      'package/toml-edit/core/**',
      'package/toml-edit/core.fuzz/**',
      'package/test-fixture/toml-edit/**',
      'doc/decision/toml-edit-fuzzing.md',
      '.github/workflows/push-checks.yml',
    ],
  },
  {
    file: 'git-policy-cli-fuzz.yml',
    checks: ['git-policy-cli-fuzz',],
    watchesEveryPush: false,
    watched: [
      'package/git-policy/cli/**',
      'package/git-policy/cli.fuzz/**',
      'package/jsonc-edit/core-rust/**',
      'package/catalog-specifier/core-rust/**',
      'package/forbidden-strings/cli/**',
      'package/forbidden-strings/core/**',
      'package/linter/monochromatic-lint/**',
      '.github/workflows/push-checks.yml',
    ],
  },
  {
    file: 'readonly-semantic-bridge.yml',
    checks: ['semantic-bridge-linux', 'semantic-bridge-macos', 'semantic-bridge-windows',],
    watchesEveryPush: false,
    watched: [
      'package/config/oxlint/**',
      'package/ownership-markers/foreign-borrowed/**',
      'package/oxlint-plugin/no-restricted-syntax/**',
      'package/oxlint-plugin/prefer-readonly-parameter-type/**',
      'package/oxlint-plugin/shared/**',
      'package/test-fixture/oxlint-no-restricted-syntax/**',
      'pnpm-lock.yaml',
      '.github/workflows/push-checks.yml',
    ],
  },
  {
    file: 'env-local-json.yml',
    checks: ['env-local-json-host', 'env-local-json-container',],
    watchesEveryPush: false,
    watched: [
      'package/env-local-json/core/**',
      'package/test-harness/core-matrix/**',
      'package/search-fetch/core/**',
      'package/search-fetch/mcp/**',
      'package/search-fetch/pi-plugin/**',
      'package/search-fetch/cli/**',
      '.github/workflows/push-checks.yml',
      'task.ts',
      'pnpm-lock.yaml',
      'pnpm-workspace.yaml',
    ],
  },
  {
    file: 'fs-id.yml',
    checks: ['fs-id-linux', 'fs-id-macos', 'fs-id-windows',],
    watchesEveryPush: false,
    watched: [
      'package/fs-id/core/**',
      '.github/workflows/push-checks.yml',
    ],
  },
];

//endregion The workflows the plan replaces, and the checks they become

//region The pins

/**
 A graph with no declarations, which a pin does not need: every path here is one the check names itself, and the
 dependency graph only ever adds folders a check reads through a manifest.
 */
const NO_DECLARATIONS: DependencyGraph = {
  folderOfName: new Map<string, string>(),
  declares: new Map<string, readonly string[]>(),
};

/**
 One check of the catalogue by its id.

 @param id - the check's own id

 @returns the check

 @example
 ```ts
 checkOf('logger-fuzz');
 ```
 */
function checkOf(id: string,): PushCheck {
  for (const check of CHECK_CATALOGUE) {
    if (check.id === id) return check;
  }
  throw new Error(`the catalogue holds no check named ${id}`,);
}

/**
 The path one watched entry stands for: a glob is probed by a file inside the folder it names, and every other entry is
 its own path.

 @param watched - one entry of a workflow's `paths:` list

 @returns the repository path the pin hands to the check

 @example
 ```ts
 probedPathOf('package/logger/core/**'); // 'package/logger/core/probe.ts'
 ```
 */
function probedPathOf(watched: string,): string {
  if (watched.endsWith('/**',)) return `${watched.slice(0, -3,)}/probe.ts`;
  return watched;
}

/**
 Whether a check of the catalogue reads one path, with no dependency graph involved.

 @param options - the check's id and the path to match

 @returns whether the check reads the path

 @example
 ```ts
 readsPathOf({ id: 'logger-fuzz', path: 'doc/decision/logger-fuzzing.md' });
 ```
 */
function readsPathOf({
  id,
  path,
}: {
  readonly id: string;
  readonly path: string;
},): boolean {
  return coverageOf({
    check: checkOf(id,),
    changed: {
      start: 'a'.repeat(40,),
      paths: new Set([path,],),
    },
    graph: NO_DECLARATIONS,
  },).changeCount > 0;
}


//region The files the catalog-specifiers action runs

/**
 The composite action whose steps `catalog-specifiers` depends on.
 */
const REPO_TOOLS_ACTION = '.github/actions/repo-tools-setup/action.yml';

/**
 The installer program that action runs on the checkout.
 */
const INSTALLER_PROGRAM = 'package/monorepo-task/core-exec/src/repo-tools-setup.ts';

/**
 Every repository-relative file the installer program loads with a relative import, walked from the program itself.

 The walk is what makes the pin survive a new sibling: an installer file added to the program and left out of the check's
 patterns fails here rather than silently not selecting the check.

 @param entry - the installer program's repository-relative path

 @returns each file the program loads, the entry named first

 @example
 ```ts
 installerFilesOf('package/monorepo-task/core-exec/src/repo-tools-setup.ts');
 ```
 */
function installerFilesOf(entry: string,): readonly string[] {
  /**
   Every file reached so far, and the work stack of files still to read.
   */
  const reached = new Set<string>();
  /**
   The files still to read.
   */
  const pending: string[] = [entry,];
  while (pending.length > 0) {
    /**
     The file at the top of the stack, taken off so it is read once.
     */
    const file = pending.pop();
    if ((file === undefined) || reached.has(file,)) continue;
    reached.add(file,);
    /**
     The file's own text, which its imports are read out of.
     */
    const text = readFileSync(join(REPOSITORY_ROOT, file,), 'utf8',);
    for (const imported of relativeTypeScriptImportsOf(text,)) {
      /**
       The folder of the importing file, which a relative specifier is resolved against.
       */
      const folder = file.slice(0, file.lastIndexOf('/',),);
      pending.push(`${folder}/${imported}`,);
    }
  }
  return [...reached,].toSorted(function byPath(left: string, right: string,): number {
    return left.localeCompare(right,);
  },);
}

/**
 Every `.ts` file one source loads with a relative import, as the import's own path text.

 The scan reads each `from '<path>'` occurrence on the line and keeps the ones that begin with `./` and end in `.ts`,
 which is the form every module of this package uses.

 @param text - one source file's text

 @returns each relative specifier's path after `./`, in the order it is imported

 @example
 ```ts
 relativeTypeScriptImportsOf("import { a } from './b.ts';"); // ['b.ts']
 ```
 */
function relativeTypeScriptImportsOf(text: string,): readonly string[] {
  /**
   The relative specifiers found so far.
   */
  const imported: string[] = [];
  /**
   Where the next search starts, which every found specifier advances past.
   */
  const walk = { at: 0, };
  while (walk.at < text.length) {
    /**
     Where the next `from '` stands, or a negative number when the text holds no further import.
     */
    const fromAt = text.indexOf("from '", walk.at,);
    /**
     Whether this text holds no further relative import.
     */
    const exhausted = fromAt === NOT_FOUND;
    if (exhausted) break;
    /**
     Where the quoted specifier opens and closes.
     */
    const opensAt = fromAt + "from '".length;
    const closesAt = text.indexOf('\'', opensAt,);
    /**
     Whether this import's specifier is never closed, which ends the scan.
     */
    const unclosed = closesAt === NOT_FOUND;
    if (unclosed) break;
    /**
     The specifier's own text.
     */
    const specifier = text.slice(opensAt, closesAt,);
    if (specifier.startsWith('./',) && specifier.endsWith('.ts',)) imported.push(specifier.slice(2,),);
    walk.at = closesAt + 1;
  }
  return imported;
}

//endregion The files the catalog-specifiers action runs

//endregion The pins

await describe({
  name: '',
  children: [
    describe({
      name: 'a replaced workflow\'s paths list',
      children: REPLACED_WORKFLOWS.map(function pins(workflow: ReplacedWorkflow,) {
        return it({
          name: workflow.watchesEveryPush
            ? 'watched every push, so its checks run on every push and no path list can fail this pin'
            : `selected ${workflow.file === 'readonly-semantic-bridge.yml' || workflow.file === 'fs-id.yml' ? 'each operating system\'s check' : 'its check'} path by path`,
          fn: async () => {
            if (workflow.watchesEveryPush) {
              expect(workflow.watched,).toStrictEqual([],);
              return;
            }
            expect(workflow.watched.length,).toBeGreaterThan(0,);
            for (const watched of workflow.watched) {
              for (const id of workflow.checks) {
                expect(readsPathOf({ id, path: probedPathOf(watched,), },),).toBe(true,);
              }
            }
          },
        },);
      },),
    },),
    describe({
      name: 'the catalog-specifiers check',
      children: [
        it({
          name: 'reads the installer program the action runs and every file that program loads, path by path',
          fn: async () => {
            /**
             The action's own text, which names the program its step runs.
             */
            const action = readFileSync(join(REPOSITORY_ROOT, REPO_TOOLS_ACTION,), 'utf8',);
            expect(action,).toContain(`node ${INSTALLER_PROGRAM}`,);
            /**
             Every file the program loads, itself included.
             */
            const files = installerFilesOf(INSTALLER_PROGRAM,);
            expect(files.length,).toBeGreaterThan(1,);
            expect(files,).toContain('package/monorepo-task/core-exec/src/github-actions-step-support.ts',);
            for (const file of files) {
              expect(readsPathOf({ id: 'catalog-specifiers', path: file, },),).toBe(true,);
            }
            expect(readsPathOf({
              id: 'catalog-specifiers',
              path: 'package/monorepo-task/core-exec/src/catalog-specifiers-negative-control.ts',
            },),).toBe(true,);
          },
        },),
      ],
    },),
  ],
},);
