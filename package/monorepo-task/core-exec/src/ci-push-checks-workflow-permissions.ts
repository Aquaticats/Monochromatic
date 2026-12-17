/**
 The workflow-permission check of the push-checks lint step: only `.github/workflows/npm-release.yml` may ask for write
 access to pull requests.

 The owner's decision of 2026-12-16 (`doc/decision/npm-publishing.md`, "The version pull request opens by itself, and
 publishing stays by hand") turns on the repository setting that lets a workflow open a pull request and keeps a guard on
 the permission it needs. Every workflow other than `.github/workflows/npm-release.yml` fails the check when its
 top-level or a job's `permissions` asks for `pull-requests: write` or `write-all`, or when its job declares no
 permissions and so inherits the repository default, which grants write access to pull requests.

 The YAML read lives in `ci-push-checks-workflow-permissions-parse.ts`, which uses the workspace's `yaml` library to
 resolve anchors and aliases and rejects merge keys GitHub Actions does not support; this module judges what it reads and
 prints the lines the lint step reports.

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  type PermissionsSpec,
  type WorkflowJob,
  workflowPermissionsOf,
} from './ci-push-checks-workflow-permissions-parse.ts';

export type {
  PermissionsSpec,
  WorkflowJob,
} from './ci-push-checks-workflow-permissions-parse.ts';

//region What the check allows and names

/**
 The one workflow the decision allows to ask for write access to pull requests.
 */
export const ALLOWED_PULL_REQUEST_WRITE_WORKFLOW = '.github/workflows/npm-release.yml';

/**
 The decision record every failure names.
 */
export const WORKFLOW_PERMISSIONS_DECISION = 'doc/decision/npm-publishing.md';

/**
 The folder GitHub reads workflows from.
 */
const WORKFLOWS_FOLDER = '.github/workflows/';

/**
 The two file extensions GitHub reads a workflow from.
 */
const WORKFLOW_EXTENSIONS: readonly string[] = [
  '.yml',
  '.yaml',
];

/**
 The permission key the decision reserves to one workflow.
 */
const PULL_REQUESTS_PERMISSION = 'pull-requests';

/**
 The value of that permission that the check forbids elsewhere.
 */
const WRITE_ACCESS = 'write';

//endregion What the check allows and names

//region Judging one workflow

/**
 One workflow file's permission failure: the workflow path, the job it applies to, and the reasons the job may ask for or
 inherit write access to pull requests.
 */
export type WorkflowPermissionViolation = {
  /**
   The workflow's repository-relative path.
   */
  readonly path: string;
  /**
   The job id the reason applies to.
   */
  readonly job: string;
  /**
   One sentence per cause, each naming the permission it concerns.
   */
  readonly reasons: readonly string[];
};

/**
 The reasons one permission value grants or may grant write access to pull requests.

 @param spec - the permission value

 @param source - which declaration it was, for the sentence

 @returns one sentence per reason

 @example
 ```ts
 permissionReasonsOf({ spec: { kind: 'write-all' }, source: 'the workflow top-level permissions' });
 ```
 */
function permissionReasonsOf({
  spec,
  source,
}: {
  readonly spec: PermissionsSpec;
  readonly source: string;
},): readonly string[] {
  if (spec.kind === 'write-all')
    return [`${source} are write-all, which grants ${PULL_REQUESTS_PERMISSION}: ${WRITE_ACCESS}`,];
  if (spec.kind === 'mapping') {
    /**
     The access the mapping gives the pull-requests scope, when it names one.
     */
    const access = spec.entries
      .get(PULL_REQUESTS_PERMISSION,);
    if (access === WRITE_ACCESS)
      return [`${source} grant ${PULL_REQUESTS_PERMISSION}: ${WRITE_ACCESS}`,];
    return [];
  }
  if (spec.kind === 'unreadable')
    return [`${source} could not be read as a permission value: ${spec.text}`,];
  return [];
}

/**
 Whether a path is one of the workflows under `.github/workflows/`.

 @param path - a repository-relative path

 @returns whether the path names a `.yml` or `.yaml` file directly in `.github/workflows/`

 @example
 ```ts
 isWorkflowPermissionsPath({ path: '.github/workflows/ci.yml' }); // true
 ```
 */
export function isWorkflowPermissionsPath({ path, }: { readonly path: string; },): boolean {
  if (!path.startsWith(WORKFLOWS_FOLDER,)) return false;
  /**
   The file name after the workflow folder.
   */
  const rest = path.slice(WORKFLOWS_FOLDER.length,);
  if (rest.includes('/',)) return false;
  return WORKFLOW_EXTENSIONS.some(function hasExtension(extension: string,): boolean {
    return rest.endsWith(extension,);
  },);
}

/**
 Every permission violation one workflow text holds.

 @param path - the workflow's repository-relative path

 @param text - the workflow file's whole text

 @returns one violation per job that asks for, or may inherit, write access to pull requests

 @example
 ```ts
 workflowPermissionViolationsOf({ path: '.github/workflows/ci.yml', text });
 ```
 */
export function workflowPermissionViolationsOf({
  path,
  text,
}: {
  readonly path: string;
  readonly text: string;
},): readonly WorkflowPermissionViolation[] {
  if (path === ALLOWED_PULL_REQUEST_WRITE_WORKFLOW) return [];
  /**
   The permissions the workflow declares.
   */
  const permissions = workflowPermissionsOf({ text, },);
  if (permissions.unreadable !== undefined) return [{
    path,
    job: '(workflow)',
    reasons: [permissions.unreadable,],
  },];
  return permissions.jobs
    .flatMap(function violationsOfJob(job: WorkflowJob,): readonly WorkflowPermissionViolation[] {
    /**
     The reasons this job may ask for or inherit write access to pull requests.
     */
      const reasons: string[] = [];
      if (job.permissions !== undefined)
        reasons.push(...permissionReasonsOf({
          spec: job.permissions,
          source: 'its own permissions',
        },),);
      if (permissions.topLevel !== undefined)
        reasons.push(...permissionReasonsOf({
          spec: permissions.topLevel,
          source: 'the workflow top-level permissions',
        },),);
      if ((job.permissions === undefined) && (permissions.topLevel === undefined))
        reasons.push(`it and the workflow declare no permissions, so the repository default grants ${PULL_REQUESTS_PERMISSION}: ${WRITE_ACCESS}`,);
      if (reasons.length === 0) return [];
      return [{
        path,
        job: job.id,
        reasons,
      },];
    },);
}

/**
 The `::error::` line one violation prints, naming the file, the job and the decision.

 @param violation - the violation to name

 @returns the line

 @example
 ```ts
 workflowPermissionViolationLineOf({ violation });
 ```
 */
export function workflowPermissionViolationLineOf({
  violation,
}: {
  readonly violation: WorkflowPermissionViolation;
},): string {
  /**
   The reasons joined into one sentence.
   */
  const reasons = violation.reasons
    .join('; ',);
  return `::error::${violation.path}: job ${violation.job} ${reasons}; ${WORKFLOW_PERMISSIONS_DECISION} allows ${PULL_REQUESTS_PERMISSION}: ${WRITE_ACCESS} only in ${ALLOWED_PULL_REQUEST_WRITE_WORKFLOW} and forbids it in every other workflow`;
}

/**
 The lines every violation of one workflow prints.

 @param violations - the violations to print

 @returns one line per violation

 @example
 ```ts
 workflowPermissionViolationLinesOf({ violations });
 ```
 */
export function workflowPermissionViolationLinesOf({
  violations,
}: {
  readonly violations: readonly WorkflowPermissionViolation[];
},): readonly string[] {
  return violations.map(function lineOf(violation: WorkflowPermissionViolation,): string {
    return workflowPermissionViolationLineOf({ violation, },);
  },);
}

//endregion Judging one workflow

//region Running the check

/**
 What lists the workflow files under `.github/workflows/`.

 Injection is how a case drives the check without a checkout.
 */
export type WorkflowFileLister = (request: {
  readonly cwd: string;
}) => Promise<readonly string[]>;

/**
 What reads one workflow file's text.

 Injection is how a case drives the check without a checkout.
 */
export type WorkflowFileReader = (request: {
  readonly cwd: string;
  readonly path: string;
}) => Promise<string>;

/**
 What reads one workflow file's text.

 Injection is how a case drives the check without a checkout.
 */
export type WorkflowTextReader = (request: {
  readonly cwd: string;
  readonly path: string;
}) => Promise<string>;

/**
 Reads one workflow file from the checkout, relative to its root.

 @param cwd - the checkout root

 @param path - the workflow's repository-relative path

 @returns the file's text

 @example
 ```ts
 await readWorkflowTextOf({ cwd: process.cwd(), path: '.github/workflows/ci.yml' });
 ```
 */
export async function readWorkflowTextOf({
  cwd,
  path,
}: {
  readonly cwd: string;
  readonly path: string;
},): Promise<string> {
  return await readFile(
    join(
      cwd,
      path,
    ),
    'utf8',
  );
}

/**
 The `::error::` lines the workflow-permission check prints for the given workflow files.

 @param paths - the workflow files to read and check

 @param cwd - the checkout root

 @param readWorkflow - what reads one workflow file's text

 @returns one line per violation or unreadable file

 @example
 ```ts
 const lines = await workflowPermissionLinesOf({ paths, cwd, readWorkflow: readWorkflowTextOf });
 ```
 */
export async function workflowPermissionLinesOf({
  paths,
  cwd,
  readWorkflow,
}: {
  readonly paths: readonly string[];
  readonly cwd: string;
  readonly readWorkflow: WorkflowTextReader;
},): Promise<readonly string[]> {
  /**
   The lines each workflow printed, one array per workflow.
   */
  const perWorkflow = await Promise.all(paths.map(async function linesOfPath(path: string,): Promise<readonly string[]> {
    try {
      /**
       The workflow file's text.
       */
      const text = await readWorkflow({
        cwd,
        path,
      },);
      /**
       The violations this file holds.
       */
      const violations = workflowPermissionViolationsOf({
        path,
        text,
      },);
      return workflowPermissionViolationLinesOf({ violations, },);
    }
    catch (error) {
      return [`::error::${path}: could not be read to check pull-request write access: ${String(error,)}; ${WORKFLOW_PERMISSIONS_DECISION} guards that permission`,];
    }
  },),);
  return perWorkflow.flat();
}

/**
 Checks every workflow file of a checkout and prints one line per violation.

 @param cwd - the checkout root

 @param listWorkflows - what lists the workflow paths

 @param readWorkflow - what reads one workflow file's text

 @param print - prints a progress line

 @param printError - prints a violation line

 @returns 0 when no workflow asks for or inherits pull-request write access, and 1 otherwise

 @example
 ```ts
 const status = await checkWorkflowPermissions({ cwd, listWorkflows, readWorkflow, print, printError });
 ```
 */
export async function checkWorkflowPermissions({
  cwd,
  listWorkflows,
  readWorkflow,
  print,
  printError,
}: {
  readonly cwd: string;
  readonly listWorkflows: WorkflowFileLister;
  readonly readWorkflow: WorkflowFileReader;
  readonly print: (line: string,) => void;
  readonly printError: (line: string,) => void;
},): Promise<number> {
  /**
   The workflow paths this checkout holds.
   */
  const paths = await listWorkflows({ cwd, },);
  /**
   Every violation line, in workflow order.
   */
  const lines = await workflowPermissionLinesOf({
    paths,
    cwd,
    readWorkflow,
  },);
  for (const line of lines) printError(line,);
  print(`Checked ${String(paths.length,)} workflow file(s) for pull-request write access`,);
  return lines.length === 0 ? 0 : 1;
}

//endregion Running the check
