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
  copyFileSync,
  cpSync,
  existsSync,
  lstatSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  renameSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { join } from 'node:path';

/**
 Names that {@link stagingPathFor} produces: `.<process id>.<8 hex digits>.new` after the final name.
 */
export const stagingSuffix: RegExp = /\.\d+\.[0-9a-f]{8}\.new$/;

/**
 Staging path beside `output`, unique to this call.
 
 The process id keeps two processes apart and the random part keeps two calls of one process apart; the file lives
 in the same directory as `output`, so the final rename never crosses a file system.
 
 
 @returns The path to write first.
 
 @param output - `output` is the final path.
 
 @internal
 */
export function stagingPathFor({ output }: { output: string }): string { return `${output}.${process.pid}.${randomBytes(4)
    .toString('hex')}.new` }

/**
 The isSameFile function.

 @returns The isSameFile result.
 */
function isSameFile({
  left,
  right
}: {
  left: Buffer;
  right: string
}): boolean {
  if ((!existsSync(right)) || (!lstatSync(right)
    .isFile())) {
    return false;
  }
  return left.equals(readFileSync(right));
}

/**
 Put `bytes` at `output` atomically; leave `output` untouched when it already holds exactly these bytes.
 
 A reader sees the previous file or the new file, never part of one. The staging file is removed when a step fails.
 The skip keeps a current file's modification time, so a build that watches the runtime directory does not rebuild
 for a rewrite that changed nothing.
 
 @param output - `output` is the final path; `bytes` the complete content; `mode` the permission bits for a new file.
 *
 @param bytes - The bytes field of the options.
 *
 @param mode - The mode field of the options.
 
 @internal
 */
export function publishBytes({
  output,
  bytes,
  mode = 0o644
}: {
  output: string;
  bytes: Buffer;
  mode?: number
}): void {
  if (isSameFile({
    left: bytes,
    right: output
  })) {
    return;
  }
  /**
   The staging value.
   */
  const staging = stagingPathFor({ output });
  try {
    writeFileSync(
      staging,
      bytes,
      { mode }
    );
    renameSync(
      staging,
      output
    );
  } catch (error) {
    rmSync(
      staging,
      { force: true }
    );
    throw error;
  }
}

/**
 Copy `source` to `output` atomically with the permission bits of `source`; skip it when `output` is already equal.
 
 @param source - `source` is the file to read; `output` the final path.
 *
 @param output - The output field of the options.
 
 @internal
 */
export function publishFile({
  source,
  output
}: {
  source: string;
  output: string
}): void {
  /**
   The bytes value.
   */
  const bytes = readFileSync(source);
  if (isSameFile({
    left: bytes,
    right: output
  })) {
    return;
  }
  /**
   The staging value.
   */
  const staging = stagingPathFor({ output });
  try {
    copyFileSync(
      source,
      staging
    );
    renameSync(
      staging,
      output
    );
  } catch (error) {
    rmSync(
      staging,
      { force: true }
    );
    throw error;
  }
}

/**
 Copy a file or a directory tree into `destination`, file by file through {@link publishFile}.
 
 
 @throws When an entry of the tree is neither a regular file, a link, nor a directory.
 
 @param source - `source` is a regular file or a directory; `destination` the path it takes.
 *
 @param destination - The destination field of the options.
 
 @internal
 */
export function publishTree({
  source,
  destination
}: {
  source: string;
  destination: string
}): void {
  /**
   The kind value.
   */
  const kind = lstatSync(source);
  if (kind.isFile()) {
    publishFile({
      source,
      output: destination
    });
    return;
  }
  if (kind.isSymbolicLink()) {
    // A link keeps being a link, as the plain recursive copy it replaces made it. The runtime holds none today, and the
    // lock keeps other preparations out while the old link is replaced.
    rmSync(
      destination,
      { force: true }
    );
    cpSync(
      source,
      destination
    );
    return;
  }
  if (!kind.isDirectory()) {
    throw new Error(`Cannot publish ${source}: it is neither a regular file, a link, nor a directory`);
  }
  mkdirSync(
    destination,
    { recursive: true }
  );
  for (const name of readdirSync(source)) {
    publishTree({
      source: join(
        source,
        name
      ),
      destination: join(
        destination,
        name
      )
    });
  }
}

/**
 Delete staging files that a killed earlier run left below `root`.
 
 Call it only while holding the lock, so no live publisher owns one of them. The build script embeds every file under
 the query and notice directories, so a leftover would otherwise be carried into the binary.
 
 @param root - `root` is the directory to sweep.
 
 @internal
 */
export function removeStaging({ root }: { root: string }): void {
  if (!existsSync(root)) {
    return;
  }
  for (const entry of readdirSync(
    root,
    { withFileTypes: true }
  )) {
    /**
     The path value.
     */
    const path = join(
      root,
      entry.name
    );
    if (entry.isDirectory()) {
      removeStaging({ root: path });
    } else if (stagingSuffix.test(entry.name)) {
      rmSync(
        path,
        { force: true }
      );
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
 *
 @param work - The work field of the options.
 
 @internal
 */
export async function withExclusiveLock<Result>(
  {
    lockFile,
    work
  }: {
    lockFile: string;
    work: () => Result | Promise<Result>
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
    function valueCallback() {}
    );
  /**
   The failed to start value.
   */
  const failedToStart = async function valueCallback(): Promise<never> {
    /**
     The anonymous value.
     */
    const [error] = await once(
      holder,
      'error'
    );
    throw error;
  };
  /**
   The reports held value.
   */
  const reportsHeld = async function valueCallback(): Promise<void> {
    for await (const chunk of holder.stdout) {
      if (String(chunk)
        .includes('held')) {
        return;
      }
    }
    throw new Error(`flock ended before it held ${lockFile}`);
  };
  /**
   The waiting value.
   */
  const waiting = setTimeout(
    function valueCallback() {
      console.error(`Waiting for another runtime preparation to release ${lockFile}`);
    },
    1_000
  );
  try {
    await Promise.race([
      reportsHeld(),
      failedToStart()
    ]);
  } finally {
    clearTimeout(waiting);
  }
  try {
    return await work();
  } finally {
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
}
