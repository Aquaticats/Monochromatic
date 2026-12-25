/**
 Finding a plain `apt-get update` in the run steps of one workflow or composite action text.

 The Ubuntu runner images carry package-list files of other vendors in `/etc/apt/sources.list.d`. `packages.microsoft.com`
 answered 403 at `apt-get update` from 2026-12-12 to 2026-12-16 and failed jobs that installed nothing from it
 (`doc/audit/tests-red-now-and-then-on-github-2026-12-25.md`). A run step therefore writes
 `node package/monorepo-task/core-exec/src/apt-get-update-for-ubuntu-package-lists.ts` in place of a plain
 `sudo apt-get update`, or passes both `--option Dir::Etc::sourcelist=/etc/apt/sources.list.d/ubuntu.sources` and
 `--option Dir::Etc::sourceparts=-`. The program and those options live in
 `apt-get-update-arguments-for-ubuntu-package-lists.ts`, so the words have one source.

 The YAML read is in `ci-push-checks-workflow-apt-get-update-parse-yaml.ts`; the line scan is in
 `ci-push-checks-workflow-apt-get-update-shell-line.ts`.

 @module
 */

import {
  runScriptsOfWorkflowText,
} from './ci-push-checks-workflow-apt-get-update-parse-yaml.ts';
import {
  isPlainAptGetUpdateLine,
} from './ci-push-checks-workflow-apt-get-update-shell-line.ts';

//region The names the check uses

/**
 The folder GitHub reads workflows from.
 */
const WORKFLOWS_FOLDER = '.github/workflows/';

/**
 The folder GitHub reads composite actions from.
 */
const ACTIONS_FOLDER = '.github/actions/';

/**
 The two file extensions GitHub reads a workflow or action from.
 */
const YAML_EXTENSIONS: readonly string[] = [
  '.yml',
  '.yaml',
];

/**
 The action file names under `.github/actions/`.
 */
const ACTION_FILE_NAMES: ReadonlySet<string> = new Set([
  'action.yml',
  'action.yaml',
],);

//endregion The names the check uses

//region Judging one workflow or action

/**
 One plain `apt-get update` one run step holds, or why the file could not be read.
 */
export type WorkflowAptUpdateViolation =
  | {
    /**
     The workflow's or action's repository-relative path.
     */
    readonly path: string;
    /**
     The offending run-step line, without surrounding whitespace.
     */
    readonly line: string;
  }
    | {
      /**
       The workflow's or action's repository-relative path.
       */
      readonly path: string;
      /**
       Why the file could not be read as YAML.
       */
      readonly unreadable: string;
    };

/**
 Whether a path is a workflow or composite action GitHub reads.

 @param path - a repository-relative path

 @returns whether the path names a workflow directly in `.github/workflows/` or an action file under
   `.github/actions/`

 @example
 ```ts
 isWorkflowAptUpdatePath({ path: '.github/workflows/ci.yml' }); // true
 isWorkflowAptUpdatePath({ path: '.github/actions/pants-setup/action.yml' }); // true
 ```
 */
export function isWorkflowAptUpdatePath({ path, }: { readonly path: string; },): boolean {
  if (path.startsWith(WORKFLOWS_FOLDER,)) {
    /**
     The file name after the workflows folder.
     */
    const rest = path.slice(WORKFLOWS_FOLDER.length,);
    if (rest.includes('/',)) return false;
    return YAML_EXTENSIONS.some(function hasExtension(extension: string,): boolean {
      return rest.endsWith(extension,);
    },);
  }
  if (!path.startsWith(ACTIONS_FOLDER,)) return false;
  /**
   The path after the actions folder.
   */
  const rest = path.slice(ACTIONS_FOLDER.length,);
  /**
   Position of the slash before the action file name.
   */
  const slash = rest.lastIndexOf('/',);
  if (slash === (-1)) return false;
  /**
   The action file name.
   */
  const fileName = rest.slice(slash + 1,);
  return ACTION_FILE_NAMES.has(fileName,);
}

/**
 Every plain `apt-get update` one workflow or action text holds.

 @param path - the workflow's or action's repository-relative path

 @param text - the workflow's or action's whole text

 @returns one violation per offending run-step line, or one reason the text could not be read

 @example
 ```ts
 workflowAptUpdateViolationsOf({ path: '.github/workflows/ci.yml', text });
 ```
 */
export function workflowAptUpdateViolationsOf({
  path,
  text,
}: {
  readonly path: string;
  readonly text: string;
},): readonly WorkflowAptUpdateViolation[] {
  /**
   The run scripts the file declares, or why reading failed.
   */
  const read = runScriptsOfWorkflowText({ text, },);
  if (!read.readable) return [{
    path,
    unreadable: read.reason,
  },];
  /**
   Every offending run-step line found so far.
   */
  const violations: WorkflowAptUpdateViolation[] = [];
  for (const script of read.scripts) {
    for (const line of script.split('\n',)) {
      /**
       The line without surrounding whitespace.
       */
      const trimmed = line.trim();
      if (!isPlainAptGetUpdateLine(trimmed,)) continue;
      violations.push({
        path,
        line: trimmed,
      },);
    }
  }
  return violations;
}

//endregion Judging one workflow or action
