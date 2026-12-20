/**
 Waits until the package links of a landing's fresh checks worktree resolve before any check runs there: waits for the relink
 record the Git wrapper handed the commit service when its report queued one, lets the checks run when the wrapper relinked pnpm
 itself even though Cargo's queued hand-over makes the same report line say `has work queued`, or runs
 `pnpm install --offline --frozen-lockfile` when a plain Git add or a failed inline relink left a lockfile and `node_modules` and
 no record.

 @module
 */

import {
  access,
  readFile,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';
import { errorCodeOf, } from './error-code-of.ts';
import type {
  CommandOutput,
  RunCommand,
} from './run-command.ts';
import type { GitRunner, } from './worktree-of-a-run.ts';

/**
 The missing path code.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 How often the relink queue's states are read while the checks wait.
 */
const RELINK_POLL_MILLISECONDS = 100;

/**
 The wrapper's detail for pnpm queued in a relink record, from `handed_over` in
 `package/git-policy/cli/src/the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree/package_repair_relink_hand_over.rs`.
 */
const PNPM_RELINK_QUEUED = 'pnpm will try to relink';

/**
 The wrapper's detail for the toolchain queued in a relink record, from the same `handed_over` function.
 */
const TOOLCHAIN_RELINK_QUEUED = 'the toolchain install will try to rebuild';

/**
 The wrapper's detail for pnpm relinked by the add itself, from `relink_finding` in
 `package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_pnpm.rs`.
 */
const PNPM_RELINKED_INLINE = 'pnpm relinked node_modules';

/**
 The wrapper's failure remedy naming the manual pnpm install, from `manual_command` in that pnpm module and the failure line in
 `package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_report.rs`.
 */
const PNPM_MANUAL_REMEDY = '; run pnpm --dir ';

/**
 The pnpm refusal naming a metadata mirror its offline verification lacks, recorded in
 `doc/troubleshooting/pnpm-offline-verifier-metadata-mirrors.md`.
 */
const PNPM_NO_OFFLINE_META = 'ERR_PNPM_NO_OFFLINE_META';

/**
 The worktree's package links could not be brought up to its depth.
 */
export class PackageLinksNotRelinkedError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'PackageLinksNotRelinkedError';
}

/**
 Says whether a path is there.

 @param path - the path to look for

 @returns whether the path exists

 @example
 ```ts
 const there = await pathIsThere('/repo/pnpm-lock.yaml',);
 ```
 */
async function pathIsThere(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return false;
    }
    throw error;
  }
}

/**
 Says whether a path is a directory.

 @param path - the path to look at

 @returns whether it is a directory

 @example
 ```ts
 const there = await folderIsThere('/repo/node_modules',);
 ```
 */
async function folderIsThere(path: string,): Promise<boolean> {
  try {
    return (await stat(path,)).isDirectory();
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return false;
    }
    throw error;
  }
}

/**
 Reads the relink record id from the wrapper's worktree-add line.

 @param output - what the wrapper printed

 @returns the id, when the line named one

 @example
 ```ts
 const found = relinkIdIn({ output: '... its record relink-0123 shows its progress ...', });
 ```
 */
function relinkIdIn({ output, }: { readonly output: string },): { readonly id?: string } {
  /**
   Where `record relink-` begins.
   */
  const at = output.indexOf('record relink-',);
  if (at === (-1)) {
    return {};
  }
  /**
   Where the id begins.
   */
  const start = at + 'record '.length;
  /**
   Where the id ends.
   */
  const end = output.indexOf(
    ' ',
    start,
  );
  return (end === (-1)) ? {} : { id: output.slice(
    start,
    end,
  ), };
}

/**
 Reads the queue folder below the repository's common Git directory.

 @param git - how git is asked
 
 @param checkoutFolder - the main checkout the worktree was added from

 @returns the queue folder, when Git named its common directory

 @example
 ```ts
 const found = await queueFolderOf({ git, checkoutFolder: '/repo', });
 ```
 */
async function queueFolderOf({
  git,
  checkoutFolder,
}: {
  readonly git: GitRunner;
  readonly checkoutFolder: string;
},): Promise<{ readonly folder?: string }> {
  /**
   What `git rev-parse --path-format=absolute --git-common-dir` answered.
   */
  const answered = await git({
    folder: checkoutFolder,
    words: [
      'rev-parse',
      '--path-format=absolute',
      '--git-common-dir',
    ],
  },);
  if (answered.status !== 0) {
    return {};
  }
  /**
   The common Git directory, trimmed.
   */
  const common = answered.stdout
    .trim();
  return (common === '') ? {} : { folder: join(
    common,
    'monochromatic-git-policy-cli',
    'work',
  ), };
}

/**
 Reads the reason a failed relink record gives, from its own `lastFailure` field or from the failure file beside the queue.

 @param folder - the queue folder
 
 @param id - the record id

 @returns the reason, or empty text when neither source names one
 */
async function failedRelinkReason({
  folder,
  id,
}: {
  readonly folder: string;
  readonly id: string;
},): Promise<string> {
  try {
    /**
     What the failed record holds.
     */
    const text = await readFile(
      join(
        folder,
        'failed',
        id,
      ),
      'utf8'
    );
    /**
     What the record parsed as.
     */
    const parsed: unknown = JSON.parse(text,);
    if (((typeof parsed) === 'object') && (parsed !== null)) {
      /**
       The `lastFailure` field of the failed record.
       */
      const lastFailure: unknown = Reflect.get(
        parsed,
        'lastFailure',
      );
      if (((typeof lastFailure) === 'string') && (lastFailure !== '')) {
        return lastFailure;
      }
    }
  }
  catch (error) {
    // A record whose own text names no answer is read from the failure file beside the queue, and an unreadable record still
    // reaches that file rather than being taken for a reason.
    errorCodeOf(error,);
  }
  try {
    return (await readFile(
      join(
        folder,
        '..',
        'relink-failures',
        id,
      ),
      'utf8'
    )).trim();
  }
  catch (error) {
    // No kept reason is no reason this reader can quote, which leaves the failed record's own refusal standing.
    errorCodeOf(error,);
    return '';
  }
}

/**
 Waits until the commit service has settled one relink record.

 @param folder - the queue folder
 
 @param id - the record id
 
 @param timeoutMilliseconds - the bound on waiting

 @returns whether the record settled as done or failed for missing offline metadata

 @throws PackageLinksNotRelinkedError when the record failed for another cause or did not settle in the bound

 @example
 ```ts
 const settled = await waitForRelinkRecord({ folder: '/repo/.git/monochromatic-git-policy-cli/work', id: 'relink-0123', timeoutMilliseconds: 60_000, });
 ```
 */
async function waitForRelinkRecord({
  folder,
  id,
  timeoutMilliseconds,
}: {
  readonly folder: string;
  readonly id: string;
  readonly timeoutMilliseconds: number;
},): Promise<'settled' | 'missing-offline-metadata'> {
  /**
   When the wait gives up.
   */
  const deadline = Date.now() + timeoutMilliseconds;
  /* oxlint-disable eslint/no-await-in-loop -- the queue's state is read after a short pause until the service settles the record
     or the bound passes. See doc/lint/sequential-awaits.md. */
  for (;;) {
    if (await pathIsThere(join(
      folder,
      'done',
      id,
    ),)) {
      return 'settled';
    }
    if (await pathIsThere(join(
      folder,
      'failed',
      id,
    ),)) {
      /**
       The reason the failed record names, when it names one.
       */
      const reason = await failedRelinkReason({
        folder,
        id,
      },);
      if (reason.includes(PNPM_NO_OFFLINE_META,)) {
        return 'missing-offline-metadata';
      }
      throw new PackageLinksNotRelinkedError(
        `the commit service settled the checks worktree's relink record ${id} as failed in ${folder}, so the checks were not run on package links that may not resolve.${(reason === '') ? '' : ` The record says: ${reason}`}`,
      );
    }
    if (Date.now() >= deadline) {
      throw new PackageLinksNotRelinkedError(
        `the checks worktree's relink record ${id} in ${folder} did not settle within ${String(timeoutMilliseconds,)} ms, so the checks were not run on package links that may not resolve.`,
      );
    }
    await wait(RELINK_POLL_MILLISECONDS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

/**
 Runs the wrapper's own pnpm install in the checks worktree, offline or online.

 @param worktree - the checks worktree
 
 @param run - how a command is run
 
 @param timeoutMilliseconds - the bound on the install
 
 @param online - whether the install may fetch metadata the offline mirror lacks

 @throws PackageLinksNotRelinkedError when pnpm did not relink the worktree's links

 @example
 ```ts
 await relinkWithPnpm({ worktree: '/repo/.claude/worktrees/landing-checks-a', run, timeoutMilliseconds: 60_000, });
 ```
 */
async function relinkWithPnpm({
  worktree,
  run,
  timeoutMilliseconds,
  online = false,
}: {
  readonly worktree: string;
  readonly run: RunCommand;
  readonly timeoutMilliseconds: number;
  readonly online?: boolean;
},): Promise<void> {
  /**
   The pnpm words this install runs.
   */
  const words = online ? [
    'install',
    '--frozen-lockfile',
  ] : [
    'install',
    '--offline',
    '--frozen-lockfile',
  ];
  /**
   The command named in a failure.
   */
  const commandText = `pnpm ${words.join(' ',)}`;
  /**
   What pnpm answered.
   */
  const answered: CommandOutput = await run({
    command: 'pnpm',
    words,
    folder: worktree,
    environment: { NODE_OPTIONS: '', },
    timeoutMilliseconds,
  },);
  if (answered.status !== 0) {
    throw new PackageLinksNotRelinkedError(
      `${commandText} could not relink the checks worktree ${worktree}: ${`${answered.stdout}${answered.stderr}${answered.problem ?? ''}`.trim()}`,
    );
  }
}

/**
 Makes the checks worktree's package links resolve before any check runs there.

 @param worktree - the fresh worktree of the merged commit
 
 @param addedOutput - what the wrapper printed for the worktree add
 
 @param checkoutFolder - the main checkout the worktree was added from
 
 @param git - how git is asked
 
 @param run - how a command is run
 
 @param timeoutMilliseconds - the bound on waiting or installing

 @throws PackageLinksNotRelinkedError when the links could not be brought up to the worktree

 @example
 ```ts
 await ensurePackageLinksOfChecksWorktree({ worktree: '/repo/.claude/worktrees/landing-checks-a', addedOutput: '', checkoutFolder: '/repo', git, run, timeoutMilliseconds: 60_000, });
 ```
 */
export async function ensurePackageLinksOfChecksWorktree({
  worktree,
  addedOutput,
  checkoutFolder,
  git,
  run,
  timeoutMilliseconds,
}: {
  readonly worktree: string;
  readonly addedOutput: string;
  readonly checkoutFolder: string;
  readonly git: GitRunner;
  readonly run: RunCommand;
  readonly timeoutMilliseconds: number;
},): Promise<void> {
  /**
   The queued relink record the wrapper's line names, when one was handed to the commit service.
   */
  const queued = relinkIdIn({ output: addedOutput, },);
  if (queued.id !== undefined) {
    /**
     The queue folder below the repository's common Git directory.
     */
    const { folder, } = await queueFolderOf({
      git,
      checkoutFolder,
    },);
    if (folder === undefined) {
      throw new PackageLinksNotRelinkedError(
        `the worktree add queued the relink record ${queued.id}, but its queue folder could not be read, so the checks were not run on package links that may not resolve.`,
      );
    }
    /**
     What the commit service settled the queued relink record as.
     */
    const settled = await waitForRelinkRecord({
      folder,
      id: queued.id,
      timeoutMilliseconds,
    },);
    if (settled === 'missing-offline-metadata') {
      await relinkWithPnpm({
        worktree,
        run,
        timeoutMilliseconds,
        online: true,
      },);
    }
    return;
  }
  // What: whether the wrapper promised the commit service runs a relink, which always names the record id it wrote.
  // Why: the aggregate `has work queued` line also reports Cargo's build-state hand-over, which names no relink record, so that
  //      phrase alone cannot tell whether the links wait for the service or were already relinked inline.
  if (addedOutput.includes(PNPM_RELINK_QUEUED,) || addedOutput.includes(TOOLCHAIN_RELINK_QUEUED,)) {
    throw new PackageLinksNotRelinkedError(
      'the worktree add queued package relinking, but no relink record id could be read from its output, so the checks were not run on package links that may not resolve.',
    );
  }
  // A wrapper that ran the repair itself prints this detail even when another repair's queued hand-over made the report line say
  // `has work queued`; a plain Git add prints nothing, and one whose worktree has a lockfile and node_modules runs pnpm here with
  // the arguments the wrapper would.
  if (addedOutput.includes(PNPM_RELINKED_INLINE,)) {
    return;
  }
  if (addedOutput.includes('work at its new location',)) {
    return;
  }
  // A queued line that names no manual pnpm remedy came from another repair while the wrapper found nothing for pnpm to do, so
  // its links are not relinked here through a link that leaves the worktree or from a layout that has no lockfile.
  if (addedOutput.includes('has work queued',) && (!addedOutput.includes(PNPM_MANUAL_REMEDY,))) {
    return;
  }
  if ((!await pathIsThere(join(
    worktree,
    'pnpm-lock.yaml',
  ),)) || (!await folderIsThere(join(
    worktree,
    'node_modules',
  ),))) {
    return;
  }
  await relinkWithPnpm({
    worktree,
    run,
    timeoutMilliseconds,
  },);
}
