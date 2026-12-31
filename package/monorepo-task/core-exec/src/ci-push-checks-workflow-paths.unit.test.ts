/**
 Every path each replaced workflow watched still selects the check that replaces it, and every file the
 `catalog-specifiers` action runs is one `catalog-specifiers` reads.

 The check chooser replaced nine workflows, and one of them was a check's only reason to run for a path no package held.
 The nine files were deleted on 2026-12-06, so their `paths:` lists are carried here, one entry per line the file held,
 read from each file's own last version on `main` at `9acd8e7afe`, the commit this round started from
 (`git show 9acd8e7afe:.github/workflows/logger-fuzz.yml`). A path the catalogue forgot fails here instead of quietly
 stopping a check, which is the pin the files themselves used to give.

 Every list is carried as the file spelled it, duplicates included: `env-local-json.yml` listed `pnpm-lock.yaml`
 and `pnpm-workspace.yaml` twice, which changes no answer and is not this control's to tidy. The retired package task
 mirror file is left out of the carried lists because step 28 deletes it.
 The one misspelled folder whose package lives at the singular path, `ownership-markers` in
 `readonly-semantic-bridge.yml`, is carried at the existing `ownership-marker` path so this control pins the change
 that actually selects the semantic-bridge checks (issue 3615).
 Two paths the replaced workflow watched, `package/config/oxlint/**` and
 `package/oxlint-plugin/no-restricted-syntax/**`, are recorded as unread instead, because the semantic-bridge host
 tasks never read those folders and issue 1845 removed them from the check's reads; this control pins that they stay
 unread.

 A workflow that watched every push is named with that fact, and its carried list is empty on purpose, so the three that
 filtered nothing can never pass unnoticed.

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

//region The workflows the check chooser replaces, and the checks they become

/**
 The repository root, which a test file does not run from: a test file runs from its package folder.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 What an index search answers when it finds nothing.
 */
const NOT_FOUND = -1;

/**
 One replaced workflow, and what the check chooser does with the paths it watched.

 `checks` names the checks that replace the workflow: exactly one for most of them, and both jobs of `env-local-json` for
 the workflow that ran two. An empty list is the check chooser's own reading, and says why: `advisory-core` watched
 every push and every pull request, so its checks are the drift checks the check chooser starts at every head, which no
 path list can express.
 */
type ReplacedWorkflow = {
  /**
   The workflow's file name, which is what a reader passes to `git show` to read the lists below.
   */
  readonly file: string;
  /**
   The checks one of its watched paths must select.
   */
  readonly checks: readonly string[];
  /**
   Whether the workflow watched every push, which is why its `paths:` lists are empty on purpose.
   */
  readonly watchesEveryPush: boolean;
  /**
   The `push` trigger's path list, as the file spelled it.
   */
  readonly pushPaths: readonly string[];
  /**
   The `pull_request` trigger's path list, as the file spelled it.
   */
  readonly requestPaths: readonly string[];
  /**
   Paths the old workflow watched that its replacement no longer reads, because the job never exercises them.
   */
  readonly unreadPaths?: readonly string[];
};

/**
 The nine workflows the check chooser replaced, with the checks each one became and the paths each one watched.
 */
const REPLACED_WORKFLOWS: readonly ReplacedWorkflow[] = [
  {
    file: 'forbidden-strings.yml',
    checks: ['forbidden-strings',],
    watchesEveryPush: true,
    pushPaths: [],
    requestPaths: [],
  },
  {
    file: 'catalog-specifiers.yml',
    checks: ['catalog-specifiers',],
    watchesEveryPush: true,
    pushPaths: [],
    requestPaths: [],
  },
  {
    file: 'advisory-core.yml',
    checks: ['forbidden-strings', 'lint', 'rust-frozen-lockfile',],
    watchesEveryPush: true,
    pushPaths: [],
    requestPaths: [],
  },
  {
    file: 'logger-fuzz.yml',
    checks: ['logger-fuzz',],
    watchesEveryPush: false,
    pushPaths: [
      'package/logger/core/**',
      'package/logger/core.fuzz/**',
      'doc/decision/logger-fuzzing.md',
      '.github/workflows/logger-fuzz.yml',
    ],
    requestPaths: [
      'package/logger/core/**',
      'package/logger/core.fuzz/**',
      'doc/decision/logger-fuzzing.md',
      '.github/workflows/logger-fuzz.yml',
    ],
  },
  {
    file: 'toml-edit-fuzz.yml',
    checks: ['toml-edit-fuzz',],
    watchesEveryPush: false,
    pushPaths: [
      'package/toml-edit/core/**',
      'package/toml-edit/core.fuzz/**',
      'package/test-fixture/toml-edit/**',
      'doc/decision/toml-edit-fuzzing.md',
      '.github/workflows/toml-edit-fuzz.yml',
    ],
    requestPaths: [
      'package/toml-edit/core/**',
      'package/toml-edit/core.fuzz/**',
      'package/test-fixture/toml-edit/**',
      'doc/decision/toml-edit-fuzzing.md',
      '.github/workflows/toml-edit-fuzz.yml',
    ],
  },
  {
    file: 'git-policy-cli-fuzz.yml',
    checks: ['rust-lint',],
    watchesEveryPush: false,
    pushPaths: [
      'package/git-policy/cli/**',
      'package/git-policy/cli.fuzz/**',
      'package/jsonc-edit/core-rust/**',
      'package/catalog-specifier/core-rust/**',
      'package/forbidden-strings/cli/**',
      'package/forbidden-strings/core/**',
      'package/linter/monochromatic-lint/**',
    ],
    requestPaths: [
      'package/git-policy/cli/**',
      'package/git-policy/cli.fuzz/**',
      'package/jsonc-edit/core-rust/**',
      'package/catalog-specifier/core-rust/**',
      'package/forbidden-strings/cli/**',
      'package/forbidden-strings/core/**',
      'package/linter/monochromatic-lint/**',
    ],
    // The workflow file is gone, and the Rust lint check reads no workflow file itself: its job's lines reach it through
    // the job-files reader instead, so this carried path selects nothing by the check's own patterns.
    unreadPaths: ['.github/workflows/git-policy-cli-fuzz.yml',],
  },
  {
    file: 'readonly-semantic-bridge.yml',
    checks: ['semantic-bridge-linux', 'semantic-bridge-macos', 'semantic-bridge-windows',],
    watchesEveryPush: false,
    pushPaths: [
      'package/ownership-marker/foreign-borrowed/**',
      'package/oxlint-plugin/prefer-readonly-parameter-type/**',
      'package/oxlint-plugin/shared/**',
      'package/test-fixture/oxlint-no-restricted-syntax/**',
      'pnpm-lock.yaml',
      '.github/workflows/readonly-semantic-bridge.yml',
    ],
    requestPaths: [
      'package/ownership-marker/foreign-borrowed/**',
      'package/oxlint-plugin/prefer-readonly-parameter-type/**',
      'package/oxlint-plugin/shared/**',
      'package/test-fixture/oxlint-no-restricted-syntax/**',
      'pnpm-lock.yaml',
      '.github/workflows/readonly-semantic-bridge.yml',
    ],
    unreadPaths: [
      'package/config/oxlint/**',
      'package/oxlint-plugin/no-restricted-syntax/**',
    ],
  },
  {
    file: 'env-local-json.yml',
    checks: ['env-local-json-host', 'env-local-json-container',],
    watchesEveryPush: false,
    pushPaths: [
      'package/env-local-json/core/**',
      'package/test-harness/core-matrix/**',
      'package/search-fetch/core/**',
      'package/search-fetch/mcp/**',
      'package/search-fetch/pi-plugin/**',
      'package/search-fetch/cli/**',
      '.github/workflows/env-local-json.yml',
      'pnpm-lock.yaml',
      'pnpm-workspace.yaml',
      'pnpm-lock.yaml',
      'pnpm-workspace.yaml',
    ],
    requestPaths: [
      'package/env-local-json/core/**',
      'package/test-harness/core-matrix/**',
      'package/search-fetch/core/**',
      'package/search-fetch/mcp/**',
      'package/search-fetch/pi-plugin/**',
      'package/search-fetch/cli/**',
      '.github/workflows/env-local-json.yml',
      'pnpm-lock.yaml',
      'pnpm-workspace.yaml',
      'pnpm-lock.yaml',
      'pnpm-workspace.yaml',
    ],
  },
  {
    file: 'fs-id.yml',
    checks: ['fs-id-linux', 'fs-id-macos', 'fs-id-windows',],
    watchesEveryPush: false,
    pushPaths: [
      'package/fs-id/core/**',
      '.github/workflows/fs-id.yml',
    ],
    requestPaths: [
      'package/fs-id/core/**',
      '.github/workflows/fs-id.yml',
    ],
  },
];

//endregion The workflows the check chooser replaces, and the checks they become

//region Reading a workflow's own path list

/**
 The `pathsOf` reader and its two cases are gone with the nine files it read: no workflow that triggers on a merge queue
 lists `paths:` on its `pull_request` trigger any more, and the carried lists above are plain data.
 `merge-group-scope-workflows.unit.test.ts` is the control that a workflow adding such a list is noticed.
 */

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

 @throws {@link Error} When the catalogue holds no check by that id, because a pin of a missing check would pass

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

//endregion The pins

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
      name: 'a replaced workflow\'s carried paths list',
      children: REPLACED_WORKFLOWS.map(function pins(workflow: ReplacedWorkflow,) {
        return it({
          name: `selects ${workflow.file === 'readonly-semantic-bridge.yml' ? 'each operating system\'s check' : 'its check'} path by path, and carries no list exactly when the file watched every push`,
          fn: async () => {
            if (workflow.watchesEveryPush) {
              expect(workflow.pushPaths,).toStrictEqual([],);
              expect(workflow.requestPaths,).toStrictEqual([],);
            }
            else {
              expect(workflow.pushPaths.length,).toBeGreaterThan(0,);
            }
            /**
             Every entry the two triggers watched, which the file either shared or left out.
             */
            for (const watched of [...workflow.pushPaths, ...workflow.requestPaths,]) {
              for (const id of workflow.checks) {
                expect(readsPathOf({ id, path: probedPathOf(watched,), },),).toBe(true,);
              }
            }
            for (const unread of workflow.unreadPaths ?? []) {
              for (const id of workflow.checks) {
                expect(readsPathOf({ id, path: probedPathOf(unread,), },),).toBe(false,);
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
