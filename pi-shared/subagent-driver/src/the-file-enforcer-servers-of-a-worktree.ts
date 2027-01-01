/**
 Finds the per-worktree file-enforcer servers of one worktree by their PIDs in `/proc` and waits, bounded, for those PIDs to end
 before the checks worktree they hold is removed.

 @module
 */

import {
  access,
  readdir,
  readFile,
  realpath,
} from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';
import { errorCodeOf, } from './error-code-of.ts';
import { isDigitsOnly, } from './text-of-an-option.ts';

/**
 The process folder this machine keeps its process records in.
 */
const PROCESS_FOLDER = '/proc';

/**
 How often a PID still present is looked at again.
 */
const PID_POLL_MILLISECONDS = 50;

/**
 The bound on waiting for the servers to exit. The server's idle time defaults to 120 seconds (`package/file-enforcer/cli/README.md`,
 "The server"; `DEFAULT_IDLE_SECONDS` in `package/file-enforcer/cli/src/commands.rs`), and the landing sets
 `FILE_ENFORCER_IDLE_SECONDS=1` for every check and the root `//:check.files` target forwards it through `extra_env_vars` in
 `BUILD`. The server polls its idle state every few milliseconds (`package/file-enforcer/core-rust/src/server.rs`), so this bound
 leaves a loaded machine time to schedule and reap it after its one-second idle time.
 */
const SERVER_EXIT_WAIT_MILLISECONDS = 30_000;

/**
 The codes a process's record answers when the process ended or cannot be read, which is no server to wait for here.
 */
const UNREADABLE_PROCESS_CODES: ReadonlySet<string> = new Set<string>([
  'EACCES',
  'EINVAL',
  'ENOENT',
  'ENOTDIR',
  'EPERM',
  'ESRCH',
],);

/**
 A file-enforcer server of the checks worktree was still running when the wait gave up.
 */
export class FileEnforcerServerStillRunningError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'FileEnforcerServerStillRunningError';
}

/**
 Reads one process's command-line words.

 @param pid - the process-folder entry

 @param processFolder - the process folder

 @returns its words, or nothing when the process ended or cannot be read

 @example
 ```ts
 const words = await commandLineOf({ pid: '486667', processFolder: '/proc', });
 ```
 */
async function commandLineOf({
  pid,
  processFolder,
}: {
  readonly pid: string;
  readonly processFolder: string;
},): Promise<{ readonly words?: readonly string[] }> {
  try {
    /**
     The command line, whose words the kernel separated with null bytes.
     */
    const text = await readFile(
      join(
        processFolder,
        pid,
        'cmdline',
      ),
      'utf8',
    );
    return { words: text.split('\0',)
      .filter(function nonempty(word,) {
        return word !== '';
      },), };
  }
  catch (error) {
    if (UNREADABLE_PROCESS_CODES.has(errorCodeOf(error,),)) {
      return {};
    }
    throw error;
  }
}

/**
 Says whether a command line is a file-enforcer server serving one worktree root.

 @param words - the command-line words
 
 @param roots - the worktree root's written and canonical spellings

 @returns whether it is that worktree's server

 @example
 ```ts
 const server = isServerCommandLine({ words: ['/bin/file-enforcer', 'serve', '--root', '/repo/worktree',], roots: new Set(['/repo/worktree',]), });
 ```
 */
function isServerCommandLine({
  words,
  roots,
}: {
  readonly words: readonly string[];
  readonly roots: ReadonlySet<string>;
},): boolean {
  for (let at = 0; at < words.length; at += 1) {
    if (basename(words[at] ?? '',) !== 'file-enforcer') {
      continue;
    }
    /**
     The index of the word after the program.
     */
    const afterProgram = at + 1;
    if ((words[afterProgram] === 'serve') && (words[afterProgram + 1] === '--root')
      && roots.has(words[afterProgram + 2] ?? '')) {
      return true;
    }
  }
  return false;
}

/**
 Lists the PIDs of the file-enforcer servers of one worktree.

 @param worktree - the worktree root
 
 @param processFolder - the process folder, `/proc` by default

 @returns the server PIDs found

 @example
 ```ts
 const pids = await fileEnforcerServerPidsOf({ worktree: '/repo/.claude/worktrees/landing-checks-a', });
 ```
 */
export async function fileEnforcerServerPidsOf({
  worktree,
  processFolder = PROCESS_FOLDER,
}: {
  readonly worktree: string;
  readonly processFolder?: string;
},): Promise<readonly number[]> {
  /**
   The spellings of the worktree root a server's arguments may carry.
   */
  const roots = new Set<string>([worktree,]);
  try {
    roots.add(await realpath(worktree,),);
  }
  catch (error) {
    if (!UNREADABLE_PROCESS_CODES.has(errorCodeOf(error,),)) {
      throw error;
    }
  }
  /**
   The process-folder entries naming processes.
   */
  const entries = (await readdir(processFolder,)).filter(function isProcessEntry(entry,) {
    return isDigitsOnly(entry,);
  },);
  /**
   Each process's answer whether it is this worktree's server.
   */
  const found = await Promise.all(entries.map(async function serverPidOf(entry,) {
    /**
     That process's command-line words, when readable.
     */
    const { words, } = await commandLineOf({
      pid: entry,
      processFolder,
    },);
    return ((words !== undefined) && isServerCommandLine({
      words,
      roots,
    },)) ? Number(entry,) : undefined;
  },));
  return found.filter(function isAPid(pid,): pid is number {
    return pid !== undefined;
  },);
}

/**
 Says whether one PID is still present in the process folder.

 @param pid - the process number
 
 @param processFolder - the process folder

 @returns whether the process folder still holds that PID

 @example
 ```ts
 const alive = await pidIsThere({ pid: 486667, processFolder: '/proc', });
 ```
 */
async function pidIsThere({
  pid,
  processFolder,
}: {
  readonly pid: number;
  readonly processFolder: string;
},): Promise<boolean> {
  try {
    await access(join(
      processFolder,
      String(pid,),
    ),);
    return true;
  }
  catch (error) {
    if (UNREADABLE_PROCESS_CODES.has(errorCodeOf(error,),)) {
      return false;
    }
    throw error;
  }
}

/**
 Waits, bounded, until one PID is gone from the process folder.

 @param worktree - the worktree whose server the PID belongs to
 
 @param pid - the process number
 
 @param processFolder - the process folder
 
 @param deadline - when the wait gives up
 
 @param timeoutMilliseconds - the bound the deadline was made from

 @throws FileEnforcerServerStillRunningError when the PID is still present at the deadline

 @example
 ```ts
 await waitForPidToEnd({ worktree: '/repo/worktree', pid: 486667, processFolder: '/proc', deadline: Date.now() + 30_000, timeoutMilliseconds: 30_000, });
 ```
 */
async function waitForPidToEnd({
  worktree,
  pid,
  processFolder,
  deadline,
  timeoutMilliseconds,
}: {
  readonly worktree: string;
  readonly pid: number;
  readonly processFolder: string;
  readonly deadline: number;
  readonly timeoutMilliseconds: number;
},): Promise<void> {
  /* oxlint-disable eslint/no-await-in-loop -- the PID is looked at again after a short pause until it is gone or the bound
     passes. See doc/lint/sequential-awaits.md. */
  while (await pidIsThere({
    pid,
    processFolder,
  },)) {
    if (Date.now() >= deadline) {
      throw new FileEnforcerServerStillRunningError(
        `the file-enforcer server of ${worktree} (pid ${String(pid,)}) was still running after ${String(timeoutMilliseconds,)} ms, so the checks worktree was not removed.`,
      );
    }
    await wait(PID_POLL_MILLISECONDS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

/**
 Waits, bounded, until no file-enforcer server of one worktree remains.

 @param worktree - the worktree root
 
 @param processFolder - the process folder, `/proc` by default
 
 @param timeoutMilliseconds - the bound on waiting

 @throws FileEnforcerServerStillRunningError when a server PID is still present at the bound

 @example
 ```ts
 await waitForFileEnforcerServersToEnd({ worktree: '/repo/.claude/worktrees/landing-checks-a', });
 ```
 */
export async function waitForFileEnforcerServersToEnd({
  worktree,
  processFolder = PROCESS_FOLDER,
  timeoutMilliseconds = SERVER_EXIT_WAIT_MILLISECONDS,
}: {
  readonly worktree: string;
  readonly processFolder?: string;
  readonly timeoutMilliseconds?: number;
},): Promise<void> {
  /**
   When the wait gives up.
   */
  const deadline = Date.now() + timeoutMilliseconds;
  /* oxlint-disable eslint/no-await-in-loop -- the server PIDs are read again after each one ends until none remains or the
     bound passes. See doc/lint/sequential-awaits.md. */
  for (;;) {
    /**
     The server PIDs found now.
     */
    const pids = await fileEnforcerServerPidsOf({
      worktree,
      processFolder,
    },);
    if (pids.length === 0) {
      return;
    }
    for (const pid of pids) {
      await waitForPidToEnd({
        worktree,
        pid,
        processFolder,
        deadline,
        timeoutMilliseconds,
      },);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
}
