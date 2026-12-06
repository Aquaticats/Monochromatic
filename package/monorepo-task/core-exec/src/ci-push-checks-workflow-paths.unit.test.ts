/**
 Every path each replaced workflow watches today still selects the check that replaces it, and every file the
 `catalog-specifiers` action runs is one `catalog-specifiers` reads.

 The plan replaces nine workflows, and one of them is a check's only reason to run for a path no package holds. Reading the
 lists out of the workflows themselves, rather than from a copy of them, is what makes this a pin: a path that a
 workflow watches and the catalogue forgot fails here instead of quietly stopping a check.

 A workflow whose `paths:` list this file cannot find is a failure, not a skip: the three replaced workflows that watch
 every push are named with that fact, so an empty list can never pass unnoticed.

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
  type Absence,
  CHECK_CATALOGUE,
  coverageOf,
  NOTHING_FOUND,
  present,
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
   Whether the workflow watches every push, which is why its `paths:` list is empty on purpose.
   */
  readonly watchesEveryPush: boolean;
};

/**
 The nine workflows the plan replaces, with the checks each one becomes.
 */
const REPLACED_WORKFLOWS: readonly ReplacedWorkflow[] = [
  { file: 'forbidden-strings.yml', checks: ['forbidden-strings',], watchesEveryPush: true, },
  { file: 'catalog-specifiers.yml', checks: ['catalog-specifiers',], watchesEveryPush: true, },
  { file: 'advisory-core.yml', checks: ['forbidden-strings', 'lint', 'rust-frozen-lockfile',], watchesEveryPush: true, },
  { file: 'logger-fuzz.yml', checks: ['logger-fuzz',], watchesEveryPush: false, },
  { file: 'toml-edit-fuzz.yml', checks: ['toml-edit-fuzz',], watchesEveryPush: false, },
  { file: 'git-policy-cli-fuzz.yml', checks: ['git-policy-cli-fuzz',], watchesEveryPush: false, },
  {
    file: 'readonly-semantic-bridge.yml',
    checks: ['semantic-bridge-linux', 'semantic-bridge-macos', 'semantic-bridge-windows',],
    watchesEveryPush: false,
  },
  { file: 'env-local-json.yml', checks: ['env-local-json-host', 'env-local-json-container',], watchesEveryPush: false, },
  {
    file: 'fs-id.yml',
    checks: ['fs-id-linux', 'fs-id-macos', 'fs-id-windows',],
    watchesEveryPush: false,
  },
];

//endregion The workflows the plan replaces, and the checks they become

//region Reading a workflow's own path list

/**
 The indentation a step's items are written at, once the workflow's own quotes are removed.
 */
const PATH_ITEM_LEAD = '    - ';
/**
 The indentation of the two event keys a path list hangs under.
 */
const EVENT_LEAD = '  ';
/**
 The indentation of a `paths:` key itself.
 */
const PATHS_LEAD = '    paths:';

/**
 One event key a workflow's `paths:` list hangs under.
 */
type EventKey = 'push' | 'pull_request';

/**
 Every path one workflow watches for one event, read out of the workflow's own text.

 @param options - the workflow's text and the event whose list is read

 @returns each path, in the order the workflow lists them, and nothing when the trigger names no list

 @example
 ```ts
 pathsOf({ text, event: 'push' }); // ['package/logger/core/', 'doc/decision/logger-fuzzing.md']
 ```
 */
function pathsOf({
  text,
  event,
}: {
  readonly text: string;
  readonly event: EventKey;
},): readonly string[] {
  /**
   The workflow's lines, which a YAML list is written in.
   */
  const lines = text.split('\n',);
  /**
   Where the event's own key stands, or a negative number when the workflow does not name it.
   */
  const eventAt = lines.findIndex(function namesEvent(line: string,): boolean {
    return line.startsWith(`${EVENT_LEAD}${event}:`,);
  },);
  if ((eventAt === (-1))) return [];
  /**
   Where the list under that event stands, or nothing when the trigger names none.
   */
  const pathsAt = listAfter({
    lines,
    eventAt,
  },);
  if (!pathsAt.present) return [];
  /**
   Each path the list holds, with the quotes the workflow writes around it removed.
   */
  const paths: string[] = [];
  for (const line of lines.slice(pathsAt.value + 1,)) {
    if (!line.startsWith(PATH_ITEM_LEAD,)) break;
    paths.push(line.slice(PATH_ITEM_LEAD.length,)
      .trim()
      .replaceAll('\'', '',)
      .replaceAll('"', '',),);
  }
  return paths;
}

/**
 Where a `paths:` list stands after one event key, or nothing when the trigger names none.

 @param lines - the workflow's lines

 @param eventAt - where the event's own key stands

 @returns the list's line number

 @example
 ```ts
 listAfter({ lines, eventAt: 1 }); // { present: true, value: 4 }
 ```
 */
function listAfter({
  lines,
  eventAt,
}: {
  readonly lines: readonly string[];
  readonly eventAt: number;
},): Absence<number> {
  for (let at = eventAt + 1; at < lines.length; at += 1) {
    /**
     The line being read, which ends the trigger's block when it names another key at the same depth.
     */
    const line = lines[at] ?? '';
    /**
     Whether this line names another key at the same depth, which ends the trigger's block.
     */
    const namesAnotherKey = line.startsWith(EVENT_LEAD,) && (!(line.startsWith(`${EVENT_LEAD} `,)));
    if (namesAnotherKey) return NOTHING_FOUND;
    if (line.startsWith(PATHS_LEAD,)) return present(at,);
  }
  return NOTHING_FOUND;
}

//endregion Reading a workflow's own path list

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
          name: `selects ${workflow.file === 'readonly-semantic-bridge.yml' ? 'each operating system\'s check' : 'its check'} path by path, and watches every push exactly when the plan says so`,
          fn: async () => {
            /**
             The workflow's own text, which every path below is read out of.
             */
            const text = readFileSync(join(REPOSITORY_ROOT, WORKFLOW_FOLDER, workflow.file,), 'utf8',);
            /**
             The push list, and the pull-request list, which a workflow either shares or leaves out.
             */
            const pushPaths = pathsOf({ text, event: 'push', },);
            if (workflow.watchesEveryPush) {
              expect(pushPaths,).toStrictEqual([],);
            }
            else {
              expect(pushPaths.length,).toBeGreaterThan(0,);
            }
            /**
             Every entry the pull-request trigger watches, which a workflow either shares with the push trigger or leaves
             out.
             */
            const requestPaths = pathsOf({ text, event: 'pull_request', },);
            for (const watched of [...pushPaths, ...requestPaths,]) {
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
    describe({
      name: pathsOf.name,
      children: [
        it({
          name: 'reads the list of one event and answers nothing for a trigger that names none',
          fn: async () => {
            expect(pathsOf({
              text: [
                'on:',
                '  push:',
                "    branches: ['main']",
                '    paths:',
                "    - 'package/logger/core/**'",
                "    - '.github/workflows/logger-fuzz.yml'",
                '  pull_request:',
                "    branches: ['main']",
              ].join('\n',),
              event: 'push',
            },),).toStrictEqual([
              'package/logger/core/**',
              '.github/workflows/logger-fuzz.yml',
            ],);
            expect(pathsOf({
              text: ['on:', '  push:', "    branches: ['main']",].join('\n',),
              event: 'push',
            },),).toStrictEqual([],);
          },
        },),
      ],
    },),
  ],
},);
