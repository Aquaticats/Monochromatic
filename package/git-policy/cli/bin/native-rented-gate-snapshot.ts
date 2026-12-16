/**
 The worktree as a rented gate receives it when its remote cannot be fetched: every file the worktree tracks, one
 archive, pushed into the machine's shared folder. The normal route checks out the pushed commit from its anonymous
 public remote on the machine and never makes this archive; this archive is the fallback, kept as it was.

 A gate is not one crate, so the four everyday actions' crate list (`bin/native-wrapper-snapshot.ts`) is too small here:
 the gate's own image build reads the wrapper and its path crates, the harness that resolves the CachyOS image, the two
 Containerfiles and the browserslist lock, and the TypeScript checks run the whole workspace's tasks from `mise.toml`.
 The answer is the worktree itself, as plain `git ls-files` lists it: a gate gates a commit, and a file no commit holds is
 no part of what it tests.

 The archive is made from the worktree rather than from a copy of it, because `tar` keeps each file's own modification
 time and a `cargo` and a `podman build` compare a source's time with the time they recorded: a copy would take the day's
 times and rebuild the world on every call.

 Unapproved and non-final: the owner declares completion.

 @module
 */

import {
  writeFile,
} from 'node:fs/promises';
import {
  isAbsolute,
  relative,
  resolve,
} from 'node:path';

import {
  LOG_FILE_MODE,
} from './mvm-guest-bounds.ts';
import type {
  GuestBackend,
} from './mvm-guest-backend.ts';
import type { GuestFacts, } from './mvm-guest-guest-facts.ts';
import {
  host as runHostCommand,
} from './mvm-guest-host-command.ts';
import {
  ensureTheGuestSharedFolder,
} from './mvm-guest-shared-folder.ts';
import {
  gitDeadlineMilliseconds,
  gitProgram,
  promptlessGitSettings,
} from './native-gate-paths.ts';
import {
  runGateCommandOrThrow,
} from './native-gate-run.ts';
import {
  RentedMachineError,
} from './native-rented-machine-error.ts';

/**
 The archive's name inside the machine's shared folder, which is where `mvm push` writes it.
 */
export const GATE_SNAPSHOT_ARCHIVE = 'gate-subject.tar.gz';

/**
 The file the worktree's tracked paths are listed in on this host, which `tar` reads them from.
 */
const SNAPSHOT_LIST = 'gate-snapshot-files.txt';

/**
 Milliseconds pushing the snapshot into the machine may take.

 Measured on 2026-12-16: a 16 MiB push through `beam vm exec` took 24.2 s (0.69 MB/s), and the gate snapshot was
 444,387,460 bytes on that day, so the push needs about 650 s on Beam; 30 minutes leaves room for a slower provider and
 for OVHcloud's own transfer.
 */
const GATE_SNAPSHOT_PUSH_TIMEOUT_MS = 1_800_000;

/**
 Every path the worktree tracks, as `git ls-files` lists them, each named below the worktree's own folder.

 @param root - the worktree's own folder

 @returns each tracked path, in git's own order

 @throws RentedMachineError when git refused, or when a listed path sits outside the worktree

 @example
 ```ts
 const names = await trackedNamesOf({ root: '/work' });
 ```
 */
export async function trackedNamesOf({ root, }: { readonly root: string; },): Promise<readonly string[]> {
  /**
   What `git ls-files` printed, one path per line, relative to the worktree.
   */
  const listed = await runGateCommandOrThrow({
    program: gitProgram,
    args: [
      '-C',
      root,
      'ls-files',
      '--cached',
    ],
    deadlineMilliseconds: gitDeadlineMilliseconds,
    environment: {
      ...process.env,
      ...promptlessGitSettings,
    },
  },);
  return listed.stdout
    .split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .filter(function named(name: string,): boolean {
      return name.length > 0;
    },)
    .map(function inside(name: string,): string {
      /**
       The same path resolved, which is outside the worktree only when git printed one that climbs out of it.
       */
      const absolute = resolve(
        root,
        name,
      );
      /**
       The path relative to the worktree, which begins with `..` for anything outside it.
       */
      const relativeName = relative(
        root,
        absolute,
      );
      if (isAbsolute(relativeName,) || relativeName.startsWith('..',))
        throw new RentedMachineError(`the tracked path ${name} is not inside the worktree ${root}`);
      return name;
    },);
}

/**
 The words `tar` is given to write the worktree's snapshot from the worktree itself.

 @param archivePath - where the archive is written on this host

 @param listPath - the file holding one worktree-relative name per line

 @param root - the worktree's own folder, which `tar` reads the names from

 @returns `tar`'s words, each one whole

 @example
 ```ts
 const words = snapshotTarWordsOf({ archivePath: '/logs/gate-subject.tar.gz', listPath: '/logs/gate-snapshot-files.txt', root: '/work' });
 ```
 */
export function snapshotTarWordsOf({
  archivePath,
  listPath,
  root,
}: {
  readonly archivePath: string;
  readonly listPath: string;
  readonly root: string;
},): readonly string[] {
  return [
    '--create',
    '--gzip',
    '--file',
    archivePath,
    '--directory',
    root,
    '--files-from',
    listPath,
  ];
}

/**
 Push this worktree's tracked files into the machine's shared folder, ready for the gate's script to unpack.

 @param chosen - the machine the call drives and its host-side log folder

 @param root - the worktree's own folder, which the archive is read from

 @param backend - the backend this call drives, which decides where `mvm push` writes the archive

 @throws RentedMachineError when `tar` or `mvm push` refused, through the step commands' own refusals

 @example
 ```ts
 await pushTheGateSnapshot({ chosen, root: '/work', backend });
 ```
 */
export async function pushTheGateSnapshot({
  chosen,
  root,
  backend,
}: {
  readonly chosen: GuestFacts;
  readonly root: string;
  readonly backend: GuestBackend;
},): Promise<void> {
  /**
   Where the archive of the worktree's own files is written on this host.
   */
  const archivePath = resolve(
    chosen.logDir,
    GATE_SNAPSHOT_ARCHIVE,
  );
  /**
   The file the worktree-relative names are listed in, which `tar` reads them from.
   */
  const listPath = resolve(
    chosen.logDir,
    SNAPSHOT_LIST,
  );
  /**
   Every path the worktree tracks, which are the files the gate tests.
   */
  const names = await trackedNamesOf({ root, },);
  await writeFile(
    listPath,
    `${names.join('\n',)}\n`,
    { mode: LOG_FILE_MODE, },
  );
  await runHostCommand({
    chosen,
    command: 'tar',
    args: snapshotTarWordsOf({
      archivePath,
      listPath,
      root,
    },),
    log: 'host-gate-package.log',
  },);
  // A backend that mounts no share has no folder for the push to land in until this makes one.
  await ensureTheGuestSharedFolder({
    chosen,
    backend,
  },);
  await runHostCommand({
    chosen,
    command: 'mvm',
    args: [
      ...backend.mvmArgumentWords,
      'push',
      chosen.name,
      archivePath,
      backend.pushDestinationOf(GATE_SNAPSHOT_ARCHIVE,),
    ],
    log: 'guest-gate-push.log',
    timeoutMilliseconds: GATE_SNAPSHOT_PUSH_TIMEOUT_MS,
  },);
}
