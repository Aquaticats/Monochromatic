/**
 The files one forbidden-strings CI scan leaves under the runner's temporary folder, and where each one lives.

 The five shell steps this program replaced handed their work to each other through exactly these paths. Keeping the same
 names keeps a run's log and the runner's temporary folder showing what a person debugging a scan looked for before, and it
 keeps the failure shape: a step whose earlier step failed still reads the file it expected, so it fails rather than
 silently scanning nothing.

 @module
 */

import { join, } from 'node:path';

/**
 Name of the deny-list the scan reads, which the scan deletes once it has read it.

 A runner's temporary folder is thrown away with the job, but the file holds the repository secret's bytes, so it lives no
 longer than the scan that reads it.
 */
export const RULES_FILE_NAME = 'forbidden-strings.rules.txt';

/**
 Name of the file holding what the changed entries were compared against, such as `<validated>..<head>`.
 */
export const COMPARISON_FILE_NAME = 'forbidden-strings.comparison';

/**
 Name of the file holding the raw changed-entry records, path bytes included, as `git diff --raw -z` printed them.
 */
export const CHANGED_RAW_FILE_NAME = 'forbidden-strings.changed-raw';

/**
 Name of the marker file whose existence says the run has no validated baseline and scans the whole tree.
 */
export const WHOLE_TREE_MARKER_NAME = 'forbidden-strings.whole-tree';

/**
 Name of the file holding the changed links and gitlinks, and the whole tree's index entries, for the last step.
 */
export const LINK_AND_GITLINK_RAW_FILE_NAME = 'forbidden-strings.link-and-gitlink-raw';

/**
 Name of the folder holding one file of stored target text per link, and the empty file a gitlink is scanned with.
 */
export const LINK_TARGET_TEXT_FOLDER_NAME = 'forbidden-strings.link-target-text';

/**
 Every path under the runner's temporary folder that one scan reads or writes.
 */
export type ScanStateFiles = {
  /**
   The runner's temporary folder itself.
   */
  readonly runnerTemp: string;
  /**
   The deny-list the scan reads and then deletes.
   */
  readonly rules: string;
  /**
   What the changed entries were compared against.
   */
  readonly comparison: string;
  /**
   The raw changed-entry records.
   */
  readonly changedRaw: string;
  /**
   The marker whose existence says this run scans the whole tree.
   */
  readonly wholeTreeMarker: string;
  /**
   The changed links and gitlinks the last step scans.
   */
  readonly linkAndGitlinkRaw: string;
  /**
   The folder of materialized link target texts.
   */
  readonly linkTargetTextFolder: string;
};

/**
 Names the files one scan reads and writes under the runner's temporary folder.

 @param runnerTemp - The folder the runner gives the job

 @returns Every path of the scan, under that folder

 @example
 ```ts
 const files = scanStateFiles({ runnerTemp: '/home/runner/work/_temp', });
 ```
 */
export function scanStateFiles({ runnerTemp, }: { readonly runnerTemp: string; },): ScanStateFiles {
  return {
    runnerTemp,
    rules: join(
      runnerTemp,
      RULES_FILE_NAME,
    ),
    comparison: join(
      runnerTemp,
      COMPARISON_FILE_NAME,
    ),
    changedRaw: join(
      runnerTemp,
      CHANGED_RAW_FILE_NAME,
    ),
    wholeTreeMarker: join(
      runnerTemp,
      WHOLE_TREE_MARKER_NAME,
    ),
    linkAndGitlinkRaw: join(
      runnerTemp,
      LINK_AND_GITLINK_RAW_FILE_NAME,
    ),
    linkTargetTextFolder: join(
      runnerTemp,
      LINK_TARGET_TEXT_FOLDER_NAME,
    ),
  };
}
