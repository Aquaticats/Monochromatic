/**
 Removing a throwaway `.mcp.json` at a session start, and never one that Git tracks.

 The file names a project's MCP servers. Until 2026-12-24 every session start removed it, also where a project keeps it in
 version control on purpose. The owner's decision of that day: "Delete only if untracked".

 @module
 */

import { execFile, } from 'node:child_process';
import {
  lstat,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { promisify, } from 'node:util';

import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

/**
 The file that names a project's MCP servers.
 */
export const MCP_JSON = '.mcp.json';

/**
 How long Git may take to answer before the file is kept: a session waits for this hook.
 */
const GIT_ANSWER_TIMEOUT_MS = 5_000;

/**
 What Git says about a file: whether it tracks it, or why it could not say, as in a folder that is no checkout.
 */
export type GitTracking =
  | { readonly tracking: 'tracked' | 'untracked'; }
    | {
      readonly tracking: 'unknown';
    /**
     What kept Git from answering.
     */
      readonly problem: string;
    };

/**
 Asks whether Git tracks a file of a folder. A test scripts its own.
 */
export type GitTrackingReader = (request: {
  readonly folder: string;
  readonly file: string;
}) => Promise<GitTracking>;

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 The generic `promisify(execFile)` form trips `strict-void-return`;
 see `doc/troubleshooting/oxlint-promisify-void-return.md`.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Asks Git whether it tracks a file.

 @param folder - folder the file stands in

 @param file - name of the file

 @returns Git's answer, or `unknown` and the reason when Git is missing, fails or takes too long

 @example
 ```ts
 await readGitTracking({ folder: '/repo', file: '.mcp.json', }); // { tracking: 'tracked' }
 ```
 */
export async function readGitTracking({
  folder,
  file,
}: {
  readonly folder: string;
  readonly file: string;
},): Promise<GitTracking> {
  try {
    /**
     The file's own name when Git tracks it, and nothing when it does not.
     */
    const { stdout, } = await promisifyExecFile(execFile,)(
      'git',
      [
        '-C',
        folder,
        'ls-files',
        '--',
        file,
      ],
      {
        timeout: GIT_ANSWER_TIMEOUT_MS,
        windowsHide: true,
      },
    );
    return { tracking: stdout.trim() === '' ? 'untracked' : 'tracked', };
  }
  catch (error) {
    // A folder that is no checkout and a machine without Git both end here, and neither says the file may go.
    return {
      tracking: 'unknown',
      problem: String(error,),
    };
  }
}

/**
 Whether a path holds something.

 @param path - absolute path

 @returns whether it does

 @throws the reading error when the path could not be looked at for another reason than its absence

 @example
 ```ts
 await isThere('/repo/.mcp.json',);
 ```
 */
async function isThere(path: string,): Promise<boolean> {
  try {
    await lstat(path,);
    return true;
  }
  catch (error) {
    if (hasErrorCode({
      error,
      code: 'ENOENT',
    },))
      return false;
    throw error;
  }
}

/**
 Removes the `.mcp.json` of a workspace when Git says that it does not track it.

 @param workspaceRoot - folder the session works in

 @param readTracking - asks Git; a test scripts its own

 @example
 ```ts
 await removeUntrackedMcpJson({ workspaceRoot: '/repo', });
 ```
 */
export async function removeUntrackedMcpJson({
  workspaceRoot,
  readTracking = readGitTracking,
}: {
  readonly workspaceRoot: string;
  readonly readTracking?: GitTrackingReader;
},): Promise<void> {
  /**
   Where the file stands, when there is one.
   */
  const path = join(
    workspaceRoot,
    MCP_JSON,
  );
  // Git is started only when there is a file to ask about, which most session starts have not.
  if (!(await isThere(path,)))
    return;
  /**
   What Git says about it.
   */
  const { tracking, } = await readTracking({
    folder: workspaceRoot,
    file: MCP_JSON,
  },);
  if (tracking !== 'untracked')
    return;
  await rm(
    path,
    { force: true, },
  );
}
