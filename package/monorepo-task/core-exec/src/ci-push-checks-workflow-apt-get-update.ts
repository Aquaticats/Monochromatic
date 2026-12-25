/**
 The apt-get update check of the push-checks lint step: no workflow and no composite action writes `apt-get update`
 itself.

 The Ubuntu runner images carry the package lists of other vendors, and `packages.microsoft.com` answered 403 at
 `apt-get update` from 2026-12-12 to 2026-12-16, which failed jobs that install nothing from it. The step program
 `apt-get-update-for-ubuntu-package-lists.ts` asks only Ubuntu's own lists, so it stands wherever a step would write the
 command.

 A file is read line by line and not as YAML: a line counts when it is no comment and holds the word `update` beside
 `apt-get`. A command split over two lines is not seen.

 @module
 */

import { APT_GET_UPDATE_FOR_UBUNTU_PACKAGE_LISTS_COMMAND, } from './apt-get-update-arguments-for-ubuntu-package-lists.ts';
import type { WorkflowTextReader, } from './ci-push-checks-workflow-permissions.ts';

/**
 The record every failure names.
 */
export const WORKFLOW_APT_GET_UPDATE_RECORD = 'doc/audit/tests-red-now-and-then-on-github-2026-12-25.md';

/**
 Folders whose YAML files hold what a job runs.
 */
const FOLDERS_OF_JOBS = [
  '.github/workflows/',
  '.github/actions/',
] as const;

/**
 Whether a file is a workflow or a composite action.

 @param path - repository-relative path

 @returns whether the check reads it

 @example
 ```ts
 isWorkflowAptUpdatePath({ path: '.github/workflows/ci.yml' }); // true
 ```
 */
export function isWorkflowAptUpdatePath({ path, }: { readonly path: string; },): boolean {
  return (path.endsWith('.yml',) || path.endsWith('.yaml',))
    && FOLDERS_OF_JOBS.some(function holds(folder: string,): boolean {
      return path.startsWith(folder,);
    },);
}

/**
 The lines of a workflow or action that write `apt-get update`.

 @param text - the file's text

 @returns each such line, without the space around it

 @example
 ```ts
 plainAptGetUpdatesIn('      - run: sudo apt-get update'); // ['- run: sudo apt-get update']
 ```
 */
export function plainAptGetUpdatesIn(text: string,): readonly string[] {
  return text.split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .filter(function writesTheCommand(line: string,): boolean {
      /**
       The words of the line.
       */
      const words = line.split(' ',);
      /**
       Whether the line names apt-get at all.
       */
      const hasAptGet = words.includes('apt-get',);
      /**
       Whether the line names update at all.
       */
      const hasUpdate = words.includes('update',);
      return (!line.startsWith('#',))
        && hasAptGet
        && hasUpdate;
    },);
}

/**
 The `::error::` lines the check prints for the given workflow and action files.

 @param paths - the workflow and action files to read and check

 @param cwd - the checkout root

 @param readWorkflow - what reads one file's text

 @returns one line per command found or file that could not be read

 @example
 ```ts
 const lines = await workflowAptUpdateLinesOf({ paths, cwd, readWorkflow: readWorkflowTextOf });
 ```
 */
export async function workflowAptUpdateLinesOf({
  paths,
  cwd,
  readWorkflow,
}: {
  readonly paths: readonly string[];
  readonly cwd: string;
  readonly readWorkflow: WorkflowTextReader;
},): Promise<readonly string[]> {
  /**
   The lines each file printed, one array per file.
   */
  const perFile = await Promise.all(paths.map(async function linesOfPath(path: string,): Promise<readonly string[]> {
    try {
      /**
       The workflow or action file's text.
       */
      const text = await readWorkflow({
        cwd,
        path,
      },);
      return plainAptGetUpdatesIn(text,)
        .map(function errorLine(line: string,): string {
          return `::error::${path}: "${line}" asks the package lists of other vendors too, and fails when one of them does not answer (${WORKFLOW_APT_GET_UPDATE_RECORD}); write ${APT_GET_UPDATE_FOR_UBUNTU_PACKAGE_LISTS_COMMAND} instead`;
        },);
    }
    catch (error) {
      return [`::error::${path}: could not be read to look for apt-get update: ${String(error,)}`,];
    }
  },),);
  return perFile.flat();
}
