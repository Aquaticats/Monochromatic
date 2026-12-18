/* oxlint-disable eslint/no-await-in-loop -- The recursive publish walk creates each parent before its children and stages one file at a time. */
/* oxlint-disable no-restricted-syntax/no-regex -- why-regex: fixed literal format or wording checked against known strings; input-bound: one line or a short completed output; backtracking-safety: linear patterns with no nested quantifiers. */
// Publishing of the prepared language runtime into target/<profile>/runtime, safe for concurrent callers.
// What: an exclusive lock for the whole preparation, and file writes that stage under a name no other process uses,
// skip a file whose destination already holds the same bytes, and rename into place.
// Why: two tasks that depend on `runtime` (for example `build` and `test` started together) used to share the staging
// name `<grammar>.so.new`, so one caller renamed it away while the other renamed it too (ENOENT), and both wrote the
// same shared directories. The build script reads manifest.json and every file it lists, so a reader must see either
// the previous complete file or the new complete file, never a partial one, and the manifest comes last.
// The mise task `runtime` imports this file (node strips the types); the functions are tested in
// runtime-publish.test.ts.

import { spawn } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { once } from 'node:events';
import {
  copyFile,
  cp,
  lstat,
  mkdir,
  readFile,
  readdir,
  rename,
  rm,
  writeFile
} from 'node:fs/promises';
import { pathExists } from './async-file-system.ts';
import { join } from 'node:path';

/**
 The VALUE_4 value used by this script.
 */
const VALUE_4 = 4;
/**
 The MILLISECONDS_PER_SECOND value used by this script.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Names that {@link stagingPathFor} produces: `.<process id>.<8 hex digits>.new` after the final name.
 */
export const stagingSuffix: RegExp = /\.\d+\.[0-9a-f]{8}\.new$/u;

/**
 Staging path beside `output`, unique to this call.
 
 The process id keeps two processes apart and the random part keeps two calls of one process apart; the file lives
 in the same directory as `output`, so the final rename never crosses a file system.
 
 
 @returns The path to write first.
 
 @param output - `output` is the final path.
 
 @internal
 */
export function stagingPathFor({ output }: { readonly output: string }): string {
  return `${output}.${process.pid}.${randomBytes(VALUE_4)
    .toString('hex')}.new`;
}

/**
 The isSameFile function.

 @returns The isSameFile result.
 */
async function isSameFile({
  left,
  right
}: {
  readonly left: Buffer;
  readonly right: string
}): Promise< boolean > {
  if ((!(await pathExists(right))) || (!(await lstat(right))
    .isFile())) {
    return false;
  }
  return left.equals((await readFile(right)));
}

/**
 Put `bytes` at `output` atomically; leave `output` untouched when it already holds exactly these bytes.
 
 A reader sees the previous file or the new file, never part of one. The staging file is removed when a step fails.
 The skip keeps a current file's modification time, so a build that watches the runtime directory does not rebuild
 for a rewrite that changed nothing.
 
 @param output - `output` is the final path; `bytes` the complete content; `mode` the permission bits for a new file.
 
 @param bytes - The bytes field of the options.
 
 @param mode - The mode field of the options.
 
 @internal
 */
export async function publishBytes({
  output,
  bytes,
  mode = 0o644
}: {
  readonly output: string;
  readonly bytes: Buffer;
  readonly mode?: number
}): Promise<void> {
  if ((await isSameFile({
    left: bytes,
    right: output
  }))) {
    return;
  }
  /**
   The staging value.
   */
  const staging = stagingPathFor({ output });
  try {
    (await writeFile(
      staging,
      bytes,
      { mode }
    ));
    (await rename(
      staging,
      output
    ));
  } catch (error) {
    (await rm(
      staging,
      { force: true }
    ));
    throw error;
  }
}

/**
 Copy `source` to `output` atomically with the permission bits of `source`; skip it when `output` is already equal.
 
 @param source - `source` is the file to read; `output` the final path.
 
 @param output - The output field of the options.
 
 @internal
 */
export async function publishFile({
  source,
  output
}: {
  readonly source: string;
  readonly output: string
}): Promise<void> {
  /**
   The bytes value.
   */
  const bytes = (await readFile(source));
  if ((await isSameFile({
    left: bytes,
    right: output
  }))) {
    return;
  }
  /**
   The staging value.
   */
  const staging = stagingPathFor({ output });
  try {
    (await copyFile(
      source,
      staging
    ));
    (await rename(
      staging,
      output
    ));
  } catch (error) {
    (await rm(
      staging,
      { force: true }
    ));
    throw error;
  }
}

/**
 Copy a file or a directory tree into `destination`, file by file through {@link publishFile}.
 
 
 @throws When an entry of the tree is neither a regular file, a link, nor a directory.
 
 @param source - `source` is a regular file or a directory; `destination` the path it takes.
 
 @param destination - The destination field of the options.
 
 @internal
 */
export async function publishTree({
  source,
  destination
}: {
  readonly source: string;
  readonly destination: string
}): Promise<void> {
  /**
   The kind value.
   */
  const kind = (await lstat(source));
  if (kind.isFile()) {
    (await publishFile({
      source,
      output: destination
    }));
    return;
  }
  if (kind.isSymbolicLink()) {
    // A link keeps being a link, as the plain recursive copy it replaces made it. The runtime holds none today, and the
    // lock keeps other preparations out while the old link is replaced.
    (await rm(
      destination,
      { force: true }
    ));
    (await cp(
      source,
      destination
    ));
    return;
  }
  if (!kind.isDirectory()) {
    throw new Error(`Cannot publish ${source}: it is neither a regular file, a link, nor a directory`);
  }
  (await mkdir(
    destination,
    { recursive: true }
  ));
  for (const name of (await readdir(source))) {
    (await publishTree({
      source: join(
        source,
        name
      ),
      destination: join(
        destination,
        name
      )
    }));
  }
}

/**
 Delete staging files that a killed earlier run left below `root`.
 
 Call it only while holding the lock, so no live publisher owns one of them. The build script embeds every file under
 the query and notice directories, so a leftover would otherwise be carried into the binary.
 
 @param root - `root` is the directory to sweep.
 
 @internal
 */
export async function removeStaging({ root }: { readonly root: string }): Promise<void> {
  if (!(await pathExists(root))) {
    return;
  }
  for (const entry of (await readdir(
    root,
    { withFileTypes: true }
  ))) {
    /**
     The path value.
     */
    const path = join(
      root,
      entry.name
    );
    if (entry.isDirectory()) {
      (await removeStaging({ root: path }));
    } else if (stagingSuffix.test(entry.name)) {
      (await rm(
        path,
        { force: true }
      ));
    }
  }
}

/**
 Run `work` while this process holds an exclusive lock on `lockFile`; other callers wait until it ends.
 
 The kernel owns the lock: a helper process holds `flock` on the file until its standard input closes, and that
 happens when this process ends in any way, so no stale lock can survive a kill. The directory of `lockFile` must
 exist.
 
 
 @returns What `work` returns.
 
 @throws When `flock` cannot start or ends before it reports the lock; errors of `work` pass through.
 
 @param lockFile - `lockFile` is created when missing; `work` runs once the lock is held.
 
 @param work - The work field of the options.
 
 @internal
 */
export async function withExclusiveLock<Result>(
  {
    lockFile,
    work
  }: {
    readonly lockFile: string;
    readonly work: () => Result | Promise<Result>
  },
): Promise<Result> {
  /**
   The holder value.
   */
  const holder = spawn(
    'flock',
    [
      '--exclusive',
      lockFile,
      process.execPath,
      '--eval',
      'console.log("held"); process.stdin.resume()',
    ],
    { stdio: [
      'pipe',
      'pipe',
      'inherit'
    ] },
  );
  // Closing the pipe of a holder that already died reports EPIPE; the exit is handled by the waits below.
  holder.stdin
    .on(
    'error',
    function valueCallback(): void {
      // A holder that already died closes stdin with EPIPE; the exit is handled by the waits below.
    }
    );
  /**
   The failed to start value.
   */
  async function failedToStart(): Promise<never> {
    /**
     The anonymous value.
     */
    const failed = Promise.withResolvers<Error>();
    holder.once(
      'error',
      function holderFailed(error: Error) { failed.resolve(error); }
    );
    throw await failed.promise;
  }
  /**
   The reports held value.
   */
  async function reportsHeld(): Promise<void> {
    for await (const chunk of holder.stdout) {
      if (String(chunk)
        .includes('held')) {
        return;
      }
    }
    throw new Error(`flock ended before it held ${lockFile}`);
  }
  /**
   The waiting value.
   */
  const waiting = setTimeout(
    function valueCallback() {
      console.error(`Waiting for another runtime preparation to release ${lockFile}`);
    },
    MILLISECONDS_PER_SECOND
  );
  {
    /**
     The  finally cleanup value.
     */
    using _finallyCleanup = {
      [Symbol.dispose](): void {

        clearTimeout(waiting);
  
      }
    };

    await Promise.race([
      reportsHeld(),
      failedToStart()
    ]);
  
  }
  {
    /**
     The  finally cleanup value.
     */
    await using _finallyCleanup = {
      async [Symbol.asyncDispose](): Promise<void> {

/**
     The holder may already be gone (it was killed); waiting for a close that has happened would never end.
     */
        const alreadyGone = (holder.exitCode !== null) || (holder.signalCode !== null);
    /**
     The closed value.
     */
        const closed = alreadyGone ? undefined : once(
          holder,
          'close'
        );
        holder.stdin
          .end();
        await closed;
  
      }
    };

    return await work();
  
  }
}
/* oxlint-enable eslint/no-await-in-loop */
/* oxlint-enable no-restricted-syntax/no-regex */
