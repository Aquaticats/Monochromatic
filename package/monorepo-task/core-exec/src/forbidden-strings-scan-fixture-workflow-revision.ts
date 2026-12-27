/**
 The workflow revision helper the forbidden-strings scan fixture reads its baseline agreement from.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  WORKFLOW_FILE_PATH,
  type WorkflowRevision,
} from './forbidden-strings-scan-fixture-repository.ts';

/**
 The repository root, which the fixture reads the real workflow file from.
 */
const REPOSITORY_ROOT: string = join(
  import.meta.dirname,
  '../../../..',
);

/**
 A workflow revision from before the scope marker, which no run may stand as a baseline for.
 */
const MARKER_FREE_WORKFLOW: string = [
  'name: forbidden-strings',
  '# Pre-marker revision: push runs here scan only their own push range.',
  '',
].join('\n',);

/**
 Reads the workflow's two revisions: the repository's real file, and a stand-in from before the marker.

 @returns Both revisions

 @example
 ```ts
 const revision = await workflowRevision();
 ```
 */
export async function workflowRevision(): Promise<WorkflowRevision> {
  return {
    marked: await readFile(
      join(
        REPOSITORY_ROOT,
        WORKFLOW_FILE_PATH,
      ),
      'utf8',
    ),
    markerFree: MARKER_FREE_WORKFLOW,
  };
}
